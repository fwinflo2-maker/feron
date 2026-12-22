//! Valeurs manipulées par un programme : affichage, égalité, ordre et
//! dictionnaires.
//!
//! Une structure peut se contenir elle-même ou être imbriquée très
//! profondément. Chaque parcours d'ici est donc borné, et la libération de la
//! mémoire se fait sans récursion : aucun programme n'épuise la pile.

use crate::ast::Definition;
use crate::internes::Interne;
use std::cell::RefCell;
use std::cmp::Ordering;
use std::collections::HashMap;
use std::fmt::{self, Write};
use std::rc::Rc;

/// Taille maximale, en octets, d'un texte produit par un calcul.
pub const TEXTE_MAX: usize = 16 * 1024 * 1024;
/// Nombre maximal d'éléments d'une liste, d'un tuple ou d'un dictionnaire.
pub const ELEMENTS_MAX: usize = 10_000_000;
/// Imbrication maximale lors d'une comparaison.
const PROFONDEUR_MAX: usize = 200;
/// Nombre maximal d'éléments dans un tuple qui sert de clé.
const CLE_MAX: usize = 100_000;
/// Au-delà, l'affichage remplace le contenu par « ... ».
const AFFICHAGE_MAX: usize = 100;

#[derive(Clone)]
pub enum Valeur {
    Entier(i64),
    Decimal(f64),
    Texte(Rc<String>),
    Booleen(bool),
    Rien,
    Liste(Rc<Liste>),
    Tuple(Rc<Tuple>),
    Dictionnaire(Rc<Dictionnaire>),
    Intervalle(Rc<Intervalle>),
    Fonction(Rc<Fonction>),
    Interne(Interne),
}

/// Variable partagée entre une fonction et celles qu'elle contient.
pub type Case = Rc<RefCell<Option<Valeur>>>;

pub struct Liste(pub RefCell<Vec<Valeur>>);
pub struct Tuple(pub Vec<Valeur>);
pub struct Dictionnaire(pub RefCell<Dico>);

pub struct Fonction {
    pub definition: Rc<Definition>,
    pub captures: Vec<Case>,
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
        Valeur::Liste(Rc::new(self::Liste(RefCell::new(v))))
    }

    pub fn tuple(v: Vec<Valeur>) -> Self {
        Valeur::Tuple(Rc::new(self::Tuple(v)))
    }

    pub fn dictionnaire(d: Dico) -> Self {
        Valeur::Dictionnaire(Rc::new(self::Dictionnaire(RefCell::new(d))))
    }

    pub fn nom_type(&self) -> &'static str {
        match self {
            Entier(_) => "entier",
            Decimal(_) => "décimal",
            Texte(_) => "texte",
            Booleen(_) => "booléen",
            Rien => "rien",
            Valeur::Liste(_) => "liste",
            Valeur::Tuple(_) => "tuple",
            Valeur::Dictionnaire(_) => "dictionnaire",
            Valeur::Intervalle(_) => "intervalle",
            Valeur::Fonction(_) | Valeur::Interne(_) => "fonction",
        }
    }

    /// Type précédé de son article, pour les messages d'erreur.
    pub fn article(&self) -> String {
        match self {
            Rien => "rien".into(),
            Valeur::Liste(_) | Valeur::Fonction(_) | Valeur::Interne(_) => {
                format!("une {}", self.nom_type())
            }
            _ => format!("un {}", self.nom_type()),
        }
    }

    pub fn est_rien(&self) -> bool {
        matches!(self, Rien)
    }

    /// Comme en Python : zéro, `rien` et tout ce qui est vide valent faux.
    pub fn est_vrai(&self) -> bool {
        match self {
            Entier(n) => *n != 0,
            Decimal(d) => *d != 0.0,
            Texte(t) => !t.is_empty(),
            Booleen(b) => *b,
            Rien => false,
            Valeur::Liste(l) => !l.0.borrow().is_empty(),
            Valeur::Tuple(t) => !t.0.is_empty(),
            Valeur::Dictionnaire(d) => d.0.borrow().longueur() > 0,
            Valeur::Intervalle(i) => i.longueur() > 0,
            Valeur::Fonction(_) | Valeur::Interne(_) => true,
        }
    }

    /// Texte montré par `afficher`, ou `None` s'il serait trop long.
    pub fn en_texte(&self) -> Option<String> {
        match self {
            Texte(t) => Some(t.to_string()),
            _ => {
                let mut sortie = String::new();
                ecrire(self, &mut sortie, &mut Vec::new()).ok()?;
                Some(sortie)
            }
        }
    }

    /// Forme montrée par la console : un texte garde ses guillemets.
    pub fn representation(&self) -> String {
        let mut sortie = String::new();
        if ecrire(self, &mut sortie, &mut Vec::new()).is_err() {
            sortie.push_str("...");
        }
        sortie
    }
}

impl fmt::Debug for Valeur {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.representation())
    }
}

/// Écrit `v` dans `sortie`. `chemin` contient les structures en cours : une
/// structure qui se contient elle-même s'écrit « [...] ».
fn ecrire(v: &Valeur, sortie: &mut String, chemin: &mut Vec<*const ()>) -> fmt::Result {
    fn suite<'a>(
        elements: impl Iterator<Item = &'a Valeur>,
        sortie: &mut String,
        chemin: &mut Vec<*const ()>,
    ) -> fmt::Result {
        for (i, e) in elements.enumerate() {
            if i > 0 {
                sortie.push_str(", ");
            }
            ecrire(e, sortie, chemin)?;
        }
        Ok(())
    }
    if sortie.len() > TEXTE_MAX {
        return Err(fmt::Error);
    }
    let adresse: *const () = match v {
        Entier(n) => return write!(sortie, "{n}"),
        Decimal(d) => return write!(sortie, "{d:?}"),
        Texte(t) => return write!(sortie, "{t:?}"),
        Booleen(b) => return sortie.write_str(if *b { "vrai" } else { "faux" }),
        Rien => return sortie.write_str("rien"),
        Valeur::Interne(i) => return write!(sortie, "<fonction {}>", i.nom()),
        Valeur::Fonction(f) => return write!(sortie, "<fonction {}>", f.definition.nom),
        Valeur::Intervalle(i) if i.pas == 1 => {
            return write!(sortie, "intervalle({}, {})", i.debut, i.fin)
        }
        Valeur::Intervalle(i) => {
            return write!(sortie, "intervalle({}, {}, {})", i.debut, i.fin, i.pas)
        }
        Valeur::Liste(l) => Rc::as_ptr(l).cast(),
        Valeur::Tuple(t) => Rc::as_ptr(t).cast(),
        Valeur::Dictionnaire(d) => Rc::as_ptr(d).cast(),
    };
    if chemin.len() >= AFFICHAGE_MAX || chemin.contains(&adresse) {
        return sortie.write_str(match v {
            Valeur::Liste(_) => "[...]",
            Valeur::Tuple(_) => "(...)",
            _ => "{...}",
        });
    }
    chemin.push(adresse);
    match v {
        Valeur::Liste(l) => {
            sortie.push('[');
            suite(l.0.borrow().iter(), sortie, chemin)?;
            sortie.push(']');
        }
        Valeur::Tuple(t) => {
            sortie.push('(');
            suite(t.0.iter(), sortie, chemin)?;
            sortie.push_str(if t.0.len() == 1 { ",)" } else { ")" });
        }
        Valeur::Dictionnaire(d) => {
            sortie.push('{');
            for (i, (cle, valeur)) in d.0.borrow().paires().enumerate() {
                if i > 0 {
                    sortie.push_str(", ");
                }
                ecrire(cle, sortie, chemin)?;
                sortie.push_str(": ");
                ecrire(valeur, sortie, chemin)?;
            }
            sortie.push('}');
        }
        _ => {}
    }
    chemin.pop();
    Ok(())
}

/// Deux structures sont imbriquées trop profondément pour être comparées.
#[derive(Debug)]
pub struct TropProfond;

/// Compare un entier et un décimal sans perdre de précision.
fn ordre_mixte(a: i64, b: f64) -> Ordering {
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
fn ordre_simple(a: &Valeur, b: &Valeur) -> Option<Ordering> {
    match (a, b) {
        (Entier(a), Entier(b)) => Some(a.cmp(b)),
        (Decimal(a), Decimal(b)) => a.partial_cmp(b),
        (Entier(a), Decimal(b)) => Some(ordre_mixte(*a, *b)),
        (Decimal(a), Entier(b)) => Some(ordre_mixte(*b, *a).reverse()),
        (Texte(a), Texte(b)) => Some(a.cmp(b)),
        _ => None,
    }
}

/// L'égalité accepte tous les types : deux types différents sont inégaux.
pub fn egal(a: &Valeur, b: &Valeur) -> Result<bool, TropProfond> {
    egal_a(a, b, 0)
}

fn egal_a(a: &Valeur, b: &Valeur, profondeur: usize) -> Result<bool, TropProfond> {
    if let Some(ordre) = ordre_simple(a, b) {
        return Ok(ordre == Ordering::Equal);
    }
    if profondeur > PROFONDEUR_MAX {
        return Err(TropProfond);
    }
    let suites = |a: &[Valeur], b: &[Valeur]| {
        if a.len() != b.len() {
            return Ok(false);
        }
        for (a, b) in a.iter().zip(b) {
            if !egal_a(a, b, profondeur + 1)? {
                return Ok(false);
            }
        }
        Ok(true)
    };
    match (a, b) {
        (Booleen(a), Booleen(b)) => Ok(a == b),
        (Rien, Rien) => Ok(true),
        (Valeur::Liste(a), Valeur::Liste(b)) => {
            Ok(Rc::ptr_eq(a, b) || suites(&a.0.borrow(), &b.0.borrow())?)
        }
        (Valeur::Tuple(a), Valeur::Tuple(b)) => Ok(Rc::ptr_eq(a, b) || suites(&a.0, &b.0)?),
        (Valeur::Dictionnaire(a), Valeur::Dictionnaire(b)) => {
            if Rc::ptr_eq(a, b) {
                return Ok(true);
            }
            let (a, b) = (a.0.borrow(), b.0.borrow());
            if a.longueur() != b.longueur() {
                return Ok(false);
            }
            for (cle, rang) in &a.index {
                let (Some((_, va)), Some(vb)) = (&a.entrees[*rang], b.obtenir(cle)) else {
                    return Ok(false);
                };
                if !egal_a(va, vb, profondeur + 1)? {
                    return Ok(false);
                }
            }
            Ok(true)
        }
        (Valeur::Intervalle(a), Valeur::Intervalle(b)) => {
            let n = a.longueur();
            Ok(n == b.longueur() && (n == 0 || a.debut == b.debut) && (n < 2 || a.pas == b.pas))
        }
        (Valeur::Fonction(a), Valeur::Fonction(b)) => Ok(Rc::ptr_eq(a, b)),
        (Valeur::Interne(a), Valeur::Interne(b)) => Ok(a == b),
        _ => Ok(false),
    }
}

/// Ordre entre deux valeurs, ou `None` si elles ne sont pas comparables.
/// Les listes et les tuples se comparent élément par élément.
pub fn ordre(a: &Valeur, b: &Valeur) -> Result<Option<Ordering>, TropProfond> {
    ordre_a(a, b, 0)
}

fn ordre_a(a: &Valeur, b: &Valeur, profondeur: usize) -> Result<Option<Ordering>, TropProfond> {
    let suites = |a: &[Valeur], b: &[Valeur]| {
        if profondeur > PROFONDEUR_MAX {
            return Err(TropProfond);
        }
        for (x, y) in a.iter().zip(b) {
            if !egal_a(x, y, profondeur + 1)? {
                return ordre_a(x, y, profondeur + 1);
            }
        }
        Ok(Some(a.len().cmp(&b.len())))
    };
    match (a, b) {
        (Valeur::Liste(a), Valeur::Liste(b)) => suites(&a.0.borrow(), &b.0.borrow()),
        (Valeur::Tuple(a), Valeur::Tuple(b)) => suites(&a.0, &b.0),
        _ => Ok(ordre_simple(a, b)),
    }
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

/// Clé de dictionnaire. `1` et `1.0` sont égaux, donc c'est la même clé.
#[derive(Clone, PartialEq, Eq, Hash)]
pub enum Cle {
    Rien,
    Booleen(bool),
    Entier(i64),
    /// Représentation binaire d'un décimal sans équivalent entier.
    Decimal(u64),
    Texte(Rc<String>),
    Tuple(Vec<Cle>),
}

impl Cle {
    /// `None` si la valeur peut changer (liste, dictionnaire) ou n'a pas
    /// d'égalité utile : elle ne peut pas servir de clé.
    pub fn depuis(v: &Valeur) -> Option<Self> {
        Self::a(v, 0, &mut { CLE_MAX })
    }

    /// `reste` compte les éléments : un tuple qui contient deux fois le même,
    /// lui-même double, et ainsi de suite, grandirait sans mesure.
    fn a(v: &Valeur, profondeur: usize, reste: &mut usize) -> Option<Self> {
        *reste = reste.checked_sub(1)?;
        Some(match v {
            Rien => Self::Rien,
            Booleen(b) => Self::Booleen(*b),
            Entier(n) => Self::Entier(*n),
            Decimal(d) => match ordre_mixte(*d as i64, *d) {
                Ordering::Equal => Self::Entier(*d as i64),
                _ => Self::Decimal(d.to_bits()),
            },
            Texte(t) => Self::Texte(t.clone()),
            Valeur::Tuple(t) if profondeur < AFFICHAGE_MAX => Self::Tuple(
                t.0.iter()
                    .map(|e| Self::a(e, profondeur + 1, reste))
                    .collect::<Option<_>>()?,
            ),
            _ => return None,
        })
    }
}

/// Dictionnaire qui garde l'ordre d'insertion.
#[derive(Default)]
pub struct Dico {
    index: HashMap<Cle, usize>,
    /// Une entrée retirée laisse un trou, comblé de temps en temps.
    entrees: Vec<Option<(Valeur, Valeur)>>,
}

impl Dico {
    pub fn longueur(&self) -> usize {
        self.index.len()
    }

    pub fn obtenir(&self, cle: &Cle) -> Option<&Valeur> {
        self.entrees[*self.index.get(cle)?].as_ref().map(|(_, v)| v)
    }

    /// Range `valeur` et renvoie celle qu'elle remplace.
    pub fn inserer(&mut self, cle: Cle, originale: Valeur, valeur: Valeur) -> Option<Valeur> {
        if let Some(rang) = self.index.get(&cle) {
            if let Some((_, place)) = &mut self.entrees[*rang] {
                return Some(std::mem::replace(place, valeur));
            }
        }
        self.index.insert(cle, self.entrees.len());
        self.entrees.push(Some((originale, valeur)));
        None
    }

    pub fn retirer(&mut self, cle: &Cle) -> Option<Valeur> {
        let rang = self.index.remove(cle)?;
        let retiree = self.entrees[rang].take().map(|(_, v)| v);
        if self.entrees.len() > 32 && self.index.len() * 2 < self.entrees.len() {
            let mut places = vec![0; self.entrees.len()];
            let mut libre = 0;
            for (i, entree) in self.entrees.iter().enumerate() {
                places[i] = libre;
                libre += usize::from(entree.is_some());
            }
            self.entrees.retain(Option::is_some);
            for rang in self.index.values_mut() {
                *rang = places[*rang];
            }
        }
        retiree
    }

    pub fn paires(&self) -> impl Iterator<Item = &(Valeur, Valeur)> {
        self.entrees.iter().flatten()
    }

    pub fn copier(&self) -> Self {
        Self {
            index: self.index.clone(),
            entrees: self.entrees.clone(),
        }
    }
}

/// Libère des valeurs sans récursion : une liste imbriquée un million de fois
/// se défait dans une boucle.
fn demonter(mut pile: Vec<Valeur>) {
    while let Some(valeur) = pile.pop() {
        match valeur {
            Valeur::Liste(mut l) => {
                if let Some(l) = Rc::get_mut(&mut l) {
                    pile.append(l.0.get_mut());
                }
            }
            Valeur::Tuple(mut t) => {
                if let Some(t) = Rc::get_mut(&mut t) {
                    pile.append(&mut t.0);
                }
            }
            Valeur::Dictionnaire(mut d) => {
                if let Some(d) = Rc::get_mut(&mut d) {
                    d.vider_dans(&mut pile);
                }
            }
            Valeur::Fonction(mut f) => {
                if let Some(f) = Rc::get_mut(&mut f) {
                    f.vider_dans(&mut pile);
                }
            }
            _ => {}
        }
    }
}

impl Dictionnaire {
    fn vider_dans(&mut self, pile: &mut Vec<Valeur>) {
        for (cle, valeur) in self.0.get_mut().entrees.drain(..).flatten() {
            pile.push(cle);
            pile.push(valeur);
        }
    }
}

impl Fonction {
    fn vider_dans(&mut self, pile: &mut Vec<Valeur>) {
        for mut case in self.captures.drain(..) {
            if let Some(case) = Rc::get_mut(&mut case) {
                pile.extend(case.get_mut().take());
            }
        }
    }
}

impl Drop for Liste {
    fn drop(&mut self) {
        demonter(std::mem::take(self.0.get_mut()));
    }
}

impl Drop for Tuple {
    fn drop(&mut self) {
        demonter(std::mem::take(&mut self.0));
    }
}

impl Drop for Dictionnaire {
    fn drop(&mut self) {
        let mut pile = Vec::new();
        self.vider_dans(&mut pile);
        demonter(pile);
    }
}

impl Drop for Fonction {
    fn drop(&mut self) {
        let mut pile = Vec::new();
        self.vider_dans(&mut pile);
        demonter(pile);
    }
}
