//! Les exemples des guides s'exécutent et donnent le résultat écrit dessous.
//! Un bloc `feron` suivi d'un bloc `text` est un exemple avec son résultat.

fn exemples(page: &str) -> Vec<(usize, String, Option<String>)> {
    let page = page.replace("\r\n", "\n");
    let mut trouves: Vec<(usize, String, Option<String>)> = Vec::new();
    let mut bloc: Option<(String, usize, String)> = None;
    let mut suit = false;
    for (i, ligne) in page.lines().enumerate() {
        match (&mut bloc, ligne.strip_prefix("```")) {
            (None, Some(genre)) => bloc = Some((genre.to_string(), i + 1, String::new())),
            (Some((genre, debut, texte)), Some(_)) => {
                if genre == "feron" {
                    trouves.push((*debut, texte.clone(), None));
                } else if genre == "text" && suit {
                    trouves.last_mut().unwrap().2 = Some(texte.clone());
                }
                suit = genre == "feron";
                bloc = None;
            }
            (Some((_, _, texte)), None) => {
                texte.push_str(ligne);
                texte.push('\n');
            }
            (None, None) if !ligne.trim().is_empty() => suit = false,
            _ => {}
        }
    }
    trouves
}

fn verifier(nom: &str, page: &str, attendus: usize) {
    let trouves = exemples(page);
    assert!(
        trouves.len() >= attendus,
        "{nom} : {} exemples",
        trouves.len()
    );
    for (ligne, source, attendu) in trouves {
        let mut sortie = Vec::new();
        if let Err(e) = feron::executer(&source, &mut sortie) {
            panic!("{nom}, ligne {ligne} : {}", e.afficher(&source, nom));
        }
        if let Some(attendu) = attendu {
            assert_eq!(
                String::from_utf8(sortie).unwrap(),
                attendu,
                "{nom}, ligne {ligne}"
            );
        }
    }
}

#[test]
fn guide_des_objets() {
    verifier("OBJETS.md", include_str!("../../docs/OBJETS.md"), 6);
}

#[test]
fn guide_du_vocabulaire() {
    verifier(
        "VOCABULAIRE.md",
        include_str!("../../docs/VOCABULAIRE.md"),
        1,
    );
}

#[test]
fn reference_de_la_langue() {
    verifier("LANGUE.md", include_str!("../../docs/LANGUE.md"), 1);
}

#[test]
fn guide_de_feron_metier() {
    verifier("METIER.md", include_str!("../../docs/METIER.md"), 2);
}

#[test]
fn proposition_des_enumerations() {
    let page = include_str!("../../docs/propositions/FER-0003-choix-et-enumerations.md");
    verifier("FER-0003", page, 1);
}

#[test]
fn guide_des_trois_instructions() {
    verifier("PILIERS.md", include_str!("../../docs/PILIERS.md"), 9);
}
