//! Feron dans le navigateur.
//!
//! Le texte entre et sort octet par octet : aucun pointeur ne traverse la
//! frontière, donc aucun bloc `unsafe` n'est nécessaire ici.
//! Appels attendus : `vider`, puis `ecrire` pour chaque octet, puis `executer`
//! qui renvoie la taille du JSON, à lire avec `lire`.

use feron::ast::Expression;
use feron::erreurs::Erreur;
use feron::eval::{Evaluateur, Valeur};
use feron::{lexer, parser};
use std::cell::RefCell;
use std::fmt::Write;

thread_local! {
    static ENTREE: RefCell<Vec<u8>> = const { RefCell::new(Vec::new()) };
    static SORTIE: RefCell<Vec<u8>> = const { RefCell::new(Vec::new()) };
}

#[no_mangle]
pub extern "C" fn vider() {
    ENTREE.with_borrow_mut(Vec::clear);
}

#[no_mangle]
pub extern "C" fn ecrire(octet: u32) {
    ENTREE.with_borrow_mut(|e| e.push(octet as u8));
}

#[no_mangle]
pub extern "C" fn executer() -> u32 {
    let source = ENTREE.with_borrow(|e| String::from_utf8_lossy(e).into_owned());
    let resultat = analyser(&source).into_bytes();
    let taille = resultat.len() as u32;
    SORTIE.with_borrow_mut(|s| *s = resultat);
    taille
}

#[no_mangle]
pub extern "C" fn lire(position: u32) -> u32 {
    SORTIE.with_borrow(|s| s.get(position as usize).copied().unwrap_or(0).into())
}

/// Exécute `source` et décrit chaque étape en JSON. Les étapes atteintes avant
/// une erreur restent présentes.
pub fn analyser(source: &str) -> String {
    let mut json = String::from("{");
    let mut affiche = Vec::new();
    let resultat = etapes(source, &mut json, &mut affiche);
    json.push_str("\"sortie\":");
    texte(&mut json, &String::from_utf8_lossy(&affiche));
    match resultat {
        Ok(valeur) => {
            if let Some(v) = valeur.filter(|v| *v != Valeur::Rien) {
                json.push_str(",\"valeur\":");
                texte(&mut json, &v.representation());
                json.push_str(",\"type\":");
                texte(&mut json, v.nom_type());
            }
        }
        Err(e) => {
            json.push_str(",\"erreur\":{\"genre\":");
            texte(&mut json, &e.genre.to_string());
            json.push_str(",\"message\":");
            texte(&mut json, &e.message);
            if let Some(aide) = &e.aide {
                json.push_str(",\"aide\":");
                texte(&mut json, aide);
            }
            let _ = write!(
                json,
                ",\"ligne\":{},\"colonne\":{},\"longueur\":{},\"rendu\":",
                e.etendue.ligne, e.etendue.colonne, e.etendue.longueur
            );
            texte(&mut json, &e.afficher(source, "essai.feron"));
            json.push('}');
        }
    }
    json.push('}');
    json
}

fn etapes(
    source: &str,
    json: &mut String,
    affiche: &mut Vec<u8>,
) -> Result<Option<Valeur>, Erreur> {
    let jetons = lexer::decouper(source)?;
    json.push_str("\"jetons\":[");
    for (i, jeton) in jetons.iter().enumerate() {
        json.push_str(if i > 0 { ",{\"f\":" } else { "{\"f\":" });
        texte(json, jeton.genre.famille());
        json.push_str(",\"t\":");
        texte(json, &jeton.genre.to_string());
        json.push('}');
    }
    json.push_str("],");

    let programme = parser::analyser(&jetons)?;
    json.push_str("\"arbres\":[");
    for (i, expression) in programme.iter().enumerate() {
        if i > 0 {
            json.push(',');
        }
        arbre(json, expression);
    }
    json.push_str("],");

    let mut evaluateur = Evaluateur::nouveau(affiche);
    let mut derniere = None;
    for expression in &programme {
        derniere = Some(evaluateur.evaluer(expression)?);
    }
    Ok(derniere)
}

fn arbre(json: &mut String, e: &Expression) {
    json.push_str("{\"l\":");
    texte(json, &e.libelle());
    json.push_str(",\"e\":[");
    for (i, enfant) in e.enfants().into_iter().enumerate() {
        if i > 0 {
            json.push(',');
        }
        arbre(json, enfant);
    }
    json.push_str("]}");
}

/// Ajoute une chaîne JSON avec ses échappements.
fn texte(json: &mut String, s: &str) {
    json.push('"');
    for c in s.chars() {
        match c {
            '"' => json.push_str("\\\""),
            '\\' => json.push_str("\\\\"),
            '\n' => json.push_str("\\n"),
            c if c < ' ' => {
                let _ = write!(json, "\\u{:04x}", c as u32);
            }
            c => json.push(c),
        }
    }
    json.push('"');
}

#[cfg(test)]
mod tests {
    use super::analyser;

    #[test]
    fn decrit_chaque_etape() {
        let json = analyser("1 + 2");
        assert!(json.contains(r#""arbres":[{"l":"+","e":[{"l":"1","e":[]},{"l":"2","e":[]}]}]"#));
        assert!(json.contains(r#""valeur":"3","type":"entier""#), "{json}");
    }

    #[test]
    fn garde_les_etapes_avant_une_erreur() {
        let json = analyser("1 / 0");
        assert!(json.contains("\"arbres\"") && json.contains("division par zéro"));
        let json = analyser("(");
        assert!(!json.contains("\"jetons\"") && json.contains("\"erreur\""));
    }

    #[test]
    fn echappe_les_textes() {
        let json = analyser("afficher(\"a\\n\\\"\\\\\\t\")");
        assert!(json.contains(r#""sortie":"a\n\"\\\u0009\n""#), "{json}");
    }
}
