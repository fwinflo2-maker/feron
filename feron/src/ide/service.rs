//! Les programmes que l'IDE lance : le serveur de langage, le débogueur, et
//! les commandes de Feron. Chacun écrit depuis son propre fil ; l'IDE relève
//! ce qui est arrivé sans jamais attendre.

use super::extensions::SANS_DOSSIER;
use feron::dialogue::{comprendre, ecrire_message, lire_message, J};
use feron::valeurs::Valeur;
use std::io::{self, BufReader, Read, Write};
use std::path::Path;
use std::process::{Child, ChildStdin, Command, Stdio};
use std::sync::mpsc::{channel, Receiver, Sender, TryRecvError};
use std::time::Duration;

fn preparer(feron: &Path, dossier: &Path) -> Command {
    let mut c = Command::new(feron);
    c.current_dir(dossier)
        .env("PYTHONUNBUFFERED", "1")
        .env("PYTHONUTF8", "1")
        .env("FERON_SORTIE_DIRECTE", "1")
        .stdin(Stdio::piped())
        .stdout(Stdio::piped());
    let script = feron
        .extension()
        .is_some_and(|e| e.eq_ignore_ascii_case("cmd") || e.eq_ignore_ascii_case("bat"));
    if script {
        c.env(SANS_DOSSIER.0, SANS_DOSSIER.1);
    }
    #[cfg(windows)]
    {
        use std::os::windows::process::CommandExt;
        // Sans fenêtre de console.
        c.creation_flags(0x0800_0000);
    }
    c
}

/// Un programme qui parle le protocole d'un éditeur.
pub struct Service {
    enfant: Option<Child>,
    entree: Option<ChildStdin>,
    messages: Receiver<String>,
    numero: usize,
    pub vivant: bool,
}

impl Service {
    pub fn lancer(feron: &Path, commande: &str, dossier: &Path) -> io::Result<Self> {
        let mut enfant = preparer(feron, dossier)
            .arg(commande)
            .stderr(Stdio::null())
            .spawn()?;
        let (envoi, messages) = channel();
        if let Some(sortie) = enfant.stdout.take() {
            std::thread::spawn(move || {
                let mut sortie = BufReader::new(sortie);
                while let Some(m) = lire_message(&mut sortie) {
                    if envoi.send(m).is_err() {
                        break;
                    }
                }
            });
        }
        Ok(Self {
            entree: enfant.stdin.take(),
            enfant: Some(enfant),
            messages,
            numero: 0,
            vivant: true,
        })
    }

    pub fn numero(&mut self) -> usize {
        self.numero += 1;
        self.numero
    }

    pub fn envoyer(&mut self, message: &J) {
        let Some(entree) = &mut self.entree else {
            return;
        };
        if ecrire_message(entree, &message.en_texte()).is_err() {
            self.entree = None;
        }
    }

    pub fn recevoir(&mut self) -> Vec<Valeur> {
        let mut lus = Vec::new();
        loop {
            match self.messages.try_recv() {
                Ok(m) => lus.extend(comprendre(&m)),
                Err(TryRecvError::Empty) => return lus,
                Err(TryRecvError::Disconnected) => {
                    self.vivant = false;
                    return lus;
                }
            }
        }
    }
}

impl Drop for Service {
    fn drop(&mut self) {
        // L'entrée fermée lui dit de finir ; il arrête alors son programme.
        self.entree = None;
        if let Some(mut enfant) = self.enfant.take() {
            std::thread::spawn(move || {
                for _ in 0..40 {
                    if !matches!(enfant.try_wait(), Ok(None)) {
                        return;
                    }
                    std::thread::sleep(Duration::from_millis(50));
                }
                let _ = enfant.kill();
                let _ = enfant.wait();
            });
        }
    }
}

/// Une commande de Feron, dont on montre ce qu'elle écrit.
pub struct Commande {
    enfant: Child,
    ecrits: Receiver<String>,
    /// Ses messages d'erreur, quand ils ne vont pas avec le reste.
    fautes: Option<Receiver<String>>,
}

impl Commande {
    pub fn lancer(feron: &Path, arguments: &[&str], dossier: &Path) -> io::Result<Self> {
        let mut enfant = preparer(feron, dossier)
            .args(arguments)
            .stderr(Stdio::piped())
            .spawn()?;
        drop(enfant.stdin.take());
        let (envoi, ecrits) = channel();
        if let Some(f) = enfant.stdout.take() {
            let envoi = envoi.clone();
            std::thread::spawn(move || recopier(f, &envoi));
        }
        if let Some(f) = enfant.stderr.take() {
            std::thread::spawn(move || recopier(f, &envoi));
        }
        Ok(Self {
            enfant,
            ecrits,
            fautes: None,
        })
    }

    /// Lance un programme qui lit une demande et y répond. Ses erreurs restent
    /// à part : mêlées à sa réponse, elles couperaient une ligne en deux.
    pub fn demander(
        programme: &Path,
        arguments: &[&str],
        dossier: &Path,
        demande: String,
    ) -> io::Result<Self> {
        let mut enfant = preparer(programme, dossier)
            .args(arguments)
            .stderr(Stdio::piped())
            .spawn()?;
        if let Some(mut f) = enfant.stdin.take() {
            // Dans un fil : un programme qui ne lit pas ne bloque pas l'IDE.
            std::thread::spawn(move || f.write_all(demande.as_bytes()));
        }
        let ((envoi, ecrits), (envoi_fautes, fautes)) = (channel(), channel());
        if let Some(f) = enfant.stdout.take() {
            std::thread::spawn(move || recopier(f, &envoi));
        }
        if let Some(f) = enfant.stderr.take() {
            std::thread::spawn(move || recopier(f, &envoi_fautes));
        }
        Ok(Self {
            enfant,
            ecrits,
            fautes: Some(fautes),
        })
    }

    /// Les messages d'erreur arrivés depuis la dernière fois.
    pub fn fautes(&self) -> String {
        self.fautes.iter().flat_map(|f| f.try_iter()).collect()
    }

    /// Ce qui est arrivé, et le code de fin quand tout est lu.
    pub fn recevoir(&mut self) -> (String, Option<i32>) {
        let mut lu = String::new();
        loop {
            match self.ecrits.try_recv() {
                Ok(t) => lu.push_str(&t),
                Err(TryRecvError::Empty) => return (lu, None),
                Err(TryRecvError::Disconnected) => {
                    let code = self.enfant.try_wait().ok().flatten();
                    return (lu, code.map(|c| c.code().unwrap_or(1)));
                }
            }
        }
    }

    /// Arrête le programme et ceux qu'il a lancés : un logiciel d'extension
    /// est parfois un script, dont l'arrêt seul laisserait finir le travail.
    /// Faux s'il était déjà fini.
    pub fn arreter(&mut self) -> bool {
        let vivant = matches!(self.enfant.try_wait(), Ok(None));
        #[cfg(windows)]
        if vivant {
            use std::os::windows::process::CommandExt;
            let _ = Command::new("taskkill")
                .args(["/T", "/F", "/PID", &self.enfant.id().to_string()])
                .stdin(Stdio::null())
                .stdout(Stdio::null())
                .stderr(Stdio::null())
                .creation_flags(0x0800_0000)
                .status();
        }
        let _ = self.enfant.kill();
        vivant
    }
}

impl Drop for Commande {
    fn drop(&mut self) {
        self.arreter();
        let _ = self.enfant.wait();
    }
}

/// Recopie un flux sans couper une lettre en deux.
fn recopier(mut flux: impl Read, envoi: &Sender<String>) {
    let mut place = [0; 8192];
    let mut attente: Vec<u8> = Vec::new();
    while let Ok(n) = flux.read(&mut place) {
        attente.extend_from_slice(&place[..n]);
        let entier = match std::str::from_utf8(&attente) {
            Err(e) if n > 0 && e.error_len().is_none() => e.valid_up_to(),
            _ => attente.len(),
        };
        let suite = attente.split_off(entier);
        let ecrit = String::from_utf8_lossy(&attente).into_owned();
        attente = suite;
        if n == 0 && ecrit.is_empty() || envoi.send(ecrit).is_err() || n == 0 {
            return;
        }
    }
}
