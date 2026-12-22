//! Console interactive : lit une instruction, l'exécute, montre sa valeur.
//! Les variables et les fonctions restent connues jusqu'à la fermeture.

use crate::erreurs::Genre;
use crate::Session;
use std::io;

const AIDE: &str = "\
Écrivez une expression ou une instruction puis Entrée, par exemple : 2 + 3 * 4
Un bloc (si, pour, fonction...) se termine par une ligne vide.
  :aide      montre cette aide
  :quitter   ferme la console";

/// Lance la console jusqu'à `:quitter` ou la fin de l'entrée, et renvoie le
/// code de sortie.
pub fn lancer(session: &mut Session) -> io::Result<i32> {
    session.ecrire(&format!(
        "Feron {}. Tapez :aide ou :quitter.\n",
        env!("CARGO_PKG_VERSION")
    ))?;
    session.observer();
    let mut source = String::new();
    loop {
        let invite = if source.is_empty() {
            "feron> "
        } else {
            "  ...> "
        };
        let lue = match session.demander(invite) {
            Ok(lue) => lue,
            // Ctrl+C abandonne la saisie sans fermer la console.
            Err(cause) if cause.kind() == io::ErrorKind::Interrupted => {
                session.ecrire("\n")?;
                source.clear();
                continue;
            }
            Err(cause) => return Err(cause),
        };
        let fin = lue.is_none();
        if fin {
            session.ecrire("\n")?;
        }
        let ligne = lue.unwrap_or_default();
        let ligne = ligne.trim_end_matches(['\n', '\r']);
        let vide = ligne.trim().is_empty();

        if source.is_empty() {
            match ligne.trim() {
                "" if fin => return Ok(0),
                "" => continue,
                ":quitter" => return Ok(0),
                ":aide" => {
                    session.ecrire(&format!("{AIDE}\n"))?;
                    continue;
                }
                _ => {}
            }
        } else {
            source.push('\n');
        }
        source.push_str(ligne);

        let analyse = session.analyser(&source);
        if !vide && continue_ensuite(&source, analyse.as_ref().err()) {
            continue;
        }
        let resultat = analyse
            .and_then(|programme| session.executer_arbre(programme, &source))
            .and_then(|valeur| match valeur {
                Some(v) if !v.est_rien() => session.representation(&v).map(Some),
                _ => Ok(None),
            });
        match resultat {
            Ok(Some(texte)) => session.ecrire(&format!("{texte}\n"))?,
            Ok(None) => {}
            Err(erreur) => {
                if let Some(code) = erreur.code_de_sortie() {
                    return Ok(i32::try_from(code).unwrap_or(1));
                }
                if erreur.genre == Genre::Sortie {
                    return Err(io::Error::other(erreur.message));
                }
                session.ecrire(&format!("{}\n", erreur.afficher(&source, "console")))?;
            }
        }
        source.clear();
        if fin {
            return Ok(0);
        }
    }
}

/// Un bloc peut toujours recevoir une ligne de plus : seule une ligne vide le
/// termine. Une vraie erreur, elle, s'affiche tout de suite.
fn continue_ensuite(source: &str, erreur: Option<&crate::erreurs::Erreur>) -> bool {
    match erreur {
        Some(erreur) => erreur.incomplet,
        None => match crate::lexer::decouper(source) {
            Ok(jetons) => jetons
                .iter()
                .any(|j| j.genre == crate::lexer::TypeJeton::Indentation),
            Err(_) => false,
        },
    }
}
