//! Cœur de l'interpréteur Feron.
//!
//! Le code source traverse cinq étapes :
//! texte → [`lexer`] → jetons → [`parser`] → arbre ([`ast`]) → [`portee`]
//! (emplacement des variables) → [`eval`] → effets et valeur.
//! Toutes les étapes signalent leurs problèmes par une [`erreurs::Erreur`].
//! Python n'est connu qu'à travers l'interface [`monde::Pont`].
#![forbid(unsafe_code)]

pub mod adaptateur;
pub mod agent;
mod annotations;
pub mod ast;
#[cfg(feature = "atlas")]
pub mod atlas;
pub mod bibliotheques;
mod cobol;
pub mod code;
pub mod commande;
mod copie;
mod debogueur;
pub mod depuis_python;
pub mod dialogue;
mod dico;
mod enumerations;
pub mod erreurs;
pub mod essais;
pub mod eval;
pub mod exact;
mod fiches;
pub mod format;
pub mod formatage;
mod formules;
pub mod fournis;
pub mod grand;
pub mod internes;
pub mod langages;
pub mod lexer;
mod machine;
mod modele;
pub mod monde;
mod motifs;
mod nombres;
mod objets;
mod operations;
mod parallele;
pub mod parser;
pub mod portee;
mod profil;
mod raisons;
mod ramasseur;
pub mod rechargement;
pub mod rejeu;
mod renommage;
pub mod repl;
pub mod reseau;
mod retour;
pub mod serveur;
pub mod symboles;
mod transactions;
mod types;
mod unicode;
pub mod valeurs;
mod veille;
pub mod verification;
pub mod vocabulaire;
pub mod zoneinfo;

/// Pile à réserver au fil qui appelle l'interpréteur, en octets.
///
/// Le parser borne la hauteur des arbres ([`parser::HAUTEUR_MAX`]) et
/// l'évaluateur borne les appels imbriqués ; cette taille garantit que les
/// deux limites tiennent, même en mode débogage. Le système ne donne la
/// mémoire qu'au fur et à mesure de son utilisation.
pub const PILE: usize = 512 * 1024 * 1024;

use erreurs::{Erreur, Genre};
use eval::Evaluateur;
pub use monde::Contexte;
use monde::{Memoire, Module, Monde};
use std::io::{self, Write};
use std::path::Path;
use std::rc::Rc;
use valeurs::Valeur;

/// Variables et fonctions connues, d'une exécution à la suivante.
pub struct Session {
    monde: Rc<Monde>,
    principal: Rc<Module>,
}

impl Session {
    pub fn nouvelle(contexte: Contexte) -> Self {
        let monde = Monde::nouveau(contexte);
        let principal = monde.module("__main__");
        *monde.principal.borrow_mut() = Rc::downgrade(&principal);
        Self { monde, principal }
    }

    pub fn monde(&self) -> &Rc<Monde> {
        &self.monde
    }

    /// Présente le programme à Python, s'il est là.
    pub fn preparer(&self, fichier: Option<&Path>) -> Result<(), Erreur> {
        match &self.monde.pont {
            Some(pont) => pont.preparer(&self.principal, fichier).map_err(|e| *e),
            None => Ok(()),
        }
    }

    /// Indique le fichier du programme.
    pub fn programme(&self, fichier: &Path) {
        let _ = self.monde.programme.set(fichier.to_path_buf());
        let nom = Valeur::texte(fichier.to_string_lossy());
        let mut globales = self.principal.globales.borrow_mut();
        globales.ranger(&"__file__".into(), Some(nom));
    }

    /// Analyse puis exécute un programme complet.
    ///
    /// Renvoie la valeur de la dernière instruction si c'est une expression.
    /// Une erreur de syntaxe est signalée avant toute exécution.
    pub fn executer(&mut self, source: &str) -> Result<Option<Valeur>, Erreur> {
        let programme = self.analyser(source)?;
        self.executer_arbre(programme, source)
    }

    /// Comme [`analyser`], avec une pile assez grande quand le fil en cours est
    /// celui de Python.
    pub fn analyser(&self, source: &str) -> Result<ast::Bloc, Erreur> {
        let mut resultat = None;
        self.au_large(&mut || resultat = Some(analyser(source)));
        resultat.unwrap_or_else(|| {
            Err(Erreur::ailleurs(
                Genre::Limite,
                "la mémoire manque pour lire ce programme",
            ))
        })
    }

    fn au_large(&self, travail: &mut dyn FnMut()) {
        match &self.monde.pont {
            Some(pont) => pont.relayer(travail),
            None => travail(),
        }
    }

    /// Exécute un programme déjà analysé, dont le texte est `source`.
    pub fn executer_arbre(
        &mut self,
        mut programme: ast::Bloc,
        source: &str,
    ) -> Result<Option<Valeur>, Erreur> {
        let source = Rc::new(ast::Source {
            nom: String::new(),
            texte: source.into(),
        });
        let principal = self.principal.clone();
        let mut interroge = false;
        self.au_large(&mut || {
            let mut globales = principal.globales.borrow_mut();
            interroge = portee::resoudre(&mut programme, &source, &mut globales);
        });
        if interroge {
            self.monde.observer.set(true);
        }
        let mut evaluateur = Evaluateur::nouveau(self.monde.clone(), self.principal.clone());
        evaluateur.suivre(&source);
        evaluateur.programme(&programme)
    }

    /// Refait chaque formule `toujours` à chaque lecture, sans rien garder.
    pub fn refaire_les_formules(&self) {
        self.monde.formules_gardees.set(false);
    }

    /// Suit l'histoire de toutes les valeurs, pour répondre à un `pourquoi`
    /// qui viendrait plus tard.
    pub fn observer(&self) {
        self.monde.observer.set(true);
    }

    /// Forme d'une valeur dans la console.
    pub fn representation(&self, v: &Valeur) -> Result<String, Erreur> {
        Evaluateur::nouveau(self.monde.clone(), self.principal.clone()).representation(v)
    }

    /// Écrit au même endroit que `afficher`.
    pub fn ecrire(&self, texte: &str) -> io::Result<()> {
        match &self.monde.pont {
            Some(pont) => pont.ecrire(texte).map_err(|e| io::Error::other(e.message)),
            None => self.monde.sortie.borrow_mut().write_all(texte.as_bytes()),
        }
    }

    /// Pose une question et lit une ligne ; `None` à la fin de l'entrée.
    pub fn demander(&self, question: &str) -> io::Result<Option<String>> {
        if let Some(pont) = &self.monde.pont {
            return match pont.demander(question) {
                Ok(ligne) => Ok(Some(ligne)),
                Err(e) if e.genre == Genre::Interruption => Err(io::ErrorKind::Interrupted.into()),
                Err(_) => Ok(None),
            };
        }
        self.ecrire(question)?;
        self.vider_la_sortie()?;
        let octets = match self.monde.entree.borrow_mut().as_mut() {
            Some(clavier) => clavier()?,
            None => Vec::new(),
        };
        // Une saisie qui n'est pas de l'UTF-8 ne doit pas fermer la console.
        Ok((!octets.is_empty()).then(|| String::from_utf8_lossy(&octets).into_owned()))
    }

    pub fn vider_la_sortie(&self) -> io::Result<()> {
        match &self.monde.pont {
            Some(pont) => pont.vider().map_err(|e| io::Error::other(e.message)),
            None => self.monde.sortie.borrow_mut().flush(),
        }
    }
}

impl Session {
    /// Termine un programme dont le processus va s'arrêter : le système reprend
    /// d'un coup la mémoire de ses variables, les rendre une à une ne servirait
    /// à rien. Aucune valeur de Feron ne tient de fichier ni de connexion ouverts.
    pub fn abandonner(self) {
        if self.monde.pont.is_some() {
            return;
        }
        for module in self
            .monde
            .modules
            .borrow()
            .values()
            .chain([&self.principal])
        {
            std::mem::forget(std::mem::take(&mut module.globales.borrow_mut().valeurs));
        }
        std::mem::forget(self.monde.suspects.take());
    }
}

/// Un module contient ses fonctions, qui retiennent leur module : ce cercle
/// est défait ici pour rendre la mémoire.
impl Drop for Session {
    fn drop(&mut self) {
        // Python peut encore appeler le programme après sa dernière ligne :
        // fils en cours, fonctions données à `atexit`.
        if self.monde.pont.is_some() {
            std::mem::forget(self.monde.clone());
            std::mem::forget(self.principal.clone());
            return;
        }
        self.monde.histoires.borrow_mut().vider();
        for hote in std::mem::take(&mut *self.monde.langages.borrow_mut()).values() {
            hote.fermer();
        }
        let modules = std::mem::take(&mut *self.monde.modules.borrow_mut());
        for module in modules.values().chain([&self.principal]) {
            let valeurs = std::mem::take(&mut module.globales.borrow_mut().valeurs);
            drop(valeurs);
        }
    }
}

/// Transforme un texte en arbre, sans rien exécuter.
pub fn analyser(source: &str) -> Result<ast::Bloc, Erreur> {
    parser::analyser(&lexer::decouper(source)?)
}

/// Exécute un programme isolé et écrit dans `sortie` ce qu'il affiche.
pub fn executer(source: &str, sortie: &mut dyn Write) -> Result<Option<Valeur>, Erreur> {
    let memoire = Memoire::default();
    let resultat = Session::nouvelle(Contexte::nouveau(memoire.clone())).executer(source);
    // Écrire en mémoire n'échoue pas ; une sortie fermée n'a plus de lecteur.
    let _ = sortie.write_all(&memoire.octets());
    resultat
}
