//! Comportements que la 1.0 figera : voir `docs/COMPATIBILITE.md`. Si l'un de
//! ces essais échoue, un programme existant change de résultat.

fn sortie(source: &str) -> String {
    let mut octets = Vec::new();
    if let Err(e) = feron::executer(source, &mut octets) {
        panic!("{}", e.afficher(source, "essai"));
    }
    String::from_utf8(octets).unwrap()
}

#[test]
fn les_resultats_ne_changent_pas() {
    for (expression, attendu) in [
        ("arrondir(2.5), arrondir(-2.5), arrondir(3.5)", "3 -3 4"),
        ("7 / 2, 6 / 2, -7 // 2, -7 % 3", "3.5 3.0 -4 2"),
        ("2 ** 3 ** 2, -2 ** 2, 2 ** -1", "512 -4 0.5"),
        ("0.1 + 0.2, 1e16, 1e-7", "0.30000000000000004 1e16 1e-7"),
        (
            "1 == 1.0, vrai == 1, \"1\" == 1, [1] == (1,)",
            "vrai faux faux faux",
        ),
        (
            "rien == faux, rien == 0, 1 est 1, [1] est [1]",
            "faux faux vrai faux",
        ),
        ("1 < 3 > 2, 1 == 1 == vrai, 3 > 2 == vrai", "vrai faux faux"),
        ("1 et 0 ou 5, rien ou \"x\", 0 et 1 / 0", "5 x 0"),
        ("non 5 dans [5], 5 pas dans [5]", "faux faux"),
        ("longueur(\"é\"), longueur(\"👨‍👩‍👧\")", "1 5"),
        ("\"abc\".position(\"z\"), [1].position(3)", "rien rien"),
        ("\"10\" < \"9\", [1, 2] < [1, 3]", "vrai vrai"),
        (
            "[1, 2, 3][-1], [1, 2, 3][5:], [1, 2, 3][::-1]",
            "3 [] [3, 2, 1]",
        ),
        (
            "{1: \"x\", 1.0: \"y\", vrai: \"z\"}",
            "{1: \"y\", vrai: \"z\"}",
        ),
        ("booléen(\"faux\"), entier(vrai), entier(-3.9)", "vrai 1 -3"),
        (
            "exact(\"1.10\"), exact(\"1.10\") == exact(\"1.1\")",
            "1.10 vrai",
        ),
        (
            "arrondir(exact(\"2.345\"), 2), exact(\"0.5\") == 0.5",
            "2.35 vrai",
        ),
        ("1 + exact(\"0.5\"), 2 * exact(\"1.50\")", "1.5 3.00"),
        ("somme([]), somme([1, 2.5])", "0 3.5"),
        (
            "f\"{3.14159:.2f} {1234567:,} {5:03}\"",
            "3.14 1,234,567 005",
        ),
        (
            "texte([1, \"a\", rien, vrai]), texte(-0.0)",
            "[1, \"a\", rien, vrai] -0.0",
        ),
    ] {
        let s = sortie(&format!("afficher({expression})\n"));
        assert_eq!(s.trim_end(), attendu, "{expression}");
    }
}

#[test]
fn les_noms_gardent_leur_portee() {
    let source = "\
fs = []
pour i dans [1, 2, 3]:
    fs.ajouter(fonction(): i)
afficher([f() pour f dans fs], i)
k = 9
z = [k pour k dans [1, 2]]
afficher(k)
a = [1]
b = a
b += [2]
t = (1,)
u = t
u += (2,)
afficher(a, t, u)
fonction typee(x: entier) -> texte:
    renvoyer x
afficher(typee(\"a\"), typee(1))
";
    assert_eq!(sortie(source), "[3, 3, 3] 3\n9\n[1, 2] (1,) (1, 2)\na 1\n");
}

#[test]
fn les_anciens_mots_marchent() {
    let source = "\
fonction f():
    essayer:
        retourner 1 // 0
    sauf ErreurCalcul:
        retourner \"rattrapé\"
    finalement:
        afficher(\"fin\")
afficher(f())
";
    assert_eq!(sortie(source), "fin\nrattrapé\n");
}

#[test]
fn une_classe_qui_definit_son_egalite_n_est_pas_une_cle() {
    let classe = "classe P:\n    attribut x = 1\n    fonction __égal__(soi, autre):\n        renvoyer soi.x == autre.x\n";
    let fiche = "fiche P:\n    x: entier = 1\n";
    let heritee = "classe A:\n    fonction __égal__(soi, autre):\n        renvoyer vrai\nclasse P hérite de A:\n    attribut x = 1\n";
    for debut in [classe, fiche, heritee] {
        for suite in [
            "d = {P(): 1}",
            "d = {}\nd[P()] = 1",
            "P() dans {}",
            "d = {(P(), 1): 2}",
        ] {
            let source = format!("{debut}{suite}\n");
            let erreur = feron::executer(&source, &mut Vec::new()).expect_err(&source);
            let message = erreur.afficher(&source, "essai");
            assert!(message.contains("ne peut pas servir de clé"), "{message}");
        }
    }
    // Sans égalité propre, un objet reste une clé : la sienne seule.
    assert_eq!(
        sortie("classe Q:\n    attribut x = 1\nq = Q()\nd = {q: 1, Q(): 2}\nafficher(d[q], longueur(d))\n"),
        "1 2\n"
    );
}

#[test]
fn une_valeur_de_depart_qui_construit_est_refaite() {
    for (programme, attendu) in [
        (
            "fonction f(x, l=[]):\n    l.ajouter(x)\n    retourner l\nafficher(f(1), f(2))\n",
            "[1] [2]\n",
        ),
        // Une liste donnée par l'appelant reste la sienne.
        (
            "fonction f(l=[]):\n    l.ajouter(1)\n    retourner l\na = []\nf(a)\nf(a)\nafficher(a)\n",
            "[1, 1]\n",
        ),
        // Un appel n'est fait que si la valeur manque.
        (
            "n = [0]\nfonction neuf():\n    n[0] += 1\n    retourner n[0]\nfonction f(a=neuf()):\n    retourner a\nafficher(n[0], f(), f(9), f(), n[0])\n",
            "0 1 9 2 2\n",
        ),
        // Les noms gardent la valeur de la définition, liste ou pas.
        (
            "fs = []\npour i dans [1, 2]:\n    fonction f(a=i, b=[i], c=[i + j pour j dans [10]]):\n        retourner (a, b, c)\n    fs.ajouter(f)\nafficher(fs[0]())\n",
            "(1, [1], [11])\n",
        ),
        (
            "classe C:\n    TAILLE = 2\n    fonction f(soi, l=[TAILLE]):\n        l.ajouter(0)\n        retourner l\nafficher(C().f(), C().f())\n",
            "[2, 0] [2, 0]\n",
        ),
        (
            "g = fonction(l=[]): l + [1]\nafficher(g(), g())\n",
            "[1] [1]\n",
        ),
    ] {
        assert_eq!(sortie(programme), attendu, "{programme}");
    }
}
