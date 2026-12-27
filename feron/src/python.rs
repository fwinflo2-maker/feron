//! Recherche de Python et lancement du programme à l'intérieur.
//!
//! Feron n'a besoin de Python que pour ses bibliothèques. La commande `feron`
//! lance alors le Python du projet, qui charge le pont, un fichier placé à
//! côté de l'exécutable.

use feron::commande::signaler;
use std::collections::{BTreeSet, HashSet};
use std::ffi::OsString;
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};

/// Version la plus ancienne que le pont sait charger.
pub const VERSION_MINIMALE: &str = "3.9";

const AMORCE: &str = r#"
import sys
if sys.path and sys.path[0] == "":
    del sys.path[0]
def refuser(raison):
    sys.stderr.write("Erreur de Python : " + raison + "\n   = python : " + sys.executable + "\n   = aide : choisissez-en un autre avec la variable FERON_PYTHON\n")
    sys.exit(1)
if sys.version_info < (3, 9):
    refuser("Feron demande Python 3.9 ou plus récent, celui-ci est en %d.%d" % sys.version_info[:2])
if sys.implementation.name != "cpython":
    refuser("les bibliothèques demandent CPython, celui-ci est " + sys.implementation.name)
if not getattr(sys, "_is_gil_enabled", lambda: True)():
    refuser("la version sans verrou global de Python n'est pas prise en charge")
import importlib.machinery, importlib.util, os
# Des bibliothèques comme TensorFlow demandent un composant de Microsoft plus
# récent que celui de Windows ; l'installateur le place à côté du pont.
ici = os.path.dirname(sys.argv[1])
if os.name == "nt" and os.path.isfile(os.path.join(ici, "msvcp140_1.dll")):
    os.add_dll_directory(ici)
    os.environ["PATH"] = ici + os.pathsep + os.environ.get("PATH", "")
try:
    nom = importlib.machinery.ExtensionFileLoader("_feron", sys.argv[1])
    module = importlib.util.module_from_spec(importlib.util.spec_from_file_location("_feron", sys.argv[1], loader=nom))
    sys.modules["_feron"] = module
    nom.exec_module(module)
except ImportError as e:
    refuser("le pont ne se charge pas (" + str(e) + ")")
sys.exit(module.lancer(sys.argv[2:]))
"#;

/// Écrit ceux des modules demandés que Python trouve. Dans le doute, un module
/// compte comme trouvé.
const RECHERCHE: &str = r#"
import sys
if sys.path and sys.path[0] == "":
    del sys.path[0]
from importlib.util import find_spec
sys.stdout.reconfigure(encoding="utf-8")
for nom in sys.argv[1:]:
    try:
        trouve = find_spec(nom) is not None
    except Exception:
        trouve = True
    if trouve:
        print(nom)
"#;

/// Un interpréteur Python et ce qu'il faut écrire après son nom.
pub struct Python {
    pub executable: PathBuf,
    options: &'static [&'static str],
    /// D'où il vient, pour `feron python`.
    pub origine: &'static str,
}

impl Python {
    pub fn commande(&self) -> Command {
        let mut c = Command::new(&self.executable);
        c.args(self.options);
        if std::env::var_os("PYTHONUTF8").is_none() {
            // Un fichier s'ouvre en UTF-8 sur tous les systèmes.
            c.env("PYTHONUTF8", "1");
        }
        c
    }

    /// Sortie d'un petit programme Python, ou `None` s'il échoue.
    pub fn demander(&self, programme: &str) -> Option<String> {
        let sortie = self
            .commande()
            .args(["-I", "-c", programme])
            .stdin(Stdio::null())
            .output()
            .ok()?;
        let texte = String::from_utf8_lossy(&sortie.stdout).trim().to_string();
        sortie.status.success().then_some(texte)
    }

    /// Modules que Python sait trouver parmi ceux-ci. Il les cherche sans les
    /// exécuter.
    pub fn connus(&self, modules: &BTreeSet<String>) -> Option<HashSet<String>> {
        // Sans l'option -I : elle cacherait les bibliothèques installées pour
        // l'utilisateur, que le programme voit.
        let sortie = self
            .commande()
            .args(["-c", RECHERCHE])
            .args(modules)
            .stdin(Stdio::null())
            .stderr(Stdio::null())
            .output()
            .ok()?;
        let texte = String::from_utf8(sortie.stdout).ok()?;
        let trouves = texte.lines().map(str::to_string).collect();
        sortie.status.success().then_some(trouves)
    }
}

/// Emplacement de Python dans un environnement virtuel.
pub fn dans_environnement(dossier: &Path) -> PathBuf {
    if cfg!(windows) {
        dossier.join("Scripts").join("python.exe")
    } else {
        dossier.join("bin").join("python")
    }
}

/// Python que l'utilisateur impose.
pub fn choisi() -> Option<Python> {
    let mut python = exact(variable("FERON_PYTHON")?.into());
    python.origine = "variable FERON_PYTHON";
    Some(python)
}

/// L'interpréteur placé à cet endroit.
pub fn exact(executable: PathBuf) -> Python {
    Python {
        executable,
        options: &[],
        origine: "dossier .venv du projet",
    }
}

/// Python du projet qui contient `dossier`, sinon celui de Feron ou de
/// l'ordinateur.
pub fn trouver(dossier: &Path) -> Option<Python> {
    let python = |executable: PathBuf, origine| {
        executable.is_file().then_some(Python {
            executable,
            options: &[],
            origine,
        })
    };
    if let Some(choisi) = choisi() {
        return Some(choisi);
    }
    let dossier = std::path::absolute(dossier).unwrap_or_else(|_| dossier.into());
    dossier
        .ancestors()
        .find_map(|d| {
            python(
                dans_environnement(&d.join(".venv")),
                "dossier .venv du projet",
            )
        })
        .or_else(|| {
            let actif = variable("VIRTUAL_ENV")?;
            python(dans_environnement(Path::new(&actif)), "environnement actif")
        })
        .or_else(installe)
}

/// Python qui peut chercher des modules sans lancer un programme reçu avec le
/// projet : ouvrir ou vérifier un fichier ne doit rien exécuter. Un `.venv`
/// trouvé sur le disque n'est donc pas lancé, sauf si l'utilisateur l'a activé.
/// `None` si le projet en a un : ses bibliothèques ne se voient que de lui.
pub fn sans_le_projet(dossier: &Path) -> Option<Python> {
    if let Some(choisi) = choisi() {
        return Some(choisi);
    }
    if let Some(actif) = variable("VIRTUAL_ENV") {
        let executable = dans_environnement(Path::new(&actif));
        if executable.is_file() {
            return Some(exact(executable));
        }
    }
    let dossier = std::path::absolute(dossier).unwrap_or_else(|_| dossier.into());
    let le_sien = dossier
        .ancestors()
        .any(|d| dans_environnement(&d.join(".venv")).is_file());
    if le_sien {
        return None;
    }
    installe()
}

fn variable(nom: &str) -> Option<OsString> {
    std::env::var_os(nom).filter(|v| !v.is_empty())
}

/// Python livré avec Feron, dans le dossier `python` placé à côté de la
/// commande. Il passe avant celui de l'ordinateur : le pont a été essayé avec
/// lui, et un projet se comporte pareil sur toutes les machines.
fn fourni() -> Option<Python> {
    let dossier = dossier_de_feron()?.join("python");
    let mut python = exact(if cfg!(windows) {
        dossier.join("python.exe")
    } else {
        dossier.join("bin").join("python3")
    });
    python.origine = "fourni avec Feron";
    python.executable.is_file().then_some(python)
}

/// Dossier de la commande `feron`. Un raccourci dans /usr/local/bin mène au
/// vrai dossier.
fn dossier_de_feron() -> Option<PathBuf> {
    let executable = std::env::current_exe().ok()?;
    let executable = executable.canonicalize().unwrap_or(executable);
    Some(ordinaire(executable.parent()?.into()))
}

/// Python fourni avec Feron, sinon celui de l'ordinateur.
pub fn installe() -> Option<Python> {
    fourni().or_else(sur_l_ordinateur)
}

/// Python installé sur l'ordinateur.
fn sur_l_ordinateur() -> Option<Python> {
    let mut douteux = Vec::new();
    for nom in if cfg!(windows) {
        ["python.exe", "python3.exe"]
    } else {
        ["python3", "python"]
    } {
        for dossier in std::env::split_paths(&variable("PATH").unwrap_or_default()) {
            let executable = dossier.join(nom);
            // Windows place ici un faux Python, qui ouvre sa boutique.
            let boutique = dossier.ends_with("WindowsApps");
            if boutique && executable.symlink_metadata().is_ok() {
                douteux.push(executable);
            } else if !boutique && executable.is_file() {
                return Some(Python {
                    executable,
                    options: &[],
                    origine: "installé sur l'ordinateur",
                });
            }
        }
    }
    if !cfg!(windows) {
        return None;
    }
    let mut candidats = Vec::new();
    if let Some(executable) = sans_path() {
        candidats.push((executable, &[] as &'static [&'static str]));
    }
    candidats.push(("py.exe".into(), &["-3"]));
    candidats.extend(douteux.into_iter().map(|e| (e, &[] as &[&str])));
    candidats
        .into_iter()
        .map(|(executable, options)| Python {
            executable,
            options,
            origine: "installé sur l'ordinateur",
        })
        .find(|p| p.demander("print(1)").as_deref() == Some("1"))
}

/// Le Python le plus récent du dossier où python.org l'installe sans toucher
/// à la variable PATH.
fn sans_path() -> Option<PathBuf> {
    let dossier = Path::new(&variable("LOCALAPPDATA")?)
        .join("Programs")
        .join("Python");
    std::fs::read_dir(dossier)
        .ok()?
        .flatten()
        .filter_map(|e| {
            let nom = e.file_name().into_string().ok()?;
            // « Python313 » ; les variantes « -32 » et « t » sont écartées.
            let version: u32 = nom.strip_prefix("Python")?.parse().ok()?;
            let executable = e.path().join("python.exe");
            executable.is_file().then_some((version, executable))
        })
        .max_by_key(|(version, _)| *version)
        .map(|(_, executable)| executable)
}

/// Fichier du pont, à côté de l'exécutable.
pub fn pont() -> Option<PathBuf> {
    if let Some(choisi) = variable("FERON_PONT") {
        return Some(choisi.into());
    }
    let nom = if cfg!(windows) {
        "_feron.pyd"
    } else {
        "_feron.abi3.so"
    };
    let fichier = dossier_de_feron()?.join(nom);
    fichier.is_file().then_some(fichier)
}

/// Retire le préfixe `\\?\` que Python n'attend pas dans un chemin.
pub fn ordinaire(chemin: PathBuf) -> PathBuf {
    match chemin.to_str().and_then(|c| c.strip_prefix(r"\\?\")) {
        Some(court) if !court.starts_with("UNC") => court.into(),
        _ => chemin,
    }
}

/// Commande qui exécute `feron arguments...` dans Python.
pub fn preparer(python: &Python, pont: &Path, arguments: &[&str]) -> Command {
    let mut c = python.commande();
    c.arg("-c").arg(AMORCE).arg(pont).args(arguments);
    c
}

/// Exécute la commande à la place de celle-ci et rend son code de sortie.
pub fn remplacer(mut commande: Command) -> i32 {
    #[cfg(unix)]
    let resultat: std::io::Result<i32> = {
        use std::os::unix::process::CommandExt;
        Err(commande.exec())
    };
    #[cfg(not(unix))]
    let resultat = {
        laisser_ctrl_c_a_python();
        commande.spawn().and_then(|mut enfant| {
            #[cfg(windows)]
            lier(&enfant);
            let statut = enfant.wait()?;
            Ok(statut.code().unwrap_or(feron::commande::ECHEC))
        })
    };
    resultat.unwrap_or_else(|cause| {
        let nom = commande.get_program().to_string_lossy();
        signaler(&format!(
            "Erreur de Python : impossible de lancer « {nom} » ({cause})\n   = aide : la commande « feron python » montre ce qui est installé"
        ))
    })
}

/// Python s'arrête avec cette commande, même si on la tue : sans cela, un service
/// resterait ouvert sans que rien ne le montre. Les programmes que Python lance
/// ne sont pas concernés. Si Windows refuse, tout marche comme avant.
#[cfg(windows)]
#[allow(unsafe_code)]
fn lier(enfant: &std::process::Child) {
    use std::ffi::c_void;
    use std::os::windows::io::AsRawHandle;

    // JOBOBJECT_EXTENDED_LIMIT_INFORMATION
    #[repr(C)]
    #[derive(Default)]
    struct Limites {
        temps: [i64; 2],
        drapeaux: u32,
        memoire_vive: [usize; 2],
        processus: u32,
        affinite: usize,
        priorites: [u32; 2],
        echanges: [u64; 6],
        memoire: [usize; 4],
    }
    const LIMITES_ETENDUES: i32 = 9;
    const ARRETER_A_LA_FERMETURE: u32 = 0x2000;
    const LAISSER_LES_DESCENDANTS: u32 = 0x1000;

    #[link(name = "kernel32")]
    extern "system" {
        fn CreateJobObjectW(securite: *const c_void, nom: *const u16) -> *mut c_void;
        fn SetInformationJobObject(
            groupe: *mut c_void,
            genre: i32,
            limites: *const Limites,
            taille: u32,
        ) -> i32;
        fn AssignProcessToJobObject(groupe: *mut c_void, processus: *mut c_void) -> i32;
    }

    let limites = Limites {
        drapeaux: ARRETER_A_LA_FERMETURE | LAISSER_LES_DESCENDANTS,
        ..Limites::default()
    };
    // SAFETY : `limites` a la forme attendue et vit pendant l'appel ; le processus
    // est encore tenu par `enfant`. Le groupe n'est jamais fermé ici : Windows le
    // ferme à la fin de cette commande, ce qui arrête Python.
    unsafe {
        let groupe = CreateJobObjectW(std::ptr::null(), std::ptr::null());
        if !groupe.is_null()
            && SetInformationJobObject(
                groupe,
                LIMITES_ETENDUES,
                &limites,
                std::mem::size_of::<Limites>() as u32,
            ) != 0
        {
            AssignProcessToJobObject(groupe, enfant.as_raw_handle());
        }
    }
}

/// Windows envoie Ctrl+C aux deux programmes. Python doit s'arrêter
/// proprement, et celui-ci l'attendre au lieu de disparaître avant lui.
#[cfg(windows)]
#[allow(unsafe_code)]
fn laisser_ctrl_c_a_python() {
    #[link(name = "kernel32")]
    extern "system" {
        fn SetConsoleCtrlHandler(
            fonction: Option<extern "system" fn(u32) -> i32>,
            ajouter: i32,
        ) -> i32;
    }
    extern "system" fn ignorer(evenement: u32) -> i32 {
        // 0 : Ctrl+C, 1 : Ctrl+Pause. La fermeture de la fenêtre reste active.
        i32::from(evenement <= 1)
    }
    // SAFETY : `ignorer` ne touche à aucune donnée et existe jusqu'à la fin.
    unsafe { SetConsoleCtrlHandler(Some(ignorer), 1) };
}

#[cfg(all(not(unix), not(windows)))]
fn laisser_ctrl_c_a_python() {}
