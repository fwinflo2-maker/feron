//! `feron --enregistrer journal programme` puis `feron --rejouer journal
//! programme` : refaire exactement une exécution passée.
//!
//! Sans Python, un programme Feron ne dépend que de son texte, des réponses
//! au clavier, de l'heure, du hasard et des fichiers qu'il lit. Le journal
//! garde les trois premiers, et une empreinte de tout ce qui a été affiché :
//! le rejeu dit alors s'il a vraiment reproduit la même exécution. Les
//! fichiers lus et les modules importés ne sont pas copiés dans le journal.

use crate::monde::Contexte;
use std::cell::RefCell;
use std::collections::VecDeque;
use std::fs::File;
use std::hash::{BuildHasher, Hasher};
use std::io::{self, LineWriter, Write};
use std::path::Path;
use std::rc::Rc;

const TITRE: &str = "feron-journal 1";

/// Empreinte FNV-1a, stable d'une version à l'autre.
#[derive(Clone, Copy)]
struct Empreinte {
    valeur: u64,
    octets: u64,
}

impl Empreinte {
    fn nouvelle() -> Self {
        Self {
            valeur: 0xcbf2_9ce4_8422_2325,
            octets: 0,
        }
    }

    fn ajouter(&mut self, octets: &[u8]) {
        for octet in octets {
            self.valeur = (self.valeur ^ u64::from(*octet)).wrapping_mul(0x0100_0000_01b3);
        }
        self.octets += octets.len() as u64;
    }

    fn de(texte: &str) -> String {
        let mut e = Self::nouvelle();
        e.ajouter(texte.as_bytes());
        e.ecrite()
    }

    fn ecrite(self) -> String {
        format!("{:016x} {}", self.valeur, self.octets)
    }
}

/// Sortie qui calcule l'empreinte de ce qu'elle laisse passer.
struct Temoin {
    suite: Box<dyn Write>,
    empreinte: Rc<RefCell<Empreinte>>,
}

impl Write for Temoin {
    fn write(&mut self, octets: &[u8]) -> io::Result<usize> {
        let n = self.suite.write(octets)?;
        self.empreinte.borrow_mut().ajouter(&octets[..n]);
        Ok(n)
    }

    fn flush(&mut self) -> io::Result<()> {
        self.suite.flush()
    }
}

/// Exécution en cours d'enregistrement ou de rejeu.
pub struct Rejeu {
    sorte: Sorte,
    empreinte: Rc<RefCell<Empreinte>>,
}

enum Sorte {
    Enregistre(Rc<RefCell<Journal>>),
    Rejoue(Rc<RefCell<Suite>>),
}

struct Journal {
    fichier: LineWriter<File>,
    echec: Option<io::Error>,
}

impl Journal {
    fn noter(&mut self, ligne: &str) {
        if self.echec.is_none() {
            self.echec = writeln!(self.fichier, "{ligne}").err();
        }
    }
}

#[derive(Default)]
struct Suite {
    heures: VecDeque<(i64, i64)>,
    saisies: VecDeque<Vec<u8>>,
    graine: Option<u64>,
    programme: String,
    arguments: String,
    /// Code de sortie et empreinte de ce qui avait été affiché.
    fin: Option<String>,
    /// Ce que le programme a demandé et que le journal n'a pas.
    manque: Option<&'static str>,
}

/// Enregistre dans `chemin` ce que le monde extérieur donne au programme.
pub fn enregistrer(
    mut contexte: Contexte,
    chemin: &Path,
    source: &str,
) -> Result<(Contexte, Rejeu), String> {
    let fichier = File::create(chemin).map_err(|cause| {
        format!(
            "Erreur de fichier : impossible d'écrire « {} » ({cause})",
            chemin.display()
        )
    })?;
    let graine = std::hash::RandomState::new().build_hasher().finish();
    let mut journal = Journal {
        fichier: LineWriter::new(fichier),
        echec: None,
    };
    journal.noter(TITRE);
    journal.noter(&format!("programme {}", Empreinte::de(source)));
    journal.noter(&format!(
        "arguments {}",
        Empreinte::de(&contexte.arguments.join("\0"))
    ));
    journal.noter(&format!("graine {graine}"));
    contexte.graine = Some(graine);
    let journal = Rc::new(RefCell::new(journal));
    if let Some(mut clavier) = contexte.entree.take() {
        let journal = journal.clone();
        contexte.entree = Some(Box::new(move || {
            let octets = clavier()?;
            let texte = proteger(&String::from_utf8_lossy(&octets));
            journal.borrow_mut().noter(&format!("saisie {texte}"));
            Ok(octets)
        }));
    }
    let (horloge, notes) = (contexte.horloge, journal.clone());
    contexte.horloge = Box::new(move || {
        let (ms, decalage) = horloge();
        notes.borrow_mut().noter(&format!("heure {ms} {decalage}"));
        (ms, decalage)
    });
    Ok(surveiller(contexte, |empreinte| Rejeu {
        sorte: Sorte::Enregistre(journal),
        empreinte,
    }))
}

/// Donne au programme ce que `chemin` a gardé d'une exécution passée.
pub fn rejouer(
    mut contexte: Contexte,
    chemin: &Path,
    source: &str,
) -> Result<(Contexte, Rejeu), String> {
    let suite = lire(&crate::commande::lire(&chemin.to_string_lossy())?)
        .map_err(|cause| format!("Erreur de fichier : « {} » {cause}", chemin.display()))?;
    if suite.programme != Empreinte::de(source) {
        return Err(
            "Erreur de rejeu : le programme a changé depuis l'enregistrement\n   = aide : reprenez le même fichier, ou enregistrez à nouveau"
                .into(),
        );
    }
    if suite.arguments != Empreinte::de(&contexte.arguments.join("\0")) {
        return Err(
            "Erreur de rejeu : ce ne sont pas les arguments de l'enregistrement\n   = aide : écrivez la même suite après le nom du programme"
                .into(),
        );
    }
    contexte.graine = suite.graine;
    let suite = Rc::new(RefCell::new(suite));
    let saisies = suite.clone();
    contexte.entree = Some(Box::new(move || {
        let mut suite = saisies.borrow_mut();
        let saisie = suite.saisies.pop_front();
        if saisie.is_none() {
            suite.manque = Some("une réponse au clavier");
        }
        Ok(saisie.unwrap_or_default())
    }));
    let heures = suite.clone();
    contexte.horloge = Box::new(move || {
        let mut suite = heures.borrow_mut();
        let heure = suite.heures.pop_front();
        if heure.is_none() {
            suite.manque = Some("l'heure");
        }
        heure.unwrap_or_default()
    });
    Ok(surveiller(contexte, |empreinte| Rejeu {
        sorte: Sorte::Rejoue(suite),
        empreinte,
    }))
}

fn surveiller(
    mut contexte: Contexte,
    creer: impl FnOnce(Rc<RefCell<Empreinte>>) -> Rejeu,
) -> (Contexte, Rejeu) {
    let empreinte = Rc::new(RefCell::new(Empreinte::nouvelle()));
    contexte.seul = true;
    contexte.sortie = Box::new(Temoin {
        suite: contexte.sortie,
        empreinte: empreinte.clone(),
    });
    (contexte, creer(empreinte))
}

impl Rejeu {
    /// À appeler après l'exécution. Une erreur dit pourquoi le journal est
    /// incomplet, ou en quoi le rejeu s'écarte de l'original.
    pub fn conclure(self, code: i32) -> Result<(), String> {
        let fin = format!("{code} {}", self.empreinte.borrow().ecrite());
        match self.sorte {
            Sorte::Enregistre(journal) => {
                let mut journal = journal.borrow_mut();
                journal.noter(&format!("fin {fin}"));
                match journal.echec.take() {
                    Some(cause) => Err(format!(
                        "Erreur de fichier : le journal est incomplet ({cause})"
                    )),
                    None => Ok(()),
                }
            }
            Sorte::Rejoue(suite) => {
                let suite = suite.borrow();
                let ecart = match (&suite.manque, &suite.fin) {
                    (Some(quoi), _) => format!("il a demandé {quoi} que le journal n'a pas"),
                    (None, None) => {
                        "l'enregistrement avait été interrompu, rien ne permet de comparer".into()
                    }
                    (None, Some(attendue)) if *attendue != fin => {
                        "il n'a pas affiché la même chose ou n'a pas fini de la même façon".into()
                    }
                    _ if !suite.saisies.is_empty() || !suite.heures.is_empty() => {
                        "il n'a pas utilisé tout le journal".into()
                    }
                    _ => return Ok(()),
                };
                Err(format!(
                    "Erreur de rejeu : l'exécution s'écarte de l'original, {ecart}\n   = aide : un fichier lu par le programme ou un module importé a pu changer"
                ))
            }
        }
    }
}

fn lire(texte: &str) -> Result<Suite, String> {
    let mut lignes = texte.lines();
    if lignes.next() != Some(TITRE) {
        return Err("n'est pas un journal de Feron, ou vient d'une autre version".into());
    }
    let mut suite = Suite::default();
    for (rang, ligne) in lignes.enumerate() {
        let illisible = || format!("est abîmé à la ligne {}", rang + 2);
        let (sorte, valeur) = ligne.split_once(' ').ok_or_else(illisible)?;
        match sorte {
            "programme" => suite.programme = valeur.into(),
            "arguments" => suite.arguments = valeur.into(),
            "graine" => suite.graine = Some(valeur.parse().map_err(|_| illisible())?),
            "heure" => {
                let (ms, decalage) = valeur.split_once(' ').ok_or_else(illisible)?;
                let heure = ms.parse().ok().zip(decalage.parse().ok());
                suite.heures.push_back(heure.ok_or_else(illisible)?);
            }
            "saisie" => suite.saisies.push_back(retablir(valeur).into_bytes()),
            "fin" => suite.fin = Some(valeur.into()),
            _ => return Err(illisible()),
        }
    }
    Ok(suite)
}

/// Écrit une réponse sur une seule ligne.
fn proteger(texte: &str) -> String {
    texte
        .replace('\\', "\\\\")
        .replace('\n', "\\n")
        .replace('\r', "\\r")
}

fn retablir(texte: &str) -> String {
    let mut sortie = String::new();
    let mut lettres = texte.chars();
    while let Some(c) = lettres.next() {
        sortie.push(match (c, c == '\\') {
            (_, true) => match lettres.next() {
                Some('n') => '\n',
                Some('r') => '\r',
                Some(autre) => autre,
                None => '\\',
            },
            (c, false) => c,
        });
    }
    sortie
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::monde::Memoire;
    use crate::Session;

    fn executer(contexte: Contexte, source: &str) {
        Session::nouvelle(contexte).executer(source).unwrap();
    }

    #[test]
    fn une_execution_se_refait_a_l_identique() {
        let source = "importer hasard\nimporter dates\nnom = demander()\n\
                      afficher(nom, hasard.fraction(), dates.secondes(), hasard.nombre(1, 1000000))";
        let chemin = std::env::temp_dir().join(format!("feron-rejeu-{}", std::process::id()));
        let (premiere, seconde) = (Memoire::default(), Memoire::default());
        let mut contexte = Contexte::nouveau(premiere.clone());
        contexte.entree = Some(Box::new(|| Ok("Awa \\ Bê\r\n".into())));
        let (contexte, rejeu) = enregistrer(contexte, &chemin, source).unwrap();
        executer(contexte, source);
        rejeu.conclure(0).unwrap();

        let (contexte, rejeu) =
            rejouer(Contexte::nouveau(seconde.clone()), &chemin, source).unwrap();
        executer(contexte, source);
        rejeu.conclure(0).unwrap();
        assert_eq!(premiere.octets(), seconde.octets());
        assert!(!premiere.octets().is_empty());

        // Un autre programme est refusé, une autre fin est signalée.
        let nouveau = || Contexte::nouveau(io::sink());
        assert!(rejouer(nouveau(), &chemin, "1").is_err());
        let (contexte, rejeu) = rejouer(nouveau(), &chemin, source).unwrap();
        executer(contexte, source);
        assert!(rejeu.conclure(1).is_err());
        std::fs::remove_file(chemin).unwrap();
    }
}
