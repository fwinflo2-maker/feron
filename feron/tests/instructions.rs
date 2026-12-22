//! Variables, conditions, boucles, fonctions et collections.

use feron::erreurs::{Erreur, Genre};
use feron::monde::Memoire;
use feron::{Contexte, Session};

fn executer(source: &str) -> (String, Result<(), Erreur>) {
    let mut sortie = Vec::new();
    let resultat = feron::executer(source, &mut sortie).map(|_| ());
    (String::from_utf8(sortie).unwrap(), resultat)
}

/// Compare ce qu'un programme affiche, espaces et fins de ligne compris.
fn verifier(source: &str, attendu: &str) {
    let (sortie, resultat) = executer(source);
    if let Err(e) = resultat {
        panic!("{source}\n{}", e.afficher(source, "test"));
    }
    assert_eq!(sortie.trim_end(), attendu, "{source}");
}

/// Compare la valeur de plusieurs expressions.
fn valeurs(cas: &[(&str, &str)]) {
    for (source, attendu) in cas {
        match feron::executer(source, &mut Vec::new()) {
            Ok(v) => assert_eq!(v.unwrap().representation(), *attendu, "{source}"),
            Err(e) => panic!("{source}\n{}", e.afficher(source, "test")),
        }
    }
}

fn echoue(source: &str, genre: Genre, ligne: usize, extrait: &str) -> Erreur {
    let (_, resultat) = executer(source);
    let e = resultat.expect_err(source);
    assert_eq!(e.genre, genre, "{source} : {}", e.message);
    assert_eq!(e.etendue.ligne, ligne, "{source} : {}", e.message);
    assert!(e.message.contains(extrait), "{source} : {}", e.message);
    e
}

fn avec_pile(f: fn()) {
    std::thread::Builder::new()
        .stack_size(feron::PILE)
        .spawn(f)
        .unwrap()
        .join()
        .unwrap();
}

#[test]
fn variables() {
    verifier("x = 3\nx = x + 1\nafficher(x)", "4");
    verifier("a, b = 1, 2\na, b = b, a\nafficher(a, b)", "2 1");
    verifier("a, l = [1, [2]]\nl[0], a = a, 9\nafficher(a, l)", "9 [1]");
    verifier("x, = (5,)\nafficher(x)", "5");
    // Une variable peut remplacer une fonction fournie.
    verifier("longueur = 12\nafficher(longueur)", "12");
    echoue("a, b = 1, 2, 3", Genre::Valeur, 1, "davantage");
    echoue("a, b = [1]", Genre::Valeur, 1, "une seule valeur");
    echoue("a, b = 3", Genre::Type, 1, "pas un entier");
}

#[test]
fn conditions() {
    let source = "fonction signe(n):\n    si n > 0:\n        retourner \"+\"\n    sinon si n < 0:\n        retourner \"-\"\n    sinon:\n        retourner \"0\"\nafficher(signe(5), signe(-5), signe(0))";
    verifier(source, "+ - 0");
    verifier("si []:\n    afficher(1)\nsinon si {}:\n    afficher(2)", "");
}

#[test]
fn boucles() {
    verifier(
        "n = 0\ntant que vrai:\n    n = n + 1\n    si n % 2 == 0:\n        continuer\n    si n > 7:\n        arrêter\n    afficher(n)",
        "1\n3\n5\n7",
    );
    // « arrêter » ne quitte que la boucle la plus proche.
    verifier(
        "pour i dans intervalle(2):\n    pour j dans intervalle(5):\n        si j == 1:\n            arrêter\n        afficher(i, j)",
        "0 0\n1 0",
    );
    verifier("pour c dans \"été\":\n    afficher(c)", "é\nt\né");
    verifier(
        "pour cle, v dans {\"a\": 1, \"b\": 2}.éléments():\n    afficher(cle, v)",
        "a 1\nb 2",
    );
    // La boucle porte sur les clés présentes au départ.
    verifier(
        "d = {1: 1, 2: 2}\npour c dans d:\n    d.retirer(c)\nafficher(d)",
        "{}",
    );
    verifier(
        "l = [1, 2]\npour x dans l:\n    si x < 4:\n        l.ajouter(x + 2)\nafficher(l)",
        "[1, 2, 3, 4, 5]",
    );
    echoue("pour i dans 3:\n    i", Genre::Type, 1, "ne parcourt pas");
}

#[test]
fn fonctions() {
    verifier(
        "fonction factorielle(n):\n    si n <= 1:\n        retourner 1\n    retourner n * factorielle(n - 1)\nafficher(factorielle(20))",
        "2432902008176640000",
    );
    verifier("fonction f():\n    rien\nafficher(f())", "rien");
    verifier(
        "fonction f():\n    retourner 1, 2\na, b = f()\nafficher(b, a)",
        "2 1",
    );
    verifier(
        "fonction deux_fois(f, x):\n    retourner f(f(x))\nfonction triple(x):\n    retourner x * 3\nafficher(deux_fois(triple, 2))",
        "18",
    );
    // Récursion croisée : le second nom est connu au moment de l'appel.
    verifier(
        "fonction pair(n):\n    retourner n == 0 ou impair(n - 1)\nfonction impair(n):\n    retourner n != 0 et pair(n - 1)\nafficher(pair(10), pair(7))",
        "vrai faux",
    );
    // « retourner » traverse les boucles et les blocs essayer.
    verifier(
        "fonction f():\n    pour i dans [1, 2]:\n        essayer:\n            tant que vrai:\n                retourner i\n        sauf:\n            rien\nafficher(f())",
        "1",
    );
}

#[test]
fn portee_des_variables() {
    verifier(
        "x = 1\nfonction f():\n    x = 2\n    retourner x\nafficher(f(), x)",
        "2 1",
    );
    let e = echoue(
        "x = 1\nfonction f():\n    x = x + 1\nf()",
        Genre::Nom,
        3,
        "pas encore de valeur",
    );
    assert!(e.aide.unwrap().contains("paramètre"));
    // Une fonction intérieure garde les variables de celle qui l'entoure.
    verifier(
        "fonction ajouteur(a):\n    fonction f(b):\n        retourner a + b\n    retourner f\nplus2 = ajouteur(2)\nplus5 = ajouteur(5)\nafficher(plus2(1), plus5(1))",
        "3 6",
    );
    verifier(
        "fonction compteur():\n    total = [0]\n    fonction suivant():\n        total[0] = total[0] + 1\n        retourner total[0]\n    retourner suivant\nc = compteur()\nc()\nc()\nafficher(c(), compteur()())",
        "3 1",
    );
    // Capture à travers deux niveaux, et récursion d'une fonction locale.
    verifier(
        "fonction a(x):\n    fonction b():\n        fonction c(n):\n            si n == 0:\n                retourner x\n            retourner c(n - 1)\n        retourner c(3)\n    x = x * 2\n    retourner b()\nafficher(a(4))",
        "8",
    );
    verifier(
        "fonction f(n):\n    v = n\n    si n > 0:\n        f(n - 1)\n    afficher(v)\nf(2)",
        "0\n1\n2",
    );
}

#[test]
fn appels_incorrects() {
    echoue(
        "fonction f(a, b):\n    rien\nf(1)",
        Genre::Type,
        3,
        "f() attend 2 valeurs, 1 reçue",
    );
    echoue(
        "fonction f():\n    rien\nf(1, 2)",
        Genre::Type,
        3,
        "f() n'attend aucune valeur, 2 reçues",
    );
    echoue(
        "longueur()",
        Genre::Type,
        1,
        "attend 1 valeur, aucune reçue",
    );
    echoue("x = 3\nx(1)", Genre::Type, 2, "ne s'appelle pas");
    let e = echoue("longeur([1])", Genre::Nom, 1, "longeur");
    assert!(e.aide.unwrap().contains("« longueur »"));
    let e = echoue("len([1])", Genre::Nom, 1, "len");
    assert!(e.aide.unwrap().contains("longueur(...)"));
}

#[test]
fn erreur_dans_une_fonction() {
    let source = "fonction f(x):\n    retourner 1 / x\nfonction g(x):\n    retourner f(x)\ng(0)";
    let e = echoue(source, Genre::Calcul, 2, "division par zéro");
    let rendu = e.afficher(source, "essai.feron");
    assert!(
        rendu.ends_with("dans f(), appelée à la ligne 4\n  = dans g(), appelée à la ligne 5"),
        "{rendu}"
    );
}

#[test]
fn listes() {
    verifier(
        "l = [3, 1]\nl.ajouter(2)\nl.trier()\nl.insérer(0, 9)\nl.insérer(4, 8)\nafficher(l)\nafficher(l.retirer(), l.retirer(0), l)",
        "[9, 1, 2, 3, 8]\n8 9 [1, 2, 3]",
    );
    // Deux noms pour une même liste ; copier() en crée une autre.
    verifier(
        "a = [1]\nb = a\nc = a.copier()\nb.ajouter(2)\nafficher(a, c)",
        "[1, 2] [1]",
    );
    valeurs(&[
        ("[1, 2, 3][-1]", "3"),
        ("[1, 2, 3][1:]", "[2, 3]"),
        ("[1, 2, 3][:-1]", "[1, 2]"),
        ("[1, 2, 3][5:9]", "[]"),
        ("[1, 2, 3][2:1]", "[]"),
        ("[1] + [2] * 2", "[1, 2, 2]"),
        ("[] * 9223372036854775807", "[]"),
        ("[1, [2]] == [1.0, [2]]", "vrai"),
        ("[1, 2] < [1, 3]", "vrai"),
        ("[1] < [1, 0]", "vrai"),
        ("2 dans [1, 2]", "vrai"),
        ("non 2 dans [1]", "vrai"),
        ("[4, 5].position(5)", "1"),
        ("[4, 5].position(6)", "rien"),
        ("[4, 4.0, 5].compter(4)", "2"),
        ("(1, 2) + (3,)", "(1, 2, 3)"),
        ("()", "()"),
        ("longueur([[], 1])", "2"),
    ]);
    echoue("[1, 2][2]", Genre::Acces, 1, "rang 2");
    echoue("[][0]", Genre::Acces, 1, "rang 0");
    echoue("[1][\"a\"]", Genre::Type, 1, "un rang est un entier");
    echoue("[].retirer()", Genre::Acces, 1, "vide");
    echoue("(1, 2)[0] = 3", Genre::Type, 1, "ne se modifie pas");
    echoue("[1, \"a\"].trier()", Genre::Type, 1, "ne peut pas comparer");
    echoue("[1].majuscules()", Genre::Type, 1, "pas de méthode");
}

#[test]
fn le_tri_est_stable_et_complet() {
    let source = "l = []\npour i dans intervalle(300):\n    l.ajouter((i * 7919 % 10, i))\ncopie = l.copier()\nl.trier()\nbon = longueur(l) == 300\npour i dans intervalle(299):\n    bon = bon et l[i] < l[i + 1]\npour x dans copie:\n    bon = bon et x dans l\nafficher(bon)";
    verifier(source, "vrai");
    // 1 et 1.0 sont égaux : leur ordre de départ est gardé.
    verifier("l = [2, 1.0, 1]\nl.trier()\nafficher(l)", "[1.0, 1, 2]");
}

#[test]
fn dictionnaires() {
    verifier(
        "d = {\"b\": 1, \"a\": 2}\nd[\"c\"] = 3\nd[\"b\"] = 9\nafficher(d, d.clés(), d.valeurs())",
        "{\"b\": 9, \"a\": 2, \"c\": 3} [\"b\", \"a\", \"c\"] [9, 2, 3]",
    );
    valeurs(&[
        ("{1: \"a\"}[1.0]", "\"a\""),
        ("{(1, 2): 3}[(1, 2)]", "3"),
        ("{\"a\": 1}.obtenir(\"b\")", "rien"),
        ("{\"a\": 1}.obtenir(\"b\", 0)", "0"),
        ("{1: 2, 3: 4} == {3: 4, 1: 2}", "vrai"),
        ("{vrai: 1, 1: 2}", "{vrai: 1, 1: 2}"),
        ("\"a\" dans {\"a\": rien}", "vrai"),
        ("{1: 1, 1: 2}", "{1: 2}"),
    ]);
    // Beaucoup d'ajouts et de retraits gardent l'ordre et le contenu.
    verifier(
        "d = {}\npour i dans intervalle(200):\n    d[i] = i\npour i dans intervalle(200):\n    si i % 50 != 7:\n        d.retirer(i)\nd[\"fin\"] = 0\nafficher(d, d[107], longueur(d))",
        "{7: 7, 57: 57, 107: 107, 157: 157, \"fin\": 0} 107 5",
    );
    echoue("{1: 2}[3]", Genre::Acces, 1, "la clé 3 est absente");
    echoue("{[1]: 2}", Genre::Type, 1, "ne peut pas servir de clé");
    echoue("{1: 2}.retirer(5)", Genre::Acces, 1, "absente");
}

#[test]
fn textes() {
    valeurs(&[
        ("\"été\"[0]", "\"é\""),
        ("\"été\"[-2:]", "\"té\""),
        ("longueur(\"été\")", "3"),
        ("\"élan\".majuscules()", "\"ÉLAN\""),
        ("\" a  b \".séparer()", "[\"a\", \"b\"]"),
        ("\"a,,b\".séparer(\",\")", "[\"a\", \"\", \"b\"]"),
        ("\", \".joindre([\"a\", \"b\"])", "\"a, b\""),
        ("\"été\".position(\"t\")", "1"),
        ("\"été\".position(\"x\")", "rien"),
        ("\"aba\".remplacer(\"a\", \"\")", "\"b\""),
        ("\"  a \".nettoyer()", "\"a\""),
        ("\"feron\".commence_par(\"fe\")", "vrai"),
        ("\"ro\" dans \"feron\"", "vrai"),
    ]);
    echoue("\"-\".joindre([1])", Genre::Type, 1, "des textes");
    echoue("\"a\".séparer(\"\")", Genre::Valeur, 1, "texte vide");
    echoue("1 dans \"a1\"", Genre::Type, 1, "que du texte");
}

#[test]
fn fonctions_fournies() {
    valeurs(&[
        ("entier(\" 42 \")", "42"),
        ("entier(-3.9)", "-3"),
        ("entier(vrai)", "1"),
        ("décimal(\"2.50\")", "2.5"),
        ("texte(1.0) + texte([vrai])", "\"1.0[vrai]\""),
        ("booléen([])", "faux"),
        ("type(1.5)", "\"décimal\""),
        ("type(afficher)", "\"fonction\""),
        ("liste(intervalle(5, 0, -2))", "[5, 3, 1]"),
        ("liste(\"ab\")", "[\"a\", \"b\"]"),
        ("tuple([1])", "(1,)"),
        ("minimum(3, 1, 2)", "1"),
        ("maximum([3, 7.5])", "7.5"),
        ("somme(intervalle(101))", "5050"),
        ("somme([])", "0"),
        ("arrondir(2.5)", "3"),
        ("arrondir(-2.5)", "-3"),
        ("arrondir(3.14159, 2)", "3.14"),
        ("absolu(-4)", "4"),
        ("longueur(intervalle(0, 10, 3))", "4"),
        ("9 dans intervalle(0, 10, 3)", "vrai"),
        ("10 dans intervalle(0, 10, 3)", "faux"),
        ("intervalle(10)[2:5]", "intervalle(2, 5)"),
        (
            "longueur(intervalle(-9223372036854775807, 0))",
            "9223372036854775807",
        ),
    ]);
    echoue(
        "entier(\"abc\")",
        Genre::Valeur,
        1,
        "n'est pas un nombre entier",
    );
    echoue("décimal(\"3,14\")", Genre::Valeur, 1, "n'est pas un nombre");
    echoue("décimal(\"inf\")", Genre::Valeur, 1, "n'est pas un nombre");
    echoue("entier(1e300)", Genre::Calcul, 1, "trop grand");
    echoue("intervalle(0, 5, 0)", Genre::Valeur, 1, "pas");
    echoue("minimum([])", Genre::Valeur, 1, "vide");
    echoue(
        "absolu(-9223372036854775807 - 1)",
        Genre::Calcul,
        1,
        "trop grand",
    );
    echoue(
        "liste(intervalle(99999999999))",
        Genre::Limite,
        1,
        "trop grande",
    );
}

#[test]
fn essayer_et_sauf() {
    verifier(
        "essayer:\n    1 / 0\n    afficher(\"jamais\")\nsauf comme e:\n    afficher(\"erreur :\", e)\nafficher(\"suite\")",
        "erreur : division par zéro\nsuite",
    );
    verifier("essayer:\n    afficher(1)\nsauf:\n    afficher(2)", "1");
    verifier(
        "fonction verser(m):\n    si m < 0:\n        échouer(\"montant négatif\")\n    retourner m\nessayer:\n    verser(-1)\nsauf comme e:\n    afficher(e)",
        "montant négatif",
    );
    // Une erreur au milieu des arguments d'un appel laisse les variables
    // locales intactes.
    verifier(
        "fonction f(a, b, c):\n    retourner a\nfonction g():\n    x = 1\n    essayer:\n        f(1, 2, 1 / 0)\n    sauf:\n        y = 2\n    retourner f(x, y, 3) + y\nafficher(g())",
        "3",
    );
    echoue(
        "essayer:\n    1 / 0\nsauf:\n    échouer(\"encore\")",
        Genre::Programme,
        4,
        "encore",
    );
}

#[test]
fn structures_qui_se_contiennent() {
    verifier(
        "l = [1]\nl.ajouter(l)\nd = {}\nd[\"d\"] = d\nafficher(l, d, l == l)",
        "[1, [...]] {\"d\": {...}} vrai",
    );
    echoue(
        "a = []\na.ajouter(a)\nb = []\nb.ajouter(b)\na == b",
        Genre::Limite,
        5,
        "trop profondément",
    );
}

#[test]
fn ressources_bornees() {
    avec_pile(|| {
        // Un million de listes imbriquées : créées, puis libérées.
        verifier(
            "l = []\npour i dans intervalle(1000000):\n    l = [l]\nl = rien\nafficher(\"fini\")",
            "fini",
        );
        let e = echoue(
            "fonction f(n):\n    retourner f(n + 1)\nf(0)",
            Genre::Limite,
            2,
            "f()",
        );
        let trace = e.trace.expect("l'erreur vient d'une fonction");
        assert_eq!(trace.appels.len(), 4);
        assert!(trace.omis > 1_000);
        // La limite se rattrape, et l'exécution continue normalement.
        verifier(
            "fonction f(n):\n    retourner f(n + 1)\nessayer:\n    f(0)\nsauf:\n    afficher(\"trop profond\")\nfonction g(n):\n    si n == 0:\n        retourner 0\n    retourner 1 + g(n - 1)\nafficher(g(5000))",
            "trop profond\n5000",
        );
        // Chaque clé contient deux fois la précédente.
        echoue(
            "t = (1,)\npour i dans intervalle(60):\n    t = (t, t)\nd = {t: 1}",
            Genre::Type,
            4,
            "clé",
        );
    });
}

#[test]
fn une_boucle_sans_fin_peut_etre_arretee() {
    for source in [
        "afficher(1)\ntant que vrai:\n    essayer:\n        x = 1\n    sauf:\n        rien",
        "afficher(1)\nessayer:\n    somme(intervalle(9000000000000000000))\nsauf:\n    afficher(2)",
        "afficher(1)\nl = [1]\npour x dans l:\n    l.ajouter(x)",
    ] {
        let sortie = Memoire::default();
        let contexte = Contexte {
            tours_max: 1_000,
            ..Contexte::nouveau(sortie.clone())
        };
        let e = Session::nouvelle(contexte).executer(source).unwrap_err();
        assert_eq!(e.genre, Genre::Interruption, "{source}");
        assert_eq!(sortie.octets(), b"1\n");
    }
}
