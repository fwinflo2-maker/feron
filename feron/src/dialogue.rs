//! Messages échangés avec un éditeur : du JSON, précédé de sa taille.
//!
//! Le serveur de langage et le débogueur parlent deux protocoles différents,
//! mais avec la même enveloppe.

use crate::erreurs::Etendue;
use crate::fournis::{texte_json, Json};
use crate::valeurs::Valeur;
use std::fmt::Write as _;
use std::io::{self, BufRead, Read, Write};

const MESSAGE_MAX: usize = 64 * 1024 * 1024;

/// Réponse en JSON.
pub(crate) enum J {
    Nul,
    Oui(bool),
    Nombre(usize),
    Texte(String),
    Liste(Vec<J>),
    Objet(Vec<(&'static str, J)>),
    /// Objet dont les noms ne sont pas connus d'avance.
    Table(Vec<(String, J)>),
    /// Déjà écrit.
    Brut(String),
}

impl J {
    pub fn ecrire(&self, sortie: &mut String) {
        let mut suite =
            |ouvre: char, n: usize, ferme: char, un: &mut dyn FnMut(usize, &mut String)| {
                sortie.push(ouvre);
                for i in 0..n {
                    if i > 0 {
                        sortie.push(',');
                    }
                    un(i, sortie);
                }
                sortie.push(ferme);
            };
        match self {
            J::Liste(xs) => suite('[', xs.len(), ']', &mut |i, s| xs[i].ecrire(s)),
            J::Objet(xs) => suite('{', xs.len(), '}', &mut |i, s| {
                texte_json(s, xs[i].0);
                s.push(':');
                xs[i].1.ecrire(s);
            }),
            J::Table(xs) => suite('{', xs.len(), '}', &mut |i, s| {
                texte_json(s, &xs[i].0);
                s.push(':');
                xs[i].1.ecrire(s);
            }),
            J::Nul => sortie.push_str("null"),
            J::Oui(b) => sortie.push_str(if *b { "true" } else { "false" }),
            J::Nombre(n) => {
                let _ = write!(sortie, "{n}");
            }
            J::Texte(t) => texte_json(sortie, t),
            J::Brut(t) => sortie.push_str(t),
        }
    }

    pub fn en_texte(&self) -> String {
        let mut json = String::new();
        self.ecrire(&mut json);
        json
    }
}

pub(crate) fn texte(t: impl Into<String>) -> J {
    J::Texte(t.into())
}

/// Le message, ou `None` s'il est illisible.
pub(crate) fn comprendre(message: &str) -> Option<Valeur> {
    Json::nouveau(message, Etendue::nouvelle(0, 0, 0))
        .document()
        .ok()
}

/// Valeur rangée à ce chemin dans un message : `params.position.line`.
pub(crate) fn champ(v: &Valeur, chemin: &str) -> Option<Valeur> {
    let mut ici = v.clone();
    for nom in chemin.split('.') {
        let Valeur::Dictionnaire(d) = &ici else {
            return None;
        };
        let suite = d.0.borrow().paires().find_map(|(cle, valeur)| match cle {
            Valeur::Texte(t) if t.as_str() == nom => Some(valeur.clone()),
            _ => None,
        });
        ici = suite?;
    }
    Some(ici)
}

pub(crate) fn champ_texte(v: &Valeur, chemin: &str) -> Option<String> {
    match champ(v, chemin)? {
        Valeur::Texte(t) => Some(t.to_string()),
        _ => None,
    }
}

pub(crate) fn champ_nombre(v: &Valeur, chemin: &str) -> Option<usize> {
    match champ(v, chemin)? {
        Valeur::Entier(n) => usize::try_from(n).ok(),
        _ => None,
    }
}

pub(crate) fn champ_oui(v: &Valeur, chemin: &str) -> bool {
    matches!(champ(v, chemin), Some(Valeur::Booleen(true)))
}

/// Éléments d'une liste ; aucun si ce champ n'en est pas une.
pub(crate) fn champ_liste(v: &Valeur, chemin: &str) -> Vec<Valeur> {
    match champ(v, chemin) {
        Some(Valeur::Liste(l)) => l.0.borrow().clone(),
        _ => Vec::new(),
    }
}

/// Un message : des en-têtes, une ligne vide, puis le JSON.
pub(crate) fn lire_message(entree: &mut dyn BufRead) -> Option<String> {
    let mut taille = None;
    loop {
        let mut ligne = String::new();
        if entree.take(4096).read_line(&mut ligne).ok()? == 0 {
            return None;
        }
        let ligne = ligne.trim();
        if ligne.is_empty() {
            break;
        }
        if let Some((nom, valeur)) = ligne.split_once(':') {
            if nom.eq_ignore_ascii_case("content-length") {
                taille = valeur.trim().parse::<usize>().ok();
            }
        }
    }
    let mut octets = vec![0; taille.filter(|t| *t <= MESSAGE_MAX)?];
    entree.read_exact(&mut octets).ok()?;
    String::from_utf8(octets).ok()
}

pub(crate) fn ecrire_message(sortie: &mut dyn Write, json: &str) -> io::Result<()> {
    write!(sortie, "Content-Length: {}\r\n\r\n{json}", json.len())?;
    sortie.flush()
}
