//! Nouveautés de Feron 0.3 : classes, paramètres, compréhensions, tranches,
//! textes formatés, erreurs, ressources et modules.
//!
//! Sauf différence voulue, chaque résultat est celui de Python.

use feron::erreurs::{Erreur, Genre};
use feron::monde::Memoire;
use feron::{Contexte, Session};
use std::fs;
use std::path::{Path, PathBuf};

fn executer(source: &str) -> (String, Result<(), Erreur>) {
    let mut sortie = Vec::new();
    let resultat = feron::executer(source, &mut sortie).map(|_| ());
    (String::from_utf8(sortie).unwrap(), resultat)
}

/// Compare ce qu'un programme affiche.
fn verifier(source: &str, attendu: &str) {
    let (sortie, resultat) = executer(source);
    if let Err(e) = resultat {
        panic!("{source}\n{}", e.afficher(source, "test"));
    }
    assert_eq!(sortie.trim_end(), attendu.trim(), "{source}");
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

// ---------------------------------------------------------------- Classes

#[test]
fn classe_attributs_et_methodes() {
    verifier(
        r#"
classe Compte:
    """Un compte."""
    banque = "NEXUS"
    fonction __créer__(soi, nom, solde=0):
        soi.nom = nom
        soi.solde = solde
    fonction déposer(soi, montant):
        soi.solde += montant
        retourner soi
c = Compte("Awa", solde=5)
c.déposer(10).déposer(1)
c.ville = "Douala"
afficher(c.nom, c.solde, c.ville, c.banque, Compte.banque)
afficher(c, [c], Compte, type(c), type(Compte))
supprimer c.ville
essayer:
    c.ville
sauf ErreurAttribut comme e:
    afficher(e)
"#,
        "Awa 16 Douala NEXUS NEXUS\n<objet Compte> [<objet Compte>] <classe Compte> Compte classe\nun objet Compte n'a pas d'attribut « ville »",
    );
}

#[test]
fn attribut_de_classe_ou_d_objet() {
    // « soi.n += 1 » lit l'attribut de la classe puis écrit celui de l'objet.
    verifier(
        r#"
classe A:
    n = 0
    vus = []
    fonction plus(soi):
        soi.n += 1
        A.n += 10
        soi.vus.ajouter(soi.n)
a, b = A(), A()
a.plus()
b.plus()
afficher(a.n, b.n, A.n, A.vus)
"#,
        "1 11 20 [1, 11]",
    );
}

#[test]
fn heritage_simple() {
    verifier(
        r#"
classe Animal:
    fonction __créer__(soi, nom):
        soi.nom = nom
    fonction cri(soi):
        retourner "..."
    fonction parler(soi):
        retourner f"{soi.nom} : {soi.cri()}"
classe Chien(Animal):
    fonction __créer__(soi, nom, race="?"):
        parent().__créer__(nom)
        soi.race = race
    fonction cri(soi):
        retourner "ouaf" + parent().cri()
c = Chien("Rex", race="berger")
afficher(c.parler(), c.race, Animal("Zoé").parler())
afficher(est_un(c, Animal), est_un(Animal("a"), Chien), est_un(c, (entier, Chien)))
"#,
        "Rex : ouaf... berger Zoé : ...\nvrai faux vrai",
    );
}

#[test]
fn heritage_multiple() {
    // En losange, chaque classe est visitée une seule fois.
    verifier(
        r#"
classe A:
    fonction nom(soi):
        retourner "A"
classe B(A):
    fonction nom(soi):
        retourner "B" + parent().nom()
classe C(A):
    fonction nom(soi):
        retourner "C" + parent().nom()
classe D(B, C):
    fonction nom(soi):
        retourner "D" + parent().nom()
afficher(D().nom(), est_un(D(), C))
"#,
        "DBCA vrai",
    );
    echoue(
        "classe A:\n    rien\nclasse B(A):\n    rien\nclasse C(A, B):\n    rien",
        Genre::Type,
        5,
        "se contredisent",
    );
    echoue(
        "classe A(3):\n    rien",
        Genre::Type,
        1,
        "pas sur un entier",
    );
}

#[test]
fn parent_dans_une_fonction_interieure() {
    verifier(
        r#"
classe A:
    x = 5
    fonction v(soi, k):
        retourner k * 2
classe B(A):
    x = 6
    fonction v(soi, k):
        f = fonction(z): parent().v(z)
        retourner [parent().v(i) pour i dans intervalle(k)] + [f(9), parent().x]
afficher(B().v(3))
"#,
        "[0, 2, 4, 18, 5]",
    );
    // Sans base, parent().__créer__() ne fait rien.
    verifier(
        "classe A:\n    fonction __créer__(soi):\n        parent().__créer__()\n        soi.x = 1\nafficher(A().x)",
        "1",
    );
    echoue("parent().x", Genre::Nom, 1, "« parent »");
    echoue(
        "classe A:\n    fonction f(soi):\n        parent().absente()\nA().f()",
        Genre::Attribut,
        3,
        "« absente »",
    );
}

#[test]
fn proprietes() {
    let classe = "classe Carré:\n    fonction __créer__(soi, c):\n        soi.c = c\n    @propriété\n    fonction aire(soi):\n        retourner soi.c ** 2\n";
    verifier(
        r#"
classe Carré:
    fonction __créer__(soi, c):
        soi.c = c
    @propriété
    fonction aire(soi):
        retourner soi.c ** 2
k = Carré(3)
k.c = 4
afficher(k.aire)
"#,
        "16",
    );
    let affecter = format!("{classe}Carré(2).aire = 3");
    echoue(&affecter, Genre::Attribut, 7, "est une propriété");
    let appeler = format!("{classe}Carré(2).aire()");
    echoue(&appeler, Genre::Type, 7, "ne s'appelle pas");
    // L'autre écriture, sans décorateur.
    verifier(
        "classe A:\n    fonction lire(soi):\n        retourner 5\n    p = propriété(lire)\nafficher(A().p)",
        "5",
    );
}

#[test]
fn methodes_statiques_et_de_classe() {
    verifier(
        r#"
classe A:
    nom = "A"
    @statique
    fonction double(x):
        retourner x * 2
    @de_classe
    fonction qui(cls, x=0):
        retourner (cls.nom, x)
classe B(A):
    nom = "B"
afficher(A.double(1), A().double(2), B.qui(3), B().qui(x=4))
"#,
        "2 4 (\"B\", 3) (\"B\", 4)",
    );
}

#[test]
fn methode_gardee_dans_une_variable() {
    verifier(
        r#"
classe A:
    fonction __créer__(soi, n):
        soi.n = n
    fonction plus(soi, x=1):
        retourner soi.n + x
a = A(10)
f = a.plus
a.n = 20
afficher(f(), f(x=3), A.plus(a, 5), f == a.plus, f == A(20).plus)
"#,
        "21 23 25 vrai faux",
    );
}

#[test]
fn objets_mal_employes() {
    echoue(
        "classe A:\n    rien\nA(1)",
        Genre::Type,
        3,
        "n'attend aucune valeur",
    );
    echoue(
        "classe A:\n    rien\nA()()",
        Genre::Type,
        3,
        "un objet A ne s'appelle pas",
    );
    echoue(
        "classe A:\n    rien\nA() < A()",
        Genre::Type,
        3,
        "ne compare pas",
    );
    echoue(
        "classe A:\n    rien\nA() + 1",
        Genre::Type,
        3,
        "ne s'applique pas",
    );
    echoue(
        "classe A:\n    rien\nlongueur(A())",
        Genre::Type,
        3,
        "un objet A",
    );
    echoue(
        "classe A:\n    rien\nA()[0]",
        Genre::Type,
        3,
        "n'a pas d'éléments",
    );
    echoue(
        "classe A:\n    rien\npour x dans A():\n    rien",
        Genre::Type,
        3,
        "ne parcourt pas",
    );
    let e = echoue(
        "classe A:\n    fonction déposer(soi):\n        rien\nA().deposer()",
        Genre::Attribut,
        4,
        "« deposer »",
    );
    assert!(e.aide.unwrap().contains("« déposer »"));
}

#[test]
fn portee_dans_une_classe() {
    // Les méthodes ne voient pas les membres de la classe par leur seul nom.
    verifier(
        r#"
n = "module"
classe A:
    n = "classe"
    copie = n
    fonction lire(soi):
        retourner (n, soi.n)
afficher(A().lire(), A.copie)
fonction fabriquer(base):
    classe Interne:
        fonction lire(soi):
            retourner base
    retourner Interne
afficher(fabriquer(1)().lire(), fabriquer(2)().lire())
"#,
        "(\"module\", \"classe\") classe\n1 2",
    );
}

// ----------------------------------------------------- Méthodes spéciales

#[test]
fn methodes_speciales_de_calcul() {
    verifier(
        r#"
classe V:
    fonction __créer__(soi, x, y):
        soi.x, soi.y = x, y
    fonction __représentation__(soi):
        retourner f"V({soi.x}, {soi.y})"
    fonction __plus__(soi, a):
        retourner V(soi.x + a.x, soi.y + a.y)
    fonction __moins__(soi, a):
        retourner V(soi.x - a.x, soi.y - a.y)
    fonction __fois__(soi, k):
        retourner V(soi.x * k, soi.y * k)
    fonction __divisé__(soi, k):
        retourner V(soi.x / k, soi.y / k)
    fonction __opposé__(soi):
        retourner soi * -1
a, b = V(1, 2), V(3, 5)
afficher(a + b, b - a, a * 3, a / 2, -a)
c = a
a += b
afficher(a, c)
"#,
        "V(4, 7) V(2, 3) V(3, 6) V(0.5, 1.0) V(-1, -2)\nV(4, 7) V(1, 2)",
    );
}

#[test]
fn methodes_speciales_de_comparaison() {
    verifier(
        r#"
classe N:
    fonction __créer__(soi, n):
        soi.n = n
    fonction __égal__(soi, a):
        retourner est_un(a, N) et soi.n == a.n
    fonction __inférieur__(soi, a):
        retourner soi.n < a.n
    fonction __représentation__(soi):
        retourner f"N{soi.n}"
a, b, c = N(3), N(1), N(2)
afficher(a == N(3), a != N(3), a == b, a == 3, a < b, a > b)
afficher(trier([a, b, c]), minimum(a, b, c), maximum([a, b, c]))
afficher(N(2) dans [a, b, c], [a, b].position(N(1)), [a, b, c].compter(N(3)))
"#,
        "vrai faux faux faux faux vrai\n[N1, N2, N3] N1 N3\nvrai 1 1",
    );
    // Sans __égal__, un objet n'est égal qu'à lui-même.
    verifier(
        "classe A:\n    rien\na = A()\nafficher(a == a, a == A(), a != A(), {a: 1}[a])",
        "vrai faux vrai 1",
    );
}

#[test]
fn methodes_speciales_de_collection() {
    verifier(
        r#"
classe Pile:
    fonction __créer__(soi, *v):
        soi.v = liste(v)
    fonction __longueur__(soi):
        retourner longueur(soi.v)
    fonction __parcourir__(soi):
        retourner soi.v
    fonction __contient__(soi, x):
        retourner x dans soi.v
    fonction __élément__(soi, i):
        retourner soi.v[i]
    fonction __changer_élément__(soi, i, x):
        soi.v[i] = x
    fonction __retirer_élément__(soi, i):
        supprimer soi.v[i]
p = Pile(1, 2, 3, 4)
afficher(longueur(p), 2 dans p, non 9 dans p, p[0], p[-1], p[1:3])
p[0] = 9
p[1] += 10
supprimer p[2]
afficher(p.v, liste(p), somme(p), [x * 2 pour x dans p])
fonction f(*a):
    retourner a
afficher(f(*p), booléen(p), booléen(Pile()), "vide" si non Pile() sinon "")
"#,
        "4 vrai vrai 1 4 [2, 3]\n[9, 12, 4] [9, 12, 4] 25 [18, 24, 8]\n(9, 12, 4) vrai faux vide",
    );
}

#[test]
fn methodes_speciales_d_affichage_et_d_appel() {
    verifier(
        r#"
classe A:
    fonction __texte__(soi):
        retourner "texte"
    fonction __représentation__(soi):
        retourner "repr"
classe B(A):
    fonction __appeler__(soi, x, *, k=1):
        retourner x * k
    fonction __booléen__(soi):
        retourner faux
b = B()
afficher(b, [b], {"b": b}, f"{b}|{b:>6}", texte(b) + "!")
afficher(b(2), b(2, k=5), booléen(b), b ou "faux", [f(1) pour f dans [b, fonction(x): -x]])
"#,
        "texte [repr] {\"b\": repr} texte| texte texte!\n2 10 faux faux [1, -1]",
    );
    echoue(
        "classe A:\n    fonction __texte__(soi):\n        retourner 3\nafficher(A())",
        Genre::Type,
        4,
        "doit renvoyer un texte",
    );
    echoue(
        "classe A:\n    fonction __parcourir__(soi):\n        retourner soi\nliste(A())",
        Genre::Type,
        4,
        "doit renvoyer une collection",
    );
}

#[test]
fn methodes_speciales_sous_leur_nom_python() {
    // Celles qui n'ont pas de nom français gardent celui de Python.
    verifier(
        r#"
classe A:
    fonction __floordiv__(soi, a):
        retourner "//"
    fonction __radd__(soi, a):
        retourner a + 1
    fonction __le__(soi, a):
        retourner vrai
    fonction __len__(soi):
        retourner 7
afficher(A() // 2, 1 + A(), A() <= 1, 1 >= A(), longueur(A()), somme([A(), A()]))
"#,
        "// 2 vrai vrai 7 2",
    );
}

// -------------------------------------------------------------- Fonctions

#[test]
fn parametres_de_toutes_sortes() {
    verifier(
        r#"
fonction f(a, b=2, *reste, c, d=4, **options):
    retourner (a, b, reste, c, d, options)
afficher(f(1, c=3))
afficher(f(1, 2, 3, 4, c=5, z=6))
afficher(f(c=1, a=2))
afficher(f(*[1, 2], *(3,), c=0, **{"d": 1, "e": 2}))
"#,
        "(1, 2, (), 3, 4, {})\n(1, 2, (3, 4), 5, 4, {\"z\": 6})\n(2, 2, (), 1, 4, {})\n(1, 2, (3,), 0, 1, {\"e\": 2})",
    );
    // Un mot-clé peut nommer une valeur : utile avec **options.
    verifier(
        "fonction f(**o):\n    retourner o\nafficher(f(si=1, été=2))",
        "{\"si\": 1, \"été\": 2}",
    );
}

#[test]
fn valeurs_par_defaut_calculees_une_fois() {
    verifier(
        r#"
n = 1
fonction f(x=n, l=[]):
    l.ajouter(x)
    retourner l
n = 2
f()
afficher(f(5), f(6, []))
"#,
        "[1, 5] [6]",
    );
}

#[test]
fn appels_mal_ecrits() {
    let f = "fonction f(a, b=1):\n    rien\n";
    for (appel, extrait) in [
        ("f()", "f() attend une valeur pour « a »"),
        ("f(1, 2, 3)", "f() attend de 1 à 2 valeurs, 3 reçues"),
        ("f(1, a=2)", "f() reçoit deux fois « a »"),
        ("f(1, z=2)", "f() n'a pas de paramètre « z »"),
        ("f(1, **{\"b\": 1, \"a\": 2})", "f() reçoit deux fois « a »"),
        ("f(b=1, **{\"b\": 1})", "« b » est donné deux fois"),
        ("f(**[1])", "« ** » attend un dictionnaire, pas une liste"),
        (
            "f(**{1: 2})",
            "un nom de paramètre est un texte, pas un entier",
        ),
    ] {
        echoue(&format!("{f}{appel}"), Genre::Type, 3, extrait);
    }
    let e = echoue(
        "fonction f(montant):\n    rien\nf(montan=1)",
        Genre::Type,
        3,
        "« montan »",
    );
    assert!(e.aide.unwrap().contains("« montant »"));
    echoue("fonction f(*, k):\n    rien\nf(1)", Genre::Type, 3, "f()");
    echoue(
        "longueur(x=1)",
        Genre::Type,
        1,
        "n'a pas de paramètre « x »",
    );
    let e = echoue("trier([1], cle=1)", Genre::Type, 1, "« cle »");
    assert!(e.aide.unwrap().contains("clé, inverse"));
}

#[test]
fn definitions_mal_ecrites() {
    echoue(
        "fonction f(a, *):\n    rien",
        Genre::Syntaxe,
        1,
        "nom de paramètre attendu",
    );
    echoue(
        "fonction f(*a, *b):\n    rien",
        Genre::Syntaxe,
        1,
        "un seul paramètre",
    );
    echoue(
        "fonction f(a, a):\n    rien",
        Genre::Syntaxe,
        1,
        "deux fois",
    );
    echoue("f(a=1, 2)", Genre::Syntaxe, 1, "ne peut pas suivre");
    echoue("f = fonction(x) x", Genre::Syntaxe, 1, "« : » attendu");
}

#[test]
fn fonctions_anonymes() {
    valeurs(&[
        ("(fonction(): 1)()", "1"),
        ("(fonction(x, y=2): x + y)(1)", "3"),
        (
            "(fonction(*a, k=2, **o): (a, k, o))(1, z=3)",
            "((1,), 2, {\"z\": 3})",
        ),
        ("(fonction(x): fonction(y): x * y)(3)(4)", "12"),
        ("(fonction(x): x si x sinon 9)(0)", "9"),
        ("{\"a\": fonction(x): x + 1}[\"a\"](1)", "2"),
        ("trier([3, -1, 2], clé=fonction(n): -n)", "[3, 2, -1]"),
    ]);
}

#[test]
fn fermetures() {
    // La variable est partagée : sa dernière valeur compte.
    verifier(
        r#"
fs = [fonction(): i pour i dans intervalle(3)]
gs = [fonction(i=i): i pour i dans intervalle(3)]
afficher([f() pour f dans fs], [g() pour g dans gs])
fonction compteur():
    total = [0]
    fonction plus(n=1):
        total[0] += n
        retourner total[0]
    retourner plus
a, b = compteur(), compteur()
a()
a(5)
afficher(a(), b())
"#,
        "[2, 2, 2] [0, 1, 2]\n7 1",
    );
    echoue(
        "fonction f():\n    n = 0\n    fonction g():\n        n += 1\n    g()\nf()",
        Genre::Nom,
        4,
        "pas encore de valeur",
    );
}

#[test]
fn decorateurs() {
    verifier(
        r#"
fonction fois(k):
    fonction deco(f):
        fonction neuve(*a, **o):
            retourner f(*a, **o) * k
        retourner neuve
    retourner deco
fonction entre(f):
    retourner fonction(x): "<" + f(x) + ">"
@entre
@fois(2)
fonction écho(x):
    retourner x
afficher(écho("ab"))
fonction marquer(c):
    c.marque = "oui"
    retourner c
@marquer
classe A:
    @fois(10)
    fonction m(soi, x=1):
        retourner x
afficher(A.marque, A().m(), A().m(x=3))
"#,
        "<abab>\noui 10 30",
    );
}

// --------------------------------------------- Compréhensions et tranches

#[test]
fn comprehensions() {
    valeurs(&[
        ("[x * 2 pour x dans [3, 1, 2] si x > 1]", "[6, 4]"),
        (
            "[(i, j) pour i dans intervalle(3) pour j dans intervalle(i) si i + j > 1]",
            "[(2, 0), (2, 1)]",
        ),
        (
            "{c: i pour i, c dans énumérer(\"ab\")}",
            "{\"a\": 0, \"b\": 1}",
        ),
        ("{x % 2: x pour x dans intervalle(5)}", "{0: 4, 1: 3}"),
        (
            "[[i * j pour j dans intervalle(3)] pour i dans intervalle(2)]",
            "[[0, 0, 0], [0, 1, 2]]",
        ),
        (
            "[\"pair\" si x % 2 == 0 sinon \"impair\" pour x dans [1, 2]]",
            "[\"impair\", \"pair\"]",
        ),
        ("somme(x * x pour x dans [1, 2, 3])", "14"),
        ("[x pour x dans []]", "[]"),
        // Pas de générateur : les parenthèses donnent une liste.
        ("(x pour x dans \"ab\")", "[\"a\", \"b\"]"),
    ]);
}

#[test]
fn portee_des_comprehensions() {
    verifier(
        r#"
x = 10
l = [x pour x dans intervalle(3)]
afficher(x, l)
fonction f(n):
    retourner [[n * i + j pour j dans intervalle(i)] pour i dans intervalle(3)]
afficher(f(2))
classe A:
    n = 3
    l = [i pour i dans intervalle(n)]
afficher(A.l)
"#,
        "10 [0, 1, 2]\n[[], [2], [4, 5]]\n[0, 1, 2]",
    );
    echoue("l = [k pour k dans [1]]\nk", Genre::Nom, 2, "« k »");
    echoue("[x pour x dans 3]", Genre::Type, 1, "ne parcourt pas");
    echoue(
        "[1 / x pour x dans [1, 0]]",
        Genre::Calcul,
        1,
        "division par zéro",
    );
}

#[test]
fn tranches() {
    valeurs(&[
        ("[0, 1, 2, 3, 4][::-1]", "[4, 3, 2, 1, 0]"),
        ("[0, 1, 2, 3, 4][::2]", "[0, 2, 4]"),
        ("[0, 1, 2, 3, 4][3:0:-1]", "[3, 2, 1]"),
        ("[0, 1, 2, 3, 4][-1:-4:-2]", "[4, 2]"),
        ("[0, 1, 2, 3, 4][-99:2]", "[0, 1]"),
        ("[0, 1, 2, 3, 4][99:-99:-3]", "[4, 1]"),
        ("[0, 1, 2, 3, 4][3:1]", "[]"),
        ("[0, 1, 2, 3, 4][rien:rien:rien]", "[0, 1, 2, 3, 4]"),
        ("[][::-1]", "[]"),
        ("\"bonjour\"[-4:]", "\"jour\""),
        ("\"été\"[::-1]", "\"été\""),
        ("\"\"[1:5]", "\"\""),
        ("(1, 2, 3)[1:]", "(2, 3)"),
        ("(1, 2, 3)[5:]", "()"),
        ("liste(intervalle(10)[8:2:-3])", "[8, 5]"),
        ("intervalle(1, 9, 2)[::-1][0]", "7"),
        (
            "[1, 2, 3][-9223372036854775807:9223372036854775807]",
            "[1, 2, 3]",
        ),
    ]);
    echoue("[1][::0]", Genre::Valeur, 1, "ne peut pas être 0");
    echoue("[1][\"a\":]", Genre::Type, 1, "un rang est un entier");
    echoue("{1: 2}[0:1]", Genre::Type, 1, "pas de rangs");
    echoue("rien[0:1]", Genre::Type, 1, "pas d'éléments");
}

#[test]
fn tranches_modifiees() {
    verifier(
        r#"
l = [1, 2, 3, 4]
l[1:3] = [9]
afficher(l)
l[9:] = "ab"
l[0:0] = (0,)
afficher(l)
supprimer l[1:3]
afficher(l)
l[2:1] = [7, 8]
afficher(l)
l[:] = l
l[-1:] = []
afficher(l)
supprimer l[:]
afficher(l)
"#,
        "[1, 9, 4]\n[0, 1, 9, 4, \"a\", \"b\"]\n[0, 4, \"a\", \"b\"]\n[0, 4, 7, 8, \"a\", \"b\"]\n[0, 4, 7, 8, \"a\"]\n[]",
    );
    echoue(
        "l = [1, 2]\nl[::2] = [3]",
        Genre::Valeur,
        2,
        "ne peut pas avoir de pas",
    );
    echoue(
        "t = \"abc\"\nt[0:1] = \"x\"",
        Genre::Type,
        2,
        "ne se modifie pas",
    );
}

#[test]
fn supprimer() {
    verifier(
        r#"
d = {"a": 1, "b": 2}
l = [1, 2, 3]
supprimer d["a"], l[-1], l[0]
afficher(d, l)
supprimer = 4
afficher(supprimer)
"#,
        "{\"b\": 2} [2]\n4",
    );
    echoue("x = 1\nsupprimer x\nx", Genre::Nom, 3, "« x »");
    echoue("supprimer x", Genre::Nom, 1, "« x »");
    echoue("d = {}\nsupprimer d[1]", Genre::Acces, 2, "absente");
    echoue("l = []\nsupprimer l[0]", Genre::Acces, 2, "rang 0");
    echoue(
        "t = (1,)\nsupprimer t[0]",
        Genre::Type,
        2,
        "ne se modifie pas",
    );
    echoue("supprimer f()", Genre::Syntaxe, 1, "un appel de fonction");
}

// -------------------------------------------------- Opérateurs et formats

#[test]
fn operateurs_combines() {
    verifier(
        r#"
x = 7
x -= 2
x *= 3
x //= 2
x **= 2
x %= 10
x <<= 3
x >>= 1
x |= 1
x &= 7
x ^= 2
x /= 2
afficher(x)
appels = []
fonction rang():
    appels.ajouter(1)
    retourner 0
l = [5]
l[rang()] += 2
afficher(l, longueur(appels))
"#,
        "3.5\n[7] 1",
    );
    // « += » complète la liste sur place, « + » en crée une autre.
    verifier(
        "a = [1]\nb = a\nb += [2]\nb = b + [3]\nafficher(a, b)",
        "[1, 2] [1, 2, 3]",
    );
    echoue("x += 1", Genre::Nom, 1, "« x »");
    echoue("x = 1\nx += \"a\"", Genre::Type, 2, "un entier et un texte");
    echoue("1 += 1", Genre::Syntaxe, 1, "ne peut pas recevoir");
}

#[test]
fn operateurs_sur_les_bits() {
    valeurs(&[
        ("5 & 3", "1"),
        ("5 | 3", "7"),
        ("5 ^ 3", "6"),
        ("~5", "-6"),
        ("1 << 4", "16"),
        ("-8 >> 1", "-4"),
        ("-1 >> 200", "-1"),
        ("1 << 62", "4611686018427387904"),
        ("vrai & faux", "faux"),
        ("vrai ^ faux", "vrai"),
        ("~vrai", "faux"),
        // De la plus forte à la plus faible : décalage, &, ^, |, comparaison.
        ("1 | 2 ^ 3 & 4 << 1", "3"),
        ("1 + 2 << 1", "6"),
        ("5 & 3 == 1", "vrai"),
        ("~1 + 2", "0"),
    ]);
    echoue("1 << -1", Genre::Valeur, 1, "décalage");
    echoue("1 << 64", Genre::Calcul, 1, "trop grand");
    echoue("1.5 & 1", Genre::Type, 1, "« & »");
    echoue("vrai & 1", Genre::Type, 1, "un booléen et un entier");
    echoue("[1] @ [2]", Genre::Type, 1, "« @ »");
}

#[test]
fn choix() {
    valeurs(&[
        ("1 si vrai sinon 1 / 0", "1"),
        ("1 si faux sinon 2 si faux sinon 3", "3"),
        ("(1, 2) si [] sinon {}", "{}"),
    ]);
    echoue("1 si vrai", Genre::Syntaxe, 1, "« sinon » attendu");
}

#[test]
fn textes_formates() {
    valeurs(&[
        ("f\"{1 + 1} et {[1, 'a']}\"", "\"2 et [1, \\\"a\\\"]\""),
        ("f\"{{}}{1}\"", "\"{}1\""),
        ("f\"{3.14159:.2f}|{2.5:.0f}|{3:.1f}\"", "\"3.14|2|3.0\""),
        (
            "f\"{42:6}|{42:<6}|{42:^6}|{42:06}|{-42:06}\"",
            "\"    42|42    |  42  |000042|-00042\"",
        ),
        (
            "f\"{'ab':5}|{'ab':>5}|{'ab':*^6}|{'abcd':.2}\"",
            "\"ab   |   ab|**ab**|ab\"",
        ),
        (
            "f\"{1234567:,}|{1234567.891:,.2f}|{-1234:_}\"",
            "\"1,234,567|1,234,567.89|-1_234\"",
        ),
        // Python n'a pas l'espace comme séparateur de milliers.
        ("f\"{1234567: }|{5: }|{5:+}\"", "\" 1234567| 5|+5\""),
        (
            "f\"{255:x}|{255:X}|{5:b}|{8:o}|{0.256:.1%}\"",
            "\"ff|FF|101|10|25.6%\"",
        ),
        ("f\"{'a' si vrai sinon 'b'}{[1, 2, 3][1:]}\"", "\"a[2, 3]\""),
        ("f'{rien} {vrai}'", "\"rien vrai\""),
        ("rf\"\\d{1}\"", "\"\\\\d1\""),
    ]);
    echoue(
        "f\"{3:z}\"",
        Genre::Valeur,
        1,
        "le format « z » ne convient pas",
    );
    echoue(
        "f\"{'a':.2f}\"",
        Genre::Valeur,
        1,
        "ne convient pas à un texte",
    );
    echoue("f\"{1:99999999}\"", Genre::Valeur, 1, "ne convient pas");
    echoue("f\"}\"", Genre::Lexicale, 1, "ne referme rien");
    echoue("x = 1\nf\"a {y}\"", Genre::Nom, 2, "« y »");
}

#[test]
fn textes_sur_plusieurs_lignes() {
    verifier(
        "x = 2\nafficher(f\"\"\"a{x}\n\"b\" \\\nc\"\"\", r\"\\n\")",
        "a2\n\"b\" c \\n",
    );
}

// ------------------------------------------------------ Erreurs rattrapées

#[test]
fn ordre_de_finalement() {
    verifier(
        r#"
fonction f(x):
    essayer:
        afficher("corps")
        retourner 1 / x
    sauf ErreurCalcul:
        afficher("sauf")
        retourner "erreur"
    finalement:
        afficher("fin")
afficher(f(1))
afficher(f(0))
"#,
        "corps\nfin\n1.0\ncorps\nsauf\nfin\nerreur",
    );
    // « retourner » et « arrêter » dans finalement remplacent la suite prévue.
    verifier(
        "fonction f():\n    essayer:\n        1 / 0\n    finalement:\n        retourner \"sauvé\"\nafficher(f())",
        "sauvé",
    );
    verifier(
        "pour i dans [1, 2]:\n    essayer:\n        continuer\n    finalement:\n        afficher(i)\n        arrêter",
        "1",
    );
    // Une erreur du bloc sauf laisse finalement s'exécuter.
    verifier(
        r#"
essayer:
    essayer:
        1 / 0
    sauf:
        échouer("autre")
    finalement:
        afficher("fin")
sauf comme e:
    afficher(e)
"#,
        "fin\nautre",
    );
}

#[test]
fn erreurs_par_classe() {
    verifier(
        r#"
fonction genre(f):
    essayer:
        f()
    sauf ErreurCalcul:
        retourner "calcul"
    sauf (ErreurNom, ErreurAccès):
        retourner "nom ou accès"
    sauf Erreur comme e:
        retourner "autre : " + texte(e)
afficher(genre(fonction(): 1 / 0))
afficher(genre(fonction(): inconnu))
afficher(genre(fonction(): [][0]), genre(fonction(): {}[1]))
afficher(genre(fonction(): 1 + "a"))
"#,
        "calcul\nnom ou accès\nnom ou accès nom ou accès\nautre : « + » ne s'applique pas entre un entier et un texte",
    );
    for (source, classe) in [
        ("1 + \"a\"", "ErreurType"),
        ("inconnu", "ErreurNom"),
        ("1 / 0", "ErreurCalcul"),
        ("[][0]", "ErreurAccès"),
        ("afficher.x", "ErreurAttribut"),
        ("importer inconnu", "ErreurImport"),
        ("entier(\"a\")", "ErreurValeur"),
        ("\"a\" * 99999999999", "ErreurLimite"),
    ] {
        let programme = format!("essayer:\n    {source}\nsauf {classe}:\n    afficher(\"bien\")");
        verifier(&programme, "bien");
    }
    // Une erreur que rien ne rattrape continue son chemin.
    echoue(
        "essayer:\n    1 / 0\nsauf ErreurNom:\n    rien",
        Genre::Calcul,
        2,
        "division par zéro",
    );
    echoue(
        "essayer:\n    1 / 0\nsauf entier:\n    rien",
        Genre::Type,
        3,
        "une classe d'erreur",
    );
}

#[test]
fn classes_d_erreurs_du_programme() {
    let source = r#"
classe ErreurStock(ErreurValeur):
    fonction __créer__(soi, article, reste):
        parent().__créer__(f"{article} : reste {reste}")
        soi.reste = reste
essayer:
    échouer(ErreurStock("riz", 2))
sauf ErreurType:
    afficher("non")
sauf ErreurValeur comme e:
    afficher(e, e.reste, e.message, e.args, est_un(e, ErreurStock), type(e))
"#;
    verifier(
        r#"
classe ErreurStock(ErreurValeur):
    fonction __créer__(soi, article, reste):
        parent().__créer__(f"{article} : reste {reste}")
        soi.reste = reste
essayer:
    échouer(ErreurStock("riz", 2))
sauf ErreurType:
    afficher("non")
sauf ErreurValeur comme e:
    afficher(e, e.reste, e.message, e.args, est_un(e, ErreurStock), type(e))
"#,
        "riz : reste 2 2 riz : reste 2 (\"riz : reste 2\",) vrai ErreurStock",
    );
    // Le nom de la classe apparaît si personne ne la rattrape.
    let source = format!("{source}échouer(ErreurStock(\"mil\", 0))");
    let e = echoue(&source, Genre::Valeur, 12, "ErreurStock : mil : reste 0");
    assert!(e.exception.is_some());
    // Une erreur de Feron n'est pas une erreur du programme.
    echoue(
        "classe E(Erreur):\n    rien\nessayer:\n    1 / 0\nsauf E:\n    rien",
        Genre::Calcul,
        4,
        "division",
    );
}

#[test]
fn echouer() {
    echoue("échouer(\"zut\")", Genre::Programme, 1, "zut");
    echoue("échouer(ErreurValeur(\"non\"))", Genre::Valeur, 1, "non");
    echoue("échouer(ErreurAccès)", Genre::Acces, 1, "ErreurAccès");
    echoue("échouer()", Genre::Programme, 1, "besoin d'un message");
    // Sans valeur, dans un bloc sauf, la même erreur repart de son origine.
    let e = echoue(
        "fonction f():\n    1 / 0\nessayer:\n    f()\nsauf:\n    échouer()",
        Genre::Calcul,
        2,
        "division par zéro",
    );
    assert_eq!(e.trace.unwrap().appels.len(), 1);
    verifier(
        r#"
fonction relancer():
    échouer()
essayer:
    essayer:
        [1][5]
    sauf:
        essayer:
            1 / 0
        sauf:
            rien
        relancer()
sauf ErreurAccès comme e:
    afficher(e)
"#,
        "aucun élément au rang 5",
    );
}

#[test]
fn essayer_mal_ecrit() {
    echoue(
        "essayer:\n    1\nafficher(1)",
        Genre::Syntaxe,
        3,
        "« sauf » attendu",
    );
    echoue(
        "essayer:\n    1\nsauf:\n    2\nsauf Erreur:\n    3",
        Genre::Syntaxe,
        5,
        "ne servirait jamais",
    );
    // Les classes ne sont évaluées qu'en cas d'erreur.
    verifier(
        "essayer:\n    1\nsauf inconnue:\n    2\nafficher(\"ok\")",
        "ok",
    );
}

// ------------------------------------------------------------- Ressources

#[test]
fn avec() {
    verifier(
        r#"
classe R:
    fonction __créer__(soi, nom, absorbe=faux):
        soi.nom, soi.absorbe = nom, absorbe
    fonction __entrer__(soi):
        afficher("ouvre", soi.nom)
        retourner soi.nom
    fonction __sortir__(soi, genre, valeur, trace):
        afficher("ferme", soi.nom, genre, valeur)
        retourner soi.absorbe
fonction f():
    avec R("x"):
        retourner 5
afficher(f())
avec R("a", vrai) comme a, R("b") comme b:
    afficher(a + b)
    1 / 0
afficher("suite")
pour i dans [1, 2]:
    avec R(i):
        arrêter
essayer:
    avec R("c"):
        échouer("zut")
sauf comme e:
    afficher(e)
"#,
        "ouvre x\nferme x rien rien\n5\nouvre a\nouvre b\nab\nferme b Erreur de calcul division par zéro\nferme a Erreur de calcul division par zéro\nsuite\nouvre 1\nferme 1 rien rien\nouvre c\nferme c Erreur signalée zut\nzut",
    );
    let e = echoue("x = 3\navec x:\n    rien", Genre::Type, 2, "un entier");
    assert!(e.aide.unwrap().contains("__entrer__"));
    // Hors de cette position, « avec » reste un nom ordinaire.
    verifier("avec = 1\nafficher(avec + 1)", "2");
}

// ---------------------------------------------------------------- Modules

/// Crée un dossier qui contient ces fichiers.
fn dossier(nom: &str, fichiers: &[(&str, &str)]) -> PathBuf {
    let racine = Path::new(env!("CARGO_TARGET_TMPDIR"))
        .join("nouveautes")
        .join(nom);
    let _ = fs::remove_dir_all(&racine);
    for (chemin, contenu) in fichiers {
        let chemin = racine.join(chemin);
        fs::create_dir_all(chemin.parent().unwrap()).unwrap();
        fs::write(chemin, contenu).unwrap();
    }
    racine
}

/// Exécute le premier fichier, qui peut importer les autres.
fn projet(nom: &str, fichiers: &[(&str, &str)]) -> (String, Result<(), Erreur>) {
    let racine = dossier(nom, fichiers);
    let sortie = Memoire::default();
    let contexte = Contexte {
        racine: Some(racine),
        ..Contexte::nouveau(sortie.clone())
    };
    let resultat = Session::nouvelle(contexte).executer(fichiers[0].1);
    (
        String::from_utf8(sortie.octets()).unwrap(),
        resultat.map(|_| ()),
    )
}

fn verifier_projet(nom: &str, fichiers: &[(&str, &str)], attendu: &str) {
    let (sortie, resultat) = projet(nom, fichiers);
    if let Err(e) = resultat {
        panic!("{nom}\n{}", e.afficher(fichiers[0].1, "principal"));
    }
    assert_eq!(sortie.trim_end(), attendu, "{nom}");
}

/// Renvoie ce que le projet affiche et son erreur mise en forme.
fn projet_en_erreur(nom: &str, fichiers: &[(&str, &str)], genre: Genre) -> (String, String) {
    let (sortie, resultat) = projet(nom, fichiers);
    let e = resultat.expect_err(nom);
    assert_eq!(e.genre, genre, "{nom} : {}", e.message);
    (sortie, e.afficher(fichiers[0].1, "principal.feron"))
}

#[test]
fn importer_un_module() {
    verifier_projet(
        "importer",
        &[
            ("principal.feron", "importer calcul, calcul comme c\ndepuis calcul importer (double, TVA comme taux,)\nafficher(calcul.double(2), c.TVA, double(3), taux, c == calcul)\nimporter calcul\nafficher(calcul, type(calcul))"),
            ("calcul.feron", "afficher(\"chargé\")\nTVA = 0.18\nfonction double(x):\n    retourner x * 2\n"),
        ],
        "chargé\n4 0.18 6 0.18 vrai\n<module calcul> module",
    );
}

#[test]
fn importer_dans_une_fonction() {
    verifier_projet(
        "dans_une_fonction",
        &[
            ("principal.feron", "fonction f():\n    importer m\n    retourner m.v\nafficher(f())\nessayer:\n    m\nsauf ErreurNom:\n    afficher(\"locale\")"),
            ("m.feron", "v = 5"),
        ],
        "5\nlocale",
    );
}

#[test]
fn chaque_module_a_ses_variables() {
    verifier_projet(
        "variables",
        &[
            (
                "principal.feron",
                "importer m\nn = 1\nafficher(m.lire(), n)\nm.n = 7\nafficher(m.lire(), n)",
            ),
            ("m.feron", "n = 5\nfonction lire():\n    retourner n\n"),
        ],
        "5 1\n7 1",
    );
}

#[test]
fn importer_un_dossier() {
    verifier_projet(
        "dossier",
        &[
            ("principal.feron", "importer outils.phrases\nimporter outils.mesures comme m\ndepuis outils importer mesures\nafficher(outils.phrases.crier(\"a\"), m.aire(2, 3), mesures == m)\nimporter paquet\nafficher(paquet.version, outils)\ndepuis paquet.sous importer v\nafficher(v)"),
            ("outils/phrases.feron", "fonction crier(t):\n    retourner t.majuscules() + \"!\""),
            ("outils/mesures.feron", "depuis outils.phrases importer crier\nfonction aire(a, b):\n    retourner a * b"),
            ("paquet/__init__.feron", "version = 3"),
            ("paquet/sous.feron", "v = \"sous\""),
        ],
        "A! 6 vrai\n3 <module outils>\nsous",
    );
}

#[test]
fn import_circulaire() {
    // Le module b voit le module a tel qu'il est au moment de l'import.
    verifier_projet(
        "circulaire",
        &[
            ("principal.feron", "importer a\nafficher(a.x, a.b.lire())"),
            ("a.feron", "importer b\nx = 1"),
            ("b.feron", "importer a\nfonction lire():\n    retourner a.x"),
        ],
        "1 1",
    );
    let (_, rendu) = projet_en_erreur(
        "circulaire_trop_tot",
        &[
            ("principal.feron", "importer a"),
            ("a.feron", "depuis b importer y\nx = 1"),
            ("b.feron", "depuis a importer x\ny = 1"),
        ],
        Genre::Import,
    );
    assert!(rendu.contains("« x »"), "{rendu}");
    assert!(rendu.contains("b.feron, ligne 1"), "{rendu}");
}

#[test]
fn erreur_dans_un_module() {
    // L'extrait montré est celui du module, pas celui du programme.
    let casse = ("casse.feron", "v = 1\nfonction diviser(n):\n    retourner n / 0\nfonction appliquer(f):\n    retourner f(3)\n");
    let (_, rendu) = projet_en_erreur(
        "erreur_fonction",
        &[
            ("principal.feron", "importer casse\n\ncasse.diviser(2)"),
            casse,
        ],
        Genre::Calcul,
    );
    assert!(rendu.contains("casse.feron, ligne 3"), "{rendu}");
    assert!(rendu.contains("retourner n / 0"), "{rendu}");
    assert!(
        rendu.contains("dans diviser(), appelée à la ligne 3"),
        "{rendu}"
    );

    // Une fonction du programme, appelée par le module, garde son texte.
    let (_, rendu) = projet_en_erreur(
        "erreur_rappel",
        &[
            (
                "principal.feron",
                "importer casse\nfonction ici(n):\n    retourner n + \"a\"\ncasse.appliquer(ici)",
            ),
            casse,
        ],
        Genre::Type,
    );
    assert!(rendu.contains("principal.feron, ligne 3"), "{rendu}");

    let (_, rendu) = projet_en_erreur(
        "erreur_syntaxe",
        &[
            ("principal.feron", "importer faute"),
            ("faute.feron", "x = 1\nx = 2 +\n"),
        ],
        Genre::Syntaxe,
    );
    assert!(rendu.contains("faute.feron, ligne 2"), "{rendu}");
    assert!(rendu.contains("x = 2 +"), "{rendu}");
}

#[test]
fn module_qui_echoue_est_relu() {
    let (sortie, _) = projet_en_erreur(
        "relu",
        &[
            (
                "principal.feron",
                "essayer:\n    importer m\nsauf ErreurCalcul:\n    afficher(\"raté\")\nimporter m",
            ),
            ("m.feron", "afficher(\"lu\")\n1 / 0"),
        ],
        Genre::Calcul,
    );
    assert_eq!(sortie, "lu\nraté\nlu\n");
}

#[test]
fn module_ou_nom_introuvable() {
    let m = ("m.feron", "solde = 1");
    let (_, rendu) = projet_en_erreur(
        "introuvable",
        &[("principal.feron", "importer m, absent"), m],
        Genre::Import,
    );
    assert!(
        rendu.contains("le module « absent » est introuvable"),
        "{rendu}"
    );
    assert!(rendu.contains("absent.feron"), "{rendu}");
    for (nom, source, genre) in [
        ("nom_depuis", "depuis m importer solda", Genre::Import),
        ("nom_attribut", "importer m\nm.solda", Genre::Attribut),
    ] {
        let (_, rendu) = projet_en_erreur(nom, &[("principal.feron", source), m], genre);
        assert!(
            rendu.contains("le module m ne contient pas « solda »"),
            "{rendu}"
        );
        assert!(rendu.contains("« solde »"), "{rendu}");
    }
}

// ---------------------------------------------------------------- Quitter

#[test]
fn quitter() {
    for (source, code, affiche) in [
        ("quitter()\nafficher(1)", 0, ""),
        ("afficher(1)\nquitter(3)", 3, "1\n"),
        ("quitter(\"au revoir\")", 1, "au revoir\n"),
        // « sauf » ne retient pas quitter(), mais finalement s'exécute.
        ("essayer:\n    quitter(4)\nsauf:\n    afficher(\"non\")\nfinalement:\n    afficher(\"fin\")", 4, "fin\n"),
        ("fonction f():\n    quitter(5)\n[f() pour i dans [1, 2]]", 5, ""),
    ] {
        let (sortie, resultat) = executer(source);
        let e = resultat.expect_err(source);
        assert_eq!(e.code_de_sortie(), Some(code), "{source}");
        assert_eq!(sortie, affiche, "{source}");
    }
    let (_, resultat) = projet(
        "quitter",
        &[
            ("principal.feron", "importer m\nafficher(1)"),
            ("m.feron", "quitter(6)"),
        ],
    );
    assert_eq!(resultat.unwrap_err().code_de_sortie(), Some(6));
}

// ---------------------------------------------------------- Bogues connus
//
// Chaque test décrit le comportement attendu. Une fois le bogue corrigé,
// retirez sa ligne #[ignore].

#[test]
fn bogue_sous_module_nomme_comme_une_fonction() {
    verifier_projet(
        "bogue_sous_module",
        &[
            (
                "principal.feron",
                "depuis outils importer texte\nafficher(texte.v)",
            ),
            ("outils/texte.feron", "v = 1"),
        ],
        "1",
    );
}

#[test]
fn bogue_parent_dans_une_classe_interieure() {
    verifier(
        "classe C:\n    fonction __créer__(soi):\n        soi.x = 1\nclasse A:\n    classe B(C):\n        fonction __créer__(soi):\n            parent().__créer__()\nafficher(A.B().x)",
        "1",
    );
}

#[test]
fn bogue_parent_dans_une_methode_de_classe() {
    verifier(
        "classe A:\n    @de_classe\n    fonction nom(cls):\n        retourner \"A\"\nclasse B(A):\n    @de_classe\n    fonction nom(cls):\n        retourner \"B\" + parent().nom()\nafficher(B.nom())",
        "BA",
    );
}

#[test]
fn bogue_classe_nommee_comme_une_erreur_fournie() {
    verifier(
        "classe ErreurFichier(Erreur):\n    rien\nessayer:\n    échouer(\"simple\")\nsauf ErreurFichier:\n    afficher(\"à tort\")\nsauf Erreur:\n    afficher(\"bien\")",
        "bien",
    );
}

#[test]
fn bogue_division_entiere_de_decimaux() {
    valeurs(&[("1 // 0.1", "9.0"), ("7 // 0.1", "69.0")]);
}

#[test]
fn bogue_milliers_et_exposant() {
    valeurs(&[
        ("f\"{1e20:,}\"", "\"1e20\""),
        ("f\"{'ab':05}\"", "\"ab000\""),
    ]);
}

/// Sans limite de tours, ces programmes épuisent la pile de l'exécutable.
#[test]
fn bogue_objets_qui_se_renvoient() {
    for source in [
        "classe A:\n    fonction __parcourir__(soi):\n        retourner A()\npour x dans A():\n    rien",
        "classe A:\n    fonction __booléen__(soi):\n        retourner soi\nsi A():\n    rien",
    ] {
        let contexte = Contexte {
            tours_max: 1_000,
            ..Contexte::nouveau(std::io::sink())
        };
        let e = Session::nouvelle(contexte).executer(source).unwrap_err();
        assert!(matches!(e.genre, Genre::Type | Genre::Limite), "{source} : {}", e.message);
    }
}

// ---------------------------------------------------------------- Messages

#[test]
fn messages_des_methodes_et_de_avec() {
    let classe = "classe A:\n    fonction __créer__(soi, x):\n        rien\n    fonction f(soi):\n        rien\n    fonction g(soi, a, b=1):\n        rien\n";
    for (source, attendu) in [
        (
            format!("{classe}A(1, 2)"),
            "__créer__() attend 1 valeur, 2 reçues",
        ),
        (
            format!("{classe}A()"),
            "__créer__() attend 1 valeur, aucune reçue",
        ),
        (
            format!("{classe}A(1).f(3)"),
            "f() n'attend aucune valeur, 1 reçue",
        ),
        (
            format!("{classe}A(1).g(1, 2, 3)"),
            "g() attend de 1 à 2 valeurs, 3 reçues",
        ),
        (
            "classe R:\n    fonction __entrer__(soi):\n        rien\navec R() comme r:\n    rien"
                .to_string(),
            "« avec » ne s'emploie pas avec",
        ),
        (
            "fonction f(a, *,):\n    rien".to_string(),
            "un paramètre est attendu après « * »",
        ),
    ] {
        let (_, resultat) = executer(&source);
        let message = resultat.expect_err(&source).message.clone();
        assert!(message.contains(attendu), "{source}\n{message}");
    }
}

#[test]
fn avec_accepte_les_parentheses() {
    let r = "classe R:\n    fonction __entrer__(soi):\n        retourner 7\n    fonction __sortir__(soi, a, b, c):\n        afficher(\"fermée\")\n";
    let (sortie, resultat) = executer(&format!("{r}avec (R()) comme x:\n    afficher(x)"));
    assert!(resultat.is_ok());
    assert_eq!(sortie, "7\nfermée\n");
    let (sortie, resultat) =
        executer("fonction avec(x):\n    retourner x[0]\nafficher(avec([5]))\navec({1: 2, 0: 3})");
    assert!(resultat.is_ok());
    assert_eq!(sortie, "5\n");
}

#[test]
fn methodes_enchainees_liberees_sans_recursion() {
    let source = "classe A:\n    fonction f(soi):\n        rien\nm = rien\npour i dans intervalle(300000):\n    a = A()\n    a.x = m\n    m = a.f\nm = rien\na = rien\nafficher(\"fini\")";
    let (sortie, resultat) = executer(source);
    assert!(resultat.is_ok());
    assert_eq!(sortie, "fini\n");
}
