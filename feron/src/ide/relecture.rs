//! Relire ce que l'assistant a changé : l'IDE retient les fichiers d'avant sa
//! réponse, montre chaque différence, et sait revenir en arrière. Peu importe
//! comment il les a changés, par ses outils ou par une commande.

use super::differences::{comparer, Sorte};
use super::git::Difference;
use super::{est_un_programme, fichiers, Ide};
use ecran::windows;
use std::collections::BTreeMap;
use std::path::{Path, PathBuf};
use std::time::SystemTime;

const FICHIERS_MAX: usize = 3000;
const POIDS_MAX: u64 = 24 << 20;

struct Garde {
    contenu: Vec<u8>,
    date: Option<SystemTime>,
}

/// Le projet, juste avant que l'assistant commence.
pub struct Depart {
    fichiers: BTreeMap<PathBuf, Garde>,
}

/// Un fichier que l'assistant a changé.
#[derive(Clone, PartialEq, Debug)]
pub struct Retouche {
    pub chemin: PathBuf,
    /// Rien si le fichier n'existait pas, ou n'existe plus.
    avant: Option<Vec<u8>>,
    apres: Option<Vec<u8>>,
    pub ajoutees: usize,
    pub retirees: usize,
}

impl Depart {
    /// Retient le projet. Rien s'il est trop grand pour l'être en entier : une
    /// relecture incomplète laisserait croire que rien d'autre n'a changé.
    pub fn retenir(dossier: &Path) -> Option<Self> {
        let tous = fichiers::tous(dossier, FICHIERS_MAX + 1);
        let mut reste = POIDS_MAX;
        if tous.len() > FICHIERS_MAX {
            return None;
        }
        let mut fichiers = BTreeMap::new();
        for chemin in tous {
            let Ok(fiche) = std::fs::metadata(&chemin) else {
                continue;
            };
            reste = reste.checked_sub(fiche.len())?;
            let Ok(contenu) = std::fs::read(&chemin) else {
                continue;
            };
            let date = fiche.modified().ok();
            fichiers.insert(chemin, Garde { contenu, date });
        }
        Some(Self { fichiers })
    }

    /// Ce qui a changé depuis.
    pub fn comparer(self, dossier: &Path) -> Vec<Retouche> {
        let mut avant = self.fichiers;
        let mut retouches = Vec::new();
        for chemin in fichiers::tous(dossier, FICHIERS_MAX * 2) {
            let garde = avant.remove(&chemin);
            if garde.as_ref().is_some_and(|g| {
                let fiche = std::fs::metadata(&chemin).ok();
                fiche.is_some_and(|f| {
                    f.len() == g.contenu.len() as u64
                        && g.date.is_some()
                        && f.modified().ok() == g.date
                })
            }) {
                continue;
            }
            let Ok(apres) = std::fs::read(&chemin) else {
                continue;
            };
            let garde = garde.map(|g| g.contenu);
            if garde.as_ref() != Some(&apres) {
                retouches.push(Retouche::nouvelle(chemin, garde, Some(apres)));
            }
        }
        // Ce qui reste n'a pas été retrouvé.
        for (chemin, g) in avant {
            if !chemin.exists() {
                retouches.push(Retouche::nouvelle(chemin, Some(g.contenu), None));
            }
        }
        retouches.sort_by(|a, b| a.chemin.cmp(&b.chemin));
        retouches
    }
}

fn texte(o: &Option<Vec<u8>>) -> Option<String> {
    let t = std::str::from_utf8(o.as_deref().unwrap_or_default()).ok()?;
    (!t.contains('\0')).then(|| t.replace("\r\n", "\n"))
}

impl Retouche {
    fn nouvelle(chemin: PathBuf, avant: Option<Vec<u8>>, apres: Option<Vec<u8>>) -> Self {
        let (a, b) = (texte(&avant), texte(&apres));
        let (mut ajoutees, mut retirees) = (0, 0);
        if let (Some(a), Some(b)) = (a, b) {
            for (sorte, _) in comparer(&a, &b) {
                match sorte {
                    Sorte::Ajoutee => ajoutees += 1,
                    Sorte::Retiree => retirees += 1,
                    Sorte::Pareille => {}
                }
            }
        }
        Self {
            chemin,
            avant,
            apres,
            ajoutees,
            retirees,
        }
    }

    pub fn mot(&self) -> &'static str {
        match (&self.avant, &self.apres) {
            (None, _) => "nouveau",
            (_, None) => "supprimé",
            _ => "modifié",
        }
    }

    /// Remet le fichier d'avant. Refuse s'il a encore changé depuis : ce
    /// travail-là n'est plus celui de l'assistant.
    fn annuler(&self) -> Result<(), String> {
        let nom = self.chemin.display();
        if std::fs::read(&self.chemin).ok() != self.apres {
            return Err(format!(
                "« {nom} » a encore changé depuis : il n'est pas remis comme avant"
            ));
        }
        match &self.avant {
            None => windows::corbeille(&self.chemin),
            Some(o) => {
                if let Some(d) = self.chemin.parent() {
                    let _ = std::fs::create_dir_all(d);
                }
                std::fs::write(&self.chemin, o).map_err(|e| format!("« {nom} » : {e}"))
            }
        }
    }
}

impl Ide {
    pub(super) fn relire_une_retouche(&mut self, i: usize) {
        let Some(r) = self.causerie.as_ref().and_then(|c| c.retouches.get(i)) else {
            return;
        };
        let nom = r.chemin.strip_prefix(&self.dossier).unwrap_or(&r.chemin);
        let (Some(avant), Some(apres)) = (texte(&r.avant), texte(&r.apres)) else {
            return self.dire(format!("« {} » n'est pas du texte", nom.display()));
        };
        let titre = format!("{} : changé par l'assistant", nom.display());
        let mut d = Difference::entre(titre, &avant, &apres);
        d.feron = est_un_programme(&r.chemin);
        self.difference = Some(d);
    }

    /// Garde ce que l'assistant a fait, ou revient en arrière ; un fichier, ou
    /// tous.
    pub(super) fn juger(&mut self, rang: Option<usize>, garder: bool) {
        let Some(c) = self.causerie.as_mut().filter(|c| !c.attend()) else {
            return;
        };
        let jugees: Vec<Retouche> = match rang {
            None => std::mem::take(&mut c.retouches),
            Some(i) if i < c.retouches.len() => vec![c.retouches.remove(i)],
            Some(_) => return,
        };
        self.difference = None;
        if garder {
            return;
        }
        let mut refus = Vec::new();
        for r in jugees {
            // Un onglet non enregistré garde ce que l'on y a écrit.
            if let Err(e) = r.annuler() {
                refus.push(e);
                if let Some(c) = &mut self.causerie {
                    c.retouches.push(r);
                }
            }
        }
        match refus.first() {
            Some(e) => self.dire(e.clone()),
            None => self.dire("Les fichiers sont revenus comme avant"),
        }
        self.relire_le_dossier();
        self.regarder_git();
    }
}
