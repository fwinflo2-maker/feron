//! Tests de `feron verifier`.

use feron::verification::{verifier, Bilan};
use std::fs;
use std::path::{Path, PathBuf};

/// Écrit un projet dans un dossier neuf.
fn projet(nom: &str, fichiers: &[(&str, &str)]) -> PathBuf {
    let racine = Path::new(env!("CARGO_TARGET_TMPDIR"))
        .join("verification")
        .join(nom);
    let _ = fs::remove_dir_all(&racine);
    for (chemin, texte) in fichiers {
        let chemin = racine.join(chemin);
        fs::create_dir_all(chemin.parent().unwrap()).unwrap();
        fs::write(chemin, texte).unwrap();
    }
    racine
}

/// Python qui ne connaît que `math` et `flask`.
fn bilan(chemin: &Path) -> Bilan {
    verifier(chemin, &|modules| {
        let connus = modules
            .iter()
            .filter(|m| matches!(m.as_str(), "math" | "flask"));
        Some(connus.cloned().collect())
    })
    .unwrap()
}

fn erreurs(nom: &str, fichiers: &[(&str, &str)]) -> Vec<String> {
    bilan(&projet(nom, fichiers)).erreurs
}

/// Vérifie que le programme donne une seule erreur, qui contient ces textes.
#[track_caller]
fn une_erreur(nom: &str, texte: &str, attendus: &[&str]) {
    let erreurs = erreurs(nom, &[("principal.feron", texte)]);
    assert_eq!(erreurs.len(), 1, "{erreurs:#?}");
    for attendu in attendus {
        assert!(erreurs[0].contains(attendu), "{}", erreurs[0]);
    }
}

#[track_caller]
fn sans_erreur(nom: &str, texte: &str) {
    let erreurs = erreurs(nom, &[("principal.feron", texte)]);
    assert!(erreurs.is_empty(), "{erreurs:#?}");
}

#[test]
fn projet_de_plusieurs_fichiers() {
    let racine = projet(
        "plusieurs",
        &[
            (
                "principal.feron",
                "importer calculs\ndepuis outils.textes importer titre, tittre\nimporter calcul\n\
                 afficher(calculs.moyenne([1, 2], 3))\nafficher(titre(\"a\"), calculs.moyene([1]))\n",
            ),
            (
                "calculs.feron",
                "fonction moyenne(notes):\n    retourner somme(note) / longueur(notes)\n",
            ),
            ("outils/textes.feron", "fonction titre(t):\n    retourner t.majuscules()\n"),
            ("outils/autre.feron", "si vrai\n    afficher(1)\n"),
        ],
    );
    let bilan = bilan(&racine);
    let tout = bilan.erreurs.join("\n");
    assert_eq!(bilan.fichiers, 4);
    assert_eq!(bilan.fichiers_fautifs, 3, "{tout}");
    assert_eq!(bilan.erreurs.len(), 6, "{tout}");
    for attendu in [
        "le module « outils.textes » ne contient pas « tittre »",
        "vouliez-vous écrire « titre » ?",
        "le module « calcul » est introuvable",
        "vouliez-vous écrire « calculs » ?",
        "moyenne() attend 1 valeur, 2 reçues",
        "le module « calculs » ne contient pas « moyene »",
        "le nom « note » n'est pas défini",
        "vouliez-vous écrire « notes » ?",
        "Erreur de syntaxe",
        "autre.feron, ligne 1",
        "calculs.feron, ligne 2, colonne 21",
    ] {
        assert!(tout.contains(attendu), "{attendu}\n{tout}");
    }
}

#[test]
fn un_fichier_et_ses_modules() {
    let racine = projet(
        "un_fichier",
        &[
            ("a.feron", "importer b\nb.f()\n"),
            ("b.feron", "fonction f():\n    retourner absent\n"),
            ("c.feron", "inconnu\n"),
        ],
    );
    let bilan = bilan(&racine.join("a.feron"));
    assert_eq!(bilan.fichiers, 2);
    assert_eq!(bilan.erreurs.len(), 1);
    assert!(bilan.erreurs[0].contains("« absent »"));
}

#[test]
fn noms_inconnus() {
    une_erreur(
        "nom_a",
        "longeur([1])\n",
        &["ligne 1, colonne 1", "« longueur »"],
    );
    une_erreur("nom_b", "print(1)\n", &["écrivez afficher(...)"]);
    une_erreur(
        "nom_c",
        "x = 1\nafficher(f\"{x} et {y}\")\n",
        &["« y »", "ligne 2"],
    );
    une_erreur("nom_d", "total += 1\n", &["« total »"]);
    // Une méthode ne voit pas les membres de la classe par leur seul nom.
    une_erreur(
        "nom_e",
        "classe A:\n    taux = 2\n    fonction f(soi):\n        retourner taux\n",
        &["« taux »", "ligne 4"],
    );
}

#[test]
fn nombres_de_valeurs() {
    let f = "fonction f(a, b=2):\n    retourner a\n";
    for (i, (appel, attendu)) in [
        ("f()", "f() attend une valeur pour « a »"),
        ("f(1, 2, 3)", "f() attend de 1 à 2 valeurs, 3 reçues"),
        ("f(1, a=2)", "f() reçoit deux fois « a »"),
        ("f(1, c=2)", "f() n'a pas de paramètre « c »"),
        ("longueur()", "longueur() attend 1 valeur, aucune reçue"),
        ("est_un(1)", "est_un() attend 2 valeurs, 1 reçue"),
    ]
    .iter()
    .enumerate()
    {
        une_erreur(&format!("nombre_{i}"), &format!("{f}{appel}\n"), &[attendu]);
    }
    let compte = "classe Compte:\n    fonction __créer__(soi, nom):\n        soi.nom = nom\n";
    une_erreur(
        "nombre_classe",
        &format!("{compte}Compte(\"Awa\")\nCompte()\n"),
        &["Compte() attend 1 valeur, aucune reçue", "ligne 5"],
    );
    une_erreur(
        "nombre_vide",
        "classe Vide:\n    x = 1\nVide()\nVide(1)\n",
        &["Vide() n'attend aucune valeur", "ligne 4"],
    );
}

#[test]
fn modules_introuvables() {
    let racine = projet(
        "modules",
        &[(
            "principal.feron",
            "importer math, flask, numpi\nmath.absent(1, 2, 3)\n",
        )],
    );
    let avec = bilan(&racine);
    assert_eq!(avec.erreurs.len(), 1, "{:#?}", avec.erreurs);
    assert!(avec.erreurs[0].contains("le module « numpi » est introuvable"));
    // Sans Python, rien ne permet de juger ses modules.
    let sans = verifier(&racine, &|_| None).unwrap();
    assert!(sans.erreurs.is_empty());
    assert_eq!(sans.ignores, ["flask", "math", "numpi"]);
}

#[test]
fn aucune_fausse_alerte() {
    sans_erreur(
        "sur_a",
        "si vrai:\n    fonction f(a):\n        retourner a\nsinon:\n    fonction f(a, b):\n        retourner a\nf(1, 2)\n",
    );
    sans_erreur(
        "sur_b",
        "fonction f(a, *reste, b=1, **options):\n    retourner reste\nl = [1, 2]\nf(*l)\nf(1, 2, 3, c=4)\nf(**{\"a\": 1})\n",
    );
    sans_erreur(
        "sur_c",
        "fonction g():\n    retourner plus_tard\nplus_tard = 1\nafficher(g(), __name__, __file__)\n",
    );
    sans_erreur(
        "sur_d",
        "essayer:\n    importer ujson\nsauf ErreurImport:\n    ujson = rien\nessayer:\n    absent\n    longueur()\nsauf (ErreurNom, ErreurType) comme e:\n    afficher(e)\n",
    );
    sans_erreur(
        "sur_e",
        "fonction deco(f):\n    retourner f\n@deco\nfonction h(a):\n    retourner a\nh()\nclasse A:\n    fonction __créer__(soi, x):\n        soi.x = x\nclasse B(A):\n    y = 1\nB(1)\nafficher([x * k pour k, x dans [(1, 2)]])\nfonction moi(longueur):\n    retourner longueur(1, 2)\n",
    );
}

#[test]
fn modules_modifies_ou_en_cercle() {
    let trouvees = erreurs(
        "cercle",
        &[
            (
                "principal.feron",
                "importer reglages\nreglages.mode = 1\nafficher(reglages.mode, reglages.lire())\n",
            ),
            (
                "reglages.feron",
                "importer principal\ndepuis cycle importer f\nfonction lire():\n    retourner mode\nf(1, 2, 3)\n",
            ),
            ("cycle.feron", "depuis reglages importer f\n"),
        ],
    );
    assert!(trouvees.is_empty(), "{trouvees:#?}");
}

/// Les programmes d'exemple marchent : la vérification doit se taire.
#[test]
fn les_exemples_sont_justes() {
    let racine = Path::new(env!("CARGO_MANIFEST_DIR"));
    for dossier in ["exemples", "python/essais"] {
        let bilan = verifier(&racine.join(dossier), &|modules| {
            Some(modules.iter().cloned().collect())
        })
        .unwrap();
        assert!(bilan.fichiers > 7);
        assert!(bilan.erreurs.is_empty(), "{}", bilan.erreurs.join("\n"));
    }
}
