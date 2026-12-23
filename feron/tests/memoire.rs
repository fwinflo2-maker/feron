//! Libération des valeurs qui se désignent entre elles.

use feron::executer;

fn sortie(source: &str) -> String {
    let mut octets = Vec::new();
    if let Err(e) = executer(source, &mut octets) {
        panic!("{}", e.afficher(source, "essai"));
    }
    String::from_utf8(octets).unwrap()
}

/// Exécute `source` dans une fonction, puis renvoie le nombre de valeurs libérées.
fn liberees(source: &str) -> i64 {
    let corps = source.replace('\n', "\n    ");
    let programme = format!(
        "importer programme\nclasse Objet:\n    rien\nfonction essai():\n    {corps}\nprogramme.libérer()\nessai()\nafficher(programme.libérer())\nafficher(programme.libérer())\n"
    );
    let sortie = sortie(&programme);
    let mut lignes = sortie.lines();
    let nombre = lignes.next().unwrap().parse().unwrap();
    assert_eq!(
        lignes.next(),
        Some("0"),
        "tout part du premier coup : {source}"
    );
    nombre
}

#[test]
fn les_cercles_sont_liberes() {
    for (source, nombre) in [
        ("a = Objet()\na.soi_même = a", 1),
        ("a, b = Objet(), Objet()\na.b, b.a = b, a", 2),
        // Une liste entre un parent et ses enfants.
        ("p, e = Objet(), Objet()\np.enfants = [e]\ne.parent = p", 3),
        ("l = []\nl.ajouter(l)", 1),
        ("l = [1]\nl.insérer(0, (l,))", 2),
        ("l = [1]\nl += [l]", 1),
        ("l = [1]\nl[0:1] = [l]", 1),
        ("l = [1]\nl[0] = l", 1),
        ("d = {}\nd[\"soi\"] = d", 1),
        // Une fonction qui se rappelle elle-même : sa variable et elle.
        (
            "fonction f(n):\n    retourner f(n - 1) si n sinon 0\nf(3)",
            2,
        ),
    ] {
        assert_eq!(liberees(source), nombre, "{source}");
    }
}

#[test]
fn une_methode_gardee_par_son_objet_est_liberee() {
    let source = "\
importer programme
classe Bouton:
    fonction cliquer(soi):
        retourner 1
fonction essai():
    b = Bouton()
    b.action = b.cliquer
    b.action()
essai()
afficher(programme.libérer())
";
    // Le bouton et sa méthode ; la classe sert encore.
    assert_eq!(sortie(source), "2\n");
}

#[test]
fn rien_d_utile_n_est_libere() {
    let source = "\
importer programme
classe Noeud:
    fonction __créer__(soi, nom, parent=rien):
        soi.nom = nom
        soi.parent = parent
        soi.enfants = []
        si parent est différent de rien:
            parent.enfants.ajouter(soi)
fonction compteur():
    n = 0
    fonction suivant():
        copie = [n]
        retourner suivant
    retourner suivant
racine = Noeud(\"racine\")
feuille = Noeud(\"feuille\", Noeud(\"branche\", racine))
racine = rien
garde = {\"f\": compteur()}
afficher(programme.libérer())
# La racine n'est plus tenue que par ses descendants.
afficher(feuille.parent.parent.nom, feuille.parent.parent.enfants[0].enfants[0].nom)
afficher(garde[\"f\"]() == garde[\"f\"])
feuille = rien
afficher(programme.libérer())
"
    .replace("parent est différent de rien", "parent != rien");
    assert_eq!(sortie(&source), "0\nracine feuille\nvrai\n6\n");
}

/// Pendant un calcul, une valeur n'est parfois tenue que par l'évaluateur.
#[test]
fn les_valeurs_en_cours_de_calcul_restent() {
    let source = "\
importer programme
classe Objet:
    fonction __créer__(soi, n):
        soi.n = n
        soi.moi = soi
        programme.libérer()
    fonction valeur(soi):
        programme.libérer()
        retourner soi.n
fonction somme_de(a, b):
    programme.libérer()
    retourner a.valeur() + b.valeur()
afficher(somme_de(Objet(1), Objet(2)), [o.valeur() pour o dans [Objet(3), Objet(4)]])
essayer:
    tout ou rien:
        gardé = Objet(5)
        gardé.moi = rien
        gardé = rien
        programme.libérer()
        échouer(\"non\")
sauf:
    afficher(programme.libérer())
";
    let sortie = sortie(source);
    assert!(sortie.starts_with("3 [3, 4]\n"), "{sortie}");
}

/// Des graphes tirés au hasard : ce que le programme atteint ne change pas, et
/// tout disparaît quand il n'atteint plus rien.
#[test]
fn des_graphes_au_hasard() {
    let source = "\
importer hasard, programme
classe N:
    fonction __créer__(soi, nom):
        soi.nom = nom
        soi.liens = []
        soi.carte = {}
fonction visiter(départ):
    vus = {}
    à_voir = [départ]
    tant que à_voir:
        n = à_voir.retirer()
        si non (n.nom dans vus):
            vus[n.nom] = vrai
            à_voir += n.liens
            pour v dans n.carte.valeurs():
                à_voir.ajouter(v[0])
    retourner trier(vus.clés())
fonction essai(graine):
    hasard.graine(graine)
    tous = [N(i) pour i dans intervalle(30)]
    pour i dans intervalle(hasard.nombre(0, 60)):
        a, b = hasard.choisir(tous), hasard.choisir(tous)
        si hasard.nombre(0, 1):
            a.liens.ajouter(b)
        sinon:
            a.carte[b.nom] = (b, a)
    racine = tous[0]
    avant = visiter(racine)
    tous = rien
    a = rien
    b = rien
    programme.libérer()
    si visiter(racine) != avant:
        échouer(f\"graphe {graine} abîmé\")
    si programme.libérer() != 0:
        échouer(f\"graphe {graine} : deuxième passage utile\")
pour g dans intervalle(300):
    essai(g)
    programme.libérer()
afficher(programme.libérer())
";
    assert_eq!(sortie(source), "0\n");
}

/// Les valeurs que suit le ramasseur se libèrent aussi sans récursion : une
/// longue chaîne ne remplit pas la pile.
#[test]
fn les_longues_chaines_se_liberent() {
    for maillon in [
        "o = Objet()\n    o.suivant = m\n    m = o",
        "l = []\n    l.ajouter(m)\n    m = l",
        "d = {}\n    d[\"suivant\"] = m\n    m = d",
        "m = envelopper(m)",
    ] {
        let programme = format!(
            "classe Objet:\n    rien\nfonction envelopper(v):\n    fonction lire():\n        retourner v\n    retourner lire\nm = rien\npour i dans intervalle(100000):\n    {maillon}\nm, o, l, d = rien, rien, rien, rien\nafficher(\"fini\")\n"
        );
        assert_eq!(sortie(&programme), "fini\n", "{maillon}");
    }
}
