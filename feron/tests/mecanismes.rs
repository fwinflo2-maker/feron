//! Conformité de `pourquoi`, `toujours` et `tout ou rien` à la définition de
//! `docs/VISION_1.0.md`, partie 7. Chaque essai cite la règle qu'il vérifie.

use feron::erreurs::Genre;
use feron::verification;
use std::fs;
use std::path::{Path, PathBuf};

/// Ce que le programme affiche, puis l'erreur qui l'a arrêté.
fn executer(source: &str) -> (String, Option<(Genre, usize, String)>) {
    let source = source.to_string();
    let fil = std::thread::Builder::new().stack_size(feron::PILE);
    let travail = move || {
        let mut sortie = Vec::new();
        let erreur = feron::executer(&source, &mut sortie).err();
        let erreur = erreur.map(|e| (e.genre, e.etendue.ligne, e.message));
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
fn echoue(source: &str, ligne: usize, extrait: &str) {
    let (sortie, erreur) = executer(source);
    let Some((_, endroit, message)) = erreur else {
        panic!("aucune erreur : {source}\n{sortie}");
    };
    assert!(message.contains(extrait), "{source}\n{message}");
    assert_eq!(endroit, ligne, "{source}\n{message}");
}

/// Écrit un projet et le vérifie : ses erreurs, puis ses avertissements.
fn bilan(nom: &str, fichiers: &[(&str, &str)]) -> (Vec<String>, Vec<String>) {
    let racine = projet(nom, fichiers);
    let bilan = verification::verifier(&racine.join(fichiers[0].0), &|modules| {
        Some(modules.iter().cloned().collect())
    })
    .unwrap();
    (bilan.erreurs, bilan.avertissements)
}

fn projet(nom: &str, fichiers: &[(&str, &str)]) -> PathBuf {
    let racine = Path::new(env!("CARGO_TARGET_TMPDIR"))
        .join("mecanismes")
        .join(nom);
    let _ = fs::remove_dir_all(&racine);
    fs::create_dir_all(&racine).unwrap();
    for (chemin, texte) in fichiers {
        fs::write(racine.join(chemin), texte).unwrap();
    }
    racine
}

// ------------------------------------- pourquoi : incomplet, jamais faux

#[test]
fn pourquoi_apres_une_suppression_dans_un_dictionnaire() {
    for geste in ["supprimer stock[\"a\"]", "stock.retirer(\"a\")"] {
        affiche(
            &format!("stock = {{\"a\": 5, \"b\": 1}}\n{geste}\npourquoi stock[\"b\"]"),
            "stock[\"b\"] vaut 1, ligne 1",
        );
    }
}

#[test]
fn pourquoi_suit_un_element_que_la_liste_deplace() {
    for geste in [
        "supprimer l[0]",
        "l.retirer(0)",
        "supprimer l[0:1]",
        "supprimer l[-3]",
    ] {
        affiche(
            &format!("l = [1, 2, 3]\nx = 9\nl[2] = x\n{geste}\npourquoi l[1]\npourquoi l[0]"),
            "
l[1] vaut 9, ligne 3 : l[2] = x
└─ x valait 9, ligne 2
l[0] vaut 2, ligne 1",
        );
    }
    affiche(
        "l = [1, 2]\nx = 9\nl[1] = x\ny = 0\nl.insérer(0, y)\npourquoi l[2]\npourquoi l[1]\npourquoi l[0]",
        "
l[2] vaut 9, ligne 3 : l[1] = x
└─ x valait 9, ligne 2
l[1] vaut 1, ligne 1
l[0] vaut 0, ligne 5 : l.insérer(0, y)
├─ l valait [1, 9], ligne 3 : l[1] = x
│  └─ x valait 9, ligne 2
└─ y valait 0, ligne 4",
    );
}

#[test]
fn pourquoi_apres_un_ajout_en_place() {
    affiche(
        "l = [1]\nx = 2\nl += [x]\npourquoi l[0]\npourquoi l[1]",
        "
l[0] vaut 1, ligne 1
l[1] vaut 2, ligne 3 : l += [x]
├─ l valait [1], ligne 1
└─ x valait 2, ligne 2",
    );
}

#[test]
fn pourquoi_reconnait_toutes_les_cles() {
    affiche(
        "d = {exact(\"0.2\"): 1, (1, 2): 5, 1: 3}\nx = 7\nd[exact(\"0.5\")] = x\nd[(1, 3)] = x\nd[1.0] = x\n\
         pourquoi d[exact(\"0.20\")]\npourquoi d[(1, 2)]\npourquoi d[(1, 3)]\npourquoi d[1]",
        "
d[0.20] vaut 1, ligne 1
d[(1, 2)] vaut 5, ligne 1
d[(1, 3)] vaut 7, ligne 4 : d[(1, 3)] = x
└─ x valait 7, ligne 2
d[1] vaut 7, ligne 5 : d[1.0] = x
└─ x valait 7, ligne 2",
    );
}

#[test]
fn pourquoi_dit_qu_une_liste_a_ete_triee() {
    affiche(
        "l = [3, 1]\nl.inverser()\npourquoi l[0]",
        "l[0] vaut 1, ligne 2 : l.inverser()\n└─ l valait [3, 1], ligne 1",
    );
}

/// Ce qui n'est pas montré est annoncé.
#[test]
fn pourquoi_annonce_ce_qui_manque() {
    let mut source = String::from("a0 = 1\n");
    for i in 1..10 {
        source.push_str(&format!("a{i} = a{} + 1\n", i - 1));
    }
    let (sortie, erreur) = executer(&format!("{source}pourquoi a9"));
    assert_eq!(erreur, None);
    assert_eq!(sortie.lines().count(), 7, "{sortie}");
    assert!(
        sortie.trim_end().ends_with("(suite non montrée)"),
        "{sortie}"
    );
}

/// Une longue explication garde toutes ses branches principales.
#[test]
fn pourquoi_ne_sacrifie_aucune_branche() {
    let mut source =
        String::from("fonction f(a, b, c, d):\n    e = a + b\n    g = c + d\n    renvoyer e + g\n");
    for i in 0..8 {
        source.push_str(&format!("x{i} = f({i}, 1, 2, 3)\n"));
    }
    source.push_str("t = x0 + x1 + x2 + x3 + x4 + x5 + x6 + x7\npourquoi t");
    let (sortie, _) = executer(&source);
    for i in 0..8 {
        assert!(sortie.contains(&format!("─ x{i} valait")), "{sortie}");
    }
    assert!(sortie.lines().count() <= 41, "{sortie}");
}

// ------------------------------------- pourquoi : une question ne change rien

#[test]
fn pourquoi_ne_change_rien() {
    affiche(
        "l = [1, 2]\npourquoi l.retirer(0)\nafficher(l)",
        "l.retirer(0) vaut 1\n└─ l valait [1, 2], ligne 1\n[1, 2]",
    );
    affiche(
        "classe C:\n    fonction __créer__(soi):\n        soi.n = 0\n    fonction plus(soi):\n        \
         soi.n += 1\n        renvoyer soi.n\nc = C()\npourquoi c.plus()\npourquoi c.n\nafficher(c.n)",
        "
c.plus() vaut 1, ligne 6 : renvoyer soi.n
└─ soi.n valait 1, ligne 5 : soi.n += 1
   └─ soi.n valait 0, ligne 3
c.n vaut 0, ligne 3
0",
    );
}

/// La question échoue comme l'expression, sans laisser de trace non plus.
#[test]
fn pourquoi_qui_echoue_ne_change_rien() {
    affiche(
        "l = [1]\nfonction f(l):\n    l.ajouter(2)\n    échouer(\"non\")\nessayer:\n    pourquoi f(l)\nsauf comme e:\n    afficher(e, l)",
        "non [1]",
    );
}

/// Une question ne change pas les tirages qui suivent.
#[test]
fn pourquoi_ne_change_pas_le_hasard() {
    affiche(
        "depuis hasard importer graine, nombre\ngraine(4)\nnombre(1, 9)\na = nombre(1, 1000000)\ngraine(4)\n\
         nombre(1, 9)\npourquoi nombre(1, 9) > 0\nafficher(a == nombre(1, 1000000))",
        "nombre(1, 9) > 0 vaut vrai\nvrai",
    );
}

// ------------------------------------- pourquoi : la valeur demandée

#[test]
fn pourquoi_repond_a_l_expression_ecrite() {
    affiche(
        "l = [3, 4]\npourquoi longueur(l)\nx = 3.14159\npourquoi arrondir(x, 2)\npourquoi texte(l[0])\n\
         pourquoi l.position(4)",
        "
longueur(l) vaut 2
└─ l valait [3, 4], ligne 1
arrondir(x, 2) vaut 3.14
└─ x valait 3.14159, ligne 3
texte(l[0]) vaut \"3\"
└─ l[0] valait 3, ligne 1
l.position(4) vaut 1
└─ l valait [3, 4], ligne 1",
    );
}

#[test]
fn pourquoi_sur_un_calcul() {
    affiche(
        "a = 2\nb = 3\npourquoi a * b + 1",
        "a * b + 1 vaut 7\n├─ a valait 2, ligne 1\n└─ b valait 3, ligne 2",
    );
}

// ------------------------------------- pourquoi : une somme montre ses parts

#[test]
fn pourquoi_montre_les_parts_d_une_somme() {
    affiche(
        "total = 0\npour x dans [5, 7]:\n    total += x\npourquoi total",
        "
total vaut 12, ligne 3 : total += x (2 fois)
├─ au départ, total valait 0, ligne 1
├─ la 1re fois, x valait 5, 1er tour, ligne 2 : pour x dans [5, 7]:
└─ la 2e fois, x valait 7, 2e tour, ligne 2 : pour x dans [5, 7]:",
    );
}

#[test]
fn pourquoi_compte_les_parts_qu_il_ne_montre_pas() {
    let (sortie, _) = executer("t = 0\npour i dans intervalle(22):\n    t = t + i\npourquoi t");
    let lignes: Vec<&str> = sortie.lines().collect();
    assert_eq!(lignes.len(), 13, "{sortie}");
    assert!(lignes[1].contains("au départ, t valait 0"), "{sortie}");
    assert!(lignes[2].ends_with("et 12 autres avant"), "{sortie}");
    assert!(lignes[3].contains("la 13e fois, i valait 12"), "{sortie}");
    assert!(lignes[12].contains("la 22e fois, i valait 21"), "{sortie}");
}

/// Deux clés remplies par la même instruction ont chacune leurs parts.
#[test]
fn pourquoi_separe_les_sommes_d_un_dictionnaire() {
    affiche(
        "d = {\"a\": 0, \"b\": 0}\npour c, n dans [(\"a\", 1), (\"b\", 5), (\"a\", 2)]:\n    d[c] += n\nafficher(d)\npourquoi d[\"a\"]",
        "
{\"a\": 3, \"b\": 5}
d[\"a\"] vaut 3, ligne 3 : d[c] += n (2 fois)
├─ au départ, d[\"a\"] valait 0, ligne 1
├─ la 1re fois, c valait \"a\", 1er tour, ligne 2 : pour c, n dans [(\"a\", 1), (\"b\", 5), (\"a\", 2)]:
├─ la 1re fois, n valait 1, 1er tour, ligne 2 : pour c, n dans [(\"a\", 1), (\"b\", 5), (\"a\", 2)]:
├─ la 2e fois, c valait \"a\", 3e tour, ligne 2 : pour c, n dans [(\"a\", 1), (\"b\", 5), (\"a\", 2)]:
└─ la 2e fois, n valait 2, 3e tour, ligne 2 : pour c, n dans [(\"a\", 1), (\"b\", 5), (\"a\", 2)]:",
    );
}

/// `somme([l.prix pour l dans lignes])` montre chaque prix, pas seulement
/// une liste d'objets.
#[test]
fn pourquoi_montre_les_parts_d_une_comprehension() {
    let (sortie, _) = executer(
        "fiche Ligne:\n    prix: entier\nlignes = [\n    Ligne(10),\n    Ligne(2000),\n]\n\
         pourquoi somme([l.prix pour l dans lignes])",
    );
    assert!(sortie.contains("l.prix valait 10,"), "{sortie}");
    assert!(sortie.contains("l.prix valait 2000,"), "{sortie}");
    assert!(sortie.contains("ligne 5 : Ligne(2000)"), "{sortie}");
}

/// Une valeur donnée à une fonction est située à sa propre ligne, et une
/// valeur par défaut est dite telle.
#[test]
fn pourquoi_situe_les_valeurs_donnees() {
    affiche(
        "fonction f(a, b=4):\n    renvoyer a * b\nx = f(\n    3,\n)\npourquoi x",
        "
x vaut 12, ligne 3 : x = f( 3, )
└─ f() valait 12, ligne 2 : renvoyer a * b
   ├─ a valait 3, valeur donnée, ligne 4 : 3,
   └─ b valait 4, valeur par défaut, ligne 1 : fonction f(a, b=4):",
    );
}

// ------------------------------------- pourquoi : ranger la réponse

#[test]
fn pourquoi_range_sa_reponse() {
    affiche(
        "prix = 3\ntotal = prix * 2\npourquoi total comme raison\nafficher(\"rien avant\")\nafficher(raison)",
        "rien avant\ntotal vaut 6, ligne 2 : total = prix * 2\n└─ prix valait 3, ligne 1",
    );
    echoue(
        "x = 1\ntoujours r = 2\npourquoi x comme r",
        3,
        "suit toujours sa formule",
    );
}

/// Un module qui emploie seul `pourquoi` donne des lignes complètes.
#[test]
fn pourquoi_dans_un_module_importe() {
    let racine = projet(
        "module",
        &[
            ("principal.fe", "importer m\nn = 6\nm.dire(n)\n"),
            ("m.fe", "fonction dire(v):\n    pourquoi v\n"),
        ],
    );
    let chemin = racine.join("principal.fe");
    let source = fs::read_to_string(&chemin).unwrap();
    let sortie = feron::monde::Memoire::default();
    let mut contexte = feron::Contexte::nouveau(sortie.clone());
    contexte.racine = Some(racine);
    let session = &mut feron::Session::nouvelle(contexte);
    session.programme(&chemin);
    session.executer(&source).unwrap();
    assert_eq!(
        String::from_utf8(sortie.octets()).unwrap(),
        "v vaut 6, valeur donnée, principal.fe, ligne 3 : m.dire(n)\n\
         └─ n valait 6, principal.fe, ligne 2\n"
    );
}

// ------------------------------------- toujours : protégé partout

const FORMULE: &str = "suit toujours sa formule";

#[test]
fn toujours_refuse_tout_autre_contenu() {
    for geste in [
        "t = 2",
        "t += 1",
        "t, u = 1, 2",
        "fonction t():\n    rien",
        "classe t:\n    rien",
        "depuis métier importer diviser comme t",
        "importer métier comme t",
        "pour t dans [1]:\n    rien",
    ] {
        let source = format!("a = 1\ntoujours t = a + 1\n{geste}\n");
        echoue(&source, 3, FORMULE);
        // Le nom suit encore sa formule.
        let suite = source.replace(
            geste,
            &format!(
                "essayer:\n    {}\nsauf:\n    rien\na = 5\nafficher(t)",
                geste.replace('\n', "\n    ")
            ),
        );
        affiche(&suite, "6");
    }
    echoue(
        "toujours e = 1\nessayer:\n    1 / 0\nsauf comme e:\n    rien",
        2,
        FORMULE,
    );
    let locale = "fonction f():\n    toujours t = 1\n    fonction t():\n        rien\nf()";
    echoue(locale, 3, FORMULE);
}

#[test]
fn toujours_se_remplace_ou_se_libere() {
    affiche(
        "toujours t = 1\ntoujours t = 2\nafficher(t)\nsupprimer t\nfonction t():\n    renvoyer 3\nafficher(t())",
        "2\n3",
    );
}

#[test]
fn toujours_est_verifie_sans_executer() {
    for geste in [
        "t = 2",
        "t += 1",
        "fonction t():\n    rien",
        "classe t:\n    rien",
        "importer métier comme t",
        "si a:\n    t = 3",
        "pour t dans [1]:\n    rien",
    ] {
        let source = format!("a = 1\ntoujours t = a + 1\n{geste}\n");
        let (erreurs, _) = bilan("formule", &[("p.fe", &source)]);
        assert_eq!(erreurs.len(), 1, "{source}\n{erreurs:#?}");
        assert!(erreurs[0].contains(FORMULE), "{}", erreurs[0]);
    }
}

/// `verifier` ne signale que ce qui est certain.
#[test]
fn toujours_sans_fausse_alerte() {
    for source in [
        "toujours t = 1\ntoujours t = 2\nafficher(t)\n",
        "toujours t = 1\nsupprimer t\nt = 2\nafficher(t)\n",
        "toujours t = 1\nfonction f():\n    t = 2\n    renvoyer t\nafficher(f(), t)\n",
        "fonction f(t):\n    t = 2\n    renvoyer t\ntoujours t = f(1)\nafficher(t)\n",
        "a = vrai\nsi a:\n    toujours t = 1\nsinon:\n    t = 2\nafficher(t)\n",
        "t = 1\ntoujours t = 2\nafficher(t)\n",
    ] {
        let (erreurs, avertissements) = bilan("juste", &[("p.fe", source)]);
        assert!(erreurs.is_empty(), "{source}\n{erreurs:#?}");
        assert!(avertissements.is_empty(), "{source}\n{avertissements:#?}");
    }
}

#[test]
fn toujours_avertit_d_un_effet() {
    for (source, extrait) in [
        (
            "l = [1]\ntoujours t = l.retirer(0)\nafficher(t)\n",
            "modifie",
        ),
        (
            "l = [1]\ntoujours t = [x * 2 pour x dans l]\nt.ajouter(3)\n",
            "perdu",
        ),
        (
            "l = [1]\ntoujours t = [x * 2 pour x dans l]\nt[0] = 3\n",
            "perdu",
        ),
    ] {
        let (erreurs, avertissements) = bilan("effet", &[("p.fe", source)]);
        assert!(erreurs.is_empty(), "{source}\n{erreurs:#?}");
        assert_eq!(avertissements.len(), 1, "{source}\n{avertissements:#?}");
        assert!(avertissements[0].contains(extrait), "{}", avertissements[0]);
        assert!(
            avertissements[0].starts_with("Avertissement : "),
            "{}",
            avertissements[0]
        );
    }
    // Une formule qui rend une collection déjà rangée la modifie vraiment.
    let source = "l = [1]\ntoujours t = l\nt.ajouter(3)\nafficher(l)\n";
    assert!(bilan("alias", &[("p.fe", source)]).1.is_empty());
}

#[test]
fn toujours_echoue_a_la_lecture() {
    affiche("toujours t = 1 / 0\nafficher(\"avant\")", "avant");
    echoue("toujours t = 1 / 0\nx = 1\nafficher(t)", 1, "zéro");
    let (_, erreur) = executer("toujours a = b\ntoujours b = a\nafficher(a)");
    assert_eq!(erreur.map(|e| e.0), Some(Genre::Limite));
}

// ------------------------------------- tout ou rien

#[test]
fn tout_ou_rien_remet_tout() {
    affiche(
        "classe C:\n    n = 1\nc = C()\nc.x = 1\nl = [1, [2]]\nd = {\"a\": 1}\nv = 1\ntout ou rien:\n    \
         v = 2\n    l.ajouter(3)\n    l[1].ajouter(4)\n    supprimer d[\"a\"]\n    d[\"b\"] = 2\n    c.x = 2\n    \
         C.n = 2\n    échouer(\"non\")\nsauf:\n    afficher(v, l, d, c.x, C.n)",
        "1 [1, [2]] {\"a\": 1} 1 1",
    );
}

/// `sauf` et `finalement` ne font pas partie du bloc.
#[test]
fn tout_ou_rien_s_arrete_au_bloc() {
    affiche(
        "l = []\ntout ou rien:\n    l.ajouter(1)\n    échouer(\"non\")\nsauf:\n    l.ajouter(2)\nfinalement:\n    \
         l.ajouter(3)\nafficher(l)",
        "[2, 3]",
    );
    affiche(
        "l = []\nessayer:\n    tout ou rien:\n        l.ajouter(1)\n    finalement:\n        échouer(\"après\")\nsauf comme e:\n    afficher(e, l)",
        "après [1]",
    );
}

#[test]
fn tout_ou_rien_garde_les_sorties_normales() {
    affiche(
        "l = []\nfonction f():\n    tout ou rien:\n        l.ajouter(1)\n        renvoyer 5\nafficher(f(), l)\n\
         pour i dans [1, 2, 3]:\n    tout ou rien:\n        l.ajouter(i)\n        si i == 2:\n            arrêter\n        continuer\nafficher(l)",
        "5 [1]\n[1, 1, 2]",
    );
}

/// L'histoire que raconte `pourquoi` est annulée avec le reste.
#[test]
fn tout_ou_rien_annule_l_histoire() {
    affiche(
        "l = [1, 2]\ntout ou rien:\n    l.retirer(0)\n    l.insérer(0, 5)\n    échouer(\"non\")\nsauf:\n    rien\npourquoi l[0]\npourquoi l",
        "l[0] vaut 1, ligne 1\nl vaut [1, 2], ligne 1",
    );
}

/// Un objet Python dont Feron ignore ce que fait la méthode.
#[test]
fn tout_ou_rien_avertit_des_objets_python() {
    let source = "importer sqlite3\nbase = sqlite3.connect(\":memory:\")\nl = []\ntout ou rien:\n    \
                  l.ajouter(1)\n    base.execute(\"create table t(x)\")\nsauf:\n    rien\nbase.commit()\n";
    let (erreurs, avertissements) = bilan("python", &[("p.fe", source)]);
    assert!(erreurs.is_empty(), "{erreurs:#?}");
    assert_eq!(avertissements.len(), 1, "{avertissements:#?}");
    assert!(
        avertissements[0].contains("base.execute()"),
        "{}",
        avertissements[0]
    );
    assert!(
        avertissements[0].contains("ligne 6"),
        "{}",
        avertissements[0]
    );
}

// ------------------------------------- critère de sortie de la 1.0

/// Le texte juste, le texte faux, et la valeur fausse telle qu'elle s'affiche.
type Faute = (&'static str, &'static str, &'static str);

/// Dans les trois programmes de `docs/vision`, une valeur fausse introduite
/// n'importe où dans les données est nommée par `pourquoi`, avec sa ligne.
#[test]
fn une_donnee_fausse_est_nommee() {
    // Le programme, ce que demande `pourquoi`, puis chaque donnée faussée.
    let essais: [(&str, &str, &[Faute]); 3] = [
        (
            "paie.fe",
            "net",
            &[
                ("exact(\"0.0050\")", "exact(\"0.0051\")", "0.0051"),
                ("exact(\"0.0690\")", "exact(\"0.0960\")", "0.0960"),
                ("exact(\"0.0315\")", "exact(\"0.0351\")", "0.0351"),
                (
                    "0.0690\"), exact(\"3925.00\")",
                    "0.0690\"), exact(\"2925.00\")",
                    "2925.00",
                ),
                (
                    "0.0315\"), exact(\"3925.00\")",
                    "0.0315\"), exact(\"2952.00\")",
                    "2952.00",
                ),
                ("exact(\"999999.00\")", "exact(\"999.00\")", "999.00"),
                ("exact(\"151.67\")", "exact(\"115.67\")", "115.67"),
                ("exact(\"159.67\")", "exact(\"195.67\")", "195.67"),
                ("exact(\"18.50\")", "exact(\"15.80\")", "15.80"),
                ("exact(\"1.25\")", "exact(\"1.52\")", "1.52"),
            ],
        ),
        (
            "stock.fe",
            "stock[\"cahier\"]",
            &[
                ("\"cahier\": 40", "\"cahier\": 47", "47"),
                ("\"cahier\": 10", "\"cahier\": 17", "17"),
            ],
        ),
        (
            "facture.fe",
            "ttc",
            &[
                ("\"Cahier\", 12", "\"Cahier\", 21", "21"),
                ("exact(\"1.99\")", "exact(\"1.09\")", "1.09"),
                (
                    "1.99\"), exact(\"0.20\")",
                    "1.99\"), exact(\"0.02\")",
                    "0.02",
                ),
                ("\"Livre\", 3", "\"Livre\", 33", "33"),
                ("exact(\"14.90\")", "exact(\"41.90\")", "41.90"),
                ("exact(\"0.055\")", "exact(\"0.055555\")", "0.055555"),
                ("\"Stylo\", 25", "\"Stylo\", 52", "52"),
                ("exact(\"0.45\")", "exact(\"0.54\")", "0.54"),
                (
                    "0.45\"), exact(\"0.20\")",
                    "0.45\"), exact(\"0.21\")",
                    "0.21",
                ),
                ("\"Gomme\", 2", "\"Gomme\", 22", "22"),
                ("exact(\"0.80\")", "exact(\"8.00\")", "8.00"),
                (
                    "0.80\"), exact(\"0.20\")",
                    "0.80\"), exact(\"0.10\")",
                    "0.10",
                ),
            ],
        ),
    ];
    let dossier = Path::new(env!("CARGO_MANIFEST_DIR")).join("../docs/vision");
    let mut manques = Vec::new();
    for (programme, question, fautes) in essais {
        let juste = fs::read_to_string(dossier.join(programme)).unwrap();
        for (bon, faux, valeur) in fautes {
            assert_eq!(juste.matches(bon).count(), 1, "{programme} : {bon}");
            let ligne = juste[..juste.find(bon).unwrap()].lines().count().max(1);
            let (sortie, erreur) = executer(&juste.replace(bon, faux));
            assert_eq!(erreur, None, "{programme} : {faux}");
            let explication = sortie.split(&format!("{question} vaut")).nth(1).unwrap();
            let nommee = explication.lines().any(|l| {
                let place = l.contains(&format!("ligne {ligne} "))
                    || l.ends_with(&format!("ligne {ligne}"));
                place && l.contains(valeur)
            });
            if !nommee {
                manques.push(format!(
                    "{programme}, ligne {ligne} : {faux}\n{explication}"
                ));
            }
        }
    }
    assert!(manques.is_empty(), "{}", manques.join("\n\n"));
}

// ------------------------------------- bogues et finitions de l'audit

#[test]
fn quitter_ne_se_laisse_pas_retenir() {
    let (sortie, erreur) = executer(
        "fonction f():\n    essayer:\n        quitter(7)\n    finalement:\n        renvoyer 1\nafficher(f())",
    );
    assert_eq!(sortie, "");
    assert!(
        matches!(erreur, Some((Genre::Interruption, ..))),
        "{erreur:?}"
    );
}

#[test]
fn n_est_pas_dans_un_texte_formate() {
    affiche(
        "a = 1\nafficher(f\"{a n'est pas 2} {a} {'x'}\", f\"{a} n'est pas\")",
        "vrai 1 x 1 n'est pas",
    );
}

/// Un `+=` refusé ne laisse rien derrière lui.
#[test]
fn un_ajout_refuse_ne_change_rien() {
    affiche(
        "classe C:\n    attribut constant l = [\"a\"]\n    attribut t: liste[texte] = [\"b\"]\nc = C()\nu = ([1],)\n\
         pour f dans [fonction(): c.l]:\n    rien\n\
         essayer:\n    c.l += [\"x\"]\nsauf:\n    afficher(c.l)\n\
         essayer:\n    c.t += [3]\nsauf:\n    afficher(c.t)\n\
         essayer:\n    u[0] += [2]\nsauf:\n    afficher(u)\nc.t += [\"d\"]\nafficher(c.t)",
        "[\"a\"]\n[\"b\"]\n([1],)\n[\"b\", \"d\"]",
    );
}

#[test]
fn les_signes_moins() {
    affiche(
        "x = -9223372036854775808\nafficher(x, x + 1, 3 - 1)",
        "-9223372036854775808 -9223372036854775807 2",
    );
    affiche(
        "afficher(1 - 9223372036854775808, -9223372036854775808 ** 1)",
        "-9223372036854775807 -9223372036854775808",
    );
    affiche(
        "renvoyer = 10\nfonction f(x):\n    renvoyer -x\nafficher(f(3), renvoyer - 1)",
        "-3 9",
    );
    affiche(
        "fonction f(a):\n    exige -a > 0\n    renvoyer a\nafficher(f(-1))",
        "-1",
    );
    echoue(
        "fonction f(a):\n    exiger a > 0\nf(1)",
        2,
        "après « exiger »",
    );
}

#[test]
fn un_nom_de_python_peut_etre_annonce() {
    affiche("list: liste = [1]\nafficher(list)", "[1]");
    echoue("si vrai:\n    rien\nelse: x = 1", 3, "else");
}

#[test]
fn une_classe_a_un_seul_constructeur() {
    echoue(
        "classe C:\n    constructeur(soi):\n        soi.a = 1\n    constructeur(soi, x):\n        soi.a = x",
        4,
        "deux constructeurs",
    );
}

#[test]
fn un_exact_ne_recoit_pas_un_decimal() {
    affiche(
        "fonction f(x: exact, y: exact | rien = rien):\n    renvoyer x\nafficher(f(3), f(exact(\"1.5\")), diviser(10, 3, 2))\n\
         afficher(exact(\"0.5\") == 0.5, exact(\"0.2\") == 0.1, exact(2) != 2.0)",
        "3 1.5 3.33\nvrai faux faux",
    );
    echoue(
        "fonction f(x: exact):\n    renvoyer x\nf(0.1)",
        3,
        "attend exact pour « x »",
    );
    // La réponse est juste, mais elle surprend : `verifier` le dit.
    affiche("afficher(exact(\"0.1\") == 0.1)", "faux");
    let source = "x = exact(\"0.1\")\nafficher(x == 0.1, 0.1 != x, x == 0.5, x == exact(\"0.1\"))\nsi x == 0.2:\n    rien\n";
    let (erreurs, avertissements) = bilan("piege", &[("p.fe", source)]);
    assert!(erreurs.is_empty(), "{erreurs:#?}");
    assert_eq!(avertissements.len(), 3, "{avertissements:#?}");
    affiche("depuis métier importer diviser\nimporter métier\nafficher(diviser(1, 3, 1), métier.diviser(1, 3, 2))\ndiviser = 4\nafficher(diviser)", "0.3 0.33\n4");
}

#[test]
fn verifier_annonce_les_valeurs_de_depart() {
    let source = "fonction f(l=[], k=3, z=exact(\"1\"), t=longueur(\"a\")):\n    renvoyer l\nf()\n";
    let (erreurs, avertissements) = bilan("depart", &[("p.fe", source)]);
    assert!(erreurs.is_empty(), "{erreurs:#?}");
    assert_eq!(avertissements.len(), 2, "{avertissements:#?}");
    assert!(
        avertissements[0].contains("de départ de « l »"),
        "{}",
        avertissements[0]
    );
}

#[test]
fn la_constante_d_un_module_reste_constante() {
    let racine = projet(
        "constante",
        &[("tarif.fe", "constante TVA = 20\nautre = 1\n")],
    );
    let programme = racine.join("p.fe");
    for (geste, attendu) in [
        (
            "tarif.TVA = 9",
            "« TVA » est une constante du module « tarif »",
        ),
        (
            "supprimer tarif.TVA",
            "« TVA » est une constante du module « tarif »",
        ),
        ("tarif.autre = 2\nafficher(tarif.autre)", "2"),
    ] {
        fs::write(&programme, format!("importer tarif\n{geste}\n")).unwrap();
        let fait = std::process::Command::new(env!("CARGO_BIN_EXE_feron"))
            .arg(&programme)
            .output()
            .unwrap();
        let texte = String::from_utf8_lossy(&[fait.stdout, fait.stderr].concat()).into_owned();
        assert!(texte.contains(attendu), "{geste}\n{texte}");
    }
}
