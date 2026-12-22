//! `feron tester` : exécute les fonctions `test_...` d'un projet.
//!
//! Chaque fichier s'exécute dans son propre processus : un programme qui
//! s'arrête, se bloque ou modifie ses variables ne gêne pas les autres.

use crate::ast::Action;
use crate::commande::{lire, signaler, ECHEC, SUCCES, USAGE};
use crate::erreurs::Erreur;
use crate::verification::fichiers_de;
use crate::{Contexte, Session};
use std::io::{self, Read, Write};
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

/// Début des lignes que le processus d'un fichier adresse à celui qui l'a
/// lancé. Un programme n'écrit pas ce caractère par accident.
const MARQUE: char = '\u{1}';
const DELAI: u64 = 60;

/// Prépare la commande qui exécute un fichier de tests.
pub type Preparer<'a> = &'a dyn Fn(&Path, &str, &[&str]) -> Command;

/// `feron tester [--seulement mot] [--délai secondes] [chemins]`
pub fn commander(arguments: &[&str], preparer: Preparer) -> i32 {
    let (mut mot, mut delai, mut chemins) = ("", DELAI, Vec::new());
    let mut suite = arguments.iter();
    while let Some(argument) = suite.next() {
        match *argument {
            "--seulement" => match suite.next() {
                Some(choix) => mot = choix,
                None => return usage("--seulement attend une partie du nom des tests"),
            },
            "--delai" | "--délai" => match suite.next().and_then(|s| s.parse().ok()) {
                Some(secondes) => delai = secondes,
                None => return usage("--délai attend un nombre de secondes"),
            },
            option if option.starts_with('-') => {
                return usage(&format!("« {option} » est inconnue de feron tester"))
            }
            chemin => chemins.push(chemin),
        }
    }
    let fichiers = match chercher(&chemins) {
        Ok(fichiers) => fichiers,
        Err(message) => return signaler(&message),
    };
    if fichiers.is_empty() {
        return signaler(
            "Aucun fichier de tests trouvé\n   = aide : nommez-le test_calculs.feron et écrivez-y des fonctions test_addition():",
        );
    }
    let debut = Instant::now();
    let mut total = Bilan::default();
    for fichier in &fichiers {
        let bilan = executer(fichier, mot, Duration::from_secs(delai), preparer);
        total.reussis += bilan.reussis;
        total.echoues += bilan.echoues;
    }
    let s = |n: usize| if n > 1 { "s" } else { "" };
    dire(&format!(
        "\n{} test{} réussi{}, {} échec{}, en {} ms",
        total.reussis,
        s(total.reussis),
        s(total.reussis),
        total.echoues,
        s(total.echoues),
        debut.elapsed().as_millis()
    ));
    if total.reussis + total.echoues == 0 {
        return signaler("Aucun test ne correspond");
    }
    if total.echoues > 0 {
        ECHEC
    } else {
        SUCCES
    }
}

fn usage(message: &str) -> i32 {
    signaler(&format!(
        "{message}\n   = aide : feron tester --seulement panier --délai 10 tests"
    ));
    USAGE
}

/// Une sortie fermée n'arrête pas la commande.
fn dire(texte: &str) {
    let _ = writeln!(io::stdout(), "{texte}");
}

/// Fichiers donnés, ou fichiers de tests des dossiers donnés.
fn chercher(chemins: &[&str]) -> Result<Vec<PathBuf>, String> {
    let mut fichiers = Vec::new();
    let ici = ["."];
    for chemin in if chemins.is_empty() { &ici } else { chemins } {
        let chemin = Path::new(chemin);
        let mut trouves = fichiers_de(chemin)?;
        if chemin.is_dir() {
            trouves.retain(|f| {
                let nom = f.file_stem().unwrap_or_default().to_string_lossy();
                nom.starts_with("test_") || nom.ends_with("_test")
            });
        }
        fichiers.extend(trouves);
    }
    Ok(fichiers)
}

#[derive(Default)]
struct Bilan {
    reussis: usize,
    echoues: usize,
}

fn executer(fichier: &Path, mot: &str, delai: Duration, preparer: Preparer) -> Bilan {
    let court = fichier.strip_prefix(".").unwrap_or(fichier);
    let nom = court.display().to_string();
    dire(&nom);
    let mut bilan = Bilan::default();
    let mut rater = |message: &str| {
        bilan.echoues += 1;
        dire(&format!(
            "  ÉCHEC  {}",
            message.trim_end().replace('\n', "\n         ")
        ));
    };
    let source = match lire(&nom) {
        Ok(source) => source,
        Err(message) => {
            rater(&message);
            return bilan;
        }
    };
    let mut commande = preparer(court, &source, &["--essai", &nom, mot]);
    commande
        .stdin(Stdio::null())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped());
    let mut enfant = match commande.spawn() {
        Ok(enfant) => enfant,
        Err(cause) => {
            rater(&format!("impossible de lancer Feron ({cause})"));
            return bilan;
        }
    };
    let sortie = suivre(enfant.stdout.take());
    let erreurs = suivre(enfant.stderr.take());
    let debut = Instant::now();
    let fini = loop {
        match enfant.try_wait() {
            Ok(None) if debut.elapsed() < delai => std::thread::sleep(Duration::from_millis(5)),
            Ok(None) => {
                let _ = enfant.kill();
                let _ = enfant.wait();
                break false;
            }
            Ok(Some(_)) | Err(_) => break true,
        }
    };
    let (sortie, erreurs) = (sortie.texte(fini), erreurs.texte(fini));

    // Ce qu'un test affiche ne se montre que s'il échoue.
    let (mut affiche, mut termine) = (String::new(), false);
    for ligne in sortie.lines() {
        let Some((avant, message)) = ligne.split_once(MARQUE) else {
            affiche.push_str(ligne);
            affiche.push('\n');
            continue;
        };
        affiche.push_str(avant);
        match message.split_once(' ') {
            Some(("réussi", test)) => {
                bilan.reussis += 1;
                dire(&format!("  réussi {test}"));
            }
            Some(("échec", suite)) => {
                bilan.echoues += 1;
                let suite = suite.replace(MARQUE, "\n         ");
                dire(&format!("  ÉCHEC  {suite}"));
                montrer("affiché", &affiche);
            }
            _ => termine = true,
        }
        affiche.clear();
    }
    if !termine {
        bilan.echoues += 1;
        dire(&if fini {
            "  ÉCHEC  le programme s'est arrêté avant la fin des tests".to_string()
        } else {
            format!("  ÉCHEC  arrêté après {} s", delai.as_secs())
        });
        montrer("affiché", &affiche);
        montrer("erreurs", &erreurs);
    }
    bilan
}

fn montrer(titre: &str, texte: &str) {
    if !texte.trim().is_empty() {
        dire(&format!(
            "         {titre} :\n         | {}",
            texte.trim_end().replace('\n', "\n         | ")
        ));
    }
}

/// Lit un tuyau dans un autre fil, pour qu'il ne se remplisse pas.
struct Suivi {
    octets: Arc<Mutex<Vec<u8>>>,
    fil: Option<std::thread::JoinHandle<()>>,
}

fn suivre(tuyau: Option<impl Read + Send + 'static>) -> Suivi {
    /// Un programme trop bavard ne doit pas remplir la mémoire.
    const GARDES: usize = 8 * 1024 * 1024;
    let octets = Arc::new(Mutex::new(Vec::new()));
    let partage = octets.clone();
    let fil = tuyau.map(|mut tuyau| {
        std::thread::spawn(move || {
            let mut bloc = [0; 8192];
            while let Ok(n @ 1..) = tuyau.read(&mut bloc) {
                if let Ok(mut octets) = partage.lock() {
                    if octets.len() < GARDES {
                        octets.extend_from_slice(&bloc[..n]);
                    }
                }
            }
        })
    });
    Suivi { octets, fil }
}

impl Suivi {
    /// `attendre` est faux après un arrêt forcé : un programme lancé par le
    /// test peut encore tenir le tuyau ouvert.
    fn texte(self, attendre: bool) -> String {
        if let (true, Some(fil)) = (attendre, self.fil) {
            let _ = fil.join();
        }
        let octets = self.octets.lock().map(|o| o.clone()).unwrap_or_default();
        String::from_utf8_lossy(&octets).replace("\r\n", "\n")
    }
}

/// Exécute un fichier puis ses fonctions `test_...` dont le nom contient
/// `mot`, dans le processus lancé par [`commander`].
pub fn executer_fichier(contexte: Contexte, source: &str, chemin: &str, mot: &str) -> i32 {
    let mut session = Session::nouvelle(contexte);
    let fichier = Path::new(chemin);
    session.programme(fichier);
    let dire = |session: &Session, texte: &str| {
        let texte = texte.trim_end().replace('\n', &MARQUE.to_string());
        let _ = session.ecrire(&format!("{MARQUE}{texte}\n"));
        let _ = session.vider_la_sortie();
    };
    let programme = session
        .preparer(Some(fichier))
        .and_then(|()| session.analyser(source));
    let tests: Vec<String> = match &programme {
        Ok(programme) => programme
            .iter()
            .filter_map(|i| match &i.action {
                Action::Fonction(v, _) if v.nom.starts_with("test_") => Some(v.nom.to_string()),
                _ => None,
            })
            .collect(),
        Err(_) => Vec::new(),
    };
    let lancee = programme.and_then(|p| session.executer_arbre(p, source));
    if let Err(erreur) = lancee {
        dire(
            &session,
            &format!("échec {}", expliquer(&erreur, source, chemin)),
        );
        dire(&session, "fin");
        return ECHEC;
    }
    let mut code = SUCCES;
    for test in tests.iter().filter(|t| t.contains(mot)) {
        let debut = Instant::now();
        match session.executer(&format!("{test}()")) {
            Ok(_) => {
                let ms = debut.elapsed().as_millis();
                dire(&session, &format!("réussi {test} ({ms} ms)"));
            }
            Err(erreur) => {
                code = ECHEC;
                let detail = expliquer(&erreur, source, chemin);
                dire(&session, &format!("échec {test}\n{detail}"));
            }
        }
    }
    dire(&session, "fin");
    code
}

/// Une attente déçue montre la ligne du test, et non celle du module
/// `attentes`.
fn expliquer(erreur: &Erreur, source: &str, chemin: &str) -> String {
    let fournie = erreur
        .source()
        .is_some_and(|s| s.nom.starts_with("attentes.feron"));
    let appel = erreur.trace.as_ref().and_then(|t| t.appels.first());
    match appel {
        Some((_, ligne)) if fournie => {
            let texte = source.lines().nth(ligne.saturating_sub(1)).unwrap_or("");
            format!(
                "{}\n--> {chemin}, ligne {ligne}\n{ligne} | {}",
                erreur.message,
                texte.trim()
            )
        }
        _ => erreur.afficher(source, chemin),
    }
}
