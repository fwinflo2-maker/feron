//! `pourquoi`, `toujours` et `tout ou rien` au-delà de leur forme d'origine :
//! justifications, réponses en clair et en données, formules gardées,
//! participants d'un bloc. La note est docs/propositions/FER-0004-piliers.md.

use feron::erreurs::{Erreur, Genre};
use std::thread::Builder;

type Rendu = Result<(), (Genre, String, Option<String>, usize)>;

fn executer(source: &str) -> (String, Rendu) {
    let source = source.to_string();
    let travail = move || {
        let mut sortie = Vec::new();
        let resultat = feron::executer(&source, &mut sortie).map(drop);
        // Une erreur contient des valeurs qui restent dans leur fil.
        let resultat = resultat.map_err(|e: Erreur| (e.genre, e.message, e.aide, e.etendue.ligne));
        (String::from_utf8(sortie).unwrap(), resultat)
    };
    let fil = Builder::new().stack_size(feron::PILE).spawn(travail);
    fil.unwrap().join().unwrap()
}

#[track_caller]
fn verifier(source: &str, attendu: &str) {
    let (sortie, resultat) = executer(source);
    if let Err((_, message, _, ligne)) = resultat {
        panic!("{source}\n{sortie}\nligne {ligne} : {message}");
    }
    assert_eq!(sortie.trim_end(), attendu.trim(), "{source}");
}

#[track_caller]
fn echoue(source: &str, genre: Genre, ligne: usize, extrait: &str) {
    let (_, resultat) = executer(source);
    let (g, message, _, l) = resultat.expect_err(source);
    assert_eq!((g, l), (genre, ligne), "{source} : {message}");
    assert!(message.contains(extrait), "{source} : {message}");
}

// ------------------------------------------------------------- parce que

const PAIE: &str = r#"
salaire_base = 300000 parce que {"motif": "contrat du 3 janvier", "unité": "FCFA", "source": "dossier RH"}
prime = 50000 parce que {"motif": "prime de rendement", "règle": "article 12", "unité": "FCFA"}
avance = 30000 parce que {"motif": "avance salariale", "auteur": "Awa", "date": "2026-12-12", "unité": "FCFA"}
retenue_absence = 10000
salaire_brut = salaire_base + prime
salaire_net = salaire_brut - avance - retenue_absence
"#;

#[test]
fn parce_que_ne_change_pas_la_valeur() {
    verifier(
        "x = 3 parce que \"essai\"\nx += 1 parce que \"un de plus\"\ny: entier = 5 parce que \"cinq\"\nd = {}\nd[\"a\"] = 2 parce que \"clé\"\na, b = 1, 2 parce que \"deux à la fois\"\ntoujours z = x + y parce que \"somme\"\nafficher(x, y, z, d, a, b)",
        "4 5 9 {\"a\": 2} 1 2",
    );
    // Les deux mots restent des noms.
    verifier("parce = 1\nque = 2\nafficher(parce + que)", "3");
}

#[test]
fn parce_que_refuse_ce_qui_n_est_pas_une_justification() {
    echoue("x = 1 parce que 3", Genre::Type, 1, "justification");
    echoue(
        "x = 1 parce que {\"raison\": \"a\"}",
        Genre::Type,
        1,
        "n'a pas de clé \"raison\"",
    );
    echoue(
        "x = 1 parce que {\"secret\": \"oui\"}",
        Genre::Type,
        1,
        "vrai ou faux",
    );
    echoue("x = 1 parce que inconnu", Genre::Nom, 1, "inconnu");
    echoue(
        "afficher(1) parce que \"a\"",
        Genre::Syntaxe,
        1,
        "justifie une valeur",
    );
}

#[test]
fn pourquoi_montre_les_justifications() {
    verifier(
        "prix = 100 parce que \"tarif de janvier\"\nquantité = 3\ntotal = prix * quantité parce que \"commande de Koffi\"\npourquoi total",
        "total vaut 300, ligne 3 : total = prix * quantité, parce que « commande de Koffi »\n├─ prix valait 100, ligne 1, parce que « tarif de janvier »\n└─ quantité valait 3, ligne 2",
    );
}

#[test]
fn pourquoi_en_clair_compose_et_justifie() {
    verifier(
        &format!("{PAIE}pourquoi salaire_net en clair"),
        "Salaire net : 310 000 FCFA

Composition
  Salaire base : 300 000 FCFA
  Prime : + 50 000 FCFA
  Avance : - 30 000 FCFA
  Retenue absence : - 10 000 FCFA

Justifications
  Salaire base : contrat du 3 janvier
    source : dossier RH
  Prime : prime de rendement
    règle : article 12
  Avance : avance salariale
    auteur : Awa
    date : 2026-12-12

Sans justification
  Retenue absence, ligne 5",
    );
}

#[test]
fn pourquoi_en_clair_sans_somme_ni_justification() {
    verifier(
        "prix = 1500\nquantité = 4\ntotal = prix * quantité\npourquoi total en clair",
        "Total : 6 000

Calcul
  total = prix * quantité
  Prix : 1 500
  Quantité : 4

Sans justification
  Prix, ligne 1
  Quantité, ligne 2",
    );
    verifier(
        "x = 5\npourquoi x en clair",
        "X : 5\n\nSans justification\n  X, ligne 1",
    );
}

#[test]
fn pourquoi_en_clair_dit_les_conditions() {
    verifier(
        "ancienneté = 7\nprime = 0\nsi ancienneté > 5:\n    prime = 100 parce que {\"règle\": \"prime d'ancienneté\", \"nom\": \"Prime d'ancienneté\"}\nbase = 1000\nnet = base + prime\npourquoi net en clair",
        "Net : 1 100

Composition
  Base : 1 000
  Prime d'ancienneté : + 100

Conditions
  « si ancienneté > 5 » est vrai, ligne 3

Justifications
  Prime d'ancienneté
    règle : prime d'ancienneté

Sans justification
  Base, ligne 5",
    );
}

#[test]
fn une_formule_garde_sa_justification() {
    verifier(
        "brut = 100\ntaxe = 18\ntoujours net = brut - taxe parce que \"règle du net\"\npourquoi net\nafficher()\nbrut = 200\npourquoi net en clair",
        "net vaut 82, ligne 3 : toujours net = brut - taxe, parce que « règle du net »
├─ brut valait 100, ligne 1
└─ taxe valait 18, ligne 2

Net : 182

Composition
  Brut : 200
  Taxe : - 18

Justifications
  Net : règle du net

Sans justification
  Brut, ligne 6
  Taxe, ligne 2",
    );
}

#[test]
fn pourquoi_en_donnees_se_lit_par_un_programme() {
    let source = format!(
        "{PAIE}pourquoi salaire_net en données comme trace\nafficher(trace[\"nom\"], trace[\"valeur\"], trace[\"code\"], trace[\"ligne\"])\npour o dans trace[\"vient_de\"]:\n    afficher(o[\"nom\"], o[\"valeur\"], o.obtenir(\"justification\"))\nimporter données\nafficher(données.lire_json(données.écrire_json(trace)) == trace)"
    );
    verifier(
        &source,
        "salaire_net 310000 salaire_net = salaire_brut - avance - retenue_absence 7
salaire_brut 350000 rien
avance 30000 {\"motif\": \"avance salariale\", \"auteur\": \"Awa\", \"date\": \"2026-12-12\"}
retenue_absence 10000 rien
vrai",
    );
    let (sortie, _) = executer("x = 1\ny = x + 1\npourquoi y en données");
    assert!(sortie.contains("\"nom\": \"y\""), "{sortie}");
    assert!(sortie.contains("\"origine\": \"calcul\""), "{sortie}");
}

#[test]
fn une_valeur_secrete_n_apparait_nulle_part() {
    let source = "salaire = 987654 parce que {\"motif\": \"contrat\", \"secret\": vrai}
prime = 1000
total = salaire + prime parce que {\"secret\": vrai}
rang = 2
note = rang * 10
liste = [salaire, prime]
liste.ajouter(salaire)
";
    for question in [
        "salaire",
        "salaire en clair",
        "salaire en données",
        "total",
        "total en clair",
        "total en données",
        "liste",
        "liste en clair",
        "liste en données",
    ] {
        let (sortie, resultat) = executer(&format!("{source}pourquoi {question}"));
        assert!(resultat.is_ok(), "{question} : {resultat:?}");
        assert!(!sortie.contains("987"), "{question} :\n{sortie}");
        assert!(!sortie.contains("988"), "{question} :\n{sortie}");
        assert!(sortie.contains("(masqué)"), "{question} :\n{sortie}");
    }
    verifier(
        &format!("{source}afficher(salaire + prime)\npourquoi note en clair"),
        "988654
Note : 20

Calcul
  note = rang * 10
  Rang : 2

Sans justification
  Rang, ligne 4",
    );
}

#[test]
fn une_justification_est_verifiee_sans_pourquoi() {
    // La même faute, que le programme se questionne ou non.
    for fin in ["", "\npourquoi x"] {
        echoue(
            &format!("x = 1 parce que {{\"auteurs\": \"a\"}}{fin}"),
            Genre::Type,
            1,
            "auteurs",
        );
    }
}

#[test]
fn une_annulation_defait_aussi_la_justification() {
    verifier(
        "solde = 100 parce que \"ouverture\"\ntout ou rien:\n    solde = 5 parce que \"retrait\"\n    échouer(\"non\")\nsauf:\n    rien\npourquoi solde",
        "solde vaut 100, ligne 1, parce que « ouverture »",
    );
}
