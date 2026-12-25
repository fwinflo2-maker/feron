//! `toujours`, `tout ou rien` et `pourquoi` : ce qu'un programme sait de ses
//! propres valeurs.

use feron::erreurs::{Erreur, Genre};
use feron::monde::{lire_ligne, Memoire};
use feron::{repl, Contexte, Session};
use std::fs;
use std::path::Path;

/// Les programmes récursifs demandent la pile que réserve la commande.
fn executer(source: &str) -> (String, Result<(), Erreur>) {
    let source = source.to_string();
    std::thread::Builder::new()
        .stack_size(feron::PILE)
        .spawn(move || {
            let mut sortie = Vec::new();
            let resultat = feron::executer(&source, &mut sortie).map(|_| ());
            // Une erreur contient des valeurs qui restent dans leur fil.
            let resultat = resultat.map_err(|e| {
                let mut simple = Erreur::nouvelle(e.genre, e.message, e.etendue);
                simple.aide = e.aide;
                (simple.genre, simple.message, simple.aide, simple.etendue)
            });
            (String::from_utf8(sortie).unwrap(), resultat)
        })
        .unwrap()
        .join()
        .map(|(sortie, resultat)| {
            let resultat = resultat.map_err(|(genre, message, aide, etendue)| {
                let mut e = Erreur::nouvelle(genre, message, etendue);
                e.aide = aide;
                e
            });
            (sortie, resultat)
        })
        .unwrap()
}

fn verifier(source: &str, attendu: &str) {
    let (sortie, resultat) = executer(source);
    if let Err(e) = resultat {
        panic!("{source}\n{sortie}\n{}", e.afficher(source, "test"));
    }
    assert_eq!(sortie.trim_end(), attendu.trim(), "{source}");
}

fn echoue(source: &str, genre: Genre, ligne: usize, extrait: &str) {
    let e = executer(source).1.expect_err(source);
    assert_eq!(e.genre, genre, "{source} : {}", e.message);
    assert_eq!(e.etendue.ligne, ligne, "{source} : {}", e.message);
    assert!(e.message.contains(extrait), "{source} : {}", e.message);
}

// --------------------------------------------------------------- toujours

#[test]
fn toujours_suit_ses_valeurs() {
    verifier(
        r#"
prix = 10
quantité = 2
toujours total = prix * quantité
afficher(total)
prix = 7
afficher(total, total + 1, f"{total}")
notes = [10, 14]
toujours moyenne = somme(notes) / longueur(notes)
notes.ajouter(18)
afficher(moyenne)
toujours double = moyenne * 2
notes.retirer(0)
afficher(double)
"#,
        "20\n14 15 14\n14.0\n32.0",
    );
}

#[test]
fn toujours_dans_une_fonction_et_une_classe() {
    verifier(
        r#"
fonction f(n):
    toujours carré = n * n
    lire = fonction(): carré
    avant = carré
    n = n + 1
    retourner avant, carré, lire()
afficher(f(3))
classe Rectangle:
    fonction __créer__(soi, l, h):
        soi.l = l
        soi.h = h
    toujours aire = soi.l * soi.h
r = Rectangle(2, 3)
r.h = 10
afficher(r.aire)
"#,
        "(9, 16, 16)\n20",
    );
}

#[test]
fn toujours_refuse_une_autre_valeur() {
    for ligne in [
        "x = 3",
        "x += 1",
        "x, y = 1, 2",
        "x: entier = 4",
        "pour x dans [1]:\n    rien",
    ] {
        let source = format!("y = 1\ntoujours x = y\n{ligne}");
        echoue(&source, Genre::Type, 3, "suit toujours sa formule");
    }
    // Le refus laisse la formule en place, et elle peut être remplacée.
    verifier(
        "y = 1\ntoujours x = y\nessayer:\n    x = 5\nsauf:\n    rien\ny = 2\nafficher(x)\ntoujours x = y * 10\nafficher(x)\nsupprimer x\nx = 1\nafficher(x)",
        "2\n20\n1",
    );
}

#[test]
fn toujours_signale_ses_erreurs() {
    echoue(
        "toujours x = x + 1\nafficher(x)",
        Genre::Limite,
        1,
        "ne finit pas",
    );
    echoue(
        "toujours x = 1 / z\nz = 0\nafficher(x)",
        Genre::Calcul,
        1,
        "zéro",
    );
    echoue("toujours x", Genre::Syntaxe, 1, "« = » attendu");
}

#[test]
fn les_nouveaux_mots_restent_des_noms() {
    verifier(
        "toujours = 1\npourquoi = 2\ntout = rien\nafficher(toujours + pourquoi, tout ou 3)\ntout ou rien\npourquoi = fonction(x): x\nafficher(pourquoi(5))",
        "3 3\n5",
    );
}

#[test]
fn toujours_reste_vivant_d_un_module_a_l_autre() {
    let dossier = Path::new(env!("CARGO_TARGET_TMPDIR")).join("vivant");
    fs::create_dir_all(&dossier).unwrap();
    fs::write(
        dossier.join("boutique.fe"),
        "prix = [1, 2]\ntoujours total = somme(prix)\n",
    )
    .unwrap();
    let sortie = Memoire::default();
    let contexte = Contexte {
        racine: Some(dossier),
        ..Contexte::nouveau(sortie.clone())
    };
    let source = "importer boutique\ndepuis boutique importer total, prix\nprix.ajouter(10)\nafficher(total, boutique.total)\nessayer:\n    boutique.total = 1\nsauf comme e:\n    afficher(\"refusé\")\npourquoi total\n";
    let resultat = Session::nouvelle(contexte).executer(source);
    assert!(resultat.is_ok(), "{resultat:?}");
    let sortie = String::from_utf8(sortie.octets()).unwrap();
    assert!(sortie.starts_with("13 13\nrefusé\n"), "{sortie}");
    assert!(
        sortie.contains("total vaut 13, boutique.fe, ligne 2 : toujours"),
        "{sortie}"
    );
}

// ----------------------------------------------------------- tout ou rien

#[test]
fn tout_ou_rien_garde_ce_qui_reussit() {
    verifier(
        "l = [1]\ntout ou rien:\n    l.ajouter(2)\n    x = 3\nafficher(l, x)\nfonction f():\n    tout ou rien:\n        l.ajouter(9)\n        retourner \"ok\"\nafficher(f(), l)\npour i dans [1, 2, 3]:\n    tout ou rien:\n        l.ajouter(i)\n        si i == 2:\n            arrêter\nafficher(l)",
        "[1, 2] 3\nok [1, 2, 9]\n[1, 2, 9, 1, 2]",
    );
}

#[test]
fn tout_ou_rien_remet_tout() {
    verifier(
        r#"
classe Boite:
    total = 0
    fonction __créer__(soi):
        soi.contenu = [1]
b = Boite()
l = [3, 1, 2]
d = {"a": [1], "b": 2}
x = 1
même = l
fonction gâcher():
    l.trier()
    l.inverser()
    l.insérer(0, 7)
    l.retirer()
    l[0] = 5
    supprimer l[1]
    l[0:1] = [8, 8, 8]
    d["a"].ajouter(2)
    d["c"] = 3
    supprimer d["b"]
    d.retirer("a")
    b.contenu.ajouter(2)
    b.contenu = rien
    b.neuf = 1
    Boite.total = 9
    échouer("raté")
tout ou rien:
    x = 2
    y = 3
    l += [4]
    x += 1
    gâcher()
sauf comme e:
    afficher(e)
afficher(x, l, d, b.contenu, Boite.total, même == l)
essayer:
    afficher(y)
sauf ErreurNom:
    afficher("y n'existe pas")
essayer:
    b.neuf
sauf ErreurAttribut:
    afficher("neuf non plus")
"#,
        "raté\n1 [3, 1, 2] {\"a\": [1], \"b\": 2} [1] 0 vrai\ny n'existe pas\nneuf non plus",
    );
}

#[test]
fn tout_ou_rien_sans_sauf_laisse_passer_l_erreur() {
    echoue(
        "l = []\ntout ou rien:\n    l.ajouter(1)\n    1 / 0",
        Genre::Calcul,
        4,
        "zéro",
    );
    verifier(
        "l = []\nfonction f(a):\n    lire = fonction(): a\n    essayer:\n        tout ou rien:\n            a = 5\n            l.ajouter(1)\n            1 / 0\n    sauf:\n        rien\n    retourner a, lire()\nafficher(f(1), l)",
        "(1, 1) []",
    );
}

#[test]
fn tout_ou_rien_imbriques() {
    // Le bloc intérieur a réussi, mais l'extérieur échoue : tout est défait.
    verifier(
        "l = [0]\ntout ou rien:\n    tout ou rien:\n        l.ajouter(1)\n    afficher(l)\n    tout ou rien:\n        l.ajouter(2)\n        échouer(\"a\")\n    sauf:\n        afficher(l)\n    échouer(\"b\")\nsauf:\n    afficher(l)",
        "[0, 1]\n[0, 1]\n[0]",
    );
}

#[test]
fn tout_ou_rien_finalement() {
    verifier(
        "x = 1\ntout ou rien:\n    x = 2\n    1 / 0\nsauf ErreurCalcul:\n    afficher(x)\nfinalement:\n    afficher(\"fin\")",
        "1\nfin",
    );
}

/// Des modifications tirées au hasard, puis un échec : rien ne doit rester.
#[test]
fn tout_ou_rien_au_hasard() {
    const GESTES: [&str; 18] = [
        "l.ajouter(@)",
        "l.insérer(0, @)",
        "l.retirer()",
        "l.inverser()",
        "l[0] = @",
        "l[1:] = [@, @]",
        "supprimer l[0]",
        "l += [@]",
        "l = [@]",
        "d[@] = l",
        "d[\"a\"] = @",
        "d[\"a\"] += @",
        "supprimer d[\"a\"]",
        "o.x = @",
        "o.x = [o.x, l]",
        "o.l.ajouter(d)",
        "o.l = @",
        "tout ou rien:\n            l.ajouter(@)\n            o.x = @",
    ];
    let mut graine: u64 = 0x1234_5678_9ABC_DEF1;
    let mut tirer = |n: usize| {
        graine ^= graine << 13;
        graine ^= graine >> 7;
        graine ^= graine << 17;
        (graine >> 8) as usize % n
    };
    for suivi in ["", "    pourquoi l\n    pourquoi o.x\n"] {
        for _ in 0..1500 {
            let mut corps = String::new();
            for _ in 0..1 + tirer(8) {
                let geste = GESTES[tirer(GESTES.len())];
                let geste = geste.replace('@', &tirer(4).to_string());
                corps.push_str(&format!("        {geste}\n"));
            }
            let source = format!(
                "classe O:\n    rien\no = O()\no.x = 1\no.l = [1]\nl = [2, 3]\nd = {{\"a\": 1}}\n\
                 fonction état():\n    retourner texte([l, d, o.x, o.l])\navant = état()\n\
                 pour i dans [1, 2]:\n    tout ou rien:\n{corps}        échouer(\"raté\")\n\
                 \x20   sauf:\n        rien\n{suivi}si état() != avant:\n    échouer(\"DIFFÉRENT \" + état())\n"
            );
            if let Err(e) = feron::executer(&source, &mut Vec::new()) {
                panic!("{source}\n{}", e.afficher(&source, "test"));
            }
        }
    }
}

// --------------------------------------------------------------- pourquoi

#[test]
fn pourquoi_remonte_aux_valeurs_de_depart() {
    verifier(
        "prix = 35\nquantité = 4\ntotal = prix * quantité\nsi quantité > 3:\n    total = total - 10\npourquoi total",
        "
total vaut 130, ligne 5 : total = total - 10
├─ car « si quantité > 3 » est vrai, ligne 4
│  └─ quantité valait 4, ligne 2
└─ total valait 140, ligne 3 : total = prix * quantité
   ├─ prix valait 35, ligne 1
   └─ quantité valait 4, ligne 2",
    );
}

#[test]
fn pourquoi_traverse_les_fonctions() {
    verifier(
        "fonction taxe(montant, taux=0.5):\n    si montant > 10:\n        retourner montant * taux\n    retourner 0\nbase = 20\nr = taxe(base)\npourquoi r",
        "
r vaut 10.0, ligne 6 : r = taxe(base)
└─ taxe() valait 10.0, ligne 3 : retourner montant * taux
   ├─ car « si montant > 10 » est vrai, ligne 2
   │  └─ montant valait 20, valeur donnée, ligne 6 : r = taxe(base)
   │     └─ base valait 20, ligne 5
   ├─ montant valait 20, valeur donnée, ligne 6 : r = taxe(base)
   └─ taux valait 0.5, valeur par défaut, ligne 1 : fonction taxe(montant, taux=0.5):",
    );
}

#[test]
fn pourquoi_resume_les_boucles() {
    verifier(
        "t = 0\npour i dans intervalle(1000):\n    t += i\npourquoi t",
        "
t vaut 499500, ligne 3 : t += i (1000 fois)
├─ au départ, t valait 0, ligne 1
├─ et 990 autres avant
├─ la 991e fois, i valait 990, 991e tour, ligne 2 : pour i dans intervalle(1000):
├─ la 992e fois, i valait 991, 992e tour, ligne 2 : pour i dans intervalle(1000):
├─ la 993e fois, i valait 992, 993e tour, ligne 2 : pour i dans intervalle(1000):
├─ la 994e fois, i valait 993, 994e tour, ligne 2 : pour i dans intervalle(1000):
├─ la 995e fois, i valait 994, 995e tour, ligne 2 : pour i dans intervalle(1000):
├─ la 996e fois, i valait 995, 996e tour, ligne 2 : pour i dans intervalle(1000):
├─ la 997e fois, i valait 996, 997e tour, ligne 2 : pour i dans intervalle(1000):
├─ la 998e fois, i valait 997, 998e tour, ligne 2 : pour i dans intervalle(1000):
├─ la 999e fois, i valait 998, 999e tour, ligne 2 : pour i dans intervalle(1000):
└─ la 1000e fois, i valait 999, 1000e tour, ligne 2 : pour i dans intervalle(1000):",
    );
}

#[test]
fn pourquoi_suit_collections_et_objets() {
    verifier(
        "stock = {\"a\": 5, \"b\": 1}\nvendus = 2\nstock[\"a\"] -= vendus\nx = stock[\"b\"]\npourquoi stock[\"a\"]\npourquoi x",
        "
stock[\"a\"] vaut 3, ligne 3 : stock[\"a\"] -= vendus
├─ stock[\"a\"] valait 5, ligne 1
└─ vendus valait 2, ligne 2
x vaut 1, ligne 4 : x = stock[\"b\"]
└─ stock[\"b\"] valait 1, ligne 1",
    );
}

#[test]
fn pourquoi_oublie_ce_qui_est_defait() {
    verifier(
        "x = 1\ntout ou rien:\n    x = 50\n    1 / 0\nsauf:\n    rien\npourquoi x",
        "x vaut 1, ligne 1",
    );
}

/// `pourquoi` ne doit rien changer au résultat, ni épuiser la pile ou la
/// mémoire quand l'histoire est longue.
#[test]
fn pourquoi_supporte_les_longues_histoires() {
    let (sortie, resultat) = executer(
        "a, b = 0, 1\npour i dans intervalle(60000):\n    a, b = b, (a + b) % 1000\nl = []\npour i dans intervalle(20000):\n    l.ajouter(i)\nfonction f(n):\n    si n == 0:\n        retourner 0\n    retourner 1 + f(n - 1)\nz = f(3000)\npourquoi a\npourquoi l\npourquoi z",
    );
    resultat.unwrap();
    assert!(sortie.contains("(60000 fois)"), "{sortie}");
    assert!(
        sortie.contains("19995 autres modifications avant"),
        "{sortie}"
    );
    assert!(sortie.contains("z vaut 3000"), "{sortie}");
    assert!(sortie.lines().count() < 90, "{sortie}");
}

#[test]
fn pourquoi_dans_la_console() {
    let sortie = Memoire::default();
    let mut entree =
        std::io::Cursor::new("prix = 3\ntotal = prix * 2\npourquoi total\n".to_string());
    let contexte = Contexte {
        entree: Some(Box::new(move || lire_ligne(&mut entree))),
        ..Contexte::nouveau(sortie.clone())
    };
    repl::lancer(&mut Session::nouvelle(contexte)).unwrap();
    let s = String::from_utf8(sortie.octets()).unwrap();
    assert!(
        s.contains("total vaut 6, total = prix * 2\n└─ prix valait 3, prix = 3\n"),
        "{s}"
    );
}
