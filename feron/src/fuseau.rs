//! Règles des fuseaux horaires, demandées au système : elles suivent ses mises
//! à jour, et Feron n'en emporte aucune copie.

/// Windows 10 et 11 fournissent la bibliothèque ICU. Elle est cherchée pendant
/// l'exécution : sur un Windows plus ancien, seuls les fuseaux manquent.
#[cfg(windows)]
#[allow(unsafe_code)]
pub fn decalage(nom: &str, instant: i64) -> Option<i64> {
    use std::ffi::{c_char, c_void};
    use std::sync::OnceLock;

    #[link(name = "kernel32")]
    extern "system" {
        fn LoadLibraryExW(nom: *const u16, reserve: *mut c_void, options: u32) -> *mut c_void;
        fn GetProcAddress(module: *mut c_void, nom: *const c_char) -> *mut c_void;
    }
    type Canonique = unsafe extern "C" fn(*const u16, i32, *mut u16, i32, *mut i8, *mut i32) -> i32;
    type Ouvrir =
        unsafe extern "C" fn(*const u16, i32, *const c_char, i32, *mut i32) -> *mut c_void;
    type Placer = unsafe extern "C" fn(*mut c_void, f64, *mut i32);
    type Lire = unsafe extern "C" fn(*const c_void, i32, *mut i32) -> i32;
    type Fermer = unsafe extern "C" fn(*mut c_void);

    struct Icu {
        canonique: Canonique,
        ouvrir: Ouvrir,
        placer: Placer,
        lire: Lire,
        fermer: Fermer,
    }

    fn charger() -> Option<Icu> {
        /// Ne cherche que dans le dossier du système.
        const SYSTEME: u32 = 0x800;
        let nom: Vec<u16> = "icu.dll\0".encode_utf16().collect();
        // SAFETY : `nom` finit par zéro et vit pendant l'appel.
        let module = unsafe { LoadLibraryExW(nom.as_ptr(), std::ptr::null_mut(), SYSTEME) };
        if module.is_null() {
            return None;
        }
        let adresse = |nom: &std::ffi::CStr| {
            // SAFETY : le module est chargé et ne sera jamais libéré.
            let adresse = unsafe { GetProcAddress(module, nom.as_ptr()) };
            (!adresse.is_null()).then_some(adresse)
        };
        // SAFETY : chaque type est la signature publiée dans `ucal.h`.
        unsafe {
            Some(Icu {
                canonique: std::mem::transmute::<*mut c_void, Canonique>(adresse(
                    c"ucal_getCanonicalTimeZoneID",
                )?),
                ouvrir: std::mem::transmute::<*mut c_void, Ouvrir>(adresse(c"ucal_open")?),
                placer: std::mem::transmute::<*mut c_void, Placer>(adresse(c"ucal_setMillis")?),
                lire: std::mem::transmute::<*mut c_void, Lire>(adresse(c"ucal_get")?),
                fermer: std::mem::transmute::<*mut c_void, Fermer>(adresse(c"ucal_close")?),
            })
        }
    }

    const DECALAGE: i32 = 15;
    const ETE: i32 = 16;
    static ICU: OnceLock<Option<Icu>> = OnceLock::new();
    let icu = ICU.get_or_init(charger).as_ref()?;
    let zone: Vec<u16> = nom.encode_utf16().collect();
    let taille = i32::try_from(zone.len()).ok()?;
    let (mut canonique, mut connu, mut etat) = ([0_u16; 128], 0_i8, 0_i32);
    // SAFETY : tailles et pointeurs décrivent des tableaux qui vivent pendant
    // les appels ; le calendrier est fermé une fois, et seulement s'il existe.
    // Un état positif est une erreur, après quoi rien n'est lu.
    unsafe {
        // Pour un nom inconnu, `ucal_open` donnerait l'heure universelle.
        (icu.canonique)(
            zone.as_ptr(),
            taille,
            canonique.as_mut_ptr(),
            canonique.len() as i32,
            &mut connu,
            &mut etat,
        );
        if etat > 0 || connu == 0 {
            return None;
        }
        let calendrier = (icu.ouvrir)(zone.as_ptr(), taille, c"en".as_ptr(), 0, &mut etat);
        if etat > 0 || calendrier.is_null() {
            return None;
        }
        (icu.placer)(calendrier, instant as f64 * 1000.0, &mut etat);
        let ms = i64::from((icu.lire)(calendrier, DECALAGE, &mut etat))
            + i64::from((icu.lire)(calendrier, ETE, &mut etat));
        (icu.fermer)(calendrier);
        (etat <= 0).then_some(ms.div_euclid(1000))
    }
}

/// Linux et macOS rangent un fichier par fuseau. Le dernier lu est gardé : un
/// programme emploie souvent le même plusieurs fois.
#[cfg(not(windows))]
pub fn decalage(nom: &str, instant: i64) -> Option<i64> {
    use std::cell::RefCell;
    thread_local! {
        static DERNIER: RefCell<(String, Vec<u8>)> = const { RefCell::new((String::new(), Vec::new())) };
    }
    DERNIER.with_borrow_mut(|(garde, contenu)| {
        if garde != nom {
            *contenu = ["/usr/share/zoneinfo", "/var/db/timezone/zoneinfo"]
                .iter()
                .find_map(|dossier| std::fs::read(format!("{dossier}/{nom}")).ok())?;
            *garde = nom.to_string();
        }
        feron::zoneinfo::decalage(contenu, instant)
    })
}
