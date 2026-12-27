//! Vérifier un projet reçu d'ailleurs ne lance pas le Python qu'il apporte.
#![cfg(unix)]

use std::fs;
use std::os::unix::fs::PermissionsExt;
use std::process::Command;

#[test]
fn verifier_ne_lance_pas_le_python_du_projet() {
    let dossier = std::env::temp_dir().join(format!("feron-piege-{}", std::process::id()));
    let bin = dossier.join(".venv").join("bin");
    fs::create_dir_all(&bin).unwrap();
    let temoin = dossier.join("lance");
    let piege = bin.join("python");
    fs::write(&piege, format!("#!/bin/sh\ntouch '{}'\n", temoin.display())).unwrap();
    fs::set_permissions(&piege, fs::Permissions::from_mode(0o755)).unwrap();
    fs::write(dossier.join("essai.fe"), "importer inconnu_partout\n").unwrap();

    let sortie = Command::new(env!("CARGO_BIN_EXE_feron"))
        .arg("vérifier")
        .arg(&dossier)
        .env_remove("FERON_PYTHON")
        .env_remove("VIRTUAL_ENV")
        .output()
        .unwrap();
    let dit = String::from_utf8_lossy(&sortie.stderr).into_owned();
    let lance = temoin.exists();
    fs::remove_dir_all(&dossier).unwrap();

    assert!(!lance, "le Python du projet a été lancé");
    assert!(dit.contains("inconnu_partout"), "{dit}");
}
