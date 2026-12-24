//! Ouvre Feron IDE sans fenêtre de console : ce que lancent le menu Démarrer et
//! l'explorateur. Dans un terminal, `feron ide` fait la même chose.
#![windows_subsystem = "windows"]
#![deny(unsafe_code)]

use std::process::{exit, Command};

fn main() {
    let ici = std::env::current_exe().expect("la place de ce programme");
    let mut feron = Command::new(ici.with_file_name("feron.exe"));
    feron.arg("ide").args(std::env::args_os().skip(1));
    #[cfg(windows)]
    {
        use std::os::windows::process::CommandExt;
        // Une console existe, mais ne se voit pas : les programmes lancés
        // depuis l'IDE l'emploient au lieu d'ouvrir la leur.
        feron.creation_flags(0x0800_0000);
    }
    // Rester jusqu'à la fin garde l'icône de la barre des tâches bien rangée.
    match feron.status() {
        Ok(fin) => exit(fin.code().unwrap_or(1)),
        Err(_) => exit(1),
    }
}
