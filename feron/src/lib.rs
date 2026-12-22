//! Cœur de l'interpréteur Feron (phase 1 : expressions).
//!
//! Le code source traverse quatre étapes :
//! texte → [`lexer`] → jetons → [`parser`] → arbre ([`ast`]) → [`eval`] → valeur.
//! Toutes les étapes signalent leurs problèmes par une [`erreurs::Erreur`].
#![forbid(unsafe_code)]

pub mod ast;
pub mod erreurs;
pub mod eval;
pub mod lexer;
pub mod parser;
pub mod repl;

/// Pile à réserver au fil qui appelle l'interpréteur, en octets.
///
/// Le parser borne la profondeur des arbres ([`parser::HAUTEUR_MAX`]) ; cette
/// taille garantit que l'arbre le plus haut tient, même en mode débogage.
pub const PILE: usize = 64 * 1024 * 1024;

use erreurs::Erreur;
use eval::{Evaluateur, Valeur};
use std::io::Write;

/// Analyse puis exécute un programme complet.
///
/// Renvoie la valeur de la dernière expression, ou `None` si le programme
/// est vide. Une erreur de syntaxe est signalée avant toute exécution.
pub fn executer(source: &str, sortie: &mut dyn Write) -> Result<Option<Valeur>, Erreur> {
    let jetons = lexer::decouper(source)?;
    let programme = parser::analyser(&jetons)?;
    let mut evaluateur = Evaluateur::nouveau(sortie);
    let mut derniere = None;
    for expression in &programme {
        derniere = Some(evaluateur.evaluer(expression)?);
    }
    Ok(derniere)
}
