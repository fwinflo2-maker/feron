//! La forme intermédiaire ne doit rien changer à un programme. Chaque essai
//! exécute deux fois le même : normalement, puis avec le suivi de `pourquoi`,
//! qui passe tout par l'arbre. Les affichages, les erreurs, leur endroit et le
//! nombre de tours comptés doivent être les mêmes.
//!
//! Le tirage part d'une graine fixe, affichée en cas d'échec :
//! `FERON_GRAINE=12 FERON_ESSAIS=100000 cargo test --test machine`.

use feron::monde::Memoire;
use feron::{Contexte, Session};
use std::fmt::Write;
use std::path::Path;
use std::time::{Duration, Instant};

fn issue(source: &str, arbre: bool, tours_max: u64) -> String {
    let memoire = Memoire::default();
    let contexte = Contexte {
        isole: true,
        tours_max,
        graine: Some(1),
        ..Contexte::nouveau(memoire.clone())
    };
    let mut session = Session::nouvelle(contexte);
    // L'arbre refait chaque formule : pour consommer le même budget, la machine
    // aussi. La mémoire des formules a ses essais dans piliers.rs.
    session.refaire_les_formules();
    if arbre {
        session.observer();
    }
    let fin = match session.executer(source) {
        Ok(None) => String::new(),
        Ok(Some(v)) => format!("= {}", v.representation()),
        Err(e) => e.afficher(source, "essai"),
    };
    format!("{}{fin}", String::from_utf8_lossy(&memoire.octets()))
}

/// Exécute les deux et rend leur différence, s'il y en a une.
fn difference(source: &str, tours_max: u64) -> Option<String> {
    let (machine, arbre) = (
        issue(source, false, tours_max),
        issue(source, true, tours_max),
    );
    (machine != arbre).then(|| {
        format!("{source}\n--- machine, {tours_max} tours\n{machine}\n--- arbre\n{arbre}\n--- fin")
    })
}

fn au_large(travail: impl FnOnce() + Send + 'static) {
    let fil = std::thread::Builder::new().stack_size(feron::PILE);
    let fait = fil.spawn(travail).unwrap().join();
    assert!(fait.is_ok(), "voir ci-dessus");
}

#[test]
fn les_programmes_connus() {
    au_large(|| {
        let racine = Path::new(env!("CARGO_MANIFEST_DIR"));
        let mut programmes = Vec::new();
        for entree in std::fs::read_dir(racine.join("exemples")).unwrap() {
            let chemin = entree.unwrap().path();
            if chemin.extension().is_some_and(|e| e == "fe") {
                programmes.push(std::fs::read_to_string(chemin).unwrap());
            }
        }
        let regles = include_str!("conformite.txt").replace("\r\n", "\n");
        for bloc in regles.split("\n§ ").skip(1) {
            let programme = bloc.split_once('\n').unwrap().1;
            let fin = ["\n-- ", "\n!! ", "\n>> "]
                .iter()
                .filter_map(|s| programme.find(s))
                .min();
            programmes.push(format!("{}\n", &programme[..fin.unwrap_or(0)]));
        }
        assert!(programmes.len() > 150);
        for programme in &programmes {
            // Un programme qui demande « pourquoi » passe déjà par l'arbre.
            if programme.contains("pourquoi") {
                continue;
            }
            for tours in [u64::MAX, 40, 7] {
                if let Some(texte) = difference(programme, tours) {
                    panic!("{texte}");
                }
            }
        }
    });
}

/// Ce que l'entrée dans une fonction et le retour ont de particulier.
const APPELS: [&str; 8] = [
    // Sans fin : la même limite, le même message, la même trace.
    "fonction f(n):\n    retourner f(n + 1) + 1\nf(0)\n",
    // Une variable sans valeur ne montre pas celle d'un appel précédent.
    "fonction pose(a):\n    b = a\n    c = b\n    retourner c\n\
     fonction lit(a):\n    si a:\n        b = 1\n    retourner b\n\
     afficher(pose(7), lit(vrai), pose(8))\nafficher(lit(faux))\n",
    // Une erreur traverse des fonctions, une méthode et une boucle, puis le
    // programme continue avec les bonnes variables.
    "classe C:\n    fonction __créer__(soi, n):\n        soi.n = n\n    fonction agir(soi, x):\n\
     \x20       pour i dans [3, 2, 1, 0]:\n            soi.n = casser(x, i)\n        retourner soi.n\n\
     fonction casser(x, i):\n    retourner x // i\n\
     fonction garder(c, x):\n    y = x * 2\n    essayer:\n        c.agir(x)\n    sauf comme e:\n\
     \x20       afficher(type(e), e)\n    retourner (x, y, c.n)\n\
     c = C(5)\nafficher([garder(c, k) pour k dans [10, 20]])\nc.agir(30)\n",
    // Des objets créés puis oubliés à chaque appel.
    "classe Fin:\n    fonction __créer__(soi, nom):\n        soi.nom = nom\n\
     fonction creer(n):\n    objet = Fin(n)\n    liste = [objet, objet]\n    retourner longueur(liste)\n\
     afficher([creer(i) pour i dans intervalle(3)])\n",
    // La boucle qu'on quitte par `retourner` ne gêne pas celle de l'appelant.
    "fonction premier(l, n):\n    pour x dans l:\n        pour y dans l:\n            si x * y > n:\n\
     \x20               retourner (x, y)\n\
     pour n dans intervalle(6):\n    pour m dans [1, 2]:\n        afficher(n, m, premier([1, 2, 3], n))\n",
    // Valeurs de départ et noms, dans tous les ordres, avec des textes.
    "fonction f(a, b=\"b\", c=3, d=[]):\n    d.ajouter(a)\n    retourner (a, b, c, d)\n\
     afficher(f(1), f(1, 2), f(1, c=\"x\"), f(1, d=[0], b=2), f(d=[], c=7, b=8, a=9))\n\
     afficher(f(\"un\" + \"deux\", c=f(2)), f(1))\nfonction g(x, y=1):\n    retourner x / y\n\
     essayer:\n    g(1, y=0)\nsauf comme e:\n    afficher(e)\nafficher(g(y=4, x=2))\ng(y=0, x=2)\n",
    // Chaque erreur d'appel, et ce qui n'est pas une fonction ordinaire.
    "fonction f(a, b=2, *r, c=3, **o):\n    retourner (a, b, r, c, o)\nfonction s(a, b):\n    retourner a - b\n\
     classe P:\n    fonction __créer__(soi, x, y=5):\n        soi.v = (x, y)\n\
     afficher(f(1), f(1, c=4, z=9), f(1, 2, 3, 4), s(b=1, a=3), P(1).v, P(y=1, x=2).v)\n\
     afficher(trier([3, 1, 2], clé=fonction(x): -x), maximum([], défaut=4))\n\
     pour e dans [fonction(): s(1, b=2, c=3), fonction(): s(1, a=2), fonction(): s(b=2), fonction(): (3)(a=1)]:\n\
     \x20   essayer:\n        e()\n    sauf comme x:\n        afficher(type(x), x)\ns(1, d=2)\n",
    "fonction h(a, b=2):\n    retourner a\nh()\n",
];

/// `essayer`, les textes `f"..."`, les dictionnaires et les affectations
/// multiples ont chacun leur chemin dans la machine.
const FORMES: [&str; 9] = [
    // Toutes les façons de quitter un bloc, dans des boucles et des fonctions.
    r#"
fonction agir(n, façon):
    vus = []
    pour i dans intervalle(n):
        essayer:
            pour j dans [2, 1, 0]:
                essayer:
                    si j == façon:
                        continuer
                    si i == façon:
                        arrêter
                    si i + j == 9:
                        retourner (i, j, vus)
                    vus.ajouter(6 // j)
                sauf ErreurType:
                    vus.ajouter("type")
            vus.ajouter(i)
        sauf ErreurCalcul comme e:
            si i > 3:
                retourner f"{e} après {longueur(vus)}"
            si i == 2:
                arrêter
            continuer
    retourner vus
pour façon dans intervalle(-1, 6):
    afficher(façon, agir(façon + 2, façon), agir(12, façon))
"#,
    // Une erreur dans un `sauf`, et une qui traverse plusieurs fonctions.
    r#"
fonction fond(n):
    si n == 0:
        retourner [1][5]
    essayer:
        retourner fond(n - 1) + 1
    sauf ErreurValeur:
        afficher("jamais")
fonction reprise(n):
    essayer:
        essayer:
            fond(n)
        sauf ErreurAccès comme e:
            afficher("premier", e)
            1 // 0
    sauf comme e:
        afficher("second", type(e), e)
        retourner n * 2
    retourner "non"
afficher([reprise(n) pour n dans intervalle(4)])
fond(3)
"#,
    // Un texte interrompu par une erreur ne laisse rien au suivant.
    r#"
fonction dire(x, y):
    essayer:
        retourner f"début {x} milieu {x // y} fin {x:>5}"
    sauf comme e:
        retourner f"raté : {e} [{f'{x}/{y}'}]"
pour y dans [2, 0, 1.5, "a", rien]:
    afficher(f"<{dire(7, y)}> {y}", f"{dire(y, 2)}{{}}")
afficher(f"{1.0} {0.1 + 0.2:.2f} {vrai} {[1, 'é']} {'été':>6}|{12:05}|{-9223372036854775807 - 1}")
afficher(f"{12:zz}")
"#,
    // Un objet qui s'affiche avec son propre texte `f"..."`.
    r#"
classe Prix:
    fonction __créer__(soi, n):
        soi.n = n
    fonction __texte__(soi):
        retourner f"{soi.n} F" si soi.n > 0 sinon f"{1 // soi.n}"
fonction montrer(p):
    essayer:
        retourner f"[{p}|{texte(p)}|{p.n:>4}]"
    sauf comme e:
        retourner f"({e})"
afficher(montrer(Prix(5)), montrer(Prix(0)), f"a{Prix(3)}b")
"#,
    // Les clés égales, les clés absentes et ce que valent les fiches.
    r#"
fonction fiche(a, b):
    d = {"nom": a, "âge": b, 3: [a]}
    d["âge"] += 1
    d[3] += [b]
    d[3.0] = d[3] + [a]
    d[vrai] = "un"
    d[1.0] = d[1] + "!"
    d["neuf"] = {"dedans": d["nom"]}
    d["neuf"]["dedans"] = longueur(d)
    retourner d
afficher(fiche(1, 2), fiche("x", 0.5))
pour k dans ["nom", 3, 3.0, 1, vrai, "rien", 9, 2.5, (1, 2)]:
    d = fiche(7, 8)
    essayer:
        afficher(k, k dans d, d.obtenir(k), d.obtenir(k, "-"), d[k])
    sauf comme e:
        afficher(type(e), e)
essayer:
    fiche(1, "z")
sauf comme e:
    afficher(e)
g = {"a": 1, "a": 2, "b": {}}
afficher(g, {1: "x", 1.0: "y"}, {})
g["b"][[1]] = 2
"#,
    // Un grand dictionnaire, avec des retraits.
    r#"
d = {}
pour i dans intervalle(3000):
    c = f"clé {i % 700}"
    si c dans d:
        d[c] += i
    sinon:
        d[c] = i
    si i % 5 == 0:
        d[i] = c
    si i % 11 == 0:
        d.retirer(c)
afficher(longueur(d), somme([d.obtenir(f"clé {i}", 0) pour i dans intervalle(800)]))
afficher(longueur([c pour c dans d si type(c) == "entier"]))
"#,
    // Des affectations multiples, justes ou non.
    r#"
fonction prendre(v):
    a = b = 0
    essayer:
        a, b = v
        a, b = b, a
        l = [a, b]
        l, a = l
        retourner (a, b, l)
    sauf comme e:
        retourner (a, b, texte(e))
m = [[1, 2], [3, 4]]
pour v dans [(1, 2), [3, 4], "ab", [1], (1, 2, 3), 5, {"x": 1}, intervalle(2), m]:
    afficher(prendre(v))
pour x, y dans m:
    afficher(x, y)
x, y, z = "1;2;3".séparer(";")
toujours t = x + y
afficher(x, y, z, m, t)
x, t = 4, 5
"#,
    // Les fonctions natives d'une seule valeur.
    r#"
pour v dans ["12", " -7 ", "9223372036854775808", "1.5", "x", 3, 2.75, -2.75, 1e30, vrai, rien, [1], {}]:
    pour f dans [entier, décimal, texte, longueur]:
        essayer:
            afficher(f(v))
        sauf comme e:
            afficher(type(e), e)
"#,
    // Les tris : clés simples, mêlées, égales, déjà rangées.
    r#"
l = [5, 3, 9, 3, -1, 7]
t = ["été", "a", "Zoé", "", "a"]
afficher(trier(l), trier(l, inverse=vrai), trier(t), trier(t, inverse=vrai))
afficher(trier([2.5, -0.0, 0.0, 1e9]), trier([1, 2.5, 0]), trier([vrai, 0, 2]))
p = [("b", 1), ("a", 2), ("b", 0), ("a", 1)]
afficher(trier(p), trier(p, clé=fonction(x): x[0]), trier(p, clé=fonction(x): x[0], inverse=vrai))
l.trier()
afficher(l)
afficher(trier([1, "a"]))
"#,
];

#[test]
fn les_formes() {
    au_large(|| {
        for programme in FORMES {
            for tours in [u64::MAX, 60, 9] {
                if let Some(texte) = difference(programme, tours) {
                    panic!("{texte}");
                }
            }
        }
    });
}

#[test]
fn les_appels() {
    au_large(|| {
        for programme in APPELS {
            for tours in [u64::MAX, 60, 9] {
                if let Some(texte) = difference(programme, tours) {
                    panic!("{texte}");
                }
            }
        }
    });
}

/// Des méthodes de valeurs ordinaires : celles que la machine fait sur place,
/// leurs erreurs, et tout ce qu'elle doit laisser à la forme générale.
const METHODES: [&str; 11] = [
    // La même ligne lit des objets rangés autrement, héritiers ou redéfinis.
    r#"
classe Base:
    fonction nom(soi):
        retourner "base"
classe A(Base):
    fonction __créer__(soi):
        soi.x = 1
        soi.y = 2
classe B(Base):
    fonction __créer__(soi):
        soi.z = 0
        soi.y = 3
        soi.x = 4
    fonction nom(soi):
        retourner "b"
fonction lire(o):
    o.y += 10
    retourner f"{o.x}{o.y}{o.nom()}"
objets = [A(), B(), A(), B()]
objets[2].nom = fonction(): "propre"
afficher("places", [lire(o) pour o dans objets * 2])
supprimer objets[1].x
lire(objets[0])
lire(objets[1])
"#,
    // Des fonctions qui ne font qu'en fabriquer d'autres.
    r#"
fonction ajouter(n):
    retourner fonction(x): x + n
fonction composer(f, g):
    retourner fonction(x): g(f(x))
fonction double(a, b=ajouter(1)):
    retourner fonction(): b(a)
total = 0
pour n dans intervalle(20):
    f = composer(ajouter(n), ajouter(1))
    total += f(n) + f(1) + double(n)() + double(n, f)()
afficher("fabriques", total)
g = ajouter("a")
essayer:
    g(1)
sauf ErreurType comme e:
    afficher(e)
composer(ajouter(1), 3)(2)
"#,
    // Deux lectures à la suite, dans des listes et ailleurs.
    r#"
m = [[1, 2.5], (3, "q"), {0: "zéro", 1: [9]}, "été", [[7], [8]]]
g = 1
fonction lire(m, i, k):
    x = m[i][k]
    retourner (x, m[i][g], m[0][k])
pour i dans intervalle(5):
    pour k dans [0, 1]:
        afficher(i, k, m[i][k], lire(m, i, k))
afficher(lire(m, -1, -1), lire(m, 4, 0)[0][0])
pour i, k dans [(0, 2), (9, 0), (0, 1.0), ("a", 0)]:
    essayer:
        afficher(lire(m, i, k))
    sauf comme e:
        afficher(type(e), e)
t = "a"
n = 0
pour k dans [0, 1, 0]:
    t += m[1][1]
    n += m[0][k]
afficher("fin", t, n)
lire([[1]], 0, 5)
"#,
    // `énumérer` et `associer` dans une boucle, avec ou sans répartition.
    r#"
l = [5, "b", [7]]
d = {"x": 1, "y": 2}
pour rang, v dans énumérer(l):
    afficher(rang, v)
    si rang == 0:
        l.ajouter(rang)
pour p dans énumérer(l):
    afficher(p)
pour a, b, c dans associer(l, (1, 2, 3), d):
    si a == "b":
        continuer
    afficher(a, b, c)
pour a, (b, c) dans associer(l, [(1, 2), (3, 4)]):
    afficher(a, b, c)
pour a, b, c, e, f dans associer(l, l, l, l, l):
    afficher(a, b, c, e, f)
pour a, b dans associer(l, "éà"):
    afficher(a, b)
pour a, b dans énumérer([], 3):
    afficher(a)
pour a, b dans énumérer("été", 3):
    afficher(a, b)
fonction première(l, v):
    pour i, x dans énumérer(l):
        pour j, y dans associer(l, l):
            si x == v et j == v:
                retourner (i, j, y)
    retourner "aucune"
afficher(première(l, "b"), première(l, 99))
essayer:
    pour a, b, c dans associer(l, l):
        afficher(a)
sauf comme e:
    afficher(e)
pour a, b dans énumérer(5):
    afficher(a)
"#,
    r#"
fonction énumérer(l):
    retourner [(x, x) pour x dans l]
pour a, b dans énumérer([1, 2]):
    afficher("ma boucle", a, b)
g = 9223372036854775807
afficher(somme([1, 2, 3]), somme([]), somme([g, 1]), somme([1, 2.5]), somme((1, 2)))
afficher(trier([3, 1, 2]), liste((1, 2)), tuple([1, "a"]))
somme([1, "a"])
"#,
    r#"
l = []
pour n dans intervalle(5):
    l.ajouter(n)
    l.ajouter([n])
l.ajouter(l)
afficher(l, longueur(l))
fonction vider(l):
    somme_ = 0
    tant que vrai:
        x = l.retirer()
        afficher(x)
        somme_ += 1
essayer:
    vider([1, "a", [2]])
sauf comme e:
    afficher(type(e), e)
m = [1, 2, 3]
afficher(m.retirer(0), m.retirer(-1), m)
m.retirer(7)
"#,
    r#"
d = {"a": 1, 2: "deux", 1.5: [3], (1, 2): vrai}
fonction lire(d, clé):
    retourner (d.obtenir(clé), d.obtenir(clé, "absente"), d.obtenir(clé, [clé]))
pour clé dans ["a", "b", 2, 2.0, 1.5, (1, 2), vrai, rien]:
    afficher(clé, lire(d, clé))
d["r"] = rien
afficher(d.obtenir("r", 5))
d.obtenir([1])
"#,
    r#"
t = "Élan;été;;ßtraße; fin "
fonction tout(t):
    retourner [t.majuscules(), t.minuscules(), t.nettoyer(), t.séparer(";"), t.séparer(), t.séparer(";;"),
        t.remplacer("é", "e"), t.position("fin"), t.position("zut"), t.compter(";"),
        t.commence_par("É"), t.finit_par(" "), t.commence_par("")]
pour v dans tout(t) + tout(""):
    afficher(v)
afficher("-".joindre(["a", "b"]), "-".joindre(t.séparer(";")))
"#,
    // Chaque erreur, avec le même texte et au même endroit.
    r#"
fonction essais(t, l, d):
    afficher("début")
    essayer:
        t.séparer("")
    sauf comme e:
        afficher(e)
    essayer:
        t.séparer(3)
    sauf comme e:
        afficher(e)
    essayer:
        t.remplacer("a")
    sauf comme e:
        afficher(e)
    essayer:
        t.majuscules("a", "b")
    sauf comme e:
        afficher(e)
    essayer:
        l.ajouter()
    sauf comme e:
        afficher(e)
    essayer:
        l.ajouter(1, 2)
    sauf comme e:
        afficher(e)
    essayer:
        d.obtenir()
    sauf comme e:
        afficher(e)
    essayer:
        d.obtenir(1, 2, 3)
    sauf comme e:
        afficher(e)
    essayer:
        t.ajouter("x")
    sauf comme e:
        afficher(e)
    afficher(t, l, d)
essais("abc", [1], {1: 2})
"abc".trier()
"#,
    // « tout ou rien » défait ce que les méthodes ont changé.
    r#"
classe Boîte:
    fonction __créer__(soi, v):
        soi.v = v
b = Boîte([1])
l = [1, 2, 3]
pour n dans [0, 1, 2]:
    tout ou rien:
        l.ajouter(n)
        l.retirer()
        l.retirer()
        b.v = [n]
        b.neuf = n
        b.v.ajouter(n)
        afficher(10 // n)
    sauf comme e:
        afficher("annulé", e, l, b.v)
afficher(l, b.v, b.neuf)
"#,
    // Des attributs de plus en plus nombreux, des cercles, une propriété.
    r#"
classe Noeud:
    fonction __créer__(soi, nom, suivant=rien):
        soi.nom = nom
        soi.suivant = suivant
    @propriété
    fonction double(soi):
        retourner soi.nom * 2
fonction chaîne(n):
    a = Noeud("a")
    b = Noeud("b", a)
    a.suivant = b
    si n % 2:
        a.extra = (n, b)
        a.encore = fonction(x): x + n
    a.nom = a.nom + "!"
    retourner a
pour n dans intervalle(5):
    c = chaîne(n)
    afficher(c.nom, c.suivant.suivant.nom, c.double)
    si n % 2:
        afficher(c.extra[0], c.encore(1))
c.double = 3
"#,
];

#[test]
fn les_methodes() {
    au_large(|| {
        for programme in METHODES {
            for tours in [u64::MAX, 40, 7] {
                if let Some(texte) = difference(programme, tours) {
                    panic!("{texte}");
                }
            }
        }
    });
}

/// Les programmes ci-dessus doivent aller au bout de ce qu'ils annoncent : une
/// faute de frappe rendrait la comparaison vide de sens.
#[test]
fn les_methodes_font_ce_qu_elles_annoncent() {
    au_large(|| {
        for (programme, attendu) in METHODES.iter().zip([
            "112base",
            "fabriques",
            "fin aqqq",
            "aucune",
            "ma boucle",
            "[3]",
            "absente",
            "STRASSE",
            "début",
            "annulé",
            "a!a!",
        ]) {
            let texte = issue(programme, false, u64::MAX);
            assert!(texte.contains(attendu), "{texte}");
        }
    });
}

/// Des fonctions qui ne font que des calculs, et tout ce qui peut les arrêter.
const CALCULS: [&str; 13] = [
    "fonction fib(n):\n    si n < 2:\n        retourner n\n    retourner fib(n - 1) + fib(n - 2)\n\
     afficher(fib(9))\nafficher(fib(2.5), fib(vrai))\nafficher(fib(7))\nafficher(fib(\"a\"))\n",
    // Le résultat dépasse 64 bits au milieu des appels.
    "fonction puis(a, n):\n    si n == 0:\n        retourner 1\n    retourner puis(a, n - 1) * a\n\
     afficher(puis(2, 10), puis(3, 45), puis(-7, 3))\nafficher(-puis(2, 63), puis(2, 62))\n",
    "fonction limite(a, b):\n    c = a + b\n    d = a - b\n    retourner c - d\n\
     g = 9223372036854775807\nafficher(limite(1, 2))\nafficher(limite(g, 1))\nafficher(limite(-g - 1, 1))\n",
    // Divisions : restes négatifs, zéro, décimaux, infinis.
    "fonction d(a, b):\n    retourner (a // b) * 100 + a % b\n\
     afficher(d(17, 5), d(-17, 5), d(17, -5), d(-17, -5))\nafficher(d(1, 0))\n",
    "fonction q(a, b):\n    x = a * 1.5\n    retourner x / b\n\
     afficher(q(3, 2), q(3, 0.5), q(0, -2), q(-0.0, 2))\nafficher(q(1e308, 1e-10))\nafficher(q(1, 0))\n",
    // Un grand entier n'a pas d'équivalent décimal exact.
    "fonction plus(a, b):\n    retourner a + b * 0.5\n\
     afficher(plus(9007199254740991, 1), plus(9007199254740993, 1), plus(9223372036854775807, 2))\n\
     fonction pareil(a, b):\n    si a < b:\n        retourner 1\n    retourner 0\n\
     afficher(pareil(1, 1.5), pareil(9007199254740993, 9007199254740992.0))\n",
    // Une fonction change, ou ne rend pas toujours le même type.
    "fonction g(n):\n    retourner n + 1\nfonction f(n):\n    retourner g(n) * 2\n\
     afficher(f(1))\nfonction g(n):\n    retourner n + 0.5\nafficher(f(1))\n\
     fonction h(n):\n    si n > 2:\n        retourner \"grand\"\n    retourner n\nafficher(h(1), h(3))\n\
     fonction k(n):\n    si n > 2:\n        retourner 1\nafficher(k(1), k(3))\n",
    // Valeurs de départ et noms ; puis la même fonction avec d'autres valeurs.
    "fonction p(a, b, c, d=2):\n    retourner a * 1000 + b * 100 + c * 10 + d\n\
     fonction q(n):\n    t = 0\n    pour i dans intervalle(n):\n\
     \x20       t += p(i, 3, 1) - p(1, c=i, b=4) + p(d=i, a=2, c=3, b=1) + p(i, 1, c=2, d=5)\n    retourner t\n\
     afficher(q(3), q(5))\nafficher(p(1, 2, d=0.5, c=3), p(1, 2, 3))\n\
     fonction p(a, c, b, d=7):\n    retourner a * 1000 + b * 100 + c * 10 + d\nafficher(q(3))\n\
     fonction p(a, b):\n    retourner a\nafficher(q(3))\n",
    // Les deux s'appellent l'une l'autre.
    "fonction pair(n):\n    si n == 0:\n        retourner vrai\n    retourner impair(n - 1)\n\
     fonction impair(n):\n    si n == 0:\n        retourner faux\n    retourner pair(n - 1)\n\
     afficher(pair(6), impair(6), non pair(3))\n",
    // Boucles, et un intervalle parcouru plusieurs fois.
    "fonction b(n, m, p):\n    t = 0\n    pour i dans intervalle(n, m, p):\n        si i == 4:\n            continuer\n\
     \x20       pour j dans intervalle(i, 9):\n            si j > 7:\n                arrêter\n            t += i * j\n\
     \x20       i = 100\n    retourner t\n\
     afficher(b(0, 7, 2), b(7, 0, -3), b(3, 3, 1), b(5, 1, 1))\nafficher(b(0, 5, 0))\n",
    "fonction r(n):\n    suite = intervalle(n)\n    t = 0\n    pour i dans suite:\n        pour j dans suite:\n            t += 1\n\
     \x20   retourner t\nafficher(r(4), r(0))\n\
     fonction w(n):\n    t = 0\n    tant que n > 0 et t < 50 ou n == 77:\n        n -= 1\n        t += n\n    retourner t\n\
     afficher(w(5), w(40), w(77))\n",
    // Une variable sans valeur, un texte transmis, une profondeur sans fin.
    "fonction v(n):\n    si n > 1:\n        x = 1\n    retourner x\nafficher(v(2))\n\
     fonction hanoi(n, a, b, c):\n    si n == 0:\n        retourner 0\n\
     \x20   retourner hanoi(n - 1, a, c, b) + 1 + hanoi(n - 1, c, b, a)\n\
     afficher(hanoi(4, \"A\", \"B\", \"C\"))\nafficher(v(0))\n",
    "taux = 3\nfonction t(n):\n    si n == 0:\n        retourner taux\n    retourner t(n - 1) + taux\n\
     afficher(t(3))\ntaux = 0.5\nafficher(t(3))\ntaux = \"a\"\nafficher(t(2))\ntaux = 1\nafficher(t(-1))\n",
];

#[test]
fn les_calculs() {
    au_large(|| {
        for programme in CALCULS {
            for tours in (1..130).chain([1_023, 1_024, 1_025, 2_049, u64::MAX]) {
                if let Some(texte) = difference(programme, tours) {
                    panic!("{texte}");
                }
            }
        }
    });
}

struct Hasard(u64);

impl Hasard {
    fn sous(&mut self, n: usize) -> usize {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 7;
        self.0 ^= self.0 << 17;
        (self.0 % n.max(1) as u64) as usize
    }

    fn choisir<'a>(&mut self, choix: &[&'a str]) -> &'a str {
        choix[self.sous(choix.len())]
    }
}

const NOMS: [&str; 7] = ["a", "b", "c", "l", "t", "g", "vide"];

/// Écrit des programmes qui s'analysent toujours, et qui échouent parfois.
struct Auteur {
    h: Hasard,
    page: String,
    boucles: usize,
    dans_fonction: bool,
    sage: bool,
}

impl Auteur {
    fn expression(&mut self, fond: usize) -> String {
        // La plupart des programmes calculent surtout sur des entiers : une
        // erreur trop tôt n'éprouverait rien.
        if self.sage && self.h.sous(25) > 0 {
            return self.entier(fond);
        }
        if fond == 0 {
            return match self.h.sous(8) {
                0..=3 => self.h.choisir(&NOMS).to_string(),
                4 | 5 => self.h.sous(6).to_string(),
                6 => self
                    .h
                    .choisir(&[
                        "9223372036854775807",
                        "2.5",
                        "0.0",
                        "1e308",
                        "9007199254740993",
                    ])
                    .to_string(),
                _ => self
                    .h
                    .choisir(&[
                        "vrai",
                        "faux",
                        "rien",
                        "\"été\"",
                        "\"\"",
                        "[]",
                        "p",
                        "double",
                    ])
                    .to_string(),
            };
        }
        let autre = |auteur: &mut Self| {
            let moins = auteur.h.sous(fond);
            auteur.expression(moins)
        };
        let (x, y, z) = (autre(self), autre(self), autre(self));
        match self.h.sous(27) {
            0..=5 => {
                let op = self
                    .h
                    .choisir(&["+", "-", "*", "%", "//", "/", "+", "-", "&", "<<"]);
                format!("({x} {op} {y})")
            }
            6..=8 => {
                let op = self.h.choisir(&["<", "<=", ">", ">=", "==", "!=", "dans"]);
                format!("({x} {op} {y})")
            }
            9 => format!("({x} < {y} <= {z})"),
            10 | 11 => format!("({x} {} {y})", self.h.choisir(&["et", "ou"])),
            12 => format!("({} {x})", self.h.choisir(&["non", "-"])),
            13 => format!("({x} si {y} sinon {z})"),
            14 => format!("l[{x}]"),
            15 => format!(
                "{}({x})",
                self.h
                    .choisir(&["double", "somme", "noter", "longueur", "compter", "fabrique"])
            ),
            16 => format!("melange({x}, {y})"),
            17 => format!(
                "p.{}({x})",
                self.h.choisir(&["avancer", "suivre", "absente"])
            ),
            18 => format!("p.{}", self.h.choisir(&["pas", "double", "manque"])),
            19 => format!("[k + {x} pour k dans {y} si k != {z}]"),
            20 => format!("[{x}, {y}]"),
            21 => format!("f\"{{{x}}} et {{{y}}}\""),
            22 => format!("f\"{{{x}:>4}}\""),
            23 => format!("{{\"a\": {x}, 2: {y}}}"),
            24 => format!("d[{x}]"),
            25 => format!("d.obtenir({x}, {y})"),
            _ => format!("(fonction(n): n + {x})({y})"),
        }
    }

    fn entier(&mut self, fond: usize) -> String {
        if fond == 0 {
            return match self.h.sous(3) {
                0 => self.h.sous(6).to_string(),
                _ => self.h.choisir(&["a", "b", "c", "g"]).to_string(),
            };
        }
        let (x, y) = (self.expression(fond - 1), self.expression(fond - 1));
        match self.h.sous(12) {
            0..=4 => format!("({x} {} {y})", self.h.choisir(&["+", "-", "+", "*"])),
            5 => format!("({x} {} 7)", self.h.choisir(&["%", "//"])),
            6 => format!("({x} si {y} < 3 sinon {y})"),
            7 => format!("l[{x} % 4]"),
            8 => format!(
                "{}({x})",
                self.h.choisir(&["double", "somme", "noter", "compter"])
            ),
            9 => format!("melange({x}, {y})"),
            10 => format!("p.{}({x})", self.h.choisir(&["avancer", "suivre"])),
            _ => format!("longueur([k + {x} pour k dans l si k != {y}])"),
        }
    }

    fn condition(&mut self) -> String {
        let (x, y) = (self.expression(1), self.expression(1));
        match self.h.sous(5) {
            0 => x,
            1 => format!("non {x} < {y}"),
            2 => format!("{x} < {y} et a != b ou non c == {y}"),
            3 => format!("a < 4 et ({x} == {y} ou b > 1)"),
            _ => format!("{x} <= {y}"),
        }
    }

    fn ligne(&mut self, marge: usize, texte: &str) {
        let _ = writeln!(self.page, "{:marge$}{texte}", "");
    }

    fn bloc(&mut self, marge: usize, fond: usize) {
        for _ in 0..=self.h.sous(3) {
            self.instruction(marge, fond);
        }
    }

    fn instruction(&mut self, marge: usize, fond: usize) {
        let folie = if self.sage { 5 } else { 8 };
        let cible = ["a", "b", "c", "a", "b", "t", "x", "l"][self.h.sous(folie)];
        let e = self.expression(2);
        let genre = self.h.sous(if fond == 0 { 10 } else { 20 });
        match genre {
            0..=2 => self.ligne(marge, &format!("{cible} = {e}")),
            3 | 4 => {
                let op = self.h.choisir(&["+", "-", "*", "//", "%"]);
                self.ligne(marge, &format!("{cible} {op}= {e}"));
            }
            5 => {
                let rang = self.expression(1);
                self.ligne(marge, &format!("l[{rang}] = {e}"));
            }
            6 => self.ligne(marge, &format!("afficher({cible}, {e})")),
            7 => {
                let autre = self.expression(1);
                let texte = match self.h.sous(11) {
                    0 => format!("a, b = {e}, {autre}"),
                    1 => format!("l.ajouter({e})"),
                    2 => format!("p.pas = {e}"),
                    3 => format!("l[0] += {e}"),
                    4 => format!("d[{autre}] = {e}"),
                    5 => format!("supprimer {}", self.h.choisir(&["l[0]", "d[\"a\"]", "t"])),
                    6 => format!("p.pas += {e}"),
                    7 => format!("compter({e})"),
                    8 => format!("d[{autre}] += {e}"),
                    9 => format!("a, b, c = {e}"),
                    _ => format!("toujours g = {e}"),
                };
                self.ligne(marge, &texte);
            }
            8 if self.boucles > 0 => {
                let mot = self.h.choisir(&["arrêter", "continuer"]);
                self.ligne(marge, mot);
            }
            9 if self.dans_fonction => self.ligne(marge, &format!("retourner {e}")),
            8 | 9 => self.ligne(marge, &e),
            10..=12 => {
                let condition = self.condition();
                self.ligne(marge, &format!("si {condition}:"));
                self.bloc(marge + 4, fond - 1);
                if self.h.sous(3) == 0 {
                    let condition = self.condition();
                    self.ligne(marge, &format!("sinon si {condition}:"));
                    self.bloc(marge + 4, fond - 1);
                }
                if self.h.sous(2) == 0 {
                    self.ligne(marge, "sinon:");
                    self.bloc(marge + 4, fond - 1);
                }
            }
            13 | 14 => {
                self.boucles += 1;
                if genre == 13 {
                    let condition = self.condition();
                    self.ligne(marge, &format!("tant que {condition}:"));
                } else {
                    let suite = match self.h.sous(4).max(usize::from(self.sage)) {
                        0 => e,
                        1 => format!("intervalle({e})"),
                        2 => "intervalle(5, 0, -2)".into(),
                        _ => "l".into(),
                    };
                    let cible = self.h.choisir(&["x", "a", "n", "x, y", "l[0]"]);
                    self.ligne(marge, &format!("pour {cible} dans {suite}:"));
                }
                self.bloc(marge + 4, fond - 1);
                self.boucles -= 1;
            }
            _ => {
                let debut = self.h.choisir(&["essayer:", "tout ou rien:"]);
                self.ligne(marge, debut);
                self.bloc(marge + 4, fond - 1);
                let sauf = self.h.choisir(&[
                    "sauf comme x:",
                    "sauf ErreurCalcul:",
                    "sauf ErreurType comme x:",
                ]);
                self.ligne(marge, sauf);
                self.bloc(marge + 4, fond - 1);
                if self.h.sous(3) == 0 {
                    self.ligne(marge, "finalement:");
                    self.ligne(marge + 4, "afficher(\"fin\", a)");
                }
            }
        }
    }

    fn programme(h: Hasard) -> (String, Hasard) {
        let mut h = h;
        let mut auteur = Self {
            sage: h.sous(5) > 0,
            h,
            page: DEBUT.to_string(),
            boucles: 0,
            dans_fonction: true,
        };
        for tete in ["somme(n)", "melange(a, n)"] {
            auteur.ligne(0, &format!("fonction {tete}:"));
            if tete == "somme(n)" {
                auteur.ligne(4, "a = n");
            }
            auteur.ligne(4, "b = 1\n    c = 0\n    x = 2\n    t = \"t\"");
            auteur.bloc(4, 3);
            auteur.ligne(4, "retourner a");
        }
        auteur.dans_fonction = false;
        for _ in 0..5 {
            auteur.ligne(0, "essayer:");
            auteur.bloc(4, 3);
            auteur.ligne(0, "sauf comme e:\n    afficher(type(e), e)");
        }
        auteur.ligne(0, "afficher(\"fini\", a, b, c, l, d, p.pas, compter(0))");
        (auteur.page, auteur.h)
    }
}

const DEBUT: &str = "\
classe Marcheur:
    fonction __créer__(soi, pas):
        soi.pas = pas
        soi.suivre = fonction(n): n - 1
    fonction avancer(soi, n):
        soi.pas = soi.pas + n
        retourner soi.pas
    @propriété
    fonction double(soi):
        retourner soi.pas * 2
a = 3
b = 1
c = 0
l = [1, 2, 3, 4]
t = \"abc\"
toujours g = a + b
p = Marcheur(1)
d = {\"a\": 1, 2: [3]}
fonction fabrique(depart, pas = 2):
    vus = [depart]
    fonction compter(n):
        vus.ajouter(n)
        retourner longueur(vus) * pas + depart
    retourner compter
compter = fabrique(3)
fonction double(n):
    retourner n * 2
fonction noter(n):
    l.ajouter(n)
    afficher(\"noté\", n)
    retourner n
";

#[test]
fn les_programmes_au_hasard() {
    let reglage = |nom: &str, defaut: u64| {
        let lu = std::env::var(nom).ok().and_then(|v| v.parse().ok());
        lu.unwrap_or(defaut)
    };
    let essais = reglage("FERON_ESSAIS", 6_000);
    let graine = reglage("FERON_GRAINE", 20_261_224);
    au_large(move || {
        let mut h = Hasard(graine.wrapping_mul(0x9E37_79B9_7F4A_7C15) | 1);
        // Une machine lente fait moins d'essais plutôt que d'attendre.
        let (debut, limite) = (Instant::now(), Duration::from_secs(30));
        let (mut faits, mut finis) = (0, 0);
        for rang in 0..essais {
            if essais <= 6_000 && debut.elapsed() > limite {
                break;
            }
            let (source, suite) = Auteur::programme(h);
            h = suite;
            let tours = [300, 900, 41][h.sous(3)];
            if let Some(texte) = difference(&source, tours) {
                panic!("essai {rang}, graine {graine} :\n{texte}");
            }
            faits += 1;
            let sortie = issue(&source, false, tours);
            finis += usize::from(sortie.lines().any(|l| l.starts_with("fini ")));
        }
        println!("{faits} programmes identiques, dont {finis} exécutés jusqu'au bout");
        assert!(faits > 100 && finis > faits / 5, "{faits} {finis}");
    });
}
