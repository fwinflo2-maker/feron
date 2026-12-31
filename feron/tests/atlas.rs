//! Atlas : un vrai site, servi par le vrai moteur, sur cette machine.

use std::io::{BufRead, BufReader, Read, Write};
use std::net::TcpStream;
use std::path::{Path, PathBuf};
use std::process::{Child, Command, Output, Stdio};
use std::time::{Duration, Instant};

fn feron(dossier: &Path, arguments: &[&str]) -> Command {
    let mut commande = Command::new(env!("CARGO_BIN_EXE_feron"));
    commande
        .args(arguments)
        .current_dir(dossier)
        .env("FERON_PYTHON", "/inexistant")
        .env_remove("PORT")
        .env("ATLAS_SECRET", "secret des essais")
        .stdin(Stdio::null())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped());
    commande
}

fn reussir(sortie: Output) -> String {
    let erreurs = String::from_utf8_lossy(&sortie.stderr).into_owned();
    assert!(sortie.status.success(), "{erreurs}");
    String::from_utf8(sortie.stdout)
        .unwrap()
        .replace("\r\n", "\n")
}

/// Un dossier neuf, avec ces fichiers.
fn site(nom: &str, fichiers: &[(&str, &str)]) -> PathBuf {
    let dossier = Path::new(env!("CARGO_TARGET_TMPDIR")).join(format!("atlas-{nom}"));
    let _ = std::fs::remove_dir_all(&dossier);
    std::fs::create_dir_all(&dossier).unwrap();
    poser(&dossier, fichiers);
    dossier
}

fn poser(dossier: &Path, fichiers: &[(&str, &str)]) {
    for (chemin, contenu) in fichiers {
        let fichier = dossier.join(chemin);
        std::fs::create_dir_all(fichier.parent().unwrap()).unwrap();
        std::fs::write(fichier, contenu).unwrap();
    }
}

struct Moteur {
    lance: Child,
    port: u16,
}

impl Drop for Moteur {
    fn drop(&mut self) {
        let _ = self.lance.kill();
        let _ = self.lance.wait();
    }
}

struct Reponse {
    code: u16,
    entetes: String,
    corps: String,
}

impl Reponse {
    fn entete(&self, nom: &str) -> Option<&str> {
        self.entetes.lines().find_map(|l| {
            let (n, v) = l.split_once(':')?;
            (n == nom).then(|| v.trim())
        })
    }
}

/// Lit une réponse, sans attendre la fin de la connexion.
fn lire(flux: &mut BufReader<TcpStream>, sans_corps: bool) -> Reponse {
    let mut entetes = String::new();
    loop {
        let mut ligne = String::new();
        assert!(flux.read_line(&mut ligne).unwrap() > 0, "connexion fermée");
        if ligne == "\r\n" {
            break;
        }
        entetes += &ligne;
    }
    let code = entetes[9..12].parse().unwrap();
    let mut reponse = Reponse {
        code,
        entetes,
        corps: String::new(),
    };
    let longueur = reponse
        .entete("content-length")
        .map_or(0, |n| n.parse().unwrap());
    if !sans_corps {
        let mut corps = vec![0; longueur];
        flux.read_exact(&mut corps).unwrap();
        reponse.corps = String::from_utf8_lossy(&corps).into_owned();
    }
    reponse
}

impl Moteur {
    fn lancer(dossier: &Path, commande: &str, suite: &[&str]) -> Self {
        let arguments = [&["atlas", commande, "--port", "0"], suite].concat();
        let mut lance = feron(dossier, &arguments)
            .stderr(Stdio::inherit())
            .spawn()
            .unwrap();
        let mut ligne = String::new();
        BufReader::new(lance.stdout.take().unwrap())
            .read_line(&mut ligne)
            .unwrap();
        let port = ligne
            .split("localhost:")
            .nth(1)
            .and_then(|r| r.split(' ').next())
            .and_then(|p| p.trim().parse().ok());
        let Some(port) = port else {
            let _ = lance.kill();
            panic!("le moteur n'annonce pas son port : {ligne:?}");
        };
        Self { lance, port }
    }

    fn ouvrir(&self) -> BufReader<TcpStream> {
        let flux = TcpStream::connect(("127.0.0.1", self.port)).unwrap();
        flux.set_read_timeout(Some(Duration::from_secs(60)))
            .unwrap();
        BufReader::new(flux)
    }

    fn demander(&self, premiere: &str, entetes: &str, corps: &str) -> Reponse {
        let mut flux = self.ouvrir();
        ecrire(&mut flux, premiere, entetes, corps);
        lire(&mut flux, premiere.starts_with("HEAD"))
    }

    fn voir(&self, chemin: &str) -> Reponse {
        self.demander(&format!("GET {chemin}"), "", "")
    }
}

fn ecrire(flux: &mut BufReader<TcpStream>, premiere: &str, entetes: &str, corps: &str) {
    let longueur = match corps {
        "" => String::new(),
        _ => format!("content-length: {}\r\n", corps.len()),
    };
    let message = format!("{premiere} HTTP/1.1\r\nhost: essai\r\n{entetes}{longueur}\r\n{corps}");
    flux.get_mut().write_all(message.as_bytes()).unwrap();
}

const FORMULAIRE: &str = "content-type: application/x-www-form-urlencoded\r\n";

const PAGES: &[(&str, &str)] = &[
    ("reglages.fe", "nom = \"Essai\"\n"),
    ("secret.txt", "à ne pas servir"),
    ("public/style.css", "body { color: red }"),
    ("public/lettres.txt", "abcdefghij"),
    (
        "pages/cadre.fe",
        "depuis atlas importer balise\n\nfonction cadre(demande, contenu):\n    retourner balise(\"main\", contenu)\n",
    ),
    (
        "pages/page.fe",
        "depuis atlas importer Page, titre1\n\nfonction page(demande):\n    retourner Page(titre1(\"Bonjour <b>\"), titre=\"Accueil\")\n",
    ),
    (
        "pages/blog/cadre.fe",
        "depuis atlas importer balise\n\nfonction cadre(demande, contenu):\n    retourner balise(\"article\", contenu)\n",
    ),
    (
        "pages/blog/[nom]/page.fe",
        "fonction page(demande, nom):\n    retourner f\"article {nom}\"\n",
    ),
    (
        "pages/blog/nouveau/page.fe",
        "fonction page(demande):\n    retourner \"nouvel article\"\n",
    ),
    (
        "pages/docs/[...reste]/page.fe",
        "fonction page(demande, reste):\n    retourner \"+\".joindre(reste)\n",
    ),
    (
        "pages/(compte)/profil/page.fe",
        "depuis atlas importer introuvable, rediriger\n\nfonction page(demande):\n    si \"non\" dans demande.paramètres:\n        introuvable()\n    rediriger(\"/connexion\")\n",
    ),
    (
        "pages/api/somme/route.fe",
        "fonction GET(demande):\n    retourner {\"somme\": entier(demande.paramètres[\"a\"]) + entier(demande.paramètres[\"b\"])}\n\nfonction POST(demande):\n    retourner {\"reçu\": demande.json()}\n",
    ),
    (
        "pages/panne/page.fe",
        "fonction page(demande):\n    retourner 1 / 0\n",
    ),
    (
        "pages/sans-fin/page.fe",
        "fonction page(demande):\n    n = 0\n    tant que vrai:\n        n += 1\n",
    ),
    (
        "pages/garde/page.fe",
        "depuis atlas importer partagé\n\ngarder = vrai\n\nfonction page(demande):\n    n = partagé.modifier(\"faites\", fonction(n): n + 1, 0)\n    retourner f\"faite {n} fois\"\n",
    ),
    (
        "pages/garde/oublier/route.fe",
        "fonction POST(demande):\n    demande.oublier(\"/garde\")\n    retourner \"oubliée\"\n",
    ),
    (
        "pages/courte/page.fe",
        "depuis atlas importer partagé\n\ngarder = 1\n\nfonction page(demande):\n    n = partagé.modifier(\"courtes\", fonction(n): n + 1, 0)\n    retourner f\"faite {n} fois\"\n",
    ),
    (
        "pages/visites/route.fe",
        "depuis atlas importer partagé\n\nfonction GET(demande):\n    retourner texte(partagé.modifier(\"visites\", fonction(n): n + 1, 0))\n",
    ),
    (
        "pages/connexion/page.fe",
        "depuis atlas importer action, champ, formulaire, bouton, rediriger, Page\n\n@action\nfonction entrer(demande):\n    si demande.champs[\"nom\"] == \"\":\n        retourner Page(\"Le nom manque\", code=422)\n    demande.session[\"nom\"] = demande.champs[\"nom\"]\n    rediriger(\"/prive\")\n\nfonction secrète(demande):\n    retourner \"jamais\"\n\nfonction page(demande):\n    retourner formulaire(entrer, champ(\"nom\", \"Nom\"), bouton(\"Entrer\"))\n",
    ),
    (
        "pages/prive/garde.fe",
        "depuis atlas importer rediriger\n\nfonction garde(demande, suite):\n    si non (\"nom\" dans demande.session):\n        rediriger(\"/connexion\")\n    retourner suite()\n",
    ),
    (
        "pages/prive/page.fe",
        "fonction page(demande):\n    retourner \"Bienvenue \" + demande.session[\"nom\"]\n",
    ),
    (
        "composants/compteur.fe",
        "depuis atlas importer Vivant, bouton\n\nclasse Compteur hérite de Vivant:\n    événements = [\"plus\"]\n\n    fonction __créer__(soi, nombre):\n        soi.nombre = nombre\n\n    fonction plus(soi, pas=1):\n        soi.nombre += pas\n\n    fonction effacer(soi):\n        soi.nombre = 0\n\n    fonction rendu(soi):\n        retourner bouton(soi.nombre, clic=\"plus\")\n",
    ),
    (
        "pages/vivant/page.fe",
        "depuis composants.compteur importer Compteur\n\nfonction page(demande):\n    retourner Compteur(41)\n",
    ),
];

/// Tout ce qui se contrôle sur un même moteur, pour ne le lancer qu'une fois.
#[test]
fn un_site_complet() {
    let dossier = site("complet", PAGES);
    let moteur = Moteur::lancer(&dossier, "servir", &["--ouvriers", "4"]);

    // Pages, cadres et adresses.
    let accueil = moteur.voir("/");
    assert_eq!(accueil.code, 200, "{}", accueil.corps);
    assert!(accueil
        .corps
        .contains("<main><h1>Bonjour &lt;b&gt;</h1></main>"));
    assert!(accueil.corps.contains("<title>Accueil · Essai</title>"));
    assert!(accueil.corps.contains("href=\"/style.css?v="));
    assert!(accueil.entete("content-security-policy").is_some());
    let blog = moteur.voir("/blog/awa");
    assert!(
        blog.corps
            .contains("<main><article>article awa</article></main>"),
        "{}",
        blog.corps
    );
    assert!(moteur
        .voir("/blog/nouveau")
        .corps
        .contains("nouvel article"));
    assert!(moteur.voir("/docs/a/b/c").corps.contains("a+b+c"));
    assert!(moteur
        .voir("/blog/%C3%A9t%C3%A9")
        .corps
        .contains("article été"));
    assert!(moteur
        .voir("/blog/%3Cscript%3E")
        .corps
        .contains("article &lt;script&gt;"));
    assert_eq!(moteur.voir("/docs").code, 404);
    assert_eq!(moteur.voir("/profil?non=1").code, 404);
    let ailleurs = moteur.voir("/profil");
    assert_eq!(
        (ailleurs.code, ailleurs.entete("location")),
        (303, Some("/connexion"))
    );
    let barre = moteur.voir("/blog/awa/");
    assert_eq!(
        (barre.code, barre.entete("location")),
        (308, Some("/blog/awa"))
    );

    // Adresses pour les programmes.
    assert_eq!(moteur.voir("/api/somme?a=2&b=3").corps, "{\"somme\": 5}");
    let envoi = moteur.demander(
        "POST /api/somme",
        "content-type: application/json\r\n",
        "[1, 2]",
    );
    assert_eq!(envoi.corps, "{\"reçu\": [1, 2]}");
    assert_eq!(moteur.demander("DELETE /api/somme", "", "").code, 405);

    // Fichiers publics, et rien d'autre.
    let style = moteur.voir("/style.css");
    assert_eq!(
        (style.code, style.entete("content-type")),
        (200, Some("text/css; charset=utf-8"))
    );
    let marque = format!("if-none-match: {}\r\n", style.entete("etag").unwrap());
    assert_eq!(moteur.demander("GET /style.css", &marque, "").code, 304);
    assert!(moteur.voir("/style.css?v=1").entetes.contains("immutable"));
    let morceau = moteur.demander("GET /lettres.txt", "range: bytes=2-4\r\n", "");
    assert_eq!((morceau.code, morceau.corps.as_str()), (206, "cde"));
    for cache in [
        "/../secret.txt",
        "/%2e%2e/secret.txt",
        "/..%5csecret.txt",
        "/.atlas/secret",
    ] {
        assert_eq!(moteur.voir(cache).code, 404, "{cache}");
    }

    // Une erreur reste dans le terminal, et l'ouvrier continue.
    let panne = moteur.voir("/panne");
    assert_eq!(panne.code, 500);
    assert!(!panne.corps.contains("zéro") && !panne.corps.contains("page.fe"));
    assert_eq!(moteur.voir("/").code, 200);

    // Une même connexion sert plusieurs demandes, même envoyées d'avance.
    let mut flux = moteur.ouvrir();
    ecrire(&mut flux, "GET /blog/un", "", "");
    ecrire(&mut flux, "GET /style.css", "", "");
    ecrire(&mut flux, "HEAD /blog/deux", "", "");
    ecrire(&mut flux, "GET /blog/trois", "connection: close\r\n", "");
    assert!(lire(&mut flux, false).corps.contains("article un"));
    assert!(lire(&mut flux, false).corps.contains("color: red"));
    assert_eq!(lire(&mut flux, true).code, 200);
    assert!(lire(&mut flux, false).corps.contains("article trois"));
    assert_eq!(flux.read(&mut [0]).unwrap(), 0);

    // Une page gardée ne se fait qu'une fois, jusqu'à ce qu'on l'oublie.
    assert!(moteur.voir("/garde").corps.contains("faite 1 fois"));
    assert!(moteur.voir("/garde").corps.contains("faite 1 fois"));
    assert_eq!(
        moteur.demander("POST /garde/oublier", "", "").corps,
        "oubliée"
    );
    assert!(moteur.voir("/garde").corps.contains("faite 2 fois"));
    // Trop vieille, elle sert encore une fois pendant qu'une autre se fait.
    assert!(moteur.voir("/courte").corps.contains("faite 1 fois"));
    std::thread::sleep(Duration::from_millis(1100));
    assert!(moteur.voir("/courte").corps.contains("faite 1 fois"));
    let debut = Instant::now();
    while !moteur.voir("/courte").corps.contains("faite 2 fois") {
        assert!(debut.elapsed() < Duration::from_secs(20));
        std::thread::sleep(Duration::from_millis(20));
    }

    // Aucune visite ne se perd entre les ouvriers.
    std::thread::scope(|s| {
        for _ in 0..8 {
            s.spawn(|| {
                for _ in 0..25 {
                    assert_eq!(moteur.voir("/visites").code, 200);
                }
            });
        }
    });
    assert_eq!(moteur.voir("/visites").corps, "201");
}

#[test]
fn formulaires_et_sessions() {
    let dossier = site("formulaires", PAGES);
    let moteur = Moteur::lancer(&dossier, "servir", &["--ouvriers", "2"]);
    let entrer = |entetes: &str, corps: &str| {
        moteur.demander("POST /connexion", &format!("{FORMULAIRE}{entetes}"), corps)
    };
    let page = moteur.voir("/connexion").corps;
    assert!(
        page.contains("name=\"_action\" value=\"entrer\"") || page.contains("value=\"entrer\""),
        "{page}"
    );
    assert_eq!(moteur.voir("/prive").code, 303);
    assert_eq!(entrer("", "_action=entrer&nom=").code, 422);
    // Seules les fonctions marquées @action s'appellent.
    assert_eq!(entrer("", "_action=secr%C3%A8te").code, 400);
    assert_eq!(entrer("", "nom=Awa").code, 405);

    let entree = entrer("", "_action=entrer&nom=Awa+Dossou");
    assert_eq!(
        (entree.code, entree.entete("location")),
        (303, Some("/prive"))
    );
    let depose = entree.entete("set-cookie").unwrap();
    assert!(depose.contains("HttpOnly") && depose.contains("SameSite=Lax"));
    let cookie = depose.split(';').next().unwrap();
    let prive = |cookie: &str| moteur.demander("GET /prive", &format!("cookie: {cookie}\r\n"), "");
    assert!(prive(cookie).corps.contains("Bienvenue Awa Dossou"));
    // Un cookie retouché ne vaut plus rien.
    assert_eq!(prive(&cookie.replace("Awa", "Bio")).code, 303);
    // Un formulaire posé sur un autre site n'agit pas au nom du visiteur.
    let vole = format!("cookie: {cookie}\r\norigin: https://ailleurs.example\r\n");
    assert_eq!(entrer(&vole, "_action=entrer&nom=X").code, 403);
    let vole = format!("cookie: {cookie}\r\nsec-fetch-site: cross-site\r\n");
    assert_eq!(entrer(&vole, "_action=entrer&nom=X").code, 403);
    let ici = format!("cookie: {cookie}\r\norigin: http://essai\r\n");
    assert_eq!(entrer(&ici, "_action=entrer&nom=X").code, 303);
}

/// Valeur d'un attribut, avec ses signes rendus.
fn attribut(page: &str, nom: &str) -> String {
    let apres = page.split(&format!("{nom}=\"")).nth(1).unwrap();
    apres.split('"').next().unwrap().replace("&quot;", "\"")
}

#[test]
fn composants_vivants() {
    let dossier = site("vivants", PAGES);
    let moteur = Moteur::lancer(&dossier, "servir", &["--ouvriers", "2"]);
    let page = moteur.voir("/vivant").corps;
    let etat = attribut(&page, "data-etat");
    assert_eq!(etat, "{\"nombre\": 41}");
    let envoyer = |etat: &str, suite: &str| {
        let corps = format!(
            "{{\"vivant\": \"{}\", \"etat\": \"{}\", \"sceau\": \"{}\", {suite}}}",
            attribut(&page, "data-vivant"),
            etat.replace('"', "\\\""),
            attribut(&page, "data-sceau"),
        );
        moteur.demander(
            "POST /_atlas/vivant",
            "content-type: application/json\r\n",
            &corps,
        )
    };
    let suivant = envoyer(&etat, "\"evenement\": \"plus\", \"arguments\": []");
    assert_eq!(suivant.code, 200, "{}", suivant.corps);
    assert!(suivant.corps.contains(">42</button>"), "{}", suivant.corps);
    let suivant = envoyer(&etat, "\"evenement\": \"plus\", \"arguments\": [9]");
    assert!(suivant.corps.contains(">50</button>"));
    // Ni état inventé, ni méthode que la classe n'offre pas.
    assert_eq!(
        envoyer("{\"nombre\": 99}", "\"evenement\": \"plus\"").code,
        409
    );
    assert_eq!(envoyer(&etat, "\"evenement\": \"effacer\"").code, 400);
}

#[test]
fn une_boucle_sans_fin_ne_bloque_pas_le_site() {
    let dossier = site("sans-fin", PAGES);
    let moteur = Moteur::lancer(&dossier, "servir", &["--ouvriers", "2"]);
    let mut perdu = moteur.ouvrir();
    ecrire(&mut perdu, "GET /sans-fin", "", "");
    std::thread::sleep(Duration::from_millis(100));
    assert_eq!(moteur.voir("/").code, 200);
}

#[test]
fn l_atelier_suit_les_fichiers() {
    let dossier = site("atelier", PAGES);
    let moteur = Moteur::lancer(&dossier, "développer", &[]);
    assert!(moteur.voir("/").corps.contains("data-atelier"));
    let version = moteur.voir("/_atlas/version").corps;
    let attendre = |quoi: &str| {
        let debut = Instant::now();
        loop {
            let vue = moteur.voir("/");
            if vue.corps.contains(quoi) {
                return vue;
            }
            assert!(debut.elapsed() < Duration::from_secs(30), "{}", vue.corps);
            std::thread::sleep(Duration::from_millis(50));
        }
    };
    poser(
        &dossier,
        &[(
            "pages/page.fe",
            "fonction page(demande):\n    retourner \"Changée\"\n",
        )],
    );
    attendre("Changée");
    assert_ne!(moteur.voir("/_atlas/version").corps, version);
    // Une faute s'explique dans la page, avec sa ligne, puis se corrige.
    poser(
        &dossier,
        &[(
            "pages/page.fe",
            "fonction page(demande):\n    retourner inconnu\n",
        )],
    );
    let faute = attendre("inconnu");
    assert_eq!(faute.code, 500);
    assert!(faute.corps.contains("ligne 2"), "{}", faute.corps);
    poser(
        &dossier,
        &[(
            "pages/page.fe",
            "fonction page(demande):\n    retourner \"Réparée\"\n",
        )],
    );
    attendre("Réparée");
}

#[test]
fn le_site_modele() {
    let ici = site("modele", &[]);
    reussir(
        feron(&ici, &["atlas", "nouveau", "mon-site"])
            .output()
            .unwrap(),
    );
    let dossier = ici.join("mon-site");
    let essais = reussir(feron(&dossier, &["tester"]).output().unwrap());
    assert!(essais.contains('2'), "{essais}");
    reussir(feron(&dossier, &["verifier"]).output().unwrap());
    reussir(
        feron(&dossier, &["formater", "--vérifier"])
            .output()
            .unwrap(),
    );
    let routes = reussir(feron(&dossier, &["atlas", "routes"]).output().unwrap());
    for attendue in [
        "/  page",
        "/bonjour/[nom]  page gardée 60 s",
        "/api/heure  GET",
    ] {
        assert!(routes.contains(attendue), "{routes}");
    }
    let moteur = Moteur::lancer(&dossier, "servir", &[]);
    assert!(moteur.voir("/bonjour/Awa").corps.contains("Bonjour Awa !"));
    assert_eq!(moteur.voir("/api/heure").code, 200);
}

#[test]
fn construire_un_site_sans_moteur() {
    let dossier = site(
        "construire",
        &[
            ("public/style.css", "body { color: red }"),
            ("pages/page.fe", "garder = vrai\n\nfonction page(demande):\n    retourner \"Accueil\"\n"),
            (
                "pages/[ville]/page.fe",
                "garder = vrai\n\nfonction chemins():\n    retourner [{\"ville\": \"Cotonou\"}, {\"ville\": \"Paris\"}]\n\nfonction page(demande, ville):\n    retourner ville\n",
            ),
            ("pages/heure/route.fe", "fonction GET(demande):\n    retourner 1\n"),
        ],
    );
    let sortie = reussir(feron(&dossier, &["atlas", "construire"]).output().unwrap());
    assert!(
        sortie.contains("3 pages") && sortie.contains("/heure"),
        "{sortie}"
    );
    let lire = |nom: &str| std::fs::read_to_string(dossier.join("sortie").join(nom)).unwrap();
    assert!(lire("index.html").contains("Accueil"));
    assert!(lire("Cotonou/index.html").contains("Cotonou"));
    assert!(lire("style.css").contains("red"));
    assert!(lire("_atlas/client.js").contains("data-vivant"));
}

#[test]
fn fautes_du_site() {
    let fautes = [
        (
            "sans-fonction",
            &[("pages/page.fe", "x = 1\n")][..],
            "doit définir la fonction page",
        ),
        (
            "deux-reponses",
            &[
                (
                    "pages/page.fe",
                    "fonction page(demande):\n    retourner 1\n",
                ),
                (
                    "pages/route.fe",
                    "fonction GET(demande):\n    retourner 1\n",
                ),
            ],
            "une adresse n'a qu'une réponse",
        ),
        ("sans-pages", &[], "il n'y a pas de dossier « pages »"),
    ];
    for (nom, fichiers, attendu) in fautes {
        let dossier = site(nom, fichiers);
        let sortie = feron(&dossier, &["atlas", "servir", "--port", "0"])
            .output()
            .unwrap();
        assert_eq!(sortie.status.code(), Some(1), "{nom}");
        let erreurs = String::from_utf8_lossy(&sortie.stderr).into_owned();
        assert!(erreurs.contains(attendu), "{erreurs}");
    }
}

/// Une page gardée pour tous ne montre jamais ce qui est à un seul visiteur.
#[test]
fn une_page_gardee_ne_lit_pas_le_visiteur() {
    let dossier = site(
        "gardee",
        &[("pages/page.fe", "garder = 60\n\nfonction page(demande):\n    retourner demande.cookies.obtenir(\"nom\", \"\")\n")],
    );
    let moteur = Moteur::lancer(&dossier, "servir", &[]);
    assert_eq!(moteur.voir("/").code, 500);
}
