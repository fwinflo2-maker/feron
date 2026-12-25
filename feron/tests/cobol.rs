//! Module `cobol` : descriptions et fichiers de COBOL. Les zones une à une
//! sont essayées dans `src/cobol.rs`.

use std::path::{Path, PathBuf};
use std::process::Command;

fn dossier(nom: &str) -> PathBuf {
    let ici = Path::new(env!("CARGO_TARGET_TMPDIR")).join(format!("cobol-{nom}"));
    let _ = std::fs::remove_dir_all(&ici);
    std::fs::create_dir_all(&ici).unwrap();
    ici
}

fn sortie(ici: &Path, programme: &str) -> String {
    std::fs::write(ici.join("p.fe"), programme).unwrap();
    let s = Command::new(env!("CARGO_BIN_EXE_feron"))
        .current_dir(ici)
        .arg("p.fe")
        .env("FERON_PYTHON", "python-absent")
        .output()
        .unwrap();
    let erreurs = String::from_utf8_lossy(&s.stderr).into_owned();
    assert!(s.status.success(), "{erreurs}");
    String::from_utf8(s.stdout).unwrap().replace("\r\n", "\n")
}

/// Comme un vrai copybook : numéros de lignes, commentaires, noms de valeurs.
const DESCRIPTION: &str = r#"
000100* COMPTE D'UN CLIENT                                              PAIE0001
000200 01  COMPTE.                                                      PAIE0002
000300     05  CODE-CLIENT        PIC X(6).                             PAIE0003
000400     05  NOM                PIC X(15) VALUE SPACES.               PAIE0004
000500     05  SOLDE              PIC S9(7)V99 COMP-3.                  PAIE0005
000600     05  AGENCE             PIC 9(4) COMP.                        PAIE0006
           88  SIEGE              VALUE 1 THRU 3, 9.
           05  ECART              PICTURE IS S9(5)V9(3) USAGE IS BINARY.
      *    La date sans signe
           05  OUVERTURE          PIC 9(8) COMP-3.
           05  FILLER             PIC X(3).
           05  MOUVEMENTS OCCURS 3 TIMES INDEXED BY I.
               10  MONTANT        PIC S9(5)V99.
               10  GENRE          PIC XX VALUE 'A.'.
           05  FILLER.
               10  TAUX           PIC S999V9
                                  SIGN IS LEADING SEPARATE CHARACTER.
"#;

/// Le même enregistrement, écrit octet par octet par un programme Python.
const TEMOIN: &str = "\
D9 C9 E9 F0 F0 F1 D1 85 81 95 40 C4 A4 97 96 95 A3 40 40 40 40 00 12 34 56 7D 00 2A \
FF FE EE 90 02 02 61 22 4F 40 40 40 F0 F1 F5 F0 F0 F5 C0 C1 C3 F0 F0 F0 F0 F0 F9 D9 \
E5 E3 F0 F0 F0 F0 F0 F0 C0 40 40 60 F0 F1 F2 F5";

const VALEURS: &str = r#"{"CODE-CLIENT": "RIZ001", "NOM": "Jean Dupont", "SOLDE": -12345.67, "AGENCE": 42, "ECART": -70.000, "OUVERTURE": 20261224, "MOUVEMENTS": [{"MONTANT": 1500.50, "GENRE": "AC"}, {"MONTANT": -0.99, "GENRE": "VT"}, {"MONTANT": 0.00, "GENRE": ""}], "TAUX": -12.5}"#;

fn temoin() -> Vec<u8> {
    TEMOIN
        .split_whitespace()
        .map(|o| u8::from_str_radix(o, 16).unwrap())
        .collect()
}

#[test]
fn un_enregistrement_complet() {
    let ici = dossier("complet");
    std::fs::write(ici.join("compte.cpy"), DESCRIPTION).unwrap();
    std::fs::write(ici.join("comptes.dat"), temoin().repeat(3)).unwrap();
    let affiche = sortie(
        &ici,
        r#"
importer cobol, fichiers
compte = cobol.Enregistrement(fichiers.lire("compte.cpy"), "cp037")
places = compte.places()
afficher(compte.largeur, places["SOLDE"], places["MOUVEMENTS"], places["TAUX"])
tous = compte.lire_fichier("comptes.dat")
afficher(longueur(tous), tous[0] == tous[2])
afficher(tous[0])
compte.écrire_fichier("copie.dat", tous)
vus = []
fonction noter(lot, premier):
    vus.ajouter((premier, longueur(lot)))
afficher(compte.traiter("comptes.dat", noter, taille=2), vus)
"#,
    );
    assert_eq!(
        affiche,
        format!("72 (21, 26) (40, 67) (67, 72)\n3 vrai\n{VALEURS}\n3 [(1, 2), (3, 1)]\n")
    );
    assert_eq!(
        std::fs::read(ici.join("copie.dat")).unwrap(),
        temoin().repeat(3)
    );
}

/// Chaque description refusée l'est avec le mot en cause.
#[test]
fn descriptions_refusees() {
    let mut programme = String::from("importer cobol\n");
    let cas = [
        ("05 A PIC X. 05 B REDEFINES A PIC 9.", "REDEFINES) : A, B"),
        ("05 A PIC X. 05 B REDEFINES A PIC 99.", "occupe 2 octets"),
        (
            "05 A PIC X. 05 B PIC X. 05 C REDEFINES A PIC X.",
            "juste avant",
        ),
        ("05 G. 10 A PIC X. 05 B REDEFINES A PIC X.", "juste avant"),
        ("05 B REDEFINES A PIC X.", "juste avant"),
        (
            "05 FILLER PIC X. 05 B REDEFINES FILLER PIC X.",
            "juste avant",
        ),
        ("05 A PIC X OCCURS 2. 05 B REDEFINES A PIC XX.", "OCCURS"),
        (
            "01 A. 05 X PIC X. 01 B REDEFINES A. 05 Y PIC X.",
            "un seul enregistrement",
        ),
        ("05 A PIC 9(4) COMP-5.", "COMP-5"),
        ("05 A COMP-1.", "COMP-1"),
        ("05 A PIC 9 SYNC.", "SYNC"),
        ("05 A PIC ZZ9.99.", "ZZ9.99"),
        ("05 A PIC 9(3)PP.", "9(3)PP"),
        ("05 A PIC S.", "PIC S"),
        ("05 A PIC X(0).", "X(0)"),
        ("05 A PIC 9(40).", "taille"),
        ("05 A PIC 9(19) COMP.", "taille"),
        ("05 A PIC S9 SIGN LEADING.", "SEPARATE"),
        ("05 A PIC 9 SIGN LEADING SEPARATE.", "commence par S"),
        ("05 A PIC X COMP-3.", "est un texte"),
        ("05 A OCCURS 1 TO 5 DEPENDING ON N.", "nombre fixe"),
        ("05 A COMP-3. 10 B PIC 9.", "sur chaque rubrique"),
        ("05 A.", "ni PIC ni rubrique"),
        ("05 A PIC X. 10 B PIC X.", "ne peut pas contenir"),
        ("05 A PIC X. 05 A PIC X.", "s'appellent"),
        ("05 G. 10 B PIC X. 07 C PIC X.", "aucun groupe"),
        (
            "01 A. 05 B PIC X. 01 C. 05 D PIC X.",
            "un seul enregistrement",
        ),
        ("66 A RENAMES B.", "niveau 66"),
        ("A PIC X.", "un niveau est attendu"),
        ("05 A PIC X", "il manque un point"),
        ("000100D    05 A PIC X.", "colonne 7"),
        ("05 A PIC X VALUE 'abc.", "guillemet"),
        ("", "vide"),
    ];
    for (description, _) in cas {
        programme += &format!(
            "essayer:\n    cobol.Enregistrement(\"{description}\", \"cp1147\")\n    afficher(\"ACCEPTÉ\")\nsauf ErreurValeur comme e:\n    afficher(e)\n"
        );
    }
    programme += "essayer:\n    cobol.Enregistrement(\"05 A PIC X.\", \"ebcdic\")\nsauf ErreurValeur comme e:\n    afficher(e)\n";
    let affiche = sortie(&dossier("refus"), &programme);
    let lignes: Vec<&str> = affiche.lines().collect();
    assert_eq!(lignes.len(), cas.len() + 1, "{affiche}");
    for (ligne, (description, mot)) in lignes.iter().zip(cas) {
        assert!(ligne.contains(mot), "{description} : {ligne}");
    }
    assert!(lignes[cas.len()].contains("« ebcdic » est inconnue"));
}

#[test]
fn donnees_refusees() {
    let ici = dossier("donnees");
    let mut abime = temoin().repeat(2);
    abime[72 + 25] = 0x40;
    std::fs::write(ici.join("compte.cpy"), DESCRIPTION).unwrap();
    std::fs::write(ici.join("abime.dat"), &abime).unwrap();
    std::fs::write(ici.join("coupe.dat"), &temoin()[..70]).unwrap();
    let affiche = sortie(
        &ici,
        r#"
importer cobol, fichiers
compte = cobol.Enregistrement(fichiers.lire("compte.cpy"), "cp037")
simple = cobol.Enregistrement("01 R. 05 NOM PIC X(4). 05 PRIX PIC 9(3)V99.", "cp1147")
fonction essai(action):
    essayer:
        afficher("ACCEPTÉ", action())
    sauf Erreur comme e:
        afficher(type(e), e)
essai(fonction(): compte.lire_fichier("abime.dat"))
essai(fonction(): compte.lire_fichier("coupe.dat"))
essai(fonction(): simple.lire([1, 2]))
essai(fonction(): simple.écrire({"NOM": "Zoé", "PRIX": exact("1234.5")}))
essai(fonction(): simple.écrire({"NOM": "Zoé", "PRIX": exact("1.555")}))
essai(fonction(): simple.écrire({"NOM": "Zoé", "PRIX": -1}))
essai(fonction(): simple.écrire({"NOM": "Zoé", "PRIX": 1.5}))
essai(fonction(): simple.écrire({"NOM": "Zoélie", "PRIX": 1}))
essai(fonction(): simple.écrire({"NOM": "日本", "PRIX": 1}))
essai(fonction(): simple.écrire({"NOM": 3, "PRIX": 1}))
essai(fonction(): simple.écrire({"NOM": "Zoé"}))
essai(fonction(): simple.écrire({"NOM": "Zoé", "PRIX": 1, "TVA": 2}))
essai(fonction(): simple.traiter("coupe.dat", rien, taille=0))
afficher(simple.écrire({"NOM": "Zoé", "PRIX": exact("12.5")}))
"#,
    );
    let attendu = [
        "enregistrement 2 : « SOLDE » : 00 12 34 56 40 n'est pas un nombre condensé (COMP-3) de 9 chiffres",
        "finit au milieu d'un enregistrement de 72 octets",
        "2 octets au lieu de 9",
        "« PRIX » : 1234.5 dépasse 3 chiffres avant le point",
        "« PRIX » : 1.555 a plus de 2 décimales",
        "« PRIX » : cette zone n'a pas de signe et ne peut pas contenir -1",
        "« PRIX » : un entier ou un exact est attendu, pas décimal",
        "« NOM » : « Zoélie » ne tient pas en 4 caractères",
        "« NOM » : le caractère « 日 » n'existe pas dans cette page de codes",
        "« NOM » : un texte est attendu, pas entier",
        "il manque la rubrique « PRIX »",
        "n'a pas de rubrique « TVA »",
        "`taille` vaut au moins 1, reçu : 0",
        "[233, 150, 192, 64, 240, 241, 242, 245, 240]",
    ];
    let lignes: Vec<&str> = affiche.lines().collect();
    assert_eq!(lignes.len(), attendu.len(), "{affiche}");
    for (ligne, mots) in lignes.iter().zip(attendu) {
        assert!(ligne.contains(mots), "{ligne} / {mots}");
    }
}

/// Trois sortes d'opérations dans un même fichier : la première lettre dit
/// comment lire les huit octets qui suivent.
#[test]
fn places_partagees() {
    let ici = dossier("redefines");
    let octets = [
        &b"C000123  ."[..],
        b"V\x01\x23\x45\x0CEUR .",
        b"V\x00\x00\x99\x9DXAF .",
        b"Abonjour!.",
    ]
    .concat();
    std::fs::write(ici.join("ops.dat"), &octets).unwrap();
    std::fs::write(ici.join("abime.dat"), b"C000123  .CABCDEF  .").unwrap();
    let affiche = sortie(
        &ici,
        r#"
importer cobol, fichiers
description = """
       01  OPERATION.
           05  GENRE          PIC X.
           05  DETAIL         PIC X(8).
           05  CHEQUE REDEFINES DETAIL.
               10  NUMERO     PIC 9(6).
           05  FILLER REDEFINES CHEQUE.
               10  MONTANT    PIC S9(5)V99 COMP-3.
               10  DEVISE     PIC X(3).
           05  FIN            PIC X.
"""
fonction selon(op):
    renvoyer {"C": "CHEQUE", "V": ["montant"], "A": "DETAIL"}[op["GENRE"]]

virement = cobol.Enregistrement(description, "latin-1", vues=["MONTANT"])
afficher(virement.largeur, virement.places())
afficher(virement.écrire({"GENRE": "V", "MONTANT": exact("1234.5"), "DEVISE": "EUR", "FIN": "."}) == fichiers.lire_octets("ops.dat", 10, 10))

mixte = cobol.Enregistrement(description, "latin-1", vues=selon)
afficher(mixte.places())
tous = mixte.lire_fichier("ops.dat")
pour op dans tous:
    afficher(op)
mixte.écrire_fichier("copie.dat", tous)
afficher(mixte.lire(fichiers.lire_octets("ops.dat", 30, 10)) == tous[3])

fonction essai(action):
    essayer:
        afficher("ACCEPTÉ", action())
    sauf Erreur comme e:
        afficher(e)
essai(fonction(): mixte.lire_fichier("abime.dat"))
essai(fonction(): cobol.Enregistrement(description, "latin-1"))
essai(fonction(): cobol.Enregistrement(description, "latin-1", vues=["DETAIL", "CHEQUE"]))
essai(fonction(): cobol.Enregistrement(description, "latin-1", vues=["FIN"]))
essai(fonction(): cobol.Enregistrement(description, "latin-1", vues=fonction(op): 3).lire_fichier("ops.dat"))
"#,
    );
    let attendu = [
        r#"10 {"GENRE": (0, 1), "MONTANT": (1, 5), "DEVISE": (5, 8), "FIN": (9, 10)}"#,
        "vrai",
        r#"{"GENRE": (0, 1), "FIN": (9, 10)}"#,
        r#"{"GENRE": "C", "CHEQUE": {"NUMERO": 123}, "FIN": "."}"#,
        r#"{"GENRE": "V", "MONTANT": 1234.50, "DEVISE": "EUR", "FIN": "."}"#,
        r#"{"GENRE": "V", "MONTANT": -9.99, "DEVISE": "XAF", "FIN": "."}"#,
        r#"{"GENRE": "A", "DETAIL": "bonjour!", "FIN": "."}"#,
        "vrai",
        "enregistrement 2 : « NUMERO » : 41 42 43 44 45 46 n'est pas un nombre",
        "(REDEFINES) : DETAIL, CHEQUE, MONTANT",
        "(REDEFINES) : DETAIL, CHEQUE, MONTANT",
        "« FIN » ne désigne aucune place partagée",
        "attend un nom ou une liste de noms, pas entier",
    ];
    let lignes: Vec<&str> = affiche.lines().collect();
    assert_eq!(lignes.len(), attendu.len(), "{affiche}");
    for (ligne, mots) in lignes.iter().zip(attendu) {
        assert!(ligne.contains(mots), "{ligne} / {mots}");
    }
    assert_eq!(std::fs::read(ici.join("copie.dat")).unwrap(), octets);
}

/// Un choix dans un autre, et dans un groupe répété.
#[test]
fn places_partagees_imbriquees() {
    let affiche = sortie(
        &dossier("redefines-imbriques"),
        r#"
importer cobol
forme = cobol.Enregistrement("""
    05 LIGNES OCCURS 2.
       10 A PIC X(4).
       10 B REDEFINES A.
          15 C PIC XX.
          15 D REDEFINES C PIC 99.
          15 E PIC 9.
""", "latin-1", vues=["B", "D"])
octets = [49, 50, 51, 32, 52, 53, 54, 32]
afficher(forme.lire(octets), forme.écrire(forme.lire(octets)) == octets)
"#,
    );
    assert_eq!(
        affiche,
        "{\"LIGNES\": [{\"B\": {\"D\": 12, \"E\": 3}}, {\"B\": {\"D\": 45, \"E\": 6}}]} vrai\n"
    );
}

/// La partie en Rust ne fait pas confiance à la forme qu'on lui donne.
#[test]
fn formes_impossibles() {
    let affiche = sortie(
        &dossier("formes"),
        r#"
depuis cobol importer lire_enregistrements, largeur_de_zone
fonction essai(action):
    essayer:
        afficher("ACCEPTÉ", action())
    sauf Erreur comme e:
        afficher("refus")
cercle = []
cercle.ajouter(("A", rien, cercle))
zone = ("A", "texte", faux, 2, 0, "latin-1")
essai(fonction(): lire_enregistrements([1], ("A", rien, cercle), rien))
essai(fonction(): lire_enregistrements([], ("A", rien, []), rien))
essai(fonction(): lire_enregistrements([1, 2], ("A", -1, zone), rien))
essai(fonction(): lire_enregistrements([1, 2, 3], ("A", rien, zone), rien))
essai(fonction(): lire_enregistrements([1, 256], ("A", rien, zone), rien))
essai(fonction(): lire_enregistrements([1, 2], ("G", rien, [("A", 9223372036854775807, zone)]), rien))
essai(fonction(): largeur_de_zone(("A", "texte", faux, -2, 0, "latin-1")))
essai(fonction(): largeur_de_zone(("A", "étendu", faux, 2, 3, "latin-1")))
afficher(lire_enregistrements([65, 66, 67, 32], ("A", rien, zone), rien))
"#,
    );
    assert_eq!(affiche, "refus\n".repeat(8) + "[\"AB\", \"C\"]\n");
}
