//! Erreurs du langage : ligne, colonne, extrait du code et explication.

use crate::ast::Source;
use crate::valeurs::Valeur;
use std::fmt;
use std::rc::Rc;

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

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Genre {
    Lexicale,
    Syntaxe,
    Type,
    Nom,
    Calcul,
    /// Rang hors d'une liste ou clé absente d'un dictionnaire.
    Acces,
    /// Attribut ou méthode absents d'un objet.
    Attribut,
    Import,
    Fichier,
    /// Bon type, mais contenu inutilisable.
    Valeur,
    /// Taille ou profondeur que l'interpréteur refuse de dépasser.
    Limite,
    /// Condition d'un `exige` ou d'un `garantit` non remplie.
    Contrat,
    /// Erreur signalée par le programme lui-même, avec échouer(...).
    Programme,
    /// Exception d'une bibliothèque Python sans équivalent en Feron.
    Python,
    /// Erreur d'une bibliothèque JavaScript, Java, PHP, Ruby, C# ou C.
    Langage,
    /// Exécution arrêtée de l'extérieur ; `sauf` ne la rattrape pas.
    Interruption,
    Sortie,
    /// Rien n'empêche le programme de s'exécuter : `feron verifier` seul le dit.
    Avertissement,
}

impl fmt::Display for Genre {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(match self {
            Genre::Lexicale => "Erreur de lecture",
            Genre::Syntaxe => "Erreur de syntaxe",
            Genre::Type => "Erreur de type",
            Genre::Nom => "Erreur de nom",
            Genre::Calcul => "Erreur de calcul",
            Genre::Acces => "Erreur d'accès",
            Genre::Attribut => "Erreur d'attribut",
            Genre::Import => "Erreur d'import",
            Genre::Fichier => "Erreur de fichier",
            Genre::Python => "Erreur Python",
            Genre::Langage => "Erreur de langage",
            Genre::Valeur => "Erreur de valeur",
            Genre::Limite => "Limite atteinte",
            Genre::Contrat => "Contrat rompu",
            Genre::Programme => "Erreur signalée",
            Genre::Interruption => "Programme interrompu",
            Genre::Sortie => "Erreur d'affichage",
            Genre::Avertissement => "Avertissement",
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
    /// Présente dès que l'erreur est sortie d'une fonction. Elle est rangée à
    /// part : l'erreur reste petite, et chaque appel prend moins de pile.
    pub trace: Option<Box<Trace>>,
    pub exception: Option<Box<Exception>>,
}

/// L'objet qui accompagne une erreur : celui donné à `échouer`, ou une
/// exception Python.
#[derive(Debug, Clone)]
pub struct Exception {
    pub valeur: Valeur,
    /// Nom de la classe Python, montré avec l'erreur.
    pub python: Option<String>,
}

impl PartialEq for Exception {
    fn eq(&self, autre: &Self) -> bool {
        self.python == autre.python && self.valeur.representation() == autre.valeur.representation()
    }
}

impl Eq for Exception {}

#[derive(Debug, Clone)]
pub struct Trace {
    /// Texte où se trouve l'erreur : il diffère du programme en cours pour
    /// une fonction écrite plus tôt dans la console, par exemple.
    source: Rc<Source>,
    /// Fonctions traversées, de la plus proche à la plus lointaine, avec la
    /// ligne de chaque appel. Seules les premières sont gardées.
    pub appels: Vec<(Rc<str>, usize)>,
    pub omis: usize,
}

impl PartialEq for Trace {
    fn eq(&self, autre: &Self) -> bool {
        self.appels == autre.appels && self.omis == autre.omis
    }
}

impl Eq for Trace {}

impl Erreur {
    pub fn nouvelle(genre: Genre, message: impl Into<String>, etendue: Etendue) -> Self {
        Self {
            genre,
            message: message.into(),
            aide: None,
            etendue,
            incomplet: false,
            trace: None,
            exception: None,
        }
    }

    /// Erreur dont l'endroit sera précisé par [`Erreur::situer`].
    pub fn ailleurs(genre: Genre, message: impl Into<String>) -> Self {
        Self::nouvelle(genre, message, Etendue::nouvelle(0, 0, 0))
    }

    /// Donne un endroit à une erreur qui n'en a pas encore.
    pub fn situer(&mut self, etendue: Etendue) {
        if self.etendue.ligne == 0 {
            self.etendue = etendue;
        }
    }

    pub fn avec_exception(mut self, valeur: Valeur, python: Option<String>) -> Self {
        self.exception = Some(Box::new(Exception { valeur, python }));
        self
    }

    /// Code demandé par `quitter`, si l'erreur vient de là.
    pub fn code_de_sortie(&self) -> Option<i64> {
        match (self.genre, &self.exception) {
            (Genre::Interruption, Some(e)) => match e.valeur {
                Valeur::Entier(code) => Some(code),
                _ => None,
            },
            _ => None,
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

    /// Note que l'erreur est sortie d'une fonction.
    pub fn traverser(&mut self, fonction: &Rc<str>, source: &Rc<Source>, ligne: usize) {
        const GARDES: usize = 4;
        let trace = self.trace_dans(source);
        if trace.appels.len() < GARDES {
            trace.appels.push((fonction.clone(), ligne));
        } else {
            trace.omis += 1;
        }
    }

    /// Donne au dernier appel noté le nom que le programme a écrit : pour créer
    /// un objet, c'est celui de sa classe.
    pub(crate) fn nommer_l_appel(&mut self, interne: &str, ecrit: &Rc<str>) {
        let dernier = self.trace.as_mut().and_then(|t| t.appels.last_mut());
        if let Some((nom, _)) = dernier.filter(|(nom, _)| **nom == *interne) {
            *nom = ecrit.clone();
        }
    }

    /// Note le texte où se trouve l'erreur, s'il n'est pas déjà connu.
    pub fn trace_dans(&mut self, source: &Rc<Source>) -> &mut Trace {
        self.trace.get_or_insert_with(|| {
            Box::new(Trace {
                source: source.clone(),
                appels: Vec::new(),
                omis: 0,
            })
        })
    }

    /// Remet la trace d'une erreur arrivée d'une tâche.
    pub(crate) fn avec_trace(
        mut self,
        source: Rc<Source>,
        appels: Vec<(Rc<str>, usize)>,
        omis: usize,
    ) -> Self {
        self.trace = Some(Box::new(Trace {
            source,
            appels,
            omis,
        }));
        self
    }

    /// Texte où se trouve l'erreur, si elle est sortie d'une fonction.
    pub(crate) fn source(&self) -> Option<&Rc<Source>> {
        self.trace.as_ref().map(|t| &t.source)
    }

    /// Met l'erreur en forme avec l'extrait du code concerné.
    pub fn afficher(&self, source: &str, origine: &str) -> String {
        let Etendue {
            ligne,
            colonne,
            longueur,
        } = self.etendue;
        if ligne == 0 {
            return format!("{} : {}", self.genre, self.message);
        }
        let ailleurs = self.trace.as_ref().map(|t| &t.source);
        let texte = ailleurs.map_or(source, |s| &s.texte);
        let origine = match ailleurs {
            Some(s) if !s.nom.is_empty() => &s.nom,
            _ => origine,
        };
        let texte = texte
            .strip_prefix('\u{feff}')
            .unwrap_or(texte)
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
        if let Some(python) = self.exception.as_ref().and_then(|e| e.python.as_ref()) {
            rendu.push_str(&format!("\n{marge} = python : {python}"));
        }
        if let Some(aide) = &self.aide {
            rendu.push_str(&format!("\n{marge} = aide : {aide}"));
        }
        if let Some(trace) = &self.trace {
            for (fonction, ligne) in &trace.appels {
                rendu.push_str(&match ligne {
                    0 => format!("\n{marge} = dans {fonction}(), appelée par Python"),
                    _ => format!("\n{marge} = dans {fonction}(), appelée à la ligne {ligne}"),
                });
            }
            if trace.omis > 0 {
                rendu.push_str(&format!("\n{marge} = et {} autres appels", trace.omis));
            }
        }
        rendu
    }
}
