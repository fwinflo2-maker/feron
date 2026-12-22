//! Comportement du langage, de bout en bout.

use feron::erreurs::{Erreur, Genre};
use feron::repl;

fn valeur(source: &str) -> Result<String, Erreur> {
    let mut sortie = Vec::new();
    feron::executer(source, &mut sortie).map(|v| v.map_or_else(String::new, |v| v.representation()))
}

fn verifier(cas: &[(&str, &str)]) {
    for (source, attendu) in cas {
        match valeur(source) {
            Ok(v) => assert_eq!(&v, attendu, "{source}"),
            Err(e) => panic!("{source} : {}", e.afficher(source, "test")),
        }
    }
}

fn verifier_erreurs(cas: &[(&str, Genre, usize, &str)]) {
    for (source, genre, colonne, extrait) in cas {
        let e = valeur(source).expect_err(source);
        assert_eq!(e.genre, *genre, "{source}");
        assert_eq!(e.etendue.colonne, *colonne, "{source}");
        assert!(e.message.contains(extrait), "{source} : {}", e.message);
    }
}

#[test]
fn porte_1_une_expression_simple() {
    verifier(&[("2 + 3 * 4", "14")]);
}

#[test]
fn arithmetique() {
    verifier(&[
        ("7 / 2", "3.5"),
        ("6 / 2", "3.0"),
        ("7 // 2", "3"),
        ("-7 // 2", "-4"),
        ("7 // -2", "-4"),
        ("-7 % 3", "2"),
        ("7 % -3", "-2"),
        ("-7.5 % 2", "0.5"),
        ("7.5 // 2", "3.0"),
        ("1 + 0.5", "1.5"),
        ("2 ** 10", "1024"),
        ("2 ** -1", "0.5"),
        ("-2 ** 2", "-4"),
        ("0 ** 0", "1"),
        ("1 ** 99999999999", "1"),
        ("(-1) ** 99999999999", "-1"),
        ("9 ** 0.5", "3.0"),
        ("+5 - -3", "8"),
        ("-9223372036854775807 - 1", "-9223372036854775808"),
        ("(-9223372036854775807 - 1) % -1", "0"),
    ]);
}

#[test]
fn comparaisons_et_logique() {
    verifier(&[
        ("1 < 2 < 3", "vrai"),
        ("1 < 3 < 2", "faux"),
        ("1 == 1.0", "vrai"),
        ("1 == \"1\"", "faux"),
        ("vrai == 1", "faux"),
        ("rien == rien", "vrai"),
        ("rien != 0", "vrai"),
        ("\"abc\" < \"abd\"", "vrai"),
        // 2^53 + 1 n'est pas représentable en décimal : la comparaison est exacte.
        ("9007199254740993 == 9007199254740992.0", "faux"),
        ("9223372036854775807 < 9223372036854775808.0", "vrai"),
        ("-1 > -1.5", "vrai"),
        ("0.5 > 0", "vrai"),
        ("non 0", "vrai"),
        ("non \"a\"", "faux"),
        ("vrai et faux ou vrai", "vrai"),
        ("faux et 1 / 0", "faux"),
        ("vrai ou 1 / 0", "vrai"),
        ("rien ou \"défaut\"", "\"défaut\""),
    ]);
}

#[test]
fn textes() {
    verifier(&[
        ("\"a\" + 'b'", "\"ab\""),
        ("\"ab\" * 3", "\"ababab\""),
        ("0 * \"ab\"", "\"\""),
        ("\"ab\" * -1", "\"\""),
    ]);
}

#[test]
fn erreurs_d_execution() {
    use Genre::*;
    verifier_erreurs(&[
        ("1 + 1 / 0", Calcul, 7, "division par zéro"),
        ("1 // 0", Calcul, 3, "division par zéro"),
        ("1 % 0", Calcul, 3, "division par zéro"),
        ("1.0 / 0.0", Calcul, 5, "division par zéro"),
        ("0 ** -1", Calcul, 3, "division par zéro"),
        ("9223372036854775807 + 1", Calcul, 21, "trop grand"),
        ("2 ** 64", Calcul, 3, "trop grand"),
        ("2 ** 99999999999", Calcul, 3, "trop grand"),
        ("(-9223372036854775807 - 1) // -1", Calcul, 28, "trop grand"),
        ("-(-9223372036854775807 - 1)", Calcul, 1, "trop grand"),
        ("1e308 * 10", Calcul, 7, "dépasse"),
        ("(-1) ** 0.5", Calcul, 6, "réel"),
        ("\"a\" * 9223372036854775807", Calcul, 5, "trop long"),
        ("1 + \"a\"", Type, 3, "un entier et un texte"),
        ("vrai + 1", Type, 6, "un booléen et un entier"),
        ("-\"a\"", Type, 1, "attend un nombre"),
        ("1 < \"a\"", Type, 3, "ne compare pas"),
        ("rien < rien", Type, 6, "ne compare pas"),
        ("1 + x", Nom, 5, "« x »"),
        ("doubler(2)", Nom, 1, "« doubler »"),
    ]);
}

#[test]
fn erreur_de_syntaxe_avant_toute_execution() {
    let mut sortie = Vec::new();
    assert!(feron::executer("afficher(1)\n2 +", &mut sortie).is_err());
    assert!(sortie.is_empty());
}

#[test]
fn rendu_d_une_erreur() {
    let source = "afficher(1)\nafficher(\"été\" + 2)";
    let e = valeur(source).unwrap_err();
    assert_eq!(
        e.afficher(source, "essai.feron"),
        "\
Erreur de type : « + » ne s'applique pas entre un texte et un entier
  --> essai.feron, ligne 2, colonne 16
  |
2 | afficher(\"été\" + 2)
  |                ^
  = aide : pour afficher les deux, séparez-les : afficher(a, b)"
    );
}

#[test]
fn profondeur_bornee() {
    std::thread::Builder::new()
        .stack_size(feron::PILE)
        .spawn(verifier_profondeur)
        .unwrap()
        .join()
        .unwrap();
}

fn verifier_profondeur() {
    let parentheses = |n: usize| format!("{}1{}", "(".repeat(n), ")".repeat(n));
    assert_eq!(valeur(&parentheses(150)).unwrap(), "1");
    for source in [
        parentheses(100_000),
        format!("{}1", "-".repeat(100_000)),
        format!("{}vrai", "non ".repeat(100_000)),
        format!("1{}", " ** 1".repeat(100_000)),
        format!("1{}", " + 1".repeat(100_000)),
    ] {
        assert_eq!(valeur(&source).unwrap_err().genre, Genre::Syntaxe);
    }
    assert_eq!(valeur(&format!("1{}", " + 1".repeat(900))).unwrap(), "901");
}

/// Assemble des fragments au hasard (suite reproductible) : l'interpréteur
/// doit toujours répondre par une valeur ou une erreur bien située.
#[test]
fn aucun_programme_invalide_ne_plante() {
    const FRAGMENTS: [&str; 44] = [
        "1",
        "0",
        "2.5",
        "9223372036854775807",
        "\"a\"",
        "'é'",
        "\"",
        "'",
        "\\",
        "vrai",
        "rien",
        "x",
        "afficher",
        "(",
        ")",
        "[",
        "]",
        "{",
        "}",
        ",",
        "+",
        "-",
        "*",
        "/",
        "//",
        "%",
        "**",
        "==",
        "<",
        ">=",
        "=",
        "!",
        "et",
        "ou",
        "non",
        "si",
        "tant que",
        ":",
        "\n",
        "\n    ",
        "\t",
        "#",
        "\r\n",
        "€",
    ];
    let mut graine: u64 = 0x9E37_79B9_7F4A_7C15;
    for _ in 0..60_000 {
        let mut source = String::new();
        loop {
            graine ^= graine << 13;
            graine ^= graine >> 7;
            graine ^= graine << 17;
            source.push_str(FRAGMENTS[(graine >> 8) as usize % FRAGMENTS.len()]);
            if graine >> 60 == 0 {
                break;
            }
            if graine & 1 == 0 {
                source.push(' ');
            }
        }
        if let Err(e) = valeur(&source) {
            let lignes = source.split('\n').count();
            assert!((1..=lignes).contains(&e.etendue.ligne), "{source:?}");
            assert!(e.etendue.colonne >= 1, "{source:?}");
            e.afficher(&source, "test");
        }
    }
}

fn console(entree: &str) -> String {
    let mut sortie = Vec::new();
    repl::lancer(&mut entree.as_bytes(), &mut sortie).unwrap();
    String::from_utf8(sortie).unwrap()
}

#[test]
fn console_interactive() {
    let s = console("2 + 3 * 4\n\"a\"\nafficher(\"b\")\nrien\n");
    assert!(s.contains("feron> 14\nfe"), "{s}");
    assert!(s.contains("feron> \"a\"\n"), "{s}");
    assert!(s.contains("feron> b\nferon> feron> "), "{s}");
}

#[test]
fn console_continue_apres_une_erreur() {
    let s = console("1 / 0\n1 + 1\n:quitter\n5");
    assert!(s.contains("division par zéro"));
    assert!(s.contains("feron> 2\n"));
    assert!(!s.contains('5'));
}

#[test]
fn console_sur_plusieurs_lignes() {
    let s = console("(1 +\n2)\n(1 +\n\n7\n");
    assert!(s.contains("feron>   ...> 3\n"), "{s}");
    assert!(s.contains("n'est jamais refermé"), "{s}");
    assert!(s.contains("feron> 7\n"), "{s}");
}
