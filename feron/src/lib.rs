//! Cœur de l'interpréteur Feron.
//!
//! Le code source traverse cinq étapes :
//! texte → [`lexer`] → jetons → [`parser`] → arbre ([`ast`]) → [`portee`]
//! (emplacement des variables) → [`eval`] → effets et valeur.
//! Toutes les étapes signalent leurs problèmes par une [`erreurs::Erreur`].
#![forbid(unsafe_code)]

pub mod ast;
pub mod erreurs;
pub mod eval;
pub mod internes;
pub mod lexer;
pub mod parser;
pub mod portee;
pub mod repl;
pub mod valeurs;

/// Pile à réserver au fil qui appelle l'interpréteur, en octets.
///
/// Le parser borne la hauteur des arbres ([`parser::HAUTEUR_MAX`]) et
/// l'évaluateur borne les appels imbriqués ; cette taille garantit que les
/// deux limites tiennent, même en mode débogage. Le système ne donne la
/// mémoire qu'au fur et à mesure de son utilisation.
pub const PILE: usize = 512 * 1024 * 1024;

use erreurs::Erreur;
use eval::Evaluateur;
use portee::Globales;
use std::io::{BufRead, Write};
use valeurs::Valeur;

/// Ce que le programme peut utiliser du monde extérieur.
pub struct Contexte<'s> {
    pub sortie: &'s mut dyn Write,
    /// Source des réponses à `demander` ; `None` s'il n'y a pas de clavier.
    pub entree: Option<&'s mut dyn BufRead>,
    /// Nombre de tours de boucle et d'appels avant un arrêt forcé.
    pub tours_max: u64,
}

impl<'s> Contexte<'s> {
    /// Un contexte sans clavier ni limite de durée.
    pub fn nouveau(sortie: &'s mut dyn Write) -> Self {
        Self {
            sortie,
            entree: None,
            tours_max: u64::MAX,
        }
    }
}

/// Variables et fonctions connues, d'une exécution à la suivante.
#[derive(Default)]
pub struct Session {
    globales: Globales,
}

impl Session {
    /// Analyse puis exécute un programme complet.
    ///
    /// Renvoie la valeur de la dernière instruction si c'est une expression.
    /// Une erreur de syntaxe est signalée avant toute exécution.
    pub fn executer(
        &mut self,
        source: &str,
        contexte: Contexte<'_>,
    ) -> Result<Option<Valeur>, Erreur> {
        self.executer_arbre(analyser(source)?, source, contexte)
    }

    /// Exécute un programme déjà analysé, dont le texte est `source`.
    pub fn executer_arbre(
        &mut self,
        mut programme: ast::Bloc,
        source: &str,
        contexte: Contexte<'_>,
    ) -> Result<Option<Valeur>, Erreur> {
        portee::resoudre(&mut programme, &source.into(), &mut self.globales);
        Evaluateur::nouveau(contexte, &mut self.globales).programme(&programme)
    }
}

/// Transforme un texte en arbre, sans rien exécuter.
pub fn analyser(source: &str) -> Result<ast::Bloc, Erreur> {
    parser::analyser(&lexer::decouper(source)?)
}

/// Exécute un programme isolé.
pub fn executer(source: &str, sortie: &mut dyn Write) -> Result<Option<Valeur>, Erreur> {
    Session::default().executer(source, Contexte::nouveau(sortie))
}
