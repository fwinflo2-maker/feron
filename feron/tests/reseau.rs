//! Le module `réseau`, contre de vrais serveurs ouverts sur cette machine.

use std::io::{Read, Write};
use std::net::{TcpListener, TcpStream};
use std::path::{Path, PathBuf};
use std::process::{Child, Command, Output, Stdio};
use std::sync::mpsc::{channel, Receiver};
use std::thread;
use std::time::{Duration, Instant};

/// Programme en cours ; il ne survit jamais à l'essai qui l'a lancé.
struct Lance(Option<Child>);

impl Lance {
    fn finir(mut self) -> Output {
        let debut = Instant::now();
        let mut lance = self.0.take().unwrap();
        while lance.try_wait().unwrap().is_none() {
            if debut.elapsed() > Duration::from_secs(60) {
                lance.kill().unwrap();
            }
            thread::sleep(Duration::from_millis(5));
        }
        lance.wait_with_output().unwrap()
    }
}

impl Drop for Lance {
    fn drop(&mut self) {
        if let Some(lance) = &mut self.0 {
            let _ = lance.kill();
        }
    }
}

fn demarrer(options: &[&str], source: &str) -> Lance {
    let nom = format!("reseau-{:?}.fe", thread::current().id());
    let chemin = Path::new(env!("CARGO_TARGET_TMPDIR")).join(nom);
    std::fs::write(&chemin, source).unwrap();
    let lance = Command::new(env!("CARGO_BIN_EXE_feron"))
        .args(options)
        .arg(&chemin)
        .stdin(Stdio::null())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn();
    Lance(Some(lance.unwrap()))
}

fn lancer(options: &[&str], source: &str) -> Output {
    demarrer(options, source).finir()
}

fn sortie(source: &str) -> String {
    let faite = lancer(&[], source);
    let erreurs = String::from_utf8_lossy(&faite.stderr).into_owned();
    assert!(faite.status.success(), "{erreurs}");
    String::from_utf8(faite.stdout)
        .unwrap()
        .replace("\r\n", "\n")
}

/// Exécute `corps` et renvoie le genre de l'erreur et son message.
fn erreur(corps: &str) -> String {
    let corps = corps.replace('\n', "\n    ");
    sortie(&format!(
        "importer réseau\nessayer:\n    {corps}\nsauf Erreur comme e:\n    afficher(type(e), \":\", e)\n"
    ))
}

fn message(flux: &mut TcpStream) -> String {
    let mut lu = Vec::new();
    let mut octet = [0];
    while !lu.ends_with(b"\r\n\r\n") {
        if flux.read(&mut octet).unwrap_or(0) == 0 {
            break;
        }
        lu.push(octet[0]);
    }
    let entetes = String::from_utf8_lossy(&lu).into_owned();
    let longueur = entetes
        .lines()
        .find_map(|l| l.strip_prefix("content-length: "))
        .map_or(0, |n| n.parse().unwrap());
    let mut corps = vec![0; longueur];
    flux.read_exact(&mut corps).unwrap();
    entetes + &String::from_utf8(corps).unwrap()
}

/// Serveur qui donne une réponse toute faite à chaque connexion, et rapporte
/// ce qu'il a reçu.
fn serveur(reponses: Vec<Vec<u8>>) -> (String, Receiver<String>) {
    let port = TcpListener::bind("127.0.0.1:0").unwrap();
    let adresse = format!("http://{}", port.local_addr().unwrap());
    let (vers, recus) = channel();
    thread::spawn(move || {
        for reponse in reponses {
            let (mut flux, _) = port.accept().unwrap();
            let _ = vers.send(message(&mut flux));
            let _ = flux.write_all(&reponse);
        }
    });
    (adresse, recus)
}

fn un(reponse: &str) -> (String, Receiver<String>) {
    serveur(vec![reponse.as_bytes().to_vec()])
}

fn attendu(recus: &Receiver<String>) -> String {
    recus.recv_timeout(Duration::from_secs(10)).unwrap()
}

#[test]
fn obtenir_et_envoyer() {
    let (adresse, recus) = serveur(vec![
        "HTTP/1.1 200 OK\r\nContent-Type: application/json\r\nContent-Length: 14\r\nConnection: close\r\n\r\n{\"nom\": \"Été\"}"
            .replace("14", "16")
            .into_bytes(),
        b"HTTP/1.1 201 Created\r\nContent-Length: 0\r\nConnection: close\r\n\r\n".to_vec(),
    ]);
    let affiche = sortie(&format!(
        r#"importer réseau
r = réseau.obtenir("{adresse}/étape", {{"q": "a & b", "n": [1, 2]}}, entêtes={{"X-Clé": "secret"}} si faux sinon {{"X-Cle": "secret"}})
afficher(r.code, r.réussie, r.json()["nom"], r.entêtes["content-type"])
r = réseau.envoyer("{adresse}/clients", {{"nom": "Léa"}})
afficher(r.code, "[" + r.texte() + "]")
"#
    ));
    assert_eq!(affiche, "200 vrai Été application/json\n201 []\n");
    let premier = attendu(&recus);
    assert!(
        premier.starts_with("GET /%C3%A9tape?q=a%20%26%20b&n=1&n=2 HTTP/1.1\r\nhost: 127.0.0.1:"),
        "{premier}"
    );
    assert!(premier.contains("\r\nx-cle: secret\r\n"), "{premier}");
    let second = attendu(&recus);
    assert!(second.starts_with("POST /clients HTTP/1.1\r\n"), "{second}");
    assert!(second.contains("content-type: application/json; charset=utf-8\r\n"));
    let corps = second.split("\r\n\r\n").nth(1).unwrap();
    assert_eq!(corps.replace([' ', '\n'], ""), r#"{"nom":"Léa"}"#);
}

#[test]
fn connexion_gardee_puis_fermee_en_face() {
    let port = TcpListener::bind("127.0.0.1:0").unwrap();
    let adresse = format!("http://{}", port.local_addr().unwrap());
    let serveur = thread::spawn(move || {
        const OK: &[u8] = b"HTTP/1.1 200 OK\r\nContent-Length: 2\r\n\r\nok";
        let (mut flux, _) = port.accept().unwrap();
        for _ in 0..2 {
            message(&mut flux);
            flux.write_all(OK).unwrap();
        }
        drop(flux);
        let (mut flux, _) = port.accept().unwrap();
        let get = message(&mut flux);
        flux.write_all(OK).unwrap();
        // La connexion est encore bonne, mais un POST en ouvre une autre.
        let (mut autre, _) = port.accept().unwrap();
        let post = message(&mut autre);
        autre.write_all(OK).unwrap();
        (get, post)
    });
    let affiche = sortie(&format!(
        "importer réseau\npour i dans intervalle(3):\n    afficher(réseau.obtenir(\"{adresse}/{{i}}\").texte())\nafficher(réseau.envoyer(\"{adresse}/fin\", 1).texte())\n"
    )
    .replace("obtenir(\"", "obtenir(f\""));
    assert_eq!(affiche, "ok\nok\nok\nok\n");
    let (get, post) = serveur.join().unwrap();
    assert!(get.starts_with("GET /2 "), "{get}");
    assert!(post.starts_with("POST /fin "), "{post}");
}

#[test]
fn redirections() {
    let (autre, recus_autre) = un("HTTP/1.1 200 OK\r\nConnection: close\r\n\r\narrivé");
    let (adresse, recus) = serveur(vec![
        b"HTTP/1.1 302 Found\r\nLocation: /b?x=1\r\nContent-Length: 0\r\nConnection: close\r\n\r\n"
            .to_vec(),
        format!(
            "HTTP/1.1 307 Temporary Redirect\r\nLocation: {autre}/c\r\nConnection: close\r\n\r\n"
        )
        .into_bytes(),
    ]);
    let affiche = sortie(&format!(
        "importer réseau\nr = réseau.envoyer(\"{adresse}/a\", {{\"n\": 1}}, entêtes={{\"Authorization\": \"secret\", \"X-Suivi\": \"7\", \"Content-Encoding\": \"identity\", \"Content-Language\": \"fr\", \"Content-Location\": \"/a\"}})\nafficher(r.code, r.texte(), r.adresse)\n"
    ));
    assert_eq!(affiche, format!("200 arrivé {autre}/c\n"));
    let premier = attendu(&recus);
    assert!(premier.starts_with("POST /a "), "{premier}");
    assert!(premier.contains("content-language: fr"), "{premier}");
    let second = attendu(&recus);
    // 302 : la suite se demande sans renvoyer le message, comme un navigateur.
    assert!(second.starts_with("GET /b?x=1 "), "{second}");
    assert!(second.contains("authorization: secret") && !second.contains("content-"));
    // Autre serveur : le secret n'y va pas.
    let troisieme = attendu(&recus_autre);
    assert!(troisieme.starts_with("GET /c "), "{troisieme}");
    assert!(!troisieme.contains("secret") && troisieme.contains("x-suivi: 7"));

    let boucle = b"HTTP/1.1 302 Found\r\nLocation: /\r\nConnection: close\r\n\r\n".to_vec();
    let (adresse, _recus) = serveur(vec![boucle; 6]);
    assert_eq!(
        erreur(&format!("réseau.obtenir(\"{adresse}\")")),
        format!("ErreurRéseau : plus de 5 redirections depuis {adresse}/\n")
    );
    let (adresse, _recus) =
        un("HTTP/1.1 302 Found\r\nLocation: file:///etc/passwd\r\nConnection: close\r\n\r\n");
    assert!(erreur(&format!("réseau.obtenir(\"{adresse}\")")).contains("adresse illisible"));
}

#[test]
fn reponses_refusees() {
    for (reponse, cause) in [
        ("SSH-2.0-OpenSSH\r\n", "il ne répond pas en HTTP"),
        (
            "HTTP/1.1 200 OK\r\nContent-Length: 10\r\n\r\nabc",
            "a coupé la connexion",
        ),
        (
            "HTTP/1.1 200 OK\r\nContent-Length: 1\r\nContent-Length: 2\r\n\r\nabc",
            "un entête est illisible",
        ),
        (
            "HTTP/1.1 200 OK\r\nContent-Length: -1\r\n\r\n",
            "la longueur du message est illisible",
        ),
        (
            "HTTP/1.1 200 OK\r\nTransfer-Encoding: chunked\r\n\r\nzz\r\n",
            "un morceau du message est illisible",
        ),
        (
            "HTTP/1.1 200 OK\r\nTransfer-Encoding: gzip\r\n\r\n",
            "codage inconnu : gzip",
        ),
        (
            "HTTP/1.1 200 OK\r\nContent-Length: 99999999999\r\n\r\n",
            "elle dépasse 1000 octets",
        ),
        ("HTTP/1.1 200 OK\r\n", "a coupé la connexion"),
        ("", "a coupé la connexion"),
    ] {
        let (adresse, _recus) = un(reponse);
        let recu = erreur(&format!(
            "réseau.demander(\"GET\", \"{adresse}\", maximum=1000)"
        ));
        assert!(
            recu.starts_with("ErreurRéseau : ") && recu.contains(cause),
            "{reponse:?} : {recu}"
        );
    }
    let long = format!("HTTP/1.1 200 OK\r\nA: {}\r\n\r\n", "x".repeat(70_000));
    let (adresse, _recus) = un(&long);
    assert!(erreur(&format!("réseau.obtenir(\"{adresse}\")")).contains("trop longs"));
}

#[test]
fn delai_et_serveur_absent() {
    let port = TcpListener::bind("127.0.0.1:0").unwrap();
    let adresse = format!("http://{}", port.local_addr().unwrap());
    let debut = Instant::now();
    assert_eq!(
        erreur(&format!("réseau.obtenir(\"{adresse}\", délai=0.5)")),
        "ErreurRéseau : 127.0.0.1 n'a pas répondu en 0.5 s\n"
    );
    assert!(debut.elapsed() < Duration::from_secs(8));
    drop(port);
    let absent = erreur(&format!("réseau.obtenir(\"{adresse}\", délai=5)"));
    assert!(absent.contains("127.0.0.1 "), "{absent}");
    let inconnu = erreur("réseau.obtenir(\"http://nulle-part.invalid/\")");
    assert_eq!(
        inconnu,
        "ErreurRéseau : le serveur nulle-part.invalid est introuvable\n"
    );
}

/// Un serveur qui envoie octet par octet ne doit pas retenir le programme.
#[test]
fn delai_total() {
    let port = TcpListener::bind("127.0.0.1:0").unwrap();
    let adresse = format!("http://{}", port.local_addr().unwrap());
    thread::spawn(move || {
        let (mut flux, _) = port.accept().unwrap();
        message(&mut flux);
        let _ = flux.write_all(b"HTTP/1.1 200 OK\r\n");
        while flux.write_all(b"a").is_ok() {
            thread::sleep(Duration::from_millis(100));
        }
    });
    let debut = Instant::now();
    let recu = erreur(&format!("réseau.obtenir(\"{adresse}\", délai=1)"));
    assert!(recu.contains("n'a pas répondu en 1 s"), "{recu}");
    assert!(debut.elapsed() < Duration::from_secs(10));
}

/// Une réponse plus longue que le délai arrive entière si elle avance.
#[test]
fn reponse_lente_mais_reguliere() {
    let port = TcpListener::bind("127.0.0.1:0").unwrap();
    let adresse = format!("http://{}", port.local_addr().unwrap());
    thread::spawn(move || {
        let (mut flux, _) = port.accept().unwrap();
        message(&mut flux);
        let _ = flux.write_all(b"HTTP/1.1 200 OK\r\nContent-Length: 6\r\n\r\n");
        for _ in 0..6 {
            thread::sleep(Duration::from_millis(500));
            let _ = flux.write_all(b"a");
        }
    });
    let debut = Instant::now();
    let affiche = sortie(&format!(
        "importer réseau\nafficher(réseau.obtenir(\"{adresse}\", délai=2).texte())\n"
    ));
    assert_eq!(affiche, "aaaaaa\n");
    assert!(debut.elapsed() > Duration::from_secs(2));
}

/// Chaque octet arrive à temps, mais le corps n'avance pas assez pour finir.
#[test]
fn corps_au_compte_gouttes() {
    let port = TcpListener::bind("127.0.0.1:0").unwrap();
    let adresse = format!("http://{}", port.local_addr().unwrap());
    thread::spawn(move || {
        let (mut flux, _) = port.accept().unwrap();
        message(&mut flux);
        let _ = flux.write_all(b"HTTP/1.1 200 OK\r\nContent-Length: 100000\r\n\r\n");
        while flux.write_all(b"a").is_ok() {
            thread::sleep(Duration::from_millis(50));
        }
    });
    let debut = Instant::now();
    let recu = erreur(&format!("réseau.obtenir(\"{adresse}\", délai=0.5)"));
    assert!(recu.contains("trop lentement"), "{recu}");
    assert!(debut.elapsed() < Duration::from_secs(30));
}

/// Une réponse qui donne deux longueurs ne laisse pas sa connexion resservir.
#[test]
fn deux_longueurs() {
    let port = TcpListener::bind("127.0.0.1:0").unwrap();
    let adresse = format!("http://{}", port.local_addr().unwrap());
    thread::spawn(move || {
        let mut gardees = Vec::new();
        for _ in 0..2 {
            let (mut flux, _) = port.accept().unwrap();
            message(&mut flux);
            let _ = flux.write_all(
                b"HTTP/1.1 200 OK\r\nContent-Length: 2\r\nTransfer-Encoding: chunked\r\n\r\n2\r\nok\r\n0\r\n\r\n",
            );
            gardees.push(flux);
        }
        thread::sleep(Duration::from_secs(10));
    });
    let affiche = sortie(&format!(
        "importer réseau\nafficher(réseau.obtenir(\"{adresse}\", délai=5).texte())\nafficher(réseau.obtenir(\"{adresse}\", délai=5).texte())\n"
    ));
    assert_eq!(affiche, "ok\nok\n");
}

#[test]
fn valeurs_refusees() {
    for (appel, cause) in [
        (
            "réseau.obtenir(\"ex.org\")",
            "commence par https:// ou http://",
        ),
        (
            "réseau.obtenir(\"file:///etc/passwd\")",
            "commence par https:// ou http://",
        ),
        ("réseau.obtenir(\"http://a/ b\")", "ni espace"),
        (
            "réseau.obtenir(\"http://moi:secret@ex.org\")",
            "mot de passe",
        ),
        (
            "réseau.obtenir(\"http://ex.org\", entêtes={\"A\": \"1\\r\\nB: 2\"})",
            "caractère invisible",
        ),
        (
            "réseau.obtenir(\"http://ex.org\", entêtes={\"Host\": \"x\"})",
            "Feron écrit lui-même",
        ),
        ("réseau.obtenir(\"http://ex.org\", délai=0)", "un délai va"),
        (
            "réseau.demander(\"get\", \"http://ex.org\")",
            "n'est pas une méthode HTTP",
        ),
    ] {
        let recu = erreur(appel);
        assert!(
            recu.starts_with("ErreurValeur : ") && recu.contains(cause),
            "{appel} : {recu}"
        );
    }
}

#[test]
fn vérifier_et_corps_binaire() {
    let (adresse, _recus) = un("HTTP/1.1 404 Not Found\r\nContent-Length: 3\r\n\r\nnon");
    assert_eq!(
        erreur(&format!(
            "essayer:\n    réseau.obtenir(\"{adresse}/x\").vérifier()\nsauf réseau.ErreurRéponse comme e:\n    afficher(e.réponse.code, e.réponse.texte())\n    échouer(e)"
        )),
        format!("404 non\nErreurRéponse : {adresse}/x a répondu 404\n")
    );
    let mut image = b"HTTP/1.1 200 OK\r\nContent-Length: 4\r\n\r\n".to_vec();
    image.extend([0x89, b'P', 0xff, 0]);
    let (adresse, _recus) = serveur(vec![image]);
    let recu = erreur(&format!("réseau.obtenir(\"{adresse}\").texte()"));
    assert!(recu.contains("n'est pas un texte"), "{recu}");
}

fn dossier(nom: &str) -> PathBuf {
    let dossier = Path::new(env!("CARGO_TARGET_TMPDIR")).join(nom);
    let _ = std::fs::remove_dir_all(&dossier);
    std::fs::create_dir_all(&dossier).unwrap();
    dossier
}

#[test]
fn telechargement() {
    let dossier = dossier("telechargement");
    let chemin = dossier.join("image.bin");
    let ecrit = chemin.to_str().unwrap().replace('\\', "/");
    let contenu: Vec<u8> = (0..200_000_u32).map(|n| (n * 7 % 251) as u8).collect();
    let mut reponse = b"HTTP/1.1 200 OK\r\nTransfer-Encoding: chunked\r\n\r\n".to_vec();
    for morceau in contenu.chunks(4096) {
        reponse.extend(format!("{:x}\r\n", morceau.len()).bytes());
        reponse.extend(morceau);
        reponse.extend(b"\r\n");
    }
    reponse.extend(b"0\r\n\r\n");
    let (adresse, _recus) = serveur(vec![reponse]);
    sortie(&format!(
        "importer réseau\nréseau.télécharger(\"{adresse}\", \"{ecrit}\")\n"
    ));
    assert!(std::fs::read(&chemin).unwrap() == contenu);

    // Un échec laisse l'ancien fichier, et rien d'autre dans le dossier.
    for reponse in [
        "HTTP/1.1 200 OK\r\nContent-Length: 10\r\n\r\nabc",
        "HTTP/1.1 500 Oups\r\nContent-Length: 3\r\n\r\nabc",
    ] {
        let (adresse, _recus) = un(reponse);
        assert!(
            erreur(&format!("réseau.télécharger(\"{adresse}\", \"{ecrit}\")")).contains("Erreur")
        );
        assert!(std::fs::read(&chemin).unwrap() == contenu);
        assert_eq!(std::fs::read_dir(&dossier).unwrap().count(), 1);
    }
    let (adresse, _recus) = un("HTTP/1.1 200 OK\r\nContent-Length: 1\r\n\r\na");
    let recu = erreur(&format!(
        "réseau.télécharger(\"{adresse}\", \"{ecrit}/non/x\")"
    ));
    assert!(recu.contains("impossible d'écrire"), "{recu}");
}

/// Un refus ou une redirection reste en mémoire : sa taille est bornée, même
/// quand le fichier attendu peut être énorme.
#[test]
fn telechargement_refuse_trop_gros() {
    let chemin = dossier("refus-enorme").join("x.bin");
    let ecrit = chemin.to_str().unwrap().replace('\\', "/");
    for debut in ["404 Not Found", "302 Found\r\nLocation: /b"] {
        let (adresse, _recus) = un(&format!(
            "HTTP/1.1 {debut}\r\nContent-Length: 1000000000\r\n\r\n"
        ));
        let recu = erreur(&format!("réseau.télécharger(\"{adresse}\", \"{ecrit}\")"));
        assert!(recu.contains("elle dépasse 16777216 octets"), "{recu}");
    }
    assert!(!chemin.exists());
}

const SERVICE: &str = r#"importer réseau, fichiers

fonction répondre(demande):
    si demande.chemin == "/json":
        renvoyer {"reçu": demande.json()["n"] + 1}
    si demande.chemin == "/page":
        renvoyer réseau.page("<p>été</p>")
    si demande.chemin == "/panne":
        échouer(Erreur("secret du serveur"))
    si demande.chemin == "/vide":
        renvoyer réseau.Envoi(code=204, entêtes={"X-Fait": "oui"})
    renvoyer f"{demande.méthode} {demande.chemin} {demande.paramètres} {demande.origine}"

réseau.servir(répondre, port=0, demandes=NOMBRE, délai=2, maximum=1000, prêt=fonction(n): fichiers.écrire("FICHIER", texte(n)))
"#;

/// Lance un service Feron et rend son adresse, sans le protocole.
fn service(demandes: usize) -> (String, Lance) {
    let nom = format!("port-{:?}.txt", thread::current().id());
    let fichier = Path::new(env!("CARGO_TARGET_TMPDIR")).join(nom);
    let _ = std::fs::remove_file(&fichier);
    let source = SERVICE
        .replace("NOMBRE", &demandes.to_string())
        .replace("FICHIER", &fichier.to_str().unwrap().replace('\\', "/"));
    let service = demarrer(&[], &source);
    for _ in 0..400 {
        if let Ok(port) = std::fs::read_to_string(&fichier) {
            if !port.is_empty() {
                return (format!("127.0.0.1:{port}"), service);
            }
        }
        thread::sleep(Duration::from_millis(25));
    }
    panic!("le service n'a pas démarré");
}

fn echanger(adresse: &str, demande: &str) -> String {
    let mut flux = TcpStream::connect(adresse).unwrap();
    flux.write_all(demande.as_bytes()).unwrap();
    let mut recu = String::new();
    flux.read_to_string(&mut recu).unwrap();
    recu
}

#[test]
fn servir() {
    let (adresse, fini) = service(6);
    let demander = |debut: &str, corps: &str| {
        let longueur = corps.len();
        echanger(
            &adresse,
            &format!("{debut} HTTP/1.1\r\nHost: x\r\nContent-Length: {longueur}\r\n\r\n{corps}"),
        )
    };
    let recu = demander("GET /a%20b%C3%A9?x=1+2&y=%26", "");
    assert!(
        recu.starts_with("HTTP/1.1 200 OK\r\ncontent-type: text/plain; charset=utf-8\r\n"),
        "{recu}"
    );
    assert!(
        recu.contains("GET /a bé {") && recu.contains("1 2") && recu.contains("127.0.0.1"),
        "{recu}"
    );
    let recu = demander("POST /json", "{\"n\": 41}");
    assert!(
        recu.contains("application/json") && recu.contains("42"),
        "{recu}"
    );
    // Un accident ne coupe pas le service et n'en dit pas la cause.
    let recu = demander("GET /panne", "");
    assert!(
        recu.starts_with("HTTP/1.1 500 ") && !recu.contains("secret"),
        "{recu}"
    );
    let recu = demander("HEAD /page", "");
    assert!(
        recu.contains("content-length: 12\r\n") && recu.ends_with("\r\n\r\n"),
        "{recu}"
    );
    let recu = demander("GET /vide", "");
    assert!(
        recu.starts_with("HTTP/1.1 204 ") && recu.contains("x-fait: oui"),
        "{recu}"
    );

    // Refusées sans arriver au programme : elles ne comptent pas.
    for (demande, code) in [
        ("n'importe quoi\r\n\r\n", 400),
        ("GET / HTTP/1.1\r\n\r\n", 400),
        ("GET http://x/ HTTP/1.1\r\nHost: x\r\n\r\n", 400),
        (
            "POST / HTTP/1.1\r\nHost: x\r\nContent-Length: 1001\r\n\r\n",
            413,
        ),
        (
            "POST / HTTP/1.1\r\nHost: x\r\nContent-Length: 3\r\nTransfer-Encoding: chunked\r\n\r\n",
            400,
        ),
        (
            "POST / HTTP/1.1\r\nHost: x\r\nContent-Length: 3\r\n\r\na",
            408,
        ),
    ] {
        let recu = echanger(&adresse, demande);
        assert!(
            recu.starts_with(&format!("HTTP/1.1 {code} ")),
            "{demande:?} : {recu}"
        );
    }
    // Un client qui part aussitôt non plus.
    drop(TcpStream::connect(&adresse).unwrap());
    assert!(demander("GET /fin", "").contains("GET /fin"));

    let sortie = fini.finir();
    let erreurs = String::from_utf8_lossy(&sortie.stderr).into_owned();
    assert!(sortie.status.success(), "{erreurs}");
    assert!(
        erreurs.contains("GET /panne : Erreur, secret du serveur"),
        "{erreurs}"
    );
}

/// Un client qui n'arrête pas d'envoyer ne prive pas les autres du service.
#[test]
fn client_sans_fin() {
    let (adresse, fini) = service(2);
    let mut bavard = TcpStream::connect(&adresse).unwrap();
    bavard
        .write_all(b"GET /a HTTP/1.1\r\nHost: x\r\n\r\n")
        .unwrap();
    thread::spawn(move || {
        for _ in 0..400 {
            if bavard.write_all(b"a").is_err() {
                break;
            }
            thread::sleep(Duration::from_millis(50));
        }
    });
    let debut = Instant::now();
    let recu = echanger(&adresse, "GET /b HTTP/1.1\r\nHost: x\r\n\r\n");
    assert!(recu.contains("GET /b"), "{recu}");
    assert!(debut.elapsed() < Duration::from_secs(10));
    assert!(fini.finir().status.success());
}

/// Les autres sont servis pendant qu'un client n'a pas fini sa demande.
#[test]
fn un_client_lent_ne_fait_pas_attendre() {
    let (adresse, fini) = service(4);
    let mut lent = TcpStream::connect(&adresse).unwrap();
    lent.write_all(b"GET /lent HTTP/1.1\r\n").unwrap();
    for n in 0..3 {
        let recu = echanger(&adresse, &format!("GET /{n} HTTP/1.1\r\nHost: x\r\n\r\n"));
        assert!(recu.contains(&format!("GET /{n}")), "{recu}");
    }
    // Servi l'un après l'autre, il aurait déjà reçu un refus : délai dépassé.
    lent.write_all(b"Host: x\r\n\r\n").unwrap();
    let mut recu = String::new();
    lent.read_to_string(&mut recu).unwrap();
    assert!(recu.contains("GET /lent"), "{recu}");
    assert!(fini.finir().status.success());
}

#[test]
fn client_et_serveur_en_parallele() {
    let affiche = sortie(
        r#"importer réseau, parallèle

fonction serveur():
    essayer:
        réseau.servir(fonction(d): d.json()["n"] * 2, port=48917, demandes=3)
    sauf réseau.ErreurRéseau comme e:
        renvoyer texte(e)
    renvoyer "fini"

fonction client():
    résultats = []
    pour n dans intervalle(3):
        tant que vrai:
            essayer:
                résultats.ajouter(réseau.envoyer("http://127.0.0.1:48917/", {"n": n}).json())
                arrêter
            sauf réseau.ErreurRéseau:
                rien
    renvoyer résultats

afficher(parallèle.ensemble(serveur, client))
"#,
    );
    assert_eq!(affiche, "[\"fini\", [0, 2, 4]]\n");
}

#[test]
fn isole_et_port_pris() {
    let isole = lancer(
        &["--isolé"],
        "importer réseau\nréseau.obtenir(\"http://127.0.0.1:9/\")\n",
    );
    let erreurs = String::from_utf8_lossy(&isole.stderr).into_owned();
    assert!(
        !isole.status.success() && erreurs.contains("isolé"),
        "{erreurs}"
    );
    let port = TcpListener::bind("127.0.0.1:0").unwrap();
    let numero = port.local_addr().unwrap().port();
    let recu = erreur(&format!("réseau.servir(fonction(d): \"\", port={numero})"));
    assert_eq!(
        recu,
        format!("ErreurRéseau : le port {numero} est déjà pris\n")
    );
}

/// En face, personne ne parle HTTPS : avec ou sans l'extension, le refus est
/// clair et la demande ne part jamais en clair.
#[test]
fn https_sans_protection() {
    let (adresse, recus) = un("HTTP/1.1 200 OK\r\n\r\n");
    let recu = erreur(&format!(
        "réseau.obtenir(\"{}/confidentiel\", délai=2)",
        adresse.replace("http", "https")
    ));
    assert!(
        recu.contains("sans HTTPS") || recu.starts_with("ErreurRéseau"),
        "{recu}"
    );
    // Avec l'extension, le début d'une connexion chiffrée arrive quand même.
    let arrive = recus.recv_timeout(Duration::from_millis(200));
    #[cfg(not(feature = "https"))]
    assert!(arrive.is_err(), "{arrive:?}");
    let texte = arrive.unwrap_or_default();
    assert!(!texte.contains("confidentiel"), "{texte}");
    assert!(!texte.contains("HTTP/1.1"), "{texte}");
}
