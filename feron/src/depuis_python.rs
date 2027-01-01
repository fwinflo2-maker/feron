//! `feron depuis-python` : traduit un programme Python en Feron.
//!
//! La traduction suit le texte, mot à mot, et garde les commentaires et la
//! mise en page. Elle ne devine jamais : ce que Feron n'a pas est laissé en
//! commentaire, avec une instruction qui arrête le programme à cet endroit ;
//! ce qui change de sens est signalé.

mod aides;
mod expressions;
mod instructions;
mod lecture;
mod noms;
mod tables;
mod textes;

use crate::commande::{self, signaler};
use instructions::{Bloc, Decor};
use noms::Noms;
use std::collections::{BTreeMap, BTreeSet};
use std::io::{self, Write};
use std::path::Path;

/// Ce que la traduction a à dire d'une ligne de Python.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Remarque {
    pub ligne: usize,
    pub message: String,
    /// Vrai si cette ligne reste à écrire à la main.
    pub bloquante: bool,
}

#[derive(Debug)]
pub struct Traduction {
    pub texte: String,
    pub remarques: Vec<Remarque>,
}

impl Traduction {
    /// Vrai si tout le programme a été traduit.
    pub fn est_complete(&self) -> bool {
        self.remarques.iter().all(|r| !r.bloquante)
    }
}

struct Traducteur<'a> {
    noms: &'a Noms,
    remarques: Vec<Remarque>,
    /// Ce qui empêche de traduire l'instruction en cours.
    blocages: Vec<String>,
    ligne: usize,
    portee: usize,
    /// Guillemets des textes formatés dont on traduit une insertion.
    interdits: Vec<char>,
    /// Instructions de Feron, avec la ligne de Python dont elles viennent.
    sorties: Vec<(usize, String)>,
    blocs: Vec<Bloc>,
    decor: Option<Decor>,
    /// Vrai si la classe qui suit est une `@dataclass`.
    fiche: bool,
    choix_sans_reste: bool,
    /// Variable que lira le `else` d'une boucle ou d'un `try`.
    drapeau: Option<String>,
    /// Niveaux des `try` écrits en deux, du dehors vers le dedans.
    doubles: Vec<usize>,
    /// Vrai après un décorateur resté en Python : la suite ne doit pas servir.
    decor_perdu: bool,
    /// Nom donné à une erreur que Feron ne lève jamais.
    sans_equivalent: Option<String>,
    /// Nom donné à `programme.signaler`.
    signaler: Option<String>,
    ensemble: bool,
    /// Fonctions ajoutées : leur nom et leur texte.
    aides: BTreeMap<String, &'static str>,
    de_builtins: BTreeSet<&'static str>,
}

impl Traducteur<'_> {
    fn remarquer(&mut self, message: &str, bloquante: bool) {
        let remarque = Remarque {
            ligne: self.ligne,
            message: message.into(),
            bloquante,
        };
        if !self.remarques.contains(&remarque) {
            self.remarques.push(remarque);
        }
    }

    /// Signale, une seule fois, une différence de sens.
    fn noter(&mut self, message: &str) {
        if !self.remarques.iter().any(|r| r.message == message) {
            self.remarquer(message, false);
        }
    }

    /// L'instruction en cours ne sera pas traduite, pour cette raison.
    fn bloquer(&mut self, message: &str) -> String {
        self.blocages.push(message.into());
        "rien".into()
    }

    fn aide(&mut self, python: &str) -> String {
        self.aide_de_methode(python, 1).unwrap_or_default()
    }

    fn aide_de_methode(&mut self, python: &str, arguments: usize) -> Option<String> {
        let aide = aides::chercher(python, arguments)?;
        let nom = self.noms.libre(aide.nom);
        self.aides.insert(nom.clone(), aide.suite);
        Some(nom)
    }

    /// Ce que la traduction ajoute avant la première instruction.
    fn ajouts(&self) -> Vec<(usize, String)> {
        let mut lignes = Vec::new();
        if self.ensemble {
            lignes.push("depuis ensembles importer Ensemble".to_string());
        }
        if !self.de_builtins.is_empty() {
            let noms: Vec<&str> = self.de_builtins.iter().copied().collect();
            lignes.push(format!("depuis builtins importer {}", noms.join(", ")));
        }
        match self.signaler.as_deref() {
            None => {}
            Some("signaler") => lignes.push("depuis programme importer signaler".into()),
            Some(nom) => lignes.push(format!("depuis programme importer signaler comme {nom}")),
        }
        if let Some(nom) = &self.sans_equivalent {
            lignes.extend([
                String::new(),
                "# Une erreur que Feron ne lève jamais.".into(),
                format!("classe {nom}(Erreur):\n    rien"),
            ]);
        }
        for (nom, suite) in &self.aides {
            lignes.extend([String::new(), format!("fonction {nom}{suite}")]);
        }
        if !lignes.is_empty() {
            lignes.push(String::new());
        }
        lignes.into_iter().map(|l| (0, l)).collect()
    }

    /// Place des ajouts : après l'en-tête, l'explication et les imports.
    fn place_des_ajouts(&self) -> usize {
        let mut place = 0;
        let mut commentaires = true;
        for (rang, (_, texte)) in self.sorties.iter().enumerate() {
            let import = texte.starts_with("importer ") || texte.starts_with("depuis ");
            if import || texte.starts_with(['"', '\'']) {
                place = rang + 1;
                commentaires = false;
            } else if texte.is_empty() {
                // Un commentaire suivi d'une ligne vide présente le programme.
                if commentaires {
                    place = rang + 1;
                }
                commentaires = false;
            } else if !texte.starts_with('#') {
                break;
            }
        }
        place
    }
}

/// Traduit un programme Python entier, ou explique pourquoi il est illisible.
pub fn traduire(source: &str) -> Result<Traduction, Remarque> {
    let programme = lecture::lire(source, 1)?;
    let noms = Noms::lire(&programme);
    let mut t = Traducteur {
        noms: &noms,
        remarques: Vec::new(),
        blocages: Vec::new(),
        ligne: 1,
        portee: 0,
        interdits: Vec::new(),
        sorties: Vec::new(),
        blocs: Vec::new(),
        decor: None,
        fiche: false,
        choix_sans_reste: false,
        drapeau: None,
        doubles: Vec::new(),
        decor_perdu: false,
        sans_equivalent: None,
        signaler: None,
        ensemble: false,
        aides: BTreeMap::new(),
        de_builtins: BTreeSet::new(),
    };
    t.programme(&programme);
    if !t.de_builtins.is_empty() {
        t.noter("ord() et chr() viennent de Python, qui doit être installé");
    }
    let place = t.place_des_ajouts();
    let ajouts = t.ajouts();
    let mut sorties = t.sorties;
    sorties.splice(place..place, ajouts);
    let mut remarques = t.remarques;
    let mut texte = String::new();
    for (_, ligne) in &sorties {
        texte.push_str(ligne.trim_end());
        texte.push('\n');
    }
    let relu = crate::analyser(&texte).and_then(|_| crate::formatage::formater(&texte));
    let texte = match relu {
        Ok(propre) => propre,
        Err(erreur) => {
            let mut derniere = 0;
            let origine = sorties.iter().find(|(_, t)| {
                derniere += t.lines().count().max(1);
                derniere >= erreur.etendue.ligne
            });
            remarques.push(Remarque {
                ligne: origine.map_or(1, |(ligne, _)| (*ligne).max(1)),
                message: format!("la traduction ne se lit pas encore : {}", erreur.message),
                bloquante: true,
            });
            texte
        }
    };
    remarques.sort_by_key(|r| (!r.bloquante, r.ligne));
    Ok(Traduction { texte, remarques })
}

const AIDE: &str = "feron depuis-python programme.py";

/// `feron depuis-python programme.py [sortie.fe] [--montrer] [--remplacer]`
pub fn commander(arguments: &[&str]) -> i32 {
    let (mut montrer, mut remplacer) = (false, false);
    let mut chemins = Vec::new();
    for argument in arguments {
        match *argument {
            "--montrer" => montrer = true,
            "--remplacer" => remplacer = true,
            option if option.starts_with('-') => {
                let _ = signaler(&format!(
                    "« {option} » est une option inconnue\n   = aide : {AIDE}"
                ));
                return commande::USAGE;
            }
            chemin => chemins.push(chemin),
        }
    }
    let (entree, sortie) = match chemins.as_slice() {
        [entree] => (*entree, Path::new(entree).with_extension("fe")),
        [entree, sortie] => (*entree, Path::new(sortie).to_path_buf()),
        _ => {
            let _ = signaler(&format!(
                "il faut le nom d'un programme Python\n   = aide : {AIDE}"
            ));
            return commande::USAGE;
        }
    };
    if !montrer && !remplacer && sortie.exists() {
        return signaler(&format!(
            "« {} » existe déjà\n   = aide : ajoutez --remplacer, ou donnez un autre nom : {AIDE} autre.fe",
            sortie.display()
        ));
    }
    let source = match commande::lire(entree) {
        Ok(source) => source,
        Err(message) => return signaler(&message),
    };
    let traduction = match traduire(&source) {
        Ok(traduction) => traduction,
        Err(r) => {
            return signaler(&format!(
                "{entree}, ligne {} : {}\n   = aide : vérifiez d'abord que ce programme s'exécute avec Python",
                r.ligne, r.message
            ))
        }
    };
    if montrer {
        if io::stdout().write_all(traduction.texte.as_bytes()).is_err() {
            return commande::ECHEC;
        }
    } else if let Err(cause) = std::fs::write(&sortie, &traduction.texte) {
        return signaler(&format!(
            "Erreur de fichier : impossible d'écrire « {} » ({cause})",
            sortie.display()
        ));
    } else {
        let _ = signaler(&format!("{entree} → {}", sortie.display()));
    }
    if !traduction.remarques.is_empty() {
        let _ = signaler(&bilan(&traduction.remarques));
    }
    match traduction.est_complete() {
        true => commande::SUCCES,
        false => commande::ECHEC,
    }
}

/// Les remarques, celles qui demandent du travail d'abord.
pub fn bilan(remarques: &[Remarque]) -> String {
    let mut lignes = Vec::new();
    for (bloquante, titre) in [(true, "À reprendre à la main"), (false, "À vérifier")] {
        let siennes: Vec<_> = remarques
            .iter()
            .filter(|r| r.bloquante == bloquante)
            .collect();
        if !siennes.is_empty() {
            lignes.push(format!("{titre} ({}) :", siennes.len()));
            lignes.extend(
                siennes
                    .iter()
                    .map(|r| format!("  ligne {} : {}", r.ligne, r.message)),
            );
        }
    }
    lignes.join("\n")
}
