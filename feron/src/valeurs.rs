//! Valeurs manipulées par un programme : affichage, égalité, ordre et
//! dictionnaires.
//!
//! Une structure peut se contenir elle-même ou être imbriquée très
//! profondément. Chaque parcours d'ici est donc borné, et la libération de la
//! mémoire se fait sans récursion : aucun programme n'épuise la pile.

use crate::ast::Definition;
pub use crate::dico::{Cle, Dico};
use crate::erreurs::{Erreur, Genre};
use crate::exact::Exact;
use crate::grand::Grand;
use crate::internes::Interne;
use crate::modele::Modele;
use crate::monde::{Module, Pont};
use std::any::Any;
use std::cell::{Cell, OnceCell, RefCell, RefMut};
use std::cmp::Ordering;
use std::collections::HashSet;
use std::fmt::{self, Write};
use std::rc::Rc;
use std::sync::atomic::{self, AtomicU64};

/// Taille maximale, en octets, d'un texte produit par un calcul.
pub const TEXTE_MAX: usize = 16 * 1024 * 1024;
/// Nombre maximal d'éléments d'une liste, d'un tuple ou d'un dictionnaire.
pub const ELEMENTS_MAX: usize = 10_000_000;
/// Imbrication maximale lors d'une comparaison.
const PROFONDEUR_MAX: usize = 200;
/// Au-delà, l'affichage remplace le contenu par « ... ».
pub(crate) const AFFICHAGE_MAX: usize = 100;

#[derive(Clone)]
pub enum Valeur {
    Entier(i64),
    /// Entier qui ne tient pas sur 64 bits. Les autres sont toujours des
    /// [`Valeur::Entier`] : [`Grand::en_valeur`] y veille.
    Grand(Rc<Grand>),
    Decimal(f64),
    /// Décimal exact, écrit `exact("12.50")`.
    Exact(Rc<Exact>),
    Texte(Rc<String>),
    Booleen(bool),
    Rien,
    Liste(Rc<Liste>),
    Tuple(Rc<Tuple>),
    Dictionnaire(Rc<Dictionnaire>),
    Intervalle(Rc<Intervalle>),
    Fonction(Rc<Fonction>),
    Interne(Interne),
    Classe(Rc<Classe>),
    Objet(Rc<Objet>),
    /// Fonction d'une classe, avec l'objet sur lequel elle s'applique.
    Methode(Rc<(Valeur, Valeur)>),
    /// `parent()` : la classe en cours et l'objet.
    Parent(Rc<(Valeur, Valeur)>),
    /// Fonction d'une classe marquée `propriété`, `statique`...
    Descripteur(Rc<(Interne, Valeur)>),
    Module(Rc<Module>),
    /// Variable `toujours`. Un programme n'en voit que le résultat : la lire
    /// calcule la formule.
    Formule(Rc<Fonction>),
    /// `début:fin:pas`
    Tranche(Rc<[Valeur; 3]>),
    /// `...`
    Points,
    /// Objet d'une bibliothèque Python.
    Externe(Rc<Etranger>),
}

/// Ce que le cœur sait d'un objet qui n'est pas à lui. Tout le reste passe
/// par [`crate::monde::Pont`].
pub trait Externe {
    fn en_tout(&self) -> &dyn Any;
    /// Adresse de l'objet, la même pour deux références au même objet.
    fn adresse(&self) -> *const ();
    fn nom_type(&self) -> String;
    fn texte(&self) -> String;
    /// Le langage qui tient cet objet ; `None` si c'est Python.
    fn pont(&self) -> Option<Rc<dyn Pont>> {
        None
    }
}

pub struct Etranger(pub Box<dyn Externe>);

/// Objet Python qui a pris la place d'une valeur de Feron.
///
/// Une liste donnée à une bibliothèque doit rester la même des deux côtés : ce
/// que l'un modifie, l'autre le voit. Son contenu déménage donc une fois pour
/// toutes dans une liste Python, et Feron s'en sert à travers elle.
pub type Ailleurs = OnceCell<Valeur>;

/// Valeurs parties chez Python depuis le lancement.
static DEMENAGEMENTS: AtomicU64 = AtomicU64::new(0);

/// À appeler quand une valeur déménage : Python la changera désormais sans que
/// Feron le voie.
pub fn demenager() {
    DEMENAGEMENTS.fetch_add(1, atomic::Ordering::Relaxed);
}

pub(crate) fn demenagements() -> u64 {
    DEMENAGEMENTS.load(atomic::Ordering::Relaxed)
}

/// Variable partagée entre une fonction et celles qu'elle contient.
pub type Case = Rc<RefCell<Option<Valeur>>>;

pub struct Liste(pub RefCell<Vec<Valeur>>, pub Ailleurs);
pub struct Tuple(pub Vec<Valeur>);
pub struct Dictionnaire(pub RefCell<Dico>, pub Ailleurs);

pub struct Fonction {
    pub definition: Rc<Definition>,
    pub captures: Vec<Case>,
    /// Valeur par défaut de chaque paramètre, calculée à la définition.
    pub defauts: Vec<Option<Valeur>>,
    /// Types écrits dans la définition ; « return » désigne le résultat.
    pub annotations: Vec<(Rc<str>, Valeur)>,
    pub module: Rc<Module>,
    /// Classe où la fonction est écrite, si cette classe a des règles.
    pub(crate) modele: Option<Rc<Modele>>,
    /// Fonction Python équivalente, créée quand une bibliothèque la reçoit.
    pub jumelle: RefCell<Option<Valeur>>,
    /// Dernier résultat d'une formule `toujours`.
    pub(crate) memoire: crate::formules::Memoire,
}

/// Noms et valeurs, dans leur ordre d'arrivée. Un objet a peu d'attributs :
/// une recherche linéaire suffit.
#[derive(Default, Clone)]
pub struct Table(pub Vec<(Rc<str>, Valeur)>);

/// Deux noms écrits dans le même texte ont la même adresse s'ils sont égaux.
/// Deux noms différents se séparent presque toujours à leur première lettre.
#[inline(always)]
fn pareils(a: &str, b: &str) -> bool {
    a.len() == b.len()
        && (std::ptr::eq(a.as_ptr(), b.as_ptr())
            || (a.as_bytes().first() == b.as_bytes().first() && a == b))
}

impl Table {
    pub fn obtenir(&self, nom: &str) -> Option<&Valeur> {
        self.0.iter().find(|(n, _)| pareils(n, nom)).map(|(_, v)| v)
    }

    /// Comme [`Table::obtenir`], en regardant d'abord là où le nom était la
    /// dernière fois. La place retenue n'est qu'une piste : le nom y est
    /// toujours relu, elle ne peut donc pas tromper.
    #[inline]
    pub(crate) fn obtenir_a(&self, nom: &str, place: &Cell<u32>) -> Option<&Valeur> {
        if let Some((n, v)) = self.0.get(place.get() as usize) {
            if pareils(n, nom) {
                return Some(v);
            }
        }
        let rang = self.0.iter().position(|(n, _)| pareils(n, nom))?;
        place.set(rang as u32);
        Some(&self.0[rang].1)
    }

    /// Comme [`Table::ranger`], avec la même piste.
    #[inline]
    pub(crate) fn ranger_a(
        &mut self,
        nom: &Rc<str>,
        valeur: Valeur,
        place: &Cell<u32>,
    ) -> Option<Valeur> {
        if let Some((n, ancienne)) = self.0.get_mut(place.get() as usize) {
            if pareils(n, nom) {
                return Some(std::mem::replace(ancienne, valeur));
            }
        }
        let rang = self.0.iter().position(|(n, _)| pareils(n, nom));
        place.set(rang.unwrap_or(self.0.len()) as u32);
        match rang {
            Some(rang) => Some(std::mem::replace(&mut self.0[rang].1, valeur)),
            None => {
                self.0.push((nom.clone(), valeur));
                None
            }
        }
    }

    /// Range une valeur et renvoie celle qu'elle remplace.
    pub fn ranger(&mut self, nom: &Rc<str>, valeur: Valeur) -> Option<Valeur> {
        match self.0.iter_mut().find(|(n, _)| pareils(n, nom)) {
            Some((_, place)) => Some(std::mem::replace(place, valeur)),
            None => {
                self.0.push((nom.clone(), valeur));
                None
            }
        }
    }

    pub fn retirer(&mut self, nom: &str) -> Option<Valeur> {
        let rang = self.0.iter().position(|(n, _)| &**n == nom)?;
        Some(self.0.remove(rang).1)
    }
}

/// Le même texte pour un même nom : deux noms égaux se reconnaissent alors à
/// leur adresse, sans relire leurs lettres.
pub(crate) fn partager(nom: &Rc<str>) -> Rc<str> {
    thread_local! {
        static NOMS: RefCell<HashSet<Rc<str>>> = RefCell::default();
    }
    NOMS.with(|noms| {
        let mut noms = noms.borrow_mut();
        match noms.get(&**nom) {
            Some(connu) => connu.clone(),
            None => {
                noms.insert(nom.clone());
                nom.clone()
            }
        }
    })
}

pub struct Classe {
    pub nom: Rc<str>,
    pub bases: Vec<Rc<Classe>>,
    /// Classes où chercher un membre absent de celle-ci, dans l'ordre.
    pub ancetres: Vec<Rc<Classe>>,
    pub membres: RefCell<Table>,
    pub annotations: Vec<(Rc<str>, Valeur)>,
    /// Présent si la classe décrit une erreur.
    pub genre: Option<Genre>,
    /// Vrai pour les classes d'erreurs que Feron fournit.
    pub fournie: bool,
    /// Membres déclarés et leurs règles ; absent d'une classe simple.
    pub(crate) modele: Option<Rc<Modele>>,
    pub ailleurs: Ailleurs,
    /// Nombre d'attributs de ses objets : les suivants prennent d'emblée la
    /// place qu'il leur faut, sans grandir ni déborder.
    pub(crate) taille: Cell<usize>,
}

impl Classe {
    /// Vrai si Feron garde les règles de cette classe : Python ne les
    /// connaît pas, un tel objet ne déménage donc jamais chez lui.
    pub fn est_gardee(&self) -> bool {
        self.modele.is_some()
    }
}

pub struct Objet {
    pub classe: Rc<Classe>,
    pub attributs: RefCell<Table>,
    pub ailleurs: Ailleurs,
}

impl Classe {
    /// La classe puis ses ancêtres.
    pub fn lignee(self: &Rc<Self>) -> impl Iterator<Item = &Rc<Classe>> {
        std::iter::once(self).chain(&self.ancetres)
    }

    pub fn membre(self: &Rc<Self>, nom: &str) -> Option<Valeur> {
        self.lignee()
            .find_map(|c| c.membres.borrow().obtenir(nom).cloned())
    }

    /// Comme [`Classe::membre`], avec la place du membre dans cette classe la
    /// dernière fois.
    #[inline]
    pub(crate) fn membre_a(self: &Rc<Self>, nom: &str, place: &Cell<u32>) -> Option<Valeur> {
        if let Some(valeur) = self.membres.borrow().obtenir_a(nom, place) {
            return Some(valeur.clone());
        }
        self.membre(nom)
    }

    pub fn descend_de(self: &Rc<Self>, autre: &Rc<Classe>) -> bool {
        self.lignee().any(|c| Rc::ptr_eq(c, autre))
    }

    /// Ordre de recherche quand il y a plusieurs bases, comme en Python : une
    /// classe passe avant ses bases, et les bases gardent leur ordre.
    pub fn ordonner(bases: &[Rc<Classe>]) -> Option<Vec<Rc<Classe>>> {
        let mut files: Vec<Vec<Rc<Classe>>> = bases
            .iter()
            .map(|b| b.lignee().cloned().collect())
            .collect();
        files.push(bases.to_vec());
        let mut ordre = Vec::new();
        loop {
            files.retain(|f| !f.is_empty());
            if files.is_empty() {
                return Some(ordre);
            }
            let suivante = files.iter().map(|f| &f[0]).find(|c| {
                !files
                    .iter()
                    .any(|f| f[1..].iter().any(|autre| Rc::ptr_eq(autre, c)))
            })?;
            let suivante = suivante.clone();
            for file in &mut files {
                if Rc::ptr_eq(&file[0], &suivante) {
                    file.remove(0);
                }
            }
            ordre.push(suivante);
        }
    }
}

/// Suite d'entiers calculée à la demande. `pas` n'est jamais nul.
pub struct Intervalle {
    pub debut: i64,
    pub fin: i64,
    pub pas: i64,
}

use Valeur::{Booleen, Decimal, Entier, Rien, Texte};

impl Valeur {
    pub fn texte(t: impl Into<String>) -> Self {
        Texte(Rc::new(t.into()))
    }

    pub fn liste(v: Vec<Valeur>) -> Self {
        Valeur::Liste(Rc::new(self::Liste(RefCell::new(v), OnceCell::new())))
    }

    pub fn tuple(v: Vec<Valeur>) -> Self {
        Valeur::Tuple(Rc::new(self::Tuple(v)))
    }

    pub fn dictionnaire(d: Dico) -> Self {
        Valeur::Dictionnaire(Rc::new(self::Dictionnaire(
            RefCell::new(d),
            OnceCell::new(),
        )))
    }

    pub fn externe(e: impl Externe + 'static) -> Self {
        Valeur::Externe(Rc::new(Etranger(Box::new(e))))
    }

    /// L'objet Python qui porte cette valeur, s'il y en a un.
    pub fn ailleurs(&self) -> Option<&Valeur> {
        match self {
            Valeur::Externe(_) => Some(self),
            Valeur::Liste(l) => l.1.get(),
            Valeur::Dictionnaire(d) => d.1.get(),
            Valeur::Objet(o) => o.ailleurs.get(),
            Valeur::Classe(c) => c.ailleurs.get(),
            _ => None,
        }
    }

    pub fn est_ailleurs(&self) -> bool {
        self.ailleurs().is_some()
    }

    /// Vrai si comparer ou afficher cette valeur peut exécuter du code.
    fn est_speciale(&self) -> bool {
        matches!(self, Valeur::Objet(_)) || self.est_ailleurs()
    }

    pub fn exact(x: Exact) -> Valeur {
        Valeur::Exact(Rc::new(x))
    }

    pub fn nom_type(&self) -> String {
        match self {
            Valeur::Externe(x) => return x.0.nom_type(),
            Valeur::Objet(o) => return o.classe.nom.to_string(),
            _ => {}
        }
        match self {
            Entier(_) | Valeur::Grand(_) => "entier",
            Decimal(_) => "décimal",
            Valeur::Exact(_) => "exact",
            Texte(_) => "texte",
            Booleen(_) => "booléen",
            Rien => "rien",
            Valeur::Liste(_) => "liste",
            Valeur::Tuple(_) => "tuple",
            Valeur::Dictionnaire(_) => "dictionnaire",
            Valeur::Intervalle(_) => "intervalle",
            Valeur::Fonction(_) | Valeur::Interne(_) => "fonction",
            Valeur::Methode(_) => "méthode",
            Valeur::Classe(_) => "classe",
            Valeur::Module(_) => "module",
            Valeur::Tranche(_) => "tranche",
            Valeur::Points => "...",
            _ => "objet",
        }
        .into()
    }

    /// Type précédé de son article, pour les messages d'erreur.
    pub fn article(&self) -> String {
        let nom = self.nom_type();
        match (self, nom.as_str()) {
            (Rien | Valeur::Points, _) => nom,
            (_, "liste" | "fonction" | "classe" | "méthode" | "tranche") => format!("une {nom}"),
            (Valeur::Objet(_), _) => format!("un objet {nom}"),
            (Valeur::Externe(_), nom) if nom.starts_with(char::is_uppercase) => {
                format!("un objet {nom}")
            }
            _ => format!("un {nom}"),
        }
    }

    /// Vrai pour ce qui se définit plutôt que se calcule : `pourquoi` n'en
    /// suit pas l'histoire.
    pub(crate) fn est_definition(&self) -> bool {
        matches!(
            self,
            Valeur::Fonction(_)
                | Valeur::Interne(_)
                | Valeur::Classe(_)
                | Valeur::Module(_)
                | Valeur::Methode(_)
                | Valeur::Formule(_)
                | Valeur::Descripteur(_)
        )
    }

    /// Taille d'une collection que Feron tient ; `None` pour le reste.
    pub(crate) fn nombre_d_elements(&self) -> Option<usize> {
        match self {
            _ if self.est_ailleurs() => None,
            Valeur::Liste(l) => Some(l.0.borrow().len()),
            Valeur::Tuple(t) => Some(t.0.len()),
            Valeur::Dictionnaire(d) => Some(d.0.borrow().longueur()),
            _ => None,
        }
    }

    /// Vrai si les deux valeurs sont le même objet. Une valeur simple n'a pas
    /// d'identité : elle est la même qu'une valeur égale du même type.
    pub fn est_le_meme(&self, autre: &Valeur) -> bool {
        if let (Some(Valeur::Externe(a)), Some(Valeur::Externe(b))) =
            (self.ailleurs(), autre.ailleurs())
        {
            return a.0.adresse() == b.0.adresse();
        }
        match (self, autre) {
            (Entier(a), Entier(b)) => a == b,
            (Valeur::Grand(a), Valeur::Grand(b)) => a == b,
            (Decimal(a), Decimal(b)) => a == b,
            (Valeur::Exact(a), Valeur::Exact(b)) => a == b,
            (Texte(a), Texte(b)) => a == b,
            (Booleen(a), Booleen(b)) => a == b,
            (Rien, Rien) | (Valeur::Points, Valeur::Points) => true,
            (Valeur::Liste(a), Valeur::Liste(b)) => Rc::ptr_eq(a, b),
            (Valeur::Tuple(a), Valeur::Tuple(b)) => Rc::ptr_eq(a, b),
            (Valeur::Dictionnaire(a), Valeur::Dictionnaire(b)) => Rc::ptr_eq(a, b),
            (Valeur::Objet(a), Valeur::Objet(b)) => Rc::ptr_eq(a, b),
            (Valeur::Classe(a), Valeur::Classe(b)) => Rc::ptr_eq(a, b),
            (Valeur::Module(a), Valeur::Module(b)) => Rc::ptr_eq(a, b),
            (Valeur::Fonction(a), Valeur::Fonction(b)) => Rc::ptr_eq(a, b),
            (Valeur::Interne(a), Valeur::Interne(b)) => a == b,
            _ => false,
        }
    }

    pub fn est_rien(&self) -> bool {
        matches!(self, Rien)
    }

    /// Comme en Python : zéro, `rien` et tout ce qui est vide valent faux.
    /// `None` si seul l'évaluateur peut répondre.
    pub fn est_vrai(&self) -> Option<bool> {
        Some(match self {
            Booleen(b) => *b,
            _ if self.est_speciale() => return None,
            Entier(n) => *n != 0,
            Decimal(d) => *d != 0.0,
            Valeur::Exact(x) => !x.est_zero(),
            Texte(t) => !t.is_empty(),
            Rien => false,
            Valeur::Liste(l) => !l.0.borrow().is_empty(),
            Valeur::Tuple(t) => !t.0.is_empty(),
            Valeur::Dictionnaire(d) => d.0.borrow().longueur() > 0,
            Valeur::Intervalle(i) => i.longueur() > 0,
            _ => true,
        })
    }

    /// Forme montrée par la console : un texte garde ses guillemets.
    pub fn representation(&self) -> String {
        /// Hors d'un programme, aucun code ne s'exécute pour afficher.
        struct Repos;
        impl Secours for Repos {
            fn egal(&mut self, _: &Valeur, _: &Valeur) -> Resultat<bool> {
                Ok(false)
            }
            fn ordre(&mut self, _: &Valeur, _: &Valeur) -> Resultat<Option<Ordering>> {
                Ok(None)
            }
            fn texte(&mut self, v: &Valeur) -> Resultat<Forme> {
                Ok(Forme::Texte(match v.ailleurs() {
                    Some(Valeur::Externe(x)) => x.0.texte(),
                    _ => format!("<objet {}>", v.nom_type()),
                }))
            }
        }
        let mut sortie = String::new();
        if ecrire(self, &mut sortie, &mut Vec::new(), &mut Repos).is_err() {
            sortie.push_str("...");
        }
        sortie
    }
}

pub(crate) type Resultat<T> = Result<T, Box<Erreur>>;

/// Comment écrire un objet : son texte, ou les éléments qu'il contient.
pub enum Forme {
    Texte(String),
    Liste(Vec<Valeur>),
    Dictionnaire(Vec<(Valeur, Valeur)>),
}

/// Répond pour les objets, dont l'égalité ou l'affichage demandent d'exécuter
/// du code. Aucune collection n'est empruntée pendant ces appels.
pub trait Secours {
    fn egal(&mut self, a: &Valeur, b: &Valeur) -> Resultat<bool>;
    fn ordre(&mut self, a: &Valeur, b: &Valeur) -> Resultat<Option<Ordering>>;
    fn texte(&mut self, v: &Valeur) -> Resultat<Forme>;
}

impl fmt::Debug for Valeur {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.representation())
    }
}

/// Écrit `v` dans `sortie`. `chemin` contient les structures en cours : une
/// structure qui se contient elle-même s'écrit « [...] ».
pub fn ecrire(
    v: &Valeur,
    sortie: &mut String,
    chemin: &mut Vec<*const ()>,
    secours: &mut dyn Secours,
) -> Resultat<()> {
    if sortie.len() > TEXTE_MAX {
        return Err(Box::new(
            Erreur::ailleurs(Genre::Limite, "le texte produit est trop long")
                .avec_aide("la limite est de 16 Mio"),
        ));
    }
    let adresse: *const () = match (v, v.ailleurs()) {
        (_, Some(Valeur::Externe(x))) => x.0.adresse(),
        (Valeur::Liste(l), _) => Rc::as_ptr(l).cast(),
        (Valeur::Tuple(t), _) => Rc::as_ptr(t).cast(),
        (Valeur::Dictionnaire(d), _) => Rc::as_ptr(d).cast(),
        (Valeur::Objet(o), _) => Rc::as_ptr(o).cast(),
        _ => {
            // Écrire dans un `String` n'échoue jamais.
            let _ = match v {
                Entier(n) => write!(sortie, "{n}"),
                Valeur::Grand(n) => write!(sortie, "{n}"),
                Decimal(d) => write!(sortie, "{d:?}"),
                Valeur::Exact(x) => write!(sortie, "{x}"),
                Texte(t) => write!(sortie, "{t:?}"),
                Booleen(b) => sortie.write_str(if *b { "vrai" } else { "faux" }),
                Rien => sortie.write_str("rien"),
                Valeur::Interne(i) => write!(sortie, "<fonction {}>", i.nom()),
                Valeur::Fonction(f) => write!(sortie, "<fonction {}>", f.definition.nom),
                Valeur::Intervalle(i) if i.pas == 1 => {
                    write!(sortie, "intervalle({}, {})", i.debut, i.fin)
                }
                Valeur::Intervalle(i) => {
                    write!(sortie, "intervalle({}, {}, {})", i.debut, i.fin, i.pas)
                }
                Valeur::Classe(c) => write!(sortie, "<classe {}>", c.nom),
                Valeur::Module(m) => write!(sortie, "<module {}>", m.nom),
                Valeur::Methode(m) => match &m.1 {
                    Valeur::Fonction(f) => write!(sortie, "<méthode {}>", f.definition.nom),
                    _ => sortie.write_str("<méthode>"),
                },
                Valeur::Points => sortie.write_str("..."),
                autre => write!(sortie, "<{}>", autre.nom_type()),
            };
            return Ok(());
        }
    };
    if chemin.len() >= AFFICHAGE_MAX || chemin.contains(&adresse) {
        sortie.push_str(match v.nom_type().as_str() {
            "liste" => "[...]",
            "tuple" => "(...)",
            "dictionnaire" => "{...}",
            _ => "...",
        });
        return Ok(());
    }
    // Le contenu est copié : écrire un élément peut modifier la collection.
    let forme = match v {
        _ if v.est_speciale() => secours.texte(v)?,
        Valeur::Liste(l) => Forme::Liste(l.0.borrow().clone()),
        Valeur::Tuple(t) => Forme::Liste(t.0.clone()),
        Valeur::Dictionnaire(d) => Forme::Dictionnaire(d.0.borrow().paires().cloned().collect()),
        _ => return Ok(()),
    };
    chemin.push(adresse);
    match forme {
        Forme::Texte(t) => sortie.push_str(&t),
        Forme::Liste(elements) => {
            let tuple = matches!(v, Valeur::Tuple(_));
            sortie.push(if tuple { '(' } else { '[' });
            for (i, e) in elements.iter().enumerate() {
                if i > 0 {
                    sortie.push_str(", ");
                }
                ecrire(e, sortie, chemin, secours)?;
            }
            sortie.push_str(match (tuple, elements.len()) {
                (true, 1) => ",)",
                (true, _) => ")",
                _ => "]",
            });
        }
        Forme::Dictionnaire(paires) => {
            sortie.push('{');
            for (i, (cle, valeur)) in paires.iter().enumerate() {
                if i > 0 {
                    sortie.push_str(", ");
                }
                ecrire(cle, sortie, chemin, secours)?;
                sortie.push_str(": ");
                ecrire(valeur, sortie, chemin, secours)?;
            }
            sortie.push('}');
        }
    }
    chemin.pop();
    Ok(())
}

fn trop_profond() -> Box<Erreur> {
    Box::new(Erreur::ailleurs(
        Genre::Limite,
        "ces valeurs sont imbriquées trop profondément pour être comparées",
    ))
}

/// Compare un entier et un décimal sans perdre de précision.
pub(crate) fn ordre_mixte(a: i64, b: f64) -> Ordering {
    const LIMITE: f64 = 9_223_372_036_854_775_808.0; // 2^63
    if b >= LIMITE {
        Ordering::Less
    } else if b < -LIMITE {
        Ordering::Greater
    } else {
        // La troncature est exacte : b tient dans un i64.
        a.cmp(&(b.trunc() as i64))
            .then_with(|| 0.0_f64.partial_cmp(&b.fract()).unwrap_or(Ordering::Equal))
    }
}

/// Ordre entre deux nombres ou deux textes.
#[inline]
fn ordre_simple(a: &Valeur, b: &Valeur) -> Option<Ordering> {
    match (a, b) {
        (Entier(a), Entier(b)) => Some(a.cmp(b)),
        (Decimal(a), Decimal(b)) => a.partial_cmp(b),
        (Entier(a), Decimal(b)) => Some(ordre_mixte(*a, *b)),
        (Decimal(a), Entier(b)) => Some(ordre_mixte(*b, *a).reverse()),
        (Texte(a), Texte(b)) => Some(a.cmp(b)),
        (Valeur::Exact(a), Valeur::Exact(b)) => Some(a.cmp(b)),
        (Valeur::Exact(a), Entier(b)) => Some((**a).cmp(&Exact::from(*b))),
        (Entier(a), Valeur::Exact(b)) => Some(Exact::from(*a).cmp(b)),
        (Valeur::Grand(a), Valeur::Grand(b)) => Some(a.cmp(b)),
        // Un grand entier est au-delà de tous ceux de 64 bits.
        (Valeur::Grand(a), Entier(_)) => Some(a.signe()),
        (Entier(_), Valeur::Grand(b)) => Some(b.signe().reverse()),
        (Valeur::Grand(a), Decimal(b)) => a.ordre_decimal(*b),
        (Decimal(a), Valeur::Grand(b)) => b.ordre_decimal(*a).map(Ordering::reverse),
        (Valeur::Grand(a), Valeur::Exact(b)) => Some(a.ordre_exact(**b)),
        (Valeur::Exact(a), Valeur::Grand(b)) => Some(b.ordre_exact(**a).reverse()),
        _ => None,
    }
}

/// Élément de rang `i`. La valeur est copiée pour que la collection ne reste
/// pas empruntée pendant qu'on s'en sert.
fn a_rang(v: &Valeur, i: usize) -> Option<Valeur> {
    match v {
        Valeur::Liste(l) => l.0.borrow().get(i).cloned(),
        Valeur::Tuple(t) => t.0.get(i).cloned(),
        _ => None,
    }
}

fn taille(v: &Valeur) -> usize {
    match v {
        Valeur::Liste(l) => l.0.borrow().len(),
        Valeur::Tuple(t) => t.0.len(),
        _ => 0,
    }
}

/// L'égalité accepte tous les types : deux types différents sont inégaux.
pub fn egal(a: &Valeur, b: &Valeur, secours: &mut dyn Secours) -> Resultat<bool> {
    egal_a(a, b, 0, secours)
}

fn egal_a(a: &Valeur, b: &Valeur, profondeur: usize, s: &mut dyn Secours) -> Resultat<bool> {
    if let Some(ordre) = ordre_simple(a, b) {
        return Ok(ordre == Ordering::Equal);
    }
    if profondeur > PROFONDEUR_MAX {
        return Err(trop_profond());
    }
    if a.est_speciale() || b.est_speciale() {
        return s.egal(a, b);
    }
    match (a, b) {
        (Booleen(a), Booleen(b)) => Ok(a == b),
        (Rien, Rien) | (Valeur::Points, Valeur::Points) => Ok(true),
        // Égaux seulement si le décimal binaire vaut exactement ce nombre.
        (Valeur::Exact(x), Decimal(d)) | (Decimal(d), Valeur::Exact(x)) => {
            Ok(x.binaire() == Some(*d))
        }
        (Valeur::Liste(x), Valeur::Liste(y)) if Rc::ptr_eq(x, y) => Ok(true),
        (Valeur::Tuple(x), Valeur::Tuple(y)) if Rc::ptr_eq(x, y) => Ok(true),
        (Valeur::Liste(_), Valeur::Liste(_)) | (Valeur::Tuple(_), Valeur::Tuple(_)) => {
            if taille(a) != taille(b) {
                return Ok(false);
            }
            let mut i = 0;
            while let (Some(x), Some(y)) = (a_rang(a, i), a_rang(b, i)) {
                if !egal_a(&x, &y, profondeur + 1, s)? {
                    return Ok(false);
                }
                i += 1;
            }
            Ok(true)
        }
        (Valeur::Dictionnaire(a), Valeur::Dictionnaire(b)) => {
            if Rc::ptr_eq(a, b) {
                return Ok(true);
            }
            if a.0.borrow().longueur() != b.0.borrow().longueur() {
                return Ok(false);
            }
            let paires: Option<Vec<(Valeur, Valeur)>> = {
                let (a, b) = (a.0.borrow(), b.0.borrow());
                a.paires()
                    .map(|(cle, va)| Some((va.clone(), b.homologue(cle)?.clone())))
                    .collect()
            };
            for (va, vb) in paires.iter().flatten() {
                if !egal_a(va, vb, profondeur + 1, s)? {
                    return Ok(false);
                }
            }
            Ok(paires.is_some())
        }
        (Valeur::Intervalle(a), Valeur::Intervalle(b)) => {
            let n = a.longueur();
            Ok(n == b.longueur() && (n == 0 || a.debut == b.debut) && (n < 2 || a.pas == b.pas))
        }
        (Valeur::Methode(a), Valeur::Methode(b)) => {
            Ok(egal_a(&a.0, &b.0, profondeur + 1, s)? && egal_a(&a.1, &b.1, profondeur + 1, s)?)
        }
        (Valeur::Interne(a), Valeur::Interne(b)) => Ok(a == b),
        _ => Ok(identite(a).is_some() && identite(a) == identite(b)),
    }
}

/// Adresse des valeurs qui ne sont égales qu'à elles-mêmes.
pub(crate) fn identite(v: &Valeur) -> Option<*const ()> {
    Some(match v {
        Valeur::Fonction(f) => Rc::as_ptr(f).cast(),
        Valeur::Classe(c) => Rc::as_ptr(c).cast(),
        Valeur::Objet(o) => Rc::as_ptr(o).cast(),
        Valeur::Module(m) => Rc::as_ptr(m).cast(),
        _ => return None,
    })
}

/// Ordre entre deux valeurs, ou `None` si elles ne sont pas comparables.
/// Les listes et les tuples se comparent élément par élément.
pub fn ordre(a: &Valeur, b: &Valeur, s: &mut dyn Secours) -> Resultat<Option<Ordering>> {
    ordre_a(a, b, 0, s)
}

fn ordre_a(
    a: &Valeur,
    b: &Valeur,
    profondeur: usize,
    s: &mut dyn Secours,
) -> Resultat<Option<Ordering>> {
    if let Some(ordre) = ordre_simple(a, b) {
        return Ok(Some(ordre));
    }
    if a.est_speciale() || b.est_speciale() {
        return s.ordre(a, b);
    }
    if !matches!(
        (a, b),
        (Valeur::Liste(_), Valeur::Liste(_)) | (Valeur::Tuple(_), Valeur::Tuple(_))
    ) {
        return Ok(ordre_simple(a, b));
    }
    if profondeur > PROFONDEUR_MAX {
        return Err(trop_profond());
    }
    let mut i = 0;
    while let (Some(x), Some(y)) = (a_rang(a, i), a_rang(b, i)) {
        if !egal_a(&x, &y, profondeur + 1, s)? {
            return ordre_a(&x, &y, profondeur + 1, s);
        }
        i += 1;
    }
    Ok(Some(taille(a).cmp(&taille(b))))
}

impl Intervalle {
    pub fn longueur(&self) -> usize {
        // En 128 bits, aucune borne ne peut déborder.
        let (debut, fin, pas) = (
            i128::from(self.debut),
            i128::from(self.fin),
            i128::from(self.pas),
        );
        let etendue = if pas > 0 { fin - debut } else { debut - fin };
        if etendue <= 0 {
            return 0;
        }
        usize::try_from((etendue + pas.abs() - 1) / pas.abs()).unwrap_or(usize::MAX)
    }

    /// Élément de rang `i`, qui doit être inférieur à la longueur.
    pub fn element(&self, i: usize) -> i64 {
        self.debut.wrapping_add((i as i64).wrapping_mul(self.pas))
    }

    pub fn contient(&self, n: i64) -> bool {
        let (n, debut, fin, pas) = (
            i128::from(n),
            i128::from(self.debut),
            i128::from(self.fin),
            i128::from(self.pas),
        );
        let dedans = if pas > 0 {
            debut <= n && n < fin
        } else {
            fin < n && n <= debut
        };
        dedans && (n - debut) % pas == 0
    }
}

/// Libère des valeurs sans récursion : une liste imbriquée un million de fois
/// se défait dans une boucle.
pub(crate) fn demonter(mut pile: Vec<Valeur>) {
    while let Some(valeur) = pile.pop() {
        match valeur {
            Valeur::Liste(l) => {
                if let Some(mut l) = dernier(&l, &l.0) {
                    pile.append(&mut l);
                }
            }
            Valeur::Tuple(mut t) => {
                if let Some(t) = Rc::get_mut(&mut t) {
                    pile.append(&mut t.0);
                }
            }
            Valeur::Dictionnaire(d) => {
                if let Some(mut d) = dernier(&d, &d.0) {
                    d.vider_dans(&mut pile);
                }
            }
            Valeur::Fonction(mut f) | Valeur::Formule(mut f) => {
                if let Some(f) = Rc::get_mut(&mut f) {
                    f.vider_dans(&mut pile);
                }
            }
            Valeur::Objet(o) => {
                if let Some(mut attributs) = dernier(&o, &o.attributs) {
                    pile.extend(attributs.0.drain(..).map(|(_, v)| v));
                }
            }
            Valeur::Methode(m) => {
                if let Ok((objet, fonction)) = Rc::try_unwrap(m) {
                    pile.push(objet);
                    pile.push(fonction);
                }
            }
            _ => {}
        }
    }
}

/// Donne le contenu d'une valeur si `valeur` est la dernière à la retenir.
/// `Rc::get_mut` refuserait celles que suit le ramasseur, qui en garde une
/// référence faible.
fn dernier<'a, T: ?Sized, C>(valeur: &Rc<T>, contenu: &'a RefCell<C>) -> Option<RefMut<'a, C>> {
    if Rc::strong_count(valeur) == 1 {
        contenu.try_borrow_mut().ok()
    } else {
        None
    }
}

/// Vrai si la valeur en contient d'autres : la libérer demande [`demonter`].
#[inline]
fn contient(v: &Valeur) -> bool {
    matches!(
        v,
        Valeur::Liste(_)
            | Valeur::Tuple(_)
            | Valeur::Dictionnaire(_)
            | Valeur::Fonction(_)
            | Valeur::Formule(_)
            | Valeur::Objet(_)
            | Valeur::Methode(_)
    )
}

impl Dictionnaire {
    fn vider_dans(&mut self, pile: &mut Vec<Valeur>) {
        self.0.get_mut().vider_dans(pile);
    }
}

impl Fonction {
    fn vider_dans(&mut self, pile: &mut Vec<Valeur>) {
        pile.extend(self.defauts.drain(..).flatten());
        for case in self.captures.drain(..) {
            if let Some(mut case) = dernier(&case, &case) {
                pile.extend(case.take());
            }
        }
    }
}

// Une collection de valeurs simples se libère d'elle-même, sans pile.

impl Drop for Liste {
    fn drop(&mut self) {
        let elements = self.0.get_mut();
        if elements.iter().any(contient) {
            demonter(std::mem::take(elements));
        }
    }
}

impl Drop for Tuple {
    fn drop(&mut self) {
        if self.0.iter().any(contient) {
            demonter(std::mem::take(&mut self.0));
        }
    }
}

impl Drop for Dictionnaire {
    fn drop(&mut self) {
        let entrees = self.0.get_mut();
        if entrees.paires().any(|(c, v)| contient(c) || contient(v)) {
            let mut pile = Vec::new();
            self.vider_dans(&mut pile);
            demonter(pile);
        }
    }
}

impl Drop for Fonction {
    fn drop(&mut self) {
        let mut pile = Vec::new();
        self.vider_dans(&mut pile);
        demonter(pile);
    }
}

impl Drop for Objet {
    fn drop(&mut self) {
        let attributs = self.attributs.get_mut();
        if !attributs.0.iter().any(|(_, v)| contient(v)) {
            return;
        }
        let attributs = std::mem::take(attributs);
        demonter(attributs.0.into_iter().map(|(_, v)| v).collect());
    }
}
