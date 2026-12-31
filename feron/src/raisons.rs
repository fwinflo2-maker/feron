//! `pourquoi x` : d'où vient une valeur.
//!
//! Quand un programme emploie `pourquoi`, l'évaluateur note chaque variable
//! lue, puis range ces lectures avec la valeur qu'elles ont servi à calculer.
//! Sans `pourquoi`, il ne reste qu'un test par instruction.
//!
//! Une raison est immuable et partagée. Sa profondeur est bornée : une longue
//! boucle n'accumule pas toute son histoire, et la mémoire se libère sans
//! épuiser la pile.

mod clair;
mod motif;

use crate::ast::{
    Adresse, Argument, Definition, Expression, Facon, Noeud, Sorte, Source, Variable,
};
use crate::erreurs::Etendue;
use crate::eval::{Evaluateur, Flux};
use crate::internes::Methode;
use crate::monde::Module;
use crate::operations::rang;
use crate::valeurs::{Case, Cle, Dictionnaire, Fonction, Liste, Objet, Resultat, Valeur};
use std::cell::RefCell;
use std::collections::HashMap;
use std::fmt::Write;
use std::ops::Range;
use std::rc::{Rc, Weak};

pub(crate) use motif::Motif;
use motif::MASQUE;

/// Étapes gardées derrière une valeur.
const PROFONDEUR: usize = 40;
/// Étapes et lignes montrées par `pourquoi`.
const NIVEAUX: usize = 6;
const LIGNES: usize = 40;
/// Dernières modifications gardées pour une collection.
const CHANGEMENTS: usize = 5;
/// Lectures gardées pour une seule instruction.
const LECTURES: usize = 24;
/// Dernières parts montrées d'une somme faite en boucle.
const PARTS: usize = 10;

/// Ce qui a donné sa valeur à une variable.
#[derive(Clone, Copy, PartialEq)]
enum Cause {
    /// Un calcul.
    Calcul,
    /// Une valeur écrite dans le programme.
    Ecrite,
    /// Un paramètre.
    Donnee,
    /// Un paramètre que l'appel n'a pas donné.
    Defaut,
    /// Le tour d'une boucle `pour`.
    Tour(usize),
    /// Une erreur rattrapée.
    Echec,
    /// Une condition, et son résultat.
    Condition(bool),
}

pub(crate) struct Raison {
    cause: Cause,
    source: Rc<Source>,
    etendue: Etendue,
    /// Fois où l'instruction a repris son propre résultat : `total += x`.
    fois: usize,
    /// Dans ce cas, la valeur d'avant la première fois.
    depart: Option<Lien>,
    /// Et ce qu'ont lu ses derniers passages, à la place de `liens`.
    passages: Vec<Rc<[Lien]>>,
    liens: Vec<Lien>,
    /// Condition qui a mené à cette instruction.
    condition: Option<Rc<Raison>>,
    profondeur: usize,
    /// Vrai si la suite de l'histoire n'a pas été gardée.
    coupee: bool,
    /// Ce que le programme a écrit après `parce que`.
    motif: Option<Rc<Motif>>,
}

/// Valeur lue par un calcul.
#[derive(Clone)]
pub(crate) struct Lien {
    nom: Rc<str>,
    valeur: Apercu,
    raison: Option<Rc<Raison>>,
    /// Pour une collection qui a changé depuis, l'instruction qui l'a rangée
    /// dans la variable. Sert le temps d'une lecture, puis s'efface.
    creation: Option<Rc<Raison>>,
}

/// Une valeur telle qu'elle était au moment de sa lecture.
#[derive(Clone)]
enum Apercu {
    Simple(Valeur),
    Resume(Rc<str>),
    /// Parts d'une compréhension qui n'ont pas été gardées.
    Omises(usize),
}

/// Collection ou objet suivi. La référence faible empêche une autre valeur de
/// prendre son adresse.
#[derive(Clone)]
enum Garde {
    Liste(Weak<Liste>),
    Dictionnaire(Weak<Dictionnaire>),
    Objet(Weak<Objet>),
}

#[derive(Clone)]
pub(crate) struct Histoire {
    garde: Garde,
    /// Raisons des éléments d'une liste, par rang.
    rangs: Vec<Option<Rc<Raison>>>,
    /// Raisons des valeurs d'un dictionnaire, ou des attributs d'un objet.
    cles: HashMap<Cle, Rc<Raison>>,
    changements: Vec<Rc<Raison>>,
    /// Le dernier, réuni à ceux que la même instruction vient de faire : une
    /// collection remplie dans une boucle montre ainsi toutes ses parts.
    dernier: Option<Rc<Raison>>,
    /// Dernier changement qui a pu déplacer tous les éléments.
    general: Option<Rc<Raison>>,
    omis: usize,
}

/// Élément d'une collection, ou attribut d'un objet.
pub(crate) enum Place {
    Rang(usize),
    Cle(Cle),
}

/// Ce qu'une instruction vient de faire à une collection ou à un objet.
pub(crate) enum Geste {
    /// Un élément écrit, sous le nom que lui donne le programme.
    Element(String, Place),
    /// Des éléments ajoutés à la fin d'une liste, à partir de ce rang.
    Suite(usize),
    Insere(usize),
    Retire(Range<usize>),
    Enleve(Cle),
    /// Tous les éléments ont pu bouger.
    Tout,
}

/// Ce que l'éditeur change dans une collection ou un objet.
pub(crate) enum Membre<'a> {
    Element(&'a Valeur),
    Attribut(&'a str),
}

type Suivie = (Weak<RefCell<Option<Valeur>>>, Rc<Raison>);

/// Raisons des variables et des collections que plusieurs fonctions voient.
#[derive(Default)]
pub(crate) struct Histoires {
    globales: HashMap<*const Module, Vec<Option<Rc<Raison>>>>,
    cases: HashMap<*const (), Suivie>,
    collections: HashMap<*const (), Histoire>,
    /// Justifications des formules, et leur définition, qui retient l'adresse.
    motifs: HashMap<*const Definition, (Rc<Definition>, Rc<Motif>)>,
    /// Taille à partir de laquelle chercher ce qui a disparu.
    menage: usize,
}

/// Ce que note un évaluateur pendant l'exécution.
pub(crate) struct Suivi {
    source: Rc<Source>,
    ici: Etendue,
    ecrite: bool,
    /// Vrai si l'instruction, engendrée par `fiche`, ne fait que recopier un
    /// champ : elle n'explique rien.
    copie: bool,
    lectures: Vec<Lien>,
    conditions: Vec<Rc<Raison>>,
    /// Raisons des variables locales, aux mêmes rangs.
    pub(crate) locales: Vec<Option<Rc<Raison>>>,
    /// Raisons des valeurs données à la fonction qui va être appelée.
    arguments: Vec<(Option<Rc<str>>, Rc<Raison>)>,
    /// Vrai si elles y sont toutes : un paramètre sans raison garde alors sa
    /// valeur de départ.
    toutes: bool,
    /// Raison de la valeur que vient de renvoyer une fonction.
    retour: Option<Rc<Raison>>,
    /// Raison à donner à la prochaine variable écrite.
    imposee: Option<Rc<Raison>>,
    /// Justification de l'instruction en cours.
    motif: Option<Rc<Motif>>,
    /// Vrai dans une compréhension : ses lectures comptent toutes.
    cumule: bool,
    /// Ses variables, et les parts qui n'ont pas été gardées.
    internes: Vec<Rc<str>>,
    omises: usize,
}

/// État de la fonction appelante, à remettre à la fin de l'appel.
pub(crate) struct Appelant {
    source: Rc<Source>,
    ici: Etendue,
    lectures: Vec<Lien>,
    conditions: Vec<Rc<Raison>>,
    cumule: bool,
    internes: Vec<Rc<str>>,
    omises: usize,
    motif: Option<Rc<Motif>>,
}

fn sans_endroit() -> Etendue {
    Etendue::nouvelle(0, 0, 0)
}

impl Apercu {
    fn de(v: &Valeur) -> Self {
        match v {
            Valeur::Entier(_)
            | Valeur::Grand(_)
            | Valeur::Decimal(_)
            | Valeur::Exact(_)
            | Valeur::Texte(_)
            | Valeur::Booleen(_)
            | Valeur::Rien => Self::Simple(v.clone()),
            // Python peut changer cette valeur sans que Feron le voie.
            Valeur::Liste(_) | Valeur::Dictionnaire(_) | Valeur::Objet(_) if v.est_ailleurs() => {
                let texte = format!(
                    "{} (partage avec Python, changements non suivis)",
                    v.article()
                );
                Self::Resume(texte.into())
            }
            _ => Self::Resume(resumer(v, true).into()),
        }
    }

    fn texte(&self) -> String {
        match self {
            Self::Simple(v) => resumer(v, true),
            Self::Resume(t) => t.to_string(),
            Self::Omises(n) => format!("et {n} autres avant"),
        }
    }
}

/// Écrit une valeur en peu de mots, sans exécuter le code du programme.
pub(crate) fn resumer(v: &Valeur, detail: bool) -> String {
    const MONTRES: usize = 8;
    let nombre = |n: usize| match n {
        0 | 1 => format!("{} de {n} élément", v.article()),
        _ => format!("{} de {n} éléments", v.article()),
    };
    if v.est_ailleurs() {
        return v.article();
    }
    match v {
        Valeur::Texte(t) if t.chars().count() > 60 => {
            let debut: String = t.chars().take(57).collect();
            Valeur::texte(format!("{debut}...")).representation()
        }
        Valeur::Liste(l) => {
            let l = l.0.borrow();
            if !detail || l.len() > MONTRES {
                return nombre(l.len());
            }
            let elements: Vec<String> = l.iter().map(|v| resumer(v, false)).collect();
            format!("[{}]", elements.join(", "))
        }
        Valeur::Tuple(t) => {
            if !detail || t.0.len() > MONTRES {
                return nombre(t.0.len());
            }
            let elements: Vec<String> = t.0.iter().map(|v| resumer(v, false)).collect();
            match &elements[..] {
                [seul] => format!("({seul},)"),
                _ => format!("({})", elements.join(", ")),
            }
        }
        Valeur::Dictionnaire(d) => {
            let d = d.0.borrow();
            if !detail || d.longueur() > MONTRES {
                return nombre(d.longueur());
            }
            let paires: Vec<String> = d
                .paires()
                .map(|(c, v)| format!("{}: {}", resumer(c, false), resumer(v, false)))
                .collect();
            format!("{{{}}}", paires.join(", "))
        }
        // Une erreur se reconnaît à son message.
        Valeur::Objet(o) if o.classe.genre.is_some() => {
            let message = match o.attributs.borrow().obtenir("args") {
                Some(Valeur::Tuple(t)) => t.0.first().map(|v| resumer(v, false)),
                _ => None,
            };
            message.map_or_else(|| v.article(), |m| format!("l'erreur {m}"))
        }
        Valeur::Objet(_) => v.article(),
        _ => v.representation(),
    }
}

/// Écriture courte de ce qui a été lu : `stock["cahier"]`, `soi.solde`.
fn nommer(e: &Expression) -> String {
    match &e.noeud {
        Noeud::Nom(v) => v.nom.to_string(),
        Noeud::Attribut(objet, nom) => format!("{}.{nom}", nommer(objet)),
        Noeud::Element(objet, _) => format!("{}[...]", nommer(objet)),
        Noeud::Appel(cible, _) => format!("{}()", nommer(cible)),
        Noeud::Methode(objet, nom, ..) => format!("{}.{nom}()", nommer(objet)),
        Noeud::Parent(..) => "parent()".into(),
        _ => "(...)".into(),
    }
}

fn est_ecrite(e: &Expression) -> bool {
    match &e.noeud {
        Noeud::Entier(_)
        | Noeud::Grand(_)
        | Noeud::Decimal(_)
        | Noeud::Texte(_)
        | Noeud::Booleen(_)
        | Noeud::Rien => true,
        Noeud::Unaire(_, a) => est_ecrite(a),
        // `exact("19.99")` est la façon d'écrire un nombre exact.
        Noeud::Appel(cible, a) => {
            matches!(&cible.noeud, Noeud::Nom(v) if &*v.nom == "exact")
                && a.valeurs
                    .iter()
                    .all(|a| matches!(a, Argument::Simple(e) if est_ecrite(e)))
        }
        Noeud::Liste(l) | Noeud::Tuple(l) => l.iter().all(est_ecrite),
        Noeud::Dictionnaire(d) => d.iter().all(|(c, v)| est_ecrite(c) && est_ecrite(v)),
        _ => false,
    }
}

/// Place d'un élément, si `rang` en désigne un seul.
fn place(objet: &Valeur, r: &Valeur) -> Option<Place> {
    match (objet, r) {
        _ if objet.est_ailleurs() => None,
        (Valeur::Liste(l), Valeur::Entier(n)) => rang(*n, l.0.borrow().len()).map(Place::Rang),
        (Valeur::Dictionnaire(_), _) => Cle::depuis(r).map(Place::Cle),
        _ => None,
    }
}

fn attribut(nom: &str) -> Place {
    Place::Cle(Cle::Texte(Rc::new(nom.into())))
}

/// Longueur d'une liste que Feron suit.
pub(crate) fn longueur_suivie(v: &Valeur) -> Option<usize> {
    match v {
        Valeur::Liste(l) if !v.est_ailleurs() => Some(l.0.borrow().len()),
        _ => None,
    }
}

impl Geste {
    /// Ce que va faire `objet.methode(premier)`, à demander avant l'appel.
    pub(crate) fn de(m: Methode, objet: &Valeur, premier: Option<&Valeur>) -> Option<Self> {
        if let Valeur::Dictionnaire(_) = objet {
            return Some(match premier.and_then(Cle::depuis) {
                Some(cle) if m == Methode::Retirer => Self::Enleve(cle),
                _ => Self::Tout,
            });
        }
        let longueur = longueur_suivie(objet)?;
        let place = match premier {
            Some(Valeur::Entier(n)) => rang(*n, longueur),
            _ => None,
        };
        Some(match (m, place) {
            (Methode::Ajouter, _) => Self::Suite(longueur),
            (Methode::Inserer, place) => Self::Insere(place.unwrap_or(longueur)),
            (Methode::Retirer, Some(place)) => Self::Retire(place..place + 1),
            (Methode::Retirer, None) if premier.is_none() && longueur > 0 => {
                Self::Retire(longueur - 1..longueur)
            }
            _ => Self::Tout,
        })
    }
}

fn adresse(v: &Valeur) -> Option<(*const (), Garde)> {
    match v {
        _ if v.est_ailleurs() => None,
        Valeur::Liste(l) => Some((Rc::as_ptr(l).cast(), Garde::Liste(Rc::downgrade(l)))),
        Valeur::Dictionnaire(d) => {
            Some((Rc::as_ptr(d).cast(), Garde::Dictionnaire(Rc::downgrade(d))))
        }
        Valeur::Objet(o) => Some((Rc::as_ptr(o).cast(), Garde::Objet(Rc::downgrade(o)))),
        _ => None,
    }
}

impl Garde {
    fn vit(&self) -> bool {
        match self {
            Self::Liste(l) => l.strong_count() > 0,
            Self::Dictionnaire(d) => d.strong_count() > 0,
            Self::Objet(o) => o.strong_count() > 0,
        }
    }
}

impl Histoires {
    pub(crate) fn vider(&mut self) {
        *self = Self::default();
    }

    fn motif(&self, d: &Definition) -> Option<Rc<Motif>> {
        let (_, motif) = self.motifs.get(&std::ptr::from_ref(d))?;
        Some(motif.clone())
    }

    pub(crate) fn case(&self, case: &Case) -> Option<Rc<Raison>> {
        self.cases
            .get(&Rc::as_ptr(case).cast())
            .map(|(_, r)| r.clone())
    }

    pub(crate) fn changer_case(&mut self, case: &Case, raison: Option<Rc<Raison>>) {
        let cle = Rc::as_ptr(case).cast();
        match raison {
            Some(raison) => {
                self.cases.insert(cle, (Rc::downgrade(case), raison));
                self.nettoyer();
            }
            None => drop(self.cases.remove(&cle)),
        }
    }

    pub(crate) fn globales(&self, module: &Rc<Module>) -> Vec<Option<Rc<Raison>>> {
        self.globales
            .get(&Rc::as_ptr(module))
            .cloned()
            .unwrap_or_default()
    }

    pub(crate) fn changer_globales(
        &mut self,
        module: &Rc<Module>,
        raisons: Vec<Option<Rc<Raison>>>,
    ) {
        self.globales.insert(Rc::as_ptr(module), raisons);
    }

    pub(crate) fn histoire(&self, adresse: *const ()) -> Option<Histoire> {
        self.collections.get(&adresse).cloned()
    }

    pub(crate) fn retablir(&mut self, adresse: *const (), histoire: Option<Histoire>) {
        match histoire {
            Some(histoire) => drop(self.collections.insert(adresse, histoire)),
            None => drop(self.collections.remove(&adresse)),
        }
    }

    fn collection(&mut self, v: &Valeur) -> Option<&mut Histoire> {
        let (adresse, garde) = adresse(v)?;
        self.nettoyer();
        Some(self.collections.entry(adresse).or_insert_with(|| Histoire {
            garde,
            rangs: Vec::new(),
            cles: HashMap::new(),
            changements: Vec::new(),
            dernier: None,
            general: None,
            omis: 0,
        }))
    }

    /// Oublie de temps en temps ce que le programme ne peut plus atteindre.
    fn nettoyer(&mut self) {
        let taille = self.cases.len() + self.collections.len();
        if taille > self.menage.max(1000) {
            self.cases.retain(|_, (case, _)| case.strong_count() > 0);
            self.collections.retain(|_, h| h.garde.vit());
            self.menage = 2 * (self.cases.len() + self.collections.len());
        }
    }
}

impl Histoire {
    /// Ce qui explique un élément, à part ce qui a créé la collection.
    fn element(&self, place: Option<&Place>) -> Option<&Rc<Raison>> {
        let propre = match place {
            Some(Place::Rang(rang)) => self.rangs.get(*rang).and_then(Option::as_ref),
            Some(Place::Cle(cle)) => self.cles.get(cle),
            None => None,
        };
        propre.or(self.general.as_ref())
    }

    /// Range la raison d'un geste avec les éléments qu'il a écrits, et suit
    /// ceux qu'il a déplacés.
    fn suivre(&mut self, geste: Geste, longueur: usize, raison: &Rc<Raison>) {
        match geste {
            Geste::Element(_, Place::Rang(rang)) => {
                if self.rangs.len() <= rang {
                    self.rangs.resize(rang + 1, None);
                }
                self.rangs[rang] = Some(raison.clone());
            }
            Geste::Element(_, Place::Cle(cle)) => drop(self.cles.insert(cle, raison.clone())),
            Geste::Suite(debut) => {
                self.rangs.resize(debut, None);
                self.rangs.resize(longueur.max(debut), Some(raison.clone()));
            }
            Geste::Insere(rang) => {
                if self.rangs.len() < rang {
                    self.rangs.resize(rang, None);
                }
                self.rangs.insert(rang, Some(raison.clone()));
            }
            Geste::Retire(rangs) => {
                let fin = rangs.end.min(self.rangs.len());
                if rangs.start < fin {
                    self.rangs.drain(rangs.start..fin);
                }
            }
            Geste::Enleve(cle) => drop(self.cles.remove(&cle)),
            Geste::Tout => {
                self.rangs.clear();
                self.cles.clear();
                self.general = Some(raison.clone());
            }
        }
    }
}

impl Raison {
    /// La même étape, sans ce qui la précède.
    fn couper(&self) -> Rc<Raison> {
        Rc::new(Raison {
            cause: self.cause,
            source: self.source.clone(),
            etendue: self.etendue,
            fois: self.fois,
            depart: None,
            passages: Vec::new(),
            liens: Vec::new(),
            condition: None,
            profondeur: 1,
            coupee: true,
            motif: self.motif.clone(),
        })
    }
}

impl Raison {
    fn secrete(&self) -> bool {
        self.motif.as_ref().is_some_and(|m| m.secret)
    }

    /// Vrai si ce calcul a lu une valeur secrète.
    fn touche_un_secret(&self) -> bool {
        let passages = self.passages.iter().flat_map(|p| p.iter());
        self.liens
            .iter()
            .chain(&self.depart)
            .chain(passages)
            .any(|l| l.raison.as_ref().is_some_and(|r| r.secrete()))
    }
}

impl Lien {
    fn est_secret(&self) -> bool {
        self.raison.as_ref().is_some_and(|r| r.secrete())
    }

    /// La valeur, sauf si le programme la dit secrète. Une collection qui a
    /// reçu une telle valeur ne montre pas ce qu'elle contient.
    fn montree(&self) -> String {
        match (&self.raison, &self.valeur) {
            (Some(r), _) if r.secrete() => MASQUE.into(),
            (Some(r), Apercu::Resume(_)) if r.touche_un_secret() => {
                format!("une valeur qui contient {MASQUE}")
            }
            _ => self.valeur.texte(),
        }
    }

    /// Borne la profondeur de l'histoire et la renvoie.
    fn borner(&mut self) -> usize {
        borner(&mut self.raison)
    }
}

fn borner(raison: &mut Option<Rc<Raison>>) -> usize {
    let Some(r) = raison else { return 0 };
    if r.profondeur >= PROFONDEUR {
        *r = r.couper();
    }
    r.profondeur
}

impl Suivi {
    pub(crate) fn nouveau(source: Rc<Source>) -> Self {
        Self {
            source,
            ici: sans_endroit(),
            ecrite: false,
            copie: false,
            lectures: Vec::new(),
            conditions: Vec::new(),
            locales: Vec::new(),
            arguments: Vec::new(),
            retour: None,
            toutes: false,
            imposee: None,
            motif: None,
            cumule: false,
            internes: Vec::new(),
            omises: 0,
        }
    }

    fn lire(&mut self, lien: Lien) {
        let connue = |l: &Lien| {
            l.nom == lien.nom
                && match (&l.raison, &lien.raison) {
                    (Some(a), Some(b)) => Rc::ptr_eq(a, b),
                    _ => l.valeur.texte() == lien.valeur.texte(),
                }
        };
        // Une compréhension fait le tri à chaque tour.
        let place = if self.cumule { 4 * LECTURES } else { LECTURES };
        if self.lectures.len() < place && !self.lectures.iter().any(connue) {
            self.lectures.push(lien);
        }
    }

    /// Vrai pour une lecture qui change à chaque tour d'une compréhension :
    /// `ligne.prix`, `prix(ligne)`.
    fn est_part(&self, lien: &Lien) -> bool {
        let debut = lien.nom.split(['.', '[']).next().unwrap_or_default();
        lien.nom.ends_with(')')
            || (debut.len() < lien.nom.len() && self.internes.iter().any(|n| &**n == debut))
    }

    /// Ne garde que les dernières parts d'une compréhension.
    fn trier_les_parts(&mut self) {
        let parts = self.lectures.iter().filter(|l| self.est_part(l)).count();
        let trop = parts.saturating_sub(PARTS);
        if trop == 0 {
            return;
        }
        self.omises += trop;
        let mut lectures = std::mem::take(&mut self.lectures);
        let mut reste = trop;
        lectures.retain(|l| {
            let retiree = reste > 0 && self.est_part(l);
            reste -= usize::from(retiree);
            !retiree
        });
        self.lectures = lectures;
    }

    fn raison(&self, cause: Cause, etendue: Etendue, mut liens: Vec<Lien>) -> Raison {
        for lien in &mut liens {
            lien.creation = None;
        }
        // `si champ est ...`, engendré par `fiche`, n'est pas du programme.
        let ecrite = |c: &&Rc<Raison>| c.etendue != etendue || !Rc::ptr_eq(&c.source, &self.source);
        let mut condition = self.conditions.iter().rev().find(ecrite).cloned();
        let profondeur = liens
            .iter_mut()
            .map(Lien::borner)
            .max()
            .unwrap_or(0)
            .max(borner(&mut condition));
        Raison {
            cause,
            source: self.source.clone(),
            etendue,
            fois: 1,
            depart: None,
            passages: Vec::new(),
            liens,
            condition,
            profondeur: profondeur + 1,
            coupee: false,
            motif: None,
        }
    }

    /// Raison de ce que l'instruction en cours range sous `nom`.
    fn ecriture(&mut self, nom: &str, ancienne: Option<&Rc<Raison>>) -> Rc<Raison> {
        if let Some(raison) = &self.imposee {
            return raison.clone();
        }
        let copie = std::mem::take(&mut self.copie);
        if let (true, Some(Some(raison)), None) =
            (copie, self.lectures.last().map(|l| &l.raison), &self.motif)
        {
            return raison.clone();
        }
        let cause = match self.ecrite {
            true => Cause::Ecrite,
            false => Cause::Calcul,
        };
        // La même instruction reprend son résultat : ses passages comptent
        // pour une seule étape. La reprise est retirée avant de mesurer la
        // profondeur, sinon elle grandirait à chaque tour.
        let mut liens = self.lectures.clone();
        let reprise = ancienne.filter(|a| {
            let est_elle =
                |l: &Lien| &*l.nom == nom && l.raison.as_ref().is_some_and(|r| Rc::ptr_eq(r, a));
            a.etendue == self.ici
                && Rc::ptr_eq(&a.source, &self.source)
                && liens.iter().any(est_elle)
        });
        if reprise.is_some() {
            liens.retain(|l| &*l.nom != nom);
        }
        let raison = Raison {
            motif: self.motif.clone(),
            ..self.raison(cause, self.ici, liens)
        };
        Rc::new(match reprise {
            Some(a) => raison.reprendre(a, nom),
            None => raison,
        })
    }
}

impl Raison {
    /// Cette étape, réunie aux changements que la même instruction a faits
    /// juste avant dans la même collection.
    fn apres(&self, avant: &Rc<Raison>) -> Raison {
        let part = match self.passages.last() {
            Some(part) => part.to_vec(),
            None => self.liens.clone(),
        };
        // Ce que l'instruction a lu de la collection elle-même est la reprise.
        let meme = |l: &Lien| {
            l.raison
                .as_ref()
                .is_some_and(|r| r.etendue == self.etendue && Rc::ptr_eq(&r.source, &self.source))
        };
        let nom = part.iter().find(|l| meme(l)).map(|l| l.nom.clone());
        let raison = Raison {
            cause: self.cause,
            source: self.source.clone(),
            etendue: self.etendue,
            fois: 1,
            depart: None,
            passages: Vec::new(),
            liens: part.into_iter().filter(|l| !meme(l)).collect(),
            condition: self.condition.clone(),
            profondeur: self.profondeur,
            coupee: false,
            motif: self.motif.clone(),
        };
        raison.reprendre(avant, nom.as_deref().unwrap_or_default())
    }

    /// Réunit cette étape à `a`, un passage précédent de la même instruction,
    /// qui lisait sous `nom` ce qu'elle a changé.
    fn reprendre(self, a: &Rc<Raison>, nom: &str) -> Raison {
        let mut raison = self;
        raison.fois = a.fois + 1;
        raison.depart = match &a.depart {
            Some(depart) => Some(depart.clone()),
            None => a.liens.iter().find(|l| &*l.nom == nom).cloned(),
        };
        let depart = raison.depart.as_mut().map_or(0, Lien::borner);
        raison.passages = match a.fois {
            1 => {
                let autres = a.liens.iter().filter(|l| &*l.nom != nom);
                vec![autres.cloned().collect()]
            }
            _ => a.passages.clone(),
        };
        if raison.passages.len() == PARTS {
            raison.passages.remove(0);
        }
        raison
            .passages
            .push(std::mem::take(&mut raison.liens).into());
        raison.profondeur = raison.profondeur.max(depart + 1).max(a.profondeur);
        raison
    }
}

/// Raisons des arguments d'un appel, chacun avec son nom s'il en a un.
pub(crate) type Notes = Vec<(Option<Rc<str>>, Rc<Raison>)>;

/// Les crochets de l'évaluateur. Sans `pourquoi`, `suivi` est vide et chacun
/// se réduit à un test.
impl Evaluateur {
    /// Commence à suivre les valeurs si un programme l'a demandé.
    pub(crate) fn suivre(&mut self, source: &Rc<Source>) {
        if self.suivi.is_none() && self.monde.observer.get() {
            self.suivi = Some(Box::new(Suivi::nouveau(source.clone())));
        }
        self.source = source.clone();
    }

    /// Un module importé a pu demander le suivi.
    pub(crate) fn suivre_module(&mut self) {
        if self.suivi.is_none() && self.monde.observer.get() {
            self.suivre(&self.source.clone());
        }
    }

    /// Texte du programme en cours ; vide si rien n'est suivi.
    pub(crate) fn source_suivie(&self) -> Rc<Source> {
        self.suivi
            .as_ref()
            .map_or_else(Rc::default, |s| s.source.clone())
    }

    #[inline]
    pub(crate) fn marque(&self) -> usize {
        self.suivi.as_ref().map_or(0, |s| s.lectures.len())
    }

    #[inline]
    pub(crate) fn debuter(&mut self, e: &Etendue) {
        if self.suivi.is_some() {
            self.debuter_suivi(*e);
        }
    }

    #[cold]
    #[inline(never)]
    fn debuter_suivi(&mut self, e: Etendue) {
        if let Some(debogueur) = self.monde.debogueur.clone() {
            self.etape(&debogueur, e);
        }
        if let Some(s) = &mut self.suivi {
            s.ici = e;
            s.ecrite = false;
            s.copie = false;
            s.imposee = None;
            s.arguments.clear();
            s.toutes = false;
            match s.cumule {
                true => s.trier_les_parts(),
                false => s.lectures.clear(),
            }
        }
    }

    pub(crate) fn noter_ecrite(&mut self, e: &Expression) {
        if let Some(s) = &mut self.suivi {
            s.ecrite = est_ecrite(e);
            // Dans un texte écrit à la main, la valeur ne commence pas au même
            // endroit que l'instruction.
            s.copie = e.etendue == s.ici && matches!(e.noeud, Noeud::Nom(_) | Noeud::Attribut(..));
        }
    }

    /// Raison actuelle d'une variable.
    fn raison_de(&self, adresse: Adresse) -> Option<Rc<Raison>> {
        match adresse {
            Adresse::Locale(rang) => {
                let s = self.suivi.as_ref()?;
                s.locales.get(self.base + rang).cloned().flatten()
            }
            Adresse::Partagee(rang) => self.monde.histoires.borrow().case(&self.cases[rang]),
            Adresse::Globale(rang) => {
                let histoires = self.monde.histoires.borrow();
                let raisons = histoires.globales.get(&Rc::as_ptr(&self.module))?;
                raisons.get(rang).cloned().flatten()
            }
            Adresse::Inconnue => None,
        }
    }

    fn changer_raison(&mut self, adresse: Adresse, raison: Option<Rc<Raison>>) {
        fn ranger(place: &mut Vec<Option<Rc<Raison>>>, rang: usize, r: Option<Rc<Raison>>) {
            if place.len() <= rang {
                place.resize(rang + 1, None);
            }
            place[rang] = r;
        }
        match adresse {
            Adresse::Locale(rang) => {
                let rang = self.base + rang;
                if let Some(s) = &mut self.suivi {
                    ranger(&mut s.locales, rang, raison);
                }
            }
            Adresse::Partagee(rang) => {
                let mut histoires = self.monde.histoires.borrow_mut();
                histoires.changer_case(&self.cases[rang], raison);
            }
            Adresse::Globale(rang) => {
                let mut histoires = self.monde.histoires.borrow_mut();
                let module = Rc::as_ptr(&self.module);
                ranger(histoires.globales.entry(module).or_default(), rang, raison);
            }
            Adresse::Inconnue => {}
        }
    }

    #[cold]
    #[inline(never)]
    pub(crate) fn noter_lecture(&mut self, variable: &Variable, v: &Valeur) {
        if v.est_definition() || variable.nom.starts_with('·') {
            return;
        }
        // Une collection s'explique d'abord par ce qui l'a changée en dernier.
        let changee = adresse(v).and_then(|(a, _)| {
            let histoires = self.monde.histoires.borrow();
            histoires.collections.get(&a)?.dernier.clone()
        });
        let creation = self.raison_de(variable.adresse);
        let raison = changee.or_else(|| creation.clone());
        if let Some(s) = &mut self.suivi {
            s.lire(Lien {
                nom: variable.nom.clone(),
                valeur: Apercu::de(v),
                raison,
                creation,
            });
        }
    }

    /// Une variable vient de recevoir une valeur, ou de la perdre.
    #[cold]
    #[inline(never)]
    pub(crate) fn noter_ecriture(&mut self, variable: &Variable, suivie: bool) {
        let ancienne = self.raison_de(variable.adresse);
        let raison = match &mut self.suivi {
            Some(s) if suivie => Some(s.ecriture(&variable.nom, ancienne.as_ref())),
            _ => None,
        };
        self.changer_raison(variable.adresse, raison);
    }

    /// Range une liste modifiée sur place dans la variable qui la contenait :
    /// ses premiers éléments viennent toujours du même endroit.
    #[cold]
    #[inline(never)]
    pub(crate) fn ranger_la_meme(&mut self, variable: &Variable, v: Valeur) {
        let raison = self.raison_de(variable.adresse);
        self.ranger(variable, v);
        self.changer_raison(variable.adresse, raison);
    }

    /// `objet[rang]` vient d'être lu. `debut` et `apres` encadrent les
    /// lectures faites pour trouver l'objet.
    #[cold]
    #[inline(never)]
    pub(crate) fn noter_element(
        &mut self,
        ou: &Expression,
        (objet, rang, v): (&Valeur, &Valeur, &Valeur),
        (debut, apres): (usize, usize),
    ) {
        let nom = format!("{}[{}]", nommer(ou), resumer(rang, true));
        self.noter_membre(nom, place(objet, rang), objet, v, (debut, apres));
    }

    #[cold]
    #[inline(never)]
    pub(crate) fn noter_attribut(
        &mut self,
        ou: &Expression,
        nom: &str,
        (objet, v): (&Valeur, &Valeur),
        debut: usize,
    ) {
        let apres = self.marque();
        let complet = format!("{}.{nom}", nommer(ou));
        self.noter_membre(complet, Some(attribut(nom)), objet, v, (debut, apres));
    }

    fn noter_membre(
        &mut self,
        nom: String,
        place: Option<Place>,
        objet: &Valeur,
        v: &Valeur,
        (debut, apres): (usize, usize),
    ) {
        let Some(s) = &mut self.suivi else { return };
        let apres = apres.min(s.lectures.len());
        let lues: Vec<Lien> = s.lectures.drain(debut.min(apres)..apres).collect();
        // Une propriété a calculé la valeur : son `retourner` l'explique.
        let mut raison = s.retour.take();
        if raison.is_none() {
            let histoires = self.monde.histoires.borrow();
            raison = adresse(objet)
                .and_then(|(a, _)| histoires.collections.get(&a))
                .and_then(|h| h.element(place.as_ref()))
                .cloned();
        }
        if v.est_definition() {
            return;
        }
        // Sinon, l'élément vient de ce qui a créé la collection.
        let raison = raison.or_else(|| lues.into_iter().last().and_then(|l| l.creation));
        s.lire(Lien {
            nom: nom.into(),
            valeur: Apercu::de(v),
            creation: raison.clone(),
            raison,
        });
    }

    /// Une collection ou un objet vient de changer.
    #[cold]
    #[inline(never)]
    pub(crate) fn noter_changement(&mut self, objet: &Valeur, geste: Geste) {
        let Some(s) = &mut self.suivi else { return };
        let mut histoires = self.monde.histoires.borrow_mut();
        let Some(histoire) = histoires.collection(objet) else {
            return;
        };
        let raison = match &geste {
            Geste::Element(nom, Place::Rang(rang)) => {
                s.ecriture(nom, histoire.rangs.get(*rang).and_then(Option::as_ref))
            }
            Geste::Element(nom, Place::Cle(cle)) => s.ecriture(nom, histoire.cles.get(cle)),
            _ => s.ecriture("", None),
        };
        histoire.suivre(geste, longueur_suivie(objet).unwrap_or(0), &raison);
        let propre = match &histoire.dernier {
            Some(avant)
                if avant.etendue == raison.etendue && Rc::ptr_eq(&avant.source, &raison.source) =>
            {
                Rc::new(raison.apres(avant))
            }
            _ => raison.clone(),
        };
        histoire.dernier = Some(propre);
        histoire.changements.push(raison);
        if histoire.changements.len() > CHANGEMENTS {
            histoire.changements.remove(0);
            histoire.omis += 1;
        }
    }

    pub(crate) fn noter_element_ecrit(&mut self, ou: &Expression, objet: &Valeur, rang: &Valeur) {
        if self.suivi.is_some() {
            let nom = format!("{}[{}]", nommer(ou), resumer(rang, true));
            let geste = place(objet, rang).map_or(Geste::Tout, |p| Geste::Element(nom, p));
            self.noter_changement(objet, geste);
        }
    }

    pub(crate) fn noter_attribut_ecrit(&mut self, ou: &Expression, objet: &Valeur, nom: &str) {
        if self.suivi.is_some() {
            let complet = format!("{}.{nom}", nommer(ou));
            self.noter_changement(objet, Geste::Element(complet, attribut(nom)));
        }
    }

    /// `supprimer` vient d'enlever une clé, un attribut, ou ces rangs d'une
    /// liste.
    pub(crate) fn noter_retrait(&mut self, objet: &Valeur, cle: &Valeur, rangs: Range<usize>) {
        if self.suivi.is_some() {
            let geste = match (longueur_suivie(objet), Cle::depuis(cle)) {
                (None, Some(cle)) => Geste::Enleve(cle),
                _ => Geste::Retire(rangs),
            };
            self.noter_changement(objet, geste);
        }
    }

    /// Oublie les lectures faites depuis `marque`.
    #[inline]
    pub(crate) fn oublier(&mut self, marque: usize) {
        if let Some(s) = &mut self.suivi {
            if !s.cumule {
                s.lectures.truncate(marque);
            }
        }
    }

    #[inline]
    pub(crate) fn oublier_retour(&mut self) {
        if let Some(s) = &mut self.suivi {
            s.retour = None;
        }
    }

    #[inline]
    pub(crate) fn oublier_arguments(&mut self) {
        if let Some(s) = &mut self.suivi {
            s.arguments.clear();
            s.toutes = false;
        }
    }

    /// Raison d'une valeur donnée à une fonction, lue depuis `marque`.
    pub(crate) fn argument_lu(
        &self,
        nom: Option<&Rc<str>>,
        marque: usize,
        e: Etendue,
    ) -> Option<(Option<Rc<str>>, Rc<Raison>)> {
        let s = self.suivi.as_ref()?;
        let liens = s.lectures.get(marque..).unwrap_or_default().to_vec();
        let raison = s.raison(Cause::Donnee, e, liens);
        Some((nom.cloned(), Rc::new(raison)))
    }

    pub(crate) fn mettre_de_cote_les_arguments(&mut self) -> Option<(Notes, bool)> {
        let s = self.suivi.as_mut()?;
        Some((
            std::mem::take(&mut s.arguments),
            std::mem::take(&mut s.toutes),
        ))
    }

    pub(crate) fn donner_arguments(
        &mut self,
        arguments: Vec<(Option<Rc<str>>, Rc<Raison>)>,
        toutes: bool,
    ) {
        if let Some(s) = &mut self.suivi {
            s.arguments = arguments;
            s.toutes = toutes;
        }
    }

    /// Un appel est terminé : ce que la fonction a renvoyé remplace, dans les
    /// lectures, ce qui lui a été donné.
    #[cold]
    #[inline(never)]
    pub(crate) fn noter_appel(&mut self, nom: String, marque: usize, v: &Valeur) {
        let Some(s) = &mut self.suivi else { return };
        if let Some(raison) = s.retour.take() {
            if !s.cumule {
                s.lectures.truncate(marque);
            }
            s.lire(Lien {
                nom: nom.into(),
                valeur: Apercu::de(v),
                creation: Some(raison.clone()),
                raison: Some(raison),
            });
        }
    }

    pub(crate) fn nom_appele(e: &Expression) -> String {
        format!("{}()", nommer(e))
    }

    pub(crate) fn nom_appele_sur(e: &Expression, nom: &str) -> String {
        format!("{}.{nom}()", nommer(e))
    }

    pub(crate) fn noter_retour(&mut self, avec_valeur: bool) {
        if let Some(s) = &mut self.suivi {
            let raison = avec_valeur.then(|| s.raison(Cause::Calcul, s.ici, s.lectures.clone()));
            s.retour = raison.map(Rc::new);
        }
    }

    pub(crate) fn entrer_condition(&mut self, condition: &Expression, vraie: bool) {
        if let Some(s) = &mut self.suivi {
            let liens = s.lectures.clone();
            let raison = s.raison(Cause::Condition(vraie), condition.etendue, liens);
            s.conditions.push(Rc::new(raison));
        }
    }

    #[inline]
    pub(crate) fn conditions(&self) -> usize {
        self.suivi.as_ref().map_or(0, |s| s.conditions.len())
    }

    #[inline]
    pub(crate) fn sortir_condition(&mut self, avant: usize) {
        if let Some(s) = &mut self.suivi {
            s.conditions.truncate(avant);
        }
    }

    /// Raison des variables d'une boucle à son tour numéro `tour`.
    pub(crate) fn noter_tour(&mut self, liens: &[Lien], tour: usize, e: Etendue) {
        if let Some(s) = &mut self.suivi {
            s.imposee = Some(Rc::new(s.raison(Cause::Tour(tour), e, liens.to_vec())));
        }
    }

    #[inline]
    pub(crate) fn lectures(&self) -> Vec<Lien> {
        self.suivi
            .as_ref()
            .map_or_else(Vec::new, |s| s.lectures.clone())
    }

    pub(crate) fn noter_echec(&mut self, source: Option<&Rc<Source>>, e: Etendue) {
        if let Some(s) = &mut self.suivi {
            let mut raison = s.raison(Cause::Echec, e, Vec::new());
            raison.condition = None;
            if let Some(source) = source {
                raison.source = source.clone();
            }
            s.imposee = Some(Rc::new(raison));
        }
    }

    /// Une valeur va être changée depuis l'éditeur, comme `ecrit` le montre :
    /// aucune ligne du programme n'en est la cause.
    pub(crate) fn imposer_le_debogueur(&mut self, ecrit: String) {
        if let Some(s) = &mut self.suivi {
            let ici = Etendue::nouvelle(1, 1, ecrit.chars().count());
            let mut raison = s.raison(Cause::Calcul, ici, Vec::new());
            raison.condition = None;
            raison.source = Rc::new(Source {
                nom: "débogueur".into(),
                texte: ecrit,
            });
            s.imposee = Some(Rc::new(raison));
        }
    }

    /// `objet[rang]`, ou `objet.nom`, vient d'être changé depuis l'éditeur.
    pub(crate) fn noter_membre_change(&mut self, objet: &Valeur, rang: Membre, ecrit: String) {
        let place = match rang {
            Membre::Element(rang) => place(objet, rang),
            Membre::Attribut(nom) => Some(attribut(nom)),
        };
        let geste = place.map_or(Geste::Tout, |p| Geste::Element(ecrit, p));
        self.noter_changement(objet, geste);
    }

    #[inline]
    pub(crate) fn fin_imposee(&mut self) {
        if let Some(s) = &mut self.suivi {
            s.imposee = None;
        }
    }

    /// Au début d'un appel, une fois ses variables créées : les paramètres
    /// reçoivent la raison des valeurs données.
    #[cold]
    #[inline(never)]
    pub(crate) fn entrer_appel(&mut self, d: &Definition) -> Option<Box<Appelant>> {
        let base = self.base;
        let mut defauts = Vec::new();
        let s = self.suivi.as_mut()?;
        let comprehension = matches!(d.sorte, Sorte::Comprehension { .. });
        let appelant = Appelant {
            source: std::mem::replace(&mut s.source, d.source.clone()),
            ici: s.ici,
            lectures: std::mem::take(&mut s.lectures),
            conditions: std::mem::take(&mut s.conditions),
            cumule: std::mem::replace(&mut s.cumule, comprehension),
            internes: std::mem::take(&mut s.internes),
            omises: std::mem::take(&mut s.omises),
            motif: s.motif.take(),
        };
        if comprehension {
            s.internes.clone_from(&d.locales);
        }
        s.retour = None;
        s.imposee = None;
        s.locales.truncate(base);
        s.locales.resize(base + d.locales.len(), None);
        let arguments = std::mem::take(&mut s.arguments);
        let toutes = std::mem::take(&mut s.toutes);
        let mut expliques = vec![false; d.parametres.len()];
        // Un appel venu de Python ne dit pas ce qu'il a donné.
        if toutes {
            for (rang, p) in d.parametres.iter().enumerate() {
                if let Some(defaut) = &p.defaut {
                    let raison = Raison {
                        condition: None,
                        ..s.raison(Cause::Defaut, defaut.etendue, Vec::new())
                    };
                    defauts.push((rang, Rc::new(raison)));
                }
            }
        }
        let nombre = arguments.iter().filter(|(nom, _)| nom.is_none()).count();
        // « soi » est donné par Feron, il n'est pas dans les arguments.
        let soi = d.parametres.first().is_some_and(|p| &*p.nom == "soi");
        let decalage = usize::from(soi && nombre < d.parametres.len());
        let mut position = decalage;
        for (nom, raison) in arguments {
            let rang = match nom {
                Some(nom) => d.parametres.iter().position(|p| p.nom == nom),
                None => {
                    position += 1;
                    Some(position - 1).filter(|r| *r < d.parametres.len())
                }
            };
            let Some(rang) = rang else { continue };
            expliques[rang] = true;
            self.changer_raison(adresse_du_parametre(d, rang), Some(raison));
        }
        for (rang, raison) in defauts {
            if !expliques[rang] {
                self.changer_raison(adresse_du_parametre(d, rang), Some(raison));
            }
        }
        Some(Box::new(appelant))
    }

    #[cold]
    #[inline(never)]
    pub(crate) fn sortir_appel(
        &mut self,
        appelant: Appelant,
        d: &Definition,
        base: usize,
        flux: &Resultat<Flux>,
    ) {
        let Some(s) = &mut self.suivi else { return };
        let comprehension = matches!(d.sorte, Sorte::Comprehension { .. });
        if comprehension {
            s.trier_les_parts();
        }
        let internes = std::mem::replace(&mut s.lectures, appelant.lectures);
        let omises = std::mem::replace(&mut s.omises, appelant.omises);
        s.internes = appelant.internes;
        s.source = appelant.source;
        s.ici = appelant.ici;
        s.conditions = appelant.conditions;
        s.cumule = appelant.cumule;
        s.motif = appelant.motif;
        s.imposee = None;
        s.arguments.clear();
        s.toutes = false;
        s.locales.truncate(base);
        if !matches!(flux, Ok(Flux::Retour(_))) {
            s.retour = None;
        }
        // Une formule justifiée transmet sa justification à son résultat.
        if d.justification.is_some() {
            let motif = self.monde.histoires.borrow().motif(d);
            if let (Some(raison), Some(_)) = (s.retour.as_mut().and_then(Rc::get_mut), &motif) {
                raison.motif = motif;
            }
        }
        if comprehension {
            // Une variable de la compréhension s'explique par ce qu'elle
            // parcourt. Ce qu'on lit en elle, `ligne.prix`, compte.
            let mut annoncees = omises;
            for lien in internes {
                let debut = lien.nom.split(['.', '[']).next().unwrap_or_default();
                let interne = d.locales.iter().any(|l| &**l == debut);
                if interne && debut.len() == lien.nom.len() {
                    continue;
                }
                if annoncees > 0 && (interne || lien.nom.ends_with(')')) {
                    s.lire(Lien {
                        nom: lien.nom.clone(),
                        valeur: Apercu::Omises(annoncees),
                        raison: None,
                        creation: None,
                    });
                    annoncees = 0;
                }
                s.lire(lien);
            }
        }
    }

    /// Résultat d'une variable `toujours`.
    #[cold]
    #[inline(never)]
    pub(crate) fn calculer(&mut self, f: &Rc<Fonction>, e: Etendue) -> Resultat<Valeur> {
        // Une explication demande de refaire le calcul.
        if self.suivi.is_none() {
            if let Some(v) = self.formule_gardee(f) {
                return Ok(v);
            }
        }
        let marque = self.marque();
        self.oublier_arguments();
        // Un calcul qui change une collection se refait à chaque lecture : les
        // modifications se comptent le temps de le faire.
        let gardable =
            self.suivi.is_none() && self.monde.formules_gardees.get() && Self::formule_lisible(f);
        let avant = gardable.then(|| self.monde.ecouter());
        let v = self.appeler_formule(f, e);
        let intact = avant.is_some_and(|avant| self.monde.fin_d_ecoute(avant));
        let v = v.map_err(|mut erreur| {
            self.montrer_le_cycle(f, &mut erreur);
            erreur
        })?;
        if self.suivi.is_some() {
            self.noter_appel(f.definition.nom.to_string(), marque, &v);
        } else if intact {
            self.garder_formule(f, &v);
        }
        Ok(v)
    }

    /// La justification de l'instruction qui va s'exécuter.
    pub(crate) fn annoncer_motif(&mut self, motif: Rc<Motif>) {
        if let Some(s) = &mut self.suivi {
            s.motif = Some(motif);
        }
    }

    pub(crate) fn oublier_motif(&mut self) {
        if let Some(s) = &mut self.suivi {
            s.motif = None;
        }
    }

    /// La justification d'une formule, qui vaut pour chacune de ses lectures.
    pub(crate) fn retenir_motif(&mut self, d: &Rc<Definition>, motif: Rc<Motif>) {
        if self.suivi.is_some() {
            let mut histoires = self.monde.histoires.borrow_mut();
            histoires.motifs.insert(Rc::as_ptr(d), (d.clone(), motif));
        }
    }

    /// `pourquoi x`
    #[cold]
    #[inline(never)]
    pub(crate) fn pourquoi(
        &mut self,
        e: &Expression,
        facon: Facon,
        etendue: Etendue,
    ) -> Resultat<()> {
        let reponse = self.reponse(e, facon, etendue)?;
        let texte = match (facon, &reponse) {
            (Facon::Donnees, _) => self.json(&reponse, Some(2), etendue)?,
            _ => self.en_texte(&reponse, etendue)?,
        };
        self.ecrire(&(texte + "\n"), etendue)
    }

    /// La réponse à `pourquoi x` : un texte, sans la fin de sa dernière ligne,
    /// ou un dictionnaire.
    #[cold]
    #[inline(never)]
    pub(crate) fn reponse(
        &mut self,
        e: &Expression,
        facon: Facon,
        etendue: Etendue,
    ) -> Resultat<Valeur> {
        let source = self.source_suivie();
        let ligne = extrait(&source, etendue.ligne);
        let ecrit = ligne.strip_prefix("pourquoi").unwrap_or(&ligne);
        let ecrit = question(ecrit);
        self.raconter(e, facon, etendue, source, &ecrit)
    }

    /// La réponse à un `pourquoi` posé au débogueur, pendant un arrêt dans
    /// `source`.
    pub(crate) fn expliquer(
        &mut self,
        e: &Expression,
        source: &Rc<Source>,
        ecrit: &str,
    ) -> Resultat<String> {
        let Some(s) = &mut self.suivi else {
            return Ok(String::new());
        };
        // L'instruction arrêtée n'a pas commencé : ses lectures ne comptent
        // pas encore.
        s.lectures.clear();
        let avant = std::mem::replace(&mut s.source, source.clone());
        let reponse = self.raconter(e, Facon::Technique, sans_endroit(), source.clone(), ecrit);
        if let Some(s) = &mut self.suivi {
            s.source = avant;
            s.lectures.clear();
        }
        Ok(self.en_texte(&reponse?, sans_endroit())? + "\n")
    }

    /// Dit d'où vient la valeur de `e`, que le programme écrit `ecrit`. Une
    /// question ne change rien : ce que `e` modifie est remis comme avant.
    fn raconter(
        &mut self,
        e: &Expression,
        facon: Facon,
        etendue: Etendue,
        source: Rc<Source>,
        ecrit: &str,
    ) -> Resultat<Valeur> {
        let monde = self.monde.clone();
        let hasard = monde.hasard.get();
        let avant = monde.question.replace(true);
        let reponse = self.sans_trace(e.etendue, |ev| {
            ev.raconter_ici(e, facon, etendue, source, ecrit)
        });
        monde.question.set(avant);
        monde.hasard.set(hasard);
        reponse?
    }

    fn raconter_ici(
        &mut self,
        e: &Expression,
        facon: Facon,
        etendue: Etendue,
        source: Rc<Source>,
        ecrit: &str,
    ) -> Resultat<Valeur> {
        let v = self.evaluer(e)?;
        // Les changements d'une collection sont montrés à part, dans l'ordre.
        let propre = match &e.noeud {
            Noeud::Nom(variable) => self.raison_de(variable.adresse),
            _ => None,
        };
        let Some(s) = &mut self.suivi else {
            return Ok(Valeur::texte(""));
        };
        let mut liens = std::mem::take(&mut s.lectures);
        let appel = matches!(e.noeud, Noeud::Appel(..) | Noeud::Methode(..));
        // La dernière lecture répond à la question si elle porte le nom de ce
        // qui est demandé : `longueur(l)` ne vaut pas `l`.
        let demandee = |l: &Lien| match &e.noeud {
            Noeud::Element(ou, _) => l
                .nom
                .strip_prefix(&*nommer(ou))
                .is_some_and(|reste| reste.starts_with('[')),
            Noeud::Nom(_) | Noeud::Attribut(..) | Noeud::Appel(..) | Noeud::Methode(..) => {
                *l.nom == *nommer(e)
            }
            _ => false,
        };
        // Dans `stock[article]`, `article` précède l'élément lui-même.
        let seule = liens.len() == 1 || matches!(e.noeud, Noeud::Element(..));
        let mut racine = match liens.pop_if(|l| seule && demandee(l)) {
            Some(lien) if appel => Lien {
                nom: ecrit.into(),
                ..lien
            },
            Some(lien) => lien,
            None => {
                let calcul = s.raison(Cause::Ecrite, etendue, liens);
                Lien {
                    nom: ecrit.into(),
                    valeur: Apercu::de(&v),
                    raison: (!calcul.liens.is_empty()).then(|| Rc::new(calcul)),
                    creation: None,
                }
            }
        };
        racine.raison = propre.or(racine.raison);
        // Le calcul écrit après `pourquoi` n'a pas à se citer lui-même.
        let question = racine
            .raison
            .as_ref()
            .is_some_and(|raison| raison.etendue == etendue && Rc::ptr_eq(&raison.source, &source));
        let programme = self.monde.programme.get().and_then(|p| p.file_name());
        let mut dessin = Dessin {
            source,
            programme: programme.map(|n| n.to_string_lossy().into_owned()),
            texte: String::new(),
            lignes: 0,
            vues: Vec::new(),
            chemin: Vec::new(),
        };
        match facon {
            Facon::Technique => {}
            Facon::Claire => return Ok(Valeur::texte(clair::en_clair(&dessin, &racine, question))),
            Facon::Donnees => return clair::en_donnees(&racine, question, e.etendue),
        }
        let _ = write!(dessin.texte, "{} vaut {}", racine.nom, racine.montree());
        if let (false, Some(raison)) = (question, &racine.raison) {
            dessin.origine(raison);
        }
        dessin.texte.push('\n');
        // Une collection a pu changer depuis qu'elle est dans la variable.
        let histoire = adresse(&v).and_then(|(a, _)| self.monde.histoires.borrow().histoire(a));
        dessin.racine(racine.raison.as_ref(), histoire.as_ref());
        dessin.texte.truncate(dessin.texte.trim_end().len());
        Ok(Valeur::texte(dessin.texte))
    }
}

/// Où commence le commentaire d'une ligne, et combien de parenthèses elle
/// laisse ouvertes.
fn ouvertures(ligne: &str) -> (usize, isize) {
    let (mut texte, mut echappe, mut ouvertes) = (None, false, 0);
    for (i, c) in ligne.char_indices() {
        match (texte, c) {
            _ if echappe => echappe = false,
            (Some(_), '\\') => echappe = true,
            (Some(fin), _) if c == fin => texte = None,
            (Some(_), _) => {}
            (None, '"' | '\'') => texte = Some(c),
            (None, '#') => return (i, ouvertes),
            (None, '(' | '[' | '{') => ouvertes += 1,
            (None, ')' | ']' | '}') => ouvertes -= 1,
            _ => {}
        }
    }
    (ligne.len(), ouvertes)
}

/// Ligne du programme, sans son retrait. Tant qu'une parenthèse reste ouverte,
/// les suivantes en font partie.
fn extrait(source: &Source, ligne: usize) -> String {
    const LARGEUR: usize = 90;
    let mut lignes = source.texte.split('\n').skip(ligne.wrapping_sub(1));
    let mut texte = lignes.next().unwrap_or("").trim().to_string();
    let (code, mut ouvertes) = ouvertures(&texte);
    if ouvertes > 0 {
        texte.truncate(code);
    }
    while ouvertes > 0 && texte.len() < 4 * LARGEUR {
        let Some(suite) = lignes.next() else { break };
        let (code, autres) = ouvertures(suite);
        ouvertes += autres;
        if !suite[..code].trim().is_empty() {
            texte.truncate(texte.trim_end().len());
            texte.push(' ');
            texte.push_str(suite[..code].trim());
        }
    }
    if texte.chars().count() <= LARGEUR {
        return texte;
    }
    let debut: String = texte.chars().take(LARGEUR - 3).collect();
    format!("{debut}...")
}

/// Ce que demande `pourquoi`, sans `comme raison` ni commentaire.
fn question(ecrit: &str) -> String {
    let ecrit = ecrit[..ouvertures(ecrit).0].trim();
    let question = match ecrit.rsplit_once(" comme ") {
        Some((avant, nom)) if nom.trim().chars().all(|c| c.is_alphanumeric() || c == '_') => avant,
        _ => ecrit,
    };
    let question = question.trim();
    let question = ["clair", "données"]
        .iter()
        .find_map(|f| question.strip_suffix(f)?.trim_end().strip_suffix(" en"))
        .unwrap_or(question);
    question.trim().to_string()
}

/// L'instruction sans ce qui suit `parce que`.
fn sans_motif(code: &str) -> &str {
    let mut texte = None;
    let mut echappe = false;
    for (i, c) in code.char_indices() {
        match (texte, c) {
            _ if echappe => echappe = false,
            (Some(_), '\\') => echappe = true,
            (Some(fin), _) if c == fin => texte = None,
            (Some(_), _) => {}
            (None, '"' | '\'') => texte = Some(c),
            (None, ' ') if code[i..].starts_with(" parce que ") => return code[..i].trim_end(),
            _ => {}
        }
    }
    code
}

fn adresse_du_parametre(d: &Definition, rang: usize) -> Adresse {
    let partage = d.parametres_partages.iter().find(|(r, _)| *r == rang);
    partage.map_or(Adresse::Locale(rang), |(_, case)| Adresse::Partagee(*case))
}

fn rang_ecrit(n: usize, premier: &str) -> String {
    match n {
        1 => format!("1{premier}"),
        n => format!("{n}e"),
    }
}

struct Dessin {
    /// Texte où se trouve `pourquoi`.
    source: Rc<Source>,
    /// Nom du fichier lancé : son texte, lui, n'a pas de nom.
    programme: Option<String>,
    texte: String,
    lignes: usize,
    vues: Vec<*const Raison>,
    /// Instructions en cours d'explication, de la racine à la branche.
    chemin: Vec<Rc<Raison>>,
}

impl Dessin {
    /// « ligne 3 », avec le fichier si ce n'est pas celui du programme.
    fn endroit(&self, r: &Raison) -> String {
        let ligne = r.etendue.ligne;
        if Rc::ptr_eq(&r.source, &self.source) {
            return format!("ligne {ligne}");
        }
        match (&*r.source.nom, &self.programme) {
            _ if r.source.texte.is_empty() => String::new(),
            // Une saisie précédente de la console n'a pas de numéro utile.
            ("", None) => String::new(),
            ("", Some(programme)) => format!("{programme}, ligne {ligne}"),
            (nom, _) => format!("{nom}, ligne {ligne}"),
        }
    }

    /// La fin de la ligne : l'instruction qui a donné la valeur.
    fn origine(&mut self, r: &Raison) {
        let endroit = self.endroit(r);
        let code = extrait(&r.source, r.etendue.ligne);
        // Une valeur secrète est souvent écrite dans son instruction.
        let code = if r.secrete() { "" } else { sans_motif(&code) };
        let nature = match r.cause {
            Cause::Calcul | Cause::Ecrite => String::new(),
            Cause::Donnee => "valeur donnée".into(),
            Cause::Defaut => "valeur par défaut".into(),
            Cause::Tour(n) => format!("{} tour", rang_ecrit(n, "er")),
            Cause::Echec => "erreur survenue".into(),
            Cause::Condition(_) => return,
        };
        let place = match (r.cause, &*endroit, code) {
            (Cause::Ecrite, e, _) if !e.is_empty() => e.into(),
            (_, "", code) => code.into(),
            (_, e, "") => e.into(),
            (_, e, code) => format!("{e} : {code}"),
        };
        for morceau in [nature, place] {
            if !morceau.is_empty() {
                let _ = write!(self.texte, ", {morceau}");
            }
        }
        if r.fois > 1 {
            let _ = write!(self.texte, " ({} fois)", r.fois);
        }
        if let Some(motif) = r.motif.as_ref().and_then(|m| m.texte()) {
            let _ = write!(self.texte, ", parce que « {motif} »");
        }
    }

    fn racine(&mut self, raison: Option<&Rc<Raison>>, histoire: Option<&Histoire>) {
        let mut enfants = raison.map_or_else(Vec::new, enfants);
        self.vues.extend(raison.map(Rc::as_ptr));
        if let Some(h) = histoire {
            if h.omis > 0 {
                let s = if h.omis > 1 { "s" } else { "" };
                enfants.push(Enfant::Note(format!(
                    "{} autre{s} modification{s} avant",
                    h.omis
                )));
            }
            enfants.extend(h.changements.iter().cloned().map(Enfant::Changement));
        }
        self.chemin.extend(raison.cloned());
        self.branches(&enfants, "", 1, 0);
    }

    /// `reserve` compte les lignes promises aux branches voisines : détailler
    /// l'une ne doit pas en cacher une autre.
    fn branches(&mut self, liste: &[Enfant], prefixe: &str, niveau: usize, reserve: usize) {
        for (i, enfant) in liste.iter().enumerate() {
            let voisines = liste.len() - i - 1;
            self.lignes += 1;
            if self.lignes > LIGNES {
                let _ = writeln!(self.texte, "{prefixe}└─ {} autres", voisines + 1);
                return;
            }
            self.texte.push_str(prefixe);
            self.texte
                .push_str(if voisines == 0 { "└─ " } else { "├─ " });
            let raison = self.enfant(enfant);
            let suite = raison
                .filter(|r| !self.vues.contains(&Rc::as_ptr(r)))
                .map(|r| (r, enfants(r)))
                .filter(|(_, suite)| !suite.is_empty());
            let Some((raison, suite)) = suite else {
                self.texte.push('\n');
                continue;
            };
            // Une boucle repasse par les mêmes instructions : les expliquer une
            // fois suffit.
            let repasse = self.chemin.iter().any(|c| {
                c.cause == raison.cause
                    && c.etendue == raison.etendue
                    && Rc::ptr_eq(&c.source, &raison.source)
            });
            let reserve = reserve + voisines;
            if repasse || niveau >= NIVEAUX || self.lignes + reserve + suite.len() > LIGNES {
                self.texte.push_str(" (suite non montrée)\n");
                continue;
            }
            self.texte.push('\n');
            self.vues.push(Rc::as_ptr(raison));
            self.chemin.push(raison.clone());
            let marge = if voisines == 0 { "   " } else { "│  " };
            self.branches(&suite, &format!("{prefixe}{marge}"), niveau + 1, reserve);
            self.chemin.pop();
        }
    }

    /// Écrit une ligne, et renvoie ce qui l'explique.
    fn enfant<'a>(&mut self, enfant: &'a Enfant) -> Option<&'a Rc<Raison>> {
        let lien = match enfant {
            Enfant::Note(note) => {
                self.texte.push_str(note);
                return None;
            }
            Enfant::Condition(r, repris) => {
                let verdict = match r.cause {
                    Cause::Condition(false) => "faux",
                    _ => "vrai",
                };
                let code = extrait(&r.source, r.etendue.ligne);
                let code = code.trim_end_matches(':');
                let quand = if *repris { ", la dernière fois," } else { "" };
                let _ = match r.touche_un_secret() {
                    true => write!(
                        self.texte,
                        "car{quand} une condition sur une valeur {MASQUE} l'a voulu"
                    ),
                    false => write!(self.texte, "car{quand} « {code} » est {verdict}"),
                };
                let endroit = self.endroit(r);
                if !endroit.is_empty() {
                    let _ = write!(self.texte, ", {endroit}");
                }
                return Some(r);
            }
            Enfant::Changement(r) => {
                self.texte.push_str("puis modifié");
                self.origine(r);
                return Some(r);
            }
            Enfant::Lien(l) => l,
            Enfant::Depart(l) => {
                self.texte.push_str("au départ, ");
                l
            }
            Enfant::Passage(n, l) => {
                let _ = write!(self.texte, "la {} fois, ", rang_ecrit(*n, "re"));
                l
            }
        };
        if let Apercu::Omises(_) = lien.valeur {
            self.texte.push_str(&lien.valeur.texte());
            return None;
        }
        let _ = write!(self.texte, "{} valait {}", lien.nom, lien.montree());
        if let Some(r) = &lien.raison {
            self.origine(r);
        }
        lien.raison.as_ref()
    }
}

/// Ce qu'il y a à dire d'une étape, dans l'ordre.
fn enfants(r: &Rc<Raison>) -> Vec<Enfant> {
    let mut enfants = Vec::new();
    let condition = r.condition.iter().cloned();
    enfants.extend(condition.map(|c| Enfant::Condition(c, r.fois > 1)));
    enfants.extend(r.depart.iter().cloned().map(Enfant::Depart));
    enfants.extend(r.liens.iter().cloned().map(Enfant::Lien));
    let avant = r.fois - r.passages.len().min(r.fois);
    let montres = r.passages.iter().any(|p| !p.is_empty());
    if montres && avant > 0 {
        let s = if avant > 1 { "s" } else { "" };
        enfants.push(Enfant::Note(format!("et {avant} autre{s} avant")));
    }
    for (i, passage) in r.passages.iter().enumerate() {
        let liens = passage.iter().cloned();
        enfants.extend(liens.map(|l| Enfant::Passage(avant + i + 1, l)));
    }
    if r.coupee {
        enfants.push(Enfant::Note("la suite n'a pas été gardée".into()));
    }
    enfants
}

enum Enfant {
    Lien(Lien),
    Depart(Lien),
    /// Une part, et le passage qui l'a ajoutée.
    Passage(usize, Lien),
    /// Vrai si l'instruction a repris son résultat : la condition est celle du
    /// dernier passage.
    Condition(Rc<Raison>, bool),
    Changement(Rc<Raison>),
    Note(String),
}
