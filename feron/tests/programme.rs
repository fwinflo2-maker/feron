//! Tests de l'exécutable `feron` lui-même.

use std::fs;
use std::path::{Path, PathBuf};
use std::process::{Command, Output};

fn feron(arguments: &[&str]) -> Output {
    Command::new(env!("CARGO_BIN_EXE_feron"))
        .args(arguments)
        .output()
        .unwrap()
}

fn texte(octets: &[u8]) -> String {
    String::from_utf8(octets.to_vec())
        .unwrap()
        .replace("\r\n", "\n")
}

fn fichier_temporaire(nom: &str, contenu: &[u8]) -> PathBuf {
    let chemin = Path::new(env!("CARGO_TARGET_TMPDIR")).join(nom);
    fs::write(&chemin, contenu).unwrap();
    chemin
}

#[test]
fn les_exemples_donnent_le_resultat_attendu() {
    let dossier = Path::new(env!("CARGO_MANIFEST_DIR")).join("exemples");
    let mut nombre = 0;
    for entree in fs::read_dir(dossier).unwrap() {
        let chemin = entree.unwrap().path();
        if chemin.extension().is_some_and(|e| e == "feron") {
            let sortie = feron(&[chemin.to_str().unwrap()]);
            assert!(sortie.status.success(), "{}", texte(&sortie.stderr));
            let attendu = fs::read(chemin.with_extension("attendu")).unwrap();
            assert_eq!(texte(&sortie.stdout), texte(&attendu), "{chemin:?}");
            nombre += 1;
        }
    }
    assert!(nombre >= 3);
}

#[test]
fn commande_jetons_et_arbre() {
    assert_eq!(texte(&feron(&["-c", "2 + 3 * 4"]).stdout), "14\n");
    assert_eq!(
        texte(&feron(&["--arbre", "2 + 3 * 4"]).stdout),
        "+\n├─ 2\n└─ *\n   ├─ 3\n   └─ 4\n"
    );
    assert!(texte(&feron(&["--jetons", "2 + 3"]).stdout).contains("1:3\tsymbole\t+"));
}

#[test]
fn les_erreurs_terminent_proprement() {
    let latin1 = fichier_temporaire("latin1.feron", b"afficher(\"\xe9\")");
    let faux = fichier_temporaire("faux.feron", b"afficher(1)\n1 / 0\nafficher(2)\n");
    let profond = fichier_temporaire(
        "profond.feron",
        format!("{}1", "-".repeat(200_000)).as_bytes(),
    );
    let long = fichier_temporaire(
        "long.feron",
        format!("1{}", " + 1".repeat(200_000)).as_bytes(),
    );
    let limite = fichier_temporaire(
        "limite.feron",
        format!("afficher(1{})", " + 1".repeat(990)).as_bytes(),
    );
    assert_eq!(texte(&feron(&[limite.to_str().unwrap()]).stdout), "991\n");

    let sortie = feron(&[faux.to_str().unwrap()]);
    assert_eq!(texte(&sortie.stdout), "1\n");
    assert!(texte(&sortie.stderr).contains("ligne 2, colonne 3"));

    for arguments in [
        vec![latin1.to_str().unwrap()],
        vec![faux.to_str().unwrap()],
        vec![profond.to_str().unwrap()],
        vec![long.to_str().unwrap()],
        vec!["introuvable.feron"],
        vec!["-c", "1 +"],
    ] {
        let sortie = feron(&arguments);
        assert_eq!(sortie.status.code(), Some(1), "{arguments:?}");
        assert!(texte(&sortie.stderr).starts_with("Erreur"), "{arguments:?}");
    }
    assert_eq!(feron(&["--inconnu"]).status.code(), Some(2));
}
