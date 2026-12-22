//! Console interactive : lit une instruction, l'exécute, montre sa valeur.
//! Les variables et les fonctions restent connues jusqu'à la fermeture.

use crate::{Contexte, Session};
use std::io::{self, BufRead, Write};

const AIDE: &str = "\
Écrivez une expression ou une instruction puis Entrée, par exemple : 2 + 3 * 4
Un bloc (si, pour, fonction...) se termine par une ligne vide.
  :aide      montre cette aide
  :quitter   ferme la console";

/// Lance la console jusqu'à `:quitter` ou la fin de l'entrée.
pub fn lancer(entree: &mut dyn BufRead, sortie: &mut dyn Write) -> io::Result<()> {
    writeln!(
        sortie,
        "Feron {}. Tapez :aide ou :quitter.",
        env!("CARGO_PKG_VERSION")
    )?;
    let mut session = Session::default();
    let mut source = String::new();
    loop {
        let invite = if source.is_empty() {
            "feron> "
        } else {
            "  ...> "
        };
        write!(sortie, "{invite}")?;
        sortie.flush()?;

        let mut octets = Vec::new();
        let fin = entree.read_until(b'\n', &mut octets)? == 0;
        if fin {
            writeln!(sortie)?;
        }
        // Une saisie qui n'est pas de l'UTF-8 ne doit pas fermer la console.
        let ligne = String::from_utf8_lossy(&octets);
        let ligne = ligne.trim_end_matches(['\n', '\r']);
        let vide = ligne.trim().is_empty();

        if source.is_empty() {
            match ligne.trim() {
                "" if fin => return Ok(()),
                "" => continue,
                ":quitter" => return Ok(()),
                ":aide" => {
                    writeln!(sortie, "{AIDE}")?;
                    continue;
                }
                _ => {}
            }
        } else {
            source.push('\n');
        }
        source.push_str(ligne);

        let analyse = crate::analyser(&source);
        if !vide && continue_ensuite(&source, analyse.as_ref().err()) {
            continue;
        }
        let resultat = analyse.and_then(|programme| {
            let contexte = Contexte {
                sortie: &mut *sortie,
                entree: Some(&mut *entree),
                tours_max: u64::MAX,
            };
            session.executer_arbre(programme, &source, contexte)
        });
        match resultat {
            Ok(Some(valeur)) if !valeur.est_rien() => {
                writeln!(sortie, "{}", valeur.representation())?;
            }
            Ok(_) => {}
            Err(erreur) => writeln!(sortie, "{}", erreur.afficher(&source, "console"))?,
        }
        source.clear();
        if fin {
            return Ok(());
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
