//! Exécution d'un fichier ou d'un texte depuis la ligne de commande, avec ou
//! sans Python.

use crate::erreurs::{Erreur, Genre};
use crate::{repl, Contexte, Session};
use std::io::{self, Write};
use std::path::Path;

/// Codes de sortie de la commande `feron`.
pub const SUCCES: i32 = 0;
pub const ECHEC: i32 = 1;
/// Commande mal écrite.
pub const USAGE: i32 = 2;
/// Programme arrêté par Ctrl+C.
const INTERROMPU: i32 = 130;

/// Exécute `source`. `montrer` écrit la valeur de la dernière expression.
pub fn executer(
    contexte: Contexte,
    source: &str,
    origine: &str,
    fichier: Option<&Path>,
    montrer: bool,
) -> i32 {
    let mut session = Session::nouvelle(contexte);
    if let Some(fichier) = fichier {
        session.programme(fichier);
    }
    let resultat = session.preparer(fichier);
    let resultat =
        resultat
            .and_then(|()| session.executer(source))
            .and_then(|valeur| match valeur {
                Some(v) if montrer && !v.est_rien() => session.representation(&v).map(Some),
                _ => Ok(None),
            });
    if let Ok(Some(texte)) = &resultat {
        if session.ecrire(&format!("{texte}\n")).is_err() {
            return ECHEC;
        }
    }
    // Ce qui est affiché avant une erreur doit apparaître avant elle.
    if session.vider_la_sortie().is_err() {
        return ECHEC;
    }
    if let Some(profil) = &session.monde().profil {
        signaler(&profil.borrow().bilan());
    }
    let code = match resultat {
        Ok(_) => SUCCES,
        Err(erreur) => {
            if let (Some(pont), true) = (&session.monde().pont, trace_demandee()) {
                pont.montrer_trace(&erreur);
            }
            conclure(&erreur, source, origine)
        }
    };
    session.abandonner();
    code
}

/// `FERON_TRACE=1` ajoute aux erreurs la trace complète de Python.
fn trace_demandee() -> bool {
    std::env::var_os("FERON_TRACE").is_some_and(|v| !v.is_empty() && v != "0")
}

/// Lance la console interactive.
pub fn console(contexte: Contexte) -> i32 {
    let mut session = Session::nouvelle(contexte);
    if let Err(erreur) = session.preparer(None) {
        return signaler(&erreur.message);
    }
    match repl::lancer(&mut session) {
        Ok(code) => code,
        Err(_) => ECHEC,
    }
}

/// Montre l'erreur, sauf si c'est un appel à `quitter`.
fn conclure(erreur: &Erreur, source: &str, origine: &str) -> i32 {
    if let Some(code) = erreur.code_de_sortie() {
        return i32::try_from(code).unwrap_or(ECHEC);
    }
    signaler(&erreur.afficher(source, origine));
    if erreur.genre == Genre::Interruption {
        INTERROMPU
    } else {
        ECHEC
    }
}

pub fn signaler(texte: &str) -> i32 {
    // Si même la sortie d'erreur est fermée, il ne reste que le code retour.
    let _ = writeln!(io::stderr(), "{texte}");
    ECHEC
}

/// Lit le texte d'un programme, ou explique pourquoi c'est impossible.
pub fn lire(chemin: &str) -> Result<String, String> {
    let octets = std::fs::read(chemin).map_err(|cause| {
        format!("Erreur de fichier : impossible de lire « {chemin} » ({cause})")
    })?;
    String::from_utf8(octets)
        .map_err(|_| format!("Erreur de fichier : « {chemin} » n'est pas encodé en UTF-8"))
}
