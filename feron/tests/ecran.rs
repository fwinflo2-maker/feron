//! Module `écran`, du langage jusqu'aux pixels, sans ouvrir de fenêtre.

use std::path::{Path, PathBuf};
use std::process::Command;

fn executer(nom: &str, source: &str, options: &[&str]) -> (bool, String) {
    let dossier: PathBuf = Path::new(env!("CARGO_TARGET_TMPDIR"))
        .join("ecran")
        .join(nom);
    std::fs::create_dir_all(&dossier).unwrap();
    std::fs::write(dossier.join("essai.fe"), source).unwrap();
    let sortie = Command::new(env!("CARGO_BIN_EXE_feron"))
        .args(options)
        .arg("essai.fe")
        .current_dir(&dossier)
        .env("FERON_PYTHON", "python-absent")
        .output()
        .unwrap();
    let texte = [sortie.stdout, sortie.stderr].concat();
    (
        sortie.status.success(),
        String::from_utf8_lossy(&texte).replace("\r\n", "\n"),
    )
}

const SIMPLE: &str =
    "depuis écran importer Essai, Texte\nEssai(Texte(\"a\")).capturer(\"a.png\")\n";

#[test]
#[cfg(not(feature = "bureau"))]
fn sans_moteur_le_message_dit_quoi_faire() {
    let (reussi, texte) = executer("sans", SIMPLE, &[]);
    assert!(
        !reussi && texte.contains("ce Feron n'a pas de moteur graphique"),
        "{texte}"
    );
    assert!(texte.contains("--features bureau"), "{texte}");
}

/// Le module se décrit sans moteur : seul montrer en demande un.
#[test]
fn decrire_ne_demande_pas_de_moteur() {
    let source = "depuis écran importer Bouton, Colonne, élément\nafficher(élément(Colonne(\"a\", rien, [Bouton(\"b\")]))[\"enfants\"][1][\"texte\"])\n";
    let (reussi, texte) = executer("decrire", source, &[]);
    assert!(reussi && texte == "b\n", "{texte}");
}

#[test]
fn le_mode_isole_refuse_l_ecran() {
    let (reussi, texte) = executer("isole", SIMPLE, &["--isolé"]);
    assert!(
        !reussi && texte.contains("l'écran est refusé en mode isolé"),
        "{texte}"
    );
}

#[cfg(feature = "bureau")]
mod avec {
    use super::*;

    #[test]
    fn une_variable_toujours_suit_les_gestes() {
        let source = r#"
depuis écran importer Bouton, Champ, Colonne, Essai, Texte
état = {"n": 1, "nom": ""}
toujours double = état["n"] * 2
fonction plus():
    état["n"] += 1
fonction nommer(nom):
    état["nom"] = nom
fonction vue():
    renvoyer Colonne(Texte(f"double {double}"), Bouton("Plus", plus), Champ("Nom", état["nom"], nommer))
e = Essai(vue, raccourcis={"ctrl+p": plus})
e.cliquer("Plus")
e.toucher("ctrl+p")
e.remplir("Nom", "Œdipe")
afficher(e.contient("double 6"), état["nom"])
e.fermer()
"#;
        let (reussi, texte) = executer("toujours", source, &[]);
        assert!(reussi && texte == "vrai Œdipe\n", "{texte}");
    }

    /// L'exemple sans fenêtre du guide.
    #[test]
    fn le_guide_dit_vrai() {
        let page = include_str!("../../docs/ECRAN.md").replace("\r\n", "\n");
        let suite = page.split("## Tester sans fenêtre").nth(1).unwrap();
        let source = suite
            .split("```feron\n")
            .nth(1)
            .unwrap()
            .split("```")
            .next()
            .unwrap();
        let attendu = suite
            .split("```text\n")
            .nth(1)
            .unwrap()
            .split("```")
            .next()
            .unwrap();
        let (reussi, texte) = executer("guide", source, &[]);
        assert!(reussi && texte == attendu, "{texte}");
        // Celui qui ouvre une fenêtre, montré dans un essai.
        let premier = page
            .split("```feron\n")
            .nth(1)
            .unwrap()
            .split("```")
            .next()
            .unwrap();
        let source = premier.replace("Titre, lancer", "Titre, Essai").replace(
            "lancer(vue, \"Accueil\", 480, 320)",
            "e = Essai(vue)\ne.cliquer(\"Ajouter\")\nafficher(e.contient(\"1 passages\"))",
        );
        let (reussi, texte) = executer("guide", &source, &[]);
        assert!(reussi && texte == "vrai\n", "{texte}");
    }

    #[test]
    fn un_logo_illisible_se_dit() {
        let source = "depuis écran importer lancer, Texte\nlancer(Texte(\"a\"), logo=\"LOGO\")\n";
        let (reussi, texte) = executer("logo", &source.replace("LOGO", "absent.png"), &[]);
        assert!(
            !reussi && texte.contains("impossible de lire le logo « absent.png »"),
            "{texte}"
        );
        let (reussi, texte) = executer("logo", &source.replace("LOGO", "essai.fe"), &[]);
        assert!(
            !reussi && texte.contains("n'est pas une image PNG"),
            "{texte}"
        );
    }

    #[test]
    fn l_image_est_un_png() {
        let (reussi, texte) = executer("image", SIMPLE, &[]);
        assert!(reussi, "{texte}");
        let image = Path::new(env!("CARGO_TARGET_TMPDIR")).join("ecran/image/a.png");
        assert!(std::fs::read(image)
            .unwrap()
            .starts_with(b"\x89PNG\r\n\x1a\n"));
    }

    #[test]
    fn une_erreur_dans_une_action_dit_sa_ligne() {
        let source = "depuis écran importer Bouton, Essai\nfonction casser():\n    1 / 0\nEssai(Bouton(\"x\", casser)).cliquer(\"x\")\n";
        let (reussi, texte) = executer("erreur", source, &[]);
        assert!(!reussi && texte.contains("ligne 3"), "{texte}");
    }

    #[test]
    fn une_interface_sans_fin_est_refusee() {
        let source = "depuis écran importer Colonne, Essai\nc = Colonne()\nc[\"enfants\"].ajouter(c)\nEssai(c)\n";
        let (reussi, texte) = executer("boucle", source, &[]);
        assert!(!reussi && texte.contains("plus de 120 niveaux"), "{texte}");
    }

    #[test]
    fn le_journal_ne_garde_pas_l_ecran() {
        let (reussi, texte) = executer("journal", SIMPLE, &["--enregistrer", "j"]);
        assert!(!reussi && texte.contains("moteur graphique"), "{texte}");
    }

    #[test]
    fn une_longue_liste_ne_decrit_que_le_visible() {
        let source = "\
depuis écran importer Bouton, Essai, ListeLongue
vus = []
fonction ligne(rang):
    renvoyer Bouton(f\"Agir {rang}\", fonction(): vus.ajouter(rang))
e = Essai(fonction(): ListeLongue(100000, ligne), 400, 400)
e.cliquer(\"Agir 3\")
e.défiler(\"Agir 3\", 10)
e.cliquer(\"Agir 20\")
afficher(vus, longueur(e.lire()) < 60, e.contient(\"Agir 0\"))
";
        let (reussi, texte) = executer("longue", source, &[]);
        assert!(reussi && texte == "[3, 20] vrai faux\n", "{texte}");
    }

    #[test]
    fn glisser_un_element_sur_un_autre() {
        let source = "\
depuis écran importer Bouton, Colonne, Essai, Texte
recus = []
fonction poser(quoi, place):
    recus.ajouter((quoi, place))
fonction vue():
    renvoyer Colonne(Texte(\"a\", déplaçable=\"A\"), Bouton(\"b\", déplaçable=\"B\"), Colonne(clé=\"zone\", hauteur=90, au_dépôt=poser, dépôt=\"partout\"))
e = Essai(vue)
pour chaque place dans [\"avant\", \"dans\", \"après\"]:
    e.glisser(\"a\", \"zone\", place)
e.glisser(\"b\", \"zone\")
afficher(recus)
e.glisser(\"zone\", \"a\")
";
        let (reussi, texte) = executer("glisser", source, &[]);
        assert!(
            !reussi && texte.contains("« zone » ne se déplace pas"),
            "{texte}"
        );
        let attendu =
            "[(\"A\", \"avant\"), (\"A\", \"dans\"), (\"A\", \"après\"), (\"B\", \"dans\")]\n";
        assert!(texte.starts_with(attendu), "{texte}");
    }

    #[test]
    fn un_texte_muet_ne_se_lit_pas() {
        let source = "depuis écran importer Colonne, Essai, Texte\nafficher([l[2] pour l dans Essai(Colonne(Texte(\"a\", muet=vrai), Texte(\"b\"))).lire()])\n";
        let (reussi, texte) = executer("muet", source, &[]);
        assert!(reussi && texte == "[\"b\"]\n", "{texte}");
    }

    /// Les exemples du guide qui donnent un résultat le donnent vraiment.
    #[test]
    fn guide() {
        let page = include_str!("../../docs/ECRAN.md").replace("\r\n", "\n");
        let mut faits = 0;
        for bloc in page.split("```feron\n").skip(1) {
            let (source, suite) = bloc.split_once("```").unwrap();
            let Some(attendu) = suite.strip_prefix("\n\n```text\n") else {
                continue;
            };
            let attendu = attendu.split_once("```").unwrap().0;
            let (reussi, texte) = executer("guide_exemples", source, &[]);
            assert!(reussi && texte == attendu, "{texte}");
            faits += 1;
        }
        assert!(faits >= 2);
    }
}
