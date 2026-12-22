#![forbid(unsafe_code)]

use feron::{lexer, parser, repl};
use std::io::{self, Write};
use std::process::ExitCode;

const USAGE: &str = "\
Utilisation :
  feron                      ouvre la console interactive
  feron programme.feron      exécute un fichier
  feron -c \"2 + 3 * 4\"       évalue un texte et montre sa valeur
  feron --jetons \"2 + 3\"     montre les jetons produits par le lexer
  feron --arbre \"2 + 3\"      montre l'arbre produit par le parser
  feron --version | --aide";

fn main() -> ExitCode {
    let execution = std::thread::Builder::new()
        .stack_size(feron::PILE)
        .spawn(lancer)
        .map(|fil| fil.join());
    match execution {
        Ok(Ok(code)) => code,
        _ => ExitCode::from(70),
    }
}

fn lancer() -> ExitCode {
    let arguments: Vec<String> = std::env::args_os()
        .skip(1)
        .map(|a| a.to_string_lossy().into_owned())
        .collect();
    let arguments: Vec<&str> = arguments.iter().map(String::as_str).collect();
    let mut sortie = io::stdout().lock();

    match arguments.as_slice() {
        [] => match repl::lancer(&mut io::stdin().lock(), &mut sortie) {
            Ok(()) => ExitCode::SUCCESS,
            Err(_) => ExitCode::FAILURE,
        },
        ["--aide" | "--help" | "-h"] => dire(&mut sortie, USAGE),
        ["--version" | "-V"] => dire(
            &mut sortie,
            concat!("Feron ", env!("CARGO_PKG_VERSION"), " (phase 1)"),
        ),
        ["-c", source] => executer(source, "commande", true, &mut sortie),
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
                dire(&mut sortie, &lignes.join("\n"))
            }
            Err(e) => signaler(&e.afficher(source, "commande")),
        },
        ["--arbre", source] => {
            match lexer::decouper(source).and_then(|jetons| parser::analyser(&jetons)) {
                Ok(programme) => {
                    let arbres: Vec<String> = programme.iter().map(|e| e.dessiner()).collect();
                    dire(&mut sortie, &arbres.join("\n"))
                }
                Err(e) => signaler(&e.afficher(source, "commande")),
            }
        }
        [chemin] if !chemin.starts_with('-') => match std::fs::read(chemin) {
            Ok(octets) => match String::from_utf8(octets) {
                Ok(source) => executer(&source, chemin, false, &mut sortie),
                Err(_) => signaler(&format!(
                    "Erreur de fichier : « {chemin} » n'est pas encodé en UTF-8"
                )),
            },
            Err(cause) => signaler(&format!(
                "Erreur de fichier : impossible de lire « {chemin} » ({cause})"
            )),
        },
        _ => {
            let _ = signaler(USAGE);
            ExitCode::from(2)
        }
    }
}

fn executer(source: &str, origine: &str, montrer: bool, sortie: &mut dyn Write) -> ExitCode {
    match feron::executer(source, sortie) {
        Ok(Some(valeur)) if montrer && valeur != feron::eval::Valeur::Rien => {
            dire(sortie, &valeur.representation())
        }
        Ok(_) => ExitCode::SUCCESS,
        Err(erreur) => signaler(&erreur.afficher(source, origine)),
    }
}

/// Écrit sur la sortie ; un tuyau fermé termine proprement, sans panique.
fn dire(sortie: &mut dyn Write, texte: &str) -> ExitCode {
    match writeln!(sortie, "{texte}") {
        Ok(()) => ExitCode::SUCCESS,
        Err(_) => ExitCode::FAILURE,
    }
}

fn signaler(texte: &str) -> ExitCode {
    // Si même la sortie d'erreur est fermée, il ne reste que le code retour.
    let _ = writeln!(io::stderr(), "{texte}");
    ExitCode::FAILURE
}
