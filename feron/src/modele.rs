//! Règles des classes : attributs annoncés, visibilité, classes abstraites et
//! finales, interfaces.
//!
//! Une classe sans déclaration n'a pas de modèle : elle garde le comportement
//! et la vitesse d'avant. Le modèle réunit aussi les règles héritées, pour
//! qu'un accès n'ait qu'un seul endroit à lire.

use crate::annotations::Type;
use crate::ast::{
    nom_de_depart, nom_de_modification, Declaration, DefinitionClasse, GenreMembre, NatureClasse,
    Place, Visibilite,
};
use crate::erreurs::{Erreur, Etendue, Genre};
use crate::eval::{Donnees, Evaluateur};
use crate::internes::Interne;
use crate::monde::Module;
use crate::parser::nom_affiche;
use crate::valeurs::{Classe, Liste, Resultat, Table, Valeur};
use std::collections::HashMap;
use std::rc::Rc;

pub struct Regle {
    /// Nom du membre caché qui donne la valeur de départ.
    depart: Rc<str>,
    pub nom: Rc<str>,
    pub genre: GenreMembre,
    pub visibilite: Visibilite,
    pub constant: bool,
    pub partage: bool,
    pub abstrait: bool,
    pub finale: bool,
    pub defaut: bool,
    parametres: usize,
    type_: Option<Type>,
    /// Classe qui déclare le membre.
    classe: Rc<str>,
    marque: Rc<()>,
    module: Rc<str>,
}

pub struct Modele {
    pub nom: Rc<str>,
    pub nature: NatureClasse,
    /// Règles de la classe, puis celles de ses ancêtres.
    pub regles: Vec<Rc<Regle>>,
    /// Marques de la classe et de ses ancêtres ; la sienne vient en premier.
    marques: Vec<Rc<()>>,
    /// Nombre de règles que la classe déclare elle-même.
    propres: usize,
    /// Une règle au moins limite l'accès.
    restreint: bool,
    /// Un ancêtre a un membre privé : la classe elle-même n'y accède pas.
    prive_ailleurs: bool,
    /// Un attribut est annoncé : les autres sont refusés.
    pub ferme: bool,
}

/// Règle prête à changer de fil : ses marques sont des numéros.
struct CopieRegle {
    nom: String,
    genre: GenreMembre,
    visibilite: Visibilite,
    constant: bool,
    partage: bool,
    abstrait: bool,
    finale: bool,
    defaut: bool,
    parametres: usize,
    type_: Option<Type>,
    classe: String,
    marque: usize,
    module: String,
}

/// Modèle prêt à changer de fil.
pub(crate) struct CopieModele {
    nom: String,
    nature: NatureClasse,
    regles: Vec<CopieRegle>,
    marques: Vec<usize>,
    propres: usize,
    restreint: bool,
    prive_ailleurs: bool,
    ferme: bool,
}

/// Marques recréées dans une tâche, selon leur numéro d'origine. Deux modèles
/// qui en partageaient une la partagent toujours.
pub(crate) type Marques = HashMap<usize, Rc<()>>;

impl Modele {
    pub(crate) fn emporter(&self) -> CopieModele {
        let numero = |marque: &Rc<()>| Rc::as_ptr(marque) as usize;
        let regle = |r: &Rc<Regle>| CopieRegle {
            nom: r.nom.to_string(),
            genre: r.genre,
            visibilite: r.visibilite,
            constant: r.constant,
            partage: r.partage,
            abstrait: r.abstrait,
            finale: r.finale,
            defaut: r.defaut,
            parametres: r.parametres,
            type_: r.type_.clone(),
            classe: r.classe.to_string(),
            marque: numero(&r.marque),
            module: r.module.to_string(),
        };
        CopieModele {
            nom: self.nom.to_string(),
            nature: self.nature,
            regles: self.regles.iter().map(regle).collect(),
            marques: self.marques.iter().map(numero).collect(),
            propres: self.propres,
            restreint: self.restreint,
            prive_ailleurs: self.prive_ailleurs,
            ferme: self.ferme,
        }
    }

    pub(crate) fn retrouver(copie: &CopieModele, marques: &mut Marques) -> Rc<Modele> {
        let mut marque = |numero: usize| marques.entry(numero).or_default().clone();
        let regle = |r: &CopieRegle| {
            Rc::new(Regle {
                depart: nom_de_depart(&r.nom),
                nom: r.nom.as_str().into(),
                genre: r.genre,
                visibilite: r.visibilite,
                constant: r.constant,
                partage: r.partage,
                abstrait: r.abstrait,
                finale: r.finale,
                defaut: r.defaut,
                parametres: r.parametres,
                type_: r.type_.clone(),
                classe: r.classe.as_str().into(),
                marque: marque(r.marque),
                module: r.module.as_str().into(),
            })
        };
        Rc::new(Modele {
            nom: copie.nom.as_str().into(),
            nature: copie.nature,
            regles: copie.regles.iter().map(regle).collect(),
            marques: copie.marques.iter().map(|m| marque(*m)).collect(),
            propres: copie.propres,
            restreint: copie.restreint,
            prive_ailleurs: copie.prive_ailleurs,
            ferme: copie.ferme,
        })
    }
}

fn erreur(genre: Genre, message: String, e: Etendue, aide: &str) -> Box<Erreur> {
    let erreur = Erreur::nouvelle(genre, message, e);
    match aide {
        "" => erreur,
        aide => erreur.avec_aide(aide),
    }
    .into()
}

impl Modele {
    pub fn regle(&self, nom: &str) -> Option<&Rc<Regle>> {
        self.regles.iter().find(|r| &*r.nom == nom)
    }

    /// Vrai si les deux modèles posent les mêmes règles.
    pub(crate) fn declare_comme(&self, autre: &Modele) -> bool {
        let regle = |r: &Rc<Regle>| {
            (
                (r.nom.clone(), r.genre, r.visibilite, r.constant, r.partage),
                (r.abstrait, r.finale, r.defaut, r.parametres),
                r.type_.clone(),
            )
        };
        self.nature == autre.nature
            && (self.regles.iter().map(regle)).eq(autre.regles.iter().map(regle))
    }

    /// Attributs que chaque objet possède, ancêtres d'abord.
    pub fn attributs(&self) -> impl Iterator<Item = &Rc<Regle>> {
        self.regles
            .iter()
            .rev()
            .filter(|r| r.genre == GenreMembre::Attribut && !r.partage)
    }

    /// Prépare le modèle d'une classe avant d'exécuter son corps : ses
    /// fonctions doivent savoir à qui elles appartiennent.
    pub(crate) fn preparer(
        d: &DefinitionClasse,
        bases: &Donnees,
        module: &Module,
        e: Etendue,
    ) -> Resultat<Option<Rc<Modele>>> {
        let nom = &d.definition.nom;
        let feron: Vec<&Rc<Classe>> = bases
            .positions
            .iter()
            .filter_map(|b| match b {
                Valeur::Classe(c) if !b.est_ailleurs() => Some(c),
                _ => None,
            })
            .collect();
        let premiere_interface = bases.positions.len().saturating_sub(d.interfaces);
        for (rang, base) in bases.positions.iter().enumerate() {
            let nature = match base {
                Valeur::Classe(c) => c
                    .modele
                    .as_ref()
                    .map_or(NatureClasse::Ordinaire, |m| m.nature),
                _ => NatureClasse::Ordinaire,
            };
            let base = match base {
                Valeur::Classe(c) => c.nom.to_string(),
                autre => autre.article(),
            };
            if rang >= premiere_interface && nature != NatureClasse::Interface {
                return Err(erreur(
                    Genre::Type,
                    format!("« respecte » attend une interface, et {base} n'en est pas une"),
                    e,
                    "pour reprendre les membres d'une classe, écrivez : hérite de",
                ));
            }
            if rang < premiere_interface
                && nature == NatureClasse::Interface
                && d.nature != NatureClasse::Interface
            {
                return Err(erreur(
                    Genre::Type,
                    format!("{base} est une interface : la classe {nom} n'en hérite pas"),
                    e,
                    &format!("écrivez : classe {nom} respecte {base}:"),
                ));
            }
            if d.nature == NatureClasse::Interface && nature != NatureClasse::Interface {
                return Err(erreur(
                    Genre::Type,
                    format!("l'interface {nom} ne peut s'appuyer que sur d'autres interfaces"),
                    e,
                    "",
                ));
            }
            if nature == NatureClasse::Enumeration {
                return Err(erreur(
                    Genre::Type,
                    format!("{base} est une énumération : {nom} ne peut pas en hériter"),
                    e,
                    "sa liste de membres est fermée ; écrivez une autre énumération",
                ));
            }
            if nature == NatureClasse::Finale {
                return Err(erreur(
                    Genre::Type,
                    format!("{base} est une classe finale : {nom} ne peut pas en hériter"),
                    e,
                    "gardez-en un objet dans un attribut, ou retirez « finale »",
                ));
            }
        }
        let herites: Vec<&Rc<Modele>> = feron.iter().filter_map(|c| c.modele.as_ref()).collect();
        if d.declarations.is_empty() && d.nature == NatureClasse::Ordinaire && herites.is_empty() {
            return Ok(None);
        }
        if feron.len() < bases.positions.len() || !bases.nommes.is_empty() {
            return Err(erreur(
                Genre::Type,
                format!("la classe {nom} ne peut pas s'appuyer sur une classe Python"),
                e,
                "les membres déclarés et les interfaces sont gardés par Feron ; retirez-les, ou écrivez une classe simple",
            ));
        }
        let marque = Rc::new(());
        let mut regles: Vec<Rc<Regle>> = Vec::new();
        // Une propriété et sa modification s'annoncent séparément ; la règle
        // est la même.
        for r in &d.declarations {
            let ancienne = herites.iter().find_map(|m| m.regle(&r.nom));
            regle_compatible(nom, r, ancienne)?;
            if regles.iter().any(|x| x.nom == r.nom) {
                continue;
            }
            let heritee = ancienne.map(|a| a.visibilite);
            regles.push(Rc::new(Regle {
                depart: nom_de_depart(&r.nom),
                nom: r.nom.clone(),
                genre: r.genre,
                visibilite: r.visibilite.or(heritee).unwrap_or_default(),
                constant: r.constant,
                partage: r.partage,
                abstrait: r.abstrait,
                finale: r.finale,
                defaut: r.defaut,
                parametres: r.parametres,
                type_: r.type_.clone(),
                classe: nom.clone(),
                marque: match ancienne {
                    // Un membre protégé reste celui de la première classe.
                    Some(a) if a.visibilite == Visibilite::Protegee => a.marque.clone(),
                    _ => marque.clone(),
                },
                module: module.nom.clone(),
            }));
        }
        let propres = regles.len();
        for m in &herites {
            for r in &m.regles {
                if regles[..propres].iter().all(|x| x.nom != r.nom)
                    && !regles[propres..].iter().any(|x| Rc::ptr_eq(x, r))
                {
                    regles.push(r.clone());
                }
            }
        }
        let mut marques = vec![marque.clone()];
        for m in &herites {
            for autre in &m.marques {
                if !marques.iter().any(|x| Rc::ptr_eq(x, autre)) {
                    marques.push(autre.clone());
                }
            }
        }
        Ok(Some(Rc::new(Modele {
            nom: nom.clone(),
            nature: d.nature,
            restreint: regles.iter().any(|r| r.visibilite != Visibilite::Publique),
            prive_ailleurs: regles[propres..]
                .iter()
                .any(|r| r.visibilite == Visibilite::Privee),
            ferme: regles
                .iter()
                .any(|r| r.genre == GenreMembre::Attribut && !r.partage),
            regles,
            marques,
            propres,
        })))
    }

    /// Contrôle les membres que la classe a vraiment définis.
    pub(crate) fn controler(
        &self,
        membres: &Table,
        lignee: &[Rc<Classe>],
        e: Etendue,
    ) -> Resultat<()> {
        for (nom, _) in &membres.0 {
            // Un membre ordinaire peut en redéfinir un que l'ancêtre protège.
            let Some(rang) = self.regles.iter().position(|r| r.nom == *nom) else {
                continue;
            };
            let regle = &self.regles[rang];
            let ailleurs = rang >= self.propres;
            if ailleurs && regle.visibilite == Visibilite::Privee {
                return Err(erreur(
                    Genre::Attribut,
                    format!("« {nom} » est déjà un membre privé de {}", regle.classe),
                    e,
                    "choisissez un autre nom",
                ));
            }
            if ailleurs && regle.finale {
                return Err(finale(nom, &regle.classe, e));
            }
        }
        let trouver = |nom: &str| {
            membres.obtenir(nom).cloned().or_else(|| {
                lignee
                    .iter()
                    .find_map(|c| c.membres.borrow().obtenir(nom).cloned())
            })
        };
        let mut manquants = Vec::new();
        for regle in self.regles.iter().filter(|r| r.abstrait) {
            let donnee = self
                .regles
                .iter()
                .any(|r| r.nom == regle.nom && !r.abstrait && r.genre == GenreMembre::Attribut);
            match trouver(&regle.nom) {
                None if donnee && regle.genre == GenreMembre::Propriete => {}
                None => manquants.push(format!("{}()", nom_affiche(&regle.nom))),
                Some(membre) => {
                    if let Some(message) = differe(regle, &membre) {
                        return Err(erreur(
                            Genre::Type,
                            format!("{}.{message}", self.nom),
                            e,
                            &format!("{} l'annonce ainsi : {}", regle.classe, regle.annonce()),
                        ));
                    }
                }
            }
        }
        if !manquants.is_empty()
            && !matches!(
                self.nature,
                NatureClasse::Abstraite | NatureClasse::Interface
            )
        {
            manquants.dedup();
            return Err(erreur(
                Genre::Type,
                format!(
                    "la classe {} doit définir {}",
                    self.nom,
                    manquants.join(", ")
                ),
                e,
                &format!("ou écrivez : classe abstraite {}:", self.nom),
            ));
        }
        Ok(())
    }

    /// Erreur si le code en cours n'a pas le droit d'employer ce membre.
    #[inline]
    pub(crate) fn permettre(
        self: &Rc<Self>,
        nom: &str,
        ici: Option<&Rc<Modele>>,
        module: &Module,
        e: Etendue,
    ) -> Resultat<()> {
        if !self.restreint || !self.prive_ailleurs && ici.is_some_and(|ici| Rc::ptr_eq(ici, self)) {
            return Ok(());
        }
        self.juger(nom, ici, module, e)
    }

    #[inline(never)]
    fn juger(
        &self,
        nom: &str,
        ici: Option<&Rc<Modele>>,
        module: &Module,
        e: Etendue,
    ) -> Resultat<()> {
        let Some(regle) = self.regle(nom) else {
            return Ok(());
        };
        let (permis, qualite, qui) = match regle.visibilite {
            Visibilite::Publique => return Ok(()),
            Visibilite::Interne => (
                regle.module == module.nom,
                "interne",
                match &*regle.module {
                    "__main__" => "le programme qui le déclare".to_string(),
                    nom => format!("le module {nom}"),
                },
            ),
            Visibilite::Protegee => (
                ici.is_some_and(|m| m.marques.iter().any(|x| Rc::ptr_eq(x, &regle.marque))),
                "protégé",
                format!("la classe {} et ses héritières", regle.classe),
            ),
            Visibilite::Privee => (
                ici.is_some_and(|m| Rc::ptr_eq(&m.marques[0], &regle.marque)),
                "privé",
                format!("la classe {}", regle.classe),
            ),
        };
        if permis {
            return Ok(());
        }
        let (accord, pronom) = match (regle.genre, qualite) {
            (GenreMembre::Attribut, _) => ("", "il"),
            (_, "interne") => ("", "elle"),
            _ => ("e", "elle"),
        };
        Err(erreur(
            Genre::Attribut,
            format!("« {nom} » est {qualite}{accord} : {pronom} ne s'emploie que dans {qui}"),
            e,
            "passez par une fonction publique de l'objet",
        ))
    }
}

fn finale(nom: &str, classe: &str, e: Etendue) -> Box<Erreur> {
    erreur(
        Genre::Type,
        format!(
            "« {} » est une fonction finale de {classe} : elle ne se redéfinit pas",
            nom_affiche(nom)
        ),
        e,
        "choisissez un autre nom",
    )
}

/// Une déclaration ne contredit pas celle dont elle hérite.
fn regle_compatible(classe: &str, r: &Declaration, ancienne: Option<&Rc<Regle>>) -> Resultat<()> {
    let Some(a) = ancienne else { return Ok(()) };
    let refuser = |message: String, aide: &str| Err(erreur(Genre::Type, message, r.etendue, aide));
    if a.visibilite == Visibilite::Privee {
        return refuser(
            format!("« {} » est déjà un membre privé de {}", r.nom, a.classe),
            "choisissez un autre nom",
        );
    }
    if a.finale {
        return Err(finale(&r.nom, &a.classe, r.etendue));
    }
    if r.visibilite.is_some_and(|v| v != a.visibilite) {
        return refuser(
            format!(
                "{classe} ne peut pas changer la visibilité de « {} », fixée par {}",
                r.nom, a.classe
            ),
            "retirez ce mot : la visibilité est héritée",
        );
    }
    if a.constant && r.genre == GenreMembre::Attribut {
        return refuser(
            format!("« {} » est un attribut constant de {}", r.nom, a.classe),
            "donnez-lui sa valeur dans le constructeur",
        );
    }
    Ok(())
}

impl Regle {
    /// Erreur si la valeur n'est pas du type annoncé.
    #[inline]
    fn verifier(&self, valeur: &Valeur, e: Etendue) -> Resultat<()> {
        match &self.type_ {
            Some(t) => t.exiger(valeur, |t| format!("« {} » est annoncé {t}", self.nom), e),
            None => Ok(()),
        }
    }

    fn annonce(&self) -> String {
        match self.genre {
            GenreMembre::Attribut => format!("attribut {}", self.nom),
            GenreMembre::Propriete => format!("propriété {}(soi)", self.nom),
            GenreMembre::Fonction => format!(
                "fonction {}, avec {} paramètre{}",
                nom_affiche(&self.nom),
                self.parametres,
                if self.parametres > 1 {
                    "s, « soi » compris"
                } else {
                    ", « soi »"
                }
            ),
        }
    }
}

/// Ce qui empêche un membre de tenir la promesse, s'il y a lieu.
fn differe(regle: &Regle, membre: &Valeur) -> Option<String> {
    let nom = nom_affiche(&regle.nom);
    match (regle.genre, membre) {
        (GenreMembre::Propriete, Valeur::Descripteur(d)) if d.0 == Interne::Propriete => None,
        (GenreMembre::Propriete, _) => Some(format!("{nom} doit être une propriété")),
        (GenreMembre::Fonction, Valeur::Fonction(f)) => {
            let p = &f.definition.parametres;
            let requis = p
                .iter()
                .filter(|p| p.place == Place::Normale && p.defaut.is_none())
                .count();
            let possibles = p.iter().filter(|p| p.place == Place::Normale).count();
            let reste = p.iter().any(|p| p.place == Place::Reste);
            let nommes = p
                .iter()
                .any(|p| p.place == Place::Nommee && p.defaut.is_none());
            (nommes || requis > regle.parametres || possibles < regle.parametres && !reste)
                .then(|| format!("{nom}() n'accepte pas le nombre de valeurs promis"))
        }
        // Une fonction décorée ne dit plus ce qu'elle accepte.
        (GenreMembre::Fonction, Valeur::Descripteur(d)) if d.0 != Interne::Propriete => None,
        (GenreMembre::Fonction, Valeur::Objet(_) | Valeur::Interne(_) | Valeur::Externe(_)) => None,
        (GenreMembre::Fonction, _) => Some(format!("{nom} doit être une fonction")),
        (GenreMembre::Attribut, _) => None,
    }
}

/// Vrai pour une énumération.
pub(crate) fn est_enumeration(classe: &Classe) -> bool {
    let modele = classe.modele.as_ref();
    modele.is_some_and(|m| m.nature == NatureClasse::Enumeration)
}

/// Membres d'une énumération, dans l'ordre où ils sont écrits.
pub(crate) fn membres_d_enumeration(v: &Valeur) -> Option<Rc<Liste>> {
    let Valeur::Classe(c) = v else { return None };
    if !est_enumeration(c) {
        return None;
    }
    let membres = c.membres.borrow();
    let noms = noms_des_membres(c);
    let liste = noms.iter().filter_map(|n| membres.obtenir(n).cloned());
    match Valeur::liste(liste.collect()) {
        Valeur::Liste(l) => Some(l),
        _ => None,
    }
}

fn noms_des_membres(classe: &Classe) -> Vec<Rc<str>> {
    let regles = classe.modele.iter().flat_map(|m| &m.regles);
    regles
        .filter(|r| r.genre == GenreMembre::Attribut && r.partage)
        .map(|r| r.nom.clone())
        .collect()
}

/// Après un rechargement, les membres gardent leur identité : les variables
/// du programme en cours les désignent encore.
pub(crate) fn garder_les_membres(classe: &Rc<Classe>, neuve: &Classe) {
    if !est_enumeration(classe) {
        return;
    }
    for nom in noms_des_membres(classe) {
        let ancien = neuve.membres.borrow().obtenir(&nom).cloned();
        let nouveau = classe.membres.borrow().obtenir(&nom).cloned();
        if let (Some(Valeur::Objet(a)), Some(Valeur::Objet(n))) = (&ancien, &nouveau) {
            a.attributs.swap(&n.attributs);
        }
        if let Some(ancien) = ancien {
            classe.membres.borrow_mut().ranger(&nom, ancien);
        }
    }
}

impl Evaluateur {
    /// Remplace la valeur de chaque membre par l'objet qui la porte.
    pub(crate) fn creer_les_membres(&mut self, classe: &Rc<Classe>, e: Etendue) -> Resultat<()> {
        let mut vus: Vec<(Rc<str>, Valeur)> = Vec::new();
        for nom in noms_des_membres(classe) {
            let valeur = classe.membres.borrow().obtenir(&nom).cloned();
            let Some(valeur) = valeur else { continue };
            for (autre, deja) in &vus {
                if self.egaux(deja, &valeur, e)? {
                    return Err(erreur(
                        Genre::Valeur,
                        format!("« {autre} » et « {nom} » ont la même valeur"),
                        e,
                        "chaque membre d'une énumération a la sienne",
                    ));
                }
            }
            let mut attributs = Table::default();
            attributs.ranger(&"nom".into(), Valeur::texte(&*nom));
            attributs.ranger(&"valeur".into(), valeur.clone());
            let membre = self.monde.objet(classe, attributs);
            classe.membres.borrow_mut().ranger(&nom, membre);
            vus.push((nom, valeur));
        }
        Ok(())
    }

    /// Erreur si la classe ne crée pas d'objet.
    pub(crate) fn creer_permis(classe: &Classe, e: Etendue) -> Resultat<()> {
        let (quoi, aide) = match classe.modele.as_ref().map(|m| m.nature) {
            Some(NatureClasse::Abstraite) => (
                "une classe abstraite",
                "créez un objet d'une classe qui en hérite",
            ),
            Some(NatureClasse::Interface) => (
                "une interface",
                "créez un objet d'une classe qui la respecte",
            ),
            Some(NatureClasse::Enumeration) => (
                "une énumération",
                "ses membres existent déjà ; .trouver(valeur) rend celui qui a cette valeur",
            ),
            _ => return Ok(()),
        };
        Err(erreur(
            Genre::Type,
            format!("{} est {quoi} : elle ne crée pas d'objet", classe.nom),
            e,
            aide,
        ))
    }

    /// Donne à un nouvel objet ses attributs de départ.
    pub(crate) fn poser_les_attributs(
        &mut self,
        modele: &Modele,
        objet: &Valeur,
        e: Etendue,
    ) -> Resultat<()> {
        let Valeur::Objet(o) = objet else {
            return Ok(());
        };
        for regle in modele.attributs().filter(|r| r.defaut) {
            let valeur = match o.classe.membre(&regle.depart) {
                Some(f @ Valeur::Fonction(_)) => {
                    self.appeler(&f, Donnees::simples(vec![objet.clone()]), e)?
                }
                Some(valeur) => valeur,
                None => continue,
            };
            regle.verifier(&valeur, e)?;
            let ancienne = o.attributs.borrow_mut().ranger(&regle.nom, valeur);
            drop(ancienne);
        }
        Ok(())
    }

    /// Un objet ne sort de son constructeur que complet.
    pub(crate) fn verifier_complet(modele: &Modele, objet: &Valeur, e: Etendue) -> Resultat<()> {
        let Valeur::Objet(o) = objet else {
            return Ok(());
        };
        let attributs = o.attributs.borrow();
        let manquants: Vec<&Rc<Regle>> = modele
            .attributs()
            .filter(|r| !r.defaut && attributs.obtenir(&r.nom).is_none())
            .collect();
        let Some(premier) = manquants.first() else {
            return Ok(());
        };
        let noms: Vec<String> = manquants.iter().map(|r| format!("« {} »", r.nom)).collect();
        let aide = if premier.classe == modele.nom {
            format!("dans le constructeur, écrivez : soi.{} = ...", premier.nom)
        } else {
            format!(
                "cet attribut vient de {} : appelez parent().constructeur(...)",
                premier.classe
            )
        };
        Err(erreur(
            Genre::Attribut,
            format!(
                "l'objet {} est incomplet : {} n'a pas reçu de valeur",
                modele.nom,
                noms.join(", ")
            ),
            e,
            &aide,
        ))
    }

    /// Contrôle `objet.nom = valeur` ; renvoie la fonction qui reçoit la
    /// valeur d'une propriété.
    pub(crate) fn regler_changement(
        &mut self,
        objet: &Valeur,
        nom: &Rc<str>,
        valeur: Option<&Valeur>,
        e: Etendue,
    ) -> Resultat<Option<Valeur>> {
        let retire = valeur.is_none();
        let (classe, modele) = match objet {
            Valeur::Objet(o) => (&o.classe, &o.classe.modele),
            Valeur::Classe(c) => (c, &c.modele),
            _ => return Ok(None),
        };
        let Some(modele) = modele else {
            return Ok(None);
        };
        if modele.nature == NatureClasse::Enumeration {
            return Err(erreur(
                Genre::Attribut,
                format!("l'énumération {} ne change pas", modele.nom),
                e,
                "ses membres, leur nom et leur valeur sont fixés par sa définition",
            ));
        }
        modele.permettre(nom, self.modele.as_ref(), &self.module, e)?;
        let regle = modele.regle(nom);
        let refuser =
            |message: String, aide: String| Err(erreur(Genre::Attribut, message, e, &aide));
        if let Valeur::Classe(_) = objet {
            if regle.is_some_and(|r| r.constant) {
                return refuser(
                    format!("« {nom} » est constant : il garde sa valeur"),
                    String::new(),
                );
            }
            if let (Some(r), Some(v)) = (regle, valeur) {
                r.verifier(v, e)?;
            }
            return Ok(None);
        }
        if let Some(r) = regle {
            if let (GenreMembre::Attribut, Some(v)) = (r.genre, valeur) {
                r.verifier(v, e)?;
            }
            // Le cas de loin le plus fréquent.
            if r.genre == GenreMembre::Attribut && !r.constant && !r.partage && !retire {
                return Ok(None);
            }
        }
        if !retire && regle.is_some_and(|r| r.genre == GenreMembre::Propriete) {
            if let Some(f) = classe.membre(&nom_de_modification(nom)) {
                return Ok(Some(f));
            }
        }
        let Valeur::Objet(o) = objet else {
            return Ok(None);
        };
        match regle {
            Some(r) if r.constant => {
                if r.partage || retire || o.attributs.borrow().obtenir(nom).is_some() {
                    return refuser(
                        format!("« {nom} » est constant : il a déjà reçu sa valeur"),
                        "créez un nouvel objet, ou retirez « constant »".into(),
                    );
                }
            }
            Some(r) if r.genre == GenreMembre::Attribut && r.partage => {
                return refuser(
                    format!("« {nom} » est partagé : il appartient à la classe"),
                    format!("écrivez : {}.{nom} = ...", r.classe),
                )
            }
            Some(r) if r.genre == GenreMembre::Attribut && retire => {
                return refuser(
                    format!("« {nom} » fait partie de tout objet {}", modele.nom),
                    "donnez-lui la valeur rien".into(),
                )
            }
            Some(r) if r.genre == GenreMembre::Fonction => {
                return refuser(
                    format!(
                        "« {nom} » est une fonction de {} : elle ne reçoit pas de valeur",
                        r.classe
                    ),
                    String::new(),
                )
            }
            None if matches!(classe.membre(nom), Some(Valeur::Fonction(_))) => {
                return refuser(
                    format!(
                        "« {nom} » est une fonction de {} : elle ne reçoit pas de valeur",
                        modele.nom
                    ),
                    String::new(),
                )
            }
            None if modele.ferme && !matches!(classe.membre(nom), Some(Valeur::Descripteur(_))) => {
                let noms = modele.attributs().map(|r| &*r.nom);
                let aide = match crate::internes::proche(nom, noms) {
                    Some(proche) => format!("vouliez-vous écrire « {proche} » ?"),
                    None => format!("déclarez-le dans la classe : attribut {nom}"),
                };
                return refuser(
                    format!(
                        "la classe {} ne déclare pas d'attribut « {nom} »",
                        modele.nom
                    ),
                    aide,
                );
            }
            _ => {}
        }
        Ok(None)
    }
}
