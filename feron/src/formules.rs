//! La mémoire de `toujours` : ne refaire que le calcul dont une donnée a
//! changé.
//!
//! Une formule ne travaille que si on la lit. Son résultat est gardé avec ce
//! dont il dépend : les variables lues, comparées à ce qu'elles valaient, et
//! les collections que l'on peut atteindre depuis elles, qui préviennent quand
//! elles changent. Rien n'est recalculé d'avance : aucun état intermédiaire ne
//! se voit, et l'ordre des changements n'a pas d'effet.
//!
//! Une formule n'est gardée que si tout ce qu'elle lit est connu en lisant le
//! programme. Une heure, un tirage, un fichier ou un objet Python la font
//! relire à chaque fois.

use crate::ast::{
    Action, Adresse, Argument, Arguments, Bloc, Cible, Definition, Expression, Morceau, Noeud,
    OpUnaire, Sorte, Variable,
};
use crate::erreurs::{Erreur, Genre};
use crate::eval::Evaluateur;
use crate::internes::{Interne, Methode};
use crate::monde::{Module, Monde};
use crate::valeurs::{demenagements, Case, Fonction, Valeur};
use std::cell::{Cell, OnceCell, RefCell};
use std::collections::{HashMap, HashSet};
use std::rc::{Rc, Weak};

/// Collections suivies une par une. Au-delà, le moindre changement d'une
/// collection du programme fait refaire le calcul.
const SUIVIES: usize = 4096;
/// Éléments regardés pour trouver ces collections.
const REGARDES: usize = 200_000;
/// Fonctions et formules lues l'une par l'autre.
const NIVEAUX: usize = 1000;
/// Lectures sans mémoire après des résultats gardés pour rien.
const REPOS: u32 = 64;

/// Nom lu par une formule ou par une fonction qu'elle appelle.
#[derive(Clone)]
enum Lue {
    Globale(Variable),
    /// Rang dans les variables partagées de la fonction.
    Case(usize),
}

/// Ce que lit une définition, trouvé une fois dans son texte.
pub(crate) struct Lecture {
    lues: Vec<Lue>,
    /// Méthodes et attributs demandés : une classe peut leur donner un sens
    /// que cette lecture ne voit pas.
    membres: Vec<Rc<str>>,
    /// Vrai si le calcul mérite d'être gardé : il appelle ou parcourt.
    lourde: bool,
}

/// `None` si la définition fait autre chose que lire et calculer.
#[derive(Default)]
pub(crate) struct Analyse(OnceCell<Option<Lecture>>);

/// Ce que valait une variable, sans retenir son contenu.
enum Empreinte {
    Entier(i64),
    Decimal(u64),
    Booleen(bool),
    Rien,
    Points,
    Interne(Interne),
    /// La référence faible empêche une autre valeur de prendre cette adresse.
    Place(*const (), #[allow(dead_code)] Retenue),
}

#[allow(dead_code)]
enum Retenue {
    Texte(Weak<String>),
    Autre(Box<dyn std::any::Any>),
}

enum Origine {
    Globale(Weak<Module>, usize),
    Case(Weak<RefCell<Option<Valeur>>>),
}

struct Dependance {
    origine: Origine,
    valait: Empreinte,
}

enum Contenus {
    /// Baissé dès qu'une des collections change.
    Intact(Rc<Cell<bool>>),
    /// Aucune collection du programme n'a changé depuis.
    Epoque(u64),
}

struct Gardee {
    resultat: Valeur,
    dependances: Vec<Dependance>,
    contenus: Contenus,
    /// Valeurs déjà parties chez Python : une de plus, et l'on refait.
    demenagements: u64,
    servi: Cell<bool>,
}

/// Mémoire d'une formule.
#[derive(Default)]
pub struct Memoire {
    gardee: RefCell<Option<Gardee>>,
    /// Lectures à laisser passer avant de garder de nouveau.
    repos: Cell<u32>,
    /// Résultats gardés de suite sans avoir servi.
    inutiles: Cell<u32>,
}

/// Collections dont un résultat gardé dépend.
#[derive(Default)]
pub(crate) struct Surveillance {
    suivies: RefCell<HashMap<*const (), Vec<Weak<Cell<bool>>>>>,
    /// Change à chaque modification d'une collection.
    epoque: Cell<u64>,
    /// Taille à partir de laquelle oublier ce qui ne sert plus.
    menage: Cell<usize>,
}

impl Surveillance {
    pub(crate) fn epoque(&self) -> u64 {
        self.epoque.get()
    }

    /// La collection à cette adresse va changer, ou vient d'être remise.
    pub(crate) fn prevenir(&self, adresse: *const ()) {
        self.epoque.set(self.epoque.get() + 1);
        if let Some(drapeaux) = self.suivies.borrow_mut().remove(&adresse) {
            for drapeau in drapeaux.iter().filter_map(Weak::upgrade) {
                drapeau.set(false);
            }
        }
    }

    /// Des valeurs partent chez Python, qui les changera sans prévenir.
    pub(crate) fn tout_oublier(&self) {
        self.epoque.set(self.epoque.get() + 1);
        for (_, drapeaux) in self.suivies.borrow_mut().drain() {
            for drapeau in drapeaux.iter().filter_map(Weak::upgrade) {
                drapeau.set(false);
            }
        }
    }

    fn suivre(&self, adresses: &HashSet<*const ()>) -> Rc<Cell<bool>> {
        let intact = Rc::new(Cell::new(true));
        let mut suivies = self.suivies.borrow_mut();
        for adresse in adresses {
            let drapeaux = suivies.entry(*adresse).or_default();
            drapeaux.retain(|d| d.strong_count() > 0);
            drapeaux.push(Rc::downgrade(&intact));
        }
        if suivies.len() > self.menage.get().max(1000) {
            suivies.retain(|_, d| d.iter().any(|d| d.strong_count() > 0));
            self.menage.set(2 * suivies.len());
        }
        intact
    }
}

/// Fonctions fournies qui ne font que calculer.
fn pure(i: Interne) -> bool {
    use Interne as I;
    matches!(
        i,
        I::Longueur
            | I::Type
            | I::Entier
            | I::Decimal
            | I::Exact
            | I::Texte
            | I::Booleen
            | I::Liste
            | I::Tuple
            | I::Dictionnaire
            | I::Intervalle
            | I::Minimum
            | I::Maximum
            | I::Somme
            | I::Arrondir
            | I::Absolu
            | I::Trier
            | I::Enumerer
            | I::Associer
            | I::EstUn
            | I::DiviserExact
            | I::Racine
            | I::Sinus
            | I::Cosinus
            | I::Tangente
            | I::Exponentielle
            | I::Logarithme
            | I::Plancher
            | I::Plafond
            | I::Pgcd
    )
}

/// Lit une définition et celles qu'elle contient.
struct Lecteur<'a> {
    lecture: Lecture,
    /// Pour chaque fonction ouverte, les rangs qu'elle prend à la précédente.
    captures: Vec<&'a [usize]>,
}

type Permis = Option<()>;

impl<'a> Lecteur<'a> {
    fn variable(&mut self, v: &Variable) -> Permis {
        match v.adresse {
            Adresse::Locale(_) => {}
            Adresse::Globale(_) => {
                let connue = |l: &Lue| matches!(l, Lue::Globale(a) if a.adresse == v.adresse);
                if !self.lecture.lues.iter().any(connue) {
                    self.lecture.lues.push(Lue::Globale(v.clone()));
                }
            }
            Adresse::Partagee(mut rang) => {
                // Remonte jusqu'à la définition lue ; une case créée en chemin
                // appartient au calcul lui-même.
                for captures in self.captures.iter().rev() {
                    match captures.get(rang) {
                        Some(dehors) => rang = *dehors,
                        None => return Some(()),
                    }
                }
                let connue = |l: &Lue| matches!(l, Lue::Case(r) if *r == rang);
                if !self.lecture.lues.iter().any(connue) {
                    self.lecture.lues.push(Lue::Case(rang));
                }
            }
            Adresse::Inconnue => return None,
        }
        Some(())
    }

    fn membre(&mut self, nom: &Rc<str>) {
        if !self.lecture.membres.contains(nom) {
            self.lecture.membres.push(nom.clone());
        }
    }

    fn arguments(&mut self, a: &'a Arguments) -> Permis {
        a.valeurs.iter().try_for_each(|a| match a {
            Argument::Simple(e)
            | Argument::Nomme(_, e)
            | Argument::Etoile(e)
            | Argument::Etoiles(e) => self.expression(e),
        })
    }

    fn interieure(&mut self, d: &'a Definition) -> Permis {
        for parametre in &d.parametres {
            if let Some(defaut) = &parametre.defaut {
                self.expression(defaut)?;
            }
        }
        self.captures.push(&d.captures);
        let permis = self.bloc(&d.corps);
        self.captures.pop();
        permis
    }

    fn expression(&mut self, e: &'a Expression) -> Permis {
        match &e.noeud {
            Noeud::Entier(_)
            | Noeud::Grand(_)
            | Noeud::Decimal(_)
            | Noeud::Texte(_)
            | Noeud::Booleen(_)
            | Noeud::Rien
            | Noeud::Points => Some(()),
            Noeud::Format(morceaux) => morceaux.iter().try_for_each(|m| match m {
                Morceau::Texte(_) => Some(()),
                Morceau::Valeur(e, _) => self.expression(e),
            }),
            Noeud::Nom(v) => self.variable(v),
            Noeud::Unaire(OpUnaire::Etaler, a) => {
                self.lecture.lourde = true;
                self.expression(a)
            }
            Noeud::Unaire(_, a) => self.expression(a),
            Noeud::Binaire(_, a, b) | Noeud::Element(a, b) => {
                self.expression(a)?;
                self.expression(b)
            }
            Noeud::Comparaison(a, suites) => {
                self.expression(a)?;
                suites.iter().try_for_each(|(_, _, b)| self.expression(b))
            }
            Noeud::Selon(trois) => {
                self.expression(&trois.0)?;
                self.expression(&trois.1)?;
                self.expression(&trois.2)
            }
            Noeud::Appel(cible, arguments) => {
                // Une fonction rendue par un calcul n'est pas connue d'avance.
                if !matches!(cible.noeud, Noeud::Nom(_)) {
                    return None;
                }
                self.lecture.lourde = true;
                self.expression(cible)?;
                self.arguments(arguments)
            }
            Noeud::Methode(objet, nom, methode, arguments) => {
                if methode.is_none_or(Methode::modifie) {
                    return None;
                }
                self.lecture.lourde = true;
                self.membre(nom);
                self.expression(objet)?;
                self.arguments(arguments)
            }
            Noeud::Attribut(objet, nom) => {
                self.membre(nom);
                self.expression(objet)
            }
            Noeud::Tranche(bornes) => bornes.iter().flatten().try_for_each(|b| self.expression(b)),
            Noeud::Liste(l) | Noeud::Tuple(l) => l.iter().try_for_each(|e| self.expression(e)),
            Noeud::Dictionnaire(paires) => paires.iter().try_for_each(|(c, v)| {
                self.expression(c)?;
                self.expression(v)
            }),
            Noeud::Comprehension(source, d) => {
                self.lecture.lourde = true;
                self.expression(source)?;
                self.interieure(d)
            }
            Noeud::Anonyme(d) => self.interieure(d),
            Noeud::Parent(..) => None,
        }
    }

    /// Une fonction ne donne de valeur qu'à ses propres variables.
    fn cible(&mut self, c: &'a Cible) -> Permis {
        match c {
            Cible::Nom(v) => matches!(v.adresse, Adresse::Locale(_)).then_some(()),
            Cible::Plusieurs(cibles, _) => cibles.iter().try_for_each(|c| self.cible(c)),
            Cible::Reste(c) => self.cible(c),
            Cible::Element(..) | Cible::Attribut(..) => None,
        }
    }

    fn bloc(&mut self, corps: &'a Bloc) -> Permis {
        corps.iter().try_for_each(|i| self.action(&i.action))
    }

    fn action(&mut self, action: &'a Action) -> Permis {
        match action {
            Action::Expression(e) | Action::Retourner(Some(e)) => self.expression(e),
            Action::Retourner(None) | Action::Arreter | Action::Continuer => Some(()),
            Action::Affectation(c, e) | Action::Modifier(c, _, e) => {
                self.expression(e)?;
                self.cible(c)
            }
            Action::Annotation(v, _, Some(e)) => {
                self.expression(e)?;
                matches!(v.adresse, Adresse::Locale(_)).then_some(())
            }
            Action::Si(branches, sinon) => {
                for (condition, corps) in branches {
                    self.expression(condition)?;
                    self.bloc(corps)?;
                }
                sinon.iter().try_for_each(|corps| self.bloc(corps))
            }
            Action::Choix(c) => self.bloc(&c.corps),
            Action::SansCas(e) => self.expression(e),
            Action::TantQue(condition, corps) => {
                self.lecture.lourde = true;
                self.expression(condition)?;
                self.bloc(corps)
            }
            Action::Pour(c, e, corps) => {
                self.lecture.lourde = true;
                self.expression(e)?;
                self.cible(c)?;
                self.bloc(corps)
            }
            Action::Recolter(a, b) => {
                self.expression(a)?;
                b.iter().try_for_each(|b| self.expression(b))
            }
            Action::Exiger(c) => {
                self.expression(&c.condition)?;
                c.message.iter().try_for_each(|m| self.expression(m))
            }
            _ => None,
        }
    }
}

impl Definition {
    fn lecture(&self) -> Option<&Lecture> {
        let lire = || {
            let mut lecteur = Lecteur {
                lecture: Lecture {
                    lues: Vec::new(),
                    membres: Vec::new(),
                    lourde: false,
                },
                captures: Vec::new(),
            };
            lecteur.bloc(&self.corps)?;
            Some(lecteur.lecture)
        };
        self.analyse.0.get_or_init(lire).as_ref()
    }
}

impl Empreinte {
    fn de(v: &Valeur) -> Self {
        fn autre<T: ?Sized + 'static>(x: &Rc<T>) -> Empreinte {
            let garde: Box<dyn std::any::Any> = Box::new(Rc::downgrade(x));
            Empreinte::Place(Rc::as_ptr(x).cast(), Retenue::Autre(garde))
        }
        match v {
            Valeur::Entier(n) => Self::Entier(*n),
            Valeur::Decimal(d) => Self::Decimal(d.to_bits()),
            Valeur::Booleen(b) => Self::Booleen(*b),
            Valeur::Rien => Self::Rien,
            Valeur::Points => Self::Points,
            Valeur::Interne(i) => Self::Interne(*i),
            Valeur::Texte(t) => Self::Place(Rc::as_ptr(t).cast(), Retenue::Texte(Rc::downgrade(t))),
            Valeur::Grand(x) => autre(x),
            Valeur::Exact(x) => autre(x),
            Valeur::Liste(x) => autre(x),
            Valeur::Tuple(x) => autre(x),
            Valeur::Dictionnaire(x) => autre(x),
            Valeur::Intervalle(x) => autre(x),
            Valeur::Fonction(x) | Valeur::Formule(x) => autre(x),
            Valeur::Classe(x) => autre(x),
            Valeur::Objet(x) => autre(x),
            Valeur::Methode(x) | Valeur::Parent(x) => autre(x),
            Valeur::Descripteur(x) => autre(x),
            Valeur::Module(x) => autre(x),
            Valeur::Tranche(x) => autre(x),
            Valeur::Externe(x) => autre(x),
        }
    }

    fn est(&self, v: &Valeur) -> bool {
        match (self, v) {
            (Self::Entier(a), Valeur::Entier(b)) => a == b,
            (Self::Decimal(a), Valeur::Decimal(b)) => *a == b.to_bits(),
            (Self::Booleen(a), Valeur::Booleen(b)) => a == b,
            (Self::Rien, Valeur::Rien) | (Self::Points, Valeur::Points) => true,
            (Self::Interne(a), Valeur::Interne(b)) => a == b,
            (Self::Place(a, _), _) => place(v) == Some(*a),
            _ => false,
        }
    }
}

/// Adresse de ce qu'une valeur désigne.
fn place(v: &Valeur) -> Option<*const ()> {
    Some(match v {
        Valeur::Texte(x) => Rc::as_ptr(x).cast(),
        Valeur::Grand(x) => Rc::as_ptr(x).cast(),
        Valeur::Exact(x) => Rc::as_ptr(x).cast(),
        Valeur::Liste(x) => Rc::as_ptr(x).cast(),
        Valeur::Tuple(x) => Rc::as_ptr(x).cast(),
        Valeur::Dictionnaire(x) => Rc::as_ptr(x).cast(),
        Valeur::Intervalle(x) => Rc::as_ptr(x).cast(),
        Valeur::Fonction(x) | Valeur::Formule(x) => Rc::as_ptr(x).cast(),
        Valeur::Classe(x) => Rc::as_ptr(x).cast(),
        Valeur::Objet(x) => Rc::as_ptr(x).cast(),
        Valeur::Methode(x) | Valeur::Parent(x) => Rc::as_ptr(x).cast(),
        Valeur::Descripteur(x) => Rc::as_ptr(x).cast(),
        Valeur::Module(x) => Rc::as_ptr(x).cast(),
        Valeur::Tranche(x) => Rc::as_ptr(x).cast(),
        Valeur::Externe(x) => Rc::as_ptr(x).cast(),
        _ => return None,
    })
}

/// Vrai si ce résultat ne peut pas être modifié par celui qui le reçoit.
fn figee(v: &Valeur) -> bool {
    match v {
        Valeur::Entier(_)
        | Valeur::Grand(_)
        | Valeur::Decimal(_)
        | Valeur::Exact(_)
        | Valeur::Texte(_)
        | Valeur::Booleen(_)
        | Valeur::Rien => true,
        Valeur::Tuple(t) => t.0.len() <= 16 && t.0.iter().all(figee),
        _ => false,
    }
}

impl Gardee {
    fn vaut_encore(&self, monde: &Monde) -> bool {
        let contenus = match &self.contenus {
            Contenus::Intact(intact) => intact.get(),
            Contenus::Epoque(n) => *n == monde.surveillance.epoque.get(),
        };
        contenus
            && self.demenagements == demenagements()
            && self.dependances.iter().all(|d| match &d.origine {
                Origine::Globale(module, rang) => module.upgrade().is_some_and(|m| {
                    let globales = m.globales.borrow();
                    let valeur = globales.valeurs.get(*rang).and_then(Option::as_ref);
                    valeur.is_some_and(|v| d.valait.est(v))
                }),
                Origine::Case(case) => case.upgrade().is_some_and(|c| {
                    let valeur = c.borrow();
                    valeur.as_ref().is_some_and(|v| d.valait.est(v))
                }),
            })
    }
}

/// Rassemble ce dont dépend un calcul qui vient d'être fait.
#[derive(Default)]
struct Releve {
    dependances: Vec<Dependance>,
    /// Fonctions et formules déjà lues.
    lues: HashSet<*const Fonction>,
    membres: Vec<Rc<str>>,
    /// Collections à parcourir.
    racines: Vec<Valeur>,
    lourde: bool,
}

impl Releve {
    fn fonction(&mut self, f: &Rc<Fonction>, niveau: usize) -> Permis {
        if !self.lues.insert(Rc::as_ptr(f)) {
            return Some(());
        }
        let attendue = f.definition.sorte == Sorte::Asynchrone;
        if niveau > NIVEAUX || f.modele.is_some() || attendue {
            return None;
        }
        let lecture = f.definition.lecture()?;
        // Une formule courte qui en lit une autre est gardée : la suivante la
        // relirait sinon autant de fois qu'elle est citée.
        self.lourde |= lecture.lourde || niveau > 0;
        self.membres.extend(lecture.membres.iter().cloned());
        for defaut in f.defauts.iter().flatten() {
            self.valeur(defaut, niveau)?;
        }
        for lue in &lecture.lues {
            let (origine, valeur) = match lue {
                Lue::Globale(v) => {
                    let Adresse::Globale(rang) = v.adresse else {
                        return None;
                    };
                    let globales = f.module.globales.borrow();
                    let valeur = globales.valeurs.get(rang)?.clone()?;
                    (Origine::Globale(Rc::downgrade(&f.module), rang), valeur)
                }
                // Au-delà, la variable naît avec l'appel : elle en fait partie.
                Lue::Case(rang) if *rang >= f.definition.captures.len() => continue,
                Lue::Case(rang) => {
                    let case: &Case = f.captures.get(*rang)?;
                    let valeur = case.borrow().clone()?;
                    (Origine::Case(Rc::downgrade(case)), valeur)
                }
            };
            self.dependances.push(Dependance {
                origine,
                valait: Empreinte::de(&valeur),
            });
            self.valeur(&valeur, niveau)?;
        }
        Some(())
    }

    fn valeur(&mut self, v: &Valeur, niveau: usize) -> Permis {
        match v {
            Valeur::Fonction(f) | Valeur::Formule(f) => self.fonction(f, niveau + 1),
            Valeur::Interne(i) => pure(*i).then_some(()),
            Valeur::Liste(_) | Valeur::Tuple(_) | Valeur::Dictionnaire(_) | Valeur::Objet(_) => {
                self.racines.push(v.clone());
                Some(())
            }
            _ if figee(v) => Some(()),
            Valeur::Intervalle(_) | Valeur::Points => Some(()),
            _ => None,
        }
    }

    /// Adresses des collections que le calcul a pu lire. `None` si l'une
    /// d'elles échappe à Feron ; un ensemble vide s'il y en a trop.
    fn atteindre(&mut self) -> Option<Option<HashSet<*const ()>>> {
        let mut vues = HashSet::new();
        let mut classes = HashSet::new();
        let mut regardes = 0;
        let mut reste = std::mem::take(&mut self.racines);
        while let Some(v) = reste.pop() {
            if v.est_ailleurs() {
                return None;
            }
            let Some(adresse) = place(&v) else { continue };
            if !vues.insert(adresse) {
                continue;
            }
            if vues.len() > SUIVIES || regardes > REGARDES {
                return Some(None);
            }
            let mut ajouter = |v: &Valeur| -> Permis {
                match v {
                    Valeur::Liste(_)
                    | Valeur::Tuple(_)
                    | Valeur::Dictionnaire(_)
                    | Valeur::Objet(_) => reste.push(v.clone()),
                    _ if figee(v) => {}
                    Valeur::Intervalle(_) | Valeur::Points => {}
                    // Une fonction rangée dans une collection, une classe, un
                    // objet Python : ce qu'ils font n'est pas connu.
                    _ => return None,
                }
                Some(())
            };
            match &v {
                Valeur::Liste(l) => {
                    let l = l.0.borrow();
                    regardes += l.len();
                    l.iter().try_for_each(&mut ajouter)?;
                }
                Valeur::Tuple(t) => {
                    regardes += t.0.len();
                    t.0.iter().try_for_each(&mut ajouter)?;
                }
                Valeur::Dictionnaire(d) => {
                    let d = d.0.borrow();
                    regardes += d.longueur();
                    d.paires().try_for_each(|(c, v)| {
                        ajouter(c)?;
                        ajouter(v)
                    })?;
                }
                Valeur::Objet(o) => {
                    let attributs = o.attributs.borrow();
                    regardes += attributs.0.len();
                    attributs.0.iter().try_for_each(|(_, v)| ajouter(v))?;
                    drop(attributs);
                    if classes.insert(Rc::as_ptr(&o.classe)) {
                        self.classe(o)?;
                    }
                    // Un attribut lu dans la classe peut y être changé.
                    vues.extend(o.classe.lignee().map(|c| Rc::as_ptr(c).cast::<()>()));
                }
                _ => {}
            }
        }
        Some(Some(vues))
    }

    /// Refuse une classe qui calcule là où la formule croit lire.
    fn classe(&self, o: &crate::valeurs::Objet) -> Permis {
        let ordinaire = |nom: &str, v: &Valeur| {
            let special = nom.starts_with("__") && nom != "__créer__" && nom != "__init__";
            let demande = self.membres.iter().any(|m| **m == *nom);
            !special && (!demande || figee(v))
        };
        o.classe
            .lignee()
            .all(|c| {
                let membres = c.membres.borrow();
                membres.0.iter().all(|(nom, v)| ordinaire(nom, v))
            })
            .then_some(())
    }
}

impl Evaluateur {
    /// Le résultat gardé d'une formule, s'il vaut encore.
    #[inline]
    pub(crate) fn formule_gardee(&self, f: &Fonction) -> Option<Valeur> {
        let gardee = f.memoire.gardee.borrow();
        let gardee = gardee.as_ref()?;
        if !gardee.vaut_encore(&self.monde) {
            return None;
        }
        gardee.servi.set(true);
        f.memoire.inutiles.set(0);
        Some(gardee.resultat.clone())
    }

    /// Vrai si le texte de la formule dit tout ce qu'elle lit.
    pub(crate) fn formule_lisible(f: &Fonction) -> bool {
        f.definition.lecture().is_some()
    }

    /// Garde le résultat d'une formule que l'on vient de calculer.
    pub(crate) fn garder_formule(&self, f: &Rc<Fonction>, resultat: &Valeur) {
        let memoire = &f.memoire;
        if let Some(ancienne) = memoire.gardee.borrow_mut().take() {
            if !ancienne.servi.get() {
                // Gardé pour rien : on attend de plus en plus avant d'y revenir.
                let inutiles = memoire.inutiles.get().min(6) + 1;
                memoire.inutiles.set(inutiles);
                if inutiles > 2 {
                    memoire.repos.set((1 << inutiles).min(REPOS));
                }
            }
        }
        if memoire.repos.get() > 0 {
            memoire.repos.set(memoire.repos.get() - 1);
            return;
        }
        if !figee(resultat) {
            return;
        }
        let gardee = self.relever(f, resultat);
        if gardee.is_none() {
            // Ce refus vaut presque toujours pour la lecture suivante.
            memoire.repos.set(REPOS);
        }
        memoire.gardee.replace(gardee);
    }

    fn relever(&self, f: &Rc<Fonction>, resultat: &Valeur) -> Option<Gardee> {
        let mut releve = Releve::default();
        releve.fonction(f, 0)?;
        if !releve.lourde {
            return None;
        }
        let surveillance = &self.monde.surveillance;
        let contenus = match releve.atteindre()? {
            Some(adresses) => Contenus::Intact(surveillance.suivre(&adresses)),
            None => Contenus::Epoque(surveillance.epoque.get()),
        };
        self.monde.surveiller();
        Some(Gardee {
            resultat: resultat.clone(),
            dependances: releve.dependances,
            contenus,
            demenagements: demenagements(),
            servi: Cell::new(false),
        })
    }

    /// Complète l'erreur d'une formule sans fin avec le cycle qui la cause.
    #[cold]
    pub(crate) fn montrer_le_cycle(&self, f: &Rc<Fonction>, erreur: &mut Erreur) {
        if erreur.genre != Genre::Limite || !erreur.message.ends_with("ne finit pas") {
            return;
        }
        let mut chemin = Vec::new();
        if !revenir(f, f, &mut chemin, &mut HashSet::new())
            || erreur.aide.as_ref().is_some_and(|a| a.contains('→'))
        {
            return;
        }
        chemin.push(f.definition.nom.clone());
        let chemin = chemin.join(" → ");
        erreur.aide = Some(format!(
            "une formule « toujours » ne peut pas dépendre d'elle-même : {chemin}"
        ));
    }
}

/// Cherche comment une formule se lit elle-même, à travers les autres.
fn revenir(
    depart: &Rc<Fonction>,
    ici: &Rc<Fonction>,
    chemin: &mut Vec<Rc<str>>,
    vues: &mut HashSet<*const Fonction>,
) -> bool {
    if chemin.len() > NIVEAUX || !vues.insert(Rc::as_ptr(ici)) {
        return false;
    }
    chemin.push(ici.definition.nom.clone());
    let lues = ici.definition.lecture().map_or(&[][..], |l| &l.lues);
    for lue in lues {
        let valeur = match lue {
            Lue::Globale(v) => match v.adresse {
                Adresse::Globale(rang) => {
                    let globales = ici.module.globales.borrow();
                    globales.valeurs.get(rang).cloned().flatten()
                }
                _ => None,
            },
            Lue::Case(rang) => ici.captures.get(*rang).and_then(|c| c.borrow().clone()),
        };
        if let Some(Valeur::Formule(g)) = valeur {
            if Rc::ptr_eq(&g, depart) || revenir(depart, &g, chemin, vues) {
                return true;
            }
        }
    }
    chemin.pop();
    false
}
