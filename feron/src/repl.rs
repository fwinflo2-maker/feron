//! Console interactive : lit une expression, l'évalue, montre sa valeur.

use crate::eval::Valeur;
use std::io::{self, BufRead, Write};

const AIDE: &str = "\
Écrivez une expression puis Entrée, par exemple : 2 + 3 * 4
Une parenthèse ouverte continue à la ligne suivante ; une ligne vide abandonne.
  :aide      montre cette aide
  :quitter   ferme la console";

/// Lance la console jusqu'à `:quitter` ou la fin de l'entrée.
pub fn lancer(entree: &mut dyn BufRead, sortie: &mut dyn Write) -> io::Result<()> {
    writeln!(
        sortie,
        "Feron {} (phase 1 : expressions). Tapez :aide ou :quitter.",
        env!("CARGO_PKG_VERSION")
    )?;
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
        if entree.read_until(b'\n', &mut octets)? == 0 {
            writeln!(sortie)?;
            return Ok(());
        }
        // Une saisie qui n'est pas de l'UTF-8 ne doit pas fermer la console.
        let ligne = String::from_utf8_lossy(&octets);
        let ligne = ligne.trim_end_matches(['\n', '\r']);
        let vide = ligne.trim().is_empty();

        if source.is_empty() {
            match ligne.trim() {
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

        match crate::executer(&source, sortie) {
            Ok(None | Some(Valeur::Rien)) => {}
            Ok(Some(valeur)) => writeln!(sortie, "{}", valeur.representation())?,
            Err(erreur) if erreur.incomplet && !vide => continue,
            Err(erreur) => writeln!(sortie, "{}", erreur.afficher(&source, "console"))?,
        }
        source.clear();
    }
}
