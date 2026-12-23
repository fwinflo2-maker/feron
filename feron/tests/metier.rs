//! Nombre exact, fiches, module « métier » et extension `.fe`.

use std::path::{Path, PathBuf};
use std::process::{Command, Output};

fn dossier(nom: &str) -> PathBuf {
    let ici = Path::new(env!("CARGO_TARGET_TMPDIR")).join(format!("metier-{nom}"));
    let _ = std::fs::remove_dir_all(&ici);
    std::fs::create_dir_all(&ici).unwrap();
    ici
}

fn lancer(ici: &Path, arguments: &[&str]) -> Output {
    let mut commande = Command::new(env!("CARGO_BIN_EXE_feron"));
    commande.current_dir(ici).args(arguments);
    commande
        .env("FERON_PYTHON", "python-absent")
        .output()
        .unwrap()
}

/// Exécute un programme et renvoie ce qu'il affiche.
fn sortie(nom: &str, programme: &str) -> String {
    let ici = dossier(nom);
    std::fs::write(ici.join("p.fe"), programme).unwrap();
    let s = lancer(&ici, &["p.fe"]);
    let erreurs = String::from_utf8_lossy(&s.stderr).into_owned();
    assert!(s.status.success(), "{nom} : {erreurs}");
    String::from_utf8(s.stdout).unwrap().replace("\r\n", "\n")
}

/// Vérifie que chaque expression est refusée avec un message qui contient ces mots.
fn refuse(nom: &str, debut: &str, cas: &[(&str, &str)]) {
    let mut programme = debut.to_string();
    for (expression, _) in cas {
        programme += &format!(
            "essayer:\n    afficher(\"ACCEPTÉ\", {expression})\nrattraper comme e:\n    afficher(e)\n"
        );
    }
    let s = sortie(nom, &programme);
    let lignes: Vec<&str> = s.lines().collect();
    assert_eq!(lignes.len(), cas.len(), "{s}");
    for (ligne, (expression, mots)) in lignes.iter().zip(cas) {
        assert!(
            ligne.contains(mots) && !ligne.contains("ACCEPTÉ"),
            "{expression} : {ligne}"
        );
    }
}

#[test]
fn le_nombre_exact_calcule_juste() {
    let s = sortie(
        "exact",
        r#"afficher(exact("0.1") + exact("0.2") == exact("0.3"), 0.1 + 0.2 == 0.3)
afficher(exact("19.99") * 3, 10 - exact("0.01"), exact(10) / 4, -exact("7.5") // 2, exact("7.5") % 2, exact("1.05") ** 2)
afficher(type(exact(1)), exact("2.0") == 2, exact("0.5") == 0.5, exact("0.1") == 0.1, 1 < exact("1.5"))
afficher({exact("2.00"): "a", exact("0.10"): "b"}[2], {exact("0.10"): "b"}[exact("0.1")])
afficher(f"{exact('1234567.895'):,.2f}", f"{exact('0.256'):.1%}", f"{exact('-3.10'):>8}")
afficher(somme([exact("1.10"), 2]), maximum([exact("1.5"), 1]), absolu(exact("-2.50")), entier(exact("3.99")), décimal(exact("0.5")))
afficher([arrondir(exact("2.5"), 0, m) pour m dans ["commercial", "bancaire", "inférieur", "supérieur", "tronqué"]])
prix: exact = exact("12.50")
afficher(prix, [prix], exact("99999999999999999999999999999999999999"))
"#,
    );
    let attendu = "vrai faux\n59.97 9.99 2.5 -4 1.5 1.1025\nexact vrai vrai faux vrai\na b\n1,234,567.90 25.6%    -3.10\n3.10 1.5 2.50 3 0.5\n[3, 2, 2, 3, 2]\n12.50 [12.50] 99999999999999999999999999999999999999\n";
    assert_eq!(s, attendu);
}

#[test]
fn le_nombre_exact_refuse_plutot_que_d_arrondir() {
    refuse(
        "exact-refus",
        "",
        &[
            ("exact(0.1)", "approché"),
            ("exact(\"1,5\")", "n'est pas un nombre exact"),
            ("exact(1) + 0.5", "ne mélange pas"),
            ("exact(1) < 0.5", "ne compare pas"),
            ("exact(1) / 3", "ne tombe pas juste"),
            ("exact(1) / 0", "division par zéro"),
            ("exact(\"9\" * 38) + 1", "trop grand"),
            ("exact(\"9\" * 39)", "trop grand"),
            ("exact(\"0.\" + \"0\" * 28 + \"1\")", "trop de décimales"),
            ("exact(2) ** -1", "exposant"),
            ("somme([exact(1), 0.5])", "ne mélange pas"),
            ("arrondir(exact(1), 2, \"haut\")", "arrondi inconnu"),
            ("arrondir(1.5, 0, \"bancaire\")", "un nombre exact"),
        ],
    );
}

const FICHES: &str = r#"fiche Ligne:
    "Une ligne de facture."
    produit: texte
    quantité: entier
    prix: exact
    note: texte = rien
    exige quantité > 0, "la quantité est positive"
    toujours total = quantité * prix
    toujours étiquette = f"{produit} : {total}"

fiche Facture:
    lignes: liste[Ligne] = []

    fonction résumé(soi):
        renvoyer f"{longueur(soi.lignes)} ligne"

riz = Ligne("riz", 2, prix=exact("9.50"))
"#;

#[test]
fn une_fiche_est_une_classe_de_donnees() {
    let programme = format!(
        "{FICHES}{}",
        r#"afficher(riz)
afficher(riz.total, riz.étiquette, riz.note, Facture([riz]).résumé())
afficher(riz == Ligne("riz", 2, exact("9.5")), riz == Ligne("riz", 3, exact("9.5")), riz == 3)
afficher(riz.avec(quantité=3).total, riz.total)
Facture().lignes.ajouter(riz)
afficher(Facture().lignes, Facture([riz]))
fiche = 3
afficher(fiche)
"#
    );
    let attendu = "Ligne(produit=\"riz\", quantité=2, prix=9.50, note=rien)\n19.00 riz : 19.00 rien 1 ligne\nvrai faux faux\n28.50 19.00\n[] Facture(lignes=[Ligne(produit=\"riz\", quantité=2, prix=9.50, note=rien)])\n3\n";
    assert_eq!(sortie("fiche", &programme), attendu);
}

#[test]
fn une_fiche_verifie_ses_champs() {
    refuse(
        "fiche-refus",
        FICHES,
        &[
            ("Ligne(\"riz\", 0, exact(1))", "la quantité est positive"),
            ("Ligne(\"riz\", \"2\", exact(1))", "entier"),
            ("Ligne(\"riz\", 2, 9.5)", "exact"),
            ("Ligne(\"riz\")", "quantité"),
            ("riz.avec(quantité=-1)", "la quantité est positive"),
            ("riz.avec(remise=2)", "remise"),
        ],
    );
    for (nom, programme, mots) in [
        ("vide", "fiche A:\n    \"doc\"\n", "au moins un champ"),
        (
            "ordre",
            "fiche A:\n    a: entier = 1\n    b: entier\n",
            "« b »",
        ),
        (
            "ligne",
            "fiche A:\n    a: entier\n    afficher(1)\n",
            "pas sa place",
        ),
        (
            "calcul",
            "fiche A:\n    a: entier\n    toujours b\n",
            "valeur calculée",
        ),
        (
            "changer",
            "fiche A:\n    a: entier\nx = A(1)\nx.a = 2\n",
            "« a »",
        ),
    ] {
        let ici = dossier(&format!("fiche-{nom}"));
        std::fs::write(ici.join("p.fe"), programme).unwrap();
        let s = lancer(&ici, &["p.fe"]);
        let erreurs = String::from_utf8_lossy(&s.stderr).into_owned();
        assert!(
            !s.status.success() && erreurs.contains(mots),
            "{nom} : {erreurs}"
        );
    }
}

#[test]
fn montants_repartitions_et_zones() {
    let s = sortie(
        "module",
        r#"depuis métier importer Format, Montant, diviser, limiter, répartir, zone_groupe, zone_nombre, zone_texte
afficher(diviser(10, 3, 2), répartir(100, [1, 1, 1]), répartir(exact("-0.05"), [1, 1]), répartir(10, [0, 1]), limiter("12.5", 6, 2))
m = Montant("19.99", "EUR")
afficher(m + Montant(1, "EUR"), m * 3, m > Montant(5, "EUR"), m.converti("655.957", "XAF", 0), m.réparti([2, 1]))
f = Format([zone_texte("code", 5), zone_nombre("prix", 7, 2, vrai), zone_groupe("notes", [zone_nombre("n", 2)], 3)])
ligne = f.écrire({"code": "RIZ", "prix": exact("-12.5"), "notes": [{"n": 1}, {"n": 2}, {"n": 3}]})
afficher(f"[{ligne}]", f.positions())
afficher(f.lire(ligne), f.écrire(f.lire(ligne)) == ligne)
"#,
    );
    assert!(s.starts_with("3.33 [33.34, 33.33, 33.33] [-0.02, -0.03] [0.00, 10.00] 12.50\n20.99 EUR 59.97 EUR vrai 13113 XAF"), "{s}");
    assert!(
        s.contains("[RIZ  -0001250010203]")
            && s.contains("\"prix\": -12.50")
            && s.ends_with("vrai\n"),
        "{s}"
    );
    refuse(
        "module-refus",
        "depuis métier importer Format, Montant, limiter, répartir, zone_nombre, zone_texte\nm = Montant(1, \"EUR\")\nf = Format([zone_texte(\"code\", 3), zone_nombre(\"n\", 3)])\n",
        &[
            ("m + Montant(1, \"XAF\")", "demande un taux"),
            ("m + 1", "un autre montant"),
            ("limiter(\"1.234\", 6, 2)", "plus de 2 décimales"),
            ("limiter(12345, 6, 2)", "dépasse 4 chiffres"),
            ("répartir(1, [0])", "parts positives"),
            ("répartir(exact(\"1.001\"), [1])", "arrondissez-le"),
            ("f.lire(\"abc\")", "3 caractères au lieu de 6"),
            ("f.lire(\"abc1x3\")", "« n »"),
            ("f.écrire({\"code\": \"abcd\", \"n\": 1})", "ne tient pas"),
            ("f.écrire({\"code\": \"abc\", \"n\": 1000})", "« n »"),
            ("f.écrire({\"code\": \"abc\", \"n\": -1})", "pas de signe"),
            ("f.écrire({\"code\": \"abc\"})", "il manque"),
        ],
    );
}

#[test]
fn lots_reprise_et_tri() {
    let s = sortie(
        "lots",
        r#"depuis métier importer ruptures, traiter, trier_fichier
importer fichiers
fichiers.écrire("source.txt", "\n".joindre([f"{(i * 7919) % 1000:04};{i}" pour i dans intervalle(1000)] + ["0500;double"]))
clé = fonction(l): l[:4]
afficher(trier_fichier("source.txt", "trié.txt", clé, 90))
triées = fichiers.lignes("trié.txt")
afficher(longueur(triées), [clé(l) pour l dans triées] == trier([clé(l) pour l dans fichiers.lignes("source.txt")]))
afficher([l pour l dans triées si clé(l) == "0500"][1], fichiers.lister("."))

# Arrêt au troisième lot, puis reprise : rien n'est perdu.
vues = []
fonction agir(lignes, premier):
    si premier == 601 et longueur(vues) == 600:
        échouer("panne")
    pour chaque l dans lignes:
        vues.ajouter(l)
essayer:
    traiter("source.txt", agir, "reprise.json", 300)
rattraper comme e:
    afficher(e, longueur(vues))
vues.ajouter("repère")
afficher(traiter("source.txt", agir, "reprise.json", 300), longueur(vues), fichiers.existe("reprise.json"))
vues.retirer(600)
afficher(vues == fichiers.lignes("source.txt"))
afficher([(c, longueur(g)) pour c, g dans ruptures([1, 1, 2, 1], fonction(x): x)])
fichiers.écrire("vide.txt", "")
afficher(trier_fichier("vide.txt", "v.txt", clé), fichiers.lire("v.txt") == "")
"#,
    );
    assert_eq!(
        s,
        "1001\n1001 vrai\n0500;double [\"p.fe\", \"source.txt\", \"trié.txt\"]\npanne 600\n1001 1002 faux\nvrai\n[(1, 2), (2, 1), (1, 1)]\n0 vrai\n"
    );
}

#[test]
fn l_ancienne_extension_marche_encore() {
    let ici = dossier("extension");
    std::fs::write(ici.join("ancien.feron"), "x = \"ancien\"\n").unwrap();
    std::fs::write(ici.join("deux.feron"), "x = \"ancien\"\n").unwrap();
    std::fs::write(ici.join("deux.fe"), "x = \"nouveau\"\n").unwrap();
    std::fs::write(
        ici.join("p.feron"),
        "importer ancien, deux\nafficher(ancien.x, deux.x)\n",
    )
    .unwrap();
    let s = lancer(&ici, &["p.feron"]);
    assert_eq!(String::from_utf8_lossy(&s.stdout).trim(), "ancien nouveau");
    let s = lancer(&ici, &["verifier", "."]);
    assert!(
        String::from_utf8_lossy(&s.stdout).contains("4 fichiers"),
        "{s:?}"
    );
}
