//! `modifie x` : une fonction change une variable du dehors.

use feron::erreurs::Genre;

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

#[test]
fn change_une_variable_du_programme() {
    let source = "\
total = 0
nombre = 0
fonction ajouter(prix):
    \"Compte un achat.\"
    modifie total, nombre
    total += prix
    nombre = nombre + 1
pour chaque p dans [5, 7]:
    ajouter(p)
afficher(total, nombre)
";
    assert_eq!(sortie(source), "12 2\n");
    // Sans le mot, rien ne change : la variable reste celle de la fonction.
    let sans = "x = 1\nfonction f():\n    x = 2\n    renvoyer x\nafficher(f(), x)\n";
    assert_eq!(sortie(sans), "2 1\n");
}

#[test]
fn change_celle_de_la_fonction_qui_entoure() {
    let source = "\
n = 100
fonction compteur():
    n = 0
    fonction suivant():
        fonction interieure():
            modifie n
            n += 1
        interieure()
        renvoyer n
    renvoyer suivant
a = compteur()
b = compteur()
a()
a()
afficher(a(), b(), n)
";
    assert_eq!(sortie(source), "3 1 100\n");
    let methode = "\
total = 0
classe Caisse:
    total = 50
    fonction encaisser(soi, x):
        modifie total
        total += x
Caisse().encaisser(3)
afficher(total, Caisse.total)
";
    assert_eq!(sortie(methode), "3 50\n");
}

#[test]
fn boucles_suppression_et_retour() {
    let source = "\
i = 0
x = 1
fonction f():
    modifie i
    pour i dans [1, 2, 3]:
        si i == 2:
            renvoyer i
fonction g():
    modifie x
    supprimer x
f()
g()
essayer:
    afficher(i, x)
rattraper ErreurNom:
    afficher(i, \"supprimé\")
";
    assert_eq!(sortie(source), "2 supprimé\n");
}

/// Une variable lue avant l'appel garde sa valeur, dans les deux moteurs.
#[test]
fn l_ordre_de_lecture_est_garde() {
    let source = "\
x = 1
fonction f():
    modifie x
    x += 10
    renvoyer x
afficher(x + f(), x)
afficher(f() + x)
afficher(x < f(), [x, f(), x])
fonction g():
    renvoyer x * 1000 + f()
afficher(g())
s = 0
tant que x < 60:
    s += x + f()
afficher(s, x)
";
    assert_eq!(
        sortie(source),
        "12 11\n42\nvrai [31, 41, 41]\n41051\n112 61\n"
    );
}

#[test]
fn tout_ou_rien_remet_la_variable() {
    let source = "\
solde = 10
fonction retirer(n):
    modifie solde
    solde -= n
    exige solde >= 0, \"solde insuffisant\"
essayer:
    tout ou rien:
        autre = 1
        retirer(4)
        autre = 2
        retirer(100)
rattraper comme e:
    afficher(e, solde)
tout ou rien:
    retirer(4)
afficher(solde)
";
    assert_eq!(sortie(source), "solde insuffisant 10\n6\n");
    let dans_une_fonction = "\
a = 1
fonction change():
    modifie a
    a += 1
fonction essai():
    modifie a
    b = 1
    fonction dedans():
        modifie b
        b += 1
        change()
    a = 5
    essayer:
        tout ou rien:
            a = 6
            dedans()
            essayer:
                tout ou rien:
                    dedans()
                    1 / 0
            rattraper ErreurCalcul:
                afficher(a, b)
            dedans()
            afficher(a, b)
            1 / 0
    rattraper ErreurCalcul:
        renvoyer a, b
afficher(essai(), a)
";
    assert_eq!(sortie(dans_une_fonction), "7 2\n8 3\n(5, 1) 5\n");
}

#[test]
fn pourquoi_suit_la_variable() {
    let source = "\
total = 1
fonction ajouter(n):
    modifie total
    total = total + n
ajouter(4)
essayer:
    tout ou rien:
        ajouter(9)
        1 / 0
rattraper ErreurCalcul:
    rien
pourquoi total
";
    let s = sortie(source);
    assert!(
        s.contains("total") && s.contains('5') && s.contains("n"),
        "{s}"
    );
    assert!(!s.contains("14") && !s.contains('9'), "{s}");
}

/// Une question annule ce qu'elle a changé, variables empruntées comprises.
#[test]
fn pourquoi_ne_change_pas_la_variable() {
    let source = "\
total = 1
fonction ajouter(x):
    modifie total
    total += x
    renvoyer total
pourquoi ajouter(5) comme raison
afficher(total, \"6\" dans raison)
fonction dedans():
    modifie total
    total = 10
    pourquoi ajouter(5) comme r
    renvoyer total
afficher(dedans(), total)
";
    assert_eq!(sortie(source), "1 vrai\n10 10\n");
}

/// Un grand entier passe par `modifie` comme un autre, et revient en arrière.
#[test]
fn grands_entiers_et_somme_expliquee() {
    let source = "\
total = 2 ** 80
fonction ajouter(x):
    modifie total
    total += x
essayer:
    tout ou rien:
        ajouter(2 ** 90)
        1 / 0
rattraper ErreurCalcul:
    afficher(total == 2 ** 80)
total = 0
pour chaque x dans [3, 40, 500]:
    ajouter(x)
pourquoi total comme raison
afficher(total, \"3\" dans raison, \"40\" dans raison, \"500\" dans raison)
";
    assert_eq!(sortie(source), "vrai\n543 vrai vrai vrai\n");
}

/// `feron verifier` n'affirme rien d'une variable qu'une fonction peut changer.
#[test]
fn verifier_ne_suppose_rien() {
    let programme = |ligne: &str| {
        format!("x = exact(\"0.1\")\nfonction f():\n{ligne}    x = 0.1\n    renvoyer x\nf()\nafficher(x == 0.1)\n")
    };
    let avertit = |source: &str| {
        let dossier = std::env::temp_dir().join(format!("feron-modifie-{}", std::process::id()));
        std::fs::create_dir_all(&dossier).unwrap();
        let fichier = dossier.join("essai.fe");
        std::fs::write(&fichier, source).unwrap();
        let recu = std::process::Command::new(env!("CARGO_BIN_EXE_feron"))
            .arg("verifier")
            .arg(&fichier)
            .output()
            .unwrap();
        let _ = std::fs::remove_dir_all(&dossier);
        let tout = [recu.stdout, recu.stderr].concat();
        String::from_utf8_lossy(&tout).contains("jamais égal")
    };
    assert!(avertit(&programme("")));
    assert!(!avertit(&programme("    modifie x\n")));
}

#[test]
fn les_erreurs_sont_expliquees() {
    let f = |corps: &str| format!("x = 1\nfonction f(p):\n    {corps}\nf(1)\n");
    for (corps, extrait) in [
        ("x = 2\n    modifie x", "sert déjà plus haut"),
        ("afficher(x)\n    modifie x", "sert déjà plus haut"),
        ("modifie p", "paramètre"),
        ("modifie x\n    constante x = 2", "constante"),
        ("modifie x = 2", "ne donne pas de valeur"),
        ("modifie x,", "nom de la variable"),
        ("si vrai:\n        modifie x", "directement"),
    ] {
        refuse(&f(corps), Genre::Syntaxe, extrait);
    }
    refuse("x = 1\nmodifie x\n", Genre::Syntaxe, "directement");
    refuse(&f("modifie y"), Genre::Nom, "« y »");
    refuse(&f("modifie longueur"), Genre::Nom, "fourni par Feron");
    refuse(
        "constante A = 1\nfonction f():\n    fonction g():\n        modifie A\n        A = 2\n",
        Genre::Syntaxe,
        "changée par la fonction « g »",
    );
    refuse(
        "toujours t = 1\nfonction f():\n    modifie t\n    t = 3\nf()\n",
        Genre::Type,
        "« t »",
    );
}

#[test]
fn le_mot_reste_un_nom() {
    let source = "\
modifie = 3
constante A = 1
fonction f(modifie):
    A = 5
    fonction g():
        modifie A
        A += modifie
    g()
    renvoyer A
modifie += 1
afficher(modifie, f(2), A)
";
    assert_eq!(sortie(source), "4 7 1\n");
}

#[test]
fn les_commandes_le_connaissent() {
    let ici = std::path::Path::new(env!("CARGO_TARGET_TMPDIR")).join("modifie");
    std::fs::create_dir_all(&ici).unwrap();
    let feron = |arguments: &[&str], programme: &str| {
        std::fs::write(ici.join("p.fe"), programme).unwrap();
        let s = std::process::Command::new(env!("CARGO_BIN_EXE_feron"))
            .current_dir(&ici)
            .args(arguments)
            .env("FERON_PYTHON", "python-absent")
            .output()
            .unwrap();
        let textes = [s.stdout, s.stderr].concat();
        (
            s.status.success(),
            String::from_utf8_lossy(&textes).into_owned(),
        )
    };
    let juste = "importer parallèle\ntotal = 0\nfonction ajouter(n):\n    modifie total\n    \
                 total += n\n    renvoyer total\najouter(2)\n\
                 afficher(parallèle.appliquer(ajouter, [10, 20]), total)\n";
    // Une tâche change sa copie, pas la variable du programme.
    let (reussi, s) = feron(&["p.fe"], juste);
    assert!(reussi && s.trim() == "[12, 22] 2", "{s}");
    let (reussi, s) = feron(&["verifier", "p.fe"], juste);
    assert!(reussi, "{s}");
    let absente = "fonction f():\n    modifie totale\n    totale = 1\nf()\n";
    let (reussi, s) = feron(&["verifier", "p.fe"], absente);
    assert!(!reussi && s.contains("« totale »"), "{s}");
}
