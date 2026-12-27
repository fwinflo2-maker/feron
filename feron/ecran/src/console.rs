//! Un programme lancé dans une console de Windows sans fenêtre : il se croit
//! dans un vrai terminal, avec ses couleurs, ses flèches et Ctrl+C.

use crate::windows::{GetProcAddress, LoadLibraryW};
use std::ffi::{c_void, OsStr};
use std::fs::File;
use std::io::{self, Read, Write};
use std::os::windows::ffi::OsStrExt;
use std::os::windows::io::{AsRawHandle, FromRawHandle, OwnedHandle};
use std::path::Path;
use std::sync::mpsc::{channel, Receiver, Sender};

type H = *mut c_void;

#[repr(C)]
struct Depart {
    taille: u32,
    reserve: *const u16,
    bureau: *const u16,
    titre: *const u16,
    place: [u32; 7],
    options: u32,
    montrer: u16,
    reserve2: u16,
    reserve3: *const u8,
    flux: [H; 3],
    attributs: *mut c_void,
}

#[repr(C)]
struct Lance {
    processus: H,
    fil: H,
    numero: u32,
    numero_du_fil: u32,
}

#[link(name = "kernel32")]
extern "system" {
    fn CreatePipe(lire: *mut H, ecrire: *mut H, securite: *const c_void, taille: u32) -> i32;
    fn InitializeProcThreadAttributeList(l: *mut c_void, n: u32, o: u32, t: *mut usize) -> i32;
    fn UpdateProcThreadAttribute(
        liste: *mut c_void,
        options: u32,
        quoi: usize,
        valeur: *const c_void,
        taille: usize,
        avant: *mut c_void,
        avant_taille: *mut usize,
    ) -> i32;
    fn DeleteProcThreadAttributeList(l: *mut c_void);
    #[allow(clippy::too_many_arguments)]
    fn CreateProcessW(
        programme: *const u16,
        commande: *mut u16,
        securite: *const c_void,
        securite_du_fil: *const c_void,
        heriter: i32,
        options: u32,
        environnement: *const c_void,
        dossier: *const u16,
        depart: *const Depart,
        lance: *mut Lance,
    ) -> i32;
    fn GetExitCodeProcess(p: H, code: *mut u32) -> i32;
    fn WaitForSingleObject(p: H, ms: u32) -> u32;
}

type Creer = unsafe extern "system" fn(u32, H, H, u32, *mut H) -> i32;
type Regler = unsafe extern "system" fn(H, u32) -> i32;
type Fermer = unsafe extern "system" fn(H);

/// Fonctions absentes des Windows d'avant octobre 2018 : on les cherche au
/// lieu de les exiger, pour que Feron démarre partout.
#[derive(Clone, Copy)]
struct Fonctions {
    creer: Creer,
    regler: Regler,
    fermer: Fermer,
}

fn fonctions() -> Option<Fonctions> {
    let nom: Vec<u16> = "kernel32.dll\0".encode_utf16().collect();
    // SAFETY : les noms finissent par un zéro, et chaque adresse trouvée est
    // celle de la fonction dont le type est déclaré ci-dessus.
    unsafe {
        let k = LoadLibraryW(nom.as_ptr());
        let trouver = |n: &[u8]| {
            let p = GetProcAddress(k, n.as_ptr());
            (!p.is_null()).then_some(p)
        };
        Some(Fonctions {
            creer: std::mem::transmute::<*const c_void, Creer>(trouver(b"CreatePseudoConsole\0")?),
            regler: std::mem::transmute::<*const c_void, Regler>(trouver(
                b"ResizePseudoConsole\0",
            )?),
            fermer: std::mem::transmute::<*const c_void, Fermer>(trouver(b"ClosePseudoConsole\0")?),
        })
    }
}

pub struct Console {
    fonctions: Fonctions,
    console: H,
    processus: OwnedHandle,
    frappe: Sender<Vec<u8>>,
    ecrits: Receiver<Vec<u8>>,
}

fn large(t: &OsStr) -> Vec<u16> {
    t.encode_wide().chain([0]).collect()
}

fn coordonnees(colonnes: usize, rangs: usize) -> u32 {
    let borne = |n: usize| n.clamp(1, 9999) as u32;
    borne(colonnes) | borne(rangs) << 16
}

fn tuyau() -> io::Result<(OwnedHandle, OwnedHandle)> {
    let (mut lire, mut ecrire) = (std::ptr::null_mut(), std::ptr::null_mut());
    // SAFETY : les deux poignées reçues sont neuves, et n'ont pas d'autre maître.
    unsafe {
        if CreatePipe(&mut lire, &mut ecrire, std::ptr::null(), 0) == 0 {
            return Err(io::Error::last_os_error());
        }
        Ok((
            OwnedHandle::from_raw_handle(lire),
            OwnedHandle::from_raw_handle(ecrire),
        ))
    }
}

/// L'environnement de Feron, avec les variables données en plus.
fn environnement(plus: &[(&str, &OsStr)]) -> Vec<u16> {
    let pareil = |a: &OsStr, b: &str| a.to_string_lossy().eq_ignore_ascii_case(b);
    let mut bloc = Vec::new();
    let mut ajouter = |nom: &OsStr, valeur: &OsStr| {
        bloc.extend(nom.encode_wide());
        bloc.push(u16::from(b'='));
        bloc.extend(valeur.encode_wide());
        bloc.push(0);
    };
    for (nom, valeur) in std::env::vars_os() {
        if !plus.iter().any(|(n, _)| pareil(&nom, n)) {
            ajouter(&nom, &valeur);
        }
    }
    for (nom, valeur) in plus {
        ajouter(OsStr::new(nom), valeur);
    }
    bloc.push(0);
    bloc
}

impl Console {
    /// Lance `commande`, dont les chemins à espaces sont entre guillemets.
    pub fn lancer(
        commande: &OsStr,
        dossier: &Path,
        plus: &[(&str, &OsStr)],
        (colonnes, rangs): (usize, usize),
    ) -> io::Result<Self> {
        let fonctions = fonctions().ok_or_else(|| {
            io::Error::other("le terminal demande Windows 10, version 1809 ou plus récente")
        })?;
        let (entree, notre_entree) = tuyau()?;
        let (notre_sortie, sortie) = tuyau()?;
        let mut console: H = std::ptr::null_mut();
        // SAFETY : les poignées sont valables pendant l'appel ; la console en
        // garde ses propres copies.
        let code = unsafe {
            (fonctions.creer)(
                coordonnees(colonnes, rangs),
                entree.as_raw_handle(),
                sortie.as_raw_handle(),
                0,
                &mut console,
            )
        };
        if code < 0 {
            return Err(io::Error::from_raw_os_error(code));
        }
        drop((entree, sortie));
        let lance = lancer_dans(console, commande, dossier, plus);
        let processus = match lance {
            Ok(p) => p,
            Err(e) => {
                // SAFETY : la console existe, et plus rien ne s'en servira.
                unsafe { (fonctions.fermer)(console) };
                return Err(e);
            }
        };
        let (envoi, ecrits) = channel();
        std::thread::spawn(move || {
            let mut sortie = File::from(notre_sortie);
            let mut place = [0; 16384];
            while let Ok(n) = sortie.read(&mut place) {
                // Même sans personne pour lire, la console doit se vider : sa
                // fermeture attend ses derniers mots.
                if n == 0 {
                    return;
                }
                let _ = envoi.send(place[..n].to_vec());
            }
        });
        // Un programme qui ne lit pas ce qu'on tape ne bloque pas la fenêtre.
        let (frappe, tapes) = channel::<Vec<u8>>();
        std::thread::spawn(move || {
            let mut entree = File::from(notre_entree);
            while let Ok(t) = tapes.recv() {
                if entree.write_all(&t).is_err() {
                    return;
                }
            }
        });
        Ok(Self {
            fonctions,
            console,
            processus,
            frappe,
            ecrits,
        })
    }

    pub fn taper(&self, octets: &[u8]) {
        let _ = self.frappe.send(octets.to_vec());
    }

    /// Ce que le programme a écrit depuis la dernière fois.
    pub fn recevoir(&self) -> Vec<u8> {
        // Par morceaux : un flot sans fin laisse la fenêtre répondre.
        self.ecrits.try_iter().take(64).flatten().collect()
    }

    pub fn redimensionner(&self, colonnes: usize, rangs: usize) {
        // SAFETY : la console vit aussi longtemps que `self`.
        unsafe { (self.fonctions.regler)(self.console, coordonnees(colonnes, rangs)) };
    }

    /// Code de fin, quand le programme a fini.
    pub fn fini(&self) -> Option<u32> {
        let p = self.processus.as_raw_handle();
        let mut code = 0;
        // SAFETY : la poignée vit aussi longtemps que `self`.
        unsafe {
            (WaitForSingleObject(p, 0) == 0).then(|| {
                GetExitCodeProcess(p, &mut code);
                code
            })
        }
    }
}

fn lancer_dans(
    console: H,
    commande: &OsStr,
    dossier: &Path,
    plus: &[(&str, &OsStr)],
) -> io::Result<OwnedHandle> {
    let mut commande = large(commande);
    let dossier = large(dossier.as_os_str());
    let environnement = environnement(plus);
    // SAFETY : la liste a la taille que le système demande, alignée ; tout ce
    // qu'elle désigne vit jusqu'après le lancement.
    unsafe {
        let mut taille = 0;
        InitializeProcThreadAttributeList(std::ptr::null_mut(), 1, 0, &mut taille);
        let mut place = vec![0usize; taille.div_ceil(size_of::<usize>()).max(1)];
        let liste = place.as_mut_ptr().cast::<c_void>();
        if InitializeProcThreadAttributeList(liste, 1, 0, &mut taille) == 0 {
            return Err(io::Error::last_os_error());
        }
        let pose = UpdateProcThreadAttribute(
            liste,
            0,
            0x0002_0016,
            console,
            size_of::<H>(),
            std::ptr::null_mut(),
            std::ptr::null_mut(),
        );
        let depart = Depart {
            taille: size_of::<Depart>() as u32,
            reserve: std::ptr::null(),
            bureau: std::ptr::null(),
            titre: std::ptr::null(),
            place: [0; 7],
            // Des flux vides, dits exprès : sinon le programme prendrait ceux
            // de Feron au lieu de sa console.
            options: 0x100,
            montrer: 0,
            reserve2: 0,
            reserve3: std::ptr::null(),
            flux: [std::ptr::null_mut(); 3],
            attributs: liste,
        };
        let mut lance = Lance {
            processus: std::ptr::null_mut(),
            fil: std::ptr::null_mut(),
            numero: 0,
            numero_du_fil: 0,
        };
        let bon = pose != 0
            && CreateProcessW(
                std::ptr::null(),
                commande.as_mut_ptr(),
                std::ptr::null(),
                std::ptr::null(),
                0,
                0x0008_0000 | 0x400,
                environnement.as_ptr().cast(),
                dossier.as_ptr(),
                &depart,
                &mut lance,
            ) != 0;
        let faute = io::Error::last_os_error();
        DeleteProcThreadAttributeList(liste);
        if !bon {
            return Err(faute);
        }
        drop(OwnedHandle::from_raw_handle(lance.fil));
        Ok(OwnedHandle::from_raw_handle(lance.processus))
    }
}

impl Drop for Console {
    fn drop(&mut self) {
        // Fermer la console arrête ses programmes, et peut attendre : un fil
        // s'en charge. L'adresse y passe comme un nombre.
        let (fermer, console) = (self.fonctions.fermer, self.console as usize);
        // SAFETY : plus personne d'autre ne se sert de cette console.
        std::thread::spawn(move || unsafe { fermer(console as H) });
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::terminal::Terminal;
    use std::time::{Duration, Instant};

    #[test]
    fn un_programme_se_croit_dans_un_terminal() {
        let commande = OsStr::new("cmd.exe /d /q /k prompt $G");
        let plus = [("ESSAI_FERON", OsStr::new("été"))];
        let c = Console::lancer(commande, &std::env::temp_dir(), &plus, (60, 10)).unwrap();
        let mut t = Terminal::nouveau(60, 10);
        let debut = Instant::now();
        let mut attendre = |quoi: &str| loop {
            t.ecrire(&c.recevoir());
            c.taper(t.reponse().as_bytes());
            if t.montrer().0.contains(quoi) {
                break;
            }
            assert!(
                debut.elapsed() < Duration::from_secs(30),
                "« {quoi} » absent de :\n{}",
                t.montrer().0
            );
            std::thread::sleep(Duration::from_millis(10));
        };
        attendre(">");
        c.taper("echo [%ESSAI_FERON%]\r".as_bytes());
        attendre("[été]");
        c.redimensionner(90, 12);
        // Taper la suite pendant que `mode` tourne encore la ferait perdre.
        // Le « ^ » empêche de prendre la commande tapée pour sa réponse.
        c.taper(b"mode con & echo ter^mine\r");
        attendre("90");
        attendre("termine");
        assert_eq!(c.fini(), None);
        c.taper(b"exit 7\r");
        while c.fini().is_none() {
            assert!(debut.elapsed() < Duration::from_secs(30));
            std::thread::sleep(Duration::from_millis(10));
        }
        assert_eq!(c.fini(), Some(7));
    }

    #[test]
    fn un_programme_absent_se_dit() {
        let rien = OsStr::new("programme-absent-de-feron.exe");
        assert!(Console::lancer(rien, &std::env::temp_dir(), &[], (60, 10)).is_err());
    }
}
