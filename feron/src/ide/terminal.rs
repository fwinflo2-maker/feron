//! Les terminaux du panneau du bas : de vraies consoles de Windows, où `feron`
//! est toujours trouvé.

use super::{Apres, Bas, Ide};
use ecran::console::Console;
use ecran::editeur::Couleurs;
use ecran::terminal::Terminal;
use ecran::Moteur;
use std::ffi::{OsStr, OsString};
use std::io;
use std::path::{Path, PathBuf};
use std::rc::Rc;

pub struct Fenetre {
    /// Nom de son document dans le moteur.
    pub cle: String,
    pub nom: String,
    console: Console,
    pub ecran: Terminal,
    pub texte: String,
    pub couleurs: Rc<Couleurs>,
}

/// L'interpréteur de commandes de Windows, et ce qui le lance.
fn interprete() -> (String, OsString) {
    let racine = std::env::var_os("SystemRoot").unwrap_or_else(|| r"C:\Windows".into());
    let powershell = PathBuf::from(racine).join(r"System32\WindowsPowerShell\v1.0\powershell.exe");
    let mut commande = OsString::from("\"");
    if powershell.is_file() {
        commande.push(powershell);
        commande.push("\" -NoLogo");
        return ("PowerShell".into(), commande);
    }
    commande.push(std::env::var_os("ComSpec").unwrap_or_else(|| "cmd.exe".into()));
    commande.push("\"");
    ("Invite de commandes".into(), commande)
}

impl Fenetre {
    fn ouvrir(
        feron: &Path,
        dossier: &Path,
        numero: usize,
        cases: (usize, usize),
    ) -> io::Result<Self> {
        let (nom, commande) = interprete();
        let mut chemins: Vec<PathBuf> = feron.parent().map(Path::to_path_buf).into_iter().collect();
        if let Some(p) = std::env::var_os("PATH") {
            chemins.extend(std::env::split_paths(&p));
        }
        let chemins = std::env::join_paths(chemins)
            .or_else(|_| std::env::var_os("PATH").ok_or(()))
            .unwrap_or_default();
        let plus: [(&str, &OsStr); 1] = [("PATH", &chemins)];
        Ok(Self {
            cle: format!("terminal-{numero}"),
            nom: format!("{nom} {numero}"),
            console: Console::lancer(&commande, dossier, &plus, cases)?,
            ecran: Terminal::nouveau(cases.0, cases.1),
            texte: String::new(),
            couleurs: Rc::default(),
        })
    }

    /// Ce qui a été tapé ou collé. Un texte collé n'a jamais d'ordre caché : le
    /// moteur a retiré ses signes de commande.
    pub fn taper(&self, texte: &str) {
        let touche = texte.starts_with('\x1b') || texte.chars().count() < 2;
        let propre = texte.replace('\n', "\r");
        let envoi = match !touche && self.ecran.colle_encadre {
            true => format!("\x1b[200~{propre}\x1b[201~"),
            false => propre,
        };
        self.console.taper(envoi.as_bytes());
    }

    /// Vrai si quelque chose de neuf est à montrer.
    fn relever(&mut self) -> bool {
        let ecrit = self.console.recevoir();
        if ecrit.is_empty() {
            return false;
        }
        self.ecran.ecrire(&ecrit);
        let reponse = self.ecran.reponse();
        if !reponse.is_empty() {
            self.console.taper(reponse.as_bytes());
        }
        self.remontrer();
        true
    }

    fn remontrer(&mut self) {
        let (texte, couleurs) = self.ecran.montrer();
        (self.texte, self.couleurs) = (texte, Rc::new(couleurs));
    }
}

impl Ide {
    pub fn terminal_montre(&self) -> Option<&Fenetre> {
        self.terminaux
            .get(self.terminal)
            .filter(|_| self.bas == Some(Bas::Terminal))
    }

    /// Montre le terminal, et l'ouvre s'il n'y en a pas encore.
    pub(super) fn voir_le_terminal(&mut self, m: &Moteur) {
        if self.terminaux.is_empty() {
            return self.nouveau_terminal(m);
        }
        self.bas = Some(Bas::Terminal);
        self.viser_le_terminal();
    }

    pub(super) fn viser_le_terminal(&mut self) {
        if let Some(t) = self.terminaux.get(self.terminal) {
            self.apres.push(Apres::Viser(t.cle.clone()));
            self.apres.push(Apres::FinDe(t.cle.clone()));
        }
    }

    pub(super) fn nouveau_terminal(&mut self, m: &Moteur) {
        self.numero_de_terminal += 1;
        let ici = self.terminal_montre().and_then(|t| m.cases_de(&t.cle));
        let cases = ici.unwrap_or((100, 12));
        match Fenetre::ouvrir(&self.feron, &self.dossier, self.numero_de_terminal, cases) {
            Ok(t) => {
                self.terminaux.push(t);
                self.terminal = self.terminaux.len() - 1;
                self.bas = Some(Bas::Terminal);
                self.viser_le_terminal();
            }
            Err(e) => self.dire(format!("Impossible d'ouvrir un terminal : {e}")),
        }
    }

    pub(super) fn fermer_le_terminal(&mut self, i: usize) {
        if i >= self.terminaux.len() {
            return;
        }
        self.terminaux.remove(i);
        if self.terminal >= i {
            self.terminal = self.terminal.saturating_sub(1);
        }
        if self.terminaux.is_empty() {
            if self.bas == Some(Bas::Terminal) {
                self.bas = None;
                self.revenir_au_code();
            }
        } else if self.bas == Some(Bas::Terminal) {
            self.viser_le_terminal();
        }
    }

    /// Relève tous les terminaux, même cachés. Vrai s'il faut redécrire.
    pub(super) fn vivre_avec_les_terminaux(&mut self, m: &Moteur) -> bool {
        let mut change = false;
        let mut finis = Vec::new();
        let montre = self.terminal_montre().map(|t| t.cle.clone());
        for (i, t) in self.terminaux.iter_mut().enumerate() {
            let ici = montre.as_ref() == Some(&t.cle);
            if let Some(cases) = m.cases_de(&t.cle).filter(|c| ici && *c != t.ecran.taille()) {
                t.console.redimensionner(cases.0, cases.1);
                t.ecran.redimensionner(cases.0, cases.1);
                t.remontrer();
                change = true;
            }
            // Demandé avant de lire : ce qui précède la fin n'est pas perdu.
            let code = t.console.fini();
            // Qui relit plus haut n'est pas ramené en bas.
            let suivre = m.voit_la_fin(&t.cle);
            if t.relever() {
                change |= ici;
                if suivre && ici {
                    self.apres.push(Apres::FinDe(t.cle.clone()));
                }
            } else if let Some(code) = code {
                finis.push((i, code));
            }
        }
        for (i, code) in finis.into_iter().rev() {
            change = true;
            if code != 0 {
                self.dire(format!("Le terminal s'est fermé avec le code {code}"));
            }
            self.fermer_le_terminal(i);
        }
        change
    }
}
