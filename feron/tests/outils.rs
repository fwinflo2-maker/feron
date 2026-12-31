//! Tests des outils : `feron formater`, `tester`, `diagnostic`, les options
//! `--isolé`, `--tours`, `--enregistrer` et `--rejouer`, et `verifier --types`.

use feron::formatage::formater;
use std::fs;
use std::path::{Path, PathBuf};
use std::process::{Command, Output, Stdio};

fn dossier(nom: &str, fichiers: &[(&str, &str)]) -> PathBuf {
    let dossier = Path::new(env!("CARGO_TARGET_TMPDIR"))
        .join("outils")
        .join(nom);
    let _ = fs::remove_dir_all(&dossier);
    fs::create_dir_all(&dossier).unwrap();
    for (chemin, texte) in fichiers {
        let chemin = dossier.join(chemin);
        fs::create_dir_all(chemin.parent().unwrap()).unwrap();
        fs::write(chemin, texte).unwrap();
    }
    dossier
}

fn commande(ici: &Path, arguments: &[&str]) -> Command {
    let mut commande = Command::new(env!("CARGO_BIN_EXE_feron"));
    commande
        .args(arguments)
        .current_dir(ici)
        .env("FERON_PYTHON", "python-absent");
    commande
}

fn lue(octets: &[u8]) -> String {
    String::from_utf8_lossy(octets).replace("\r\n", "\n")
}

/// Code de sortie, sortie et erreurs.
fn feron(ici: &Path, arguments: &[&str]) -> (i32, String, String) {
    issue(commande(ici, arguments).output().unwrap())
}

fn issue(sortie: Output) -> (i32, String, String) {
    (
        sortie.status.code().unwrap(),
        lue(&sortie.stdout),
        lue(&sortie.stderr),
    )
}

#[track_caller]
fn devient(avant: &str, apres: &str) {
    let resultat = formater(avant).unwrap_or_else(|e| panic!("{}", e.afficher(avant, "essai")));
    assert_eq!(
        resultat, apres,
        "\n--- obtenu\n{resultat}\n--- voulu\n{apres}"
    );
    assert_eq!(
        formater(apres).unwrap(),
        apres,
        "une seconde passe a tout changé"
    );
}

#[test]
fn espaces_et_indentation() {
    devient(
        "x=1+2*-3\nsi x>1 et non(x==2):\n  afficher( x,\"a  b\",fin = \"\" )#note\nsinon :\n  x+=1\n",
        "x = 1 + 2 * -3\nsi x > 1 et non (x == 2):\n    afficher(x, \"a  b\", fin=\"\")  # note\nsinon:\n    x += 1\n",
    );
    devient(
        "fonction f(a:entier=1,*b,**c)->texte:\n\tretourner a\n"
            .replace('\t', "  ")
            .as_str(),
        "fonction f(a: entier = 1, *b, **c) -> texte:\n    retourner a\n",
    );
    devient(
        "l=[ 1,2 , 3 ]\nd={\"a\":1 , \"b\" : [x ** 2 pour x dans l]}\nt=l[ 0 : 2 ]\ng=fonction(x):x+1\nh=trier(l,clé=fonction(x):-x)\n",
        "l = [1, 2, 3]\nd = {\"a\": 1, \"b\": [x ** 2 pour x dans l]}\nt = l[0:2]\ng = fonction(x): x + 1\nh = trier(l, clé=fonction(x): -x)\n",
    );
}

#[test]
fn commentaires_lignes_vides_et_suites() {
    devient(
        "#titre\n\n\n\n\nx = [\n  1,\n  2,\n]\nsi x:\n  # dedans\n  rien\n\n# dehors\ny = f(1,\n      2)\n\n\n",
        "# titre\n\n\nx = [\n  1,\n  2,\n]\nsi x:\n    # dedans\n    rien\n\n# dehors\ny = f(1,\n      2)\n",
    );
    // Le contenu d'un texte sur plusieurs lignes ne bouge pas.
    devient(
        "si vrai:\n  t = \"\"\"a\n b   c\n  \"\"\"\n  u=1\n",
        "si vrai:\n    t = \"\"\"a\n b   c\n  \"\"\"\n    u = 1\n",
    );
    devient("", "");
}

#[test]
fn mots_souples() {
    devient(
        "tout ou rien :\n    x=1\nsauf ErreurValeur  comme e:\n    rien\navec (f) comme g:\n    rien\navec(1)\n",
        "tout ou rien:\n    x = 1\nsauf ErreurValeur comme e:\n    rien\navec (f) comme g:\n    rien\navec(1)\n",
    );
    devient(
        "fonction f(n):\n    exige n>0,\"positif\"\n    garantit résultat>-1\n    retourner -n\n",
        "fonction f(n):\n    exige n > 0, \"positif\"\n    garantit résultat > -1\n    retourner -n\n",
    );
}

/// Tous les programmes du dépôt : la mise en page est stable, et le lexer lit
/// ensuite les mêmes jetons, ce que `formater` contrôle lui-même.
#[test]
fn tous_les_programmes_se_mettent_en_page() {
    fn visiter(dossier: &Path, vus: &mut usize) {
        for entree in fs::read_dir(dossier).unwrap().flatten() {
            let chemin = entree.path();
            if chemin.is_dir() {
                visiter(&chemin, vus);
            } else if chemin.extension().is_some_and(|x| x == "fe") {
                let source = fs::read_to_string(&chemin).unwrap();
                let une = formater(&source).unwrap_or_else(|e| {
                    panic!("{}", e.afficher(&source, &chemin.display().to_string()))
                });
                assert_eq!(formater(&une).unwrap(), une, "{}", chemin.display());
                *vus += 1;
            }
        }
    }
    let racine = Path::new(env!("CARGO_MANIFEST_DIR"));
    let mut vus = 0;
    visiter(&racine.join("exemples"), &mut vus);
    visiter(&racine.join("src").join("fournis"), &mut vus);
    visiter(&racine.join("..").join("applications"), &mut vus);
    assert!(vus > 20, "{vus}");
}

#[test]
fn commande_formater() {
    let ici = dossier("formater", &[("a.fe", "x=1\n"), ("sous/b.fe", "y = 2\n")]);
    let (code, texte, _) = feron(&ici, &["formater", "--vérifier"]);
    assert_eq!(code, 1);
    assert!(texte.contains("a.fe : à mettre en page"), "{texte}");
    assert_eq!(fs::read_to_string(ici.join("a.fe")).unwrap(), "x=1\n");
    assert_eq!(feron(&ici, &["formater"]).0, 0);
    assert_eq!(fs::read_to_string(ici.join("a.fe")).unwrap(), "x = 1\n");
    assert_eq!(
        fs::read_dir(&ici).unwrap().count(),
        2,
        "un fichier provisoire est resté"
    );
    assert_eq!(feron(&ici, &["formater", "--vérifier"]).0, 0);
    // Un programme illisible n'est pas touché.
    fs::write(ici.join("c.fe"), "si x\n").unwrap();
    fs::write(ici.join("c.fe"), "x = \"\n").unwrap();
    let (code, _, erreur) = feron(&ici, &["formater"]);
    assert_eq!(code, 1, "{erreur}");
    assert_eq!(fs::read_to_string(ici.join("c.fe")).unwrap(), "x = \"\n");
}

#[test]
fn commande_tester() {
    let ici = dossier(
        "tester",
        &[
            ("panier.fe", "fonction total(prix):\n    retourner somme(prix)\n"),
            (
                "test_panier.fe",
                "depuis panier importer total\nimporter attentes\n\n\n\
                 fonction test_total():\n    attentes.égal(total([1, 2]), 3)\n\n\n\
                 fonction test_faux():\n    afficher(\"trace\")\n    attentes.égal(total([1]), 2, \"un article\")\n\n\n\
                 fonction test_erreur():\n    attentes.échoue(fonction(): total([rien]), ErreurType)\n\n\n\
                 fonction aide():\n    retourner 1\n",
            ),
        ],
    );
    let (code, texte, _) = feron(&ici, &["tester"]);
    assert_eq!(code, 1, "{texte}");
    for extrait in [
        "réussi test_total",
        "réussi test_erreur",
        "ÉCHEC  test_faux",
        "un article (attendu : 2, obtenu : 1)",
        "--> test_panier.fe, ligne 11",
        "| trace",
        "2 tests réussis, 1 échec",
    ] {
        assert!(texte.contains(extrait), "{extrait}\n{texte}");
    }
    let (code, texte, _) = feron(&ici, &["tester", "--seulement", "total"]);
    assert_eq!(code, 0, "{texte}");
    assert!(texte.contains("1 test réussi, 0 échec"), "{texte}");
}

#[test]
fn un_fichier_de_tests_bloque_ou_interrompu() {
    let ici = dossier(
        "bloque",
        &[
            (
                "test_a.fe",
                "fonction test_sans_fin():\n    tant que vrai:\n        rien\n",
            ),
            ("test_b.fe", "x = 1 / 0\n"),
            ("test_c.fe", "fonction test_bien():\n    rien\n"),
        ],
    );
    let (code, texte, _) = feron(&ici, &["tester", "--délai", "2"]);
    assert_eq!(code, 1);
    assert!(texte.contains("arrêté après 2 s"), "{texte}");
    assert!(texte.contains("division par zéro"), "{texte}");
    assert!(texte.contains("réussi test_bien"), "{texte}");
    assert!(texte.contains("1 test réussi, 2 échecs"), "{texte}");
}

#[test]
fn contrats() {
    let source = "fonction racine(n):\n    exige n >= 0, \"n doit être positif\"\n    garantit résultat * résultat <= n\n    si n == 7:\n        retourner 9\n    retourner entier(n ** 0.5)\n\
                  afficher(racine(9))\n";
    let ici = dossier(
        "contrats",
        &[
            ("juste.fe", source),
            ("entree.fe", &format!("{source}racine(-4)\n")),
            ("sortie.fe", &format!("{source}racine(7)\n")),
            (
                "attrape.fe",
                &format!("{source}essayer:\n    racine(-1)\nsauf ErreurContrat comme e:\n    afficher(\"refusé :\", e)\n"),
            ),
            ("mot.fe", "exige = 2\ngarantit = 3\nafficher(exige + garantit)\n"),
            ("place.fe", "si vrai:\n    garantit vrai\n"),
        ],
    );
    assert_eq!(feron(&ici, &["juste.fe"]).1, "3\n");
    assert_eq!(feron(&ici, &["mot.fe"]).1, "5\n");
    let (code, _, erreur) = feron(&ici, &["entree.fe"]);
    assert_eq!(code, 1);
    for extrait in [
        "Contrat rompu : n doit être positif",
        "ici, n = -4",
        "appelée à la ligne 8",
    ] {
        assert!(erreur.contains(extrait), "{erreur}");
    }
    let erreur = feron(&ici, &["sortie.fe"]).2;
    assert!(
        erreur.contains("racine() ne tient pas sa garantie"),
        "{erreur}"
    );
    assert!(erreur.contains("résultat = 9, n = 7"), "{erreur}");
    assert!(feron(&ici, &["attrape.fe"])
        .1
        .contains("refusé : n doit être positif"));
    assert!(feron(&ici, &["place.fe"])
        .2
        .contains("directement dans le corps d'une fonction"));
    // Les contrats se désactivent sans toucher au programme.
    let sortie = commande(&ici, &["sortie.fe"])
        .env("FERON_CONTRATS", "0")
        .output()
        .unwrap();
    assert_eq!(issue(sortie).0, 0);
}

#[test]
fn mode_isole_et_budget() {
    let ici = dossier(
        "isole",
        &[
            (
                "lire.fe",
                "importer fichiers\nafficher(fichiers.lire(\"secret.txt\"))\n",
            ),
            ("python.fe", "importer os\n"),
            ("ouvrir.fe", "ouvrir(\"secret.txt\")\n"),
            (
                "calcul.fe",
                "importer outil\nimporter maths\nafficher(outil.deux(), maths.pgcd(4, 6))\n",
            ),
            ("outil.fe", "fonction deux():\n    retourner 2\n"),
            ("boucle.fe", "tant que vrai:\n    rien\n"),
            ("secret.txt", "caché"),
        ],
    );
    for programme in ["lire.fe", "python.fe", "ouvrir.fe"] {
        let (code, sortie, erreur) = feron(&ici, &["--isolé", programme]);
        assert_eq!((code, sortie.as_str()), (1, ""), "{programme}");
        assert!(
            erreur.contains("refusé en mode isolé"),
            "{programme} {erreur}"
        );
    }
    assert_eq!(feron(&ici, &["lire.fe"]).1, "caché\n");
    assert_eq!(feron(&ici, &["--isolé", "calcul.fe"]).1, "2 2\n");
    let (code, _, erreur) = feron(&ici, &["--tours", "5000", "boucle.fe"]);
    // Le même code que Ctrl+C : aucun « sauf » ne rattrape cet arrêt.
    assert_eq!(code, 130, "{erreur}");
    assert_eq!(feron(&ici, &["--tours", "beaucoup", "boucle.fe"]).0, 2);
}

#[test]
fn enregistrer_puis_rejouer() {
    let programme = "importer hasard\nimporter dates\nnom = demander(\"nom ? \")\nafficher(nom, hasard.nombre(1, 1000000000), dates.secondes())\n";
    let ici = dossier("rejeu", &[("jeu.fe", programme)]);
    let mut enfant = commande(&ici, &["--enregistrer", "journal.txt", "jeu.fe"])
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .unwrap();
    std::io::Write::write_all(&mut enfant.stdin.take().unwrap(), "Awa\n".as_bytes()).unwrap();
    let (code, premiere, _) = issue(enfant.wait_with_output().unwrap());
    assert_eq!(code, 0);
    let (code, seconde, erreur) = feron(&ici, &["--rejouer", "journal.txt", "jeu.fe"]);
    assert_eq!((code, &seconde), (0, &premiere), "{erreur}");
    assert!(seconde.contains("Awa"), "{seconde}");
    fs::write(ici.join("jeu.fe"), format!("{programme}\n")).unwrap();
    let (code, _, erreur) = feron(&ici, &["--rejouer", "journal.txt", "jeu.fe"]);
    assert_eq!(code, 1);
    assert!(erreur.contains("a changé"), "{erreur}");
}

#[test]
fn types_ecrits() {
    let ici = dossier(
        "types",
        &[
            (
                "faux.fe",
                "fonction doubler(n: entier) -> entier:\n    retourner n * 2\n\n\n\
                 fonction nom() -> texte:\n    retourner 3\n\n\n\
                 age: entier = \"douze\"\ndoubler(\"deux\")\ndoubler(n=nom())\n",
            ),
            (
                "juste.fe",
                "fonction f(n: décimal, t: texte = rien, *r) -> liste:\n    retourner [n, t]\n\n\n\
                 f(1)\nf(2, \"a\", 3)\nf(1, t=rien)\nx: entier = longueur(\"a\") + 1\ny: Inconnu = 1\nf(x)\n",
            ),
        ],
    );
    assert_eq!(feron(&ici, &["verifier", "faux.fe"]).0, 0);
    let (code, _, erreur) = feron(&ici, &["verifier", "--types", "faux.fe"]);
    assert_eq!(code, 1);
    for extrait in [
        "nom() annonce texte et renvoie entier",
        "« age » est annoncé entier et reçoit texte",
        "doubler() attend entier pour « n » et reçoit texte",
        "4 erreurs",
    ] {
        assert!(erreur.contains(extrait), "{extrait}\n{erreur}");
    }
    let (_, _, erreur) = feron(&ici, &["verifier", "--types", "juste.fe"]);
    assert!(
        erreur.contains("« Inconnu »") || erreur.is_empty(),
        "{erreur}"
    );
    assert!(!erreur.contains("annonc"), "{erreur}");
}

/// Les éléments d'une collection écrite sur place sont comparés aussi.
#[test]
fn types_des_elements() {
    let ici = dossier(
        "types_elements",
        &[
            (
                "faux.fe",
                "fonction f(notes: liste[entier], prix: dictionnaire[texte, décimal] = {\"a\": \"b\"}) -> liste[texte]:\n    \
                 renvoyer [\"a\", 2]\n\n\n\
                 l: liste[entier] = [1, \"deux\"]\nt: tuple[entier, texte] = (\"a\", \"b\")\n\
                 g: liste[liste[entier]] = [[1], [2, vrai]]\nf([1, 2.5])\nf([1], {3: 1.5})\n",
            ),
            (
                "juste.fe",
                "autres = [1]\nl: liste[décimal] = [1, 2.5, *autres]\nm: liste[entier ou rien] = [1, rien]\n\
                 d: dictionnaire[texte, liste[entier]] = {**{}, \"a\": [], \"b\": [1]}\n\
                 t: tuple[entier, texte] = (1, \"b\")\nv: liste[Inconnue] = [1]\n",
            ),
        ],
    );
    let (code, _, erreur) = feron(&ici, &["verifier", "--types", "faux.fe"]);
    assert_eq!(code, 1);
    for extrait in [
        "« prix » contient texte par défaut, là où décimal est annoncé",
        "f() annonce texte dans son résultat et renvoie entier",
        "« l » contient texte là où entier est annoncé",
        "« t » contient texte là où entier est annoncé",
        "« g » contient booléen là où entier est annoncé",
        "f() attend entier dans « notes » et reçoit décimal",
        "f() attend texte dans « prix » et reçoit entier",
        "7 erreurs",
    ] {
        assert!(erreur.contains(extrait), "{extrait}\n{erreur}");
    }
    let (_, _, erreur) = feron(&ici, &["verifier", "--types", "juste.fe"]);
    assert!(!erreur.contains("annonc"), "{erreur}");
}

/// Ce qu'on ajoute plus loin à une collection annoncée est comparé aussi.
#[test]
fn types_des_ajouts() {
    let ici = dossier(
        "types_ajouts",
        &[
            (
                "faux.fe",
                "notes: liste[entier] = [1]\nâges: dictionnaire[texte, entier] = {}\n\n\n\
                 fonction f(noms: liste[texte]):\n    pour i dans intervalle(3):\n        \
                 noms.ajouter(i * 2 si faux sinon 4)\n        noms.ajouter(5)\n\n\n\
                 notes.ajouter(\"dix\")\nsi vrai:\n    notes[0] = \"un\"\nâges[\"Awa\"] = \"douze\"\n\
                 âges[3] = 12\nf([])\n",
            ),
            (
                "juste.fe",
                "notes: liste[décimal] = [1]\nnotes.ajouter(2)\nnotes[0] = 2.5\nnotes[0:1] = [3, 4]\n\
                 autre: liste[entier] = []\nautre = [\"a\"]\nautre.ajouter(\"b\")\n\
                 pile: Inconnue = 3\npile.ajouter(\"b\")\n\n\n\
                 fonction f(notes):\n    notes.ajouter(\"libre\")\n\n\nf([])\n",
            ),
        ],
    );
    let (code, _, erreur) = feron(&ici, &["verifier", "--types", "faux.fe"]);
    assert_eq!(code, 1);
    for extrait in [
        "« noms » reçoit entier là où texte est annoncé",
        "« notes » reçoit texte là où entier est annoncé",
        "« âges » reçoit texte là où entier est annoncé",
        "« âges » reçoit entier là où texte est annoncé",
        "5 erreurs",
    ] {
        assert!(erreur.contains(extrait), "{extrait}\n{erreur}");
    }
    let (_, _, erreur) = feron(&ici, &["verifier", "--types", "juste.fe"]);
    assert!(!erreur.contains("annonc"), "{erreur}");
}

/// Plusieurs paquets dans un même dépôt, dont l'un a besoin de l'autre.
#[test]
fn paquets_d_un_meme_depot() {
    let ici = dossier(
        "depot",
        &[
            (
                "outils/lib/web/paquet.txt",
                "nom = web\nversion = 1\ndépend = journal ../journal\n",
            ),
            (
                "outils/lib/web/__init__.fe",
                "importer journal\nNOM = journal.NOM\n",
            ),
            (
                "outils/lib/journal/paquet.txt",
                "nom = journal\nversion = 1\n",
            ),
            ("outils/lib/journal/__init__.fe", "NOM = \"journal\"\n"),
            (
                "outils/fuite/paquet.txt",
                "nom = fuite\nversion = 1\ndépend = projet ../../projet\n",
            ),
            ("projet/essai.fe", "importer web\nafficher(web.NOM)\n"),
        ],
    );
    for arguments in [
        vec!["init", "--quiet"],
        vec!["add", "."],
        vec!["commit", "--quiet", "-m", "essai"],
    ] {
        let fait = Command::new("git")
            .arg("-C")
            .arg(ici.join("outils"))
            .args(["-c", "user.name=t", "-c", "user.email=t@exemple.invalid"])
            .args(["-c", "commit.gpgsign=false"])
            .args(arguments)
            .status();
        assert!(fait.unwrap().success());
    }
    let chemin = ici.join("outils").display().to_string().replace('\\', "/");
    let depot = format!("file:///{}", chemin.trim_start_matches('/'));
    let projet = ici.join("projet");
    let ajouter = |dossier: &str| {
        let adresse = format!("{depot}#{dossier}");
        feron(&projet, &["paquet", "ajouter", &adresse])
    };
    let (code, _, erreur) = ajouter("lib/web");
    assert_eq!(code, 0, "{erreur}");
    assert_eq!(feron(&projet, &["essai.fe"]).1, "journal\n");
    assert!(ajouter("lib/absent").2.contains("n'a pas de dossier"));
    assert!(ajouter("../projet").2.contains("n'a pas de dossier"));
    assert!(ajouter("fuite").2.contains("hors de son dépôt"));
}

/// Les réglages d'un programme viennent aussi de son environnement ; ses
/// messages ne se mêlent pas à ce qu'il produit.
#[test]
fn environnement_et_messages() {
    let source = "importer programme\n\
                  afficher(programme.variable(\"FERON_ESSAI_ABSENTE\"), programme.variable(\"\", 3))\n\
                  afficher(programme.variable(\"PATH\") != rien)\n\
                  programme.signaler(\"attention\")\n";
    let ici = dossier("environnement", &[("p.fe", source)]);
    let (code, sortie, erreur) = feron(&ici, &["p.fe"]);
    assert_eq!((code, sortie.as_str()), (0, "rien 3\nvrai\n"));
    assert_eq!(erreur, "attention\n");
    let (code, _, erreur) = feron(&ici, &["--isolé", "p.fe"]);
    assert_eq!(code, 1);
    assert!(erreur.contains("mode isolé"), "{erreur}");
}

/// Une dépendance de dépendance garde sa version d'une machine à l'autre.
#[test]
fn verrou_des_paquets() {
    let ici = dossier(
        "verrou",
        &[
            ("base/paquet.txt", "nom = base\nversion = 1\n"),
            ("base/__init__.fe", "VALEUR = 1\n"),
            ("projet/essai.fe", "importer geo\nafficher(geo.valeur())\n"),
        ],
    );
    let git = |depot: &str, arguments: &[&str]| {
        let fait = Command::new("git")
            .arg("-C")
            .arg(ici.join(depot))
            .args(["-c", "user.name=t", "-c", "user.email=t@exemple.invalid"])
            .args(["-c", "commit.gpgsign=false"])
            .args(arguments)
            .output()
            .unwrap();
        assert!(fait.status.success(), "{}", lue(&fait.stderr));
    };
    let deposer = |depot: &str| {
        git(depot, &["init", "--quiet"]);
        git(depot, &["add", "."]);
        git(depot, &["commit", "--quiet", "-m", "essai"]);
        let chemin = ici.join(depot).display().to_string().replace('\\', "/");
        format!("file:///{}", chemin.trim_start_matches('/'))
    };
    let base = deposer("base");
    fs::create_dir(ici.join("geo")).unwrap();
    let description = format!("nom = geo\nversion = 1\ndépend = base {base}\n");
    fs::write(ici.join("geo/paquet.txt"), description).unwrap();
    let code = "importer base\nfonction valeur():\n    retourner base.VALEUR\n";
    fs::write(ici.join("geo/__init__.fe"), code).unwrap();
    let geo = deposer("geo");

    let projet = ici.join("projet");
    let (code, _, erreur) = feron(&projet, &["paquet", "ajouter", &geo]);
    assert_eq!(code, 0, "{erreur}");
    assert_eq!(feron(&projet, &["essai.fe"]).1, "1\n");

    fs::write(ici.join("base/__init__.fe"), "VALEUR = 2\n").unwrap();
    git("base", &["commit", "--quiet", "-am", "nouvelle version"]);
    fs::remove_dir_all(projet.join("paquets")).unwrap();
    feron(&projet, &["installer"]);
    assert_eq!(feron(&projet, &["essai.fe"]).1, "1\n");
    fs::remove_file(projet.join("paquets.verrou")).unwrap();
    feron(&projet, &["installer"]);
    assert_eq!(feron(&projet, &["essai.fe"]).1, "2\n");
}

#[test]
fn diagnostic() {
    let ici = dossier("diagnostic", &[]);
    let (_, texte, _) = feron(&ici, &["diagnostic"]);
    assert!(
        texte.contains(concat!("Feron ", env!("CARGO_PKG_VERSION"))),
        "{texte}"
    );
    assert!(texte.contains("bon    un programme d'essai"), "{texte}");
    assert_eq!(
        fs::read_dir(&ici).unwrap().count(),
        0,
        "rien ne doit être créé"
    );
}

/// Trouvé par `robustesse.rs` : le commentaire partait à la marge.
#[test]
fn commentaire_plus_a_droite_que_son_bloc() {
    devient(
        "fonction f():\n    # note\n  x = 1\n  retourner x\n",
        "fonction f():\n    # note\n    x = 1\n    retourner x\n",
    );
    // Après le bloc, il y reste.
    devient(
        "si vrai:\n  x = 1\n    # fin\ny = 2\n",
        "si vrai:\n    x = 1\n    # fin\ny = 2\n",
    );
}

#[test]
fn types_verifies_pendant_l_execution() {
    let source = "\
fonction total(prix: dictionnaire[texte, décimal], remise: entier = rien) -> décimal:
    retourner somme(prix.valeurs()) si remise est rien sinon \"gratuit\"
afficher(total({\"a\": 1, \"b\": 2.5}))
";
    for (suite, dit) in [
        ("total({\"a\": \"x\"})\n", "prix"),
        ("total({}, 3)\n", "total"),
        ("x: liste[entier] = [1, \"z\"]\n", "x"),
    ] {
        let ici = dossier("types_execution", &[("p.fe", &format!("{source}{suite}"))]);
        let (code, sortie, erreur) = feron(&ici, &["--types", "p.fe"]);
        assert_eq!((code, sortie.as_str()), (1, "3.5\n"), "{erreur}");
        assert!(
            erreur.contains("Erreur de type") && erreur.contains(dit),
            "{erreur}"
        );
    }
}

#[test]
fn le_profileur_compte_les_appels() {
    let source = "fonction petit(n):\n    renvoyer n + 1\nfonction grand():\n    renvoyer somme([petit(i) pour i dans intervalle(50)])\nafficher(grand())\n";
    let ici = dossier("profil", &[("p.fe", source)]);
    let (code, sortie, erreur) = feron(&ici, &["profiler", "p.fe"]);
    let tout = format!("{sortie}{erreur}");
    assert_eq!(code, 0, "{tout}");
    assert!(tout.contains("1275"), "{tout}");
    let ligne = tout.lines().find(|l| l.contains("petit")).unwrap();
    assert!(ligne.split_whitespace().any(|m| m == "50"), "{tout}");
    assert!(tout.contains("grand"), "{tout}");
}

/// `feron suivre` ne finit pas : l'essai l'arrête.
#[test]
fn suivre_relance_apres_une_modification() {
    let ici = dossier("suivre", &[("p.fe", "afficher(\"version 1\")\n")]);
    let journal = ici.join("sortie.txt");
    let mut enfant = commande(&ici, &["suivre", "p.fe"])
        .stdout(fs::File::create(&journal).unwrap())
        .stderr(Stdio::null())
        .spawn()
        .unwrap();
    let attendre = |texte: &str| {
        (0..150).any(|_| {
            std::thread::sleep(std::time::Duration::from_millis(100));
            lue(&fs::read(&journal).unwrap()).contains(texte)
        })
    };
    let un = attendre("version 1");
    fs::write(ici.join("p.fe"), "afficher(\"version 22\")\n").unwrap();
    let deux = attendre("version 22");
    enfant.kill().unwrap();
    enfant.wait().unwrap();
    assert!(un && deux, "{}", lue(&fs::read(&journal).unwrap()));
}

#[test]
fn version_et_bibliotheques_du_projet() {
    let vide = dossier("bibliotheques/vide", &[]);
    let version = format!("Feron {}\n", env!("CARGO_PKG_VERSION"));
    for forme in ["-v", "-V", "-version", "--version", "version"] {
        assert_eq!(feron(&vide, &[forme]).1, version, "{forme}");
    }

    assert!(feron(&vide, &["aide"]).1.contains("feron aide installer"));
    for demande in [["aide", "installer"], ["installer", "--aide"]] {
        assert!(feron(&vide, &demande).1.contains("pypi.org"));
    }
    assert!(feron(&vide, &["aide", "toujours"]).1.contains("toujours"));
    let (_, _, erreur) = feron(&vide, &["aide", "instaler"]);
    assert!(erreur.contains("feron aide installer"), "{erreur}");

    // Une seule commande installe ; l'autre écriture dit laquelle.
    let (code, _, erreur) = feron(&vide, &["install", "flask"]);
    assert_ne!(code, 0);
    assert!(erreur.contains("« feron installer flask »"), "{erreur}");

    assert!(feron(&vide, &["lister"]).1.contains("Aucune bibliothèque"));
    for (arguments, attendu) in [
        (&["désinstaller"][..], "quelle bibliothèque"),
        (&["désinstaller", "flask"], "aucune bibliothèque installée"),
        (
            &["désinstaller", "--yes"],
            "n'est pas un nom de bibliothèque",
        ),
        (&["actualiser", "--pre"], "n'est pas un nom de bibliothèque"),
    ] {
        let (code, _, erreur) = feron(&vide, arguments);
        assert_ne!(code, 0);
        assert!(erreur.contains(attendu), "{arguments:?} : {erreur}");
    }

    let projet = dossier(
        "bibliotheques/projet",
        &[("dependances.txt", "# les miennes\nflask==3.0\n")],
    );
    let montre = feron(&projet, &["lister"]).1;
    assert!(
        montre.starts_with("flask : pas encore installé"),
        "{montre}"
    );
}

#[test]
fn un_paquet_vient_du_catalogue() {
    let ici = dossier(
        "catalogue",
        &[
            ("geo/paquet.txt", "nom = geo\nversion = 1\n"),
            ("geo/__init__.fe", "VALEUR = 1\n"),
            ("projet/essai.fe", "importer geo\nafficher(geo.VALEUR)\n"),
        ],
    );
    let git = |nom: &str, arguments: &[&str]| {
        let fait = Command::new("git")
            .current_dir(ici.join(nom))
            .args(["-c", "user.name=t", "-c", "user.email=t@exemple.invalid"])
            .args(["-c", "commit.gpgsign=false"])
            .args(arguments)
            .output()
            .unwrap();
        assert!(fait.status.success(), "{}", lue(&fait.stderr));
        lue(&fait.stdout).trim().to_string()
    };
    let adresse = |nom: &str| {
        let chemin = ici.join(nom).display().to_string().replace('\\', "/");
        format!("file:///{}", chemin.trim_start_matches('/'))
    };
    let deposer = |nom: &str| {
        git(nom, &["init", "--quiet"]);
        git(nom, &["add", "."]);
        git(nom, &["commit", "--quiet", "-m", "essai"]);
        git(nom, &["rev-parse", "HEAD"])
    };
    let empreinte = deposer("geo");
    fs::create_dir_all(ici.join("liste/catalogue")).unwrap();
    let entree = format!(
        "nom = geo\nadresse = {}\nversion = 1\nempreinte = {empreinte}\ndescription = Distances sur la Terre\n",
        adresse("geo")
    );
    fs::write(ici.join("liste/catalogue/geo.txt"), entree).unwrap();
    deposer("liste");
    // L'auteur change son dépôt après la relecture.
    fs::write(ici.join("geo/__init__.fe"), "VALEUR = 2\n").unwrap();
    git("geo", &["commit", "--quiet", "-am", "autre"]);

    let projet = ici.join("projet");
    let feron = |arguments: &[&str]| {
        let mut commande = commande(&projet, arguments);
        issue(
            commande
                .env("FERON_CATALOGUE", adresse("liste"))
                .output()
                .unwrap(),
        )
    };
    let trouve = feron(&["paquet", "chercher", "terre"]).1;
    assert!(trouve.starts_with("geo 1 : Distances"), "{trouve}");
    assert!(feron(&["paquet", "chercher", "lune"])
        .1
        .contains("Aucun paquet"));

    let (code, _, erreur) = feron(&["paquet", "ajouter", "geographie"]);
    assert_ne!(code, 0);
    assert!(erreur.contains("ni un paquet du catalogue"), "{erreur}");
    assert!(!projet.join("paquets.txt").exists());

    let (code, _, erreur) = feron(&["paquet", "ajouter", "geo"]);
    assert_eq!(code, 0, "{erreur}");
    assert_eq!(feron(&["essai.fe"]).1, "1\n");
    // Une fois ajouté, le paquet ne dépend plus du catalogue.
    fs::remove_dir_all(projet.join("paquets")).unwrap();
    assert_eq!(installer_sans_catalogue(&projet), 0);
    assert_eq!(feron(&["essai.fe"]).1, "1\n");

    // Un paquet hors du catalogue, avec un besoin.
    let ecrire = |nom: &str, version: &str, suite: &str| {
        fs::create_dir_all(ici.join(nom)).unwrap();
        let texte = format!("nom = {nom}\nversion = {version}\n{suite}");
        fs::write(ici.join(nom).join("paquet.txt"), texte).unwrap();
        fs::write(ici.join(nom).join("__init__.fe"), "VALEUR = 1\n").unwrap();
    };
    let besoin = format!("dépend = socle {}\n", adresse("socle"));
    ecrire("socle", "1", "");
    ecrire("relief", "1", &besoin);
    deposer("socle");
    deposer("relief");
    let (code, _, erreur) = feron(&["paquet", "ajouter", &adresse("relief")]);
    assert_eq!(code, 0, "{erreur}");

    // Le catalogue relit la version 2 ; la 3 ne l'est pas encore.
    let changer = |nom: &str, version: &str, suite: &str| {
        ecrire(nom, version, suite);
        git(nom, &["commit", "--quiet", "-am", "suite"]);
        git(nom, &["rev-parse", "HEAD"])
    };
    let relue = changer("geo", "2", "");
    changer("geo", "3", "");
    let liste = ici.join("liste/catalogue/geo.txt");
    let entree = fs::read_to_string(&liste).unwrap();
    fs::write(&liste, entree.replace(&empreinte, &relue)).unwrap();
    git("liste", &["commit", "--quiet", "-am", "relue"]);
    changer("socle", "2", "");
    changer("relief", "2", &besoin);

    let (code, sortie, erreur) = feron(&["paquet", "actualiser", "geo"]);
    assert_eq!(code, 0, "{erreur}");
    assert!(sortie.contains("geo : 1 ("), "{sortie}");
    assert!(sortie.contains("→ 2 ("), "{sortie}");
    assert!(!sortie.contains("relief :"), "{sortie}");
    assert!(!sortie.contains("socle :"), "{sortie}");

    let sortie = feron(&["paquet", "actualiser"]).1;
    assert!(sortie.contains("relief : 1 ("), "{sortie}");
    assert!(sortie.contains("socle : 1 ("), "{sortie}");
    assert!(!sortie.contains("geo :"), "{sortie}");
    let sortie = feron(&["paquet", "actualiser"]).1;
    assert!(sortie.contains("Les paquets sont à jour."), "{sortie}");

    // Un besoin disparu ne reste pas.
    changer("relief", "3", "");
    feron(&["paquet", "actualiser", "relief"]);
    assert!(projet.join("paquets/relief").exists());
    assert!(!projet.join("paquets/socle").exists());

    let (code, _, erreur) = feron(&["paquet", "actualiser", "socle"]);
    assert_ne!(code, 0);
    assert!(erreur.contains("pas dans la liste du projet"), "{erreur}");
}

fn installer_sans_catalogue(projet: &Path) -> i32 {
    let mut commande = commande(projet, &["installer"]);
    commande.env("FERON_CATALOGUE", "file:///absent");
    issue(commande.output().unwrap()).0
}
