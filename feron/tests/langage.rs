//! Comportement du langage, de bout en bout.

use feron::erreurs::{Erreur, Genre};
use feron::monde::{lire_ligne, Memoire};
use feron::{repl, Contexte, Session};

fn valeur(source: &str) -> Result<String, Erreur> {
    let mut sortie = Vec::new();
    feron::executer(source, &mut sortie).map(|v| v.map_or_else(String::new, |v| v.representation()))
}

/// Exécute `f` avec la pile que l'exécutable réserve.
fn avec_pile(f: fn()) {
    std::thread::Builder::new()
        .stack_size(feron::PILE)
        .spawn(f)
        .unwrap()
        .join()
        .unwrap();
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
        // Au-delà de 64 bits, un entier continue : voir `tests/grands.rs`.
        ("9223372036854775807 + 1", "9223372036854775808"),
        ("2 ** 64", "18446744073709551616"),
        ("(-9223372036854775807 - 1) // -1", "9223372036854775808"),
        ("-(-9223372036854775807 - 1)", "9223372036854775808"),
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
        ("2 ** 99999999999", Calcul, 3, "trop grand"),
        ("1e308 * 10", Calcul, 7, "dépasse"),
        ("(-1) ** 0.5", Calcul, 6, "réel"),
        ("\"a\" * 9223372036854775807", Limite, 5, "trop long"),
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
        e.afficher(source, "essai.fe"),
        "\
Erreur de type : « + » ne s'applique pas entre un texte et un entier
  --> essai.fe, ligne 2, colonne 16
  |
2 | afficher(\"été\" + 2)
  |                ^
  = aide : convertissez avec texte(...), ou séparez-les : afficher(a, b)"
    );
}

#[test]
fn profondeur_bornee() {
    avec_pile(verifier_profondeur);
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

/// Même idée avec des programmes bien indentés, pour atteindre l'exécution :
/// boucles, fonctions, collections et erreurs rattrapées.
#[test]
fn aucun_programme_bien_forme_ne_plante() {
    avec_pile(verifier_programmes_formes);
}

fn verifier_programmes_formes() {
    // Les résultats de « + » et « * » sont coupés : répétés dans une boucle,
    // ils rempliraient la mémoire de la machine qui lance les tests.
    const VALEURS: [&str; 30] = [
        "0",
        "1",
        "-2",
        "2.5",
        "\"é\"",
        "\"a b\"",
        "vrai",
        "rien",
        "[]",
        "[1, x]",
        "(y, 2)",
        "{x: y}",
        "{\"a\": [1]}",
        "x",
        "y",
        "z",
        "f",
        "g",
        "f(x)",
        "g(y, 1)",
        "x[0]",
        "y[1:]",
        "(x + y)[:9]",
        "(y * 3)[:9]",
        "x == z",
        "x dans y",
        "longueur(x)",
        "intervalle(-3, 3)",
        "afficher",
        "x < y ou z",
    ];
    const SIMPLES: [&str; 22] = [
        "x = @",
        "y = @",
        "z = @",
        "x, y = @",
        "x[@] = @",
        "y.ajouter(@)",
        "y.retirer()",
        "y.trier()",
        "x = liste(@)",
        "afficher(@, @)",
        "x = maximum(@)",
        "y = @.éléments()",
        "x = @.séparer(@)",
        "z = \"é,b\".joindre(@)",
        "x = y.copier()",
        "échouer(@)",
        "x = @[@:@]",
        "z = entier(@)",
        "x = arrondir(@, @)",
        "y = somme(@)",
        "@",
        "z = @.remplacer(\"a\", @)",
    ];
    const BLOCS: [&str; 9] = [
        "si @:",
        "tant que @:",
        "pour x dans @:",
        "pour x, y dans @:",
        "fonction f(x):",
        "fonction g(y, z):",
        "essayer:",
        "sinon:",
        "sauf comme z:",
    ];
    let mut graine: u64 = 0x2545_F491_4F6C_DD1D;
    let mut tirer = |n: usize| {
        graine ^= graine << 13;
        graine ^= graine >> 7;
        graine ^= graine << 17;
        (graine >> 8) as usize % n
    };
    let mut reussis = 0;
    for _ in 0..30_000 {
        let mut source = String::from("x = 1\ny = [2, 1]\nz = {}\n");
        // Chaque bloc ouvert, avec le mot qui le complète s'il le faut.
        let mut ouverts: Vec<&str> = Vec::new();
        let mut attend_corps = false;
        for _ in 0..3 + tirer(14) {
            let mut modele = SIMPLES[tirer(SIMPLES.len())];
            if !attend_corps && !ouverts.is_empty() && tirer(3) == 0 {
                match ouverts.pop() {
                    Some("essayer:") => modele = "sauf comme z:",
                    Some("si @:") if tirer(2) == 0 => modele = "sinon:",
                    _ => {}
                }
            } else if tirer(3) == 0 && ouverts.len() < 6 {
                modele = BLOCS[tirer(7)];
            } else if tirer(8) == 0 {
                modele = ["retourner @", "arrêter", "continuer"][tirer(3)];
            }
            source.push_str(&"    ".repeat(ouverts.len()));
            for (i, morceau) in modele.split('@').enumerate() {
                if i > 0 {
                    source.push_str(VALEURS[tirer(VALEURS.len())]);
                }
                source.push_str(morceau);
            }
            source.push('\n');
            attend_corps = BLOCS.contains(&modele);
            if attend_corps {
                ouverts.push(modele);
            }
        }
        if attend_corps {
            source.push_str(&"    ".repeat(ouverts.len()));
            source.push_str("rien\n");
        }
        while let Some(bloc) = ouverts.pop() {
            if bloc == "essayer:" {
                let marge = "    ".repeat(ouverts.len());
                source.push_str(&format!("{marge}sauf:\n{marge}    rien\n"));
            }
        }
        let contexte = Contexte {
            tours_max: 60,
            ..Contexte::nouveau(std::io::sink())
        };
        match Session::nouvelle(contexte).executer(&source) {
            Ok(_) => reussis += 1,
            Err(e) => {
                let lignes = source.split('\n').count();
                assert!((1..=lignes).contains(&e.etendue.ligne), "{source}");
                e.afficher(&source, "test");
            }
        }
    }
    // Le tirage doit vraiment exécuter des programmes, pas seulement échouer.
    assert!(reussis > 1_000, "{reussis}");
}

fn console(entree: &str) -> String {
    let sortie = Memoire::default();
    let mut entree = std::io::Cursor::new(entree.to_string());
    let contexte = Contexte {
        entree: Some(Box::new(move || lire_ligne(&mut entree))),
        ..Contexte::nouveau(sortie.clone())
    };
    repl::lancer(&mut Session::nouvelle(contexte)).unwrap();
    String::from_utf8(sortie.octets()).unwrap()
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
    let s = console("1 / 0\n1 + 1\n:quitter\n777");
    assert!(s.contains("division par zéro"));
    assert!(s.contains("feron> 2\n"));
    assert!(!s.contains("777"));
}

#[test]
fn console_sur_plusieurs_lignes() {
    let s = console("(1 +\n2)\n(1 +\n\n7\n");
    assert!(s.contains("feron>   ...> 3\n"), "{s}");
    assert!(s.contains("n'est jamais refermé"), "{s}");
    assert!(s.contains("feron> 7\n"), "{s}");
}

#[test]
fn console_garde_les_variables() {
    let s = console("x = 2\nfonction f(n):\n    retourner n * x\n\nx = 5\nf(3)\n");
    assert!(s.contains("feron> 15\n"), "{s}");
}

#[test]
fn console_execute_un_bloc_a_la_ligne_vide() {
    let s = console("si faux:\n    1\nsinon:\n    afficher(\"non\")\n\nessayer:\n    1/0\nsauf:\n    afficher(\"ok\")\n\n");
    assert!(s.contains("...> non\nferon> "), "{s}");
    assert!(s.contains("...> ok\nferon> "), "{s}");
    // Une vraie erreur n'attend pas la ligne vide.
    let s = console("si vrai:\n    x +* 2\n3\n");
    assert!(s.contains("Erreur de syntaxe"), "{s}");
    assert!(s.ends_with("feron> 3\nferon> \n"), "{s}");
}

#[test]
fn console_montre_la_source_d_une_ancienne_fonction() {
    let s = console("fonction f(n):\n    retourner n / 0\n\nf(1)\n");
    assert!(s.contains("2 |     retourner n / 0"), "{s}");
    assert!(s.contains("dans f(), appelée à la ligne 1"), "{s}");
}

#[test]
fn demander_lit_l_entree() {
    let s = console("nom = demander(\"Nom ? \")\nAwa\nafficher(\"Bonjour\", nom)\n");
    assert!(s.contains("Nom ? "), "{s}");
    assert!(s.contains("Bonjour Awa\n"), "{s}");
}
