//! Fenêtres de Windows. Avec `acces`, pour les lecteurs d'écran, c'est le seul
//! fichier du moteur qui parle au système et où `unsafe` est permis : les fonctions de `user32`, `gdi32` et
//! `kernel32` sont déclarées ici, sans bibliothèque intermédiaire.
//!
//! Une fenêtre reçoit les messages du système, les traduit en [`Entree`] et
//! montre la toile du moteur. Tout se passe sur le fil qui l'a ouverte.

use crate::acces::{self, Annonces};
use crate::arbre::Noeud;
use crate::moteur::{Action, Entree, Moteur, Sortie, Touche};
use crate::theme::Theme;
use std::cell::RefCell;
use std::collections::HashMap;
use std::ffi::c_void;
use std::time::Instant;

pub(crate) type H = isize;

#[repr(C)]
struct Classe {
    taille: u32,
    style: u32,
    traiter: unsafe extern "system" fn(H, u32, usize, isize) -> isize,
    en_plus: [i32; 2],
    instance: H,
    icone: H,
    curseur: H,
    fond: H,
    menu: *const u16,
    nom: *const u16,
    petite_icone: H,
}

#[repr(C)]
#[derive(Default)]
struct Zone {
    gauche: i32,
    haut: i32,
    droite: i32,
    bas: i32,
}

/// Un écran, et sa partie que la barre des tâches laisse libre.
#[repr(C)]
#[derive(Default)]
struct Ecran {
    taille: u32,
    entier: Zone,
    libre: Zone,
    drapeaux: u32,
}

#[repr(C)]
#[derive(Default)]
struct Message {
    fenetre: H,
    message: u32,
    w: usize,
    l: isize,
    heure: u32,
    x: i32,
    y: i32,
    prive: u32,
}

#[repr(C)]
struct Peinture {
    dc: H,
    effacer: i32,
    zone: Zone,
    reste: [i32; 10],
}

#[repr(C)]
struct Image {
    taille: u32,
    largeur: i32,
    hauteur: i32,
    plans: u16,
    bits: u16,
    reste: [u32; 6],
}

#[repr(C)]
struct Suivi {
    taille: u32,
    quoi: u32,
    fenetre: H,
    delai: u32,
}

#[link(name = "user32")]
extern "system" {
    fn RegisterClassExW(c: *const Classe) -> u16;
    #[allow(clippy::too_many_arguments)]
    fn CreateWindowExW(
        plus: u32,
        classe: *const u16,
        titre: *const u16,
        style: u32,
        x: i32,
        y: i32,
        l: i32,
        h: i32,
        parent: H,
        menu: H,
        instance: H,
        donnee: *const c_void,
    ) -> H;
    fn DefWindowProcW(f: H, m: u32, w: usize, l: isize) -> isize;
    fn DestroyWindow(f: H) -> i32;
    fn ShowWindow(f: H, comment: i32) -> i32;
    fn PeekMessageW(m: *mut Message, f: H, min: u32, max: u32, quoi: u32) -> i32;
    fn TranslateMessage(m: *const Message) -> i32;
    fn DispatchMessageW(m: *const Message) -> isize;
    fn MsgWaitForMultipleObjects(n: u32, h: *const H, tous: i32, ms: u32, quoi: u32) -> u32;
    fn BeginPaint(f: H, p: *mut Peinture) -> H;
    fn EndPaint(f: H, p: *const Peinture) -> i32;
    fn InvalidateRect(f: H, z: *const Zone, effacer: i32) -> i32;
    fn GetClientRect(f: H, z: *mut Zone) -> i32;
    fn AdjustWindowRectExForDpi(z: *mut Zone, style: u32, menu: i32, plus: u32, dpi: u32) -> i32;
    fn SetWindowPos(f: H, apres: H, x: i32, y: i32, l: i32, h: i32, quoi: u32) -> i32;
    fn GetDpiForWindow(f: H) -> u32;
    fn SetThreadDpiAwarenessContext(c: H) -> H;
    fn LoadCursorW(i: H, nom: usize) -> H;
    fn SetCursor(c: H) -> H;
    fn SetCapture(f: H) -> H;
    fn ReleaseCapture() -> i32;
    fn GetKeyState(t: i32) -> i16;
    fn ScreenToClient(f: H, p: *mut [i32; 2]) -> i32;
    fn TrackMouseEvent(s: *mut Suivi) -> i32;
    fn OpenClipboard(f: H) -> i32;
    fn CloseClipboard() -> i32;
    fn EmptyClipboard() -> i32;
    fn GetClipboardData(format: u32) -> H;
    fn SetClipboardData(format: u32, h: H) -> H;
    fn SystemParametersInfoW(quoi: u32, a: u32, p: *mut c_void, b: u32) -> i32;
    fn GetWindowRect(f: H, z: *mut Zone) -> i32;
    fn MonitorFromWindow(f: H, sinon: u32) -> H;
    fn GetMonitorInfoW(e: H, i: *mut Ecran) -> i32;
    fn SetWindowTextW(f: H, t: *const u16) -> i32;
    fn SendMessageW(f: H, m: u32, w: usize, l: isize) -> isize;
    fn CreateIconFromResourceEx(
        octets: *const u8,
        taille: u32,
        icone: i32,
        version: u32,
        l: i32,
        h: i32,
        quoi: u32,
    ) -> H;
}

#[link(name = "gdi32")]
extern "system" {
    #[allow(clippy::too_many_arguments)]
    fn SetDIBitsToDevice(
        dc: H,
        x: i32,
        y: i32,
        l: u32,
        h: u32,
        sx: i32,
        sy: i32,
        debut: u32,
        lignes: u32,
        bits: *const c_void,
        image: *const Image,
        couleurs: u32,
    ) -> i32;
}

#[link(name = "kernel32")]
extern "system" {
    fn GetModuleHandleW(nom: *const u16) -> H;
    fn GlobalAlloc(quoi: u32, taille: usize) -> H;
    fn GlobalFree(h: H) -> H;
    fn GlobalLock(h: H) -> *mut c_void;
    fn GlobalUnlock(h: H) -> i32;
    fn GlobalSize(h: H) -> usize;
    pub(crate) fn LoadLibraryW(nom: *const u16) -> H;
    pub(crate) fn GetProcAddress(h: H, nom: *const u8) -> *const c_void;
}

const STYLE: u32 = 0x00CF_0000;
const TEXTE_UNICODE: u32 = 13;

struct Fenetre {
    moteur: Moteur,
    entrees: Vec<Entree>,
    suivie: bool,
    /// Première moitié d'une lettre écrite sur deux codes.
    moitie: Option<u16>,
    /// Présent dès qu'une aide technique a découvert la fenêtre.
    annonces: Option<Annonces>,
}

thread_local! {
    static FENETRES: RefCell<HashMap<H, Fenetre>> = RefCell::default();
    static DEPART: Instant = Instant::now();
}

pub(crate) fn large(t: &str) -> Vec<u16> {
    t.encode_utf16().chain([0]).collect()
}

fn heure() -> f64 {
    // Jamais zéro : cette valeur désigne la première image.
    DEPART.with(|d| d.elapsed().as_secs_f64() * 1000.0) + 1.0
}

/// Peint ce qui a changé et demande au système de le montrer.
fn repeindre(h: H, f: &mut Fenetre) {
    let e = f.moteur.toile.echelle;
    for z in f.moteur.peindre() {
        let zone = Zone {
            gauche: (z.x * e).floor() as i32,
            haut: (z.y * e).floor() as i32,
            droite: ((z.x + z.l) * e).ceil() as i32,
            bas: ((z.y + z.h) * e).ceil() as i32,
        };
        // SAFETY : `zone` vit pendant l'appel.
        unsafe { InvalidateRect(h, &zone, 0) };
    }
}

fn enfoncee(t: i32) -> bool {
    // SAFETY : sans pointeur.
    unsafe { GetKeyState(t) < 0 }
}

fn touche(code: usize) -> Option<Touche> {
    Some(match code {
        0x08 => Touche::Retour,
        0x09 => Touche::Tab,
        0x0D => Touche::Entree,
        0x1B => Touche::Echap,
        0x20 => Touche::Espace,
        0x21 => Touche::PageHaut,
        0x22 => Touche::PageBas,
        0x23 => Touche::Fin,
        0x24 => Touche::Debut,
        0x25 => Touche::Gauche,
        0x26 => Touche::Haut,
        0x27 => Touche::Droite,
        0x28 => Touche::Bas,
        0x2E => Touche::Suppr,
        0x41..=0x5A => Touche::Lettre((code as u8).to_ascii_lowercase() as char),
        0x30..=0x39 => Touche::Lettre(code as u8 as char),
        0x70..=0x7B => Touche::Fonction((code - 0x6F) as u8),
        _ => return None,
    })
}

fn lire_presse_papiers(h: H) -> Option<String> {
    // SAFETY : le bloc reste valable jusqu'à la fermeture du presse-papiers,
    // et sa taille borne la lecture.
    unsafe {
        if OpenClipboard(h) == 0 {
            return None;
        }
        let bloc = GetClipboardData(TEXTE_UNICODE);
        let mut texte = None;
        if bloc != 0 {
            let p = GlobalLock(bloc) as *const u16;
            if !p.is_null() {
                let codes = std::slice::from_raw_parts(p, GlobalSize(bloc) / 2);
                let fin = codes.iter().position(|c| *c == 0).unwrap_or(codes.len());
                texte = Some(String::from_utf16_lossy(&codes[..fin]));
                GlobalUnlock(bloc);
            }
        }
        CloseClipboard();
        texte
    }
}

fn ecrire_presse_papiers(h: H, texte: &str) {
    let codes = large(texte);
    // SAFETY : le bloc a la taille copiée ; le système en devient propriétaire
    // s'il l'accepte, sinon il est libéré ici.
    unsafe {
        let bloc = GlobalAlloc(2, codes.len() * 2);
        let p = GlobalLock(bloc) as *mut u16;
        if p.is_null() {
            GlobalFree(bloc);
            return;
        }
        std::ptr::copy_nonoverlapping(codes.as_ptr(), p, codes.len());
        GlobalUnlock(bloc);
        let mut pris = false;
        if OpenClipboard(h) != 0 {
            EmptyClipboard();
            pris = SetClipboardData(TEXTE_UNICODE, bloc) != 0;
            CloseClipboard();
        }
        if !pris {
            GlobalFree(bloc);
        }
    }
}

/// Traduit un message ; renvoie la réponse s'il est traité.
fn traduire(h: H, f: &mut Fenetre, m: u32, w: usize, l: isize) -> Option<isize> {
    let e = f.moteur.toile.echelle;
    let point = |l: isize| ((l as i16) as f32 / e, ((l >> 16) as i16) as f32 / e);
    match m {
        // Taille : la fenêtre se redessine pendant même qu'on la tire.
        0x0005 => {
            let (large, haut) = (l as usize & 0xffff, l as usize >> 16 & 0xffff);
            if large > 0 && haut > 0 {
                f.moteur.recevoir(Entree::Redimension(large, haut, e));
                repeindre(h, f);
                f.entrees.push(Entree::Redimension(large, haut, e));
            }
            Some(0)
        }
        0x000F => {
            let mut p = Peinture {
                dc: 0,
                effacer: 0,
                zone: Zone::default(),
                reste: [0; 10],
            };
            let t = &f.moteur.toile;
            let image = Image {
                taille: 40,
                largeur: t.largeur as i32,
                hauteur: -(t.hauteur as i32),
                plans: 1,
                bits: 32,
                reste: [0; 6],
            };
            // SAFETY : la toile contient largeur × hauteur pixels de 32 bits.
            unsafe {
                let dc = BeginPaint(h, &mut p);
                let (l, h_) = (t.largeur as u32, t.hauteur as u32);
                SetDIBitsToDevice(
                    dc,
                    0,
                    0,
                    l,
                    h_,
                    0,
                    0,
                    0,
                    h_,
                    t.pixels.as_ptr().cast(),
                    &image,
                    0,
                );
                EndPaint(h, &p);
            }
            Some(0)
        }
        0x0014 => Some(1),
        0x0010 => {
            f.entrees.push(Entree::Fermer);
            Some(0)
        }
        0x0200 => {
            if !f.suivie {
                let mut s = Suivi {
                    taille: size_of::<Suivi>() as u32,
                    quoi: 2,
                    fenetre: h,
                    delai: 0,
                };
                // SAFETY : `s` vit pendant l'appel.
                f.suivie = unsafe { TrackMouseEvent(&mut s) } != 0;
            }
            let (x, y) = point(l);
            // Seule la dernière position compte.
            if let Some(Entree::Souris(..)) = f.entrees.last() {
                f.entrees.pop();
            }
            f.entrees.push(Entree::Souris(x, y));
            Some(0)
        }
        0x02A3 => {
            f.suivie = false;
            f.entrees.push(Entree::Parti);
            Some(0)
        }
        0x0201 | 0x0203 => {
            // SAFETY : sans pointeur.
            unsafe { SetCapture(h) };
            let (x, y) = point(l);
            f.entrees.push(Entree::Bas(x, y));
            Some(0)
        }
        0x0202 => {
            // SAFETY : sans pointeur.
            unsafe { ReleaseCapture() };
            let (x, y) = point(l);
            f.entrees.push(Entree::Haut(x, y));
            Some(0)
        }
        // Molette, puis molette de côté.
        0x020A | 0x020E => {
            let mut p = [(l as i16) as i32, ((l >> 16) as i16) as i32];
            // SAFETY : `p` vit pendant l'appel.
            unsafe { ScreenToClient(h, &mut p) };
            let crans = ((w >> 16) as i16 as f32) / 120.0;
            let (x, y) = (p[0] as f32 / e, p[1] as f32 / e);
            // Maj tourne la molette de gauche à droite.
            f.entrees.push(match (m, enfoncee(0x10)) {
                (0x020A, false) => Entree::Molette(x, y, -crans),
                (0x020A, true) => Entree::MoletteLarge(x, y, -crans),
                _ => Entree::MoletteLarge(x, y, crans),
            });
            Some(0)
        }
        // F10 arrive comme une touche de menu.
        0x0104 if w == 0x79 => {
            let maj = enfoncee(0x10);
            let touche = Touche::Fonction(10);
            f.entrees.push(Entree::Touche {
                touche,
                maj,
                ctrl: enfoncee(0x11),
            });
            Some(0)
        }
        0x0100 => {
            let (maj, ctrl) = (enfoncee(0x10), enfoncee(0x11) && !enfoncee(0x12));
            if ctrl && w == 0x56 {
                f.entrees.extend(lire_presse_papiers(h).map(Entree::Coller));
            } else if let Some(touche) = touche(w) {
                // Une lettre seule arrive par le message suivant.
                if ctrl || !matches!(touche, Touche::Lettre(_)) {
                    f.entrees.push(Entree::Touche { touche, maj, ctrl });
                }
            }
            Some(0)
        }
        0x0102 => {
            let code = w as u16;
            let codes = match (f.moitie.take(), code) {
                (_, 0xD800..=0xDBFF) => {
                    f.moitie = Some(code);
                    return Some(0);
                }
                (Some(haut), 0xDC00..=0xDFFF) => vec![haut, code],
                _ => vec![code],
            };
            let lettres = char::decode_utf16(codes).filter_map(Result::ok);
            f.entrees
                .extend(lettres.filter(|c| !c.is_control()).map(Entree::Lettre));
            Some(0)
        }
        0x02E0 => {
            let echelle = (w & 0xffff) as f32 / 96.0;
            // SAFETY : le système donne l'adresse d'une zone valable.
            let z = unsafe { &*(l as *const Zone) };
            let t = &f.moteur.toile;
            let taille = (t.largeur, t.hauteur);
            f.moteur
                .recevoir(Entree::Redimension(taille.0, taille.1, echelle));
            let place = (z.gauche, z.haut, z.droite - z.gauche, z.bas - z.haut);
            f.entrees
                .push(Entree::Redimension(taille.0, taille.1, echelle));
            AGRANDIR.with(|a| *a.borrow_mut() = Some(place));
            Some(0)
        }
        0x0020 if l & 0xffff == 1 => {
            let champ = f.moteur.survole.and_then(|id| f.moteur.rang(id));
            let genre = champ.map(|i| f.moteur.elements[i].noeud.genre);
            let forme = match genre {
                _ if f.moteur.bord_montre().is_some() => match f.moteur.bord_montre() {
                    Some((_, 0)) => 32644,
                    Some((0, _)) => 32645,
                    Some((a, b)) if a == b => 32642,
                    _ => 32643,
                },
                _ if f.moteur.prise.is_some_and(|p| p.tire) => 32646,
                Some(crate::Genre::Separateur) => match champ.is_some_and(|i| f.moteur.debout(i)) {
                    true => 32644,
                    false => 32645,
                },
                Some(crate::Genre::Champ | crate::Genre::Editeur) => 32513,
                Some(crate::Genre::Courbe | crate::Genre::Barres) | None => 32512,
                Some(_) => 32649,
            };
            // SAFETY : ces formes sont fournies par Windows.
            unsafe { SetCursor(LoadCursorW(0, forme)) };
            Some(1)
        }
        _ => None,
    }
}

thread_local! {
    /// Nouvelle place demandée par un changement d'écran, à appliquer une fois
    /// la fenêtre rendue : Windows répond par un autre message.
    static AGRANDIR: RefCell<Option<(i32, i32, i32, i32)>> = const { RefCell::new(None) };
}

unsafe extern "system" fn traiter(h: H, m: u32, w: usize, l: isize) -> isize {
    if m == 0x003D {
        if let Some(r) = acces::reponse(h, w, l) {
            FENETRES.with(|t| {
                if let Some(f) = t.try_borrow_mut().ok().as_mut().and_then(|t| t.get_mut(&h)) {
                    f.annonces.get_or_insert_default();
                }
            });
            return r;
        }
    }
    let reponse = FENETRES.with(|f| {
        // Un message envoyé pendant qu'un autre est traité suit son cours normal.
        let mut toutes = f.try_borrow_mut().ok()?;
        traduire(h, toutes.get_mut(&h)?, m, w, l)
    });
    if let Some((x, y, large, haut)) = AGRANDIR.with(|a| a.borrow_mut().take()) {
        SetWindowPos(h, 0, x, y, large, haut, 0x14);
    }
    match reponse {
        Some(r) => r,
        // SAFETY : les valeurs viennent telles quelles du système.
        None => DefWindowProcW(h, m, w, l),
    }
}

/// Accorde la barre de titre au thème, si cette version de Windows le permet.
fn assombrir(h: H, theme: &Theme) {
    type Regler = unsafe extern "system" fn(H, u32, *const c_void, u32) -> i32;
    let sombre = i32::from(theme.fond.luminance() < 0.2);
    // Windows range les couleurs dans l'ordre bleu, vert, rouge.
    let couleur = |c: crate::Couleur| i32::from_le_bytes([c.0, c.1, c.2, 0]);
    let reglages = [
        (20, sombre),
        (35, couleur(theme.fond)),
        (36, couleur(theme.texte)),
    ];
    // SAFETY : la fonction a cette forme depuis Windows Vista ; un réglage
    // inconnu est refusé sans dommage.
    unsafe {
        let f = GetProcAddress(
            LoadLibraryW(large("dwmapi.dll").as_ptr()),
            c"DwmSetWindowAttribute".as_ptr().cast(),
        );
        if !f.is_null() {
            let regler = std::mem::transmute::<*const c_void, Regler>(f);
            for (quoi, valeur) in reglages {
                regler(h, quoi, (&raw const valeur).cast(), 4);
            }
        }
    }
}

/// Change le thème d'une fenêtre ouverte.
pub fn changer_theme(h: isize, theme: Theme) -> Result<(), String> {
    assombrir(h, &theme);
    avec(h, |m| m.changer_theme(theme))
}

/// Place et longueur d'une fenêtre qui tient entre deux bords de l'écran : elle
/// se décale d'abord, et ne rapetisse que s'il le faut.
fn tenir(place: i32, voulue: i32, debut: i32, fin: i32) -> (i32, i32) {
    let longueur = voulue.min(fin.saturating_sub(debut));
    (place.min(fin - longueur).max(debut), longueur)
}

/// Ouvre une fenêtre et renvoie son numéro.
pub fn ouvrir(titre: &str, largeur: f32, hauteur: f32, theme: Theme) -> Result<isize, String> {
    let nom = large("FeronEcran");
    // SAFETY : les textes et la classe vivent pendant les appels ; `traiter`
    // a la forme attendue.
    unsafe {
        // Chaque écran a sa propre finesse.
        SetThreadDpiAwarenessContext(-4);
        let instance = GetModuleHandleW(std::ptr::null());
        let classe = Classe {
            taille: size_of::<Classe>() as u32,
            style: 0,
            traiter,
            en_plus: [0; 2],
            instance,
            icone: 0,
            curseur: 0,
            fond: 0,
            menu: std::ptr::null(),
            nom: nom.as_ptr(),
            petite_icone: 0,
        };
        // La seconde fenêtre retrouve la classe déjà connue.
        RegisterClassExW(&classe);
        let place = i32::MIN;
        let h = CreateWindowExW(
            0,
            nom.as_ptr(),
            large(titre).as_ptr(),
            STYLE,
            place,
            place,
            800,
            600,
            0,
            0,
            instance,
            std::ptr::null(),
        );
        if h == 0 {
            return Err("Windows refuse d'ouvrir une fenêtre".into());
        }
        let dpi = GetDpiForWindow(h).max(96);
        let echelle = dpi as f32 / 96.0;
        let mut z = Zone {
            droite: (largeur * echelle).round() as i32,
            bas: (hauteur * echelle).round() as i32,
            ..Zone::default()
        };
        AdjustWindowRectExForDpi(&mut z, STYLE, 0, 0, dpi);
        let voulue = (z.droite - z.gauche, z.bas - z.haut);
        let mut ici = Zone::default();
        GetWindowRect(h, &mut ici);
        let mut ecran = Ecran {
            taille: size_of::<Ecran>() as u32,
            ..Ecran::default()
        };
        if GetMonitorInfoW(MonitorFromWindow(h, 2), &mut ecran) == 0 {
            ecran.libre = Zone {
                droite: i32::MAX,
                bas: i32::MAX,
                ..Zone::default()
            };
        }
        let (x, large) = tenir(ici.gauche, voulue.0, ecran.libre.gauche, ecran.libre.droite);
        let (y, haut) = tenir(ici.haut, voulue.1, ecran.libre.haut, ecran.libre.bas);
        SetWindowPos(h, 0, x, y, large, haut, 0x14);
        GetClientRect(h, &mut z);
        assombrir(h, &theme);
        let moteur = Moteur::nouveau(
            z.droite.max(1) as usize,
            z.bas.max(1) as usize,
            echelle,
            theme,
        );
        let mut moteur = match moteur {
            Ok(m) => m,
            Err(e) => {
                DestroyWindow(h);
                return Err(e);
            }
        };
        // Le réglage de Windows « afficher les animations ».
        let mut animer = 1i32;
        SystemParametersInfoW(0x1042, 0, (&raw mut animer).cast(), 0);
        moteur.calme = animer == 0;
        let f = Fenetre {
            moteur,
            entrees: Vec::new(),
            suivie: false,
            moitie: None,
            annonces: None,
        };
        FENETRES.with(|t| t.borrow_mut().insert(h, f));
        Ok(h)
    }
}

/// Accès au moteur d'une fenêtre.
pub fn avec<R>(h: isize, agir: impl FnOnce(&mut Moteur) -> R) -> Result<R, String> {
    FENETRES.with(|t| {
        match t
            .try_borrow_mut()
            .map(|mut t| t.get_mut(&h).map(|f| agir(&mut f.moteur)))
        {
            Ok(Some(r)) => Ok(r),
            Ok(None) => Err("cette fenêtre est fermée".into()),
            // Une aide technique interroge la fenêtre pendant qu'elle travaille.
            Err(_) => Err("cette fenêtre est occupée".into()),
        }
    })
}

/// Ajoute un geste venu d'une aide technique.
pub(crate) fn demander(h: H, entree: Entree) {
    FENETRES.with(|t| {
        if let Some(f) = t.try_borrow_mut().ok().as_mut().and_then(|t| t.get_mut(&h)) {
            f.entrees.push(entree);
        }
    });
}

/// Dit ce qui a changé à l'aide technique qui suit la fenêtre, s'il y en a une.
fn annoncer(h: H) {
    let prendre = |t: &RefCell<HashMap<H, Fenetre>>| t.borrow_mut().get_mut(&h)?.annonces.take();
    // Le système peut poser des questions pendant l'annonce : la fenêtre doit
    // être libre.
    if let Some(mut dites) = FENETRES.with(prendre) {
        acces::annoncer(h, &mut dites);
        FENETRES.with(|t| {
            if let Some(f) = t.borrow_mut().get_mut(&h) {
                f.annonces = Some(dites);
            }
        });
    }
}

/// Montre une nouvelle description ; la fenêtre apparaît à la première.
///
/// `sorties` reçoit ce qu'une longue liste a découvert : la description est
/// alors à refaire, et rien n'est encore peint.
pub fn montrer(h: isize, racine: Noeud, sorties: &mut Vec<Sortie>) -> Result<(), String> {
    let premiere = avec(h, |m| {
        let premiere = m.elements.is_empty();
        if !premiere {
            m.heure_de(heure());
        }
        m.montrer(racine);
        m.avancer(if premiere { 0.0 } else { heure() });
        m.dire_les_defilements(sorties);
        premiere
    })?;
    if !sorties.is_empty() && !premiere {
        return Ok(());
    }
    FENETRES.with(|t| {
        if let Some(f) = t.borrow_mut().get_mut(&h) {
            repeindre(h, f);
        }
    });
    if premiere {
        // SAFETY : sans pointeur. L'appel envoie des messages : aucun emprunt
        // des fenêtres n'est en cours.
        unsafe { ShowWindow(h, 5) };
    }
    annoncer(h);
    Ok(())
}

pub fn changer_titre(h: isize, titre: &str) {
    // SAFETY : le texte vit pendant l'appel.
    unsafe { SetWindowTextW(h, large(titre).as_ptr()) };
}

/// Donne à la fenêtre son icône : petite pour le titre, grande pour la barre
/// des tâches. Les images sont des PNG carrés de 32 et 64 pixels.
pub fn changer_icone(h: isize, petite: &[u8], grande: &[u8]) {
    for (rang, image, cote) in [(0, petite, 32), (1, grande, 64)] {
        // SAFETY : Windows lit l'image pendant l'appel et en garde une copie ;
        // une image refusée donne zéro, et l'icône ordinaire reste.
        unsafe {
            let i = CreateIconFromResourceEx(
                image.as_ptr(),
                image.len() as u32,
                1,
                0x0003_0000,
                cote,
                cote,
                0,
            );
            if i != 0 {
                SendMessageW(h, 0x80, rang, i);
            }
        }
    }
}

/// La même chose à partir d'une seule image, de n'importe quelle taille.
pub fn changer_logo(h: isize, image: &crate::Image) {
    let [petite, grande] = [32, 64].map(|c| crate::png::encoder_image(&image.carree(c)));
    changer_icone(h, &petite, &grande);
}

pub fn fermer(h: isize) {
    // La fenêtre quitte la table avant de recevoir ses derniers messages.
    let f = FENETRES.with(|t| t.borrow_mut().remove(&h));
    if f.is_some_and(|f| f.annonces.is_some()) {
        acces::oublier(h);
    }
    // SAFETY : sans pointeur ; une fenêtre déjà fermée est refusée sans dommage.
    unsafe { DestroyWindow(h) };
}

/// Ce que le système lit pour déplacer un fichier.
#[repr(C)]
struct Operation {
    fenetre: H,
    quoi: u32,
    de: *const u16,
    vers: *const u16,
    options: u16,
    interrompue: i32,
    noms: *const c_void,
    titre: *const u16,
}

#[link(name = "shell32")]
extern "system" {
    fn SHFileOperationW(o: *mut Operation) -> i32;
}

/// Met un fichier ou un dossier à la corbeille.
pub fn corbeille(chemin: &std::path::Path) -> Result<(), String> {
    use std::os::windows::ffi::OsStrExt;
    // La liste des fichiers finit par deux zéros.
    let mut de: Vec<u16> = chemin.as_os_str().encode_wide().collect();
    de.extend([0, 0]);
    let mut o = Operation {
        fenetre: 0,
        quoi: 3,
        de: de.as_ptr(),
        vers: std::ptr::null(),
        // Avec corbeille, sans questions ; mais le système prévient si le
        // fichier devait être détruit pour de bon.
        options: 0x0040 | 0x0010 | 0x0004 | 0x0400 | 0x4000,
        interrompue: 0,
        noms: std::ptr::null(),
        titre: std::ptr::null(),
    };
    // SAFETY : `o` et la liste qu'elle désigne vivent pendant l'appel.
    let code = unsafe { SHFileOperationW(&mut o) };
    match (code, o.interrompue) {
        (0, 0) => Ok(()),
        _ => Err(format!(
            "impossible de supprimer « {} » (code {code})",
            chemin.display()
        )),
    }
}

/// Attend qu'il se passe quelque chose, au plus `ms` millisecondes, et renvoie
/// ce que le programme doit savoir, avec le numéro de la fenêtre.
pub fn attendre(ms: Option<f64>) -> Vec<(isize, Sortie)> {
    let depart = heure();
    loop {
        let mut m = Message::default();
        // SAFETY : `m` vit pendant les appels.
        unsafe {
            while PeekMessageW(&mut m, 0, 0, 0, 1) != 0 {
                TranslateMessage(&m);
                DispatchMessageW(&m);
            }
        }
        let mut sorties = Vec::new();
        let mut anime = false;
        let mut copies = Vec::new();
        let mut touchees = Vec::new();
        FENETRES.with(|t| {
            for (h, f) in t.borrow_mut().iter_mut() {
                if !f.entrees.is_empty() {
                    touchees.push(*h);
                }
                for entree in std::mem::take(&mut f.entrees) {
                    f.moteur.heure_de(heure());
                    sorties.extend(f.moteur.recevoir(entree).into_iter().map(|s| (*h, s)));
                }
                f.moteur.avancer(heure());
                anime |= f.moteur.anime();
                copies.extend(f.moteur.copie.take().map(|c| (*h, c)));
                // Une longue liste décrit d'abord ses nouvelles lignes.
                let defile = |s: &(isize, Sortie)| s.0 == *h && s.1.action == Action::Defilement;
                if !sorties.iter().any(defile) {
                    repeindre(*h, f);
                }
            }
        });
        for (h, texte) in copies {
            ecrire_presse_papiers(h, &texte);
        }
        touchees.into_iter().for_each(annoncer);
        let passe = heure() - depart;
        if !sorties.is_empty() || ms.is_some_and(|ms| passe >= ms) {
            return sorties;
        }
        let reste = ms.map_or(f64::MAX, |ms| ms - passe);
        let pause = if anime { reste.min(12.0) } else { reste };
        let pause = if pause > 1e9 {
            u32::MAX
        } else {
            pause.ceil().max(1.0) as u32
        };
        // SAFETY : aucun objet n'est attendu, seulement les messages.
        unsafe { MsgWaitForMultipleObjects(0, std::ptr::null(), 0, pause, 0x04FF) };
    }
}

#[cfg(test)]
mod essais {
    use super::tenir;

    #[test]
    fn une_fenetre_tient_dans_l_ecran() {
        // Elle a la place : rien ne bouge.
        assert_eq!(tenir(100, 800, 0, 1366), (100, 800));
        // Trop à droite, elle se décale ; trop grande, elle rapetisse.
        assert_eq!(tenir(700, 800, 0, 1366), (566, 800));
        assert_eq!(tenir(130, 839, 0, 720), (0, 720));
        // Un second écran, à gauche du premier.
        assert_eq!(tenir(-300, 800, -1920, 0), (-800, 800));
        assert_eq!(tenir(50, 800, 0, i32::MAX), (50, 800));
    }
}
