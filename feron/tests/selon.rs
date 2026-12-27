//! `énumération`, `selon` et `à défaut`.

use feron::erreurs::Genre;
use std::path::Path;
use std::process::Command;

#[track_caller]
fn sortie(source: &str) -> String {
    let mut octets = Vec::new();
    if let Err(e) = feron::executer(source, &mut octets) {
        panic!("{}", e.afficher(source, "essai"));
    }
    String::from_utf8(octets).unwrap()
}

#[track_caller]
fn refuse(source: &str, genre: Genre, extrait: &str) {
    match feron::executer(source, &mut Vec::new()) {
        Ok(_) => panic!("aucune erreur pour :\n{source}"),
        Err(e) => assert!(
            e.genre == genre && e.message.contains(extrait),
            "{} : {}\nattendu : {genre} : {extrait}",
            e.genre,
            e.message
        ),
    }
}

/// Messages de `feron verifier` pour un fichier : tout ce qu'il écrit.
fn verifier(nom: &str, source: &str) -> (bool, String) {
    let ici = Path::new(env!("CARGO_TARGET_TMPDIR")).join(format!("selon-{nom}"));
    let _ = std::fs::remove_dir_all(&ici);
    std::fs::create_dir_all(&ici).unwrap();
    std::fs::write(ici.join("p.fe"), source).unwrap();
    let s = Command::new(env!("CARGO_BIN_EXE_feron"))
        .current_dir(&ici)
        .args(["verifier", "p.fe"])
        .env("FERON_PYTHON", "python-absent")
        .output()
        .unwrap();
    let texte = [s.stdout, s.stderr].concat();
    (
        s.status.success(),
        String::from_utf8_lossy(&texte).into_owned(),
    )
}

const STATUT: &str = "\
énumération Statut:
    \"État d'une commande.\"
    brouillon
    envoyée = \"E\"
    payée = \"P\"

    fonction finale(soi):
        renvoyer soi est Statut.payée
";

#[test]
fn selon_choisit_un_cas() {
    let source = "\
fonction dire(n):
    selon n:
        cas 0:
            renvoyer \"zéro\"
        cas 1, 2, 3:
            renvoyer \"peu\"
        cas \"a\":
            renvoyer \"lettre\"
        sinon:
            renvoyer \"autre\"
afficher(dire(0), dire(2), dire(\"a\"), dire(rien))
";
    assert_eq!(sortie(source), "zéro peu lettre autre\n");
}

#[test]
fn selon_ne_continue_pas_dans_le_cas_suivant() {
    let source = "\
pour i dans intervalle(4):
    selon i:
        cas 0:
            continuer
        cas 1:
            afficher(\"un\")
        cas 3:
            arrêter
        sinon:
            afficher(\"deux\")
afficher(i)
";
    assert_eq!(sortie(source), "un\ndeux\n3\n");
}

/// La valeur est calculée une seule fois, même avec plusieurs cas.
#[test]
fn selon_lit_la_valeur_une_fois() {
    let source = "\
fonction lire():
    afficher(\"lu\")
    renvoyer 3
selon lire():
    cas 1:
        afficher(\"un\")
    cas 2:
        afficher(\"deux\")
    cas 3:
        afficher(\"trois\")
";
    assert_eq!(sortie(source), "lu\ntrois\n");
    let imbriques = "\
selon 1 + 1:
    cas 2:
        selon 2 + 2:
            cas 4:
                afficher(\"quatre\")
        afficher(\"deux\")
";
    assert_eq!(sortie(imbriques), "quatre\ndeux\n");
}

#[test]
fn selon_reconnait_une_classe() {
    let source = "\
classe Cercle:
    fonction __créer__(soi, rayon):
        soi.rayon = rayon
fonction aire(f):
    selon f:
        cas un Cercle:
            renvoyer 3 * f.rayon ** 2
        cas un entier, un décimal:
            renvoyer f
        cas une liste:
            renvoyer somme([aire(x) pour x dans f])
afficher(aire(Cercle(2)), aire([1, Cercle(1), 2.5]))
";
    assert_eq!(sortie(source), "12 6.5\n");
}

#[test]
fn selon_sans_cas_est_une_erreur() {
    let source = "x = \"bleu\"\nselon x:\n    cas \"rouge\":\n        rien\n";
    refuse(source, Genre::Valeur, "ne convient à \"bleu\"");
    let dans = "fonction f(x):\n    selon x + 1:\n        cas 1:\n            renvoyer 1\nf(4)\n";
    refuse(dans, Genre::Valeur, "ne convient à 5");
}

#[test]
fn selon_mal_ecrit() {
    let refus = [
        ("selon 1:\n    afficher(1)\n", "« cas » attendu"),
        (
            "selon 1:\n    sinon:\n        rien\n",
            "au moins un cas",
        ),
        (
            "selon 1:\n    cas 1:\n        rien\n    sinon:\n        rien\n    cas 2:\n        rien\n",
            "rien ne suit",
        ),
        ("selon 1:\n    cas 1 ou 2:\n        rien\n", "« ou »"),
        ("x = 1\nselon x\n", "« : »"),
    ];
    for (source, extrait) in refus {
        refuse(source, Genre::Syntaxe, extrait);
    }
}

/// Les programmes qui employaient ces noms marchent comme avant.
#[test]
fn les_mots_restent_des_noms() {
    let source = "\
fonction selon(x):
    renvoyer x + 1
cas = 3
énumération = [cas, selon(cas)]
à = 1
défaut = 2
selon(4)
selon (5)
afficher(énumération, à + défaut, selon(1))
selon = {\"cas\": cas}
selon[\"cas\"] = 5
afficher(selon[\"cas\"])
";
    assert_eq!(sortie(source), "[3, 4] 3 2\n5\n");
}

#[test]
fn enumeration_decrit_une_liste_fermee() {
    let source = format!(
        "{STATUT}
s = Statut.payée
afficher(s, s.nom, s.valeur, s.finale(), Statut.brouillon.valeur)
afficher(liste(Statut), longueur(Statut), s dans Statut, \"P\" dans Statut)
afficher(Statut.trouver(\"E\"), Statut.trouver(\"E\") est Statut.envoyée)
afficher(s == Statut.payée, s == Statut.envoyée, s == \"P\")
afficher({{Statut.payée: 1}}[s], copier([s])[0] est s, est_un(s, Statut))
pour chaque x dans Statut:
    afficher(x.nom)
"
    );
    assert_eq!(
        sortie(&source),
        "Statut.payée payée P vrai brouillon\n\
         [Statut.brouillon, Statut.envoyée, Statut.payée] 3 vrai faux\n\
         Statut.envoyée vrai\n\
         vrai faux faux\n\
         1 vrai vrai\n\
         brouillon\nenvoyée\npayée\n"
    );
}

#[test]
fn enumeration_ne_change_pas() {
    let refus = [
        ("Statut.payée = 1", Genre::Attribut, "ne change pas"),
        ("Statut.payée.valeur = 1", Genre::Attribut, "ne change pas"),
        ("Statut.autre = 1", Genre::Attribut, "ne change pas"),
        ("Statut(\"P\")", Genre::Type, "une énumération"),
        (
            "classe Plus(Statut):\n    rien",
            Genre::Type,
            "ne peut pas en hériter",
        ),
        ("Statut.trouver(\"Z\")", Genre::Valeur, "ne vaut \"Z\""),
        ("Statut.payee", Genre::Attribut, "payee"),
    ];
    for (geste, genre, extrait) in refus {
        refuse(&format!("{STATUT}{geste}\n"), genre, extrait);
    }
    let double = "énumération E:\n    a = 1\n    b = 1\n";
    refuse(double, Genre::Valeur, "« a » et « b »");
}

#[test]
fn enumeration_mal_ecrite() {
    let refus = [
        ("énumération E:\n    \"Rien.\"\n", "au moins un membre"),
        ("énumération E:\nx = 1\n", "au moins un membre"),
        ("énumération E:\n    a, b\n", "n'a pas sa place"),
        ("énumération E:\n    trouver\n", "« trouver »"),
        ("énumération E:\n    a\n    a = 2\n", "« a »"),
    ];
    for (source, extrait) in refus {
        refuse(source, Genre::Syntaxe, extrait);
    }
}

#[test]
fn a_defaut_remplace_rien_et_seulement_rien() {
    let source = "\
fonction cher():
    afficher(\"calculé\")
    renvoyer 9
afficher(rien à défaut 1, 0 à défaut 1, \"\" à défaut 1, faux à défaut 1)
afficher(rien à défaut rien à défaut 3)
x = 4 à défaut cher()
y = rien à défaut cher()
afficher(x, y)
âge = rien
afficher(âge à défaut 0 > 18, âge à défaut 10 + 9 > 18, non âge à défaut vrai)
afficher([n à défaut -1 pour n dans [1, rien]], {}.obtenir(\"a\") à défaut \"?\")
";
    assert_eq!(
        sortie(source),
        "1 0  faux\n3\ncalculé\n4 9\nfaux vrai faux\n[1, -1] ?\n"
    );
}

#[test]
fn pourquoi_montre_le_cas() {
    let source = "\
s = \"or\"
selon s:
    cas \"or\":
        remise = 10
    sinon:
        remise = 0
pourquoi remise
";
    let texte = sortie(source);
    assert!(texte.contains("remise vaut 10"), "{texte}");
    assert!(texte.contains("s valait \"or\""), "{texte}");
}

#[test]
fn verifier_voit_les_membres_oublies() {
    let source =
        format!("{STATUT}s = Statut.payée\nselon s:\n    cas Statut.payée:\n        rien\n");
    let (_, texte) = verifier("oubli", &source);
    let attendu = "oublie Statut.brouillon, Statut.envoyée";
    assert!(texte.contains(attendu), "{texte}");

    let complet = source.replace("cas Statut.payée:", "cas Statut.payée, Statut.brouillon:")
        + "    cas Statut.envoyée:\n        rien\n";
    let (juste, texte) = verifier("complet", &complet);
    assert!(juste && !texte.contains("oublie"), "{texte}");
    let sinon = format!("{source}    sinon:\n        rien\n");
    assert!(!verifier("sinon", &sinon).1.contains("oublie"));
}

#[test]
fn verifier_voit_les_fautes_sans_executer() {
    let (juste, texte) = verifier("membre", &format!("{STATUT}afficher(Statut.payee)\n"));
    assert!(!juste, "{texte}");
    assert!(texte.contains("payée"), "{texte}");
    let double = "x = 1\nselon x:\n    cas 1:\n        rien\n    cas 2, 1:\n        rien\n";
    let (_, texte) = verifier("double", double);
    assert!(texte.contains("le cas 1 est déjà traité"), "{texte}");
}

#[test]
fn verifier_voit_une_erreur_cachee() {
    let cache = "essayer:\n    x = 1\nrattraper:\n    rien\n";
    let (_, texte) = verifier("cache", cache);
    assert!(texte.contains("toute erreur est cachée"), "{texte}");
    for (nom, juste) in [
        (
            "nommee",
            "essayer:\n    x = 1\nrattraper ErreurValeur:\n    rien\n",
        ),
        (
            "dite",
            "essayer:\n    x = 1\nrattraper comme e:\n    afficher(e)\n",
        ),
    ] {
        assert!(!verifier(nom, juste).1.contains("cachée"));
    }
}

#[test]
fn verifier_voit_une_fonction_gardee_dans_une_boucle() {
    let garde = "l = []\npour i dans [1, 2]:\n    l.ajouter(fonction(): i)\nafficher(l[0]())\n";
    let (_, texte) = verifier("garde", garde);
    assert!(texte.contains("sa dernière valeur"), "{texte}");
    for (nom, juste) in [
        ("copie", garde.replace("fonction()", "fonction(i=i)")),
        (
            "utilisee",
            "pour i dans [1, 2]:\n    afficher(trier([3, 1], clé=fonction(x): x * i))\n".into(),
        ),
    ] {
        let (_, texte) = verifier(nom, &juste);
        assert!(!texte.contains("dernière valeur"), "{texte}");
    }
}
