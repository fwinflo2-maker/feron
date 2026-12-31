//! `a, *reste = l`, `[*l]` et `{**d}`.

use feron::erreurs::Genre;
use std::path::Path;
use std::process::Command;

#[track_caller]
fn sortie(source: &str) -> String {
    let mut octets = Vec::new();
    if let Err(e) = feron::executer(source, &mut octets) {
        panic!("{}", e.afficher(source, "essai"));
    }
    String::from_utf8(octets).unwrap()
}

#[track_caller]
fn refuse(source: &str, genre: Genre, extrait: &str) {
    match feron::executer(source, &mut Vec::new()) {
        Ok(_) => panic!("aucune erreur pour :\n{source}"),
        Err(e) => assert!(
            e.genre == genre && e.message.contains(extrait),
            "{} : {}\nattendu : {genre} : {extrait}",
            e.genre,
            e.message
        ),
    }
}

/// Dans une fonction, la machine exécute le code ; avec `pourquoi`, l'arbre.
/// Les deux doivent afficher la même chose.
#[track_caller]
fn partout(corps: &str, attendu: &str) {
    assert_eq!(sortie(corps), attendu);
    let retrait: String = corps.lines().map(|l| format!("    {l}\n")).collect();
    let fonction = format!("fonction essai():\n{retrait}essai()\n");
    assert_eq!(sortie(&fonction), attendu);
    let suivie = format!("{fonction}si faux:\n    pourquoi essai\n");
    assert_eq!(sortie(&suivie), attendu);
}

#[test]
fn le_reste_va_dans_une_liste() {
    partout(
        "a, *b = [1, 2, 3]\n*c, d = (4, 5, 6)\ne, *f, g = intervalle(5)\nafficher(a, b, c, d, e, f, g)\n",
        "1 [2, 3] [4, 5] 6 0 [1, 2, 3] 4\n",
    );
    partout(
        "a, *b = [1]\n*c, = (2, 3)\nafficher(a, b, c)\n",
        "1 [] [2, 3]\n",
    );
    partout(
        "(a, *b), c = [1, 2, 3], 4\nafficher(a, b, c)\n",
        "1 [2, 3] 4\n",
    );
    partout(
        "d = {}\nx, *d[\"reste\"] = [1, 2]\nafficher(x, d)\n",
        "1 {\"reste\": [2]}\n",
    );
    partout(
        "pour nom, *notes dans [(\"Awa\", 12, 15), (\"Boris\",)]:\n    afficher(nom, notes)\n",
        "Awa [12, 15]\nBoris []\n",
    );
    partout(
        "afficher([longueur(r) pour p, *r dans [[1, 2], [3]]])\n",
        "[1, 0]\n",
    );
}

#[test]
fn le_reste_ne_partage_rien_avec_sa_source() {
    partout(
        "l = [1, 2, 3]\na, *b = l\nb.ajouter(9)\nafficher(l, b)\n",
        "[1, 2, 3] [2, 3, 9]\n",
    );
    // La droite est lue avant d'écrire à gauche.
    partout("l = [1, 2, 3]\nx, *l = l\nafficher(x, l)\n", "1 [2, 3]\n");
}

#[test]
fn les_collections_s_etalent() {
    partout(
        "a = [1, 2]\nb = [*a, *a]\nb.ajouter(3)\nafficher(a, b, [*\"né\"], [*{\"x\": 1}], [*[]])\n",
        "[1, 2] [1, 2, 1, 2, 3] [\"n\", \"é\"] [\"x\"] []\n",
    );
    partout(
        "a = [1, 2]\nt = *a, 3\nafficher(t, (*a,), (0, *a))\n",
        "(1, 2, 3) (1, 2) (0, 1, 2)\n",
    );
    partout(
        "d = {\"a\": 1, \"b\": 2}\ne = {**d, \"a\": 5, **{\"c\": 3}}\nafficher(d, e, {**{}})\n",
        "{\"a\": 1, \"b\": 2} {\"a\": 5, \"b\": 2, \"c\": 3} {}\n",
    );
    assert_eq!(
        sortie("fonction f(l):\n    retourner *l, 0\nafficher(f([1]))\n"),
        "(1, 0)\n"
    );
}

#[test]
fn les_fautes_sont_expliquees() {
    refuse(
        "a, *b, *c = [1, 2]",
        Genre::Syntaxe,
        "une seule variable peut recevoir le reste",
    );
    refuse("*a = [1]", Genre::Syntaxe, "ce que d'autres variables");
    refuse("a, *b += [1]", Genre::Syntaxe, "");
    refuse("x = *[1]", Genre::Syntaxe, "s'emploie dans une liste");
    refuse("(*[1])", Genre::Syntaxe, "s'emploie dans une liste");
    refuse("*[1]", Genre::Syntaxe, "s'emploie dans une liste");
    refuse(
        "[*x pour x dans [[1]]]",
        Genre::Syntaxe,
        "s'emploie dans une liste",
    );
    refuse(
        "{**x pour x dans [{}]}",
        Genre::Syntaxe,
        "inattendu après une expression",
    );
    refuse(
        "a, b, *c = [1]",
        Genre::Valeur,
        "une seule valeur, alors qu'il en faut au moins 2",
    );
    refuse("a, *b = []", Genre::Valeur, "aucune valeur");
    refuse("a, *b = 5", Genre::Type, "attendent un tuple ou une liste");
    refuse("[*5]", Genre::Type, "ne parcourt pas");
    refuse("{**[1]}", Genre::Type, "attend un dictionnaire");
    refuse("{**{[1]: 2}}", Genre::Type, "");
    refuse(
        "l = intervalle(9000000)\n[*l, *l]",
        Genre::Limite,
        "trop grande",
    );
}

#[test]
fn verifier_et_formater_les_connaissent() {
    let ici = Path::new(env!("CARGO_TARGET_TMPDIR")).join("etaler");
    let _ = std::fs::remove_dir_all(&ici);
    std::fs::create_dir_all(&ici).unwrap();
    let fichier = ici.join("p.fe");
    std::fs::write(
        &fichier,
        "a,* b = [1, 2]\nx = [* b,a]\nd = {** {},\"a\":x}\nafficher(d, inconnue)\n",
    )
    .unwrap();
    let lancer = |commande: &str| {
        let s = Command::new(env!("CARGO_BIN_EXE_feron"))
            .current_dir(&ici)
            .args([commande, "p.fe"])
            .env("FERON_PYTHON", "python-absent")
            .output()
            .unwrap();
        String::from_utf8_lossy(&[s.stdout, s.stderr].concat()).into_owned()
    };
    // Seul le nom inconnu est signalé.
    let texte = lancer("verifier");
    assert!(texte.contains("inconnue"), "{texte}");
    assert!(
        !texte.contains("« a »") && !texte.contains("« b »"),
        "{texte}"
    );
    lancer("formater");
    assert_eq!(
        std::fs::read_to_string(&fichier).unwrap(),
        "a, *b = [1, 2]\nx = [*b, a]\nd = {**{}, \"a\": x}\nafficher(d, inconnue)\n"
    );
}
