//! Feron dans le navigateur.
//!
//! Le texte entre et sort octet par octet : aucun pointeur ne traverse la
//! frontière, donc aucun bloc `unsafe` n'est nécessaire ici.
//! Appels attendus : `vider`, puis `ecrire` pour chaque octet, puis `executer`
//! ou `traduire` (du Python), qui renvoient la taille du JSON, à lire avec `lire`.

use feron::ast::Arbre;
use feron::erreurs::Erreur;
use feron::{lexer, parser, Contexte, Session};
use std::cell::{Cell, RefCell};
use std::fmt::Write;
use std::io;
use std::rc::Rc;

/// Tours de boucle et appels permis : une boucle sans fin s'arrête au bout de
/// quelques secondes, avec un message et ce qu'elle avait déjà affiché.
const TOURS_MAX: u64 = 20_000_000;
/// Texte affiché au plus par un programme, en octets.
const SORTIE_MAX: usize = 512 * 1024;

thread_local! {
    static ENTREE: RefCell<Vec<u8>> = const { RefCell::new(Vec::new()) };
    /// Heure donnée par la page : WebAssembly n'en a pas.
    static HEURE: Cell<(i64, i64)> = const { Cell::new((0, 0)) };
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

/// Millisecondes depuis 1970, et minutes à ajouter pour l'heure locale.
#[no_mangle]
pub extern "C" fn regler_heure(ms: f64, decalage: i32) {
    HEURE.set((ms as i64, decalage.into()));
}

#[no_mangle]
pub extern "C" fn executer() -> u32 {
    repondre(analyser)
}

#[no_mangle]
pub extern "C" fn traduire() -> u32 {
    repondre(depuis_python)
}

fn repondre(faire: fn(&str) -> String) -> u32 {
    let source = ENTREE.with_borrow(|e| String::from_utf8_lossy(e).into_owned());
    let resultat = faire(&source).into_bytes();
    let taille = resultat.len() as u32;
    SORTIE.with_borrow_mut(|s| *s = resultat);
    taille
}

#[no_mangle]
pub extern "C" fn lire(position: u32) -> u32 {
    SORTIE.with_borrow(|s| s.get(position as usize).copied().unwrap_or(0).into())
}

/// Garde ce que le programme affiche, jusqu'à une limite raisonnable pour une
/// page web.
#[derive(Default, Clone)]
struct Ecran(Rc<RefCell<Vec<u8>>>);

impl io::Write for Ecran {
    fn write(&mut self, octets: &[u8]) -> io::Result<usize> {
        let mut affiche = self.0.borrow_mut();
        if affiche.len() + octets.len() > SORTIE_MAX {
            return Err(io::Error::other("le navigateur en montre 512 Kio au plus"));
        }
        affiche.extend_from_slice(octets);
        Ok(octets.len())
    }

    fn flush(&mut self) -> io::Result<()> {
        Ok(())
    }
}

/// Traduit un programme Python : le programme obtenu, s'il se lit, et ce qui
/// reste à reprendre ou à vérifier.
pub fn depuis_python(source: &str) -> String {
    let mut json = String::from("{");
    let remarques = match feron::depuis_python::traduire(source) {
        Ok(traduction) => {
            json.push_str("\"texte\":");
            texte(&mut json, &traduction.texte);
            json.push(',');
            traduction.remarques
        }
        Err(remarque) => vec![remarque],
    };
    json.push_str("\"remarques\":[");
    for (i, r) in remarques.iter().enumerate() {
        let virgule = if i > 0 { "," } else { "" };
        let _ = write!(
            json,
            "{virgule}{{\"ligne\":{},\"bloquante\":{},\"message\":",
            r.ligne, r.bloquante
        );
        texte(&mut json, &r.message);
        json.push('}');
    }
    json.push_str("]}");
    json
}

/// Exécute `source` et décrit chaque étape en JSON. Les étapes atteintes avant
/// une erreur restent présentes.
pub fn analyser(source: &str) -> String {
    let mut json = String::from("{");
    let affiche = Ecran::default();
    let resultat = etapes(source, &mut json, &affiche);
    json.push_str("\"sortie\":");
    texte(&mut json, &String::from_utf8_lossy(&affiche.0.borrow()));
    match resultat {
        Ok(None) => {}
        Ok(Some((valeur, genre))) => {
            json.push_str(",\"valeur\":");
            texte(&mut json, &valeur);
            json.push_str(",\"type\":");
            texte(&mut json, &genre);
        }
        // quitter() termine le programme sans erreur.
        Err(e) if e.code_de_sortie().is_some() => {}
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
            texte(&mut json, &e.afficher(source, "essai.fe"));
            json.push('}');
        }
    }
    json.push('}');
    json
}

/// Renvoie la dernière valeur et son type, déjà écrits.
fn etapes(
    source: &str,
    json: &mut String,
    affiche: &Ecran,
) -> Result<Option<(String, String)>, Erreur> {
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
    for (i, instruction) in programme.iter().enumerate() {
        if i > 0 {
            json.push(',');
        }
        arbre(json, &instruction.arbre());
    }
    json.push_str("],");

    let mut session = Session::nouvelle(Contexte {
        tours_max: TOURS_MAX,
        horloge: Box::new(|| HEURE.get()),
        ..Contexte::nouveau(affiche.clone())
    });
    match session.executer_arbre(programme, source)? {
        Some(v) if !v.est_rien() => Ok(Some((session.representation(&v)?, v.nom_type()))),
        _ => Ok(None),
    }
}

fn arbre(json: &mut String, a: &Arbre) {
    json.push_str("{\"l\":");
    texte(json, &a.libelle);
    json.push_str(",\"e\":[");
    for (i, enfant) in a.enfants.iter().enumerate() {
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
    use super::{analyser, depuis_python};

    #[test]
    fn traduit_du_python() {
        let json = depuis_python("for i in range(3):\n    print(round(i))\n");
        assert!(json.starts_with(
            r#"{"texte":"pour i dans intervalle(3):\n    afficher(arrondir(i))\n","remarques":[{"ligne":2,"bloquante":false"#
        ), "{json}");
        let json = depuis_python("print('a");
        assert!(
            json.starts_with(r#"{"remarques":[{"ligne":1,"bloquante":"#),
            "{json}"
        );
    }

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
    fn execute_un_programme_complet() {
        let json = analyser("t = 0\npour i dans intervalle(4):\n    t = t + i\nt");
        assert!(json.contains(r#""valeur":"6""#), "{json}");
        assert!(json.contains(r#""l":"pour""#), "{json}");
    }

    #[test]
    fn un_programme_trop_bavard_est_arrete() {
        let json = analyser("tant que vrai:\n    afficher(\"a\" * 1000)");
        assert!(json.contains("512 Kio"), "arrêt attendu");
        assert!(json.len() < 2 * super::SORTIE_MAX);
    }

    #[test]
    fn demander_n_est_pas_disponible() {
        assert!(analyser("demander()").contains("a besoin d'un clavier"));
    }

    #[test]
    fn echappe_les_textes() {
        let json = analyser("afficher(\"a\\n\\\"\\\\\\t\")");
        assert!(json.contains(r#""sortie":"a\n\"\\\u0009\n""#), "{json}");
    }
}
