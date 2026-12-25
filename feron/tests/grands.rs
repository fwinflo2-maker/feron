//! Entiers de toute taille : le même calcul donne le même résultat avec ou
//! sans Python.

use feron::erreurs::Genre;

fn executer(source: &str) -> (String, Option<(Genre, String)>) {
    let source = source.to_string();
    let fil = std::thread::Builder::new().stack_size(feron::PILE);
    let travail = move || {
        let mut sortie = Vec::new();
        let erreur = feron::executer(&source, &mut sortie).err();
        let erreur = erreur.map(|e| (e.genre, e.message));
        (String::from_utf8(sortie).unwrap(), erreur)
    };
    fil.spawn(travail).unwrap().join().unwrap()
}

#[track_caller]
fn affiche(source: &str, attendu: &str) {
    let (sortie, erreur) = executer(source);
    assert_eq!(erreur, None, "{source}\n{sortie}");
    assert_eq!(sortie.trim_end(), attendu.trim(), "{source}");
}

#[track_caller]
fn echoue(source: &str, genre: Genre, extrait: &str) {
    let (sortie, erreur) = executer(source);
    let Some((obtenu, message)) = erreur else {
        panic!("aucune erreur : {source}\n{sortie}");
    };
    assert!(message.contains(extrait), "{source}\n{message}");
    assert_eq!(obtenu, genre, "{source}");
}

/// Python a calculé ces résultats : voir `outils/grands.py`.
#[test]
fn mille_calculs_comme_python() {
    let cas: Vec<(&str, &str)> = include_str!("grands.txt")
        .lines()
        .map(|l| l.split_once('\t').unwrap())
        .collect();
    assert!(cas.len() > 1000);
    for (source, attendu) in cas {
        let obtenu = feron::executer(source, &mut Vec::new());
        let obtenu = obtenu.unwrap_or_else(|e| panic!("{source} : {}", e.message));
        let obtenu = obtenu.unwrap().representation();
        // Python écrit `1e+20` là où Feron écrit `1e20` : c'est le même décimal.
        match (attendu.starts_with('"'), attendu.contains(['.', 'e'])) {
            (false, true) => assert_eq!(
                obtenu.parse::<f64>().unwrap().to_bits(),
                attendu.parse::<f64>().unwrap().to_bits(),
                "{source}"
            ),
            _ => assert_eq!(obtenu, attendu, "{source}"),
        }
    }
}

#[test]
fn un_entier_grandit_et_redevient_petit() {
    affiche(
        "x = 9223372036854775807\nx += 1\nafficher(x, type(x))\nx -= 1\nafficher(x, x == 9223372036854775807)",
        "9223372036854775808 entier\n9223372036854775807 vrai",
    );
    affiche(
        "fonction factorielle(n):\n    p = 1\n    pour i dans intervalle(1, n + 1):\n        p *= i\n    retourner p\n\
         afficher(factorielle(30))\nafficher(factorielle(30) // factorielle(29))",
        "265252859812191058636308480000000\n30",
    );
    affiche(
        "x = -9223372036854775808\nafficher(-x, absolu(x), x // -1, x * -1 - 1, -(-x))",
        "9223372036854775808 9223372036854775808 9223372036854775808 9223372036854775807 -9223372036854775808",
    );
    affiche(
        "afficher(1_000_000_000_000_000_000_000)",
        "1000000000000000000000",
    );
}

#[test]
fn les_fonctions_les_acceptent() {
    affiche(
        "t = entier(1e300)\nafficher(longueur(texte(t)), t == 1e300, absolu(-9223372036854775807 - 1))",
        "301 vrai 9223372036854775808",
    );
    affiche(
        "g = 2 ** 100\n\
         afficher(somme([g, 1, -g]), maximum(1, g, 2.5), minimum(-g, 0), trier([g, 3, -g, 1.5]))\n\
         afficher(entier(\" 123456789012345678901234567890 \") + 1, entier(\"-\" + texte(g)), entier(1e20), arrondir(1e20), arrondir(g))\n\
         afficher(décimal(g), g / 2 ** 99, booléen(g), g est entier si faux sinon est_un(g, entier))\n\
         afficher(entier(exact(\"99999999999999999999.5\")), exact(g), exact(g) == g, exact(1) + g)",
        "1 1267650600228229401496703205376 -1267650600228229401496703205376 [-1267650600228229401496703205376, 1.5, 3, 1267650600228229401496703205376]\n\
         123456789012345678901234567891 -1267650600228229401496703205376 100000000000000000000 100000000000000000000 1267650600228229401496703205376\n\
         1.2676506002282294e30 2.0 vrai vrai\n\
         99999999999999999999 1267650600228229401496703205376 vrai 1267650600228229401496703205377",
    );
    affiche(
        "depuis maths importer pgcd, plancher, plafond, racine\n\
         afficher(pgcd(2 ** 80, 6 ** 50), pgcd(-(2 ** 63), 0), plancher(1e20), plafond(-1e20), racine(10 ** 40))\n\
         afficher(plafond(exact(\"99999999999999999999.5\")))",
        "1125899906842624 9223372036854775808 100000000000000000000 -100000000000000000000 1e20\n100000000000000000000",
    );
    affiche(
        "afficher(énumérer([\"a\", \"b\"], 9223372036854775807))",
        "[(9223372036854775807, \"a\"), (9223372036854775808, \"b\")]",
    );
}

#[test]
fn les_comparaisons_sont_exactes() {
    affiche(
        "g = 10 ** 23\n\
         afficher(g == 1e23, g > 1e23, 2 ** 70 == 2.0 ** 70, 2 ** 70 + 1 > 2.0 ** 70, g < 1e300, -g > -1e300)\n\
         afficher(g == exact(\"100000000000000000000000.0\"), 10 ** 50 > exact(\"9\"), -(10 ** 50) < exact(\"9\"), g != \"a\", g == rien)",
        "faux vrai vrai vrai vrai vrai\nvrai vrai vrai vrai faux",
    );
}

/// Des nombres égaux sont la même clé, quel que soit leur type.
#[test]
fn ils_servent_de_cles() {
    affiche(
        "d = {2 ** 70: \"a\"}\nd[2.0 ** 70] = \"b\"\nd[exact(2 ** 70)] = \"c\"\nd[-(2 ** 70)] = \"d\"\n\
         afficher(d, d[2 ** 70], (2 ** 70, 1) dans {(2 ** 70, 1): 0}, 2 ** 70 + 1 dans d)",
        "{1180591620717411303424: \"c\", -1180591620717411303424: \"d\"} c vrai faux",
    );
    affiche(
        "d = {2 ** (64 + i): i pour i dans intervalle(50)}\nafficher(longueur(d), somme([d[2 ** (64 + i)] pour i dans intervalle(50)]))",
        "50 1225",
    );
}

#[test]
fn rangs_et_collections() {
    affiche(
        "g = 2 ** 70\nafficher([1, 2, 3][-g:g], \"abc\"[g:], [1, 2, 3][::g], [] * g, \"\" * g, \"a\" * -g, [1] * -g, g dans intervalle(5))",
        "[1, 2, 3] \"\" [1] [] \"\" \"\" [] faux".replace("\"\"", "").as_str(),
    );
    echoue(
        "[1, 2][2 ** 70]",
        Genre::Acces,
        "aucun élément au rang 1180591620717411303424",
    );
    echoue(
        "longueur(2 ** 70)",
        Genre::Type,
        "un texte ou une collection",
    );
    echoue("arrondir(1.5, 2 ** 70)", Genre::Valeur, "15 décimales");
    echoue(
        "[1].retirer(2 ** 70)",
        Genre::Acces,
        "au rang 1180591620717411303424",
    );
    echoue("[1] * 2 ** 70", Genre::Limite, "trop grande");
    echoue("\"a\" * 2 ** 70", Genre::Limite, "trop long");
    echoue("intervalle(2 ** 70)", Genre::Valeur, "64 bits");
    echoue(
        "importer hasard\nhasard.nombre(0, 2 ** 70)",
        Genre::Valeur,
        "64 bits",
    );
}

#[test]
fn les_limites_sont_dites() {
    for source in [
        "2 ** 1000001",
        "1 << 9223372036854775807",
        "7 ** 2 ** 70",
        "(2 ** 999999) * 4",
    ] {
        echoue(source, Genre::Calcul, "trop grand");
    }
    affiche("x = 2 ** 999999\nafficher(x - x, x > 0)", "0 vrai");
    echoue("2 ** 2000 + 0.5", Genre::Calcul, "décimal");
    echoue("décimal(10 ** 400)", Genre::Calcul, "décimal");
    echoue("exact(10 ** 38)", Genre::Calcul, "trop grand");
    echoue("exact(1) + 10 ** 38", Genre::Calcul, "trop grand");
    echoue("2 ** 70 // 0", Genre::Calcul, "division par zéro");
    echoue("2 ** 70 % 0", Genre::Calcul, "division par zéro");
    echoue("2 ** 70 / 0", Genre::Calcul, "division par zéro");
    echoue("1 << -(2 ** 70)", Genre::Valeur, "décalage");
    echoue("2 ** 70 + vrai", Genre::Type, "un entier et un booléen");
}

#[test]
fn json_types_et_fils() {
    affiche(
        "depuis données importer lire_json, écrire_json\nx = lire_json(\"[99999999999999999999, -99999999999999999999]\")\n\
         afficher(x, écrire_json({2 ** 64: x}))",
        "[99999999999999999999, -99999999999999999999] {\"18446744073709551616\": [99999999999999999999, -99999999999999999999]}",
    );
    echoue(
        "importer données\ndonnées.lire_json(\"9\" * 5000)",
        Genre::Calcul,
        "trop grand",
    );
    affiche(
        "classe Compte:\n    attribut solde: entier = 0\n    attribut taux: décimal = 0\nc = Compte()\nc.solde = 2 ** 80\nc.taux = 2 ** 80\nafficher(c.solde, c.taux)",
        "1208925819614629174706176 1208925819614629174706176",
    );
    affiche(
        "importer parallèle\nafficher(parallèle.appliquer(fonction(x): x * 2 ** 64, [1, 2 ** 70]))",
        "[18446744073709551616, 21778071482940061661655974875633165533184]",
    );
}

/// `pourquoi` montre un grand entier comme les autres.
#[test]
fn pourquoi_les_explique() {
    affiche(
        "dette = 9223372036854775807\nintérêts = 1\ntotal = dette + intérêts\npourquoi total",
        "total vaut 9223372036854775808, ligne 3 : total = dette + intérêts\n\
         ├─ dette valait 9223372036854775807, ligne 1\n\
         └─ intérêts valait 1, ligne 2",
    );
}
