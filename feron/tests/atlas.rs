//! Le raccord d'Atlas, dont tous les essais sont dans son propre dépôt.
#![cfg(feature = "atlas")]

use std::io::{BufRead, BufReader, Read, Write};
use std::net::TcpStream;
use std::path::Path;
use std::process::{Command, Stdio};

fn feron(dossier: &Path, arguments: &[&str]) -> Command {
    let mut commande = Command::new(env!("CARGO_BIN_EXE_feron"));
    commande
        .args(arguments)
        .current_dir(dossier)
        .env("FERON_PYTHON", "/inexistant")
        .env_remove("PORT");
    commande
}

#[test]
fn un_site_neuf_se_teste_et_se_sert() {
    let ici = Path::new(env!("CARGO_TARGET_TMPDIR")).join("atlas");
    let _ = std::fs::remove_dir_all(&ici);
    std::fs::create_dir_all(&ici).unwrap();
    let site = ici.join("mon-site");
    for (dossier, arguments) in [
        (&ici, &["atlas", "nouveau", "mon-site"][..]),
        (&site, &["tester"]),
        (&site, &["atlas", "routes"]),
    ] {
        let sortie = feron(dossier, arguments).output().unwrap();
        let erreurs = String::from_utf8_lossy(&sortie.stderr).into_owned();
        assert!(sortie.status.success(), "{arguments:?} : {erreurs}");
    }
    let mut moteur = feron(
        &site,
        &["atlas", "servir", "--port", "0", "--ouvriers", "2"],
    )
    .stdout(Stdio::piped())
    .spawn()
    .unwrap();
    let mut ligne = String::new();
    BufReader::new(moteur.stdout.take().unwrap())
        .read_line(&mut ligne)
        .unwrap();
    let port = ligne.split("localhost:").nth(1).unwrap();
    let port: u16 = port.split(' ').next().unwrap().parse().unwrap();
    let mut flux = TcpStream::connect(("127.0.0.1", port)).unwrap();
    let demande = "GET /bonjour/Awa HTTP/1.1\r\nhost: essai\r\nconnection: close\r\n\r\n";
    flux.write_all(demande.as_bytes()).unwrap();
    let mut page = String::new();
    flux.read_to_string(&mut page).unwrap();
    let _ = moteur.kill();
    let _ = moteur.wait();
    assert!(page.contains("Bonjour Awa !"), "{page}");
}
