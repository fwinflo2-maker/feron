//! Arbre syntaxique abstrait. En phase 1, un programme est une suite
//! d'expressions, une par ligne logique.

use crate::erreurs::Etendue;
use std::fmt;

#[derive(Debug, Clone, PartialEq)]
pub struct Expression {
    pub noeud: Noeud,
    /// Endroit à montrer si l'évaluation de ce nœud échoue.
    pub etendue: Etendue,
    /// Hauteur du sous-arbre, bornée par le parser pour que le parcours
    /// récursif ne puisse pas épuiser la pile.
    pub hauteur: usize,
}

#[derive(Debug, Clone, PartialEq)]
pub enum Noeud {
    Entier(i64),
    Decimal(f64),
    Texte(String),
    Booleen(bool),
    Rien,
    Nom(String),
    Unaire(OpUnaire, Box<Expression>),
    Binaire(OpBinaire, Box<Expression>, Box<Expression>),
    /// `a < b < c` : chaque terme n'est évalué qu'une fois.
    Comparaison(Box<Expression>, Vec<(OpComparaison, Etendue, Expression)>),
    Appel(String, Vec<Expression>),
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum OpUnaire {
    Plus,
    Moins,
    Non,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum OpBinaire {
    Plus,
    Moins,
    Fois,
    Divise,
    DiviseEntier,
    Reste,
    Puissance,
    Et,
    Ou,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum OpComparaison {
    Egal,
    Different,
    Inferieur,
    InferieurEgal,
    Superieur,
    SuperieurEgal,
}

impl fmt::Display for OpUnaire {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(match self {
            Self::Plus => "+",
            Self::Moins => "-",
            Self::Non => "non",
        })
    }
}

impl fmt::Display for OpBinaire {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(match self {
            Self::Plus => "+",
            Self::Moins => "-",
            Self::Fois => "*",
            Self::Divise => "/",
            Self::DiviseEntier => "//",
            Self::Reste => "%",
            Self::Puissance => "**",
            Self::Et => "et",
            Self::Ou => "ou",
        })
    }
}

impl fmt::Display for OpComparaison {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(match self {
            Self::Egal => "==",
            Self::Different => "!=",
            Self::Inferieur => "<",
            Self::InferieurEgal => "<=",
            Self::Superieur => ">",
            Self::SuperieurEgal => ">=",
        })
    }
}

impl Expression {
    /// Libellé court du nœud, sans ses enfants.
    pub fn libelle(&self) -> String {
        match &self.noeud {
            Noeud::Entier(n) => n.to_string(),
            Noeud::Decimal(d) => format!("{d:?}"),
            Noeud::Texte(t) => format!("{t:?}"),
            Noeud::Booleen(b) => (if *b { "vrai" } else { "faux" }).to_string(),
            Noeud::Rien => "rien".to_string(),
            Noeud::Nom(n) => n.clone(),
            Noeud::Unaire(op, _) => op.to_string(),
            Noeud::Binaire(op, _, _) => op.to_string(),
            Noeud::Comparaison(_, suites) => suites
                .iter()
                .map(|(op, _, _)| op.to_string())
                .collect::<Vec<_>>()
                .join(" "),
            Noeud::Appel(nom, _) => format!("{nom}()"),
        }
    }

    pub fn enfants(&self) -> Vec<&Expression> {
        match &self.noeud {
            Noeud::Unaire(_, a) => vec![a],
            Noeud::Binaire(_, a, b) => vec![a, b],
            Noeud::Comparaison(a, suites) => std::iter::once(a.as_ref())
                .chain(suites.iter().map(|(_, _, e)| e))
                .collect(),
            Noeud::Appel(_, arguments) => arguments.iter().collect(),
            _ => Vec::new(),
        }
    }

    /// Dessine l'arbre, un nœud par ligne.
    pub fn dessiner(&self) -> String {
        fn suite(e: &Expression, prefixe: &str, sortie: &mut String) {
            let enfants = e.enfants();
            for (i, enfant) in enfants.iter().enumerate() {
                let dernier = i + 1 == enfants.len();
                sortie.push('\n');
                sortie.push_str(prefixe);
                sortie.push_str(if dernier { "└─ " } else { "├─ " });
                sortie.push_str(&enfant.libelle());
                let p = format!("{prefixe}{}", if dernier { "   " } else { "│  " });
                suite(enfant, &p, sortie);
            }
        }
        let mut sortie = self.libelle();
        suite(self, "", &mut sortie);
        sortie
    }
}
