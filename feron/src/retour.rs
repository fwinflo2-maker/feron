//! `tout ou rien` : si le bloc échoue, la mémoire redevient ce qu'elle était.
//!
//! Les variables de l'appel en cours sont copiées à l'entrée du bloc. Celles
//! qu'une autre fonction peut changer le sont à son `modifie`. Une collection
//! ou un objet n'est copié que juste avant sa première modification.

use crate::ast::{Adresse, Bloc, Variable};
use crate::erreurs::{Erreur, Etendue, Genre};
use crate::eval::{situe, Donnees, Evaluateur, Flux};
use crate::monde::Module;
use crate::raisons::{Histoire, Raison};
use crate::valeurs::{
    Case, Classe, Dico, Dictionnaire, Forme, Liste, Objet, Resultat, Table, Valeur,
};
use std::collections::hash_map::Entry;
use std::collections::{HashMap, HashSet};
use std::rc::Rc;

/// Contenu d'une valeur avant sa première modification dans le bloc.
enum Contenu {
    Liste(Rc<Liste>, Vec<Valeur>),
    Dictionnaire(Rc<Dictionnaire>, Dico),
    Objet(Rc<Objet>, Table),
    Classe(Rc<Classe>, Table),
    Module(Rc<Module>, Vec<Option<Valeur>>, Vec<Option<Rc<Raison>>>),
    /// Variable d'une fonction, partagée avec celles qu'elle contient.
    Case(Case, Option<Valeur>, Option<Rc<Raison>>),
    /// Liste ou dictionnaire de Python, puis sa copie.
    Python(Valeur, Valeur),
}

pub(crate) struct Garde {
    contenu: Contenu,
    histoire: Option<Histoire>,
}

/// Ce qu'un bloc a modifié, par adresse. La valeur gardée retient l'adresse :
/// aucune autre ne peut la prendre.
pub(crate) type Sauvegarde = HashMap<*const (), Garde>;

/// Variables que le bloc peut changer.
struct Photo {
    locales: Vec<Option<Valeur>>,
    cases: Vec<(Case, Option<Valeur>)>,
    globales: Option<Vec<Option<Valeur>>>,
    raisons: Option<Raisons>,
}

struct Raisons {
    locales: Vec<Option<Rc<Raison>>>,
    cases: Vec<Option<Rc<Raison>>>,
    globales: Vec<Option<Rc<Raison>>>,
}

impl Evaluateur {
    #[inline(never)]
    pub(crate) fn tout_ou_rien(&mut self, corps: &Bloc, e: Etendue) -> Resultat<Flux> {
        let photo = Box::new(self.photographier());
        let monde = self.monde.clone();
        monde.sauvegardes.borrow_mut().push(Sauvegarde::new());
        monde.changer_niveau(monde.niveau.get() + 1);
        let resultat = self.bloc(corps);
        monde.changer_niveau(monde.niveau.get() - 1);
        let gardes = monde.sauvegardes.borrow_mut().pop().unwrap_or_default();
        match resultat {
            Ok(flux) => {
                // Un bloc extérieur peut encore échouer : il reprend ce que
                // celui-ci a gardé.
                if let Some(exterieur) = monde.sauvegardes.borrow_mut().last_mut() {
                    for (adresse, garde) in gardes {
                        exterieur.entry(adresse).or_insert(garde);
                    }
                }
                Ok(flux)
            }
            Err(erreur) => {
                // La photo est plus ancienne que les gardes : elle passe après.
                let retablies = self.tout_retablir(gardes, e);
                self.developper(*photo);
                retablies?;
                Err(erreur)
            }
        }
    }

    /// Fait un travail, puis remet comme avant tout ce qu'il a modifié, qu'il
    /// ait réussi ou non.
    pub(crate) fn sans_trace<T>(
        &mut self,
        e: Etendue,
        travail: impl FnOnce(&mut Self) -> T,
    ) -> Resultat<T> {
        let monde = self.monde.clone();
        monde.sauvegardes.borrow_mut().push(Sauvegarde::new());
        monde.changer_niveau(monde.niveau.get() + 1);
        let resultat = travail(self);
        monde.changer_niveau(monde.niveau.get() - 1);
        let gardes = monde.sauvegardes.borrow_mut().pop().unwrap_or_default();
        self.tout_retablir(gardes, e)?;
        Ok(resultat)
    }

    fn tout_retablir(&mut self, gardes: Sauvegarde, e: Etendue) -> Resultat<()> {
        // Une valeur copiée ici, puis partie chez Python et modifiée là-bas, a
        // deux copies : la plus ancienne passe en dernier.
        let (python, feron): (Vec<_>, Vec<_>) = gardes
            .into_iter()
            .partition(|(_, g)| matches!(g.contenu, Contenu::Python(..)));
        for (adresse, garde) in python.into_iter().chain(feron) {
            self.monde.surveillance.prevenir(adresse);
            self.retablir(garde.contenu, e)?;
            if self.suivi.is_some() {
                self.monde
                    .histoires
                    .borrow_mut()
                    .retablir(adresse, garde.histoire);
            }
        }
        Ok(())
    }

    fn photographier(&self) -> Photo {
        // Sans `modifie`, seul le code d'un module, hors de toute fonction,
        // change ses variables. Tout appel en cours prend de la place ;
        // `locales`, lui, sert aussi aux calculs d'une boucle du module.
        let module = self.place == 0 || self.monde.emprunts.get();
        let raisons = self.suivi.as_ref().map(|s| {
            let histoires = self.monde.histoires.borrow();
            Raisons {
                locales: s.locales.get(self.base..).unwrap_or_default().to_vec(),
                cases: self.cases.iter().map(|c| histoires.case(c)).collect(),
                globales: match module {
                    true => histoires.globales(&self.module),
                    false => Vec::new(),
                },
            }
        });
        Photo {
            locales: self.locales[self.base..].to_vec(),
            cases: self
                .cases
                .iter()
                .map(|c| (c.clone(), c.borrow().clone()))
                .collect(),
            globales: module.then(|| self.module.globales.borrow().valeurs.clone()),
            raisons,
        }
    }

    fn developper(&mut self, photo: Photo) {
        self.locales.truncate(self.base);
        self.locales.extend(photo.locales);
        if let (Some(s), Some(raisons)) = (&mut self.suivi, photo.raisons) {
            s.locales.truncate(self.base);
            s.locales.resize(self.base, None);
            s.locales.extend(raisons.locales);
            let mut histoires = self.monde.histoires.borrow_mut();
            for (case, raison) in self.cases.iter().zip(raisons.cases) {
                histoires.changer_case(case, raison);
            }
            if photo.globales.is_some() {
                histoires.changer_globales(&self.module, raisons.globales);
            }
        }
        for (case, valeur) in photo.cases {
            let ancienne = case.replace(valeur);
            drop(ancienne);
        }
        if let Some(valeurs) = photo.globales {
            remettre(&self.module, valeurs);
        }
    }

    /// Garde une variable qu'une fonction annonce changer. Le module est gardé
    /// en entier, une seule fois par bloc.
    pub(crate) fn garder_variable(&mut self, variable: &Variable, e: Etendue) -> Resultat<()> {
        if self.monde.niveau.get() == 0 {
            return Ok(());
        }
        let Adresse::Partagee(rang) = variable.adresse else {
            let module = Valeur::Module(self.module.clone());
            return self.garder_contenu(&module, e).map(drop);
        };
        let case = self.cases[rang].clone();
        if let Some(sauvegarde) = self.monde.sauvegardes.borrow_mut().last_mut() {
            if let Entry::Vacant(place) = sauvegarde.entry(Rc::as_ptr(&case).cast()) {
                let valeur = case.borrow().clone();
                let raison = self.monde.histoires.borrow().case(&case);
                place.insert(Garde {
                    contenu: Contenu::Case(case, valeur, raison),
                    histoire: None,
                });
            }
        }
        Ok(())
    }

    /// À appeler avant de modifier le contenu de `v`.
    #[inline]
    pub(crate) fn garder(&mut self, v: &Valeur, e: Etendue) -> Resultat<()> {
        if !self.monde.attention.get() {
            return Ok(());
        }
        self.changer(v, e)
    }

    #[inline(never)]
    fn changer(&mut self, v: &Valeur, e: Etendue) -> Resultat<()> {
        self.prevenir(v);
        if self.monde.niveau.get() == 0 {
            return Ok(());
        }
        self.garder_ou_refuser(v, e)
    }

    /// Prévient les formules gardées que `v` change.
    fn prevenir(&self, v: &Valeur) {
        if let Some(adresse) = adresse_de(v) {
            self.monde.surveillance.prevenir(adresse);
        }
    }

    #[cold]
    #[inline(never)]
    fn garder_ou_refuser(&mut self, v: &Valeur, e: Etendue) -> Resultat<()> {
        if self.garder_contenu(v, e)? {
            return Ok(());
        }
        let (qui, aide) = match self.monde.question.get() {
            true => (
                "pourquoi",
                "une question ne change rien : rangez d'abord le résultat dans une variable",
            ),
            false => (
                "tout ou rien",
                "modifiez cet objet Python après le bloc, ou travaillez sur une copie",
            ),
        };
        let message = format!(
            "« {qui} » ne saurait pas remettre {} comme avant",
            v.article()
        );
        Err(Erreur::nouvelle(Genre::Type, message, e)
            .avec_aide(aide)
            .into())
    }

    /// Comme [`Evaluateur::garder`], pour un appel dont on ignore l'effet :
    /// un objet Python que Feron ne sait pas copier est laissé tel quel.
    #[inline]
    pub(crate) fn garder_si_possible(&mut self, v: &Valeur, e: Etendue) -> Resultat<()> {
        if self.monde.attention.get() {
            self.monde.surveillance.tout_oublier();
        }
        if self.monde.niveau.get() > 0 {
            self.garder_contenu(v, e)?;
        }
        Ok(())
    }

    /// À appeler avant de donner des valeurs à une fonction Python, dont on
    /// ignore ce qu'elle en fait : leur contenu est gardé, à toute profondeur.
    #[inline]
    pub(crate) fn garder_donnees(&mut self, d: &Donnees, e: Etendue) -> Resultat<()> {
        if self.monde.attention.get() {
            self.monde.surveillance.tout_oublier();
        }
        if self.monde.niveau.get() == 0 {
            return Ok(());
        }
        let nommes = d.nommes.iter().map(|(_, v)| v);
        self.garder_en_profondeur(d.positions.iter().chain(nommes).cloned().collect(), e)
    }

    #[cold]
    #[inline(never)]
    fn garder_en_profondeur(&mut self, mut reste: Vec<Valeur>, e: Etendue) -> Resultat<()> {
        // Une collection peut se contenir elle-même.
        let mut vues = HashSet::new();
        while let Some(v) = reste.pop() {
            let adresse = adresse_de(&v);
            if adresse.is_some_and(|a| !vues.insert(a)) {
                continue;
            }
            // Un module ou une classe se donne pour être employé, pas modifié.
            if let (Some(_), Valeur::Classe(_) | Valeur::Module(_)) = (adresse, &v) {
                continue;
            }
            if adresse.is_some() && !self.garder_contenu(&v, e)? {
                continue;
            }
            match (&v, v.ailleurs(), self.pont_de(&[&v])) {
                (Valeur::Objet(_), Some(x), Some(pont)) => {
                    reste.push(situe(pont.attribut(x, "__dict__"), e)?);
                }
                (_, Some(x), Some(pont)) => match situe(pont.forme(x, false), e)? {
                    Forme::Liste(valeurs) => reste.extend(valeurs),
                    Forme::Dictionnaire(paires) => reste.extend(paires.into_iter().map(|p| p.1)),
                    Forme::Texte(_) => {}
                },
                (Valeur::Liste(l), ..) => reste.extend(l.0.borrow().iter().cloned()),
                (Valeur::Tuple(t), ..) => reste.extend(t.0.iter().cloned()),
                (Valeur::Dictionnaire(d), ..) => {
                    reste.extend(d.0.borrow().paires().map(|(_, v)| v.clone()));
                }
                (Valeur::Objet(o), ..) => {
                    reste.extend(o.attributs.borrow().0.iter().map(|(_, v)| v.clone()));
                }
                _ => {}
            }
        }
        Ok(())
    }

    /// Faux si Feron ne sait pas copier cette valeur.
    #[inline(never)]
    fn garder_contenu(&mut self, v: &Valeur, e: Etendue) -> Resultat<bool> {
        // Le reste ne se modifie pas : l'opération dira elle-même pourquoi.
        let Some(adresse) = adresse_de(v) else {
            return Ok(true);
        };
        let deja = |s: &Vec<Sauvegarde>| s.last().is_some_and(|s| s.contains_key(&adresse));
        if deja(&self.monde.sauvegardes.borrow()) {
            return Ok(true);
        }
        let contenu = match (v, v.ailleurs(), self.pont_de(&[v])) {
            (_, Some(x), Some(pont))
                if matches!(v, Valeur::Objet(_)) || situe(pont.copiable(x), e)? =>
            {
                let espace = situe(pont.attribut(x, "__dict__"), e)?;
                let copie = situe(pont.methode(&espace, "copy", &[], &[]), e)?;
                Contenu::Python(espace, copie)
            }
            (_, Some(x), Some(pont)) => {
                if !matches!(x.nom_type().as_str(), "liste" | "dictionnaire") {
                    return Ok(false);
                }
                Contenu::Python(x.clone(), situe(pont.methode(x, "copy", &[], &[]), e)?)
            }
            (Valeur::Liste(l), ..) => Contenu::Liste(l.clone(), l.0.borrow().clone()),
            (Valeur::Dictionnaire(d), ..) => {
                Contenu::Dictionnaire(d.clone(), d.0.borrow().copier())
            }
            (Valeur::Objet(o), ..) => Contenu::Objet(o.clone(), o.attributs.borrow().clone()),
            (Valeur::Classe(c), ..) => Contenu::Classe(c.clone(), c.membres.borrow().clone()),
            (Valeur::Module(m), ..) => {
                let raisons = self.monde.histoires.borrow().globales(m);
                Contenu::Module(m.clone(), m.globales.borrow().valeurs.clone(), raisons)
            }
            _ => return Ok(true),
        };
        let histoire = self.monde.histoires.borrow().histoire(adresse);
        if let Some(sauvegarde) = self.monde.sauvegardes.borrow_mut().last_mut() {
            if let Entry::Vacant(place) = sauvegarde.entry(adresse) {
                place.insert(Garde { contenu, histoire });
            }
        }
        Ok(true)
    }

    fn retablir(&mut self, contenu: Contenu, e: Etendue) -> Resultat<()> {
        // Une valeur a pu déménager dans Python après avoir été copiée.
        match contenu {
            Contenu::Liste(l, avant) => match l.1.get() {
                Some(x) => self.remplir(x, Valeur::liste(avant), e)?,
                None => drop(l.0.replace(avant)),
            },
            Contenu::Dictionnaire(d, avant) => match d.1.get() {
                Some(x) => self.remplir(x, Valeur::dictionnaire(avant), e)?,
                None => drop(d.0.replace(avant)),
            },
            Contenu::Objet(o, avant) => match (o.ailleurs.get(), self.pont()) {
                (Some(x), Some(pont)) => {
                    let mut dico = Dico::default();
                    for (nom, valeur) in avant.0 {
                        let nom = Valeur::texte(&*nom);
                        dico.inserer(crate::operations::cle(&nom, e)?, nom, valeur);
                    }
                    let espace = situe(pont.attribut(x, "__dict__"), e)?;
                    self.remplir(&espace, Valeur::dictionnaire(dico), e)?;
                }
                _ => drop(o.attributs.replace(avant)),
            },
            Contenu::Classe(c, avant) => drop(c.membres.replace(avant)),
            Contenu::Module(m, avant, raisons) => {
                if self.suivi.is_some() {
                    let mut histoires = self.monde.histoires.borrow_mut();
                    histoires.changer_globales(&m, raisons);
                }
                remettre(&m, avant);
            }
            Contenu::Case(case, avant, raison) => {
                if self.suivi.is_some() {
                    self.monde
                        .histoires
                        .borrow_mut()
                        .changer_case(&case, raison);
                }
                let ancienne = case.replace(avant);
                drop(ancienne);
            }
            Contenu::Python(x, avant) => self.remplir(&x, avant, e)?,
        }
        Ok(())
    }

    /// Remplace le contenu d'une liste ou d'un dictionnaire de Python.
    fn remplir(&mut self, x: &Valeur, contenu: Valeur, e: Etendue) -> Resultat<()> {
        let completer = match x.nom_type().as_str() {
            "liste" => "extend",
            _ => "update",
        };
        self.methode_de(x, "clear", Donnees::default(), e)?;
        self.methode_de(x, completer, Donnees::simples(vec![contenu]), e)?;
        Ok(())
    }
}

/// Adresse d'une valeur que l'on peut modifier.
fn adresse_de(v: &Valeur) -> Option<*const ()> {
    Some(match (v, v.ailleurs()) {
        // La même liste, vue de Feron ou de Python, n'a qu'une adresse.
        (_, Some(Valeur::Externe(x))) => x.0.adresse(),
        (Valeur::Liste(l), _) => Rc::as_ptr(l).cast(),
        (Valeur::Dictionnaire(d), _) => Rc::as_ptr(d).cast(),
        (Valeur::Objet(o), _) => Rc::as_ptr(o).cast(),
        (Valeur::Classe(c), _) => Rc::as_ptr(c).cast(),
        (Valeur::Module(m), _) => Rc::as_ptr(m).cast(),
        _ => return None,
    })
}

/// Remet les variables d'un module. Celles apparues depuis perdent leur valeur.
fn remettre(module: &Module, mut valeurs: Vec<Option<Valeur>>) {
    let mut globales = module.globales.borrow_mut();
    valeurs.resize(globales.valeurs.len(), None);
    let anciennes = std::mem::replace(&mut globales.valeurs, valeurs);
    drop(globales);
    drop(anciennes);
}
