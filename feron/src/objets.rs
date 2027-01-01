//! Classes, objets, attributs, modules et erreurs du programme.

use crate::ast::{GenreMembre, Source};
use crate::erreurs::{Erreur, Etendue, Genre};
use crate::eval::{refus_isole, situe, Donnees, Evaluateur};
use crate::fournis;
use crate::internes::{proche, Interne, Methode};
use crate::langages::{Hote, Langage};
use crate::modele::{est_enumeration, Modele};
use crate::monde::{dossier_des_paquets, trouver, Module, Nommee, Pont};
use crate::valeurs::{partager, Classe, Resultat, Table, Valeur};
use std::cell::{OnceCell, RefCell};
use std::path::{Path, PathBuf};
use std::rc::Rc;
use Valeur::{Entier, Rien, Texte};

impl Evaluateur {
    /// `objet.nom`
    #[inline(never)]
    pub(crate) fn attribut(&mut self, objet: &Valeur, nom: &str, e: Etendue) -> Resultat<Valeur> {
        if let (Some(x), Some(pont)) = (objet.ailleurs(), self.pont_de(&[objet])) {
            return situe(pont.attribut(x, nom), e);
        }
        if let Some(resultat) = self.attribut_feron(objet, nom, e) {
            return resultat;
        }
        // Les valeurs simples ont les attributs que Python leur connaît.
        if let (Some(pont), false) = (
            self.pont(),
            matches!(
                objet,
                Valeur::Objet(_) | Valeur::Module(_) | Valeur::Parent(_)
            ),
        ) {
            return situe(pont.attribut(objet, nom), e);
        }
        Err(self.sans_attribut(objet, nom, e))
    }

    /// Attribut d'une valeur de Feron, s'il existe.
    fn attribut_feron(
        &mut self,
        objet: &Valeur,
        nom: &str,
        e: Etendue,
    ) -> Option<Resultat<Valeur>> {
        match objet {
            Valeur::Objet(o) => {
                if let Some(m) = &o.classe.modele {
                    if let Err(refus) = m.permettre(nom, self.modele.as_ref(), &self.module, e) {
                        return Some(Err(refus));
                    }
                }
                if let Some(v) = o.attributs.borrow().obtenir(nom) {
                    return Some(Ok(v.clone()));
                }
                if let Some(membre) = o.classe.membre(nom) {
                    return Some(self.lier_membre(membre, objet, &o.classe, e));
                }
                match nom {
                    "__class__" => Some(Ok(Valeur::Classe(o.classe.clone()))),
                    "message" if o.classe.genre.is_some() => {
                        Some(self.en_texte(objet, e).map(Valeur::texte))
                    }
                    _ => {
                        let secours = o.classe.membre("__getattr__")?;
                        let valeurs = vec![objet.clone(), Valeur::texte(nom)];
                        Some(self.appeler(&secours, Donnees::simples(valeurs), e))
                    }
                }
            }
            Valeur::Classe(c)
                if c.modele.as_ref().is_some_and(|m| {
                    m.permettre(nom, self.modele.as_ref(), &self.module, e)
                        .is_err()
                }) =>
            {
                let m = c.modele.as_ref()?;
                m.permettre(nom, self.modele.as_ref(), &self.module, e)
                    .err()
                    .map(Err)
            }
            Valeur::Classe(c) => match c.membre(nom) {
                Some(Valeur::Descripteur(d)) if d.0 == Interne::DeClasse => {
                    Some(Ok(Valeur::Methode(Rc::new((objet.clone(), d.1.clone())))))
                }
                Some(Valeur::Descripteur(d)) if d.0 == Interne::Statique => Some(Ok(d.1.clone())),
                Some(membre) => Some(Ok(membre)),
                None if nom == "__name__" => Some(Ok(Valeur::texte(&*c.nom))),
                None => None,
            },
            Valeur::Module(m) => {
                let valeur = m.globales.borrow().propre(nom).cloned()?;
                Some(match valeur {
                    Valeur::Formule(f) => self.calculer(&f, e),
                    valeur => Ok(valeur),
                })
            }
            Valeur::Parent(p) => {
                let (classe, origine) = match &**p {
                    (Valeur::Classe(classe), Valeur::Objet(o)) => (classe, &o.classe),
                    // Dans une méthode de classe, l'objet est la classe.
                    (Valeur::Classe(classe), Valeur::Classe(c)) => (classe, c),
                    _ => return None,
                };
                if let Some(m) = &origine.modele {
                    if let Err(refus) = m.permettre(nom, self.modele.as_ref(), &self.module, e) {
                        return Some(Err(refus));
                    }
                }
                let membre = origine
                    .lignee()
                    .skip_while(|c| !Rc::ptr_eq(c, classe))
                    .skip(1)
                    .find_map(|c| c.membres.borrow().obtenir(nom).cloned())?;
                Some(match (&p.1, &membre) {
                    (Valeur::Classe(_), Valeur::Descripteur(d)) if d.0 == Interne::DeClasse => {
                        Ok(Valeur::Methode(Rc::new((p.1.clone(), d.1.clone()))))
                    }
                    (Valeur::Classe(_), Valeur::Descripteur(d)) if d.0 == Interne::Statique => {
                        Ok(d.1.clone())
                    }
                    (Valeur::Classe(_), _) => Ok(membre),
                    _ => self.lier_membre(membre, &p.1, origine, e),
                })
            }
            Valeur::Fonction(f) if nom == "__name__" => Some(Ok(Valeur::texte(&*f.definition.nom))),
            _ => None,
        }
    }

    /// Ce que devient un membre de classe lu à travers un objet.
    fn lier_membre(
        &mut self,
        membre: Valeur,
        objet: &Valeur,
        classe: &Rc<Classe>,
        e: Etendue,
    ) -> Resultat<Valeur> {
        Ok(match &membre {
            Valeur::Fonction(_) => Valeur::Methode(Rc::new((objet.clone(), membre))),
            Valeur::Descripteur(d) => match d.0 {
                Interne::Propriete => {
                    let donnees = Donnees::simples(vec![objet.clone()]);
                    return self.appeler(&d.1, donnees, e);
                }
                Interne::DeClasse => {
                    Valeur::Methode(Rc::new((Valeur::Classe(classe.clone()), d.1.clone())))
                }
                _ => d.1.clone(),
            },
            _ => membre,
        })
    }

    fn sans_module(&self, chemin: &str, e: Etendue) -> Box<Erreur> {
        let aide = match self.monde.tache {
            Some(_) => {
                "une tâche n'a pas accès aux bibliothèques Python : appelez-les dans le programme"
                    .into()
            }
            None => format!(
                "créez {}.fe, ou installez Python pour utiliser ses bibliothèques",
                chemin.replace('.', "/")
            ),
        };
        let message = format!("le module « {chemin} » est introuvable");
        Erreur::nouvelle(Genre::Import, message, e)
            .avec_aide(aide)
            .into()
    }

    fn sans_attribut(&self, objet: &Valeur, nom: &str, e: Etendue) -> Box<Erreur> {
        if let Valeur::Module(m) = objet {
            if let Some(erreur) = self.reste_au_programme(m, nom, e) {
                return erreur;
            }
        }
        let mut connus: Vec<String> = Vec::new();
        let mut ajouter = |table: &Table| {
            let visibles = table.0.iter().filter(|(n, _)| !n.starts_with('·'));
            connus.extend(visibles.map(|(n, _)| n.to_string()));
        };
        if let Valeur::Objet(o) = objet {
            let regle = o.classe.modele.as_ref().and_then(|m| m.regle(nom));
            if regle.is_some_and(|r| r.genre == GenreMembre::Attribut) {
                return Erreur::nouvelle(
                    Genre::Attribut,
                    format!("« {nom} » n'a pas encore reçu de valeur"),
                    e,
                )
                .avec_aide(format!("donnez-la avant de la lire : soi.{nom} = ..."))
                .into();
            }
        }
        match objet {
            Valeur::Objet(o) => {
                ajouter(&o.attributs.borrow());
                o.classe.lignee().for_each(|c| ajouter(&c.membres.borrow()));
            }
            Valeur::Classe(c) => c.lignee().for_each(|c| ajouter(&c.membres.borrow())),
            Valeur::Parent(p) => {
                let abstraite = match &**p {
                    (_, Valeur::Objet(o)) => o
                        .classe
                        .modele
                        .as_ref()
                        .is_some_and(|m| m.regles.iter().any(|r| &*r.nom == nom && r.abstrait)),
                    _ => false,
                };
                if abstraite {
                    return Erreur::nouvelle(
                        Genre::Attribut,
                        format!("« {nom} » est abstraite : le parent n'en donne aucune version"),
                        e,
                    )
                    .into();
                }
                return self.sans_attribut(&p.1, nom, e);
            }
            Valeur::Module(m) => {
                connus.extend(m.globales.borrow().propres().map(str::to_string));
                let erreur = Erreur::nouvelle(
                    Genre::Attribut,
                    format!("le module {} ne contient pas « {nom} »", m.nom),
                    e,
                );
                return avec_proche(erreur, nom, &connus).into();
            }
            _ => {
                let erreur = Erreur::nouvelle(
                    Genre::Attribut,
                    format!("{} n'a pas d'attribut « {nom} »", objet.article()),
                    e,
                );
                return match Methode::depuis_nom(nom)
                    .map(Methode::nom)
                    .or_else(|| Methode::suggestion(nom))
                {
                    Some(methode) => erreur
                        .avec_aide(format!(
                            "une méthode s'appelle avec des parenthèses : .{methode}()"
                        ))
                        .into(),
                    None => erreur.into(),
                };
            }
        }
        let erreur = Erreur::nouvelle(
            Genre::Attribut,
            format!("{} n'a pas d'attribut « {nom} »", objet.article()),
            e,
        );
        avec_proche(erreur, nom, &connus).into()
    }

    /// `objet.nom = valeur`, ou `supprimer objet.nom` sans valeur.
    #[inline(never)]
    pub(crate) fn changer_attribut(
        &mut self,
        objet: &Valeur,
        nom: &Rc<str>,
        valeur: Option<Valeur>,
        e: Etendue,
    ) -> Resultat<()> {
        if let (Some(x), Some(pont)) = (objet.ailleurs(), self.pont_de(&[objet])) {
            self.garder(objet, e)?;
            return situe(pont.changer_attribut(x, nom, valeur.as_ref()), e);
        }
        self.garder(objet, e)?;
        if let Valeur::Module(m) = objet {
            if m.globales.borrow().constantes.contains(nom) {
                let message = format!("« {nom} » est une constante du module « {} »", m.nom);
                return Err(Erreur::nouvelle(Genre::Attribut, message, e)
                    .avec_aide("elle garde sa valeur ; donnez un autre nom à la vôtre")
                    .into());
            }
        }
        if let (Valeur::Module(m), Some(_)) = (objet, &valeur) {
            if let Some(Valeur::Formule(_)) = m.globales.borrow().propre(nom) {
                return Err(formule_fixe(nom, e));
            }
        }
        let retire = valeur.is_none();
        if let Some(modifier) = self.regler_changement(objet, nom, valeur.as_ref(), e)? {
            let valeurs = vec![objet.clone(), valeur.unwrap_or(Rien)];
            self.appeler(&modifier, Donnees::simples(valeurs), e)?;
            return Ok(());
        }
        let ancienne = match objet {
            Valeur::Objet(o) => {
                if matches!(o.classe.membre(nom), Some(Valeur::Descripteur(d)) if d.0 == Interne::Propriete)
                {
                    return Err(Erreur::nouvelle(
                        Genre::Attribut,
                        format!("« {nom} » est une propriété : elle se calcule, elle ne reçoit pas de valeur"),
                        e,
                    )
                    .into());
                }
                changer(&mut o.attributs.borrow_mut(), nom, valeur)
            }
            Valeur::Classe(c) if !c.fournie => changer(&mut c.membres.borrow_mut(), nom, valeur),
            Valeur::Module(m) => m.globales.borrow_mut().ranger(nom, valeur),
            Valeur::Fonction(_) if self.monde.pont.is_some() => {
                let pont = self.pont_requis("cet attribut", e)?;
                return situe(pont.changer_attribut(objet, nom, valeur.as_ref()), e);
            }
            autre => {
                return Err(Erreur::nouvelle(
                    Genre::Attribut,
                    format!("{} ne reçoit pas d'attribut", autre.article()),
                    e,
                )
                .into())
            }
        };
        if retire && ancienne.is_none() {
            return Err(self.sans_attribut(objet, nom, e));
        }
        drop(ancienne);
        Ok(())
    }

    /// Appelle la méthode `nom` d'une valeur quelconque.
    pub(crate) fn methode_de(
        &mut self,
        objet: &Valeur,
        nom: &str,
        donnees: Donnees,
        e: Etendue,
    ) -> Resultat<Valeur> {
        self.methode(objet, nom, None, donnees, e)
    }

    /// `objet.nom(...)` ; `connue` est la méthode de Feron qui porte ce nom.
    #[inline(never)]
    pub(crate) fn methode(
        &mut self,
        objet: &Valeur,
        nom: &str,
        connue: Option<Methode>,
        mut d: Donnees,
        e: Etendue,
    ) -> Resultat<Valeur> {
        if let (Some(x), Some(pont)) = (objet.ailleurs(), self.pont_de(&[objet])) {
            self.garder_si_possible(objet, e)?;
            self.garder_donnees(&d, e)?;
            return situe(pont.methode(x, nom, &d.positions, &d.nommes), e);
        }
        match objet {
            Valeur::Objet(o) => {
                // Cas courant : la fonction est appelée sans créer de méthode.
                if let Some(m) = &o.classe.modele {
                    m.permettre(nom, self.modele.as_ref(), &self.module, e)?;
                }
                if o.attributs.borrow().obtenir(nom).is_none() {
                    if let Some(membre @ Valeur::Fonction(_)) = o.classe.membre(nom) {
                        d.positions.insert(0, objet.clone());
                        return self.appeler(&membre, d, e);
                    }
                }
                let membre = self.attribut(objet, nom, e)?;
                self.appeler(&membre, d, e)
            }
            Valeur::Parent(p) => match self.attribut_feron(objet, nom, e) {
                Some(membre) => {
                    let membre = membre?;
                    self.appeler(&membre, d, e)
                }
                // La classe Erreur garde ce qu'on lui donne.
                None => match &p.1 {
                    Valeur::Objet(o) if nom == "__init__" => {
                        if o.classe.genre.is_some() {
                            let args = Valeur::tuple(d.positions);
                            let ancienne = o.attributs.borrow_mut().ranger(&"args".into(), args);
                            drop(ancienne);
                        }
                        Ok(Rien)
                    }
                    _ => Err(self.sans_attribut(objet, nom, e)),
                },
            },
            Valeur::Classe(_) | Valeur::Module(_) => {
                let membre = self.attribut(objet, nom, e)?;
                self.appeler(&membre, d, e)
            }
            _ => {
                if let Some(m) = connue {
                    if let Some(resultat) = self.methode_connue(objet, m, &d, e)? {
                        return Ok(resultat);
                    }
                }
                if let Some(pont) = self.pont() {
                    self.garder_si_possible(objet, e)?;
                    self.garder_donnees(&d, e)?;
                    return situe(pont.methode(objet, nom, &d.positions, &d.nommes), e);
                }
                let erreur = Erreur::nouvelle(
                    Genre::Type,
                    format!("{} n'a pas de méthode « {nom} »", objet.article()),
                    e,
                );
                Err(match Methode::suggestion(nom) {
                    Some(feron) if connue.is_none() => {
                        erreur.avec_aide(format!("écrivez .{feron}(...)"))
                    }
                    _ => erreur,
                }
                .into())
            }
        }
    }

    #[inline(never)]
    pub(crate) fn creer_classe(
        &mut self,
        nom: &Rc<str>,
        bases: Donnees,
        (membres, annotations): (Vec<Nommee>, Vec<Nommee>),
        modele: Option<Rc<Modele>>,
        e: Etendue,
    ) -> Resultat<Valeur> {
        let mut feron = Vec::new();
        for base in &bases.positions {
            match base {
                Valeur::Classe(c) if !base.est_ailleurs() => feron.push(c.clone()),
                _ => {}
            }
        }
        let membres = membres.into_iter().map(|(n, v)| (partager(&n), v));
        let membres = Table(membres.collect());
        if feron.len() < bases.positions.len() || !bases.nommes.is_empty() {
            let voulues: Vec<&Valeur> = bases.positions.iter().collect();
            let Some(pont) = self.pont_de(&voulues).or_else(|| self.pont()) else {
                let fautive = bases
                    .positions
                    .iter()
                    .find(|b| !matches!(b, Valeur::Classe(_)));
                let quoi = fautive.map_or("cette classe".into(), Valeur::article);
                return Err(Erreur::nouvelle(
                    Genre::Type,
                    format!("une classe s'appuie sur une autre classe, pas sur {quoi}"),
                    e,
                )
                .into());
            };
            let classe =
                pont.creer_classe(nom, &bases.positions, &bases.nommes, &membres, &annotations);
            return situe(classe, e);
        }
        let Some(ancetres) = Classe::ordonner(&feron) else {
            return Err(Erreur::nouvelle(
                Genre::Type,
                format!("les bases de la classe {nom} se contredisent"),
                e,
            )
            .into());
        };
        if let Some(m) = &modele {
            m.controler(&membres, &ancetres, e)?;
        }
        let classe = Rc::new(Classe {
            taille: Default::default(),
            fournie: false,
            modele,
            nom: nom.clone(),
            genre: ancetres.iter().find_map(|c| c.genre),
            bases: feron,
            ancetres,
            membres: RefCell::new(membres),
            annotations,
            ailleurs: OnceCell::new(),
        });
        if est_enumeration(&classe) {
            self.creer_les_membres(&classe, e)?;
        }
        Ok(Valeur::Classe(classe))
    }

    /// Crée un objet : `Compte("Awa", 100)`.
    #[inline(never)]
    pub(crate) fn instancier(
        &mut self,
        classe: &Rc<Classe>,
        mut d: Donnees,
        e: Etendue,
    ) -> Resultat<Valeur> {
        Self::creer_permis(classe, e)?;
        let mut attributs = Table::default();
        if classe.genre.is_some() {
            attributs.ranger(&"args".into(), Valeur::tuple(d.positions.clone()));
        }
        let objet = self.monde.objet(classe, attributs);
        if let Some(m) = &classe.modele {
            self.poser_les_attributs(m, &objet, e)?;
        }
        if let Some(creer) = classe.membre("__init__") {
            d.positions.insert(0, objet.clone());
            self.appeler(&creer, d, e).map_err(|mut erreur| {
                erreur.nommer_l_appel("__init__", &classe.nom);
                erreur
            })?;
        } else if classe.genre.is_none() && d.positions.len() + d.nommes.len() > 0 {
            return Err(Erreur::nouvelle(
                Genre::Type,
                format!("{}() n'attend aucune valeur", classe.nom),
                e,
            )
            .avec_aide("pour en recevoir, définissez : fonction __créer__(soi, ...):")
            .into());
        }
        if let Some(m) = &classe.modele {
            Self::verifier_complet(m, &objet, e)?;
        }
        Ok(objet)
    }

    /// `copier(v)` : un nouvel objet qui partage le contenu de l'ancien.
    pub(crate) fn copier(&mut self, v: &Valeur, e: Etendue) -> Resultat<Valeur> {
        if v.est_ailleurs() {
            return self.methode_de(v, "copy", Donnees::default(), e);
        }
        Ok(match v {
            // Un membre d'énumération n'existe qu'une fois.
            Valeur::Objet(o) if est_enumeration(&o.classe) => v.clone(),
            Valeur::Objet(o) => {
                let attributs = o.attributs.borrow().clone();
                self.monde.objet(&o.classe, attributs)
            }
            Valeur::Liste(l) => Valeur::liste(l.0.borrow().clone()),
            Valeur::Dictionnaire(d) => Valeur::dictionnaire(d.0.borrow().copier()),
            // Ce qui ne change jamais n'a pas besoin de copie.
            autre => autre.clone(),
        })
    }

    /// `est_un(v, type)` ; un tuple propose plusieurs types.
    pub(crate) fn est_un(&mut self, v: &Valeur, types: &Valeur, e: Etendue) -> Resultat<bool> {
        if let Valeur::Tuple(t) = types {
            for un in &t.0 {
                if self.est_un(v, un, e)? {
                    return Ok(true);
                }
            }
            return Ok(false);
        }
        if let Some(pont) = self.pont_de(&[v, types]) {
            let resultat = pont.interne(Interne::EstUn, &[v.clone(), types.clone()], &[]);
            let resultat = situe(resultat, e)?;
            return self.vrai(&resultat, e);
        }
        match (v, types) {
            (Valeur::Objet(o), Valeur::Classe(c)) => Ok(o.classe.descend_de(c)),
            (_, Valeur::Classe(_)) => Ok(false),
            (_, Valeur::Interne(i)) if i.est_type() => Ok(v.nom_type() == i.nom()),
            (_, Rien) => Ok(v.est_rien()),
            _ => Err(Erreur::nouvelle(
                Genre::Type,
                format!(
                    "est_un() attend une classe ou un type, pas {}",
                    types.article()
                ),
                e,
            )
            .into()),
        }
    }

    /// Vrai si `sauf types` traite cette erreur.
    pub(crate) fn correspond(
        &mut self,
        erreur: &Erreur,
        types: &Valeur,
        e: Etendue,
    ) -> Resultat<bool> {
        match types {
            Valeur::Tuple(t) => {
                for un in &t.0 {
                    if self.correspond(erreur, un, e)? {
                        return Ok(true);
                    }
                }
                Ok(false)
            }
            Valeur::Classe(c) if c.genre.is_some() => {
                if let Some(Valeur::Objet(o)) = erreur.exception.as_ref().map(|x| &x.valeur) {
                    if o.classe.descend_de(c) {
                        return Ok(true);
                    }
                }
                if c.fournie {
                    return Ok(&*c.nom == "Erreur" || c.genre == Some(erreur.genre));
                }
                match self.pont_de(&[types]) {
                    Some(pont) => situe(pont.correspond(erreur, types), e),
                    None => Ok(false),
                }
            }
            _ if types.est_ailleurs() => {
                let pont = match self.pont_de(&[types]) {
                    Some(pont) => pont,
                    None => self.pont_requis("cette classe", e)?,
                };
                situe(pont.correspond(erreur, types), e)
            }
            autre => Err(Erreur::nouvelle(
                Genre::Type,
                format!(
                    "« sauf » attend une classe d'erreur, pas {}",
                    autre.article()
                ),
                e,
            )
            .avec_aide("par exemple : sauf ErreurValeur comme e:")
            .into()),
        }
    }

    /// Erreur signalée par `échouer(...)`.
    pub(crate) fn echouer(&mut self, v: Option<&Valeur>, e: Etendue) -> Box<Erreur> {
        let Some(v) = v else {
            return match self.traitees.last() {
                Some(erreur) => erreur.clone().into(),
                None => Erreur::nouvelle(Genre::Programme, "échouer() a besoin d'un message", e)
                    .avec_aide("sans message, échouer() ne s'emploie que dans un bloc « sauf »")
                    .into(),
            };
        };
        if let (Some(x), Some(pont)) = (v.ailleurs(), self.pont_de(&[v])) {
            let mut erreur = pont.lever(x);
            erreur.situer(e);
            return erreur;
        }
        let cree = match v {
            Valeur::Classe(c) if c.genre.is_some() => {
                match self.instancier(c, Donnees::default(), e) {
                    Ok(objet) => objet,
                    Err(erreur) => return erreur,
                }
            }
            autre => autre.clone(),
        };
        let message = match self.en_texte(&cree, e) {
            Ok(message) => message,
            Err(erreur) => return erreur,
        };
        match &cree {
            Valeur::Objet(o) if o.classe.genre.is_some() => {
                let genre = o.classe.genre.unwrap_or(Genre::Programme);
                let message = match message.as_str() {
                    "" => o.classe.nom.to_string(),
                    m if o.classe.fournie => m.to_string(),
                    m => format!("{} : {m}", o.classe.nom),
                };
                Erreur::nouvelle(genre, message, e)
                    .avec_exception(cree, None)
                    .into()
            }
            _ => Erreur::nouvelle(Genre::Programme, message, e).into(),
        }
    }

    pub(crate) fn entrer(&mut self, v: &Valeur, e: Etendue) -> Resultat<Valeur> {
        if let (Some(x), Some(pont)) = (v.ailleurs(), self.pont_de(&[v])) {
            return situe(pont.entrer(x), e);
        }
        // Vérifié avant d'entrer : la ressource ouverte ne pourrait pas se fermer.
        let fermable = !matches!(v, Valeur::Objet(o) if o.classe.membre("__exit__").is_none());
        let ouverte = match fermable {
            true => self.appeler_speciale(v, "__enter__", &[], e),
            false => None,
        };
        ouverte.unwrap_or_else(|| {
            Err(Erreur::nouvelle(
                Genre::Type,
                format!("« avec » ne s'emploie pas avec {}", v.article()),
                e,
            )
            .avec_aide("il attend un objet qui a les méthodes __entrer__ et __sortir__")
            .into())
        })
    }

    pub(crate) fn sortir(
        &mut self,
        v: &Valeur,
        erreur: Option<&Erreur>,
        e: Etendue,
    ) -> Resultat<bool> {
        if let (Some(x), Some(pont)) = (v.ailleurs(), self.pont_de(&[v])) {
            return situe(pont.sortir(x, erreur), e);
        }
        let valeurs = match erreur {
            None => [Rien, Rien, Rien],
            Some(erreur) => {
                let valeur = match &erreur.exception {
                    Some(exception) => exception.valeur.clone(),
                    None => Valeur::texte(erreur.message.as_str()),
                };
                [Valeur::texte(erreur.genre.to_string()), valeur, Rien]
            }
        };
        match self.appeler_speciale(v, "__exit__", &valeurs, e) {
            Some(resultat) => {
                let resultat = resultat?;
                self.vrai(&resultat, e)
            }
            None => Ok(false),
        }
    }

    /// `importer a.b` donne `a` ; avec « comme », il donne `a.b`.
    pub(crate) fn importer(&mut self, chemin: &str, dernier: bool, e: Etendue) -> Resultat<Valeur> {
        if let Some(module) = self.module_feron(chemin, e)? {
            if dernier || !chemin.contains('.') {
                return Ok(module);
            }
            let premier = chemin.split('.').next().unwrap_or_default();
            if let Some(premier) = self.module_feron(premier, e)? {
                return Ok(premier);
            }
        }
        if let Some((langage, reste)) = self.langage(chemin) {
            let hote = self.hote(langage, e)?;
            let charge = match reste {
                "" => None,
                reste => Some(situe(hote.importer(reste), e)?),
            };
            let racine = || hote.racine().unwrap_or(Rien);
            return Ok(charge.filter(|_| dernier).unwrap_or_else(racine));
        }
        let Some(pont) = self.pont() else {
            if self.monde.isole {
                return Err(refus_isole(&format!("le module « {chemin} »"), e));
            }
            return Err(self.sans_module(chemin, e));
        };
        let module = situe(pont.importer(chemin), e)?;
        match chemin.split_once('.') {
            Some((premier, _)) if !dernier => situe(pont.importer(premier), e),
            _ => Ok(module),
        }
    }

    pub(crate) fn importer_depuis(
        &mut self,
        chemin: &str,
        nom: &str,
        e: Etendue,
    ) -> Resultat<Valeur> {
        if let Some(module) = self.module_feron(chemin, e)? {
            // Une variable `toujours` reste vivante dans le module qui l'importe.
            if let Valeur::Module(m) = &module {
                let formule = m.globales.borrow().propre(nom).cloned();
                if let Some(formule @ Valeur::Formule(_)) = formule {
                    return Ok(formule);
                }
            }
            if let Some(valeur) = self.attribut_feron(&module, nom, e) {
                return valeur;
            }
            if let Some(module) = self.module_feron(&format!("{chemin}.{nom}"), e)? {
                return Ok(module);
            }
            let mut erreur = self.sans_attribut(&module, nom, e);
            erreur.genre = Genre::Import;
            return Err(erreur);
        }
        if let Some((langage, reste)) = self.langage(chemin) {
            return situe(self.hote(langage, e)?.depuis(reste, nom), e);
        }
        match self.pont() {
            Some(pont) => situe(pont.depuis(chemin, nom), e),
            None if self.monde.isole => Err(refus_isole(&format!("le module « {chemin} »"), e)),
            None => Err(self.sans_module(chemin, e)),
        }
    }

    fn langage<'c>(&self, chemin: &'c str) -> Option<(Langage, &'c str)> {
        Langage::du_module(chemin, self.monde.racine.as_deref())
    }

    /// Le programme de ce langage, lancé à son premier import.
    fn hote(&self, langage: Langage, e: Etendue) -> Resultat<Rc<Hote>> {
        if self.monde.isole {
            return Err(refus_isole(
                &format!("une bibliothèque {}", langage.nom()),
                e,
            ));
        }
        if !self.monde.langages_permis {
            let message = format!("une bibliothèque {} ne se rejoue pas", langage.nom());
            return Err(Erreur::nouvelle(Genre::Import, message, e)
                .avec_aide("lancez ce programme sans --enregistrer ni --rejouer")
                .into());
        }
        let connu = self.monde.langages.borrow().get(&langage).cloned();
        if let Some(hote) = connu {
            return Ok(hote);
        }
        let hote = situe(Hote::lancer(langage, &self.monde), e)?;
        self.monde
            .langages
            .borrow_mut()
            .insert(langage, hote.clone());
        Ok(hote)
    }

    /// Module écrit en Feron, exécuté à son premier import.
    fn module_feron(&mut self, chemin: &str, e: Etendue) -> Resultat<Option<Valeur>> {
        if let Some(module) = self.monde.modules.borrow().get(chemin) {
            return Ok(Some(Valeur::Module(module.clone())));
        }
        let programme = self.monde.programme.get().map(PathBuf::as_path);
        let Some(fichier) = trouver(self.monde.racine.as_deref(), programme, chemin) else {
            return Ok(None);
        };
        let parent = match chemin.rsplit_once('.') {
            Some((parent, nom)) => match self.module_feron(parent, e)? {
                Some(module) => Some((module, nom)),
                None => return Ok(None),
            },
            None => None,
        };
        let module = self.monde.module(chemin);
        self.monde
            .modules
            .borrow_mut()
            .insert(chemin.to_string(), module.clone());
        if let Some(fichier) = fichier {
            if let Err(erreur) = self.executer_module(&module, &fichier, e) {
                self.monde.modules.borrow_mut().remove(chemin);
                return Err(erreur);
            }
        }
        let module = Valeur::Module(module);
        if let Some((Valeur::Module(parent), nom)) = parent {
            let ancienne = parent
                .globales
                .borrow_mut()
                .ranger(&nom.into(), Some(module.clone()));
            drop(ancienne);
        }
        Ok(Some(module))
    }

    pub(crate) fn executer_module(
        &mut self,
        module: &Rc<Module>,
        fichier: &Path,
        e: Etendue,
    ) -> Resultat<()> {
        let illisible = |cause: String| {
            let nom = fichier.display();
            Erreur::nouvelle(
                Genre::Fichier,
                format!("impossible de lire « {nom} » ({cause})"),
                e,
            )
        };
        let octets = fournis::lire(fichier).map_err(|cause| illisible(cause.to_string()))?;
        let texte = String::from_utf8(octets)
            .map_err(|_| illisible("il n'est pas encodé en UTF-8".into()))?;
        let racine = self.monde.racine.as_deref();
        let nom = if let Some(fourni) = fournis::module(fichier) {
            for (nom, fonction) in fournis::natives(fourni) {
                let mut globales = module.globales.borrow_mut();
                globales.natives.insert(nom.into());
                globales.ranger(&nom.into(), Some(Valeur::Interne(fonction)));
            }
            format!("{fourni}.fe (fourni avec Feron)")
        } else if let Some(court) = racine.and_then(|r| fichier.strip_prefix(r).ok()) {
            court.display().to_string()
        } else {
            let paquets = racine.and_then(dossier_des_paquets);
            let projet = paquets.as_deref().and_then(Path::parent);
            let court = projet.and_then(|p| fichier.strip_prefix(p).ok());
            court.unwrap_or(fichier).display().to_string()
        };
        let source = Rc::new(Source { nom, texte });
        let nom = Valeur::texte(fichier.to_string_lossy());
        module
            .globales
            .borrow_mut()
            .ranger(&"__file__".into(), Some(nom));
        let mut interroge = false;
        let mut resultat = None;
        let mut lire = || {
            resultat = Some(crate::analyser(&source.texte).map(|mut programme| {
                let mut globales = module.globales.borrow_mut();
                interroge = crate::portee::resoudre(&mut programme, &source, &mut globales);
                programme
            }));
        };
        match self.pont() {
            Some(pont) => pont.relayer(&mut lire),
            None => lire(),
        }
        if interroge {
            self.monde.observer.set(true);
        }
        let resultat = resultat
            .unwrap_or_else(|| Err(illisible("la mémoire manque".into())))
            .and_then(|programme| {
                let mut evaluateur = Evaluateur::nouveau(self.monde.clone(), module.clone());
                evaluateur.suivre(&source);
                evaluateur.programme(&programme).map(drop)
            });
        resultat.map_err(|mut erreur| {
            // Une erreur du module montre le texte du module.
            erreur.trace_dans(&source);
            erreur.into()
        })
    }

    pub(crate) fn quitter(&mut self, v: &Valeur, e: Etendue) -> Box<Erreur> {
        let code = match v {
            Entier(n) => *n,
            Rien => 0,
            Texte(_) => 1,
            _ => 1,
        };
        Erreur::nouvelle(Genre::Interruption, "quitter() a été appelé", e)
            .avec_exception(Entier(code), None)
            .into()
    }
}

fn changer(table: &mut Table, nom: &Rc<str>, valeur: Option<Valeur>) -> Option<Valeur> {
    match valeur {
        Some(valeur) => table.ranger(nom, valeur),
        None => table.retirer(nom),
    }
}

pub(crate) fn formule_fixe(nom: &str, e: Etendue) -> Box<Erreur> {
    Erreur::nouvelle(
        Genre::Type,
        format!("« {nom} » suit toujours sa formule : il ne reçoit pas d'autre valeur"),
        e,
    )
    .avec_aide(format!(
        "changez les valeurs dont il dépend, ou redonnez-lui une formule : toujours {nom} = ..."
    ))
    .into()
}

fn avec_proche(erreur: Erreur, nom: &str, connus: &[String]) -> Erreur {
    match proche(nom, connus.iter().map(String::as_str)) {
        Some(proche) => erreur.avec_aide(format!("vouliez-vous écrire « {proche} » ?")),
        None => erreur,
    }
}
