//! `parallèle.appliquer` : un calcul par élément, sur plusieurs cœurs.
//!
//! Chaque fil a son propre interpréteur et reçoit une copie de la fonction et
//! de ce qu'elle lit ([`crate::copie`]). Rien n'est partagé : deux tâches ne
//! peuvent pas s'abîmer leurs données, et aucune ne ralentit les programmes
//! qui n'en lancent pas.
//!
//! Le résultat ne dépend pas du nombre de cœurs :
//! - ce qu'une tâche modifie est remis comme avant pour la suivante ;
//! - chaque tâche a son propre tirage au hasard, donné par son rang ;
//! - ce qu'elle affiche paraît dans l'ordre des éléments ;
//! - si plusieurs échouent, l'erreur est celle du premier élément fautif.

use crate::copie::{Arrivee, Copie, CopieErreur, Depart, Originaux, Repere};
use crate::erreurs::{Erreur, Etendue, Genre};
use crate::eval::{situe, Donnees, Evaluateur, Resultat};
use crate::internes::{attendu, erreur_de_valeur, option, Interne};
use crate::monde::{horloge, Borne, Contexte, Fuseaux, Horloge, Memoire, Module, Monde, Nommee};
use crate::reseau::Protection;
use crate::valeurs::Valeur;
use std::cell::Cell;
use std::collections::BTreeMap;
use std::path::PathBuf;
use std::rc::Rc;
use std::sync::atomic::{AtomicUsize, Ordering::Relaxed};
use std::sync::mpsc::{channel, RecvTimeoutError};
use std::sync::Arc;
use std::time::Duration;

/// Au-delà, des fils de plus ne feraient que prendre de la mémoire.
const COEURS_MAX: usize = 256;

/// Nombre de calculs que l'ordinateur peut mener de front.
pub(crate) fn coeurs() -> usize {
    std::thread::available_parallelism().map_or(1, usize::from)
}

/// Tâche en cours dans un monde.
pub(crate) struct Tache {
    rang: Cell<usize>,
    /// Les tâches de ce rang et des suivants ne servent plus.
    plafond: Arc<AtomicUsize>,
    /// Monde de la tâche qui a lancé celle-ci, dans le même fil.
    mere: Option<Rc<Monde>>,
}

impl Tache {
    pub fn annulee(&self) -> bool {
        let mere = self.mere.as_ref().and_then(|m| m.tache.as_ref());
        self.rang.get() >= self.plafond.load(Relaxed) || mere.is_some_and(Tache::annulee)
    }
}

/// Ce qu'une tâche laisse derrière elle.
struct Fini {
    rang: usize,
    sortie: Vec<u8>,
    tours: u64,
    resultat: Result<(Copie, Repere), Box<CopieErreur>>,
}

/// Réglages du programme que ses tâches reprennent.
#[derive(Clone)]
struct Reglages {
    racine: Option<PathBuf>,
    programme: Option<PathBuf>,
    arguments: Vec<String>,
    isole: bool,
    protection: Option<&'static dyn Protection>,
    fuseaux: Fuseaux,
    memoire: Option<Borne>,
    tours: u64,
    observer: bool,
    graine: u64,
    e: Etendue,
}

/// Travail à partager entre les fils.
struct Chantier<'a> {
    copie: &'a Copie,
    fonction: Repere,
    elements: &'a [Repere],
    suivant: AtomicUsize,
    plafond: Arc<AtomicUsize>,
    reglages: Reglages,
}

impl Chantier<'_> {
    /// Fait des tâches jusqu'à la dernière. `rendre` renvoie faux si plus
    /// personne n'attend les résultats.
    fn travailler(
        &self,
        horloge: Horloge,
        mere: Option<Rc<Monde>>,
        place: usize,
        rendre: &mut dyn FnMut(Fini) -> bool,
    ) {
        let r = &self.reglages;
        let sortie = Memoire::default();
        let contexte = Contexte {
            racine: r.racine.clone(),
            arguments: r.arguments.clone(),
            isole: r.isole,
            protection: r.protection,
            fuseaux: r.fuseaux,
            memoire: r.memoire,
            tours_max: r.tours,
            horloge,
            seul: true,
            ..Contexte::nouveau(sortie.clone())
        };
        let tache = Tache {
            rang: Cell::new(0),
            plafond: self.plafond.clone(),
            mere,
        };
        let monde = Monde::de_tache(contexte, tache);
        if let Some(programme) = &r.programme {
            let _ = monde.programme.set(programme.clone());
        }
        monde.observer.set(r.observer);
        let principal = monde.module("__main__");
        *monde.principal.borrow_mut() = Rc::downgrade(&principal);
        let mut arrivee = Arrivee::nouvelle(self.copie, monde.clone());
        loop {
            let rang = self.suivant.fetch_add(1, Relaxed);
            if rang >= self.elements.len() || rang >= self.plafond.load(Relaxed) {
                break;
            }
            let fini = self.accomplir(rang, &monde, &principal, &mut arrivee, place);
            let sortie = sortie.prendre();
            let echec = fini.1.is_err();
            if echec {
                // Celles d'avant continuent : l'une d'elles peut échouer aussi.
                self.plafond.fetch_min(rang + 1, Relaxed);
            }
            let fini = Fini {
                rang,
                sortie,
                tours: fini.0,
                resultat: fini.1,
            };
            if !rendre(fini) || echec {
                break;
            }
        }
        arrivee.fermer();
        fermer(&monde, &principal);
    }

    fn accomplir(
        &self,
        rang: usize,
        monde: &Rc<Monde>,
        principal: &Rc<Module>,
        arrivee: &mut Arrivee,
        place: usize,
    ) -> (u64, Result<(Copie, Repere), Box<CopieErreur>>) {
        let e = self.reglages.e;
        if let Some(tache) = &monde.tache {
            tache.rang.set(rang);
        }
        // Deux rangs voisins donnent des tirages sans rapport : le tirage
        // mélange lui-même son point de départ.
        let ecart = (rang as u64).wrapping_mul(0xD6E8_FEB8_6659_FD93);
        monde.hasard.set(Some(self.reglages.graine ^ ecart));
        monde.permettre_tours(self.reglages.tours);
        let mut evaluateur = Evaluateur::nouveau(monde.clone(), principal.clone());
        evaluateur.place = place;
        let recus = arrivee
            .valeur(self.fonction, e)
            .and_then(|f| Ok((f, arrivee.valeur(self.elements[rang], e)?)));
        let resultat = recus.and_then(|(f, element)| {
            evaluateur.sans_trace(e, |ev| {
                if let Valeur::Fonction(f) = &f {
                    ev.suivre(&f.definition.source);
                }
                let valeur = ev.appeler(&f, Donnees::simples(vec![element]), e)?;
                let copie = Depart::renvoyer(ev, arrivee, &valeur, e)?;
                copie.map_err(|quoi| {
                    let message = format!("une tâche ne peut pas renvoyer {quoi}");
                    Box::new(Erreur::nouvelle(Genre::Type, message, e).avec_aide(
                        "renvoyez des textes, des nombres, des collections, ou des objets dont la classe est dans le programme",
                    ))
                })
            })?
        });
        let resultat = resultat
            .map_err(|erreur| Box::new(Depart::echouer(&mut evaluateur, arrivee, &erreur, e)));
        // La suivante relira les modules que celle-ci a importés.
        let modules = std::mem::take(&mut *monde.modules.borrow_mut());
        for module in modules.values() {
            let valeurs = std::mem::take(&mut module.globales.borrow_mut().valeurs);
            drop(valeurs);
        }
        arrivee.tourner_la_page();
        let tours = self.reglages.tours.saturating_sub(monde.tours_restants());
        (tours, resultat)
    }
}

/// Un module contient ses fonctions, qui le retiennent.
fn fermer(monde: &Rc<Monde>, principal: &Rc<Module>) {
    monde.histoires.borrow_mut().vider();
    let valeurs = std::mem::take(&mut principal.globales.borrow_mut().valeurs);
    drop(valeurs);
}

/// Résultats remis dans l'ordre des éléments.
struct Recolte<'a> {
    evaluateur: &'a mut Evaluateur,
    originaux: &'a Originaux,
    attente: BTreeMap<usize, Fini>,
    valeurs: Vec<Valeur>,
    e: Etendue,
}

impl Recolte<'_> {
    fn recevoir(&mut self, fini: Fini) -> Resultat<()> {
        self.attente.insert(fini.rang, fini);
        while let Some(fini) = self.attente.remove(&self.valeurs.len()) {
            if !fini.sortie.is_empty() {
                let texte = String::from_utf8_lossy(&fini.sortie);
                self.evaluateur.ecrire(&texte, self.e)?;
            }
            let monde = &self.evaluateur.monde;
            monde.permettre_tours(monde.tours_restants().saturating_sub(fini.tours));
            match fini.resultat {
                Ok(copie) => {
                    let valeur = Arrivee::recevoir(monde, self.originaux, &copie, self.e)?;
                    self.valeurs.push(valeur);
                }
                Err(erreur) => {
                    let e = self.e;
                    return Err(Arrivee::recevoir_erreur(monde, self.originaux, *erreur, e));
                }
            }
        }
        Ok(())
    }
}

impl Evaluateur {
    /// Erreur si une tâche lit une variable qui n'a pas pu la suivre.
    #[cold]
    pub(crate) fn reste_au_programme(
        &self,
        module: &Module,
        nom: &str,
        e: Etendue,
    ) -> Option<Box<Erreur>> {
        let absentes = self.monde.absentes.borrow();
        let raison = absentes.get(&(module.nom.to_string(), nom.to_string()))?;
        let message = format!("« {nom} » n'existe pas dans une tâche");
        Some(
            Erreur::nouvelle(Genre::Nom, message, e)
                .avec_aide(format!("{raison} ne se copie pas ; employez cette variable dans le programme, avant ou après les tâches"))
                .into(),
        )
    }

    /// `parallèle.appliquer(fonction, collection, cœurs=…)`
    pub(crate) fn appliquer_a_tous(
        &mut self,
        fonction: &Valeur,
        collection: &Valeur,
        nommes: &mut Vec<Nommee>,
        e: Etendue,
    ) -> Resultat<Valeur> {
        let nom = Interne::AppliquerATous.nom();
        let voulus = match option(nommes, "cœurs") {
            None | Some(Valeur::Rien) => coeurs(),
            Some(Valeur::Entier(n)) if n >= 1 => usize::try_from(n).unwrap_or(COEURS_MAX),
            Some(Valeur::Entier(_)) => {
                let message = format!("{nom}() a besoin d'au moins un cœur");
                return Err(erreur_de_valeur(message, e).into());
            }
            Some(autre) => {
                return Err(attendu(nom, "un nombre de cœurs", &autre, e).into());
            }
        };
        if !matches!(
            fonction,
            Valeur::Fonction(_) | Valeur::Interne(_) | Valeur::Classe(_) | Valeur::Methode(_)
        ) || fonction.est_ailleurs() && !matches!(fonction, Valeur::Classe(_))
        {
            return Err(attendu(nom, "une fonction de Feron", fonction, e).into());
        }
        let elements = self.elements(collection, nom, e)?;
        let refuser = |quoi: String| {
            let message = format!("{nom}() ne peut pas donner {quoi} à une tâche");
            Box::new(Erreur::nouvelle(Genre::Type, message, e).avec_aide(
                "une tâche reçoit des copies : donnez des textes, des nombres, des collections ou des objets de Feron",
            ))
        };
        let mut depart = Depart::nouveau(self, e);
        let racine = depart.copier(fonction)?.map_err(refuser)?;
        let mut reperes = Vec::with_capacity(elements.len());
        for element in &elements {
            reperes.push(depart.copier(element)?.map_err(refuser)?);
        }
        let (copie, originaux) = depart.finir(racine)?;
        let decalage = match self.monde.seul {
            true => 0,
            false => (self.monde.horloge)().1,
        };
        let chantier = Chantier {
            copie: &copie,
            fonction: racine,
            elements: &reperes,
            suivant: AtomicUsize::new(0),
            plafond: Arc::new(AtomicUsize::new(usize::MAX)),
            reglages: Reglages {
                racine: self.monde.racine.clone(),
                programme: self.monde.programme.get().cloned(),
                arguments: self.monde.arguments.clone(),
                isole: self.monde.isole,
                protection: self.monde.protection,
                fuseaux: self.monde.fuseaux,
                memoire: self.monde.memoire,
                tours: self.monde.tours_restants(),
                observer: self.monde.observer.get() && self.monde.debogueur.is_none(),
                graine: self.hasard(),
                e,
            },
        };
        // Une tâche qui en lance d'autres les fait elle-même : tous les cœurs
        // sont déjà pris. Avec Python, le fil en cours a une petite pile.
        let fils = voulus.min(reperes.len()).min(COEURS_MAX);
        let seul = self.monde.seul || cfg!(target_arch = "wasm32");
        if seul || fils <= 1 && self.monde.pont.is_none() {
            return self.faire_seul(&chantier, &originaux, e);
        }
        self.faire_a_plusieurs(&chantier, &originaux, fils, decalage, e)
    }

    /// Toutes les tâches dans le fil en cours, l'une après l'autre.
    fn faire_seul(
        &mut self,
        chantier: &Chantier,
        originaux: &Originaux,
        e: Etendue,
    ) -> Resultat<Valeur> {
        let monde = self.monde.clone();
        let mere = monde.clone();
        let heure: Horloge = Box::new(move || (monde.horloge)());
        let place = self.place;
        let mut recolte = Recolte {
            evaluateur: self,
            originaux,
            attente: BTreeMap::new(),
            valeurs: Vec::with_capacity(chantier.elements.len()),
            e,
        };
        let mut resultat = Ok(());
        chantier.travailler(heure, Some(mere), place, &mut |fini| {
            resultat = recolte.recevoir(fini);
            resultat.is_ok()
        });
        resultat?;
        Ok(Valeur::liste(recolte.valeurs))
    }

    fn faire_a_plusieurs(
        &mut self,
        chantier: &Chantier,
        originaux: &Originaux,
        fils: usize,
        decalage: i64,
        e: Etendue,
    ) -> Resultat<Valeur> {
        let nombre = chantier.elements.len();
        let mut recolte = Recolte {
            evaluateur: self,
            originaux,
            attente: BTreeMap::new(),
            valeurs: Vec::with_capacity(nombre),
            e,
        };
        let resultat = std::thread::scope(|portee| {
            let (envoi, arrivages) = channel::<Fini>();
            let mut lances = Vec::new();
            for _ in 0..fils {
                let envoi = envoi.clone();
                let fil = std::thread::Builder::new()
                    .name("feron-tâche".into())
                    .stack_size(crate::PILE)
                    .spawn_scoped(portee, move || {
                        let heure = horloge(move || decalage);
                        chantier.travailler(heure, None, 0, &mut |fini| envoi.send(fini).is_ok());
                    });
                // Moins de fils que prévu suffisent, s'il y en a au moins un.
                match fil {
                    Ok(fil) => lances.push(fil),
                    Err(_) => break,
                }
            }
            drop(envoi);
            let resultat = loop {
                match arrivages.recv_timeout(Duration::from_millis(50)) {
                    Ok(fini) => {
                        if let Err(erreur) = recolte.recevoir(fini) {
                            break Err(erreur);
                        }
                    }
                    Err(RecvTimeoutError::Timeout) => {}
                    Err(RecvTimeoutError::Disconnected) => break Ok(()),
                }
                if let Some(pont) = recolte.evaluateur.pont() {
                    if let Err(erreur) = situe(pont.respirer(), e) {
                        break Err(erreur);
                    }
                }
            };
            chantier.plafond.store(0, Relaxed);
            for fil in lances {
                // Un fil arrêté net se voit à ses résultats manquants.
                let _ = fil.join();
            }
            resultat
        });
        resultat?;
        if recolte.valeurs.len() < nombre {
            let message = "une tâche s'est arrêtée sans donner de résultat";
            return Err(Erreur::nouvelle(Genre::Limite, message, e)
                .avec_aide("il manque peut-être de la mémoire : essayez avec moins de cœurs")
                .into());
        }
        Ok(Valeur::liste(recolte.valeurs))
    }
}
