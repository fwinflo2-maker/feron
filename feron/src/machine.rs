//! Exécute la forme intermédiaire produite par [`crate::code`].
//!
//! Chaque opération a un chemin court pour les cas courants (deux entiers, une
//! liste et un rang) et laisse le reste aux fonctions de l'évaluateur : les
//! règles du langage ne sont écrites qu'une fois.

use crate::ast::{Action, Definition, Instruction, Noeud, OpBinaire, OpComparaison, Sorte};
use crate::code::{Code, Lieu, Op, GLOBALE, NOMMES_MAX, SANS_FORMAT};
use crate::erreurs::{Erreur, Etendue, Genre};
use crate::eval::{
    appels_sans_fin, sommet, trop_ou_trop_peu, Donnees, Evaluateur, Flux, Parcours, PLACE_APPEL,
    PLACE_MAX,
};
use crate::internes::{en_decimal, en_entier, methode_texte, Interne, Methode};
use crate::modele::Modele;
use crate::monde::Module;
use crate::objets::formule_fixe;
use crate::operations::ecrire_entier;
use crate::ramasseur::relie;
use crate::valeurs::Valeur::{self, Booleen, Decimal, Entier, Rien};
use crate::valeurs::{Case, Classe, Dico, Fonction, Objet, Resultat, Table, ELEMENTS_MAX};
use std::cell::Cell;
use std::rc::Rc;

/// Une collection en cours de parcours.
enum Etape {
    /// Prochain entier, pas, nombre d'entiers qui restent.
    Entiers(i64, i64, usize),
    Paires(Paires),
    Autre(Parcours),
}

/// Ce que `pour` tire d'`énumérer` ou d'`associer` : les colonnes, dont les
/// lignes ne deviennent des tuples que si la boucle les garde.
struct Paires {
    /// Le rang de la ligne, devant les colonnes.
    rang: Option<i64>,
    colonnes: Vec<std::vec::IntoIter<Valeur>>,
}

const PAIRES_MAX: usize = 4;

impl Paires {
    fn largeur(&self) -> usize {
        self.colonnes.len() + usize::from(self.rang.is_some())
    }

    fn suivante(&mut self) -> Option<[Option<Valeur>; PAIRES_MAX]> {
        let mut ligne = [None, None, None, None];
        let mut places = ligne.iter_mut();
        if let Some(rang) = &mut self.rang {
            *places.next()? = Some(Entier(*rang));
            *rang += 1;
        }
        for (place, colonne) in places.zip(&mut self.colonnes) {
            *place = Some(colonne.next()?);
        }
        Some(ligne)
    }
}

/// Le résultat d'une fonction, en route vers l'appelant. Un entier n'y passe
/// pas : le copier de place en place coûterait plus que le calculer.
enum Rendue {
    Rien,
    Autre(Lieu, Valeur),
}

/// Ce qu'il faut remettre à l'appelant au retour d'une fonction.
struct Cadre {
    /// La fonction qui appelle ; `None` pour le code de départ.
    appelant: Option<Rc<Fonction>>,
    /// Opération suivante de l'appelant, et endroit de l'appel dans son code.
    i: u32,
    e: u32,
    /// Où l'appelant attend le résultat.
    vers: Lieu,
    base: u32,
    haut: u32,
    /// Fin des places de la fonction appelée.
    fin: u32,
    /// Nombre de boucles en cours chez l'appelant.
    boucles: u32,
    /// Vrai si la fonction appelée vient d'un autre module ou d'une autre
    /// classe que l'appelant.
    ailleurs: bool,
    /// Présent pour peu d'appels.
    soin: Option<Box<Soin>>,
}

impl Default for Cadre {
    fn default() -> Self {
        Self {
            appelant: None,
            i: 0,
            e: 0,
            vers: Lieu::NullePart,
            base: 0,
            haut: 0,
            fin: 0,
            boucles: 0,
            ailleurs: false,
            soin: None,
        }
    }
}

/// Les fonctions qui attendent. Un cadre s'écrit et se lit à sa place : le
/// construire ailleurs puis le copier prendrait le dixième du temps d'un appel.
/// Au-delà de `nombre`, les cadres sont vides et resservent.
#[derive(Default)]
struct Pile {
    cadres: Vec<Cadre>,
    nombre: usize,
}

impl Pile {
    fn len(&self) -> usize {
        self.nombre
    }

    fn is_empty(&self) -> bool {
        self.nombre == 0
    }

    /// La place d'un appel de plus.
    #[inline(always)]
    fn suivant(&mut self) -> &mut Cadre {
        if self.nombre == self.cadres.len() {
            self.agrandir();
        }
        self.nombre += 1;
        &mut self.cadres[self.nombre - 1]
    }

    #[cold]
    #[inline(never)]
    fn agrandir(&mut self) {
        self.cadres.push(Cadre::default());
    }

    /// Le dernier cadre, laissé à sa place. S'il ne demande aucun soin,
    /// l'appelant n'a qu'à y reprendre sa fonction et à appeler `oublier`.
    #[inline(always)]
    fn dernier(&mut self) -> Option<&mut Cadre> {
        let rang = self.nombre.checked_sub(1)?;
        self.cadres.get_mut(rang)
    }

    #[inline(always)]
    fn oublier(&mut self) {
        self.nombre -= 1;
    }

    fn pop(&mut self) -> Option<Cadre> {
        let cadre = std::mem::take(self.dernier()?);
        self.oublier();
        Some(cadre)
    }
}

/// Ce que certains appels demandent de plus.
#[derive(Default)]
pub(crate) struct Soin {
    /// Variables partagées de l'appelant, à lui remettre si `rendre_cases`.
    cases: Vec<Case>,
    rendre_cases: bool,
    /// L'objet que `__créer__` prépare : l'appelant le reçoit à la place du
    /// résultat.
    cree: Option<Valeur>,
}

impl Cadre {
    /// Ce que l'appelant reçoit d'une fonction qui rend `valeur`.
    fn rendre(&mut self, valeur: Valeur) -> Rendue {
        let cree = self.soin.as_mut().and_then(|s| s.cree.take());
        Rendue::Autre(self.vers, cree.unwrap_or(valeur))
    }
}

/// Un bloc `essayer` en cours.
struct Garde {
    instruction: u16,
    fermer: u16,
    fin: u32,
    arreter: u32,
    continuer: u32,
    /// Ce qui était en cours en y entrant : appels, boucles, places de travail
    /// et texte.
    pile: usize,
    boucles: usize,
    haut: usize,
    tampon: usize,
}

/// Où en est l'exécution d'un code.
struct Course {
    /// La fonction en cours ; `None` pour le code de départ.
    active: Option<Rc<Fonction>>,
    /// Celles qui l'attendent.
    pile: Pile,
    boucles: Vec<Etape>,
    gardes: Vec<Garde>,
    rendue: Rendue,
    haut: usize,
    i: usize,
}

/// Un nombre lu sur place.
#[derive(Clone, Copy)]
enum Nombre {
    Aucun,
    Entier(i64),
    Decimal(f64),
}

#[inline(always)]
fn nombre(v: Option<&Valeur>) -> Nombre {
    match v {
        Some(Entier(n)) => Nombre::Entier(*n),
        Some(Decimal(d)) => Nombre::Decimal(*d),
        _ => Nombre::Aucun,
    }
}

/// Deux nombres dont l'un au moins est à virgule.
#[inline(always)]
fn approches(a: Nombre, b: Nombre) -> Option<(f64, f64)> {
    // Au-delà, un entier n'a pas toujours d'équivalent exact.
    let exact = |n: i64| (n.unsigned_abs() < 1 << 53).then_some(n as f64);
    let (a, b) = match (a, b) {
        (Nombre::Decimal(a), Nombre::Decimal(b)) => (a, b),
        (Nombre::Decimal(a), Nombre::Entier(b)) => (a, exact(b)?),
        (Nombre::Entier(a), Nombre::Decimal(b)) => (exact(a)?, b),
        _ => return None,
    };
    (!a.is_nan() && !b.is_nan()).then_some((a, b))
}

#[inline(always)]
fn calcul_nombres(op: OpBinaire, a: Nombre, b: Nombre) -> Option<Valeur> {
    if let (Nombre::Entier(a), Nombre::Entier(b)) = (a, b) {
        return calcul(op, a, b).map(Entier);
    }
    let (a, b) = approches(a, b)?;
    calcul_decimal(op, a, b).map(Decimal)
}

#[inline(always)]
fn comparer_nombres(op: OpComparaison, a: Nombre, b: Nombre) -> Option<bool> {
    if let (Nombre::Entier(a), Nombre::Entier(b)) = (a, b) {
        return ordre(op, a, b);
    }
    let (a, b) = approches(a, b)?;
    ordre(op, a, b)
}

/// Remplace une valeur qui n'a rien à libérer. Rend faux pour les autres.
#[inline(always)]
fn remplacer(place: &mut Option<Valeur>, valeur: Valeur) -> bool {
    let simple = matches!(
        place,
        None | Some(Entier(_) | Decimal(_) | Booleen(_) | Rien)
    );
    if simple {
        *place = Some(valeur);
    }
    simple
}

/// Module et règles de classe du code de départ.
type Depart = (Rc<Module>, Option<Rc<Modele>>);

/// Ce que devient l'évaluateur en entrant dans une fonction.
struct Entree {
    /// Début des variables de l'appelant.
    base: usize,
    haut: usize,
    fin: usize,
    ailleurs: bool,
    soin: Option<Box<Soin>>,
}

/// Rang du paramètre que désigne chaque nom, et ceux que l'appel donne, un bit
/// chacun. `None` si l'appel n'est pas juste, ou si une valeur de départ est à
/// refaire : l'évaluateur s'en charge.
pub(crate) fn rangs_des_noms(
    f: &Fonction,
    nombre: usize,
    noms: &[Rc<str>],
) -> Option<([usize; NOMMES_MAX], u64)> {
    let parametres = &f.definition.parametres;
    if nombre > parametres.len() || parametres.len() >= 64 {
        return None;
    }
    let premiers = nombre - noms.len();
    let mut donnes = (1_u64 << premiers) - 1;
    let mut rangs = [0; NOMMES_MAX];
    for (rang, nom) in rangs.iter_mut().zip(noms) {
        *rang = parametres.iter().position(|p| p.nom == *nom)?;
        if donnes >> *rang & 1 == 1 {
            return None;
        }
        donnes |= 1 << *rang;
    }
    for (rang, parametre) in parametres.iter().enumerate().skip(premiers) {
        let absent = donnes >> rang & 1 == 0;
        if absent && (!matches!(f.defauts.get(rang), Some(Some(_))) || parametre.refaite()) {
            return None;
        }
    }
    Some((rangs, donnes))
}

/// Le code de la fonction en cours, ou celui du départ.
#[inline]
fn code_de<'a>(active: &'a Option<Rc<Fonction>>, depart: &'a Code) -> &'a Code {
    let corps = |f: &'a Rc<Fonction>| f.definition.code.traduit();
    active.as_ref().and_then(corps).unwrap_or(depart)
}

/// Le résultat d'un calcul sur deux entiers. `None` laisse les cas rares, dont
/// les erreurs, au chemin général.
#[inline(always)]
fn calcul(op: OpBinaire, a: i64, b: i64) -> Option<i64> {
    match op {
        OpBinaire::Plus => a.checked_add(b),
        OpBinaire::Moins => a.checked_sub(b),
        OpBinaire::Fois => a.checked_mul(b),
        OpBinaire::Reste if b > 0 => Some(a.rem_euclid(b)),
        OpBinaire::DiviseEntier if b > 0 => Some(a.div_euclid(b)),
        _ => None,
    }
}

/// Le même calcul quand un des nombres est à virgule. Une division par zéro ou
/// un résultat infini sont des erreurs, que le chemin général explique.
#[inline(always)]
fn calcul_decimal(op: OpBinaire, a: f64, b: f64) -> Option<f64> {
    let resultat = match op {
        OpBinaire::Plus => a + b,
        OpBinaire::Moins => a - b,
        OpBinaire::Fois => a * b,
        OpBinaire::Divise => a / b,
        _ => return None,
    };
    resultat.is_finite().then_some(resultat)
}

/// Compare deux nombres. `None` pour `dans`, qui échoue sur un nombre.
#[inline(always)]
fn ordre<T: PartialOrd>(op: OpComparaison, a: T, b: T) -> Option<bool> {
    // Un bit pour « plus petit », un pour « égal », un pour « plus grand » :
    // il n'y a pas d'aiguillage à prévoir.
    let acceptes = match op {
        OpComparaison::Egal => 0b010,
        OpComparaison::Different => 0b101,
        OpComparaison::Inferieur => 0b001,
        OpComparaison::InferieurEgal => 0b011,
        OpComparaison::Superieur => 0b100,
        OpComparaison::SuperieurEgal => 0b110,
        OpComparaison::Dans => 0,
    };
    let bit = 1 << (u8::from(a >= b) + u8::from(a > b));
    (acceptes != 0).then_some(acceptes & bit != 0)
}

/// Les variables qui se partagent ce que `pour` vient de poser en `vers`, si
/// l'opération `i` ne fait que cela et qu'il y en a `largeur`.
fn reparties(code: &Code, i: usize, vers: Lieu, largeur: usize) -> Option<&[Lieu]> {
    let (Op::Affecter { cible, a, .. }, Lieu::Temporaire(pose)) = (code.ops.get(i)?, vers) else {
        return None;
    };
    let lieux = code.repartitions[usize::from(*cible)].as_deref()?;
    (matches!(a, Lieu::Temporaire(lu) if *lu == pose) && lieux.len() == largeur).then_some(lieux)
}

impl Evaluateur {
    /// Le suivi de `pourquoi` et le débogueur ont besoin de l'arbre.
    #[inline]
    fn machine_permise(&self) -> bool {
        self.suivi.is_none()
    }

    /// Exécute le corps d'une fonction.
    #[inline]
    pub(crate) fn corps(&mut self, d: &Definition) -> Resultat<Flux> {
        if self.machine_permise() && d.sorte != Sorte::Classe {
            if let Some(code) = d.code.corps(d) {
                return self.executer_code(code);
            }
        }
        self.bloc(&d.corps)
    }

    /// Exécute une boucle, si elle se traduit.
    #[inline]
    pub(crate) fn boucle(&mut self, i: &Instruction) -> Option<Resultat<Flux>> {
        if !self.machine_permise() {
            return None;
        }
        let code = i.code.boucle(i)?;
        let haut = self.locales.len();
        let resultat = self.executer_code(code);
        self.locales.truncate(haut);
        Some(resultat)
    }

    /// L'entier qui se trouve à cet endroit, si c'en est un.
    #[inline(always)]
    fn entier(&self, haut: usize, lieu: Lieu) -> Option<i64> {
        let valeur = match lieu {
            Lieu::Entier(n) => return Some(i64::from(n)),
            Lieu::Locale(rang, _) => self.locales.get(self.base + usize::from(rang)),
            Lieu::Temporaire(rang) => self.locales.get(haut + usize::from(rang)),
            Lieu::Globale(rang, _) => {
                return match self.module.globales.borrow().valeurs.get(usize::from(rang)) {
                    Some(Some(Entier(n))) => Some(*n),
                    _ => None,
                }
            }
            Lieu::Partagee(rang, _) => {
                return match *self.cases[usize::from(rang)].borrow() {
                    Some(Entier(n)) => Some(n),
                    _ => None,
                }
            }
            Lieu::Constante(_) | Lieu::NullePart => return None,
        };
        match valeur {
            Some(Some(Entier(n))) => Some(*n),
            _ => None,
        }
    }

    /// Regarde une valeur sur place. `None` si la variable n'en a pas ou si
    /// c'est une formule.
    #[inline(always)]
    fn regarder<T>(
        &self,
        code: &Code,
        haut: usize,
        lieu: Lieu,
        voir: impl FnOnce(&Valeur) -> Option<T>,
    ) -> Option<T> {
        match lieu {
            Lieu::Locale(rang, _) => voir(self.locales[self.base + usize::from(rang)].as_ref()?),
            Lieu::Temporaire(rang) => voir(self.locales[haut + usize::from(rang)].as_ref()?),
            Lieu::Globale(rang, _) => {
                let globales = self.module.globales.borrow();
                voir(globales.valeurs[usize::from(rang)].as_ref()?)
            }
            Lieu::Partagee(rang, _) => voir(self.cases[usize::from(rang)].borrow().as_ref()?),
            Lieu::Constante(rang) => voir(&code.constantes[usize::from(rang)]),
            Lieu::Entier(n) => voir(&Entier(i64::from(n))),
            Lieu::NullePart => None,
        }
    }

    /// Deux nombres dont l'un au moins est à virgule.
    #[inline(always)]
    fn decimaux(&self, code: &Code, haut: usize, a: Lieu, b: Lieu) -> Option<(f64, f64)> {
        let nombre = |v: &Valeur| match v {
            Decimal(d) if !d.is_nan() => Some((*d, true)),
            // Au-delà, un entier n'a pas toujours d'équivalent exact.
            Entier(n) if n.unsigned_abs() < 1 << 53 => Some((*n as f64, false)),
            _ => None,
        };
        let (a, premier) = self.regarder(code, haut, a, nombre)?;
        let (b, second) = self.regarder(code, haut, b, nombre)?;
        (premier || second).then_some((a, b))
    }

    /// La valeur qui se trouve à cet endroit ; une place de travail se vide.
    #[inline]
    fn valeur(&mut self, code: &Code, haut: usize, lieu: Lieu) -> Resultat<Valeur> {
        let (valeur, noeud) = match lieu {
            Lieu::Temporaire(rang) => {
                let valeur = self.locales[haut + usize::from(rang)].take();
                return Ok(valeur.unwrap_or(Rien));
            }
            Lieu::Entier(n) => return Ok(Entier(i64::from(n))),
            Lieu::Constante(rang) => return Ok(code.constantes[usize::from(rang)].clone()),
            Lieu::NullePart => return Ok(Rien),
            Lieu::Locale(rang, noeud) => {
                (self.locales[self.base + usize::from(rang)].clone(), noeud)
            }
            Lieu::Globale(rang, noeud) => {
                let globales = self.module.globales.borrow();
                (globales.valeurs[usize::from(rang)].clone(), noeud)
            }
            Lieu::Partagee(rang, noeud) => (self.cases[usize::from(rang)].borrow().clone(), noeud),
        };
        match valeur {
            Some(valeur) if !matches!(valeur, Valeur::Formule(_)) => Ok(valeur),
            // Une formule se calcule, une variable vide est une erreur.
            _ => self.evaluer(&code.noeuds[usize::from(noeud)]),
        }
    }

    /// Range un résultat.
    #[inline(always)]
    fn poser(&mut self, code: &Code, haut: usize, lieu: Lieu, valeur: Valeur) -> Resultat<()> {
        // L'ancienne valeur est libérée une fois la place rendue : sa
        // disparition peut exécuter du code Python.
        let ancienne = match lieu {
            Lieu::Locale(rang, _) => self.locales[self.base + usize::from(rang)].replace(valeur),
            Lieu::Temporaire(rang) => {
                self.locales[haut + usize::from(rang)] = Some(valeur);
                return Ok(());
            }
            Lieu::Globale(rang, _) => {
                self.module.globales.borrow_mut().valeurs[usize::from(rang)].replace(valeur)
            }
            Lieu::Partagee(rang, _) => self.cases[usize::from(rang)].replace(Some(valeur)),
            Lieu::NullePart | Lieu::Entier(_) | Lieu::Constante(_) => return Ok(()),
        };
        if let Some(Valeur::Formule(_)) = &ancienne {
            return self.refuser_formule(code, lieu, ancienne);
        }
        Ok(())
    }

    /// Range un entier. Remplacer un entier par un autre ne libère rien.
    #[inline(always)]
    fn poser_entier(&mut self, code: &Code, haut: usize, lieu: Lieu, n: i64) -> Resultat<()> {
        let place = match lieu {
            Lieu::Locale(rang, _) => self.locales.get_mut(self.base + usize::from(rang)),
            Lieu::Temporaire(rang) => self.locales.get_mut(haut + usize::from(rang)),
            Lieu::Globale(rang, _) => {
                let mut globales = self.module.globales.borrow_mut();
                if let Some(Some(Entier(place))) = globales.valeurs.get_mut(usize::from(rang)) {
                    *place = n;
                    return Ok(());
                }
                None
            }
            _ => None,
        };
        match place {
            Some(Some(Entier(place))) => {
                *place = n;
                Ok(())
            }
            Some(place @ None) => {
                *place = Some(Entier(n));
                Ok(())
            }
            _ => self.poser(code, haut, lieu, Entier(n)),
        }
    }

    /// Remet une formule `toujours` à sa place, et refuse le changement.
    #[cold]
    #[inline(never)]
    fn refuser_formule(
        &mut self,
        code: &Code,
        lieu: Lieu,
        formule: Option<Valeur>,
    ) -> Resultat<()> {
        let (Lieu::Locale(_, rang) | Lieu::Globale(_, rang) | Lieu::Partagee(_, rang)) = lieu
        else {
            return Ok(());
        };
        let noeud = &code.noeuds[usize::from(rang)];
        let Noeud::Nom(variable) = &noeud.noeud else {
            return Ok(());
        };
        self.remettre(variable, formule);
        Err(formule_fixe(&variable.nom, noeud.etendue))
    }

    /// La valeur d'une variable que `x += 1` va changer.
    fn prendre(&mut self, code: &Code, haut: usize, lieu: Lieu) -> Resultat<Valeur> {
        if let Lieu::Locale(_, rang) | Lieu::Globale(_, rang) | Lieu::Partagee(_, rang) = lieu {
            let noeud = &code.noeuds[usize::from(rang)];
            if let Noeud::Nom(variable) = &noeud.noeud {
                let valeur = self.lire(variable, noeud.etendue)?;
                if matches!(valeur, Valeur::Formule(_)) {
                    return Err(formule_fixe(&variable.nom, noeud.etendue));
                }
                return Ok(valeur);
            }
        }
        self.valeur(code, haut, lieu)
    }

    /// `liste[rang]` quand les deux sont ordinaires.
    #[inline(always)]
    fn element_court(&self, code: &Code, haut: usize, objet: Lieu, rang: Lieu) -> Option<Valeur> {
        let place = || usize::try_from(self.entier(haut, rang)?).ok();
        self.regarder(code, haut, objet, |objet| match objet {
            Valeur::Liste(l) if l.1.get().is_none() => l.0.borrow().get(place()?).cloned(),
            Valeur::Tuple(t) => t.0.get(place()?).cloned(),
            Valeur::Dictionnaire(d) if d.1.get().is_none() => {
                let d = d.0.borrow();
                self.regarder(code, haut, rang, |rang| d.lire(rang)?.cloned())
            }
            _ => None,
        })
    }

    /// `objet[a][b]` entre des variables, dans des listes ordinaires.
    #[inline(always)]
    fn element_double(&self, premiere: usize, objet: u16, a: u16, b: u16) -> Option<Valeur> {
        let globales = self.module.globales.borrow();
        let lire = |lieu: u16| match lieu & GLOBALE {
            0 => self.locales[premiere + usize::from(lieu)].as_ref(),
            _ => globales.valeurs[usize::from(lieu & !GLOBALE)].as_ref(),
        };
        let rang = |lieu: u16| match lire(lieu)? {
            Entier(n) => usize::try_from(*n).ok(),
            _ => None,
        };
        let (a, b) = (rang(a)?, rang(b)?);
        let Valeur::Liste(lignes) = lire(objet)? else {
            return None;
        };
        if lignes.1.get().is_some() {
            return None;
        }
        let lignes = lignes.0.borrow();
        match lignes.get(a)? {
            Valeur::Liste(ligne) if ligne.1.get().is_none() => ligne.0.borrow().get(b).cloned(),
            Valeur::Tuple(ligne) => ligne.0.get(b).cloned(),
            _ => None,
        }
    }

    /// Range un nombre calculé. Rend faux, sans rien changer, si l'ancienne
    /// valeur demande un soin.
    #[inline(always)]
    fn ranger_nombre(&mut self, premiere: usize, vers: u16, valeur: Valeur) -> bool {
        if vers & GLOBALE != 0 {
            let mut globales = self.module.globales.borrow_mut();
            return remplacer(&mut globales.valeurs[usize::from(vers & !GLOBALE)], valeur);
        }
        remplacer(&mut self.locales[premiere + usize::from(vers)], valeur)
    }

    /// Les méthodes les plus appelées des valeurs ordinaires. L'objet et ses
    /// arguments se lisent où ils ont été calculés : rien n'est recopié ni
    /// rassemblé. `None` laisse tout en place pour la forme générale.
    #[inline]
    fn methode_courte(
        &mut self,
        places: std::ops::Range<usize>,
        m: Methode,
        e: Etendue,
    ) -> Option<Resultat<Valeur>> {
        let debut = places.start;
        let (objet, arguments) = self.locales[places].split_first_mut()?;
        let objet = objet.as_ref()?;
        let resultat = match (objet, m, &mut *arguments) {
            (Valeur::Liste(l), Methode::Ajouter, [neuve]) => {
                if l.1.get().is_some()
                    || self.monde.attention.get()
                    || l.0.borrow().len() >= ELEMENTS_MAX
                {
                    return None;
                }
                let neuve = neuve.take()?;
                if relie(&neuve) {
                    self.monde.suspects.borrow_mut().collection(objet);
                }
                l.0.borrow_mut().push(neuve);
                Ok(Rien)
            }
            (Valeur::Liste(l), Methode::Retirer, []) => {
                if l.1.get().is_some() || self.monde.attention.get() {
                    return None;
                }
                let retiree = l.0.borrow_mut().pop();
                Ok(retiree?)
            }
            (Valeur::Dictionnaire(d), Methode::Obtenir, [cle, sinon @ ..]) if sinon.len() < 2 => {
                if d.1.get().is_some() || sinon.iter().flatten().any(Valeur::est_ailleurs) {
                    return None;
                }
                let trouvee = d.0.borrow().lire(cle.as_ref()?)?.cloned();
                let sinon = || sinon.first_mut().and_then(Option::take);
                let valeur = trouvee.or_else(sinon).unwrap_or(Rien);
                arguments.fill_with(|| None);
                Ok(valeur)
            }
            (Valeur::Texte(t), _, arguments) if m != Methode::Joindre && arguments.len() < 3 => {
                if !arguments
                    .iter()
                    .all(|a| matches!(a, Some(Valeur::Texte(_))))
                {
                    return None;
                }
                let nombre = arguments.len();
                let mut donnes = [Rien, Rien];
                for (place, a) in donnes.iter_mut().zip(arguments) {
                    *place = a.take().unwrap_or(Rien);
                }
                match methode_texte(t, m, &donnes[..nombre], e) {
                    Ok(Some(valeur)) => Ok(valeur),
                    Err(erreur) => Err(erreur),
                    // Python connaît d'autres méthodes : il lui faut tout.
                    Ok(None) => {
                        let places = self.locales[debut + 1..].iter_mut();
                        for (place, a) in places.zip(donnes).take(nombre) {
                            *place = Some(a);
                        }
                        return None;
                    }
                }
            }
            _ => return None,
        };
        self.locales[debut] = None;
        Some(resultat)
    }

    /// Les fonctions natives les plus appelées, sur une valeur ordinaire.
    #[inline]
    fn interne_court(&mut self, f: Interne, place: usize, e: Etendue) -> Option<Resultat<Valeur>> {
        let v = self.locales[place].as_ref()?;
        let resultat = match (f, v) {
            (Interne::Longueur, Valeur::Liste(l)) if l.1.get().is_none() => {
                Ok(Entier(l.0.borrow().len() as i64))
            }
            (Interne::Longueur, Valeur::Dictionnaire(d)) if d.1.get().is_none() => {
                Ok(Entier(d.0.borrow().longueur() as i64))
            }
            (Interne::Longueur, Valeur::Texte(t)) => Ok(Entier(t.chars().count() as i64)),
            (Interne::Entier, Valeur::Texte(_) | Entier(_) | Decimal(_)) => en_entier(v, e),
            (Interne::Decimal, Valeur::Texte(_) | Entier(_) | Decimal(_)) => en_decimal(v, e),
            (Interne::Texte, Entier(n)) => {
                let mut texte = String::new();
                ecrire_entier(&mut texte, *n);
                Ok(Valeur::texte(texte))
            }
            _ => return None,
        };
        self.locales[place] = None;
        Some(resultat)
    }

    /// Les lignes d'un `énumérer` ou d'un `associer` ordinaire, prêt à être
    /// appelé en `place`. `None` laisse tout en place.
    fn lire_paires(&mut self, place: usize, nombre: usize, e: Etendue) -> Resultat<Option<Paires>> {
        let (rang, nom) = match self.locales[place] {
            Some(Valeur::Interne(Interne::Enumerer)) if nombre == 1 => (Some(0), "énumérer"),
            Some(Valeur::Interne(Interne::Associer)) if (1..=PAIRES_MAX).contains(&nombre) => {
                (None, "associer")
            }
            _ => return Ok(None),
        };
        let places = place + 1..place + 1 + nombre;
        let ordinaire = |v: &Option<Valeur>| match v {
            Some(v @ (Valeur::Liste(_) | Valeur::Tuple(_) | Valeur::Dictionnaire(_))) => {
                !v.est_ailleurs()
            }
            _ => false,
        };
        if !self.locales[places.clone()].iter().all(ordinaire) {
            return Ok(None);
        }
        self.locales[place] = None;
        let mut colonnes = Vec::with_capacity(nombre);
        for rang in places {
            let collection = self.locales[rang].take().unwrap_or(Rien);
            colonnes.push(self.elements(&collection, nom, e)?.into_iter());
        }
        Ok(Some(Paires { rang, colonnes }))
    }

    /// `a, b = valeur` entre variables ordinaires, quand le nombre y est. Rend
    /// faux sans avoir rien fait pour les autres cas.
    #[inline]
    fn repartir_court(
        &mut self,
        code: &Code,
        haut: usize,
        lieux: &[Lieu],
        valeur: &mut Valeur,
    ) -> Resultat<bool> {
        let mut prises: [Option<Valeur>; 4] = [None, None, None, None];
        if lieux.len() > prises.len() {
            return Ok(false);
        }
        // Une liste que rien d'autre ne garde donne ses valeurs.
        match valeur {
            Valeur::Liste(l) if l.1.get().is_none() && l.0.borrow().len() == lieux.len() => {
                match Rc::get_mut(l) {
                    Some(l) => prises
                        .iter_mut()
                        .zip(l.0.get_mut().drain(..))
                        .for_each(|(place, v)| *place = Some(v)),
                    None => prises
                        .iter_mut()
                        .zip(l.0.borrow().iter())
                        .for_each(|(place, v)| *place = Some(v.clone())),
                }
            }
            Valeur::Tuple(t) if t.0.len() == lieux.len() => prises
                .iter_mut()
                .zip(&t.0)
                .for_each(|(place, v)| *place = Some(v.clone())),
            _ => return Ok(false),
        }
        for (lieu, valeur) in lieux.iter().zip(prises) {
            self.poser(code, haut, *lieu, valeur.unwrap_or(Rien))?;
        }
        Ok(true)
    }

    /// Écrit une valeur dans le texte en cours.
    #[inline]
    fn ecrire_morceau(
        &mut self,
        code: &Code,
        haut: usize,
        (a, format): (Lieu, u16),
        e: Etendue,
    ) -> Resultat<()> {
        if format == SANS_FORMAT {
            let mut tampon = std::mem::take(&mut self.tampon);
            let ecrit = self.regarder(code, haut, a, |v| match v {
                Valeur::Texte(t) => {
                    tampon.push_str(t);
                    Some(())
                }
                Entier(n) => {
                    ecrire_entier(&mut tampon, *n);
                    Some(())
                }
                _ => None,
            });
            self.tampon = tampon;
            if ecrit.is_some() {
                self.liberer(haut, a);
                return Ok(());
            }
        }
        let valeur = self.valeur(code, haut, a)?;
        let format = match format {
            SANS_FORMAT => "",
            rang => &code.morceaux[usize::from(rang)],
        };
        self.ecrire_valeur(&valeur, format, e)
    }

    /// Où commence le texte en cours d'écriture.
    #[inline]
    fn debut_du_texte(&self, haut: usize, place: u16) -> usize {
        match self.locales[haut + usize::from(place)] {
            Some(Entier(n)) => n as usize,
            _ => 0,
        }
    }

    /// Quitte autant de blocs `essayer`.
    fn fermer(&mut self, gardes: &mut Vec<Garde>, nombre: u16) {
        for _ in 0..nombre {
            gardes.pop();
            self.compter_essai(false);
        }
    }

    /// Quitte ceux de la fonction en cours, qui a `appels` appelants.
    #[inline]
    fn fermer_fonction(&mut self, gardes: &mut Vec<Garde>, appels: usize) {
        while gardes.last().is_some_and(|g| g.pile == appels) {
            self.fermer(gardes, 1);
        }
    }

    /// Vide une place de travail lue sur place.
    #[inline(always)]
    fn liberer(&mut self, haut: usize, lieu: Lieu) {
        if let Lieu::Temporaire(rang) = lieu {
            self.locales[haut + usize::from(rang)] = None;
        }
    }

    /// `liste[rang] = valeur` quand rien n'est à surveiller. Rend faux sans
    /// avoir rien fait pour les autres cas.
    #[inline(always)]
    fn changer_court(
        &mut self,
        code: &Code,
        haut: usize,
        valeur: Lieu,
        objet: Lieu,
        rang: Lieu,
    ) -> bool {
        if self.monde.attention.get() {
            return false;
        }
        let Some(rang) = self
            .entier(haut, rang)
            .and_then(|n| usize::try_from(n).ok())
        else {
            return false;
        };
        let simple = |v: &Valeur| match v {
            Valeur::Formule(_) => None,
            v if relie(v) => None,
            v => Some(v.clone()),
        };
        let Some(neuve) = self.regarder(code, haut, valeur, simple) else {
            return false;
        };
        let ancienne = self.regarder(code, haut, objet, |objet| match objet {
            Valeur::Liste(l) if l.1.get().is_none() => {
                let mut l = l.0.borrow_mut();
                Some(std::mem::replace(l.get_mut(rang)?, neuve))
            }
            _ => None,
        });
        if ancienne.is_none() {
            return false;
        }
        drop(ancienne);
        self.liberer(haut, valeur);
        self.liberer(haut, objet);
        true
    }

    /// Un calcul qui n'est pas une simple affaire d'entiers.
    #[inline(never)]
    fn binaire_general(
        &mut self,
        code: &Code,
        haut: usize,
        op: OpBinaire,
        (a, b, vers, e): (Lieu, Lieu, Lieu, u32),
    ) -> Resultat<()> {
        let a = self.valeur(code, haut, a)?;
        let b = self.valeur(code, haut, b)?;
        let valeur = self.binaire(op, a, b, code.endroits[e as usize])?;
        self.poser(code, haut, vers, valeur)
    }

    fn est_vraie(&mut self, valeur: &Valeur, e: Etendue) -> Resultat<bool> {
        match valeur.est_vrai() {
            Some(vraie) => Ok(vraie),
            None => self.vrai(valeur, e),
        }
    }

    /// Exécute un code. Les places de travail restent au-dessus des variables :
    /// l'appelant les retire.
    pub(crate) fn executer_code(&mut self, depart: &Code) -> Resultat<Flux> {
        let origine = (self.module.clone(), self.modele.clone());
        let haut = self.locales.len();
        debug_assert!(depart.locales == 0 || haut == self.base + depart.locales);
        self.locales.resize_with(haut + depart.temporaires, || None);
        let tampon = self.tampon.len();
        let mut course = Course {
            active: None,
            pile: Pile::default(),
            boucles: Vec::new(),
            gardes: Vec::new(),
            rendue: Rendue::Rien,
            haut,
            i: 0,
        };
        loop {
            let mut erreur = match self.derouler(depart, &origine, &mut course) {
                Ok(flux) => return Ok(flux),
                Err(erreur) => erreur,
            };
            loop {
                match self.attraper(depart, &origine, &mut course, erreur) {
                    Ok(None) => break,
                    Ok(Some(flux)) => return Ok(flux),
                    // Un bloc `sauf` peut échouer à son tour.
                    Err(autre) if !course.gardes.is_empty() || !course.pile.is_empty() => {
                        erreur = autre;
                    }
                    Err(autre) => {
                        self.tampon.truncate(tampon);
                        return Err(autre);
                    }
                }
            }
        }
    }

    /// Mène une erreur au bloc `essayer` le plus proche et exécute son `sauf`.
    /// Chaque fonction quittée rend sa place et laisse sa trace. Renvoie ce que
    /// le code de départ retourne, s'il s'arrête là.
    #[cold]
    #[inline(never)]
    fn attraper(
        &mut self,
        depart: &Code,
        origine: &Depart,
        course: &mut Course,
        mut erreur: Box<Erreur>,
    ) -> Resultat<Option<Flux>> {
        // Une sortie fermée ou un arrêt demandé de l'extérieur doivent terminer
        // le programme.
        let garde = match erreur.genre {
            Genre::Interruption | Genre::Sortie => None,
            _ => course.gardes.pop(),
        };
        let appels = garde.as_ref().map_or(0, |g| g.pile);
        while course.pile.len() > appels {
            let (Some(finie), Some(cadre)) = (course.active.take(), course.pile.pop()) else {
                break;
            };
            let ligne = code_de(&cadre.appelant, depart).endroits[cadre.e as usize].ligne;
            let d = &finie.definition;
            erreur.traverser(&d.nom, &d.source, ligne);
            if let Some(Valeur::Objet(o)) = cadre.soin.as_ref().and_then(|s| s.cree.as_ref()) {
                erreur.nommer_l_appel("__init__", &o.classe.nom);
            }
            let fin = cadre.fin as usize;
            course.active = self.revenir(&finie, cadre, fin, origine);
        }
        let Some(garde) = garde else {
            for _ in course.gardes.drain(..) {
                self.compter_essai(false);
            }
            return Err(erreur);
        };
        self.compter_essai(false);
        self.tampon.truncate(garde.tampon);
        course.boucles.truncate(garde.boucles);
        course.haut = garde.haut;
        let code = code_de(&course.active, depart);
        self.locales.truncate(garde.haut);
        self.locales
            .resize_with(garde.haut + code.temporaires, || None);
        let essai = &code.instructions[usize::from(garde.instruction)];
        let Action::Essayer(corps) = &essai.action else {
            return Err(erreur);
        };
        match self.rattraper(corps, erreur, essai.etendue)? {
            Flux::Suite => course.i = garde.fin as usize,
            Flux::Arreter => {
                self.fermer(&mut course.gardes, garde.fermer);
                course.i = garde.arreter as usize;
            }
            Flux::Continuer => {
                self.fermer(&mut course.gardes, garde.fermer);
                course.i = garde.continuer as usize;
            }
            Flux::Retour(valeur) => {
                self.fermer_fonction(&mut course.gardes, course.pile.len());
                let (Some(mut cadre), Some(finie)) = (course.pile.pop(), course.active.take())
                else {
                    return Ok(Some(Flux::Retour(valeur)));
                };
                course.rendue = cadre.rendre(valeur);
                course.i = cadre.i as usize;
                course.haut = cadre.haut as usize;
                course.boucles.truncate(cadre.boucles as usize);
                let fin = cadre.fin as usize;
                course.active = self.revenir(&finie, cadre, fin, origine);
            }
        }
        Ok(None)
    }

    /// Hauteur que peut avoir une fonction exécutée ici même : zéro si toutes
    /// demandent un soin que seul l'évaluateur a, comme des types à vérifier ou
    /// un temps à mesurer.
    fn marge(&self) -> usize {
        if self.monde.profil.is_some() || self.monde.types {
            return 0;
        }
        match self.plancher {
            0 => usize::MAX,
            // Les appels de la machine n'emploient pas la pile du système : son
            // sommet ne bouge pas d'ici.
            plancher => sommet().saturating_sub(plancher) / (crate::PILE / PLACE_MAX),
        }
    }

    /// Le code d'une fonction que la machine peut exécuter elle-même.
    #[inline(always)]
    fn admettre(fonction: &Fonction, marge: usize) -> Option<&Code> {
        let d = &*fonction.definition;
        let code = match d.code.traduit() {
            Some(code) => code,
            None => d.code.corps(d)?,
        };
        (code.direct && code.hauteur <= marge).then_some(code)
    }

    /// Un appel venu de l'arbre, si la fonction ne fait que des calculs. Ses
    /// arguments sont au bout des variables, à partir de `base`.
    #[inline]
    pub(crate) fn calculer_ici(&mut self, f: &Fonction, base: usize) -> Option<Valeur> {
        if self.suivi.is_some() {
            return None;
        }
        let marge = self.marge();
        let code = Self::admettre(f, marge).filter(|c| c.nombres.possible())?;
        self.appel_en_nombres(f, code, base..self.locales.len(), marge)
    }

    /// Range les arguments d'un appel dans l'ordre des paramètres, avec les
    /// valeurs de départ de ceux qui manquent. `None` laisse tout en place : une
    /// valeur manque, est en trop, ou se refait à chaque appel.
    fn completer(
        &mut self,
        f: &Fonction,
        places: std::ops::Range<usize>,
        noms: &[Rc<str>],
    ) -> Option<std::ops::Range<usize>> {
        let (rangs, donnees) = rangs_des_noms(f, places.len(), noms)?;
        let debut = places.start;
        let fin = debut + f.definition.parametres.len();
        let premiers = places.len() - noms.len();
        if self.locales.len() < fin {
            self.locales.resize_with(fin, || None);
        }
        let rangs = &rangs[..noms.len()];
        if rangs.iter().zip(premiers..).any(|(a, b)| *a != b) {
            let mut valeurs: [Option<Valeur>; NOMMES_MAX] = Default::default();
            for (valeur, rang) in valeurs.iter_mut().zip(debut + premiers..places.end) {
                *valeur = self.locales[rang].take();
            }
            for (rang, valeur) in rangs.iter().zip(valeurs) {
                self.locales[debut + rang] = valeur;
            }
        }
        for (rang, defaut) in f.defauts.iter().enumerate().skip(premiers) {
            if donnees >> rang & 1 == 0 {
                self.locales[debut + rang].clone_from(defaut);
            }
        }
        Some(debut..fin)
    }

    /// Des arguments calculés, pour un appel que la machine ne fait pas.
    fn arguments_places(&mut self, places: std::ops::Range<usize>) -> Donnees {
        // Une place de plus : l'objet d'une méthode vient devant.
        let mut positions = Vec::with_capacity(places.len() + 1);
        positions.extend(self.locales[places].iter_mut().filter_map(Option::take));
        Donnees::simples(positions)
    }

    /// La fonction `__créer__` d'une classe ordinaire, si elle attend juste
    /// ces arguments.
    fn createur(classe: &Rc<Classe>, nombre: usize) -> Option<Rc<Fonction>> {
        if classe.modele.is_some() || classe.genre.is_some() || classe.ailleurs.get().is_some() {
            return None;
        }
        match classe.membre("__init__")? {
            Valeur::Fonction(f)
                if f.definition.simple && f.definition.parametres.len() == nombre + 1 =>
            {
                Some(f)
            }
            _ => None,
        }
    }

    /// Variables partagées d'un appel : celles que la fonction a prises en
    /// naissant, puis les siennes.
    #[inline(never)]
    fn cases_d_appel(&mut self, f: &Fonction, base: usize, cases: &mut Vec<Case>) {
        let d = &*f.definition;
        cases.reserve(d.captures.len() + d.partagees);
        cases.extend(f.captures.iter().cloned());
        cases.resize_with(d.captures.len() + d.partagees, Case::default);
        if d.partagees > 0 {
            let mut suspects = self.monde.suspects.borrow_mut();
            cases[d.captures.len()..]
                .iter()
                .for_each(|c| suspects.case(c));
        }
        for (rang, case) in &d.parametres_partages {
            cases[*case].replace(self.locales[base + rang].take());
        }
    }

    /// Garde ce qu'un appel a employé pour un autre, vidé. Au-delà de quelques
    /// dizaines, des appels très profonds retiendraient de la place pour rien.
    fn ranger_soin(&mut self, mut soin: Box<Soin>) {
        soin.cases.clear();
        soin.rendre_cases = false;
        soin.cree = None;
        if self.soins.len() < 64 && soin.cases.capacity() < 64 {
            self.soins.push(soin);
        }
    }

    /// `objet.nom = valeur` pour un objet d'une classe sans règles, quand rien
    /// n'est à surveiller. Rend la valeur dans les autres cas.
    #[inline]
    fn changer_attribut_court(
        &mut self,
        objet: &Valeur,
        nom: &Rc<str>,
        valeur: Valeur,
        piste: &Cell<u32>,
    ) -> Result<(), Valeur> {
        let Valeur::Objet(o) = objet else {
            return Err(valeur);
        };
        if self.monde.attention.get() || !Self::ordinaire(o) {
            return Err(valeur);
        }
        // Une propriété ne reçoit pas de valeur, même si l'objet a ce nom.
        let propriete = o.classe.lignee().any(|c| {
            let membres = c.membres.borrow();
            matches!(membres.obtenir(nom), Some(Valeur::Descripteur(_)))
        });
        if propriete {
            return Err(valeur);
        }
        let ancienne = {
            let mut attributs = o.attributs.borrow_mut();
            let ancienne = attributs.ranger_a(nom, valeur, piste);
            if ancienne.is_none() && attributs.0.len() > o.classe.taille.get() {
                o.classe.taille.set(attributs.0.len());
            }
            ancienne
        };
        drop(ancienne);
        Ok(())
    }

    #[inline]
    fn ordinaire(o: &Objet) -> bool {
        o.classe.modele.is_none() && o.ailleurs.get().is_none()
    }

    /// Commence l'exécution d'une fonction admise, comme
    /// [`Evaluateur::executer_fonction`]. Ses variables commencent là où ses
    /// arguments ont été calculés : les places de travail qui suivent ne
    /// servent plus à l'appelant.
    #[inline(always)]
    fn descendre(
        &mut self,
        fonction: &Fonction,
        code: &Code,
        places: std::ops::Range<usize>,
        endroit: Etendue,
    ) -> Resultat<Entree> {
        self.tour(endroit)?;
        if self.place + code.place > PLACE_MAX {
            return Err(appels_sans_fin(&fonction.definition, endroit));
        }
        self.place += code.place;
        let base = places.start;
        let haut = base + code.locales;
        let fin = haut + code.temporaires;
        for variable in places.end..haut {
            match self.locales.get_mut(variable) {
                Some(place) => *place = None,
                None => break,
            }
        }
        if self.locales.len() < fin {
            self.locales.resize_with(fin, || None);
        }
        let d = &*fonction.definition;
        let mut soin = None;
        if d.captures.len() + d.partagees > 0 {
            let mut neuf = self.soins.pop().unwrap_or_default();
            self.cases_d_appel(fonction, base, &mut neuf.cases);
            std::mem::swap(&mut self.cases, &mut neuf.cases);
            neuf.rendre_cases = true;
            soin = Some(neuf);
        }
        let meme_modele = match (&self.modele, &fonction.modele) {
            (None, None) => true,
            (Some(a), Some(b)) => Rc::ptr_eq(a, b),
            _ => false,
        };
        let ailleurs = !meme_modele || !Rc::ptr_eq(&self.module, &fonction.module);
        if ailleurs {
            self.module = fonction.module.clone();
            self.modele = fonction.modele.clone();
        }
        let base = std::mem::replace(&mut self.base, base);
        Ok(Entree {
            base,
            haut,
            fin,
            ailleurs,
            soin,
        })
    }

    /// Rend à l'appelant ses variables et ses droits, et le désigne.
    fn revenir(
        &mut self,
        finie: &Fonction,
        mut cadre: Cadre,
        fin: usize,
        depart: &Depart,
    ) -> Option<Rc<Fonction>> {
        if let Some(mut soin) = cadre.soin.take() {
            if soin.rendre_cases {
                std::mem::swap(&mut self.cases, &mut soin.cases);
            }
            self.ranger_soin(soin);
        }
        let place = finie.definition.hauteur + PLACE_APPEL;
        self.rendre_la_main(&mut cadre, place, fin, depart)
    }

    /// La part de [`Evaluateur::revenir`] qui vaut pour tous les appels. Les
    /// places de la fonction finie se vident jusqu'à `fin` : ses places de
    /// travail le sont déjà si elle s'est terminée sans erreur.
    #[inline(always)]
    fn rendre_la_main(
        &mut self,
        cadre: &mut Cadre,
        place: usize,
        fin: usize,
        depart: &Depart,
    ) -> Option<Rc<Fonction>> {
        self.place -= place;
        let base = std::mem::replace(&mut self.base, cadre.base as usize);
        let appelant = cadre.appelant.take();
        if cadre.ailleurs {
            let (module, modele) = match &appelant {
                Some(f) => (&f.module, &f.modele),
                None => (&depart.0, &depart.1),
            };
            self.module = module.clone();
            self.modele = modele.clone();
        }
        // Un entier n'a rien à libérer : il reste là, et l'appel suivant écrit
        // par-dessus.
        for place in &mut self.locales[base..fin] {
            if !matches!(place, None | Some(Entier(_))) {
                *place = None;
            }
        }
        appelant
    }

    /// Exécute les opérations. En cas d'erreur, `course` dit ce qui était en
    /// cours.
    fn derouler(&mut self, depart: &Code, origine: &Depart, course: &mut Course) -> Resultat<Flux> {
        let mut rendue = std::mem::replace(&mut course.rendue, Rendue::Rien);
        let (mut haut, mut i) = (course.haut, course.i);
        let Course {
            active,
            pile,
            boucles,
            gardes,
            ..
        } = course;
        let marge = self.marge();
        // Un tour de cette boucle pour chaque fonction où l'on entre, et pour
        // chacune où l'on revient.
        'fonction: loop {
            let code = code_de(active, depart);
            if let Rendue::Autre(..) = rendue {
                if let Rendue::Autre(vers, valeur) = std::mem::replace(&mut rendue, Rendue::Rien) {
                    self.poser(code, haut, vers, valeur)?;
                }
            }
            let premiere = haut - code.locales;
            macro_rules! place {
                ($rang:expr) => {
                    nombre(self.locales[premiere + usize::from($rang)].as_ref())
                };
            }
            macro_rules! globale {
                ($rang:expr) => {
                    nombre(self.module.globales.borrow().valeurs[usize::from($rang)].as_ref())
                };
            }
            macro_rules! constante {
                ($rang:expr) => {
                    nombre(Some(&code.constantes[usize::from($rang)]))
                };
            }
            // Un calcul fait saute la forme générale, qui le suit.
            macro_rules! calculer {
                ($op:expr, $a:expr, $b:expr, $vers:expr) => {{
                    let (a, b) = ($a, $b);
                    if let Some(valeur) = calcul_nombres($op, a, b) {
                        if self.ranger_nombre(premiere, $vers, valeur) {
                            i += 1;
                        }
                    }
                }};
            }
            macro_rules! sauter {
                ($op:expr, $a:expr, $b:expr, $sinon:expr) => {{
                    let (a, b) = ($a, $b);
                    match comparer_nombres($op, a, b) {
                        Some(true) => i += 1,
                        Some(false) => i = $sinon as usize,
                        None => {}
                    }
                }};
            }
            // Met l'appelant en attente et passe à la fonction `f`. Une place est
            // bornée par `PLACE_MAX`, bien en dessous de `u32`.
            macro_rules! attendre {
                ($f:expr, $entree:expr, $soin:expr, $vers:expr, $e:expr) => {{
                    let cadre = pile.suivant();
                    cadre.i = i as u32;
                    cadre.e = $e;
                    cadre.vers = $vers;
                    cadre.base = $entree.base as u32;
                    cadre.haut = haut as u32;
                    cadre.fin = $entree.fin as u32;
                    cadre.boucles = boucles.len() as u32;
                    cadre.ailleurs = $entree.ailleurs;
                    cadre.soin = $soin;
                    cadre.appelant = active.replace($f);
                    haut = $entree.haut;
                }};
            }
            let endroit = |e: u32| code.endroits[e as usize];
            // Appelle `f`, dont les arguments sont tous en place : par l'étage
            // des calculs si elle ne fait que cela, sinon par cette machine.
            macro_rules! appeler_ici {
                ($f:expr, $corps:expr, $places:expr, $vers:expr, $e:expr) => {{
                    if $corps.nombres.possible() {
                        let places = $places.clone();
                        if let Some(valeur) = self.appel_en_nombres(&$f, $corps, places, marge) {
                            self.poser(code, haut, $vers, valeur)?;
                            continue;
                        }
                    }
                    let entree = self.descendre(&$f, $corps, $places, endroit($e))?;
                    attendre!($f, entree, entree.soin, $vers, $e);
                    i = 0;
                    continue 'fonction;
                }};
            }
            let flux = loop {
                let op = &code.ops[i];
                i += 1;
                match *op {
                    Op::CalculPP { op, a, b, vers } => calculer!(op, place!(a), place!(b), vers),
                    Op::CalculPG { op, a, b, vers } => calculer!(op, place!(a), globale!(b), vers),
                    Op::CalculPE { op, a, b, vers } => {
                        calculer!(op, place!(a), Nombre::Entier(i64::from(b)), vers)
                    }
                    Op::CalculPC { op, a, b, vers } => {
                        calculer!(op, place!(a), constante!(b), vers)
                    }
                    Op::CalculGP { op, a, b, vers } => calculer!(op, globale!(a), place!(b), vers),
                    Op::CalculGG { op, a, b, vers } => {
                        calculer!(op, globale!(a), globale!(b), vers)
                    }
                    Op::CalculGE { op, a, b, vers } => {
                        calculer!(op, globale!(a), Nombre::Entier(i64::from(b)), vers)
                    }
                    Op::CalculGC { op, a, b, vers } => {
                        calculer!(op, globale!(a), constante!(b), vers)
                    }
                    Op::SiPP { op, a, b, sinon } => sauter!(op, place!(a), place!(b), sinon),
                    Op::SiPG { op, a, b, sinon } => sauter!(op, place!(a), globale!(b), sinon),
                    Op::SiPE { op, a, b, sinon } => {
                        sauter!(op, place!(a), Nombre::Entier(i64::from(b)), sinon)
                    }
                    Op::SiPC { op, a, b, sinon } => sauter!(op, place!(a), constante!(b), sinon),
                    Op::SiGP { op, a, b, sinon } => sauter!(op, globale!(a), place!(b), sinon),
                    Op::SiGG { op, a, b, sinon } => sauter!(op, globale!(a), globale!(b), sinon),
                    Op::SiGE { op, a, b, sinon } => {
                        sauter!(op, globale!(a), Nombre::Entier(i64::from(b)), sinon)
                    }
                    Op::SiGC { op, a, b, sinon } => sauter!(op, globale!(a), constante!(b), sinon),
                    Op::Copier { a, vers } => {
                        if let Some(n) = self.entier(haut, a) {
                            self.poser_entier(code, haut, vers, n)?;
                            continue;
                        }
                        let valeur = self.valeur(code, haut, a)?;
                        self.poser(code, haut, vers, valeur)?;
                    }
                    Op::Binaire { op, a, b, vers, e } => {
                        if let (Some(x), Some(y)) = (self.entier(haut, a), self.entier(haut, b)) {
                            if let Some(n) = calcul(op, x, y) {
                                self.poser_entier(code, haut, vers, n)?;
                                continue;
                            }
                        }
                        if let Some((x, y)) = self.decimaux(code, haut, a, b) {
                            if let Some(d) = calcul_decimal(op, x, y) {
                                self.poser(code, haut, vers, Decimal(d))?;
                                continue;
                            }
                        }
                        self.binaire_general(code, haut, op, (a, b, vers, e))?;
                    }
                    Op::EnPlace { op, a, b, vers, e } => {
                        if let (Some(x), Some(y)) = (self.entier(haut, a), self.entier(haut, b)) {
                            if let Some(n) = calcul(op, x, y) {
                                self.poser_entier(code, haut, vers, n)?;
                                continue;
                            }
                        }
                        if let Some((x, y)) = self.decimaux(code, haut, a, b) {
                            if let Some(d) = calcul_decimal(op, x, y) {
                                self.poser(code, haut, vers, Decimal(d))?;
                                continue;
                            }
                        }
                        let a = self.prendre(code, haut, a)?;
                        let b = self.valeur(code, haut, b)?;
                        let valeur = self.binaire_en_place(op, a, b, endroit(e))?;
                        self.poser(code, haut, vers, valeur)?;
                    }
                    Op::Prendre { a, vers } => {
                        if let Some(n) = self.entier(haut, a) {
                            self.poser_entier(code, haut, vers, n)?;
                            continue;
                        }
                        let valeur = self.prendre(code, haut, a)?;
                        self.poser(code, haut, vers, valeur)?;
                    }
                    Op::Unaire { op, a, vers, e } => {
                        let a = self.valeur(code, haut, a)?;
                        let valeur = self.unaire(op, a, endroit(e))?;
                        self.poser(code, haut, vers, valeur)?;
                    }
                    Op::Comparer { op, a, b, vers, e } => {
                        let entiers = (self.entier(haut, a), self.entier(haut, b));
                        if let (Some(x), Some(y)) = entiers {
                            if let Some(vrai) = ordre(op, x, y) {
                                self.poser(code, haut, vers, Booleen(vrai))?;
                                continue;
                            }
                        }
                        if let Some((x, y)) = self.decimaux(code, haut, a, b) {
                            if let Some(vrai) = ordre(op, x, y) {
                                self.poser(code, haut, vers, Booleen(vrai))?;
                                continue;
                            }
                        }
                        let a = self.valeur(code, haut, a)?;
                        let b = self.valeur(code, haut, b)?;
                        let valeur = self.comparer(op, &a, &b, endroit(e))?;
                        self.poser(code, haut, vers, valeur)?;
                    }
                    Op::SiCompare { op, a, b, e, sinon } => {
                        let entiers = (self.entier(haut, a), self.entier(haut, b));
                        if let (Some(x), Some(y)) = entiers {
                            if let Some(vrai) = ordre(op, x, y) {
                                if !vrai {
                                    i = sinon as usize;
                                }
                                continue;
                            }
                        }
                        if let Some((x, y)) = self.decimaux(code, haut, a, b) {
                            if let Some(vrai) = ordre(op, x, y) {
                                if !vrai {
                                    i = sinon as usize;
                                }
                                continue;
                            }
                        }
                        let a = self.valeur(code, haut, a)?;
                        let b = self.valeur(code, haut, b)?;
                        let valeur = self.comparer(op, &a, &b, endroit(e))?;
                        if !self.est_vraie(&valeur, endroit(e + 1))? {
                            i = sinon as usize;
                        }
                    }
                    Op::SiVrai { a, e, sinon } => {
                        let valeur = self.valeur(code, haut, a)?;
                        if !self.est_vraie(&valeur, endroit(e))? {
                            i = sinon as usize;
                        }
                    }
                    Op::Garder {
                        a,
                        attendu,
                        e,
                        cible,
                    } => {
                        let place = haut + usize::from(a);
                        let vraie = match self.locales[place].as_ref().and_then(Valeur::est_vrai) {
                            Some(vraie) => vraie,
                            None => {
                                let valeur = self.locales[place].clone().unwrap_or(Rien);
                                self.vrai(&valeur, endroit(e))?
                            }
                        };
                        if vraie == attendu {
                            i = cible as usize;
                        }
                    }
                    Op::Aller(cible) => i = cible as usize,
                    Op::Tour(e) => self.un_tour(code, e)?,
                    Op::ElementDouble { objet, a, b, vers } => {
                        if let Some(valeur) = self.element_double(premiere, objet, a, b) {
                            i += 2;
                            match valeur {
                                Entier(n) => self.poser_entier(code, haut, vers, n)?,
                                valeur => self.poser(code, haut, vers, valeur)?,
                            }
                        }
                    }
                    Op::Element {
                        objet,
                        rang,
                        vers,
                        e,
                    } => {
                        if let Some(valeur) = self.element_court(code, haut, objet, rang) {
                            self.liberer(haut, objet);
                            self.liberer(haut, rang);
                            self.poser(code, haut, vers, valeur)?;
                            continue;
                        }
                        let objet = self.valeur(code, haut, objet)?;
                        let rang = self.valeur(code, haut, rang)?;
                        let valeur = self.element(&objet, &rang, endroit(e))?;
                        self.poser(code, haut, vers, valeur)?;
                    }
                    Op::ChangerElement {
                        valeur,
                        objet,
                        rang,
                        e,
                    } => {
                        if self.changer_court(code, haut, valeur, objet, rang) {
                            continue;
                        }
                        let valeur = self.valeur(code, haut, valeur)?;
                        let objet = self.valeur(code, haut, objet)?;
                        let rang = self.valeur(code, haut, rang)?;
                        self.changer_element(&objet, &rang, valeur, endroit(e))?;
                    }
                    Op::PrendreElement { place, e } => {
                        let (objet, rang) = (Lieu::Temporaire(place), Lieu::Temporaire(place + 1));
                        let avant = match self.element_court(code, haut, objet, rang) {
                            Some(avant) => avant,
                            None => {
                                let place = haut + usize::from(place);
                                let objet = self.locales[place].clone().unwrap_or(Rien);
                                let rang = self.locales[place + 1].clone().unwrap_or(Rien);
                                self.element(&objet, &rang, endroit(e))?
                            }
                        };
                        self.poser(code, haut, Lieu::Temporaire(place + 2), avant)?;
                    }
                    Op::ModifierElement { op, place, b, e } => {
                        let droite = self.valeur(code, haut, b)?;
                        let mut prendre = |rang| self.valeur(code, haut, Lieu::Temporaire(rang));
                        let (objet, rang) = (prendre(place)?, prendre(place + 1)?);
                        let avant = prendre(place + 2)?;
                        let endroits = (endroit(e), endroit(e + 1));
                        self.modifier_element((&objet, &rang), op, (avant, droite), endroits)?;
                    }
                    Op::ChangerAttribut {
                        valeur,
                        objet,
                        nom,
                        e,
                    } => {
                        let (nom, _, piste) = &code.noms[usize::from(nom)];
                        let valeur = self.valeur(code, haut, valeur)?;
                        let objet = self.valeur(code, haut, objet)?;
                        if let Err(valeur) = self.changer_attribut_court(&objet, nom, valeur, piste)
                        {
                            self.changer_attribut(&objet, nom, Some(valeur), endroit(e))?;
                        }
                    }
                    Op::PrendreAttribut { place, nom, e } => {
                        let objet = self.locales[haut + usize::from(place)].clone();
                        let nom = &code.noms[usize::from(nom)].0;
                        let avant = self.attribut(&objet.unwrap_or(Rien), nom, endroit(e))?;
                        self.poser(code, haut, Lieu::Temporaire(place + 1), avant)?;
                    }
                    Op::ModifierAttribut {
                        op,
                        place,
                        b,
                        nom,
                        e,
                    } => {
                        let nom = &code.noms[usize::from(nom)].0;
                        let droite = self.valeur(code, haut, b)?;
                        let objet = self.valeur(code, haut, Lieu::Temporaire(place))?;
                        let avant = self.valeur(code, haut, Lieu::Temporaire(place + 1))?;
                        let endroits = (endroit(e), endroit(e + 1));
                        self.modifier_attribut((&objet, nom), op, (avant, droite), endroits)?;
                    }
                    Op::Attribut {
                        objet,
                        nom,
                        vers,
                        e,
                    } => {
                        let (nom, _, piste) = &code.noms[usize::from(nom)];
                        // Un attribut ordinaire, dans une classe sans règles.
                        let connue = self.regarder(code, haut, objet, |objet| match objet {
                            Valeur::Objet(o)
                                if o.classe.modele.is_none() && o.ailleurs.get().is_none() =>
                            {
                                o.attributs.borrow().obtenir_a(nom, piste).cloned()
                            }
                            _ => None,
                        });
                        if let Some(valeur) = connue {
                            self.liberer(haut, objet);
                            self.poser(code, haut, vers, valeur)?;
                            continue;
                        }
                        let objet = self.valeur(code, haut, objet)?;
                        let valeur = self.attribut(&objet, nom, endroit(e))?;
                        self.poser(code, haut, vers, valeur)?;
                    }
                    Op::Preparer {
                        f,
                        place,
                        nombre,
                        e,
                    } => {
                        let connue = self.regarder(code, haut, f, |f| match f {
                            Valeur::Fonction(f) => Some(f.clone()),
                            _ => None,
                        });
                        let f = match connue {
                            Some(f) => {
                                let d = &f.definition;
                                let nombre = usize::from(nombre);
                                if d.simple
                                    && d.sorte == Sorte::Fonction
                                    && d.parametres.len() != nombre
                                {
                                    return Err(trop_ou_trop_peu(&f, nombre, endroit(e)));
                                }
                                Valeur::Fonction(f)
                            }
                            None => self.valeur(code, haut, f)?,
                        };
                        self.locales[haut + usize::from(place)] = Some(f);
                    }
                    Op::Appeler {
                        place,
                        nombre,
                        vers,
                        e,
                    } => {
                        let place = haut + usize::from(place);
                        let fin = place + 1 + usize::from(nombre);
                        let f = self.locales[place].take().unwrap_or(Rien);
                        let valeur = match f {
                            Valeur::Fonction(f) if f.definition.sorte == Sorte::Fonction => {
                                let places = place + 1..fin;
                                let simple = f.definition.simple;
                                if let Some(corps) = Self::admettre(&f, marge) {
                                    let places = match simple {
                                        true => Some(places.clone()),
                                        false => self.completer(&f, places.clone(), &[]),
                                    };
                                    if let Some(places) = places {
                                        appeler_ici!(f, corps, places, vers, e);
                                    }
                                }
                                if !simple {
                                    let positions = self.arguments_places(places);
                                    let f = Valeur::Fonction(f);
                                    let valeur = self.appeler(&f, positions, endroit(e))?;
                                    self.poser(code, haut, vers, valeur)?;
                                    continue;
                                }
                                // Les arguments passent là où la fonction lira ses
                                // paramètres.
                                let base = self.locales.len();
                                for rang in places {
                                    let argument = self.locales[rang].take();
                                    self.locales.push(argument);
                                }
                                self.executer_fonction(&f, base, endroit(e))?
                            }
                            Valeur::Classe(c) => {
                                if let Some(f) = Self::createur(&c, usize::from(nombre)) {
                                    if let Some(corps) = Self::admettre(&f, marge) {
                                        let endroit = endroit(e);
                                        let attributs =
                                            Table(Vec::with_capacity(c.taille.get().min(32)));
                                        let objet = self.monde.objet(&c, attributs);
                                        self.locales[place] = Some(objet.clone());
                                        let entree = self.descendre(&f, corps, place..fin, endroit);
                                        let entree = entree.map_err(|mut erreur| {
                                            erreur.nommer_l_appel("__init__", &c.nom);
                                            erreur
                                        })?;
                                        let mut soin = match entree.soin {
                                            Some(soin) => soin,
                                            None => self.soins.pop().unwrap_or_default(),
                                        };
                                        soin.cree = Some(objet);
                                        attendre!(f, entree, Some(soin), vers, e);
                                        i = 0;
                                        continue 'fonction;
                                    }
                                }
                                let positions = self.arguments_places(place + 1..fin);
                                self.appeler(&Valeur::Classe(c), positions, endroit(e))?
                            }
                            f => 'natif: {
                                if let (Valeur::Interne(f), 1) = (&f, nombre) {
                                    if let Some(resultat) =
                                        self.interne_court(*f, place + 1, endroit(e))
                                    {
                                        break 'natif resultat?;
                                    }
                                }
                                let positions = self.arguments_places(place + 1..fin);
                                self.appeler(&f, positions, endroit(e))?
                            }
                        };
                        self.poser(code, haut, vers, valeur)?;
                    }
                    Op::AppelerNomme {
                        place,
                        nombre,
                        noms,
                        vers,
                        e,
                    } => {
                        let place = haut + usize::from(place);
                        let places = place + 1..place + 1 + usize::from(nombre);
                        let noms = &code.etiquettes[usize::from(noms)];
                        let f = self.locales[place].take().unwrap_or(Rien);
                        let f = match f {
                            Valeur::Fonction(f) if f.definition.sorte == Sorte::Fonction => {
                                if let Some(corps) = Self::admettre(&f, marge) {
                                    if let Some(places) = self.completer(&f, places.clone(), noms) {
                                        appeler_ici!(f, corps, places, vers, e);
                                    }
                                }
                                Valeur::Fonction(f)
                            }
                            f => f,
                        };
                        let mut donnees = self.arguments_places(places);
                        let premiers = donnees.positions.len() - noms.len();
                        let nommees = donnees.positions.split_off(premiers);
                        donnees.nommes = noms.iter().cloned().zip(nommees).collect();
                        let valeur = self.appeler(&f, donnees, endroit(e))?;
                        self.poser(code, haut, vers, valeur)?;
                    }
                    Op::AppelerMethode {
                        place,
                        nombre,
                        nom,
                        vers,
                        e,
                    } => {
                        let place = haut + usize::from(place);
                        let (nom, methode, piste) = &code.noms[usize::from(nom)];
                        let fin = place + 1 + usize::from(nombre);
                        let trouvee = match (&self.locales[place], *methode) {
                            (Some(objet @ Valeur::Objet(_)), _) => {
                                self.fonction_simple(objet, nom, Some(piste), endroit(e))?
                            }
                            (_, Some(m)) => {
                                if let Some(v) = self.methode_courte(place..fin, m, endroit(e)) {
                                    self.poser(code, haut, vers, v?)?;
                                    continue;
                                }
                                None
                            }
                            _ => None,
                        };
                        if let Some(f) = trouvee {
                            let admise = Self::admettre(&f, marge);
                            if let Some(corps) =
                                admise.filter(|_| f.definition.parametres.len() == fin - place)
                            {
                                let endroit = endroit(e);
                                let entree = self.descendre(&f, corps, place..fin, endroit)?;
                                attendre!(f, entree, entree.soin, vers, e);
                                i = 0;
                                continue 'fonction;
                            }
                        }
                        let valeur = self.methode_placee(place..fin, nom, *methode, endroit(e))?;
                        self.poser(code, haut, vers, valeur)?;
                    }
                    Op::Assembler {
                        place,
                        nombre,
                        tuple,
                        vers,
                    } => {
                        let place = haut + usize::from(place);
                        let mut valeurs = Vec::with_capacity(usize::from(nombre));
                        valeurs.extend(
                            self.locales[place..place + usize::from(nombre)]
                                .iter_mut()
                                .filter_map(Option::take),
                        );
                        let valeur = if tuple {
                            Valeur::tuple(valeurs)
                        } else {
                            Valeur::liste(valeurs)
                        };
                        self.poser(code, haut, vers, valeur)?;
                    }
                    Op::Fiche { cles, place, vers } => {
                        let cles = &code.fiches[usize::from(cles)];
                        let place = haut + usize::from(place);
                        let valeurs = &mut self.locales[place..place + cles.len()];
                        let valeurs = valeurs.iter_mut().map(|v| v.take().unwrap_or(Rien));
                        let valeur = Valeur::dictionnaire(Dico::fiche(cles, valeurs));
                        self.poser(code, haut, vers, valeur)?;
                    }
                    Op::TexteDebut(place) => {
                        let debut = Entier(self.tampon.len() as i64);
                        self.locales[haut + usize::from(place)] = Some(debut);
                    }
                    Op::TexteFixe { morceau, debut, e } => {
                        self.tampon.push_str(&code.morceaux[usize::from(morceau)]);
                        self.verifier_texte(self.debut_du_texte(haut, debut), endroit(e))?;
                    }
                    Op::TexteValeur {
                        a,
                        format,
                        debut,
                        e,
                    } => {
                        self.ecrire_morceau(code, haut, (a, format), endroit(e))?;
                        self.verifier_texte(self.debut_du_texte(haut, debut), endroit(e + 1))?;
                    }
                    Op::TexteFin { debut, vers } => {
                        let texte = self.finir_texte(self.debut_du_texte(haut, debut));
                        self.poser(code, haut, vers, texte)?;
                    }
                    Op::Essayer {
                        instruction,
                        fermer,
                        fin,
                        arreter,
                        continuer,
                    } => {
                        self.compter_essai(true);
                        gardes.push(Garde {
                            instruction,
                            fermer,
                            fin,
                            arreter,
                            continuer,
                            pile: pile.len(),
                            boucles: boucles.len(),
                            haut,
                            tampon: self.tampon.len(),
                        });
                    }
                    Op::Fermer(nombre) => self.fermer(gardes, nombre),
                    Op::Paires {
                        place,
                        nombre,
                        e,
                        suite,
                    } => {
                        // Sans marge, un relevé attend de voir chaque appel.
                        if marge > 0 {
                            let place = haut + usize::from(place);
                            let paires =
                                self.lire_paires(place, usize::from(nombre), endroit(e))?;
                            if let Some(paires) = paires {
                                boucles.push(Etape::Paires(paires));
                                i = suite as usize;
                            }
                        }
                    }
                    Op::Parcourir { a, e } => {
                        let valeur = self.valeur(code, haut, a)?;
                        boucles.push(match self.parcours(valeur, "pour", endroit(e))? {
                            Parcours::Intervalle(i, _, reste) => {
                                Etape::Entiers(i.debut, i.pas, reste)
                            }
                            autre => Etape::Autre(autre),
                        });
                    }
                    Op::Suivant { vers, e, fin } => {
                        let element = match boucles.last_mut() {
                            Some(Etape::Entiers(n, pas, reste)) if *reste > 0 => {
                                let element = *n;
                                *n = n.wrapping_add(*pas);
                                *reste -= 1;
                                self.un_tour(code, e + 1)?;
                                self.poser_entier(code, haut, vers, element)?;
                                continue;
                            }
                            Some(Etape::Paires(paires)) => match paires.suivante() {
                                Some(ligne) => {
                                    let largeur = paires.largeur();
                                    self.un_tour(code, e + 1)?;
                                    if let Some(lieux) = reparties(code, i, vers, largeur) {
                                        for (lieu, valeur) in lieux.iter().zip(ligne) {
                                            let valeur = valeur.unwrap_or(Rien);
                                            self.poser(code, haut, *lieu, valeur)?;
                                        }
                                        i += 1;
                                    } else {
                                        let ligne = ligne.into_iter().flatten().collect();
                                        self.poser(code, haut, vers, Valeur::tuple(ligne))?;
                                    }
                                    continue;
                                }
                                None => None,
                            },
                            Some(Etape::Autre(parcours)) => parcours.suivant(endroit(e))?,
                            _ => None,
                        };
                        let Some(element) = element else {
                            boucles.pop();
                            i = fin as usize;
                            continue;
                        };
                        self.un_tour(code, e + 1)?;
                        self.poser(code, haut, vers, element)?;
                    }
                    Op::Quitter => drop(boucles.pop()),
                    Op::Recolter { a, e } => {
                        let valeur = self.valeur(code, haut, a)?;
                        self.recolter_valeur(valeur, endroit(e))?;
                    }
                    Op::Affecter { cible, a, e } => {
                        let mut valeur = self.valeur(code, haut, a)?;
                        if let Some(lieux) = &code.repartitions[usize::from(cible)] {
                            if self.repartir_court(code, haut, lieux, &mut valeur)? {
                                continue;
                            }
                        }
                        self.affecter(&code.cibles[usize::from(cible)], valeur, endroit(e))?;
                    }
                    Op::Retourner(a) => {
                        if let Some(n) = self.entier(haut, a) {
                            if !gardes.is_empty() {
                                self.fermer_fonction(gardes, pile.len());
                            }
                            let Some(cadre) = pile.dernier() else {
                                active.take();
                                return Ok(Flux::Retour(Entier(n)));
                            };
                            if cadre.soin.is_some() {
                                break Flux::Retour(Entier(n));
                            }
                            let vers = cadre.vers;
                            i = cadre.i as usize;
                            let fin = std::mem::replace(&mut haut, cadre.haut as usize);
                            if boucles.len() > cadre.boucles as usize {
                                boucles.truncate(cadre.boucles as usize);
                            }
                            let appelant = self.rendre_la_main(cadre, code.place, fin, origine);
                            pile.oublier();
                            *active = appelant;
                            self.poser_entier(code_de(active, depart), haut, vers, n)?;
                            continue 'fonction;
                        }
                        break Flux::Retour(self.valeur(code, haut, a)?);
                    }
                    Op::Evaluer { noeud, vers } => {
                        let valeur = self.evaluer(&code.noeuds[usize::from(noeud)])?;
                        self.poser(code, haut, vers, valeur)?;
                    }
                    Op::Executer {
                        instruction,
                        fermer,
                        arreter,
                        continuer,
                    } => match self.instruction(&code.instructions[usize::from(instruction)])? {
                        Flux::Suite => {}
                        Flux::Arreter => {
                            self.fermer(gardes, fermer);
                            i = arreter as usize;
                        }
                        Flux::Continuer => {
                            self.fermer(gardes, fermer);
                            i = continuer as usize;
                        }
                        retour => break retour,
                    },
                    Op::Fin => break Flux::Suite,
                }
            };
            self.fermer_fonction(gardes, pile.len());
            let (Some(mut cadre), Some(finie)) = (pile.pop(), active.take()) else {
                return Ok(flux);
            };
            let valeur = match flux {
                Flux::Retour(valeur) => valeur,
                _ => Rien,
            };
            rendue = cadre.rendre(valeur);
            i = cadre.i as usize;
            let fin = std::mem::replace(&mut haut, cadre.haut as usize);
            boucles.truncate(cadre.boucles as usize);
            *active = self.revenir(&finie, cadre, fin, origine);
        }
    }

    /// Comme [`Evaluateur::tour`], sans chercher l'endroit quand il ne sert pas.
    #[inline(always)]
    fn un_tour(&mut self, code: &Code, e: u32) -> Resultat<()> {
        let reste = self.monde.tours.get();
        if reste & 1023 == 0 {
            return self.tour(code.endroits[e as usize]);
        }
        self.monde.tours.set(reste - 1);
        Ok(())
    }
}
