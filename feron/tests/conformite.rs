//! Chaque règle de `docs/GRAMMAIRE.md` est montrée par un programme ou par un
//! essai nommé. Changer le texte d'une règle oblige à revoir ce qui la montre.

use std::path::Path;

const REGLES: &str = include_str!("conformite.txt");

struct Cas {
    ligne: usize,
    extrait: String,
    programme: String,
    fin: Fin,
}

enum Fin {
    Sortie(String),
    Erreur(String),
    Essais(Vec<String>),
}

fn cas() -> Vec<Cas> {
    let texte = REGLES.replace("\r\n", "\n");
    let mut lus = Vec::new();
    let mut ligne = 1;
    for (rang, bloc) in texte.split("\n§ ").enumerate() {
        let debut = ligne;
        ligne += bloc.matches('\n').count() + 1;
        if rang == 0 {
            continue;
        }
        let (extrait, suite) = bloc.split_once('\n').unwrap();
        let suite = format!("\n{suite}");
        let separer = |signe: &str| {
            let (programme, fin) = suite.split_once(&format!("\n{signe} "))?;
            Some((format!("{programme}\n"), fin.trim_end().to_string()))
        };
        let (programme, fin) = None
            .or_else(|| separer(">>").map(|(p, f)| (p, essais(&f))))
            .or_else(|| separer("!!").map(|(p, f)| (p, Fin::Erreur(f))))
            .or_else(|| separer("--").map(|(p, f)| (p, Fin::Sortie(f))))
            .unwrap_or_else(|| panic!("ligne {debut} : règle sans résultat"));
        lus.push(Cas {
            ligne: debut,
            extrait: extrait.to_string(),
            programme: programme.trim_start_matches('\n').to_string(),
            fin,
        });
    }
    lus
}

fn essais(noms: &str) -> Fin {
    Fin::Essais(noms.split_whitespace().map(String::from).collect())
}

/// La page découpée en règles : une ligne de tableau, un élément de liste ou
/// un paragraphe. Le second champ est vrai si la règle doit être montrée.
fn regles(page: &str) -> Vec<(String, bool)> {
    let mut regles: Vec<(String, bool)> = Vec::new();
    let (mut suite, mut code) = (false, false);
    let page = page.replace("\r\n", "\n");
    let lignes: Vec<&str> = page.lines().collect();
    for (i, ligne) in lignes.iter().enumerate() {
        if ligne.starts_with("```") {
            code = !code;
        }
        if code || ligne.starts_with("```") || ligne.trim().is_empty() || ligne.starts_with('#') {
            suite = false;
            continue;
        }
        if ligne.starts_with('|') {
            let titre = lignes.get(i + 1).is_some_and(|l| l.starts_with("| ---"));
            let trait_ = ligne.starts_with("| ---");
            regles.push((ligne.to_string(), !titre && !trait_));
            suite = false;
        } else if let Some(texte) = ligne.strip_prefix("- ") {
            regles.push((texte.to_string(), true));
            suite = true;
        } else if suite {
            let derniere = &mut regles.last_mut().unwrap().0;
            derniere.push(' ');
            derniere.push_str(ligne.trim());
        } else {
            regles.push((ligne.to_string(), false));
            suite = true;
        }
    }
    regles
}

#[test]
fn chaque_regle_est_montree() {
    let regles = regles(include_str!("../docs/GRAMMAIRE.md"));
    let cas = cas();
    let mut manques = String::new();
    for c in &cas {
        if !regles.iter().any(|(r, _)| r.contains(&c.extrait)) {
            manques += &format!("ligne {} : absent de la page : {}\n", c.ligne, c.extrait);
        }
    }
    for (regle, _) in regles.iter().filter(|(_, a_montrer)| *a_montrer) {
        if !cas.iter().any(|c| regle.contains(&c.extrait)) {
            manques += &format!("règle sans essai : {regle}\n");
        }
    }
    assert!(manques.is_empty(), "\n{manques}");
    assert!(cas.len() > 100);
}

#[test]
fn chaque_regle_tient() {
    let essai = std::thread::Builder::new().stack_size(feron::PILE);
    essai.spawn(verifier_les_regles).unwrap().join().unwrap();
}

fn verifier_les_regles() {
    let racine = Path::new(env!("CARGO_MANIFEST_DIR"));
    let mut sources = String::new();
    for dossier in ["src", "tests"] {
        for entree in std::fs::read_dir(racine.join(dossier)).unwrap() {
            let chemin = entree.unwrap().path();
            if chemin.extension().is_some_and(|e| e == "rs") {
                sources += &std::fs::read_to_string(chemin).unwrap();
            }
        }
    }
    let mut echecs = String::new();
    for c in cas() {
        let mut sortie = Vec::new();
        let obtenu = match &c.fin {
            Fin::Essais(noms) => {
                for nom in noms {
                    let connu = match nom.contains('/') {
                        true => racine.join(nom).is_file(),
                        false => {
                            sources.contains(&format!("#[test]\nfn {nom}()"))
                                || sources.contains(&format!("#[test]\n    fn {nom}()"))
                        }
                    };
                    if !connu {
                        echecs += &format!("ligne {} : essai inconnu : {nom}\n", c.ligne);
                    }
                }
                continue;
            }
            _ => feron::executer(&c.programme, &mut sortie),
        };
        let sortie = String::from_utf8(sortie).unwrap();
        let juste = match (&c.fin, &obtenu) {
            (Fin::Sortie(attendue), Ok(_)) => sortie.trim_end() == attendue,
            (Fin::Erreur(morceau), Err(e)) => {
                let entiere = e.afficher(&c.programme, "règle");
                entiere.contains(morceau)
            }
            _ => false,
        };
        if !juste {
            let fin = match obtenu {
                Ok(_) => String::new(),
                Err(e) => e.afficher(&c.programme, "règle"),
            };
            echecs += &format!("ligne {} : {}\n{sortie}{fin}\n\n", c.ligne, c.extrait);
        }
    }
    assert!(echecs.is_empty(), "\n{echecs}");
}
