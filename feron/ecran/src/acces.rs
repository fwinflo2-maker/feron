//! Pont vers les lecteurs d'écran, par UI Automation de Windows.
//!
//! Une aide technique demande à la fenêtre un arbre d'éléments. Chacun est un
//! petit objet COM qui ne garde qu'un numéro : il lit le moteur à chaque
//! question, et répond « cet élément n'existe plus » quand la vue a changé.
//! Les gestes demandés rejoignent la file de la souris et du clavier : le
//! programme ne voit pas la différence.
//!
//! Les questions arrivent sur le fil de la fenêtre, pendant qu'elle attend.
//! Les fonctions du système se cherchent à l'exécution : sans elles, la
//! fenêtre marche comme avant.

use crate::arbre::Genre;
use crate::moteur::{Entree, Moteur, ParId, Valeur};
use crate::windows::{avec, demander, large, GetProcAddress, LoadLibraryW, H};
use std::cell::Cell;
use std::ffi::c_void;
use std::sync::OnceLock;

type P = *mut c_void;
type R = i32;

const OK: R = 0;
const SANS_INTERFACE: R = 0x8000_4002_u32 as i32;
const REFUS: R = 0x8000_4005_u32 as i32;
const DISPARU: R = 0x8004_0201_u32 as i32;

#[repr(C)]
#[derive(Clone, Copy, PartialEq)]
struct Guid(u32, u16, u16, [u8; 8]);

const INCONNU: Guid = Guid(0, 0, 0, [0xC0, 0, 0, 0, 0, 0, 0, 0x46]);
/// Dans l'ordre des tables de [`Fournisseur`].
const INTERFACES: [Guid; 7] = [
    // IRawElementProviderSimple, Fragment, FragmentRoot
    Guid(
        0xd6dd68d1,
        0x86fd,
        0x4332,
        [0x86, 0x66, 0x9a, 0xbe, 0xde, 0xa2, 0xd2, 0x4c],
    ),
    Guid(
        0xf7063da8,
        0x8359,
        0x439c,
        [0x92, 0x97, 0xbb, 0xc5, 0x29, 0x9a, 0x7d, 0x87],
    ),
    Guid(
        0x620ce2a5,
        0xab8f,
        0x40a9,
        [0x86, 0xcb, 0xde, 0x3c, 0x75, 0x59, 0x9b, 0x58],
    ),
    // IInvokeProvider, IToggleProvider, IValueProvider, IRangeValueProvider
    Guid(
        0x54fcb24b,
        0xe18e,
        0x47a2,
        [0xb4, 0xd3, 0xec, 0xcb, 0xe7, 0x75, 0x99, 0xa2],
    ),
    Guid(
        0x56d00bd0,
        0xc4f4,
        0x433c,
        [0xa8, 0x36, 0x1a, 0x52, 0xa5, 0x7e, 0x08, 0x92],
    ),
    Guid(
        0xc7935180,
        0x6fb3,
        0x4201,
        [0xb1, 0x74, 0x7d, 0xf7, 0x3a, 0xdb, 0xf6, 0x4a],
    ),
    Guid(
        0x36dc7aef,
        0x33e6,
        0x4691,
        [0xaf, 0xe1, 0x2b, 0xe7, 0x27, 0x4b, 0x3d, 0x33],
    ),
];
const RACINE: usize = 2;
const APPUYER: usize = 3;
const COCHER: usize = 4;
const VALEUR: usize = 5;
const PLAGE: usize = 6;

/// Valeur que COM échange ; 24 octets sur un système à 64 bits.
#[repr(C)]
struct Variant {
    genre: u16,
    reserve: [u16; 3],
    donnee: u64,
    reste: usize,
}

impl Variant {
    fn rien() -> Self {
        Self {
            genre: 0,
            reserve: [0; 3],
            donnee: 0,
            reste: 0,
        }
    }
    fn entier(n: i32) -> Self {
        Self {
            genre: 3,
            donnee: u64::from(n as u32),
            ..Self::rien()
        }
    }
    fn oui(b: bool) -> Self {
        Self {
            genre: 11,
            donnee: if b { 0xFFFF } else { 0 },
            ..Self::rien()
        }
    }
    fn texte(t: &str) -> Self {
        Self {
            genre: 8,
            donnee: chaine(t) as u64,
            ..Self::rien()
        }
    }
}

#[repr(C)]
#[derive(Default)]
struct Place {
    gauche: f64,
    haut: f64,
    largeur: f64,
    hauteur: f64,
}

/// Déclare les fonctions du système et la façon de les trouver : une seule liste,
/// donc une seule forme pour chacune.
macro_rules! fonctions {
    ($($champ:ident = $dll:literal, $nom:literal: fn($($p:ty),*) $(-> $r:ty)?;)*) => {
        /// Fonctions du système, absentes d'une version trop ancienne.
        struct Systeme {
            $($champ: unsafe extern "system" fn($($p),*) $(-> $r)?,)*
        }

        impl Systeme {
            fn trouver() -> Option<Self> {
                // SAFETY : chaque fonction a la forme que Windows documente, et la
                // bibliothèque reste chargée jusqu'à la fin du programme.
                unsafe {
                    Some(Systeme {
                        $($champ: {
                            type Forme = unsafe extern "system" fn($($p),*) $(-> $r)?;
                            let f = GetProcAddress(
                                LoadLibraryW(large($dll).as_ptr()),
                                $nom.as_ptr().cast(),
                            );
                            if f.is_null() {
                                return None;
                            }
                            std::mem::transmute::<*const c_void, Forme>(f)
                        },)*
                    })
                }
            }
        }
    };
}

fonctions! {
    repondre = "UIAutomationCore.dll", c"UiaReturnRawElementProvider": fn(H, usize, isize, P) -> isize;
    hote = "UIAutomationCore.dll", c"UiaHostProviderFromHwnd": fn(H, *mut P) -> R;
    evenement = "UIAutomationCore.dll", c"UiaRaiseAutomationEvent": fn(P, i32) -> R;
    change = "UIAutomationCore.dll", c"UiaRaiseAutomationPropertyChangedEvent": fn(P, i32, Variant, Variant) -> R;
    structure = "UIAutomationCore.dll", c"UiaRaiseStructureChangedEvent": fn(P, i32, *const i32, i32) -> R;
    ecoute = "UIAutomationCore.dll", c"UiaClientsAreListening": fn() -> i32;
    chaine = "oleaut32.dll", c"SysAllocStringLen": fn(*const u16, u32) -> P;
    effacer = "oleaut32.dll", c"SysFreeString": fn(P);
    tableau = "oleaut32.dll", c"SafeArrayCreateVector": fn(u16, i32, u32) -> P;
    poser = "oleaut32.dll", c"SafeArrayPutElement": fn(P, *const i32, *const c_void) -> R;
    ecran = "user32.dll", c"ClientToScreen": fn(H, *mut [i32; 2]) -> i32;
}

/// Prépare COM pour ce fil et trouve les fonctions. Rien si le fil sert déjà
/// COM autrement : les questions arriveraient hors du fil de la fenêtre.
fn systeme() -> Option<&'static Systeme> {
    static SYSTEME: OnceLock<Option<Systeme>> = OnceLock::new();
    thread_local! {
        static PRET: Cell<Option<bool>> = const { Cell::new(None) };
    }
    let trouve = SYSTEME.get_or_init(Systeme::trouver).as_ref()?;
    let pret = PRET.with(|p| {
        p.get().unwrap_or_else(|| {
            type Ouvrir = unsafe extern "system" fn(P, u32) -> R;
            // SAFETY : forme documentée ; un second appel sur le même fil est
            // permis.
            let pret = unsafe {
                let f = GetProcAddress(
                    LoadLibraryW(large("ole32.dll").as_ptr()),
                    c"CoInitializeEx".as_ptr().cast(),
                );
                !f.is_null()
                    && std::mem::transmute::<*const c_void, Ouvrir>(f)(std::ptr::null_mut(), 2) >= 0
            };
            p.set(Some(pret));
            pret
        })
    });
    pret.then_some(trouve)
}

fn chaine(t: &str) -> P {
    let codes: Vec<u16> = t.encode_utf16().collect();
    // SAFETY : la longueur est celle des codes ; COM libère la chaîne.
    systeme().map_or(std::ptr::null_mut(), |s| unsafe {
        (s.chaine)(codes.as_ptr(), codes.len() as u32)
    })
}

#[repr(C)]
struct Base {
    demander: unsafe extern "system" fn(P, *const Guid, *mut P) -> R,
    retenir: unsafe extern "system" fn(P) -> u32,
    rendre: unsafe extern "system" fn(P) -> u32,
}

#[repr(C)]
struct Simple {
    base: Base,
    options: unsafe extern "system" fn(P, *mut i32) -> R,
    motif: unsafe extern "system" fn(P, i32, *mut P) -> R,
    propriete: unsafe extern "system" fn(P, i32, *mut Variant) -> R,
    hote: unsafe extern "system" fn(P, *mut P) -> R,
}

#[repr(C)]
struct Fragment {
    base: Base,
    aller: unsafe extern "system" fn(P, i32, *mut P) -> R,
    identite: unsafe extern "system" fn(P, *mut P) -> R,
    place: unsafe extern "system" fn(P, *mut Place) -> R,
    autres_racines: unsafe extern "system" fn(P, *mut P) -> R,
    viser: unsafe extern "system" fn(P) -> R,
    racine: unsafe extern "system" fn(P, *mut P) -> R,
}

#[repr(C)]
struct Racine {
    base: Base,
    sous: unsafe extern "system" fn(P, f64, f64, *mut P) -> R,
    vise: unsafe extern "system" fn(P, *mut P) -> R,
}

#[repr(C)]
struct Appuyer {
    base: Base,
    appuyer: unsafe extern "system" fn(P) -> R,
}

#[repr(C)]
struct Cocher {
    base: Base,
    cocher: unsafe extern "system" fn(P) -> R,
    etat: unsafe extern "system" fn(P, *mut i32) -> R,
}

#[repr(C)]
struct TableValeur {
    base: Base,
    fixer: unsafe extern "system" fn(P, *const u16) -> R,
    valeur: unsafe extern "system" fn(P, *mut P) -> R,
    fixe: unsafe extern "system" fn(P, *mut i32) -> R,
}

#[repr(C)]
struct Plage {
    base: Base,
    fixer: unsafe extern "system" fn(P, f64) -> R,
    valeur: unsafe extern "system" fn(P, *mut f64) -> R,
    fixe: unsafe extern "system" fn(P, *mut i32) -> R,
    maximum: unsafe extern "system" fn(P, *mut f64) -> R,
    minimum: unsafe extern "system" fn(P, *mut f64) -> R,
    grand_pas: unsafe extern "system" fn(P, *mut f64) -> R,
    petit_pas: unsafe extern "system" fn(P, *mut f64) -> R,
}

/// Un élément vu par une aide technique. Chaque interface est l'adresse d'une
/// des tables ; le rang de la table ramène au début de l'objet.
#[repr(C)]
struct Fournisseur {
    tables: [*const c_void; 7],
    comptes: Cell<u32>,
    fenetre: H,
    /// Numéro de l'élément ; rien pour la fenêtre.
    id: Option<u64>,
}

/// Objet auquel appartient l'interface de rang `K`.
///
/// # Safety
/// `p` vient de [`interface`] avec le même rang.
unsafe fn objet<'a, const K: usize>(p: P) -> &'a Fournisseur {
    &*p.cast::<*const c_void>().sub(K).cast::<Fournisseur>()
}

/// Adresse d'une interface, comptée comme une référence de plus.
fn interface(f: &Fournisseur, rang: usize) -> P {
    f.comptes.set(f.comptes.get() + 1);
    (&raw const f.tables[rang]).cast_mut().cast()
}

/// Un objet neuf, donné par son interface `rang` avec une seule référence.
fn creer(fenetre: H, id: Option<u64>, rang: usize) -> P {
    let f = Box::leak(Box::new(Fournisseur {
        tables: [
            (&raw const SIMPLE).cast(),
            (&raw const FRAGMENT).cast(),
            (&raw const TABLE_RACINE).cast(),
            (&raw const TABLE_APPUYER).cast(),
            (&raw const TABLE_COCHER).cast(),
            (&raw const TABLE_VALEUR).cast(),
            (&raw const TABLE_PLAGE).cast(),
        ],
        comptes: Cell::new(0),
        fenetre,
        id,
    }));
    interface(f, rang)
}

fn liberer(p: P) {
    // SAFETY : `p` est une interface d'un objet créé ici, encore compté.
    unsafe {
        let base = &**p.cast::<*const Base>();
        (base.rendre)(p);
    }
}

/// Vrai si l'élément répond à cette interface.
fn permet(f: &Fournisseur, rang: usize) -> bool {
    match (rang, f.id) {
        (0 | 1, _) => true,
        (RACINE, id) => id.is_none(),
        (_, None) => false,
        _ => lire(f, |m, i| {
            let n = &m.elements[i].noeud;
            match rang {
                APPUYER => m.role(i) == Some("bouton"),
                COCHER => n.genre == Genre::Case,
                VALEUR => matches!(n.genre, Genre::Champ | Genre::Editeur),
                PLAGE => matches!(n.genre, Genre::Curseur | Genre::Progression),
                _ => false,
            }
        })
        .unwrap_or(false),
    }
}

unsafe extern "system" fn demander_interface<const K: usize>(
    p: P,
    voulue: *const Guid,
    sortie: *mut P,
) -> R {
    let f = objet::<K>(p);
    let rang = match *voulue {
        INCONNU => Some(0),
        g => INTERFACES.iter().position(|i| *i == g),
    };
    match rang.filter(|r| permet(f, *r)) {
        Some(rang) => {
            *sortie = interface(f, rang);
            OK
        }
        None => {
            *sortie = std::ptr::null_mut();
            SANS_INTERFACE
        }
    }
}

unsafe extern "system" fn retenir<const K: usize>(p: P) -> u32 {
    let f = objet::<K>(p);
    f.comptes.set(f.comptes.get() + 1);
    f.comptes.get()
}

unsafe extern "system" fn rendre<const K: usize>(p: P) -> u32 {
    let f = objet::<K>(p);
    let reste = f.comptes.get() - 1;
    f.comptes.set(reste);
    if reste == 0 {
        drop(Box::from_raw(std::ptr::from_ref(f).cast_mut()));
    }
    reste
}

const fn base<const K: usize>() -> Base {
    Base {
        demander: demander_interface::<K>,
        retenir: retenir::<K>,
        rendre: rendre::<K>,
    }
}

/// Lit le moteur à l'endroit de l'élément, s'il existe encore.
fn lire<T>(f: &Fournisseur, agir: impl FnOnce(&Moteur, usize) -> T) -> Option<T> {
    avec(f.fenetre, |m| {
        let i = m.rang(f.id?)?;
        Some(agir(m, i))
    })
    .ok()
    .flatten()
}

/// Range une réponse, ou dit que l'élément a disparu.
unsafe fn repondre<T>(sortie: *mut T, valeur: Option<T>) -> R {
    match valeur {
        Some(v) => {
            sortie.write(v);
            OK
        }
        None => DISPARU,
    }
}

// --- Description ------------------------------------------------------------

static SIMPLE: Simple = Simple {
    base: base::<0>(),
    options,
    motif,
    propriete,
    hote,
};

unsafe extern "system" fn options(_: P, sortie: *mut i32) -> R {
    // Fournisseur de ce programme, interrogé sur le fil de sa fenêtre.
    sortie.write(0x1 | 0x20);
    OK
}

unsafe extern "system" fn motif(p: P, motif: i32, sortie: *mut P) -> R {
    let f = objet::<0>(p);
    let rang = match motif {
        10000 => APPUYER,
        10002 => VALEUR,
        10003 => PLAGE,
        10015 => COCHER,
        _ => 0,
    };
    sortie.write(match rang > 0 && permet(f, rang) {
        true => interface(f, rang),
        false => std::ptr::null_mut(),
    });
    OK
}

unsafe extern "system" fn propriete(p: P, quoi: i32, sortie: *mut Variant) -> R {
    let f = objet::<0>(p);
    if f.id.is_none() {
        // Windows décrit la fenêtre elle-même.
        sortie.write(match quoi {
            30024 => Variant::texte("Feron UI"),
            _ => Variant::rien(),
        });
        return OK;
    }
    repondre(sortie, lire(f, |m, i| decrire(m, i, quoi)))
}

fn decrire(m: &Moteur, i: usize, quoi: i32) -> Variant {
    let e = &m.elements[i];
    let role = m.role(i).unwrap_or("groupe");
    match quoi {
        // Genre de contrôle.
        30003 => Variant::entier(match role {
            "bouton" => 50000,
            "case à cocher" => 50002,
            "champ de texte" => 50004,
            "graphique" => 50006,
            "progression" => 50012,
            "curseur" => 50015,
            "titre" | "texte" => 50020,
            "dialogue" => 50032,
            _ => 50026,
        }),
        30004 if role == "graphique" => Variant::texte(role),
        30005 => Variant::texte(&m.nom(i)),
        30008 => Variant::oui(m.focus == Some(e.id)),
        30009 => Variant::oui(m.actionnable(i)),
        30010 => Variant::oui(!e.noeud.desactive),
        30011 => Variant::texte(e.noeud.cle.as_deref().unwrap_or("")),
        30013 if role == "graphique" => Variant::texte(&m.details(i)),
        30016 | 30017 => Variant::oui(true),
        30019 => Variant::oui(e.noeud.secret),
        30022 => Variant::oui(e.montre.commun(&e.coupe_montree).vide()),
        30024 => Variant::texte("Feron UI"),
        // Annonce polie d'un texte qui change.
        30135 if e.noeud.annoncer => Variant::entier(1),
        30173 if role == "titre" => Variant::entier(80051),
        30174 => Variant::oui(role == "dialogue"),
        _ => Variant::rien(),
    }
}

unsafe extern "system" fn hote(p: P, sortie: *mut P) -> R {
    let f = objet::<0>(p);
    sortie.write(std::ptr::null_mut());
    match (f.id, systeme()) {
        (None, Some(s)) => (s.hote)(f.fenetre, sortie),
        _ => OK,
    }
}

// --- Parcours ---------------------------------------------------------------

static FRAGMENT: Fragment = Fragment {
    base: base::<1>(),
    aller,
    identite,
    place,
    autres_racines,
    viser,
    racine,
};

/// Le plus proche élément lisible autour de celui-ci.
fn parent_lisible(m: &Moteur, lisibles: &[usize], i: usize) -> Option<usize> {
    let mut p = m.elements[i].parent;
    while let Some(k) = p {
        if lisibles.binary_search(&k).is_ok() {
            return Some(k);
        }
        p = m.elements[k].parent;
    }
    None
}

/// Voisin d'un élément. `Some(None)` désigne la fenêtre.
fn voisin(m: &Moteur, id: Option<u64>, sens: i32) -> Option<Option<u64>> {
    let lisibles = m.lisibles();
    let ici = match id {
        Some(id) => Some(m.rang(id)?),
        None => None,
    };
    let parent = |i: usize| parent_lisible(m, &lisibles, i);
    let enfants = |p: Option<usize>| lisibles.iter().copied().filter(move |i| parent(*i) == p);
    let trouve = match (sens, ici) {
        (0, Some(i)) => return Some(parent(i).map(|p| m.elements[p].id)),
        (1, Some(i)) => enfants(parent(i)).find(|k| *k > i),
        (2, Some(i)) => enfants(parent(i)).take_while(|k| *k < i).last(),
        (3, _) => enfants(ici).next(),
        (4, _) => enfants(ici).next_back(),
        _ => None,
    };
    trouve.map(|i| Some(m.elements[i].id))
}

unsafe extern "system" fn aller(p: P, sens: i32, sortie: *mut P) -> R {
    let f = objet::<1>(p);
    let trouve = avec(f.fenetre, |m| voisin(m, f.id, sens));
    sortie.write(match trouve {
        Ok(Some(id)) => creer(f.fenetre, id, 1),
        Ok(None) => std::ptr::null_mut(),
        Err(_) => return DISPARU,
    });
    OK
}

fn numeros(id: u64) -> [i32; 3] {
    // Le premier nombre dit au système d'ajouter la fenêtre devant.
    [3, id as u32 as i32, (id >> 32) as u32 as i32]
}

unsafe extern "system" fn identite(p: P, sortie: *mut P) -> R {
    let f = objet::<1>(p);
    sortie.write(std::ptr::null_mut());
    let (Some(id), Some(s)) = (f.id, systeme()) else {
        return OK;
    };
    let tableau = (s.tableau)(3, 0, 3);
    if tableau.is_null() {
        return REFUS;
    }
    for (rang, n) in (0_i32..).zip(numeros(id)) {
        (s.poser)(tableau, &rang, (&raw const n).cast());
    }
    sortie.write(tableau);
    OK
}

unsafe extern "system" fn place(p: P, sortie: *mut Place) -> R {
    let f = objet::<1>(p);
    // Pour la fenêtre, le système connaît déjà la réponse.
    if f.id.is_none() {
        sortie.write(Place::default());
        return OK;
    }
    let lue = lire(f, |m, i| {
        let e = &m.elements[i];
        (e.montre.commun(&e.coupe_montree), m.toile.echelle)
    });
    let Some((r, e)) = lue else {
        return DISPARU;
    };
    let mut coin = [0; 2];
    if let Some(s) = systeme() {
        (s.ecran)(f.fenetre, &mut coin);
    }
    sortie.write(Place {
        gauche: f64::from(r.x * e) + f64::from(coin[0]),
        haut: f64::from(r.y * e) + f64::from(coin[1]),
        largeur: f64::from(r.l * e),
        hauteur: f64::from(r.h * e),
    });
    OK
}

unsafe extern "system" fn autres_racines(_: P, sortie: *mut P) -> R {
    sortie.write(std::ptr::null_mut());
    OK
}

unsafe extern "system" fn viser(p: P) -> R {
    geste::<1>(p, Entree::Viser)
}

unsafe extern "system" fn racine(p: P, sortie: *mut P) -> R {
    sortie.write(creer(objet::<1>(p).fenetre, None, RACINE));
    OK
}

static TABLE_RACINE: Racine = Racine {
    base: base::<RACINE>(),
    sous,
    vise,
};

unsafe extern "system" fn sous(p: P, x: f64, y: f64, sortie: *mut P) -> R {
    let f = objet::<RACINE>(p);
    let mut coin = [0; 2];
    if let Some(s) = systeme() {
        (s.ecran)(f.fenetre, &mut coin);
    }
    let trouve = avec(f.fenetre, |m| {
        let e = f64::from(m.toile.echelle);
        let (x, y) = ((x - f64::from(coin[0])) / e, (y - f64::from(coin[1])) / e);
        let (x, y) = (x as f32, y as f32);
        let lisibles = m.lisibles();
        let dessous = lisibles.iter().rev().find(|i| {
            let e = &m.elements[**i];
            e.montre.contient(x, y) && e.coupe_montree.contient(x, y)
        });
        dessous.map(|i| m.elements[*i].id)
    });
    // Sans élément à cet endroit, c'est la fenêtre qui répond.
    sortie.write(match trouve {
        Ok(id) => creer(f.fenetre, id, 1),
        Err(_) => return DISPARU,
    });
    OK
}

unsafe extern "system" fn vise(p: P, sortie: *mut P) -> R {
    let f = objet::<RACINE>(p);
    let focus = avec(f.fenetre, |m| m.focus).ok().flatten();
    sortie.write(match focus {
        Some(id) => creer(f.fenetre, Some(id), 1),
        None => std::ptr::null_mut(),
    });
    OK
}

// --- Gestes -----------------------------------------------------------------

/// Met un geste dans la file de la fenêtre.
///
/// # Safety
/// `p` est l'interface de rang `K` d'un objet vivant.
unsafe fn geste<const K: usize>(p: P, faire: impl FnOnce(u64) -> Entree) -> R {
    let f = objet::<K>(p);
    let Some(id) = f.id else { return OK };
    match lire(f, |m, i| m.actionnable(i)) {
        Some(true) => {
            demander(f.fenetre, faire(id));
            OK
        }
        // L'élément est désactivé.
        Some(false) => 0x8004_0200_u32 as i32,
        None => DISPARU,
    }
}

static TABLE_APPUYER: Appuyer = Appuyer {
    base: base::<APPUYER>(),
    appuyer: activer::<APPUYER>,
};

static TABLE_COCHER: Cocher = Cocher {
    base: base::<COCHER>(),
    cocher: activer::<COCHER>,
    etat: cochee,
};

unsafe extern "system" fn activer<const K: usize>(p: P) -> R {
    geste::<K>(p, Entree::Activer)
}

unsafe extern "system" fn cochee(p: P, sortie: *mut i32) -> R {
    let f = objet::<COCHER>(p);
    let etat = lire(f, |m, i| {
        i32::from(m.elements[i].noeud.valeur == Valeur::Oui(true))
    });
    repondre(sortie, etat)
}

static TABLE_VALEUR: TableValeur = TableValeur {
    base: base::<VALEUR>(),
    fixer: fixer_texte,
    valeur: valeur_texte,
    fixe: fixe::<VALEUR>,
};

unsafe extern "system" fn fixer_texte(p: P, texte: *const u16) -> R {
    if texte.is_null() {
        return REFUS;
    }
    let mut longueur = 0;
    while *texte.add(longueur) != 0 {
        longueur += 1;
    }
    let texte = String::from_utf16_lossy(std::slice::from_raw_parts(texte, longueur));
    let propre: String = texte
        .chars()
        .map(|c| if c.is_control() { ' ' } else { c })
        .collect();
    geste::<VALEUR>(p, |id| Entree::Fixer(id, Valeur::Texte(propre)))
}

unsafe extern "system" fn valeur_texte(p: P, sortie: *mut P) -> R {
    let f = objet::<VALEUR>(p);
    // Un champ secret ne donne que des points.
    repondre(sortie, lire(f, |m, i| chaine(&m.texte_montre(i))))
}

unsafe extern "system" fn fixe<const K: usize>(p: P, sortie: *mut i32) -> R {
    let f = objet::<K>(p);
    repondre(sortie, lire(f, |m, i| i32::from(!m.actionnable(i))))
}

static TABLE_PLAGE: Plage = Plage {
    base: base::<PLAGE>(),
    fixer: fixer_nombre,
    valeur: nombre::<0>,
    fixe: fixe::<PLAGE>,
    maximum: nombre::<1>,
    minimum: nombre::<2>,
    grand_pas: nombre::<3>,
    petit_pas: nombre::<4>,
};

unsafe extern "system" fn fixer_nombre(p: P, v: f64) -> R {
    geste::<PLAGE>(p, |id| Entree::Fixer(id, Valeur::Nombre(v as f32)))
}

unsafe extern "system" fn nombre<const QUOI: usize>(p: P, sortie: *mut f64) -> R {
    let f = objet::<PLAGE>(p);
    let lu = lire(f, |m, i| {
        let n = &m.elements[i].noeud;
        let (a, b) = n.bornes;
        f64::from(match (QUOI, &n.valeur) {
            (0, Valeur::Nombre(v)) => *v,
            (1, _) => b,
            (3, _) => n.pas.max((b - a) / 10.0),
            (4, _) => n.pas,
            _ => a,
        })
    });
    repondre(sortie, lu)
}

// --- Fenêtre ----------------------------------------------------------------

/// Ce qui a déjà été dit d'une fenêtre à qui l'écoute.
#[derive(Default)]
pub struct Annonces {
    focus: Option<u64>,
    connus: ParId<(String, String)>,
}

/// Répond à une aide technique qui découvre la fenêtre.
pub fn reponse(h: H, w: usize, l: isize) -> Option<isize> {
    // Les autres demandes concernent d'anciennes interfaces.
    if l as i32 != -25 {
        return None;
    }
    let s = systeme()?;
    let p = creer(h, None, 0);
    // SAFETY : le système prend sa propre référence.
    let r = unsafe { (s.repondre)(h, w, l, p) };
    liberer(p);
    Some(r)
}

/// Dit au système que la fenêtre disparaît.
pub fn oublier(h: H) {
    if let Some(s) = systeme() {
        // SAFETY : forme prévue pour libérer ce que le système garde.
        unsafe { (s.repondre)(h, 0, 0, std::ptr::null_mut()) };
    }
}

/// Annonce ce qui a changé depuis la dernière fois : le focus, les éléments,
/// leurs noms et leurs valeurs. Ne coûte rien si personne n'écoute.
pub fn annoncer(h: H, dites: &mut Annonces) {
    let Some(s) = systeme() else { return };
    // SAFETY : sans paramètre.
    if unsafe { (s.ecoute)() } == 0 {
        return;
    }
    let Ok((focus, connus, vivants)) = avec(h, |m| {
        let decrit = |i: usize| {
            let n = &m.elements[i].noeud;
            let valeur = match &n.valeur {
                Valeur::Oui(b) => i32::from(*b).to_string(),
                Valeur::Nombre(v) => v.to_string(),
                _ if matches!(n.genre, Genre::Champ | Genre::Editeur) => m.texte_montre(i),
                _ => String::new(),
            };
            (m.elements[i].id, (m.nom(i), valeur))
        };
        let lisibles = m.lisibles();
        let vivants: Vec<u64> = (lisibles.iter())
            .filter(|i| m.elements[**i].noeud.annoncer)
            .map(|i| m.elements[*i].id)
            .collect();
        let connus: ParId<_> = lisibles.into_iter().map(decrit).collect();
        (m.focus, connus, vivants)
    }) else {
        return;
    };
    let meme_structure =
        connus.len() == dites.connus.len() && connus.keys().all(|id| dites.connus.contains_key(id));
    let avant = std::mem::replace(&mut dites.connus, connus);
    let evenement = |id: Option<u64>, quoi: i32| {
        let p = creer(h, id, 0);
        // SAFETY : `p` vit pendant l'appel.
        unsafe { (s.evenement)(p, quoi) };
        liberer(p);
    };
    let changer = |id: u64, quoi: i32, neuve: Variant| {
        let texte = (neuve.genre == 8).then_some(neuve.donnee as P);
        let p = creer(h, Some(id), 0);
        // SAFETY : `p` vit pendant l'appel, et le système copie le texte.
        unsafe {
            (s.change)(p, quoi, Variant::rien(), neuve);
            if let Some(texte) = texte {
                (s.effacer)(texte);
            }
        }
        liberer(p);
    };
    if !meme_structure {
        let p = creer(h, None, 0);
        // SAFETY : `p` vit pendant l'appel ; 2 : les enfants ont changé.
        unsafe { (s.structure)(p, 2, std::ptr::null(), 0) };
        liberer(p);
    }
    for (id, (nom, valeur)) in &dites.connus {
        let ancien = avant.get(id);
        let nomme = ancien.is_some_and(|a| a.0 != *nom);
        if nomme {
            changer(*id, 30005, Variant::texte(nom));
        }
        if vivants.contains(id) && (nomme || ancien.is_none()) {
            evenement(Some(*id), 20024);
        }
        if ancien.is_some_and(|a| a.1 != *valeur) {
            let genre = avec(h, |m| m.rang(*id).map(|i| m.elements[i].noeud.genre));
            let (quoi, neuve) = match genre {
                Ok(Some(Genre::Case)) => (30086, Variant::entier(i32::from(valeur == "1"))),
                Ok(Some(Genre::Champ | Genre::Editeur)) => (30045, Variant::texte(valeur)),
                _ => (
                    30047,
                    Variant {
                        genre: 5,
                        donnee: valeur.parse::<f64>().unwrap_or(0.0).to_bits(),
                        ..Variant::rien()
                    },
                ),
            };
            changer(*id, quoi, neuve);
        }
    }
    if focus != dites.focus {
        dites.focus = focus;
        if focus.is_some() {
            evenement(focus, 20005);
        }
    }
}
