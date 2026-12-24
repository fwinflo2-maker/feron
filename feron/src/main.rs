// Trois exceptions : `python.rs` laisse Ctrl+C à Python, `heure.rs` lit l'heure
// locale de Windows, `memoire.rs` compte les octets réservés.
#![deny(unsafe_code)]

#[cfg(feature = "bureau")]
mod bureau;
mod fuseau;
mod heure;
#[cfg(feature = "https")]
mod https;
#[cfg(all(feature = "bureau", windows))]
mod ide;
mod memoire;
mod paquets;
mod projet;
mod python;

use feron::commande::{self, signaler};
use feron::monde::{a_besoin_de_python, horloge, lire_ligne, racine_des_tests, Borne, Bureau};
use feron::{essais, lexer, rejeu, verification, Contexte};
use std::io::{self, BufWriter, IsTerminal, Write};
use std::path::Path;
use std::process::{Command, ExitCode};
use std::rc::Rc;

const USAGE: &str = "\
Utilisation :
  feron                      ouvre la console interactive
  feron programme.fe      exécute un fichier ; ce qui suit va au programme
  feron -c \"2 + 3 * 4\"       exécute un texte et montre sa valeur
  feron verifier             cherche les erreurs du dossier, sans l'exécuter
  feron verifier essai.fe cherche celles d'un fichier et de ses modules
  feron verifier --types     compare aussi les types que vous avez écrits
  feron suivre essai.fe   le relance quand un fichier change ; une fenêtre
                             reste ouverte et garde ce qu'elle montre
  feron ide                  ouvre l'IDE : écrire, dessiner, exécuter, déboguer ;
                             un dossier ou un fichier peut suivre (Windows)
  feron concevoir vue.fe  dessine une interface et l'écrit en Feron
  feron profiler essai.fe montre où passe le temps
  feron tester               exécute les fonctions test_... du projet
  feron formater             met en page les fichiers du dossier
  feron formater --vérifier  dit ceux qui sont à mettre en page, sans y toucher
  feron moderniser           remplace les anciens mots du langage (expérimental)
  feron vocabulaire          montre les mots du langage et leur sens

Projets et bibliothèques Python :
  feron nouveau mon-projet   crée un projet
  feron installer flask      installe une bibliothèque dans le projet
  feron installer            installe tout ce que le projet énumère
  feron python               montre le Python employé

Paquets écrits en Feron :
  feron paquet               montre ceux du projet
  feron paquet nouveau geo   crée un paquet à partager
  feron paquet ajouter ../geo
                             ajoute un paquet : un dossier ou une adresse Git,
                             suivie de #dossier s'il n'est pas à la racine
  feron paquet retirer geo   le retire du projet

À placer avant le nom du programme (expérimental, sans Python) :
  feron --isolé essai.fe  refuse l'accès aux fichiers
  feron --tours 1000000 ...  arrête le programme après ce nombre d'étapes
  feron --mémoire 256 ...    l'arrête s'il emploie plus de 256 Mio
  feron --enregistrer j ...  note dans le journal j l'heure, le hasard et le clavier
  feron --rejouer j ...      refait la même exécution
  feron --types ...          vérifie pendant l'exécution les types écrits,
                             avec ou sans Python ; vaut aussi pour « tester »

Pour comprendre l'interpréteur :
  feron diagnostic           examine l'installation, sans rien changer
  feron serveur              renseigne un éditeur de texte (protocole LSP)
  feron deboguer             exécute pas à pas pour un éditeur (protocole DAP)
  feron --jetons \"2 + 3\"     montre les jetons produits par le lexer
  feron --arbre \"2 + 3\"      montre l'arbre produit par le parser
  feron --version | --aide";

fn main() -> ExitCode {
    let execution = std::thread::Builder::new()
        .stack_size(feron::PILE)
        .spawn(lancer)
        .map(|fil| fil.join());
    match execution {
        // Un code au-delà de 255 garde sa valeur là où le système le permet.
        Ok(Ok(code)) => std::process::exit(code),
        _ => ExitCode::from(70),
    }
}

#[cfg(feature = "bureau")]
fn bureau_du_systeme() -> Option<Rc<dyn Bureau>> {
    Some(Rc::new(bureau::Ecran::default()))
}

#[cfg(not(feature = "bureau"))]
fn bureau_du_systeme() -> Option<Rc<dyn Bureau>> {
    None
}

/// Contexte d'un programme qui n'a pas besoin de Python.
fn contexte(racine: Option<&Path>, arguments: &[&str]) -> Contexte {
    let sortie = io::stdout();
    // Vers un fichier ou un autre programme, écrire par gros blocs est bien
    // plus rapide ; dans un terminal, chaque ligne s'affiche tout de suite.
    let suivie = ["FERON_DEBOGUEUR", "FERON_SORTIE_DIRECTE"]
        .iter()
        .any(|v| std::env::var_os(v).is_some());
    let sortie: Box<dyn Write> = if sortie.is_terminal() || suivie {
        Box::new(sortie)
    } else {
        Box::new(BufWriter::new(sortie))
    };
    Contexte {
        entree: Some(Box::new(|| lire_ligne(&mut io::stdin().lock()))),
        racine: racine.map(Path::to_path_buf),
        horloge: horloge(heure::decalage),
        fuseaux: fuseau::decalage,
        arguments: arguments.iter().map(|a| a.to_string()).collect(),
        bureau: bureau_du_systeme(),
        #[cfg(feature = "https")]
        protection: Some(&https::Https),
        ..Contexte::nouveau(sortie)
    }
}

fn lancer() -> i32 {
    let arguments: Vec<String> = std::env::args_os()
        .skip(1)
        .map(|a| a.to_string_lossy().into_owned())
        .collect();
    let arguments: Vec<&str> = arguments.iter().map(String::as_str).collect();
    commander(&arguments)
}

fn commander(arguments: &[&str]) -> i32 {
    match arguments {
        [] => match dans_python(Path::new("."), arguments) {
            Some(code) => code,
            None => commande::console(contexte(None, &[])),
        },
        ["--aide" | "--help" | "-h"] => dire(USAGE),
        ["--version" | "-V"] => dire(concat!("Feron ", env!("CARGO_PKG_VERSION"))),
        ["-c", source, suite @ ..] => {
            let ici = Path::new(".");
            if a_besoin_de_python(source, Some(ici), None) {
                if let Some(code) = dans_python(ici, arguments) {
                    return code;
                }
            }
            commande::executer(contexte(Some(ici), suite), source, "commande", None, true)
        }
        ["suivre", chemin, suite @ ..] => {
            feron::rechargement::commander(chemin, suite, &preparer_essai)
        }
        ["concevoir", fichier] => concevoir(fichier),
        ["ide"] => ouvrir_l_ide(None),
        ["ide", vise] => ouvrir_l_ide(Some(vise)),
        ["profiler", suite @ ..] if !suite.is_empty() => {
            std::env::set_var("FERON_PROFIL", "1");
            commander(suite)
        }
        ["--types", suite @ ..] if !suite.is_empty() => {
            // Le Python qui exécute peut-être la suite hérite de ce réglage.
            std::env::set_var("FERON_TYPES", "1");
            commander(suite)
        }
        ["nouveau", nom] => projet::nouveau(nom),
        ["installer", paquets @ ..] => projet::installer(paquets),
        ["paquet", suite @ ..] => paquets::commander(suite),
        ["python"] => projet::diagnostic(),
        ["diagnostic"] => projet::installation(),
        ["serveur"] => {
            feron::serveur::commander(&|modules| python::trouver(Path::new("."))?.connus(modules))
        }
        ["deboguer" | "déboguer"] => feron::adaptateur::commander(),
        ["moderniser", suite @ ..] => feron::vocabulaire::commander_moderniser(suite),
        ["vocabulaire", suite @ ..] => feron::vocabulaire::commander(suite),
        ["formater", suite @ ..] => feron::formatage::commander(suite),
        ["tester", suite @ ..] => essais::commander(suite, &preparer_essai),
        ["--essai", chemin, mot] => essayer(chemin, mot),
        ["verifier" | "vérifier", suite @ ..]
            if suite.iter().all(|a| !a.starts_with('-') || *a == "--types")
                && suite.iter().filter(|a| **a != "--types").count() <= 1 =>
        {
            let chemin = suite.iter().find(|a| **a != "--types").unwrap_or(&".");
            verifier(chemin, suite.contains(&"--types"))
        }
        ["--jetons", source] => match lexer::decouper(source) {
            Ok(jetons) => {
                let lignes: Vec<String> = jetons
                    .iter()
                    .map(|j| {
                        format!(
                            "{}:{}\t{}\t{}",
                            j.etendue.ligne,
                            j.etendue.colonne,
                            j.genre.famille(),
                            j.genre
                        )
                    })
                    .collect();
                dire(&lignes.join("\n"))
            }
            Err(e) => signaler(&e.afficher(source, "commande")),
        },
        ["--arbre", source] => match feron::analyser(source) {
            Ok(programme) => {
                let arbres: Vec<String> = programme.iter().map(|i| i.arbre().dessiner()).collect();
                dire(&arbres.join("\n"))
            }
            Err(e) => signaler(&e.afficher(source, "commande")),
        },
        [chemin, suite @ ..] if !chemin.starts_with('-') => {
            let source = match commande::lire(chemin) {
                Ok(source) => source,
                Err(message) => return signaler(&message),
            };
            let fichier = Path::new(chemin);
            let racine = fichier.parent();
            if a_besoin_de_python(&source, racine, Some(fichier)) {
                if let Some(code) = dans_python(racine.unwrap_or(fichier), arguments) {
                    return code;
                }
            }
            commande::executer(
                contexte(racine, suite),
                &source,
                chemin,
                Some(fichier),
                false,
            )
        }
        [option, ..] if OPTIONS.contains(option) => avec_options(arguments),
        _ => {
            let _ = signaler(USAGE);
            commande::USAGE
        }
    }
}

#[cfg(all(feature = "bureau", windows))]
fn ouvrir_l_ide(vise: Option<&str>) -> i32 {
    match ide::commander(vise) {
        Ok(()) => commande::SUCCES,
        Err(raison) => signaler(&raison),
    }
}

#[cfg(not(all(feature = "bureau", windows)))]
fn ouvrir_l_ide(_: Option<&str>) -> i32 {
    signaler("Feron IDE demande Feron UI, qui n'ouvre de fenêtre que sous Windows pour l'instant")
}

/// Ouvre le concepteur visuel, une application écrite en Feron.
fn concevoir(fichier: &str) -> i32 {
    const DESSIN: &str = include_str!("../../applications/concepteur/dessin.fe");
    const CONCEPTEUR: &str = include_str!("../../applications/concepteur/concepteur.fe");
    if cfg!(not(all(feature = "bureau", windows))) {
        return signaler("Le concepteur visuel demande Feron UI, qui n'ouvre de fenêtre que sous Windows pour l'instant");
    }
    // Ses deux fichiers n'en font plus qu'un : rien à chercher sur le disque.
    let suite: Vec<&str> = CONCEPTEUR
        .lines()
        .filter(|l| !l.starts_with("depuis dessin importer "))
        .collect();
    let source = format!("{DESSIN}\n{}\n", suite.join("\n"));
    commande::executer(
        contexte(None, &[fichier]),
        &source,
        "concepteur.fe",
        None,
        false,
    )
}

/// Exécute la commande dans Python. `None` s'il n'est pas installé : Feron
/// continue alors seul et explique ce qui manque au moment de l'import.
fn dans_python(dossier: &Path, arguments: &[&str]) -> Option<i32> {
    let python = python::trouver(dossier)?;
    let pont = python::pont()?;
    Some(python::remplacer(python::preparer(
        &python, &pont, arguments,
    )))
}

/// Options qui précèdent le nom d'un programme.
const OPTIONS: [&str; 7] = [
    "--isolé",
    "--isole",
    "--tours",
    "--mémoire",
    "--memoire",
    "--enregistrer",
    "--rejouer",
];

/// Exécute un programme sans Python, dans des conditions choisies.
fn avec_options(arguments: &[&str]) -> i32 {
    let mal_ecrit = |message: &str| {
        signaler(&format!(
            "{message}\n   = aide : feron --isolé --tours 1000000 programme.fe"
        ));
        commande::USAGE
    };
    let (mut isole, mut tours, mut journal) = (false, u64::MAX, None);
    let mut memoire = None;
    let mut suite = arguments.iter();
    let chemin = loop {
        match suite.next().copied() {
            Some("--isolé" | "--isole") => isole = true,
            Some("--tours") => match suite.next().and_then(|n| n.parse().ok()) {
                Some(n) => tours = n,
                None => return mal_ecrit("--tours attend un nombre entier"),
            },
            Some("--mémoire" | "--memoire") => {
                let lue = suite.next().and_then(|n| n.parse::<usize>().ok());
                match lue.and_then(|n| n.checked_mul(1024 * 1024)) {
                    Some(limite @ 1..) => memoire = Some(limite),
                    _ => return mal_ecrit("--mémoire attend un nombre entier de Mio"),
                }
            }
            Some(option @ ("--enregistrer" | "--rejouer")) => match suite.next() {
                Some(chemin) if journal.is_none() => {
                    journal = Some((option == "--enregistrer", Path::new(chemin)));
                }
                _ => return mal_ecrit("--enregistrer et --rejouer attendent un seul journal"),
            },
            Some(option) if option.starts_with('-') => {
                return mal_ecrit(&format!("« {option} » est une option inconnue"))
            }
            Some(chemin) => break chemin,
            None => return mal_ecrit("il manque le nom du programme"),
        }
    };
    let source = match commande::lire(chemin) {
        Ok(source) => source,
        Err(message) => return signaler(&message),
    };
    let fichier = Path::new(chemin);
    let racine = fichier.parent();
    if journal.is_some() && !isole && a_besoin_de_python(&source, racine, Some(fichier)) {
        return signaler(
            "Erreur de rejeu : ce programme se sert de Python, qui ne se rejoue pas\n   = aide : retirez les bibliothèques Python du programme",
        );
    }
    let mut contexte = Contexte {
        isole,
        tours_max: tours,
        memoire: memoire.map(|limite| {
            memoire::limiter(limite);
            Borne {
                limite,
                prise: memoire::prise,
            }
        }),
        ..contexte(racine, suite.as_slice())
    };
    if journal.is_some() {
        // Le journal ne garde pas ce qui se passe dans une fenêtre.
        contexte.bureau = None;
    }
    let surveille = match journal {
        None => return commande::executer(contexte, &source, chemin, Some(fichier), false),
        Some((true, journal)) => rejeu::enregistrer(contexte, journal, &source),
        Some((false, journal)) => rejeu::rejouer(contexte, journal, &source),
    };
    match surveille {
        Err(message) => signaler(&message),
        Ok((contexte, rejeu)) => {
            let code = commande::executer(contexte, &source, chemin, Some(fichier), false);
            match rejeu.conclure(code) {
                Ok(()) => code,
                Err(message) => signaler(&message),
            }
        }
    }
}

/// Processus d'un fichier de tests, dans Python si le fichier s'en sert.
fn preparer_essai(fichier: &Path, source: &str, arguments: &[&str]) -> Command {
    let racine = racine_des_tests(fichier);
    if a_besoin_de_python(source, Some(racine), Some(fichier)) {
        let python = python::trouver(racine);
        if let (Some(python), Some(pont)) = (python, python::pont()) {
            return python::preparer(&python, &pont, arguments);
        }
    }
    let feron = std::env::current_exe().unwrap_or_else(|_| "feron".into());
    let mut commande = Command::new(feron);
    commande.args(arguments);
    commande
}

fn essayer(chemin: &str, mot: &str) -> i32 {
    match commande::lire(chemin) {
        Ok(source) => {
            let contexte = Contexte {
                entree: None,
                ..contexte(Some(racine_des_tests(Path::new(chemin))), &[])
            };
            essais::executer_fichier(contexte, &source, chemin, mot)
        }
        Err(message) => signaler(&message),
    }
}

fn verifier(chemin: &str, types: bool) -> i32 {
    let ici = Path::new(chemin);
    let dossier = match ici.parent() {
        Some(parent) if !ici.is_dir() => parent,
        _ => ici,
    };
    verification::commander(chemin, types, &|modules| {
        python::trouver(dossier)?.connus(modules)
    })
}

/// Écrit sur la sortie ; un tuyau fermé termine proprement, sans panique.
fn dire(texte: &str) -> i32 {
    match writeln!(io::stdout(), "{texte}") {
        Ok(()) => commande::SUCCES,
        Err(_) => commande::ECHEC,
    }
}
