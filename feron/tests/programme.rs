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

/// Ce qu'un programme publié doit afficher. La sortie de sa version reste dans
/// « .attendu » ; si `pourquoi` en dit plus depuis, « .explication » le montre.
/// Seules les branches d'une explication ont le droit de différer.
fn publie(chemin: &Path, attendu: String) -> String {
    let Ok(nouvelle) = fs::read(chemin.with_extension("explication")) else {
        return attendu;
    };
    let nouvelle = texte(&nouvelle);
    let resultats = |t: &str| -> Vec<String> {
        let branche = |l: &&str| !l.starts_with(['├', '│', '└', ' ']);
        t.lines().filter(branche).map(str::to_string).collect()
    };
    assert_eq!(resultats(&nouvelle), resultats(&attendu), "{chemin:?}");
    nouvelle
}

/// Exécute les programmes d'un dossier et compare ce qu'ils affichent.
fn comparer(dossier: &str) -> usize {
    let dossier = Path::new(env!("CARGO_MANIFEST_DIR")).join(dossier);
    let mut nombre = 0;
    for entree in fs::read_dir(dossier).unwrap() {
        let chemin = entree.unwrap().path();
        if chemin
            .extension()
            .is_some_and(|e| e == "fe" || e == "feron")
        {
            let sortie = feron(&[chemin.to_str().unwrap()]);
            assert!(sortie.status.success(), "{}", texte(&sortie.stderr));
            let attendu = fs::read(chemin.with_extension("attendu")).unwrap();
            assert_eq!(
                texte(&sortie.stdout),
                publie(&chemin, texte(&attendu)),
                "{chemin:?}"
            );
            nombre += 1;
        }
    }
    nombre
}

#[test]
fn les_exemples_donnent_le_resultat_attendu() {
    assert!(comparer("exemples") >= 7);
    assert_eq!(comparer("exemples/metiers"), 5);
}

/// Ce qu'un programme de tous les jours demande aux textes, aux dates et aux
/// fichiers, sur une machine où Python n'existe pas.
#[test]
fn textes_dates_et_fichiers_se_passent_de_python() {
    let ici = Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/besoins");
    let travail = Path::new(env!("CARGO_TARGET_TMPDIR")).join("besoins");
    let _ = fs::remove_dir_all(&travail);
    fs::create_dir_all(&travail).unwrap();
    for nom in ["textes", "dates", "fichiers"] {
        let sortie = Command::new(env!("CARGO_BIN_EXE_feron"))
            .arg(ici.join(nom).with_extension("fe"))
            .current_dir(&travail)
            .env("FERON_PYTHON", "python-absent")
            .output()
            .unwrap();
        assert!(sortie.status.success(), "{}", texte(&sortie.stderr));
        let attendu = fs::read(ici.join(nom).with_extension("attendu")).unwrap();
        assert_eq!(texte(&sortie.stdout), texte(&attendu), "{nom}");
    }
}

/// Les programmes livrés avec les versions publiées, tels qu'ils étaient :
/// ces fichiers ne se corrigent pas, c'est le langage qui doit les accepter.
/// Ceux qui se servent de Python passent par `outils/essayer.py`.
#[test]
fn les_programmes_des_anciennes_versions_marchent_encore() {
    assert_eq!(comparer("tests/anciens/0.3"), 12);
    assert_eq!(comparer("tests/anciens/0.4"), 13);
    assert_eq!(comparer("tests/anciens/0.5"), 13);
    assert_eq!(comparer("tests/anciens/0.6"), 13);
    assert_eq!(comparer("tests/anciens/0.7"), 13);
    assert_eq!(comparer("tests/anciens/0.8"), 13);
    assert_eq!(comparer("tests/anciens/0.9"), 13);
    assert_eq!(comparer("tests/anciens/0.10"), 13);
    assert_eq!(comparer("tests/anciens/0.11"), 13);
    assert_eq!(comparer("tests/anciens/0.12"), 13);
    assert_eq!(comparer("tests/anciens/0.13"), 13);
    assert_eq!(comparer("tests/anciens/0.14"), 13);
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

/// `--mémoire` arrête un programme qui garde tout, et laisse finir celui dont
/// les valeurs se désignent entre elles mais ne servent plus.
#[test]
fn la_memoire_est_bornee() {
    let garde = fichier_temporaire(
        "garde.fe",
        "l = []\ntant que vrai:\n    l.ajouter(\"x\" * 1000 + texte(longueur(l)))\n".as_bytes(),
    );
    let sortie = feron(&["--mémoire", "32", garde.to_str().unwrap()]);
    assert_eq!(sortie.status.code(), Some(130));
    let message = texte(&sortie.stderr);
    assert!(message.contains("plus de 32 Mio"), "{message}");
    assert!(message.contains("ligne "), "{message}");

    let cercles = fichier_temporaire(
        "cercles.fe",
        "classe O:\n    rien\npour i dans intervalle(3000):\n    a = O()\n    a.moi = a\n    a.poids = \"x\" * 100000\nafficher(\"fini\")\n"
            .as_bytes(),
    );
    let sortie = feron(&["--mémoire", "32", cercles.to_str().unwrap()]);
    assert_eq!(texte(&sortie.stdout), "fini\n", "{}", texte(&sortie.stderr));

    let sortie = feron(&["--mémoire", "beaucoup", cercles.to_str().unwrap()]);
    assert_eq!(sortie.status.code(), Some(2));
}

#[test]
fn les_erreurs_terminent_proprement() {
    let latin1 = fichier_temporaire("latin1.fe", b"afficher(\"\xe9\")");
    let faux = fichier_temporaire("faux.fe", b"afficher(1)\n1 / 0\nafficher(2)\n");
    let profond = fichier_temporaire("profond.fe", format!("{}1", "-".repeat(200_000)).as_bytes());
    let long = fichier_temporaire("long.fe", format!("1{}", " + 1".repeat(200_000)).as_bytes());
    let limite = fichier_temporaire(
        "limite.fe",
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
        vec!["introuvable.fe"],
        vec!["-c", "1 +"],
    ] {
        let sortie = feron(&arguments);
        assert_eq!(sortie.status.code(), Some(1), "{arguments:?}");
        assert!(texte(&sortie.stderr).starts_with("Erreur"), "{arguments:?}");
    }
    assert_eq!(feron(&["--inconnu"]).status.code(), Some(2));
}
