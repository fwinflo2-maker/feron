// Deux exceptions, pour des appels à Windows : `python.rs` laisse Ctrl+C à
// Python, `heure.rs` lit l'heure locale.
#![deny(unsafe_code)]

mod heure;
mod paquets;
mod projet;
mod python;

use feron::commande::{self, signaler};
use feron::monde::{a_besoin_de_python, horloge, lire_ligne};
use feron::{lexer, verification, Contexte};
use std::io::{self, BufWriter, IsTerminal, Write};
use std::path::Path;
use std::process::ExitCode;

const USAGE: &str = "\
Utilisation :
  feron                      ouvre la console interactive
  feron programme.feron      exécute un fichier ; ce qui suit va au programme
  feron -c \"2 + 3 * 4\"       exécute un texte et montre sa valeur
  feron verifier             cherche les erreurs du dossier, sans l'exécuter
  feron verifier essai.feron cherche celles d'un fichier et de ses modules

Projets et bibliothèques Python :
  feron nouveau mon-projet   crée un projet
  feron installer flask      installe une bibliothèque dans le projet
  feron installer            installe tout ce que le projet énumère
  feron python               montre le Python employé

Paquets écrits en Feron :
  feron paquet               montre ceux du projet
  feron paquet nouveau geo   crée un paquet à partager
  feron paquet ajouter ../geo
                             ajoute un paquet : un dossier ou une adresse Git
  feron paquet retirer geo   le retire du projet

Pour comprendre l'interpréteur :
  feron --jetons \"2 + 3\"     montre les jetons produits par le lexer
  feron --arbre \"2 + 3\"      montre l'arbre produit par le parser
  feron --version | --aide";

fn main() -> ExitCode {
    let execution = std::thread::Builder::new()
        .stack_size(feron::PILE)
        .spawn(lancer)
        .map(|fil| fil.join());
    match execution {
        // Un code au-delà de 255 garde sa valeur là où le système le permet.
        Ok(Ok(code)) => std::process::exit(code),
        _ => ExitCode::from(70),
    }
}

/// Contexte d'un programme qui n'a pas besoin de Python.
fn contexte(racine: Option<&Path>) -> Contexte {
    let sortie = io::stdout();
    // Vers un fichier ou un autre programme, écrire par gros blocs est bien
    // plus rapide ; dans un terminal, chaque ligne s'affiche tout de suite.
    let sortie: Box<dyn Write> = if sortie.is_terminal() {
        Box::new(sortie)
    } else {
        Box::new(BufWriter::new(sortie))
    };
    Contexte {
        entree: Some(Box::new(|| lire_ligne(&mut io::stdin().lock()))),
        racine: racine.map(Path::to_path_buf),
        horloge: horloge(heure::decalage),
        ..Contexte::nouveau(sortie)
    }
}

fn lancer() -> i32 {
    let arguments: Vec<String> = std::env::args_os()
        .skip(1)
        .map(|a| a.to_string_lossy().into_owned())
        .collect();
    let arguments: Vec<&str> = arguments.iter().map(String::as_str).collect();
    commander(&arguments)
}

fn commander(arguments: &[&str]) -> i32 {
    match arguments {
        [] => match dans_python(Path::new("."), arguments) {
            Some(code) => code,
            None => commande::console(contexte(None)),
        },
        ["--aide" | "--help" | "-h"] => dire(USAGE),
        ["--version" | "-V"] => dire(concat!("Feron ", env!("CARGO_PKG_VERSION"))),
        ["-c", source, ..] => {
            let ici = Path::new(".");
            if a_besoin_de_python(source, Some(ici), None) {
                if let Some(code) = dans_python(ici, arguments) {
                    return code;
                }
            }
            commande::executer(contexte(Some(ici)), source, "commande", None, true)
        }
        ["nouveau", nom] => projet::nouveau(nom),
        ["installer", paquets @ ..] => projet::installer(paquets),
        ["paquet", suite @ ..] => paquets::commander(suite),
        ["python"] => projet::diagnostic(),
        ["verifier" | "vérifier"] => verifier("."),
        ["verifier" | "vérifier", chemin] if !chemin.starts_with('-') => verifier(chemin),
        ["--jetons", source] => match lexer::decouper(source) {
            Ok(jetons) => {
                let lignes: Vec<String> = jetons
                    .iter()
                    .map(|j| {
                        format!(
                            "{}:{}\t{}\t{}",
                            j.etendue.ligne,
                            j.etendue.colonne,
                            j.genre.famille(),
                            j.genre
                        )
                    })
                    .collect();
                dire(&lignes.join("\n"))
            }
            Err(e) => signaler(&e.afficher(source, "commande")),
        },
        ["--arbre", source] => match feron::analyser(source) {
            Ok(programme) => {
                let arbres: Vec<String> = programme.iter().map(|i| i.arbre().dessiner()).collect();
                dire(&arbres.join("\n"))
            }
            Err(e) => signaler(&e.afficher(source, "commande")),
        },
        [chemin, ..] if !chemin.starts_with('-') => {
            let source = match commande::lire(chemin) {
                Ok(source) => source,
                Err(message) => return signaler(&message),
            };
            let fichier = Path::new(chemin);
            let racine = fichier.parent();
            if a_besoin_de_python(&source, racine, Some(fichier)) {
                if let Some(code) = dans_python(racine.unwrap_or(fichier), arguments) {
                    return code;
                }
            }
            commande::executer(contexte(racine), &source, chemin, Some(fichier), false)
        }
        _ => {
            let _ = signaler(USAGE);
            commande::USAGE
        }
    }
}

/// Exécute la commande dans Python. `None` s'il n'est pas installé : Feron
/// continue alors seul et explique ce qui manque au moment de l'import.
fn dans_python(dossier: &Path, arguments: &[&str]) -> Option<i32> {
    let python = python::trouver(dossier)?;
    let pont = python::pont()?;
    Some(python::remplacer(python::preparer(
        &python, &pont, arguments,
    )))
}

fn verifier(chemin: &str) -> i32 {
    let ici = Path::new(chemin);
    let dossier = match ici.parent() {
        Some(parent) if !ici.is_dir() => parent,
        _ => ici,
    };
    verification::commander(chemin, &|modules| python::trouver(dossier)?.connus(modules))
}

/// Écrit sur la sortie ; un tuyau fermé termine proprement, sans panique.
fn dire(texte: &str) -> i32 {
    match writeln!(io::stdout(), "{texte}") {
        Ok(()) => commande::SUCCES,
        Err(_) => commande::ECHEC,
    }
}
