//! Exécution, à part et bornée, du programme que confie un assistant.

use super::{objet, Reponse};
use crate::dialogue::{texte, J};
use std::io::{self, Read, Write};
use std::path::{Path, PathBuf};
use std::process::{Child, Command, Stdio};
use std::sync::atomic::{AtomicUsize, Ordering};
use std::thread::{self, JoinHandle};
use std::time::{Duration, Instant};

const DUREE: Duration = Duration::from_secs(10);
const TOURS: &str = "50000000";
/// En Mio.
const MEMOIRE: &str = "512";
/// Affichage gardé, en octets ; la suite est lue, puis oubliée.
const AFFICHAGE: usize = 16 * 1024;

/// Sépare ce que le programme affiche de l'explication demandée ensuite.
const FRONTIERE: &str = "\u{1}explication\u{1}";

/// Un dossier à part, effacé à la fin.
struct Dossier(PathBuf);

impl Dossier {
    fn nouveau() -> io::Result<Self> {
        static RANG: AtomicUsize = AtomicUsize::new(0);
        let rang = RANG.fetch_add(1, Ordering::Relaxed);
        let nom = format!("feron-agent-{}-{rang}", std::process::id());
        let chemin = std::env::temp_dir().join(nom);
        std::fs::create_dir(&chemin)?;
        Ok(Self(chemin))
    }
}

impl Drop for Dossier {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.0);
    }
}

pub(super) fn executer(code: &str, entree: &str, variable: Option<&str>) -> Reponse {
    let mut source = code.trim_end().to_string();
    source.push('\n');
    if let Some(variable) = variable {
        let nom = variable.trim();
        if nom.is_empty() || !nom.chars().all(|c| c.is_alphanumeric() || c == '_') {
            return Reponse::echec(format!("« {variable} » n'est pas le nom d'une variable"));
        }
        source.push_str(&format!(
            "afficher(\"\\u{{1}}explication\\u{{1}}\")\npourquoi {nom}\n"
        ));
    }
    match lancer(&source, entree) {
        Ok(fini) => fini.raconter(variable),
        Err(cause) => Reponse::echec(format!("impossible de lancer le programme : {cause}")),
    }
}

struct Fini {
    sortie: String,
    erreurs: String,
    code: Option<i32>,
    trop_long: bool,
}

fn lancer(source: &str, entree: &str) -> io::Result<Fini> {
    let dossier = Dossier::nouveau()?;
    let fichier = dossier.0.join("programme.fe");
    std::fs::write(&fichier, source)?;
    let mut enfant = Command::new(std::env::current_exe()?)
        .args(["--isolé", "--tours", TOURS, "--mémoire", MEMOIRE])
        .arg(&fichier)
        .current_dir(&dossier.0)
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()?;
    let sortie = ecouter(enfant.stdout.take());
    let erreurs = ecouter(enfant.stderr.take());
    if let Some(mut clavier) = enfant.stdin.take() {
        let entree = entree.to_string();
        // Un programme qui ne lit rien ne doit pas retenir le serveur.
        thread::spawn(move || clavier.write_all(entree.as_bytes()));
    }
    let (code, trop_long) = attendre(&mut enfant)?;
    let lire = |fil: JoinHandle<Vec<u8>>| {
        let octets = fil.join().unwrap_or_default();
        String::from_utf8_lossy(&octets).replace("\r\n", "\n")
    };
    Ok(Fini {
        sortie: lire(sortie),
        erreurs: sans_le_dossier(&lire(erreurs), &fichier),
        code,
        trop_long,
    })
}

/// Le message montre « programme.fe », pas un dossier qui n'existe déjà plus.
fn sans_le_dossier(erreurs: &str, fichier: &Path) -> String {
    erreurs
        .replace(&fichier.display().to_string(), "programme.fe")
        .trim_end()
        .into()
}

fn attendre(enfant: &mut Child) -> io::Result<(Option<i32>, bool)> {
    let debut = Instant::now();
    loop {
        if let Some(etat) = enfant.try_wait()? {
            return Ok((etat.code(), false));
        }
        if debut.elapsed() > DUREE {
            enfant.kill()?;
            enfant.wait()?;
            return Ok((None, true));
        }
        thread::sleep(Duration::from_millis(5));
    }
}

fn ecouter(flux: Option<impl Read + Send + 'static>) -> JoinHandle<Vec<u8>> {
    thread::spawn(move || {
        let mut garde = Vec::new();
        let mut morceau = [0; 8192];
        let Some(mut flux) = flux else {
            return garde;
        };
        while let Ok(n @ 1..) = flux.read(&mut morceau) {
            let place = AFFICHAGE.saturating_sub(garde.len());
            garde.extend_from_slice(&morceau[..n.min(place)]);
        }
        garde
    })
}

impl Fini {
    fn raconter(mut self, variable: Option<&str>) -> Reponse {
        if self.sortie.len() >= AFFICHAGE {
            self.sortie
                .push_str("\n… affichage coupé : il est trop long");
        }
        if self.trop_long {
            self.erreurs = format!(
                "le programme a été arrêté : il dure plus de {} secondes",
                DUREE.as_secs()
            );
        }
        let (affiche, explication) = match self.sortie.split_once(FRONTIERE) {
            Some((avant, apres)) => (avant, Some(apres.trim().to_string())),
            None => (self.sortie.as_str(), None),
        };
        let mut parties = Vec::new();
        if let (Some(nom), Some(explication)) = (variable, &explication) {
            if !explication.is_empty() {
                parties.push(format!("Pourquoi {nom} :\n{explication}"));
            }
        }
        if !affiche.trim().is_empty() {
            parties.push(format!("Affichage :\n{}", affiche.trim_end()));
        }
        if !self.erreurs.is_empty() {
            parties.push(format!("Erreur :\n{}", self.erreurs));
        }
        if parties.is_empty() {
            parties.push("Le programme s'est terminé sans rien afficher.".into());
        }
        let mut champs = vec![
            ("sortie", texte(affiche)),
            ("erreurs", texte(self.erreurs.as_str())),
            ("code", self.code.map_or(J::Nul, |c| J::Brut(c.to_string()))),
        ];
        if let Some(explication) = explication {
            champs.push(("explication", texte(explication)));
        }
        Reponse::nouvelle(parties.join("\n\n"), Some(objet(champs)))
    }
}
