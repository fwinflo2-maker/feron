//! Les fichiers du projet : les lire sans les abîmer, les parcourir, y
//! chercher un texte.

use feron::fournis::remplacer;
use std::collections::BTreeSet;
use std::path::{Path, PathBuf};
use std::sync::mpsc::{channel, Receiver};
use std::time::SystemTime;

const POIDS_MAX: u64 = 2 << 20;
/// Dossiers que l'on n'écrit pas à la main.
const PASSES: [&str; 8] = [
    ".git",
    ".venv",
    "__pycache__",
    "node_modules",
    "target",
    ".next",
    ".vs",
    "$RECYCLE.BIN",
];
const TROUVES_MAX: usize = 500;

pub struct Lu {
    pub texte: String,
    /// Lignes finies à la manière de Windows, et marque au début du fichier :
    /// l'enregistrement les remet.
    pub crlf: bool,
    pub bom: bool,
    pub date: Option<SystemTime>,
}

pub fn date(chemin: &Path) -> Option<SystemTime> {
    std::fs::metadata(chemin).ok()?.modified().ok()
}

pub fn lire(chemin: &Path) -> Result<Lu, String> {
    let nom = chemin.display();
    let fiche =
        std::fs::metadata(chemin).map_err(|e| format!("impossible de lire « {nom} » ({e})"))?;
    if fiche.len() > POIDS_MAX {
        return Err(format!("« {nom} » dépasse 2 Mo : il n'est pas ouvert"));
    }
    let octets =
        std::fs::read(chemin).map_err(|e| format!("impossible de lire « {nom} » ({e})"))?;
    let texte = String::from_utf8(octets).ok().filter(|t| !t.contains('\0'));
    let texte = texte.ok_or(format!(
        "« {nom} » n'est pas un texte en UTF-8 : l'ouvrir l'abîmerait"
    ))?;
    let (bom, texte) = match texte.strip_prefix('\u{feff}') {
        Some(suite) => (true, suite.to_string()),
        None => (false, texte),
    };
    let crlf = texte.contains("\r\n");
    Ok(Lu {
        texte: texte.replace("\r\n", "\n").replace('\r', "\n"),
        crlf,
        bom,
        date: fiche.modified().ok(),
    })
}

pub fn ecrire(
    chemin: &Path,
    texte: &str,
    crlf: bool,
    bom: bool,
) -> Result<Option<SystemTime>, String> {
    let mut entier = String::from(if bom { "\u{feff}" } else { "" });
    match crlf {
        true => entier.push_str(&texte.replace('\n', "\r\n")),
        false => entier.push_str(texte),
    }
    remplacer(chemin, &entier)
        .map_err(|e| format!("impossible d'enregistrer « {} » ({e})", chemin.display()))?;
    Ok(date(chemin))
}

#[derive(Clone, PartialEq, Debug)]
pub struct Entree {
    pub chemin: PathBuf,
    pub nom: String,
    pub profondeur: usize,
    pub dossier: bool,
    pub ouvert: bool,
}

/// Branche Git où se trouve ce dossier, lue sans lancer Git. Une version
/// détachée se montre par le début de son numéro.
pub fn branche(dossier: &Path) -> Option<String> {
    let git = dossier
        .ancestors()
        .map(|d| d.join(".git"))
        .find(|g| g.exists())?;
    // Dans une copie de travail, « .git » est un fichier qui dit où regarder.
    let git = match git.is_file() {
        true => {
            let ecrit = std::fs::read_to_string(&git).ok()?;
            git.parent()?.join(ecrit.strip_prefix("gitdir:")?.trim())
        }
        false => git,
    };
    let tete = std::fs::read_to_string(git.join("HEAD")).ok()?;
    let tete = tete.trim();
    Some(match tete.strip_prefix("ref: refs/heads/") {
        Some(nom) => nom.to_string(),
        None => tete.chars().take(7).collect(),
    })
}

/// Contenu d'un dossier : les dossiers d'abord, puis les fichiers, par nom.
pub fn contenu(dossier: &Path) -> Vec<(PathBuf, String, bool)> {
    let entrees = std::fs::read_dir(dossier).into_iter().flatten().flatten();
    let mut tous: Vec<_> = entrees
        .map(|e| {
            (
                e.path(),
                e.file_name().to_string_lossy().into_owned(),
                e.path().is_dir(),
            )
        })
        .filter(|(_, nom, _)| !PASSES.contains(&nom.as_str()))
        .collect();
    tous.sort_by_cached_key(|(_, nom, dossier)| (!dossier, nom.to_lowercase()));
    tous
}

pub fn arbre(racine: &Path, deplies: &BTreeSet<PathBuf>) -> Vec<Entree> {
    fn suivre(ici: &Path, deplies: &BTreeSet<PathBuf>, profondeur: usize, tous: &mut Vec<Entree>) {
        for (chemin, nom, dossier) in contenu(ici) {
            if tous.len() >= 1500 {
                return;
            }
            let ouvert = dossier && deplies.contains(&chemin);
            tous.push(Entree {
                chemin: chemin.clone(),
                nom,
                profondeur,
                dossier,
                ouvert,
            });
            if ouvert && profondeur < 24 {
                suivre(&chemin, deplies, profondeur + 1, tous);
            }
        }
    }
    let mut tous = Vec::new();
    suivre(racine, deplies, 0, &mut tous);
    tous
}

/// Tous les fichiers du projet, au plus `max`.
pub fn tous(racine: &Path, max: usize) -> Vec<PathBuf> {
    let mut attente = vec![racine.to_path_buf()];
    let mut trouves = Vec::new();
    while let Some(ici) = attente.pop() {
        for (chemin, _, dossier) in contenu(&ici) {
            // Un raccourci vers un dossier pourrait tourner en rond.
            let lien = chemin
                .symlink_metadata()
                .is_ok_and(|m| m.file_type().is_symlink());
            match dossier {
                true if !lien => attente.push(chemin),
                true => {}
                false => trouves.push(chemin),
            }
            if trouves.len() >= max {
                return trouves;
            }
        }
    }
    trouves
}

#[derive(Clone, Debug, PartialEq)]
pub struct Trouve {
    pub chemin: PathBuf,
    pub place: (usize, usize),
    pub longueur: usize,
    pub extrait: String,
}

/// Cherche dans tout le projet, depuis un autre fil. Abandonner le résultat
/// arrête la recherche.
pub fn chercher(racine: PathBuf, mot: String) -> Receiver<Vec<Trouve>> {
    let (envoi, recu) = channel();
    std::thread::spawn(move || {
        let mut nombre = 0;
        let longueur = mot.chars().count();
        for chemin in tous(&racine, 20_000) {
            let Ok(lu) = lire(&chemin) else { continue };
            let d = ecran::editeur::Document::nouveau(&lu.texte);
            let trouves: Vec<Trouve> = d
                .places(&mot)
                .into_iter()
                .take(TROUVES_MAX - nombre)
                .map(|place| Trouve {
                    chemin: chemin.clone(),
                    place,
                    longueur,
                    extrait: d.ligne(place.0).trim().chars().take(160).collect(),
                })
                .collect();
            nombre += trouves.len();
            if envoi.send(trouves).is_err() || nombre >= TROUVES_MAX {
                return;
            }
        }
    });
    recu
}

/// Un nom que Windows accepte pour un fichier ou un dossier.
pub fn nom_valable(nom: &str) -> Result<(), String> {
    let interdit = |c: char| c.is_control() || "<>:\"/\\|?*".contains(c);
    let base = nom.split('.').next().unwrap_or("").to_uppercase();
    let reserve = matches!(base.as_str(), "CON" | "PRN" | "AUX" | "NUL")
        || (base.len() == 4
            && (base.starts_with("COM") || base.starts_with("LPT"))
            && base.ends_with(|c: char| c.is_ascii_digit()));
    match () {
        () if nom.trim().is_empty() => Err("donnez un nom".into()),
        () if nom.contains(interdit) => Err("un nom ne contient pas < > : \" / \\ | ? *".into()),
        () if reserve || nom.ends_with(['.', ' ']) => {
            Err(format!("Windows refuse le nom « {nom} »"))
        }
        () => Ok(()),
    }
}
