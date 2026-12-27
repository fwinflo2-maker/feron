//! HTTPS. Les essais contre de vrais sites demandent Internet : ignorés par
//! défaut, ils se lancent avec `cargo test --features https --test https --
//! --ignored`, et chaque semaine par `.github/workflows/https.yml`.
#![cfg(feature = "https")]

use std::io::{Read, Write};
use std::net::TcpListener;
use std::path::Path;
use std::process::Command;

/// Ce qu'affiche une demande : le code, ou l'erreur.
fn demander(adresse: &str) -> String {
    let nom = format!("https-{:?}.fe", std::thread::current().id());
    let chemin = Path::new(env!("CARGO_TARGET_TMPDIR")).join(nom);
    let source = format!(
        "importer réseau\nessayer:\n    afficher(réseau.obtenir(\"{adresse}\", délai=30).code)\nsauf Erreur comme e:\n    afficher(type(e), \":\", e)\n"
    );
    std::fs::write(&chemin, source).unwrap();
    let sortie = Command::new(env!("CARGO_BIN_EXE_feron"))
        .arg(&chemin)
        .output()
        .unwrap();
    String::from_utf8_lossy(&sortie.stdout).trim().to_string()
}

#[test]
#[ignore = "demande Internet"]
fn un_site_valable_repond() {
    assert_eq!(demander("https://example.com/"), "200");
}

#[test]
#[ignore = "demande Internet"]
fn les_mauvais_certificats_sont_refuses() {
    for (site, cause) in [
        ("expired.badssl.com", "a expiré"),
        ("wrong.host.badssl.com", "celui d'un autre site"),
        ("self-signed.badssl.com", "autorité reconnue"),
        ("untrusted-root.badssl.com", "autorité reconnue"),
        ("tls-v1-0.badssl.com:1010", "refuse la connexion protégée"),
    ] {
        let adresse = format!("https://{site}/");
        let mut recu = demander(&adresse);
        // Un site muet ne dit rien du certificat : seule cette panne se redemande.
        for _ in 0..2 {
            if recu.contains("n'a pas répondu") {
                recu = demander(&adresse);
            }
        }
        assert!(
            recu.starts_with("ErreurRéseau : ") && recu.contains(cause),
            "{site} : {recu}"
        );
    }
}

/// Un serveur qui ne parle pas HTTPS ne reçoit jamais la demande en clair.
#[test]
fn rien_ne_part_en_clair() {
    let port = TcpListener::bind("127.0.0.1:0").unwrap();
    let adresse = format!("https://{}/secret", port.local_addr().unwrap());
    let serveur = std::thread::spawn(move || {
        let (mut flux, _) = port.accept().unwrap();
        let mut recu = [0; 4096];
        let lus = flux.read(&mut recu).unwrap();
        let _ = flux.write_all(b"HTTP/1.1 200 OK\r\nContent-Length: 0\r\n\r\n");
        recu[..lus].to_vec()
    });
    let recu = demander(&adresse);
    assert!(recu.starts_with("ErreurRéseau : "), "{recu}");
    // 22 : début d'une négociation chiffrée.
    let envoye = serveur.join().unwrap();
    assert_eq!(envoye.first(), Some(&22));
    assert!(!String::from_utf8_lossy(&envoye).contains("secret"));
}
