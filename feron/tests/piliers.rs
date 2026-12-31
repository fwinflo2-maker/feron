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
fn une_condition_ne_trahit_pas_un_secret() {
    let source = "note = 16 parce que {\"secret\": vrai}\navis = \"non\"\nsi note >= 12:\n    avis = \"oui\"\n";
    for question in ["avis", "avis en clair", "avis en données"] {
        let (sortie, resultat) = executer(&format!("{source}pourquoi {question}"));
        assert!(resultat.is_ok(), "{resultat:?}");
        assert!(!sortie.contains("12"), "{question} :\n{sortie}");
        assert!(!sortie.contains("vraie"), "{question} :\n{sortie}");
    }
}

#[test]
fn une_etape_justifiee_garde_sa_ligne() {
    verifier(
        "base = 100\nprime = 20\nbrut = base + prime parce que \"règle du brut\"\nrepris = brut parce que \"repris du mois\"\nnet = repris - 5 * 1\ntotal = brut - prime\npourquoi total en clair",
        "Total : 100

Composition
  Brut : 120
    Base : 100
    Prime : + 20
  Prime : - 20

Justifications
  Brut : règle du brut

Sans justification
  Base, ligne 1
  Prime, ligne 2",
    );
}

#[test]
fn explications_nomme_ce_qui_a_change() {
    verifier(
        r#"
importer explications
fonction net(base, prime, caché):
    ajout = prime parce que "prime du mois"
    secret = caché parce que {"secret": vrai}
    résultat = base + ajout - secret
    pourquoi résultat en données comme trace
    retourner trace
a = net(100, 10, 5)
afficher(explications.comparer(a, net(100, 10, 5)))
afficher(explications.comparer(a, net(100, 30, 5)))
afficher(explications.raconter(a, net(100, 10, 7)))
lignes = explications.aplatir(a)
afficher([(l["niveau"], l["nom"], l["valeur"], l["motif"]) pour l dans lignes[:4]])
"#,
        "[]
[{\"nom\": \"prime\", \"avant\": 10, \"après\": 30, \"motif\": \"prime du mois\"}]
résultat valait 105, et vaut 103, à cause de :
  secret : a peut-être changé, sa valeur est masquée
[(0, \"résultat\", \"105\", \"\"), (1, \"base\", \"100\", \"\"), (1, \"ajout\", \"10\", \"prime du mois\"), (2, \"prime\", \"10\", \"\")]",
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

// ----------------------------------------------- toujours, avec une mémoire

/// Vrai si le programme tient dans ce budget de tours.
fn tours(source: &str, budget: u64) -> bool {
    let source = source.to_string();
    let travail = move || {
        let mut contexte = feron::Contexte::nouveau(feron::monde::Memoire::default());
        contexte.tours_max = budget;
        feron::Session::nouvelle(contexte)
            .executer(&source)
            .map(drop)
            .map_err(|e| e.message)
    };
    let fil = Builder::new().stack_size(feron::PILE).spawn(travail);
    fil.unwrap().join().unwrap().is_ok()
}

#[test]
fn toujours_ne_refait_pas_un_calcul_inchange() {
    let debut =
        "l = [n pour n dans intervalle(1000)]\ntoujours total = somme([n * 2 pour n dans l])\n";
    // Mille lectures ne coûtent qu'un calcul : elles tiennent dans un budget
    // qui n'en permettrait que quelques-uns.
    let lectures = "pour i dans intervalle(1000):\n    total\n";
    assert!(tours(&format!("{debut}{lectures}"), 20_000));
    // Une modification à chaque tour les fait tous refaire.
    let changes = "pour i dans intervalle(1000):\n    l[0] = i\n    total\n";
    assert!(!tours(&format!("{debut}{changes}"), 20_000));
}

#[test]
fn toujours_ne_refait_que_la_branche_touchee() {
    let source = "\
a = [n pour n dans intervalle(1000)]
b = [1, 2, 3]
toujours grande = somme([n * 2 pour n dans a])
toujours petite = somme([n * 2 pour n dans b])
toujours tout = grande + petite
pour i dans intervalle(500):
    b[0] = i
    tout
";
    assert!(tours(source, 30_000));
}

#[test]
fn des_formules_en_chaine_ne_se_multiplient_pas() {
    // Chacune cite deux fois la précédente : sans mémoire, 2^40 calculs.
    let mut source = String::from("x = 1\ntoujours f0 = x + 1\n");
    for n in 1..=40 {
        source.push_str(&format!("toujours f{n} = f{0} + f{0}\n", n - 1));
    }
    source.push_str("afficher(f40)\nx = 2\nafficher(f40)\n");
    verifier(&source, "2199023255552\n3298534883328");
}

#[test]
fn un_grand_graphe_reste_juste() {
    let mut source = String::from("x = [1, 2]\ntoujours g0 = somme(x)\n");
    for n in 1..=800 {
        source.push_str(&format!("toujours g{n} = g{} + 1\n", n - 1));
    }
    source.push_str("afficher(g800)\nx.ajouter(10)\nafficher(g800)\nx[0] = 5\nafficher(g800)\n");
    verifier(&source, "803\n813\n817");
}

#[test]
fn toujours_voit_tout_ce_qui_change() {
    verifier(
        r#"
classe Compte:
    fonction __créer__(soi):
        soi.crédit = 500
        soi.débits = [100]
compte = Compte()
toujours solde = compte.crédit - somme(compte.débits)
afficher(solde, solde)
compte.crédit = 600
afficher(solde)
compte.débits.ajouter(50)
afficher(solde)
compte.débits = []
afficher(solde)
compte = Compte()
afficher(solde)

d = {"a": {"b": [1, 2, 3]}}
toujours profond = longueur(d["a"]["b"]) + somme(d["a"]["b"])
afficher(profond, profond)
d["a"]["b"][2] = 10
afficher(profond)
d["a"]["b"].retirer(0)
afficher(profond)
supprimer d["a"]["b"][0]
afficher(profond)
d["a"] = {"b": []}
afficher(profond)

taux = 2
fonction appliquer(l):
    t = 0
    pour x dans l:
        t += x * taux
    retourner t
l = [1, 2]
toujours résultat = appliquer(l)
afficher(résultat, résultat)
taux = 3
afficher(résultat)
même = l
même += [10]
afficher(résultat)
même.trier(inverse=vrai)
même[0:1] = []
afficher(résultat)
fonction appliquer(l):
    retourner -1
afficher(résultat)
"#,
        "400 400\n500\n450\n600\n400\n9 9\n16\n14\n11\n0\n6 6\n9\n39\n9\n-1",
    );
}

#[test]
fn toujours_ne_garde_pas_ce_qu_il_ne_peut_pas_surveiller() {
    // Le hasard, une action ou un objet qui calcule : relus à chaque fois.
    verifier(
        r#"
importer hasard
hasard.graine(4)
toujours dé = somme([hasard.nombre(1, 1000000) pour i dans intervalle(3)])
afficher(dé != dé)
traces = []
fonction noter(x):
    traces.ajouter(x)
    retourner longueur(traces)
toujours actif = noter(1) + somme([0])
actif
actif
afficher(actif)
classe Compteur:
    fonction __créer__(soi):
        soi.n = 0
    propriété suivant(soi):
        soi.n += 1
        retourner soi.n
c = Compteur()
toujours s = somme([c.suivant])
afficher(s, s, s)
fonction agrandir(l):
    l += [1]
    retourner longueur(l)
données = []
toujours taille = agrandir(données)
afficher(taille, taille, taille)
"#,
        "vrai\n3\n1 2 3\n1 2 3",
    );
}

#[test]
fn une_erreur_n_est_jamais_gardee() {
    verifier(
        "l = []\ntoujours moyenne = somme(l) / longueur(l)\npour i dans intervalle(2):\n    essayer:\n        moyenne\n    sauf ErreurCalcul:\n        afficher(\"vide\")\nl.ajouter(4)\nafficher(moyenne)\nl.retirer()\nessayer:\n    moyenne\nsauf ErreurCalcul:\n    afficher(\"vide\")",
        "vide\nvide\n4.0\nvide",
    );
}

#[test]
fn un_cycle_se_montre() {
    let (_, resultat) =
        executer("toujours a = b + 1\ntoujours b = c * 2\ntoujours c = longueur([a])\nafficher(a)");
    let (genre, message, aide, _) = resultat.unwrap_err();
    assert_eq!(genre, Genre::Limite, "{message}");
    let aide = aide.unwrap();
    assert!(aide.contains(" → "), "{aide}");
    for nom in ["a", "b", "c"] {
        assert!(aide.contains(nom), "{aide}");
    }
    // Un cycle rompu avant la lecture n'en est plus un.
    verifier(
        "toujours a = b + 1\ntoujours b = a + 1\ntoujours b = 4\nafficher(a)",
        "5",
    );
}

/// Des changements tirés au hasard : une formule gardée vaut toujours ce que
/// donne le même calcul refait à la main.
#[test]
fn une_formule_vaut_le_calcul_refait() {
    const GESTES: [&str; 14] = [
        "l.ajouter(@)",
        "l.insérer(0, @)",
        "si l: l.retirer()",
        "l.inverser()",
        "si l: l[0] = @",
        "l = [@, @]",
        "l += [@]",
        "m = l",
        "m.ajouter(@)",
        "d[\"a\"] = l",
        "d[\"a\"] = [@]",
        "d[\"a\"].ajouter(@)",
        "o.x = @",
        "x = @",
    ];
    let mut graine: u64 = 0x9E37_79B9_7F4A_7C15;
    let mut tirer = |n: usize| {
        graine ^= graine << 13;
        graine ^= graine >> 7;
        graine ^= graine << 17;
        (graine >> 8) as usize % n
    };
    for _ in 0..600 {
        let mut s = String::from(
            "classe O:\n    x = 0\no = O()\nl = [1]\nm = l\nd = {\"a\": [2]}\nx = 1\nfonction f(l, k): somme([e * k pour e dans l])\ntoujours t = f(l, x) + somme(d[\"a\"]) + o.x\ntoujours u = t * 2 + longueur(m)\nfonction juste():\n    vrai_t = f(l, x) + somme(d[\"a\"]) + o.x\n    exige t == vrai_t\n    exige u == vrai_t * 2 + longueur(m)\n",
        );
        s = s.replace(
            "fonction f(l, k): somme([e * k pour e dans l])",
            "fonction f(l, k):\n    retourner somme([e * k pour e dans l])",
        );
        for _ in 0..12 {
            let geste = GESTES[tirer(GESTES.len())].replace('@', &tirer(5).to_string());
            let geste = match geste.split_once(": ") {
                Some((si, suite)) => format!("{si}:\n    {suite}"),
                None => geste,
            };
            match tirer(4) {
                0 => s.push_str(&format!(
                    "essayer:\n    tout ou rien:\n        {}\n        juste()\n        échouer(\"non\")\nsauf ErreurContrat comme e:\n    échouer(e)\nsauf:\n    rien\n",
                    geste.replace('\n', "\n        ")
                )),
                _ => s.push_str(&format!("{geste}\n")),
            }
            for _ in 0..tirer(3) {
                s.push_str("juste()\n");
            }
        }
        s.push_str("juste()\n");
        let (_, resultat) = executer(&s);
        assert!(resultat.is_ok(), "{resultat:?}\n{s}");
    }
}

// ------------------------------------------------------- les trois ensemble

#[test]
fn les_trois_ensemble() {
    verifier(
        r#"
classe Compte:
    fonction __créer__(soi):
        soi.crédit = 500000 parce que "dépôt d'ouverture"
        soi.débit = 0
compte = Compte()
toujours solde = compte.crédit - compte.débit parce que "règle du solde"

fonction retirer(montant):
    tout ou rien:
        compte.débit += montant parce que f"retrait de {montant}"
        afficher("pendant :", solde)
        exige solde >= 0, "Solde insuffisant"

retirer(100000)
afficher("validé :", solde)
essayer:
    retirer(900000)
sauf comme e:
    afficher(e)
afficher("annulé :", solde)
pourquoi solde en clair
"#,
        "pendant : 400000
validé : 400000
pendant : -500000
Solde insuffisant
annulé : 400000
Solde : 400 000

Composition
  Compte.crédit : 500 000
  Compte.débit : - 100 000

Justifications
  Solde : règle du solde
  Compte.crédit : dépôt d'ouverture
  Compte.débit : retrait de 100000",
    );
}

// ------------------------------------------------ tout ou rien, en mémoire

#[test]
fn un_bloc_ne_copie_pas_une_grande_collection() {
    // Écrire une clé dans un dictionnaire de 20 000 entrées, 2 000 fois : la
    // copie à chaque bloc demanderait 40 millions d'entrées.
    let source = "\
d = {}
pour n dans intervalle(20000):
    d[n] = n
l = [n pour n dans intervalle(20000)]
pour i dans intervalle(2000):
    essayer:
        tout ou rien:
            d[i] = -1
            d[\"neuve\"] = 1
            l[i] = -1
            l.ajouter(0)
            échouer(\"non\")
    sauf:
        rien
afficher(d[5], longueur(d), l[5], longueur(l), somme(l))
";
    let debut = std::time::Instant::now();
    verifier(source, "5 20000 5 20000 199990000");
    assert!(debut.elapsed().as_secs() < 20, "{:?}", debut.elapsed());
}

#[test]
fn un_journal_se_mele_aux_copies() {
    // Un petit changement, puis un grand ; dedans, puis dehors.
    verifier(
        r#"
l = [3, 1, 2]
d = {"a": 1, "b": 2}
fonction essai(f):
    essayer:
        tout ou rien:
            f()
            échouer("non")
    sauf:
        rien
    afficher(l, d)
fonction a():
    l[0] = 9
    l.ajouter(4)
    l.trier()
    l[0] = 7
    d["c"] = 3
    d["a"] = 0
    d.retirer("b")
    d["b"] = 5
essai(a)
fonction b():
    l.ajouter(1)
    d["z"] = 1
    tout ou rien:
        l[0] = 0
        l.inverser()
        d["a"] = 9
        supprimer d["z"]
    l.ajouter(5)
    d["z"] = 2
essai(b)
fonction c():
    l.trier()
    tout ou rien:
        l.ajouter(8)
        l[1] = 8
    tout ou rien:
        l.ajouter(1)
        d["n"] = l
        échouer("dedans")
    sauf:
        afficher(l, "n" dans d)
essai(c)
"#,
        "[3, 1, 2] {\"a\": 1, \"b\": 2}
[3, 1, 2] {\"a\": 1, \"b\": 2}
[1, 8, 3, 8] faux
[3, 1, 2] {\"a\": 1, \"b\": 2}",
    );
}

// --------------------------------------------- tout ou rien, hors mémoire

/// Une base d'essai qui note ce qu'on lui demande.
const BASE: &str = r#"
importer transactions
traces = []
classe Base:
    fonction __créer__(soi, nom="b", refuse=""):
        soi.nom = nom
        soi.refuse = refuse
    fonction demander(soi, quoi):
        afficher(f"{soi.nom}.{quoi}")
        si quoi == soi.refuse:
            échouer(ErreurFichier(f"{quoi} refusé"))
    fonction commencer(soi):
        soi.demander("commencer")
    fonction valider(soi):
        soi.demander("valider")
    fonction annuler(soi):
        soi.demander("annuler")
    fonction poser(soi, n):
        soi.demander(f"poser {n}")
    fonction revenir(soi, n):
        soi.demander(f"revenir {n}")
    fonction lâcher(soi, n):
        soi.demander(f"lâcher {n}")
"#;

#[test]
fn une_base_valide_ou_annule_avec_le_bloc() {
    verifier(
        &format!(
            "{BASE}
b = Base()
x = 1
tout ou rien:
    transactions.participer(b)
    transactions.participer(b)
    x = 2
    transactions.après_validation(fonction(): afficher(\"après\", x, transactions.en_cours()))
    afficher(\"corps\", transactions.en_cours())
afficher(x, transactions.en_cours())
tout ou rien:
    transactions.participer(b)
    x = 3
    transactions.après_validation(fonction(): afficher(\"jamais\"))
    échouer(\"non\")
sauf comme e:
    afficher(e, x)
"
        ),
        "b.commencer\ncorps vrai\nb.valider\naprès 2 faux\n2 faux\nb.commencer\nb.annuler\nnon 2",
    );
}

#[test]
fn un_bloc_interieur_est_un_point_de_sauvegarde() {
    verifier(
        &format!(
            "{BASE}
b = Base()
tout ou rien:
    transactions.participer(b)
    tout ou rien:
        afficher(\"un\")
    tout ou rien:
        échouer(\"dedans\")
    sauf:
        afficher(\"rattrapé\")
afficher()
tout ou rien:
    tout ou rien:
        transactions.participer(b)
    tout ou rien:
        transactions.compenser(fonction(): afficher(\"compense\"))
    échouer(\"dehors\")
sauf:
    rien
"
        ),
        "b.commencer\nb.poser 1\nun\nb.lâcher 1\nb.poser 1\nb.revenir 1\nrattrapé\nb.valider\n\nb.commencer\nb.poser 1\nb.lâcher 1\nb.annuler\ncompense",
    );
}

#[test]
fn une_validation_refusee_remet_la_memoire() {
    verifier(
        &format!(
            "{BASE}
b = Base(\"b\", \"valider\")
l = []
tout ou rien:
    transactions.participer(b)
    l.ajouter(1)
    transactions.compenser(fonction(): afficher(\"compense\", l))
sauf comme e:
    afficher(e, l)
"
        ),
        "b.commencer\nb.valider\ncompense [1]\nvalider refusé []",
    );
}

#[test]
fn une_validation_incertaine_ne_compense_pas() {
    let source = format!(
        "{BASE}
classe Perdue(Base):
    fonction valider(soi):
        échouer(transactions.ErreurIncertaine(\"connexion perdue\"))
tout ou rien:
    transactions.participer(Perdue())
    transactions.compenser(fonction(): afficher(\"compense\"))
"
    );
    let (sortie, resultat) = executer(&source);
    assert_eq!(sortie, "b.commencer\n");
    let (_, message, aide, _) = resultat.unwrap_err();
    assert_eq!(message, "ErreurIncertaine : connexion perdue");
    assert!(aide.unwrap().contains("rien n'a été compensé"));
}

#[test]
fn les_compensations_remontent_le_temps() {
    let source = format!(
        "{BASE}
tout ou rien:
    transactions.compenser(fonction(): afficher(1))
    transactions.compenser(fonction(): échouer(\"panne\"))
    transactions.compenser(fonction(): afficher(3))
    échouer(\"non\")
"
    );
    let (sortie, resultat) = executer(&source);
    assert_eq!(sortie, "3\n1\n");
    let (_, message, aide, _) = resultat.unwrap_err();
    assert_eq!(message, "non");
    assert!(aide.unwrap().contains("une compensation a échoué : panne"));
}

#[test]
fn une_annulation_interieure_manquee_bloque_la_suite() {
    let source = format!(
        "{BASE}
b = Base(\"b\", \"revenir 1\")
tout ou rien:
    transactions.participer(b)
    tout ou rien:
        échouer(\"dedans\")
    sauf:
        rien
"
    );
    let (sortie, resultat) = executer(&source);
    assert_eq!(sortie, "b.commencer\nb.poser 1\nb.revenir 1\nb.annuler\n");
    let (_, message, _, _) = resultat.unwrap_err();
    assert!(message.contains("ne peut pas être validé"), "{message}");
}

#[test]
fn deux_bases_ne_se_melangent_pas() {
    verifier(
        &format!(
            "{BASE}
tout ou rien:
    transactions.participer(Base(\"un\"))
    transactions.participer(Base(\"deux\"))
sauf ErreurValeur comme e:
    afficher(e)
essayer:
    transactions.participer(Base())
sauf ErreurValeur comme e:
    afficher(e)
"
        ),
        "un.commencer\nun.annuler\nce bloc « tout ou rien » emploie déjà une autre base\ntransactions.participer() s'emploie dans un bloc « tout ou rien »",
    );
}

#[test]
fn rejouer_recommence_apres_un_conflit() {
    verifier(
        r#"
importer transactions
essais = []
fonction virer():
    essais.ajouter(1)
    si longueur(essais) < 3:
        échouer(transactions.ErreurConflit("occupé"))
    retourner "fait"
afficher(transactions.rejouer(virer), longueur(essais))
essayer:
    transactions.rejouer(fonction(): échouer(transactions.ErreurConflit("toujours")), essais=2)
sauf transactions.ErreurConflit comme e:
    afficher(e)
"#,
        "fait 3\ntoujours",
    );
}

#[test]
fn une_action_d_apres_qui_echoue_le_dit() {
    let (sortie, resultat) = executer(
        "importer transactions\nl = []\ntout ou rien:\n    l.ajouter(1)\n    transactions.après_validation(fonction(): échouer(\"panne\"))\n    transactions.après_validation(fonction(): afficher(l))\n",
    );
    assert_eq!(sortie, "[1]\n");
    let (_, message, aide, _) = resultat.unwrap_err();
    assert_eq!(message, "panne");
    assert!(aide.unwrap().contains("le bloc est validé"));
}
