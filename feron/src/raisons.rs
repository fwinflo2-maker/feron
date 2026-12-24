//! `pourquoi x` : d'où vient une valeur.
//!
//! Quand un programme emploie `pourquoi`, l'évaluateur note chaque variable
//! lue, puis range ces lectures avec la valeur qu'elles ont servi à calculer.
//! Sans `pourquoi`, il ne reste qu'un test par instruction.
//!
//! Une raison est immuable et partagée. Sa profondeur est bornée : une longue
//! boucle n'accumule pas toute son histoire, et la mémoire se libère sans
//! épuiser la pile.

use crate::ast::{Adresse, Definition, Expression, Noeud, Sorte, Source, Variable};
use crate::erreurs::Etendue;
use crate::eval::{Evaluateur, Flux};
use crate::lexer::{decouper, TypeJeton};
use crate::monde::Module;
use crate::valeurs::{Case, Dictionnaire, Fonction, Liste, Objet, Resultat, Valeur};
use std::cell::RefCell;
use std::collections::HashMap;
use std::fmt::Write;
use std::rc::{Rc, Weak};

/// Étapes gardées derrière une valeur.
const PROFONDEUR: usize = 40;
/// Étapes et lignes montrées par `pourquoi`.
const NIVEAUX: usize = 6;
const LIGNES: usize = 25;
/// Dernières modifications gardées pour une collection.
const CHANGEMENTS: usize = 5;
/// Lectures gardées pour une seule instruction.
const LECTURES: usize = 24;

/// Ce qui a donné sa valeur à une variable.
#[derive(Clone, Copy, PartialEq)]
enum Cause {
    /// Un calcul.
    Calcul,
    /// Une valeur écrite dans le programme.
    Ecrite,
    /// Un paramètre.
    Donnee,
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
    liens: Vec<Lien>,
    /// Condition qui a mené à cette instruction.
    condition: Option<Rc<Raison>>,
    profondeur: usize,
    /// Vrai si la suite de l'histoire n'a pas été gardée.
    coupee: bool,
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
    elements: HashMap<String, Rc<Raison>>,
    changements: Vec<Rc<Raison>>,
    /// Dernier changement qui a pu déplacer tous les éléments.
    general: Option<Rc<Raison>>,
    omis: usize,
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
    /// Taille à partir de laquelle chercher ce qui a disparu.
    menage: usize,
}

/// Ce que note un évaluateur pendant l'exécution.
pub(crate) struct Suivi {
    source: Rc<Source>,
    ici: Etendue,
    ecrite: bool,
    lectures: Vec<Lien>,
    conditions: Vec<Rc<Raison>>,
    /// Raisons des variables locales, aux mêmes rangs.
    pub(crate) locales: Vec<Option<Rc<Raison>>>,
    /// Raisons des valeurs données à la fonction qui va être appelée.
    arguments: Vec<(Option<Rc<str>>, Rc<Raison>)>,
    /// Raison de la valeur que vient de renvoyer une fonction.
    retour: Option<Rc<Raison>>,
    /// Raison à donner à la prochaine variable écrite.
    imposee: Option<Rc<Raison>>,
    /// Vrai dans une compréhension : ses lectures comptent toutes.
    cumule: bool,
}

/// État de la fonction appelante, à remettre à la fin de l'appel.
pub(crate) struct Appelant {
    source: Rc<Source>,
    ici: Etendue,
    lectures: Vec<Lien>,
    conditions: Vec<Rc<Raison>>,
    cumule: bool,
}

/// Vrai si le programme contient l'instruction `pourquoi`.
pub(crate) fn demandees(source: &str) -> bool {
    source.contains("pourquoi")
        && decouper(source).is_ok_and(|jetons| {
            jetons.windows(2).any(|j| {
                matches!(&j[0].genre, TypeJeton::Nom(n) if n == "pourquoi")
                    && matches!(j[1].genre, TypeJeton::Nom(_))
            })
        })
}

fn sans_endroit() -> Etendue {
    Etendue::nouvelle(0, 0, 0)
}

impl Apercu {
    fn de(v: &Valeur) -> Self {
        match v {
            Valeur::Entier(_)
            | Valeur::Decimal(_)
            | Valeur::Exact(_)
            | Valeur::Texte(_)
            | Valeur::Booleen(_)
            | Valeur::Rien => Self::Simple(v.clone()),
            _ => Self::Resume(resumer(v, true).into()),
        }
    }

    fn texte(&self) -> String {
        match self {
            Self::Simple(v) => resumer(v, true),
            Self::Resume(t) => t.to_string(),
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
        | Noeud::Decimal(_)
        | Noeud::Texte(_)
        | Noeud::Booleen(_)
        | Noeud::Rien => true,
        Noeud::Unaire(_, a) => est_ecrite(a),
        Noeud::Liste(l) | Noeud::Tuple(l) => l.iter().all(est_ecrite),
        Noeud::Dictionnaire(d) => d.iter().all(|(c, v)| est_ecrite(c) && est_ecrite(v)),
        _ => false,
    }
}

/// Clé sous laquelle une collection range la raison d'un élément.
fn element(objet: &Valeur, rang: &Valeur) -> Option<String> {
    match (objet, rang) {
        _ if objet.est_ailleurs() => None,
        (Valeur::Liste(l), Valeur::Entier(n)) => {
            let longueur = l.0.borrow().len();
            crate::operations::rang(*n, longueur).map(|n| n.to_string())
        }
        (
            Valeur::Dictionnaire(_),
            Valeur::Entier(_) | Valeur::Texte(_) | Valeur::Booleen(_) | Valeur::Rien,
        ) => Some(rang.representation()),
        _ => None,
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
            elements: HashMap::new(),
            changements: Vec::new(),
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

impl Raison {
    /// La même étape, sans ce qui la précède.
    fn couper(&self) -> Rc<Raison> {
        Rc::new(Raison {
            cause: self.cause,
            source: self.source.clone(),
            etendue: self.etendue,
            fois: self.fois,
            depart: None,
            liens: Vec::new(),
            condition: None,
            profondeur: 1,
            coupee: true,
        })
    }
}

impl Lien {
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
            lectures: Vec::new(),
            conditions: Vec::new(),
            locales: Vec::new(),
            arguments: Vec::new(),
            retour: None,
            imposee: None,
            cumule: false,
        }
    }

    fn lire(&mut self, lien: Lien) {
        let connue = |l: &Lien| {
            l.nom == lien.nom
                && match (&l.raison, &lien.raison) {
                    (Some(a), Some(b)) => Rc::ptr_eq(a, b),
                    (None, None) => true,
                    _ => self.cumule,
                }
        };
        if self.lectures.len() < LECTURES && !self.lectures.iter().any(connue) {
            self.lectures.push(lien);
        }
    }

    fn raison(&self, cause: Cause, etendue: Etendue, mut liens: Vec<Lien>) -> Raison {
        for lien in &mut liens {
            lien.creation = None;
        }
        let mut condition = self.conditions.last().cloned();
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
            liens,
            condition,
            profondeur: profondeur + 1,
            coupee: false,
        }
    }

    /// Raison de ce que l'instruction en cours range sous `nom`.
    fn ecriture(&mut self, nom: &str, ancienne: Option<&Rc<Raison>>) -> Rc<Raison> {
        if let Some(raison) = &self.imposee {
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
        let mut raison = self.raison(cause, self.ici, liens);
        if let Some(a) = reprise {
            raison.fois = a.fois + 1;
            raison.depart = match &a.depart {
                Some(depart) => Some(depart.clone()),
                None => a.liens.iter().find(|l| &*l.nom == nom).cloned(),
            };
            let depart = raison.depart.as_mut().map_or(0, Lien::borner);
            raison.profondeur = raison.profondeur.max(depart + 1);
        }
        Rc::new(raison)
    }
}

/// Les crochets de l'évaluateur. Sans `pourquoi`, `suivi` est vide et chacun
/// se réduit à un test.
impl Evaluateur {
    /// Commence à suivre les valeurs si un programme l'a demandé.
    pub(crate) fn suivre(&mut self, source: &Rc<Source>) {
        if self.suivi.is_none() && self.monde.observer.get() {
            self.suivi = Some(Box::new(Suivi::nouveau(source.clone())));
        }
    }

    /// Un module importé a pu demander le suivi.
    pub(crate) fn suivre_module(&mut self) {
        if self.suivi.is_none() && self.monde.observer.get() {
            self.suivre(&Rc::default());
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

    pub(crate) fn endroit_suivi(&self) -> Etendue {
        self.suivi.as_ref().map_or_else(sans_endroit, |s| s.ici)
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
            s.imposee = None;
            s.arguments.clear();
            if !s.cumule {
                s.lectures.clear();
            }
        }
    }

    pub(crate) fn noter_ecrite(&mut self, e: &Expression) {
        if let Some(s) = &mut self.suivi {
            s.ecrite = est_ecrite(e);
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
            histoires.collections.get(&a)?.changements.last().cloned()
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
        let nom = format!("{}[{}]", nommer(ou), resumer(rang, false));
        let cle = element(objet, rang);
        self.noter_membre(nom, cle, objet, v, (debut, apres));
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
        self.noter_membre(complet, Some(format!(".{nom}")), objet, v, (debut, apres));
    }

    fn noter_membre(
        &mut self,
        nom: String,
        cle: Option<String>,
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
                .and_then(|h| h.elements.get(&cle?).or(h.general.as_ref()))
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

    /// Une collection ou un objet vient de changer. `cible` nomme l'élément
    /// écrit ; sans elle, tous les éléments ont pu bouger.
    #[cold]
    #[inline(never)]
    pub(crate) fn noter_changement(
        &mut self,
        objet: &Valeur,
        cible: Option<(String, Option<String>)>,
        garde_les_rangs: bool,
    ) {
        let Some(s) = &mut self.suivi else { return };
        let mut histoires = self.monde.histoires.borrow_mut();
        let Some(histoire) = histoires.collection(objet) else {
            return;
        };
        let raison = match cible {
            Some((nom, Some(cle))) => {
                let raison = s.ecriture(&nom, histoire.elements.get(&cle));
                histoire.elements.insert(cle, raison.clone());
                raison
            }
            autre => {
                if !garde_les_rangs {
                    histoire.elements.clear();
                }
                let nom = autre.map_or(String::new(), |(nom, _)| nom);
                let raison = s.ecriture(&nom, None);
                histoire.general = Some(raison.clone());
                raison
            }
        };
        histoire.changements.push(raison);
        if histoire.changements.len() > CHANGEMENTS {
            histoire.changements.remove(0);
            histoire.omis += 1;
        }
    }

    pub(crate) fn noter_element_ecrit(&mut self, ou: &Expression, objet: &Valeur, rang: &Valeur) {
        if self.suivi.is_some() {
            let nom = format!("{}[{}]", nommer(ou), resumer(rang, false));
            self.noter_changement(objet, Some((nom, element(objet, rang))), false);
        }
    }

    pub(crate) fn noter_attribut_ecrit(&mut self, ou: &Expression, objet: &Valeur, nom: &str) {
        if self.suivi.is_some() {
            let complet = format!("{}.{nom}", nommer(ou));
            self.noter_changement(objet, Some((complet, Some(format!(".{nom}")))), false);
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

    pub(crate) fn donner_arguments(&mut self, arguments: Vec<(Option<Rc<str>>, Rc<Raison>)>) {
        if let Some(s) = &mut self.suivi {
            s.arguments = arguments;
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
        let cle = match rang {
            Membre::Element(rang) => element(objet, rang),
            Membre::Attribut(nom) => Some(format!(".{nom}")),
        };
        self.noter_changement(objet, Some((ecrit, cle)), false);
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
        let s = self.suivi.as_mut()?;
        let comprehension = matches!(d.sorte, Sorte::Comprehension { .. });
        let appelant = Appelant {
            source: std::mem::replace(&mut s.source, d.source.clone()),
            ici: s.ici,
            lectures: std::mem::take(&mut s.lectures),
            conditions: std::mem::take(&mut s.conditions),
            cumule: std::mem::replace(&mut s.cumule, comprehension),
        };
        s.retour = None;
        s.imposee = None;
        s.locales.truncate(base);
        s.locales.resize(base + d.locales.len(), None);
        let arguments = std::mem::take(&mut s.arguments);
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
            let partagee = d.parametres_partages.iter().find(|(r, _)| *r == rang);
            let adresse = match partagee {
                Some((_, case)) => Adresse::Partagee(*case),
                None => Adresse::Locale(rang),
            };
            self.changer_raison(adresse, Some(raison));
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
        let internes = std::mem::replace(&mut s.lectures, appelant.lectures);
        s.source = appelant.source;
        s.ici = appelant.ici;
        s.conditions = appelant.conditions;
        s.cumule = appelant.cumule;
        s.imposee = None;
        s.arguments.clear();
        s.locales.truncate(base);
        if !matches!(flux, Ok(Flux::Retour(_))) {
            s.retour = None;
        }
        if matches!(d.sorte, Sorte::Comprehension { .. }) {
            for lien in internes {
                let debut = lien.nom.split(['.', '[']).next().unwrap_or_default();
                if !d.locales.iter().any(|l| &**l == debut) {
                    s.lire(lien);
                }
            }
        }
    }

    /// Résultat d'une variable `toujours`.
    #[cold]
    #[inline(never)]
    pub(crate) fn calculer(&mut self, f: &Fonction, e: Etendue) -> Resultat<Valeur> {
        let marque = self.marque();
        self.oublier_arguments();
        let v = self.appeler_formule(f, e)?;
        if self.suivi.is_some() {
            self.noter_appel(f.definition.nom.to_string(), marque, &v);
        }
        Ok(v)
    }

    /// `pourquoi x`
    #[cold]
    #[inline(never)]
    pub(crate) fn pourquoi(&mut self, e: &Expression, etendue: Etendue) -> Resultat<()> {
        let source = self.source_suivie();
        let ligne = extrait(&source, etendue.ligne);
        let ecrit = ligne.strip_prefix("pourquoi").unwrap_or(&ligne).trim();
        let texte = self.raconter(e, etendue, source, ecrit)?;
        self.ecrire(&texte, etendue)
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
        let texte = self.raconter(e, sans_endroit(), source.clone(), ecrit);
        if let Some(s) = &mut self.suivi {
            s.source = avant;
            s.lectures.clear();
        }
        texte
    }

    /// Dit d'où vient la valeur de `e`, que le programme écrit `ecrit`.
    fn raconter(
        &mut self,
        e: &Expression,
        etendue: Etendue,
        source: Rc<Source>,
        ecrit: &str,
    ) -> Resultat<String> {
        let v = self.evaluer(e)?;
        // Les changements d'une collection sont montrés à part, dans l'ordre.
        let propre = match &e.noeud {
            Noeud::Nom(variable) => self.raison_de(variable.adresse),
            _ => None,
        };
        let Some(s) = &mut self.suivi else {
            return Ok(String::new());
        };
        let mut liens = std::mem::take(&mut s.lectures);
        let simple = matches!(
            e.noeud,
            Noeud::Nom(_)
                | Noeud::Attribut(..)
                | Noeud::Element(..)
                | Noeud::Appel(..)
                | Noeud::Methode(..)
        );
        // Dans `stock[article]`, `article` précède l'élément lui-même.
        let mut racine = match liens.pop() {
            Some(lien) if simple && (liens.is_empty() || matches!(e.noeud, Noeud::Element(..))) => {
                lien
            }
            derniere => {
                liens.extend(derniere);
                let calcul = s.raison(Cause::Ecrite, etendue, std::mem::take(&mut liens));
                Lien {
                    nom: ecrit.into(),
                    valeur: Apercu::de(&v),
                    raison: (!calcul.liens.is_empty()).then(|| Rc::new(calcul)),
                    creation: None,
                }
            }
        };
        racine.raison = propre.or(racine.raison);
        let mut dessin = Dessin {
            source,
            texte: String::new(),
            lignes: 0,
            vues: Vec::new(),
            chemin: Vec::new(),
        };
        let _ = write!(
            dessin.texte,
            "{} vaut {}",
            racine.nom,
            racine.valeur.texte()
        );
        if let Some(raison) = &racine.raison {
            // Le calcul écrit après `pourquoi` n'a pas à se citer lui-même.
            if raison.etendue != etendue || !Rc::ptr_eq(&raison.source, &dessin.source) {
                dessin.origine(raison);
            }
        }
        dessin.texte.push('\n');
        // Une collection a pu changer depuis qu'elle est dans la variable.
        let histoire = adresse(&v).and_then(|(a, _)| self.monde.histoires.borrow().histoire(a));
        dessin.racine(racine.raison.as_ref(), histoire.as_ref());
        Ok(dessin.texte)
    }
}

/// Ligne du programme, sans son retrait.
fn extrait(source: &Source, ligne: usize) -> String {
    const LARGEUR: usize = 90;
    let texte = source.texte.split('\n').nth(ligne.wrapping_sub(1));
    let texte = texte.unwrap_or("").trim();
    if texte.chars().count() <= LARGEUR {
        return texte.to_string();
    }
    let debut: String = texte.chars().take(LARGEUR - 3).collect();
    format!("{debut}...")
}

struct Dessin {
    /// Texte où se trouve `pourquoi`.
    source: Rc<Source>,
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
            format!("ligne {ligne}")
        } else if r.source.nom.is_empty() {
            // Une saisie précédente de la console n'a pas de numéro utile.
            String::new()
        } else {
            format!("{}, ligne {ligne}", r.source.nom)
        }
    }

    /// La fin de la ligne : l'instruction qui a donné la valeur.
    fn origine(&mut self, r: &Raison) {
        let endroit = self.endroit(r);
        let code = extrait(&r.source, r.etendue.ligne);
        let place = match endroit.as_str() {
            "" => code.clone(),
            e => format!("{e} : {code}"),
        };
        let texte = match r.cause {
            Cause::Ecrite if !endroit.is_empty() => format!(", {endroit}"),
            Cause::Calcul | Cause::Ecrite => format!(", {place}"),
            Cause::Donnee => format!(", valeur donnée, {place}"),
            Cause::Tour(1) => format!(", 1er tour, {place}"),
            Cause::Tour(n) => format!(", {n}e tour, {place}"),
            Cause::Echec => format!(", erreur survenue, {place}"),
            Cause::Condition(_) => String::new(),
        };
        self.texte.push_str(&texte);
        if r.fois > 1 {
            let _ = write!(self.texte, " ({} fois)", r.fois);
        }
    }

    fn racine(&mut self, raison: Option<&Rc<Raison>>, histoire: Option<&Histoire>) {
        let mut enfants = raison.map_or_else(Vec::new, |r| self.enfants(r));
        if let Some(h) = histoire {
            if h.omis > 0 {
                enfants.push(Enfant::Note(format!(
                    "{} autres modifications avant",
                    h.omis
                )));
            }
            enfants.extend(h.changements.iter().cloned().map(Enfant::Changement));
        }
        self.chemin.extend(raison.cloned());
        self.branches(&enfants, "", 1);
    }

    fn enfants(&mut self, r: &Rc<Raison>) -> Vec<Enfant> {
        let adresse = Rc::as_ptr(r);
        if self.vues.contains(&adresse) {
            return Vec::new();
        }
        self.vues.push(adresse);
        let mut enfants = Vec::new();
        enfants.extend(r.condition.iter().cloned().map(Enfant::Condition));
        enfants.extend(r.depart.iter().cloned().map(Enfant::Depart));
        let lien = |l: &Lien| match r.fois {
            1 => Enfant::Lien(l.clone()),
            _ => Enfant::Dernier(l.clone()),
        };
        enfants.extend(r.liens.iter().map(lien));
        if r.coupee {
            enfants.push(Enfant::Note("la suite n'a pas été gardée".into()));
        }
        enfants
    }

    fn branches(&mut self, enfants: &[Enfant], prefixe: &str, niveau: usize) {
        for (i, enfant) in enfants.iter().enumerate() {
            let dernier = i + 1 == enfants.len();
            self.lignes += 1;
            if self.lignes > LIGNES {
                if self.lignes == LIGNES + 1 {
                    let _ = writeln!(self.texte, "{prefixe}└─ ...");
                }
                return;
            }
            self.texte.push_str(prefixe);
            self.texte.push_str(if dernier { "└─ " } else { "├─ " });
            let raison = match enfant {
                Enfant::Note(note) => {
                    self.texte.push_str(note);
                    None
                }
                Enfant::Condition(r) => {
                    let verdict = match r.cause {
                        Cause::Condition(false) => "faux",
                        _ => "vrai",
                    };
                    let code = extrait(&r.source, r.etendue.ligne);
                    let code = code.trim_end_matches(':');
                    let _ = write!(self.texte, "car « {code} » est {verdict}");
                    let endroit = self.endroit(r);
                    if !endroit.is_empty() {
                        let _ = write!(self.texte, ", {endroit}");
                    }
                    Some(r)
                }
                Enfant::Changement(r) => {
                    self.texte.push_str("puis modifié");
                    self.origine(r);
                    Some(r)
                }
                Enfant::Lien(l) | Enfant::Depart(l) | Enfant::Dernier(l) => {
                    self.texte.push_str(match enfant {
                        Enfant::Depart(_) => "au départ, ",
                        Enfant::Dernier(_) => "la dernière fois, ",
                        _ => "",
                    });
                    let _ = write!(self.texte, "{} valait {}", l.nom, l.valeur.texte());
                    if let Some(r) = &l.raison {
                        self.origine(r);
                    }
                    l.raison.as_ref()
                }
            };
            self.texte.push('\n');
            // Une boucle repasse par les mêmes instructions : les expliquer une
            // fois suffit.
            let connue = |r: &&Rc<Raison>| {
                let meme = |c: &Rc<Raison>| {
                    c.cause == r.cause && c.etendue == r.etendue && Rc::ptr_eq(&c.source, &r.source)
                };
                !self.chemin.iter().any(meme)
            };
            if let (Some(raison), true) = (raison.filter(connue), niveau < NIVEAUX) {
                self.chemin.push(raison.clone());
                let enfants = self.enfants(raison);
                let suite = format!("{prefixe}{}", if dernier { "   " } else { "│  " });
                self.branches(&enfants, &suite, niveau + 1);
                self.chemin.pop();
            }
        }
    }
}

enum Enfant {
    Lien(Lien),
    Depart(Lien),
    Dernier(Lien),
    Condition(Rc<Raison>),
    Changement(Rc<Raison>),
    Note(String),
}
