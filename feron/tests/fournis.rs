//! Modules fournis avec Feron et commande `feron paquet`.

use feron::verification::verifier as verifier_projet;
use std::fs;
use std::path::{Path, PathBuf};
use std::process::{Command, Output};

fn dossier(nom: &str) -> PathBuf {
    let dossier = Path::new(env!("CARGO_TARGET_TMPDIR"))
        .join("fournis")
        .join(nom);
    let _ = fs::remove_dir_all(&dossier);
    fs::create_dir_all(&dossier).unwrap();
    dossier
}

fn feron(ici: &Path, arguments: &[&str]) -> Output {
    Command::new(env!("CARGO_BIN_EXE_feron"))
        .args(arguments)
        .current_dir(ici)
        // Un module fourni ne doit jamais avoir besoin de Python.
        .env("FERON_PYTHON", "python-absent")
        .output()
        .unwrap()
}

fn lue(octets: &[u8]) -> String {
    String::from_utf8_lossy(octets).replace("\r\n", "\n")
}

#[track_caller]
fn reussit(ici: &Path, arguments: &[&str]) -> String {
    let sortie = feron(ici, arguments);
    let texte = lue(&sortie.stdout);
    assert!(sortie.status.success(), "{texte}{}", lue(&sortie.stderr));
    texte
}

#[track_caller]
fn echoue(ici: &Path, arguments: &[&str], extrait: &str) {
    let sortie = feron(ici, arguments);
    let texte = lue(&sortie.stderr);
    assert_eq!(sortie.status.code(), Some(1), "{texte}");
    assert!(texte.contains(extrait), "{texte}");
}

#[track_caller]
fn donne(source: &str, attendu: &str) {
    let mut sortie = Vec::new();
    let resultat = feron::executer(source, &mut sortie);
    let sortie = lue(&sortie);
    if let Err(e) = resultat {
        panic!("{sortie}{}", e.afficher(source, "essai"));
    }
    assert_eq!(sortie.trim_end(), attendu.trim(), "{source}");
}

#[track_caller]
fn refuse(source: &str, extrait: &str) {
    let e = feron::executer(source, &mut Vec::new())
        .map(drop)
        .expect_err(source);
    let texte = e.afficher(source, "essai");
    assert!(texte.contains(extrait), "{texte}");
}

#[test]
fn les_dates() {
    donne(
        r#"
depuis dates importer Date, lire
noël = Date(2026, 12, 25)
afficher(noël, noël.jour_semaine, noël.en_chiffres())
afficher(noël.en_lettres(), "|", (noël + 7).en_lettres())
afficher(noël - lire("22/12/2026"), noël - 25, [noël])
afficher(lire("2024-01-31").plus_mois(1), lire("2024-03-31").plus_mois(-13))
afficher(noël > Date(2026, 1, 1), noël == Date(2026, 12, 25), noël == 3, noël >= noël)
afficher(trier([noël, Date(1970, 1, 1), Date(1969, 12, 31)]))
"#,
        "2026-12-25 vendredi 25/12/2026\n\
         vendredi 25 décembre 2026 | vendredi 1er janvier 2027\n\
         3 2026-11-30 [Date(2026, 12, 25)]\n\
         2024-02-29 2023-02-28\n\
         vrai vrai faux vrai\n\
         [Date(1969, 12, 31), Date(1970, 1, 1), Date(2026, 12, 25)]",
    );
    // Chaque jour suit le précédent, sur quatre siècles.
    donne(
        r#"
importer dates
d = dates.Date(1899, 12, 30)
fautes = 0
pour i dans intervalle(0, 150000, 7):
    x = d + i
    si x - d != i:
        fautes += 1
afficher(fautes, d + 146097)
"#,
        "0 2299-12-30",
    );
    refuse(
        "importer dates\ndates.Date(2026, 2, 29)",
        "février 2026 n'a pas de jour 29",
    );
    refuse(
        "importer dates\ndates.lire(\"demain\")",
        "n'est pas une date",
    );
}

#[test]
fn l_horloge() {
    donne(
        "importer dates\nh = dates.horloge()\nj = dates.aujourd_hui()\nafficher(longueur(h), j.année >= 2026, longueur(dates.heure()), dates.secondes() > 1.7e9)",
        "6 vrai 5 vrai",
    );
}

#[test]
fn le_hasard() {
    donne(
        r#"
importer hasard
hasard.graine(7)
a = [hasard.nombre(1, 6) pour i dans intervalle(600)]
hasard.graine(7)
afficher(a == [hasard.nombre(1, 6) pour i dans intervalle(600)])
afficher(minimum(a), maximum(a))
afficher(trier(hasard.mélanger([3, 1, 2])), longueur(hasard.tirer("abcdef", 3)))
afficher(hasard.choisir([5]), 0 <= hasard.fraction() et hasard.fraction() < 1)
afficher(hasard.nombre(4, 4), type(hasard.nombre(-9223372036854775807, 9223372036854775807)))
"#,
        "vrai\n1 6\n[1, 2, 3] 3\n5 vrai\n4 entier",
    );
    refuse("importer hasard\nhasard.nombre(3, 1)", "le plus petit");
    refuse("importer hasard\nhasard.choisir([])", "collection vide");
}

#[test]
fn les_maths() {
    donne(
        r#"
depuis maths importer *
"#
        .replace("*", "racine, pi, moyenne, médiane, écart_type, factorielle, logarithme, plancher, plafond, pgcd, cosinus")
        .trim_start(),
        "",
    );
    donne(
        r#"
importer maths comme m
afficher(m.racine(16), m.plancher(-2.5), m.plafond(2.1), m.pgcd(84, -36), m.factorielle(5))
afficher(m.logarithme(1000, 10), m.logarithme(8, 2), m.logarithme(m.e), m.cosinus(0))
afficher(m.moyenne([10, 14]), m.médiane([5, 1, 3]), m.médiane([4, 1, 3, 2]), m.écart_type([2, 4, 4, 4, 5, 5, 7, 9]))
"#,
        "4.0 -3 3 12 120\n3.0 3.0 1.0 1.0\n12.0 3 2.5 2.0",
    );
    refuse("importer maths\nmaths.racine(-1)", "racine carrée");
    refuse("importer maths\nmaths.logarithme(0)", "pas de résultat");
    refuse("importer maths\nmaths.pgcd(1)", "maths.pgcd()");
}

#[test]
fn le_json() {
    donne(
        r#"
depuis données importer lire_json, écrire_json
v = lire_json('{"nom": "Awa\\n\\u00e9 \\ud83d\\ude00", "notes": [12, 1.5, -3e2], "vide": {}, "x": null, "ok": true}')
afficher(v["nom"], v["notes"], v["vide"], v["x"], v["ok"])
afficher(lire_json(écrire_json(v)) == v)
afficher(écrire_json({"a": [1, 2.0, faux, rien], 3: ("é\"",), "z": []}))
afficher(écrire_json({"a": [1], "b": {}}, retrait=2))
"#,
        "Awa\né 😀 [12, 1.5, -300.0] {} rien vrai\nvrai\n\
         {\"a\": [1, 2.0, false, null], \"3\": [\"é\\\"\"], \"z\": []}\n\
         {\n  \"a\": [\n    1\n  ],\n  \"b\": {}\n}",
    );
    for (json, extrait) in [
        ("[1,\\n 2", "ligne 2 : la fin du texte à la place de"),
        ("{'a': 1}", "une clé entre guillemets"),
        ("[01]", "« 1 » à la place de"),
        ("99999999999999999999", "trop grand"),
        ("1 2", "la fin du texte"),
        ("", "une valeur"),
    ] {
        let source = format!("importer données\ndonnées.lire_json(\"{json}\")");
        refuse(&source, extrait);
    }
    let profond = "[".repeat(5000);
    refuse(
        &format!("importer données\ndonnées.lire_json(\"{profond}\")"),
        "trop imbriqué",
    );
    refuse(
        "importer données\nl = []\nl.ajouter(l)\ndonnées.écrire_json(l)",
        "trop imbriquées",
    );
    refuse(
        "importer données\ndonnées.écrire_json(afficher)",
        "ne s'écrit pas en JSON",
    );
}

#[test]
fn le_csv() {
    donne(
        r#"
depuis données importer lire_csv, écrire_csv
t = "nom;note\nAwa;12\n\"Koffi; dit \"\"K\"\"\";\n"
l = lire_csv(t, séparateur=";")
afficher(l)
afficher(écrire_csv(l, séparateur=";") == t)
afficher(écrire_csv([{"a": 1, "b": rien}, {"b": "x,y", "a": 2.5}]), fin="")
afficher(lire_csv(""), lire_csv("a,b\n"))
"#,
        "[{\"nom\": \"Awa\", \"note\": \"12\"}, {\"nom\": \"Koffi; dit \\\"K\\\"\", \"note\": \"\"}]\n\
         vrai\na,b\n1,\n2.5,\"x,y\"\n[] []",
    );
    refuse(
        "importer données\ndonnées.lire_csv(\"a,b\\n1,2\\n3\")",
        "ligne 3 du CSV",
    );
    refuse(
        "importer données\ndonnées.lire_csv(\"a\\n\\\"b\")",
        "guillemet",
    );
    refuse(
        "importer données\ndonnées.écrire_csv([{\"a\": 1}, {\"b\": 1}])",
        "la ligne 2",
    );
}

#[test]
fn les_fichiers() {
    let ici = dossier("fichiers");
    let programme = r#"
importer fichiers
fichiers.écrire("a.txt", "un\ndeux\n")
fichiers.ajouter("a.txt", "é")
afficher(fichiers.lignes("a.txt"), fichiers.taille("a.txt"), fichiers.lire("a.txt") == "un\ndeux\né")
fichiers.créer_dossier("d/e")
fichiers.copier("a.txt", "d/b.txt")
fichiers.renommer("a.txt", "c.txt")
afficher(fichiers.lister("."), fichiers.existe("a.txt"), fichiers.est_dossier("d"))
essayer:
    fichiers.effacer("d")
sauf ErreurFichier comme e:
    afficher(e)
essayer:
    fichiers.copier("c.txt", "d/b.txt")
sauf ErreurFichier comme e:
    afficher(e)
fichiers.effacer("c.txt")
fichiers.effacer("d/b.txt")
fichiers.effacer("d/e")
fichiers.effacer("d")
fichiers.lire("a.txt")
"#;
    fs::write(ici.join("essai.fe"), programme).unwrap();
    let sortie = feron(&ici, &["essai.fe"]);
    assert_eq!(
        lue(&sortie.stdout),
        "[\"un\", \"deux\", \"é\"] 10 vrai\n[\"c.txt\", \"d\", \"essai.fe\"] faux vrai\n\
         impossible d'effacer « d » : le dossier n'est pas vide\n« d/b.txt » existe déjà\n"
    );
    let erreur = lue(&sortie.stderr);
    assert!(
        erreur.contains("impossible de lire « a.txt » : il n'existe pas"),
        "{erreur}"
    );
    assert!(erreur.contains("essai.fe, ligne 22"), "{erreur}");
}

/// Tous les octets possibles, dont ceux qui ne forment pas un texte.
#[test]
fn les_octets() {
    let ici = dossier("octets");
    let programme = r#"
importer fichiers
fonction essai(action):
    essayer:
        action()
    sauf Erreur comme e:
        afficher(e)
tous = liste(intervalle(256))
fichiers.écrire_octets("a", tous)
fichiers.ajouter_octets("a", (13, 10, 0))
afficher(fichiers.taille("a"), fichiers.lire_octets("a") == tous + [13, 10, 0])
afficher(fichiers.lire_octets("a", 254), fichiers.lire_octets("a", 1, 2), fichiers.lire_octets("a", 5, 0))
afficher(fichiers.lire_octets("a", 259), fichiers.lire_octets("a", 9999999, 4))
# Par morceaux, rien ne se perd ni ne se répète.
position, morceaux = 0, []
tant que vrai:
    morceau = fichiers.lire_octets("a", position, 100)
    si non morceau:
        arrêter
    position += longueur(morceau)
    morceaux.ajouter(longueur(morceau))
afficher(morceaux)
essai(fonction(): fichiers.écrire_octets("a", [1, 256]))
essai(fonction(): fichiers.écrire_octets("a", [-1]))
essai(fonction(): fichiers.ajouter_octets("a", [1, 2.0]))
essai(fonction(): fichiers.ajouter_octets("a", [vrai]))
essai(fonction(): fichiers.écrire_octets("a", "abc"))
essai(fonction(): fichiers.écrire_octets("a", 3))
afficher(fichiers.taille("a"))
essai(fonction(): fichiers.lire_octets("a", -1))
essai(fonction(): fichiers.lire_octets("a", 0, -1))
essai(fonction(): fichiers.lire_octets("absent"))
essai(fonction(): fichiers.lire_octets("."))
fichiers.écrire_octets("a", [])
afficher(fichiers.taille("a"), fichiers.lire_octets("a"))
fichiers.écrire("t", "é")
afficher(fichiers.lire_octets("t"))
"#;
    fs::write(ici.join("essai.fe"), programme).unwrap();
    let sortie = feron(&ici, &["essai.fe"]);
    assert_eq!(lue(&sortie.stderr), "");
    let refus = "() attend des entiers de 0 à 255 ; l'élément";
    let (ecrire, ajouter) = ("fichiers.écrire_octets", "fichiers.ajouter_octets");
    let attendu = [
        "259 vrai".to_string(),
        "[254, 255, 13, 10, 0] [1, 2] []".into(),
        "[] []".into(),
        "[100, 100, 59]".into(),
        format!("{ecrire}{refus} 1 ne convient pas"),
        format!("{ecrire}{refus} 0 ne convient pas"),
        format!("{ajouter}{refus} 1 ne convient pas"),
        format!("{ajouter}{refus} 0 ne convient pas"),
    ];
    let lignes = lue(&sortie.stdout);
    let lignes: Vec<&str> = lignes.lines().collect();
    assert_eq!(lignes[..8], attendu);
    assert!(lignes[8].contains("une liste d'octets"), "{}", lignes[8]);
    // Aucune de ces fautes n'a touché le fichier.
    assert_eq!(lignes[10], "259");
    assert!(lignes[13].contains("il n'existe pas"), "{}", lignes[13]);
    assert!(lignes[14].contains("dossier"), "{}", lignes[14]);
    assert_eq!(lignes[15..], ["0 []", "[195, 169]"]);
    // Un programme isolé ne lit ni n'écrit d'octets.
    fs::write(
        ici.join("isole.fe"),
        "importer fichiers\nfichiers.lire_octets(\"a\")\n",
    )
    .unwrap();
    let sortie = feron(&ici, &["--isolé", "isole.fe"]);
    let erreur = lue(&sortie.stderr);
    assert!(erreur.contains("fichiers.lire_octets()"), "{erreur}");
    // Une liste d'octets prend plus de place que le fichier : la borne compte.
    fs::write(ici.join("gros"), vec![0; 2_000_000]).unwrap();
    let programme = "importer fichiers\nl = fichiers.lire_octets(\"gros\")\n";
    fs::write(ici.join("borne.fe"), programme).unwrap();
    assert!(feron(&ici, &["--mémoire", "64", "borne.fe"])
        .status
        .success());
    let erreur = lue(&feron(&ici, &["--mémoire", "16", "borne.fe"]).stderr);
    assert!(erreur.contains("plus de 16 Mio"), "{erreur}");
}

#[test]
fn un_module_du_projet_passe_avant() {
    let ici = dossier("priorite");
    fs::write(ici.join("hasard.fe"), "valeur = 5").unwrap();
    fs::write(
        ici.join("p.fe"),
        "importer hasard, maths\nafficher(hasard.valeur, maths.racine(4))",
    )
    .unwrap();
    assert_eq!(reussit(&ici, &["p.fe"]), "5 2.0\n");
    // Un programme peut porter le nom du module fourni qu'il importe.
    fs::write(
        ici.join("maths.fe"),
        "importer maths\nafficher(maths.pi > 3)",
    )
    .unwrap();
    assert_eq!(reussit(&ici, &["maths.fe"]), "vrai\n");
}

#[test]
fn la_verification_connait_les_modules_fournis() {
    let ici = dossier("verifier");
    let programme = "importer fichiers, dates, maths\ndepuis hasard importer nombre, choisir\nafficher(fichiers.lire, dates.Date, maths.pi, maths.racine, nombre, choisir)\nmaths.racines(4)\n";
    fs::write(ici.join("p.fe"), programme).unwrap();
    let bilan = verifier_projet(&ici, &|_| Some(Default::default())).unwrap();
    assert_eq!(bilan.fichiers, 1);
    assert_eq!(bilan.erreurs.len(), 1, "{:#?}", bilan.erreurs);
    assert!(bilan.erreurs[0].contains("vouliez-vous écrire « racine »"));
}

#[test]
fn les_paquets() {
    let ici = dossier("paquets");
    reussit(&ici, &["paquet", "nouveau", "formes"]);
    reussit(&ici, &["paquet", "nouveau", "geo"]);
    let formes = "nom = formes\nversion = 1.2\ndescription = Des aires.\ndépend = geo ../geo\n";
    fs::write(ici.join("formes/paquet.txt"), formes).unwrap();
    fs::write(
        ici.join("formes/aires.fe"),
        "importer geo\nfonction carré(c):\n    afficher(geo.saluer(\"carré\"))\n    retourner c * c\n",
    )
    .unwrap();
    fs::create_dir_all(ici.join("projet/sous")).unwrap();
    let projet = ici.join("projet");
    fs::write(projet.join("dependances.txt"), "").unwrap();
    let programme = "depuis formes.aires importer carré\nafficher(carré(3))\n";
    fs::write(projet.join("p.fe"), programme).unwrap();
    fs::write(projet.join("sous/p.fe"), programme).unwrap();

    let sortie = reussit(&projet, &["paquet", "ajouter", "../formes"]);
    assert!(sortie.contains("importer formes"), "{sortie}");
    for fichier in ["p.fe", "sous/p.fe"] {
        assert_eq!(reussit(&projet, &[fichier]), "Bonjour, carré !\n9\n");
    }
    assert_eq!(
        reussit(&projet, &["paquet"]),
        "formes 1.2 : Des aires.\n  ../formes\n"
    );
    let bilan = verifier_projet(&projet, &|_| Some(Default::default())).unwrap();
    assert!(bilan.erreurs.is_empty(), "{:#?}", bilan.erreurs);

    // La liste suffit pour tout retrouver, sans Python.
    fs::remove_dir_all(projet.join("paquets")).unwrap();
    let sortie = reussit(&projet, &["installer"]);
    assert!(
        sortie.contains("Paquets installés : formes, geo"),
        "{sortie}"
    );
    assert_eq!(fs::read_dir(projet.join("paquets")).unwrap().count(), 2);

    // Un échec laisse tout en place.
    fs::write(ici.join("geo/paquet.txt"), "nom = autre\n").unwrap();
    echoue(&projet, &["installer"], "contient le paquet « autre »");
    assert_eq!(reussit(&projet, &["p.fe"]), "Bonjour, carré !\n9\n");

    // Le paquet dont « formes » avait besoin part avec lui.
    reussit(&projet, &["paquet", "retirer", "formes"]);
    assert_eq!(fs::read_dir(projet.join("paquets")).unwrap().count(), 0);
    echoue(&projet, &["p.fe"], "« formes.aires » est introuvable");

    echoue(&projet, &["paquet", "ajouter", "../absent"], "n'existe pas");
    echoue(&projet, &["paquet", "ajouter", "sous"], "paquet.txt");
    echoue(
        &projet,
        &["paquet", "retirer", "absent"],
        "pas dans la liste",
    );
    echoue(&projet, &["paquet", "nouveau", "dates"], "déjà un module");
    echoue(&projet, &["paquet", "nouveau", "../x y"], "nom de paquet");
    assert_eq!(feron(&projet, &["paquet", "quoi"]).status.code(), Some(2));
}

#[test]
fn un_paquet_dans_un_depot_git() {
    let ici = dossier("git");
    let git = |arguments: &[&str]| {
        let fait = Command::new("git")
            .args([
                "-c",
                "user.name=Essai",
                "-c",
                "user.email=essai@exemple.org",
            ])
            .args(["-c", "commit.gpgsign=false", "-C"])
            .arg(ici.join("geo"))
            .args(arguments)
            .output();
        fait.unwrap().status.success()
    };
    reussit(&ici, &["paquet", "nouveau", "geo"]);
    fs::write(ici.join("geo/__init__.fe"), "version = 1\n").unwrap();
    assert!(git(&["init", "-q"]) && git(&["add", "."]) && git(&["commit", "-qm", "un"]));
    assert!(git(&["tag", "v1"]));
    fs::write(ici.join("geo/__init__.fe"), "version = 2\n").unwrap();
    assert!(git(&["commit", "-qam", "deux"]));

    let projet = ici.join("projet");
    fs::create_dir_all(&projet).unwrap();
    fs::write(projet.join("dependances.txt"), "").unwrap();
    fs::write(projet.join("p.fe"), "importer geo\nafficher(geo.version)\n").unwrap();
    let chemin = ici.join("geo").display().to_string().replace('\\', "/");
    let adresse = format!("file:///{}", chemin.trim_start_matches('/'));
    reussit(&projet, &["paquet", "ajouter", &adresse, "v1"]);
    assert_eq!(reussit(&projet, &["p.fe"]), "1\n");
    reussit(&projet, &["paquet", "ajouter", &adresse]);
    assert_eq!(reussit(&projet, &["p.fe"]), "2\n");

    // La liste garde la version exacte : une nouvelle version ne change rien.
    fs::write(ici.join("geo/__init__.fe"), "version = 3\n").unwrap();
    assert!(git(&["commit", "-qam", "trois"]));
    fs::remove_dir_all(projet.join("paquets")).unwrap();
    reussit(&projet, &["installer"]);
    assert_eq!(reussit(&projet, &["p.fe"]), "2\n");
    assert!(!projet.join("paquets/geo/.git").exists());
    echoue(
        &projet,
        &["paquet", "ajouter", &adresse, "v9"],
        "pas de version « v9 »",
    );
}

#[test]
fn les_motifs() {
    donne(
        r#"
importer motifs
t = motifs.chercher(r"(?<jour>\d+)/(\d+)", "été : 12/03")
afficher(t, t.début, t.fin, t.groupes, t.noms, t.avant)
afficher(motifs.chercher("x", "abc"), motifs.chercher("a", "aba", 1).début, motifs.chercher("a", "a", 9))
afficher([t.début pour t dans motifs.tous("", "é😀")])
afficher(motifs.remplacer("é+", "caféé, thé", "e"), motifs.remplacer(r"\d", "a1", fonction(t): f"<{t}>"))
afficher(motifs.séparer(r"[,;]\s*", "a, b;c"), motifs.séparer("x*", "abxxc"), motifs.séparer(",", ""))
afficher(motifs.correspondre("a|ab", "ab"), motifs.correspondre("a", "ab"))
afficher(motifs.chercher(motifs.échapper("[1+1]"), "x[1+1]").début)
"#,
        "12/03 6 11 (\"12\", \"03\") {\"jour\": \"12\"} été : \nrien 2 rien\n[0, 1, 2]\ncafe, the a<1>\n[\"a\", \"b\", \"c\"] [\"ab\", \"c\"] [\"\"]\nab rien\n1\n",
    );
    refuse(
        "importer motifs\nmotifs.tous(\"(a\", \"a\")",
        "au caractère 1",
    );
    refuse("importer motifs\nmotifs.tous(\"a\", 3)", "un texte");
}

/// Les règles viennent du système : les mêmes réponses sont attendues partout.
/// Seule la commande y a accès, pas `feron::executer`.
#[test]
fn les_fuseaux() {
    let ici = dossier("fuseaux");
    let donne = |source: &str, attendu: &str| {
        std::fs::write(ici.join("p.fe"), source).unwrap();
        assert_eq!(reussit(&ici, &["p.fe"]).trim_end(), attendu);
    };
    donne(
        r#"
importer dates
depuis dates importer Moment, décalage, depuis_fuseau, vers_fuseau
hiver, été = Moment(2026, 1, 15, 12), Moment(2026, 7, 15, 12)
pour nom dans ["UTC", "Africa/Douala", "Europe/Paris", "Europe/Dublin", "America/New_York", "America/St_Johns", "Asia/Kolkata", "Asia/Kathmandu", "Pacific/Auckland"]:
    afficher(nom, décalage(nom, hiver), décalage(nom, été))
# Bien après le dernier changement écrit dans les fichiers du système.
afficher(décalage("Europe/Paris", Moment(2060, 1, 15)), décalage("Europe/Paris", Moment(2060, 7, 15)))
# La seconde exacte du changement, à Paris et à New York.
afficher(vers_fuseau(Moment(2026, 3, 29, 0, 59, 59), "Europe/Paris"), vers_fuseau(Moment(2026, 3, 29, 1), "Europe/Paris"))
afficher(vers_fuseau(Moment(2026, 11, 1, 5, 59, 59), "America/New_York"), vers_fuseau(Moment(2026, 11, 1, 6), "America/New_York"))
# Une réunion à Douala, lue à Tokyo.
réunion = depuis_fuseau(Moment(2026, 12, 24, 15), "Africa/Douala")
afficher(réunion, vers_fuseau(réunion, "Asia/Tokyo"))
# Une heure qui passe deux fois, une autre qui n'existe pas.
double = Moment(2026, 10, 25, 2, 30)
afficher(depuis_fuseau(double, "Europe/Paris"), depuis_fuseau(double, "Europe/Paris", seconde_fois=vrai))
essayer:
    depuis_fuseau(Moment(2026, 3, 29, 2, 30), "Europe/Paris")
sauf ErreurValeur comme e:
    afficher(e)
# Aller et retour, heure par heure, autour des deux changements.
pour départ dans [Moment(2026, 3, 27), Moment(2026, 10, 23)]:
    pour n dans intervalle(120):
        u = départ.plus(heures=n)
        local = vers_fuseau(u, "Europe/Paris")
        si u pas dans [depuis_fuseau(local, "Europe/Paris"), depuis_fuseau(local, "Europe/Paris", seconde_fois=vrai)]:
            afficher("perdu", u)
écart = dates.maintenant_dans("Africa/Douala") - dates.maintenant_universel()
afficher(absolu(écart.secondes - 3600) <= 1)
"#,
        "\
UTC 00:00:00 00:00:00
Africa/Douala 01:00:00 01:00:00
Europe/Paris 01:00:00 02:00:00
Europe/Dublin 00:00:00 01:00:00
America/New_York -05:00:00 -04:00:00
America/St_Johns -03:30:00 -02:30:00
Asia/Kolkata 05:30:00 05:30:00
Asia/Kathmandu 05:45:00 05:45:00
Pacific/Auckland 13:00:00 12:00:00
01:00:00 02:00:00
2026-03-29 01:59:59 2026-03-29 03:00:00
2026-11-01 01:59:59 2026-11-01 01:00:00
2026-12-24 14:00:00 2026-12-24 23:00:00
2026-10-25 00:30:00 2026-10-25 01:30:00
« 2026-03-29 02:30:00 » n'existe pas dans le fuseau Europe/Paris : l'heure y change
vrai",
    );
    for nom in [
        "Douala",
        "Europe/Pari",
        "../../etc/passwd",
        "",
        "GMT+5",
        "Europe",
    ] {
        let programme = format!("importer dates\ndates.maintenant_dans(\"{nom}\")");
        std::fs::write(ici.join("p.fe"), programme).unwrap();
        echoue(&ici, &["p.fe"], "est inconnu de cet ordinateur");
    }
    // Une tâche sur un autre cœur les connaît aussi.
    donne(
        "importer dates, parallèle\nm = dates.Moment(2026, 7, 1)\nafficher(parallèle.appliquer(fonction(n): texte(dates.décalage(n, m)), [\"Europe/Paris\", \"Asia/Tokyo\"], cœurs=2))",
        "[\"02:00:00\", \"09:00:00\"]",
    );
}

#[test]
fn moments_et_durees() {
    donne(
        "\
importer dates
m = dates.Moment(2026, 12, 31, 23, 30)
afficher(m, m.en_lettres(), m.année, m.date)
suite = m + dates.Durée(heures=1)
afficher(suite, suite - m, m - suite, suite > m, suite - dates.Durée(heures=1) == m)
afficher(m.plus(jours=59, secondes=-1), [m])
afficher(dates.depuis_secondes(0), dates.depuis_secondes(-1), dates.depuis_secondes(1.9))
afficher(dates.lire_moment(\"2026-12-23 14:05\"), dates.lire_moment(\"2026-12-23T14:05:07\"))
d = dates.Durée(jours=1, heures=2, minutes=30)
afficher(d, d.heures, d.minutes, d * 2, -d, d + d == d * 2, d <= d)
afficher(dates.maintenant() >= dates.lire_moment(\"1970-01-01 00:00\"))
",
        "\
2026-12-31 23:30:00 jeudi 31 décembre 2026 à 23:30 2026 2026-12-31
2027-01-01 00:30:00 01:00:00 -01:00:00 vrai vrai
2027-02-28 23:29:59 [Moment(2026, 12, 31, 23, 30, 0)]
1970-01-01 00:00:00 1969-12-31 23:59:59 1970-01-01 00:00:01
2026-12-23 14:05:00 2026-12-23 14:05:07
1 j 02:30:00 26.5 1590.0 2 j 05:00:00 -1 j 02:30:00 vrai vrai
vrai",
    );
    refuse("importer dates\ndates.Moment(2026, 1, 1, 24)", "de 0 à 23");
    refuse(
        "importer dates\ndates.lire_moment(\"2026-12-23 14:05+01:00\")",
        "n'est pas un moment",
    );
    refuse(
        "importer dates\ndates.lire_moment(\"demain\")",
        "n'est pas un moment",
    );
}

#[test]
fn ensembles() {
    donne(
        "\
importer Ensemble depuis ensembles
a, b = Ensemble([3, 1, 3, 2]), Ensemble([2, 4])
afficher(a, longueur(a), 1 dans a, 4 dans a)
afficher(a | b, a & b, a - b, a ^ b)
afficher(a == Ensemble([1, 2, 3]), a == [1, 2, 3], Ensemble([1]) <= a, a < a, a <= a, a > Ensemble([1]))
a.ajouter(9)
a.retirer(3)
a.retirer(100)
afficher([v pour v dans a], a.copier() == a, booléen(Ensemble()))
afficher(a.union([7]), a.sans([1]), a.commun((9, 2)))
",
        "\
Ensemble([3, 1, 2]) 3 vrai faux
Ensemble([3, 1, 2, 4]) Ensemble([2]) Ensemble([3, 1]) Ensemble([3, 1, 4])
vrai faux vrai faux vrai vrai
[1, 2, 9] vrai faux
Ensemble([1, 2, 9, 7]) Ensemble([2, 9]) Ensemble([2, 9])",
    );
}

#[test]
fn textes_accentues() {
    donne(
        "\
importer textes
afficher(\"e\\u{301}\" == \"é\", textes.normaliser(\"e\\u{301}\") == \"é\", longueur(textes.décomposer(\"é\")))
afficher(textes.sans_accents(\"Où est le cœur ?\"), textes.se_ressemblent(\" Élève\", \"eleve\"))
afficher(trier([\"zèbre\", \"école\", \"Eau\", \"facile\", \"cote\", \"côte\"], clé=textes.clé_de_tri))
",
        "\
faux vrai 2
Ou est le coeur ? vrai
[\"cote\", \"côte\", \"Eau\", \"école\", \"facile\", \"zèbre\"]",
    );
}

#[test]
fn chemins() {
    donne(
        "\
importer chemins
afficher(chemins.joindre(\"photos\", \"2026\", \"mer.jpg\"), chemins.joindre(\"a\", \"/b\", \"../c\"))
pour c dans [\"a/./b//c/../d\", \"../x/..\", \"/..\", \"\", \"a/..\"]:
    afficher(chemins.simplifier(c))
afficher(chemins.nom(\"photos/mer.tar.gz\"), chemins.extension(\"photos/mer.tar.gz\"), [chemins.extension(\".git\"), chemins.extension(\"a.b/c\")])
afficher(chemins.parent_de(\"photos/mer.jpg\"), chemins.parent_de(\"mer.jpg\"), chemins.parent_de(\"/\"))
afficher(chemins.changer_extension(\"a/b.txt\", \"md\"), chemins.changer_extension(\"a/b\", \".md\"), chemins.changer_extension(\"b.txt\", \"\"))
afficher(chemins.relatif(\"/a/b/c\", \"/a/d\"), chemins.relatif(\"x/y\"), chemins.relatif(\"x\", \"x\"), chemins.est_absolu(chemins.absolu(\"x\")))
",
        "\
photos/2026/mer.jpg /c
a/b/d
..
/
.
.
mer.tar.gz .gz [\"\", \"\"]
photos . /
a/b.md a/b.md b
../b/c x/y . vrai",
    );
    if cfg!(windows) {
        donne(
            "\
importer chemins
afficher(chemins.joindre(\"C:\\\\Users\", \"awa\\\\notes.txt\"), chemins.relatif(\"C:/A/b\", \"c:/a\"), chemins.parent_de(\"C:/\"))",
            "C:/Users/awa/notes.txt b C:/",
        );
    }
}

#[test]
fn parcourir_un_dossier() {
    let ici = dossier("parcourir");
    fs::create_dir_all(ici.join("d/b/c")).unwrap();
    for nom in ["d/z.txt", "d/b/a.txt", "d/b/c/e.txt"] {
        fs::write(ici.join(nom), "x").unwrap();
    }
    fs::write(
        ici.join("p.fe"),
        "importer fichiers, dates\nafficher(fichiers.parcourir(\"d\"))\nâge = dates.secondes() - fichiers.modifié(\"d/z.txt\")\nafficher(-5 < âge et âge < 600)\n",
    )
    .unwrap();
    assert_eq!(
        reussit(&ici, &["p.fe"]),
        "[\"b/a.txt\", \"b/c/e.txt\", \"z.txt\"]\nvrai\n"
    );
    echoue(&ici, &["--isolé", "p.fe"], "isolé");
}
