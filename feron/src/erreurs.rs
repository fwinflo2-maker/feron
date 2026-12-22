//! Erreurs du langage : ligne, colonne, extrait du code et explication.

use std::fmt;

/// Portion du code source. Lignes et colonnes commencent à 1 et les colonnes
/// se comptent en caractères, pas en octets.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Etendue {
    pub ligne: usize,
    pub colonne: usize,
    /// Nombre de caractères à souligner.
    pub longueur: usize,
}

impl Etendue {
    pub fn nouvelle(ligne: usize, colonne: usize, longueur: usize) -> Self {
        Self {
            ligne,
            colonne,
            longueur,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Genre {
    Lexicale,
    Syntaxe,
    Type,
    Nom,
    Calcul,
    Sortie,
}

impl fmt::Display for Genre {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(match self {
            Genre::Lexicale => "Erreur de lecture",
            Genre::Syntaxe => "Erreur de syntaxe",
            Genre::Type => "Erreur de type",
            Genre::Nom => "Erreur de nom",
            Genre::Calcul => "Erreur de calcul",
            Genre::Sortie => "Erreur d'affichage",
        })
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Erreur {
    pub genre: Genre,
    pub message: String,
    pub aide: Option<String>,
    pub etendue: Etendue,
    /// Vrai quand la suite du texte pourrait corriger l'erreur (parenthèse
    /// encore ouverte) : la console demande alors une ligne de plus.
    pub incomplet: bool,
}

impl Erreur {
    pub fn nouvelle(genre: Genre, message: impl Into<String>, etendue: Etendue) -> Self {
        Self {
            genre,
            message: message.into(),
            aide: None,
            etendue,
            incomplet: false,
        }
    }

    pub fn avec_aide(mut self, aide: impl Into<String>) -> Self {
        self.aide = Some(aide.into());
        self
    }

    pub fn incomplete(mut self) -> Self {
        self.incomplet = true;
        self
    }

    /// Met l'erreur en forme avec l'extrait du code concerné.
    pub fn afficher(&self, source: &str, origine: &str) -> String {
        let Etendue {
            ligne,
            colonne,
            longueur,
        } = self.etendue;
        let texte = source
            .strip_prefix('\u{feff}')
            .unwrap_or(source)
            .split('\n')
            .nth(ligne - 1)
            .unwrap_or("")
            .trim_end_matches('\r');
        // Une ligne démesurée est réduite à une fenêtre autour de l'erreur.
        const LARGEUR: usize = 100;
        let debut = if colonne > LARGEUR {
            colonne - LARGEUR / 2
        } else {
            1
        };
        let extrait: String = texte
            .chars()
            .skip(debut - 1)
            .take(LARGEUR)
            .map(|c| if c.is_control() { ' ' } else { c })
            .collect();
        let decalage = colonne - debut;
        let disponible = extrait.chars().count().saturating_sub(decalage).max(1);
        let marge = " ".repeat(ligne.to_string().len());
        let mut rendu = format!(
            "{} : {}\n{marge} --> {origine}, ligne {ligne}, colonne {colonne}\n{marge} |\n{ligne} | {extrait}\n{marge} | {}{}",
            self.genre,
            self.message,
            " ".repeat(decalage),
            "^".repeat(longueur.clamp(1, disponible)),
        );
        if let Some(aide) = &self.aide {
            rendu.push_str(&format!("\n{marge} = aide : {aide}"));
        }
        rendu
    }
}
