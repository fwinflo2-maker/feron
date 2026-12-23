//! Le modèle objet : membres déclarés, visibilité, héritage, interfaces, et
//! le vocabulaire qui les accompagne.

use feron::erreurs::Genre;

fn sortie(source: &str) -> String {
    let mut octets = Vec::new();
    if let Err(e) = feron::executer(source, &mut octets) {
        panic!("{}", e.afficher(source, "essai"));
    }
    String::from_utf8(octets).unwrap()
}

fn echec(source: &str) -> (Genre, String) {
    match feron::executer(source, &mut Vec::new()) {
        Ok(_) => panic!("aucune erreur pour :\n{source}"),
        Err(e) => (e.genre, e.message),
    }
}

#[track_caller]
fn refuse(source: &str, genre: Genre, extrait: &str) {
    let (g, message) = echec(source);
    assert!(
        g == genre && message.contains(extrait),
        "{g} : {message}\nattendu : {genre} : {extrait}"
    );
}

const COMPTE: &str = "\
classe Compte:
    attribut constant titulaire: texte
    attribut privé solde: décimal = 0
    attribut protégé mouvements = []

    constructeur(soi, titulaire):
        soi.titulaire = titulaire

    fonction déposer(soi, montant):
        soi.solde += montant
        soi.mouvements.ajouter(montant)

    fonction plus_riche_que(soi, autre):
        renvoyer soi.solde > autre.solde

    fonction privée remettre_à_zéro(soi):
        soi.solde = 0

    fonction fermer(soi):
        soi.remettre_à_zéro()

    propriété disponible(soi):
        renvoyer soi.solde

    propriété modifiée disponible(soi, valeur):
        exige valeur >= 0
        soi.solde = valeur
";

fn avec_compte(suite: &str) -> String {
    format!("{COMPTE}\n{suite}")
}

#[test]
fn attributs_declares_et_proprietes() {
    let source = avec_compte(
        "a = Compte(\"Awa\")\nb = Compte(\"Binta\")\na.déposer(5)\nb.déposer(2)\n\
         afficher(a.titulaire, a.disponible, b.disponible, a.plus_riche_que(b))\n\
         a.disponible = 9\na.disponible += 1\nafficher(a.disponible)\na.fermer()\nafficher(a.disponible)\n",
    );
    assert_eq!(sortie(&source), "Awa 5 2 vrai\n10\n0\n");
}

#[test]
fn chaque_objet_a_sa_propre_liste() {
    let source = "classe Panier:\n    attribut articles = []\na = Panier()\nb = Panier()\n\
                  a.articles.ajouter(1)\nafficher(a.articles, b.articles)\n";
    assert_eq!(sortie(source), "[1] []\n");
}

#[test]
fn la_visibilite_est_verifiee_par_le_langage() {
    let a = "a = Compte(\"Awa\")\n";
    for (code, extrait) in [
        ("afficher(a.solde)", "« solde » est privé"),
        ("a.solde = 3", "« solde » est privé"),
        ("a.solde += 3", "« solde » est privé"),
        ("supprimer a.solde", "« solde » est privé"),
        ("a.remettre_à_zéro()", "« remettre_à_zéro » est privée"),
        ("f = a.remettre_à_zéro", "« remettre_à_zéro » est privée"),
        ("Compte.remettre_à_zéro(a)", "« remettre_à_zéro » est privée"),
        ("a.mouvements", "« mouvements » est protégé"),
        ("classe E hérite de Compte:\n    fonction voir(soi):\n        renvoyer soi.solde\nE(\"x\").voir()", "« solde » est privé"),
        ("fonction f(soi):\n    renvoyer soi.solde\nf(a)", "« solde » est privé"),
        ("classe Autre:\n    attribut x = 1\n    fonction voir(soi, c):\n        renvoyer c.solde\nAutre().voir(a)", "« solde » est privé"),
    ] {
        refuse(&avec_compte(&format!("{a}{code}\n")), Genre::Attribut, extrait);
    }
}

#[test]
fn un_heritier_emploie_les_membres_proteges() {
    let source = avec_compte(
        "classe Suivi hérite de Compte:\n    fonction nombre(soi):\n        renvoyer longueur(soi.mouvements)\n\
         s = Suivi(\"Awa\")\ns.déposer(4)\nafficher(s.nombre(), s.disponible)\n",
    );
    assert_eq!(sortie(&source), "1 4\n");
}

#[test]
fn les_fonctions_sans_nom_d_une_classe_ont_ses_droits() {
    let source = "classe Tri:\n    attribut privé poids = 2\n    fonction trier(soi, liste):\n        \
                  renvoyer [x * soi.poids pour chaque x dans trier(liste, clé=fonction(x): x * soi.poids)]\n\
                  afficher(Tri().trier([3, 1]))\n";
    assert_eq!(sortie(source), "[2, 6]\n");
}

#[test]
fn constantes_et_attributs_fermes() {
    let a = "a = Compte(\"Awa\")\n";
    for (code, extrait) in [
        ("a.titulaire = \"B\"", "constant"),
        ("supprimer a.titulaire", "constant"),
        ("a.titre = 1", "ne déclare pas d'attribut « titre »"),
        ("a.déposer = 1", "ne reçoit pas de valeur"),
    ] {
        refuse(
            &avec_compte(&format!("{a}{code}\n")),
            Genre::Attribut,
            extrait,
        );
    }
    refuse(
        "constante A = 1\nA = 2\n",
        Genre::Syntaxe,
        "la constante « A »",
    );
    refuse(
        "constante A = 1\nA += 2\n",
        Genre::Syntaxe,
        "la constante « A »",
    );
    refuse(
        "fonction f():\n    constante A = 1\n    pour A dans [1]:\n        rien\n",
        Genre::Syntaxe,
        "la constante « A »",
    );
    refuse(
        "pour i dans [1]:\n    constante A = 1\n",
        Genre::Syntaxe,
        "boucle",
    );
    refuse(
        "classe C:\n    constante A = 1\nC.A = 2\n",
        Genre::Attribut,
        "constant",
    );
    refuse(
        "classe C:\n    constante A = 1\nC().A = 2\n",
        Genre::Attribut,
        "constant",
    );
    // La même lettre dans une autre fonction est une autre variable.
    assert_eq!(
        sortie("constante A = 1\nfonction f():\n    A = 2\n    renvoyer A\nafficher(A, f())\n"),
        "1 2\n"
    );
}

#[test]
fn un_objet_incomplet_ne_sort_pas_du_constructeur() {
    refuse(
        "classe C:\n    attribut x\nC()\n",
        Genre::Attribut,
        "l'objet C est incomplet : « x »",
    );
    refuse(
        "classe C:\n    attribut x\n    constructeur(soi):\n        afficher(soi.x)\nC()\n",
        Genre::Attribut,
        "n'a pas encore reçu de valeur",
    );
    refuse(
        "classe A:\n    attribut x\n    constructeur(soi):\n        soi.x = 1\nclasse B hérite de A:\n    constructeur(soi):\n        rien\nB()\n",
        Genre::Attribut,
        "incomplet",
    );
    // Une erreur du constructeur n'affecte pas la variable.
    let source = "classe C:\n    attribut x = 1\n    constructeur(soi):\n        échouer(\"non\")\nc = rien\nessayer:\n    c = C()\nrattraper:\n    afficher(c)\n";
    assert_eq!(sortie(source), "rien\n");
}

#[test]
fn classes_abstraites_et_interfaces() {
    let formes = "interface Mesurable:\n    fonction aire(soi) -> décimal\n    propriété nom(soi)\n\n\
                  classe abstraite Forme respecte Mesurable:\n    fonction abstraite périmètre(soi)\n    \
                  fonction décrire(soi):\n        renvoyer f\"{soi.nom} {soi.aire()} {soi.périmètre()}\"\n\n";
    let carre = "classe Carré hérite de Forme:\n    attribut nom = \"carré\"\n    attribut côté\n    \
                 constructeur(soi, côté):\n        soi.côté = côté\n    fonction aire(soi):\n        renvoyer soi.côté ** 2\n    \
                 fonction périmètre(soi):\n        renvoyer 4 * soi.côté\n";
    assert_eq!(
        sortie(&format!("{formes}{carre}c = Carré(2)\nafficher(c.décrire(), c est un Mesurable, c est une Forme, 3 est un Mesurable)\n")),
        "carré 4 8 vrai vrai faux\n"
    );
    refuse(
        &format!("{formes}Forme()\n"),
        Genre::Type,
        "Forme est une classe abstraite",
    );
    refuse(
        &format!("{formes}Mesurable()\n"),
        Genre::Type,
        "Mesurable est une interface",
    );
    refuse(
        &format!("{formes}classe X hérite de Forme:\n    rien\n"),
        Genre::Type,
        "la classe X doit définir",
    );
    refuse(
        &format!("{formes}classe X hérite de Mesurable:\n    rien\n"),
        Genre::Type,
        "est une interface",
    );
    refuse(
        &format!("{formes}classe X respecte Forme:\n    rien\n"),
        Genre::Type,
        "attend une interface",
    );
    refuse(
        &format!("{formes}classe X respecte Mesurable:\n    attribut nom = 1\n    fonction aire(soi, autre):\n        rien\n"),
        Genre::Type,
        "n'accepte pas le nombre de valeurs promis",
    );
    refuse(
        "interface I:\n    fonction f(soi):\n        rien\n",
        Genre::Syntaxe,
        "n'a pas de corps",
    );
    refuse(
        "interface I:\n    attribut x = 1\n",
        Genre::Syntaxe,
        "n'a pas d'attribut",
    );
    refuse(
        "classe C:\n    fonction abstraite f(soi)\n",
        Genre::Syntaxe,
        "classe abstraite",
    );
}

#[test]
fn classes_et_fonctions_finales() {
    refuse(
        "classe finale A:\n    rien\nclasse B hérite de A:\n    rien\n",
        Genre::Type,
        "classe finale",
    );
    refuse(
        "classe A:\n    fonction finale f(soi):\n        rien\nclasse B hérite de A:\n    fonction f(soi):\n        rien\n",
        Genre::Type,
        "fonction finale",
    );
    refuse(
        "classe A:\n    attribut privé x = 1\nclasse B hérite de A:\n    attribut x = 2\n",
        Genre::Type,
        "déjà un membre privé",
    );
    refuse(
        "classe A:\n    attribut protégé x = 1\nclasse B hérite de A:\n    attribut public x = 2\n",
        Genre::Type,
        "visibilité",
    );
}

#[test]
fn membres_partages_et_statiques() {
    let source = "classe Jeton:\n    attribut partagé privé nombre = 0\n    attribut rang = 0\n    constructeur(soi):\n        \
                  Jeton.nombre += 1\n        soi.rang = Jeton.nombre\n    fonction statique total():\n        renvoyer Jeton.nombre\n\
                  Jeton()\nj = Jeton()\nafficher(j.rang, Jeton.total())\n";
    assert_eq!(sortie(source), "2 2\n");
    refuse(
        "classe J:\n    attribut partagé privé n = 0\nafficher(J.n)\n",
        Genre::Attribut,
        "privé",
    );
    refuse(
        "classe J:\n    attribut partagé n = 0\nJ().n = 1\n",
        Genre::Attribut,
        "partagé",
    );
}

#[test]
fn identite_egalite_et_copie() {
    let source = "classe P:\n    attribut x = 1\n    fonction __égal__(soi, autre):\n        renvoyer soi.x == autre.x\n\
                  a = P()\nb = P()\nc = a\nd = copier(a)\nd.x = 2\n\
                  afficher(a == b, a est b, a est c, a == d, a.x, rien est rien, 1 est 1.0)\n";
    assert_eq!(sortie(source), "vrai faux vrai faux 1 vrai faux\n");
}

#[test]
fn les_accords_sont_verifies_avec_leur_correction() {
    let e = feron::analyser("classe C:\n    attribut privée x = 1\n")
        .err()
        .unwrap();
    assert_eq!(e.aide.as_deref(), Some("écrivez « privé »"));
    let e = feron::analyser("classe C:\n    fonction privé f(soi):\n        rien\n")
        .err()
        .unwrap();
    assert_eq!(e.aide.as_deref(), Some("écrivez « privée »"));
    refuse(
        "fonction privée f():\n    rien\n",
        Genre::Syntaxe,
        "s'emploie dans une classe",
    );
}

#[test]
fn les_nouveaux_mots_restent_des_noms() {
    let source = "\
renvoyer = 1
rattraper = 2
enfin = 3
chaque = 4
attribut = 5
interface = 6
constante = 7
est = 8
pas = 9
privé = 10
pour chaque dans [chaque]:
    afficher(renvoyer, rattraper, enfin, chaque, attribut, interface, constante, est, pas, privé)
fonction interne(un):
    retourner un
classe Classe:
    privé = 1
    interne = 2
    fonction finale(soi):
        retourner soi.privé + soi.interne
    fonction constructeur(soi):
        retourner \"ordinaire\"
afficher(interne(3), Classe().finale(), Classe().constructeur())
";
    assert_eq!(sortie(source), "1 2 3 4 5 6 7 8 9 10\n3 3 ordinaire\n");
    // Une fonction du programme garde son nom, même au début d'une ligne.
    let source = "fonction renvoyer(x):\n    afficher(x)\nfonction f():\n    renvoyer(2)\n    retourner 3\nafficher(f())\n";
    assert_eq!(sortie(source), "2\n3\n");
    let source = "fonction rattraper(x):\n    afficher(x)\nrattraper(2)\n";
    assert_eq!(sortie(source), "2\n");
}

#[test]
fn le_vocabulaire_recent() {
    let source = "\
importer racine comme r, pi depuis maths
fonction f(x):
    essayer:
        si x pas dans [1, 2]:
            échouer(\"absent\")
        renvoyer (x + 1) * 2
    rattraper ErreurType, ErreurValeur:
        renvoyer
    rattraper comme e:
        renvoyer e.message
    enfin:
        afficher(\"fini\")
afficher(f(1), f(5), r(9), pi > 3)
afficher([a + b pour chaque (a, b) dans [(1, 2)]], non 3 pas dans [3])
";
    assert_eq!(sortie(source), "fini\nfini\n4 absent 3.0 vrai\n[3] vrai\n");
}

#[test]
fn un_accent_ecrit_a_part_donne_le_meme_nom() {
    let source = "e\u{301}le\u{300}ve = 3\nafficher(\u{e9}l\u{e8}ve)\nboucle = [1]\npour x dans boucle:\n    arre\u{302}ter\n";
    assert_eq!(sortie(source), "3\n");
}

#[test]
fn les_classes_anciennes_gardent_leur_liberte() {
    let source = "classe A:\n    fonction __créer__(soi):\n        soi.x = 1\nclasse B(A):\n    rien\nb = B()\nb.y = 2\nafficher(b.x + b.y)\n";
    assert_eq!(sortie(source), "3\n");
}

#[test]
fn parent_saute_les_classes_sans_version() {
    let source = "\
classe abstraite A:
    fonction abstraite f(soi)
classe B hérite de A:
    fonction f(soi):
        renvoyer 1
classe C hérite de B:
    fonction f(soi):
        renvoyer parent().f() + 1
afficher(C().f())
classe D hérite de A:
    fonction f(soi):
        renvoyer parent().f()
";
    assert_eq!(sortie(source), "2\n");
    refuse(&format!("{source}D().f()\n"), Genre::Attribut, "abstraite");
}

#[test]
fn un_module_peut_reprendre_un_nom_de_feron() {
    let ici = std::env::temp_dir().join(format!("feron_noms_{}", std::process::id()));
    std::fs::create_dir_all(&ici).unwrap();
    std::fs::write(
        ici.join("outils.fe"),
        "fonction copier(x):\n    retourner [x, x]\nfonction trier(x):\n    retourner 7\n",
    )
    .unwrap();
    std::fs::write(ici.join("essai.fe"), "importer outils\nimporter trier depuis outils\nafficher(outils.copier(1), trier(2))\nafficher(copier([3]))\n").unwrap();
    let sortie = std::process::Command::new(env!("CARGO_BIN_EXE_feron"))
        .arg("essai.fe")
        .current_dir(&ici)
        .output()
        .unwrap();
    std::fs::remove_dir_all(&ici).unwrap();
    assert_eq!(
        String::from_utf8(sortie.stdout)
            .unwrap()
            .replace("\r\n", "\n"),
        "[1, 1] 7\n[3]\n"
    );
}

#[test]
fn n_est_pas_nie_est() {
    let source = "\
n = 3
x = rien
afficher(x n'est pas rien, n n'est pas rien, n n’est pas un texte, non n n'est pas rien)
si n n'est pas rien et x est rien:
    afficher('n')
";
    assert_eq!(sortie(source), "faux vrai vrai faux\nn\n");
    // « n » reste un nom comme un autre, et l'apostrophe ouvre toujours un texte.
    let source = "n = 'est pas'\nafficher(n, 'n\\'est pas')\n";
    assert_eq!(sortie(source), "est pas n'est pas\n");
}

#[test]
fn un_attribut_declare_garde_son_type() {
    let classe = "\
classe Nœud:
    attribut valeur: entier = 0
    attribut suivant: Nœud = rien
    attribut notes: liste[décimal] = []
    attribut titre: texte ou rien = \"a\"

n = Nœud()
n.suivant = Nœud()
n.titre = rien
n.notes = [1, 2.5]
";
    assert_eq!(
        sortie(&format!("{classe}afficher(n.notes, n.titre)")),
        "[1, 2.5] rien\n"
    );
    for (faux, dit) in [
        ("n.valeur = \"x\"", "entier"),
        ("n.suivant = 5", "Nœud"),
        ("n.notes = [1, \"a\"]", "décimal"),
        ("n.titre = 4", "texte"),
        ("n.valeur += 0.5", "entier"),
    ] {
        refuse(&format!("{classe}{faux}"), Genre::Type, dit);
    }
    // Un refus laisse l'ancienne valeur.
    let garde = "essayer:\n    n.notes = [\"a\"]\nsauf ErreurType:\n    afficher(n.notes)\n";
    assert_eq!(sortie(&format!("{classe}{garde}")), "[1, 2.5]\n");
}

#[test]
fn les_annotations_de_fonction_restent_indicatives_sans_option() {
    let source = "fonction f(x: entier) -> texte:\n    renvoyer x\nafficher(f(\"a\"), f(2))";
    assert_eq!(sortie(source), "a 2\n");
}
