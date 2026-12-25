//! Les branches Git : les lister, en changer, en créer une.
//!
//! Rien n'est forcé. Si l'autre branche remplaçait un travail en cours, Git
//! refuse, et l'IDE dit quels fichiers garder d'abord.

use super::git::{git, Reponse};
use super::{Cote, Dialogue, Ide, Liste, Onglet, Saisie};
use ecran::Moteur;
use std::path::{Path, PathBuf};

#[derive(Clone, PartialEq, Debug)]
pub struct Branche {
    pub nom: String,
    /// Le dépôt distant qui la garde, si elle n'est pas encore ici.
    distante: Option<String>,
    pub ici: bool,
    /// Ouverte par une autre copie de travail : Git ne l'ouvre qu'une fois.
    ailleurs: bool,
    /// Jour de sa dernière version.
    date: String,
}

impl Branche {
    pub fn detail(&self) -> String {
        match &self.distante {
            _ if self.ici => "branche actuelle".into(),
            _ if self.ailleurs => "ouverte dans un autre dossier".into(),
            Some(d) => format!("sur {d}, {}", self.date),
            None => self.date.clone(),
        }
    }
}

const DEMANDE: &str = "--format=%(HEAD)%00%(refname)%00%(symref)%00%(committerdate:format:%d/%m/%Y)%00%(worktreepath)";

/// La branche actuelle d'abord, puis celles d'ici, puis celles qui sont
/// seulement sur un dépôt distant ; les plus récentes en tête.
fn lire_les_branches(ecrit: &str) -> Vec<Branche> {
    let mut toutes: Vec<Branche> = Vec::new();
    for l in ecrit.lines() {
        let morceaux: Vec<&str> = l.split('\0').collect();
        let [tete, nom, renvoi, date, lieu] = morceaux[..] else {
            continue;
        };
        let (distante, nom) = match nom.strip_prefix("refs/heads/") {
            Some(n) => (None, n),
            None => match (nom.strip_prefix("refs/remotes/")).and_then(|n| n.split_once('/')) {
                Some((d, n)) => (Some(d.to_string()), n),
                None => continue,
            },
        };
        // « origin/HEAD » renvoie à une autre branche. Un nom en « - » serait
        // pris pour une option.
        if !renvoi.is_empty() || nom.starts_with('-') {
            continue;
        }
        let ici = tete == "*";
        toutes.push(Branche {
            nom: nom.into(),
            distante,
            ici,
            ailleurs: !ici && !lieu.is_empty(),
            date: date.into(),
        });
    }
    let locales: Vec<String> = (toutes.iter())
        .filter(|b| b.distante.is_none())
        .map(|b| b.nom.clone())
        .collect();
    toutes.retain(|b| b.distante.is_none() || !locales.contains(&b.nom));
    toutes.sort_by_key(|b| (!b.ici, b.distante.is_some()));
    toutes
}

fn lister(dossier: &Path) -> Result<Vec<Branche>, String> {
    let demande = [
        "for-each-ref",
        "--sort=-committerdate",
        DEMANDE,
        "refs/heads",
        "refs/remotes",
    ];
    match git(dossier, &demande, None) {
        Ok(s) if s.bon => Ok(lire_les_branches(&String::from_utf8_lossy(&s.ecrit))),
        Ok(s) => Err(s.faute),
        Err(e) => Err(e.to_string()),
    }
}

/// Le nom d'une branche neuve : les espaces deviennent des tirets, et ce que
/// Git refuserait est dit en français.
pub fn nom_de_branche(texte: &str) -> Result<String, String> {
    let nom = texte.split_whitespace().collect::<Vec<_>>().join("-");
    if nom.is_empty() {
        return Err("écrivez un nom, comme calcul-de-la-tva".into());
    }
    if let Some(c) = nom
        .chars()
        .find(|c| "~^:?*[\\".contains(*c) || c.is_control())
    {
        return Err(format!("un nom de branche ne contient pas « {c} »"));
    }
    let morceau_refuse =
        |m: &str| m.is_empty() || m.starts_with('.') || m.ends_with('.') || m.ends_with(".lock");
    if nom.starts_with('-')
        || nom.contains("..")
        || nom.contains("@{")
        || nom == "@"
        || nom == "HEAD"
        || nom.split('/').any(morceau_refuse)
    {
        return Err(format!("Git n'accepte pas le nom « {nom} »"));
    }
    Ok(nom)
}

/// Un refus de Git, en français : une ligne qui le résume, puis quoi faire.
fn expliquer(faute: &str) -> String {
    let fichiers: Vec<String> = (faute.lines())
        .filter_map(|l| l.strip_prefix('\t'))
        .map(|f| format!("  {f}"))
        .collect();
    let fichiers = fichiers.join("\n");
    let dit = |mot: &str| faute.contains(mot);
    if dit("local changes to the following files would be overwritten") {
        return format!(
            "Branche inchangée : gardez d'abord vos changements\n\
             L'autre branche remplacerait ce que vous avez changé dans :\n{fichiers}\n\
             Gardez une version du projet, ou abandonnez ces changements, puis recommencez."
        );
    }
    if dit("untracked working tree files would be") {
        return format!(
            "Branche inchangée : des fichiers seraient remplacés\n\
             L'autre branche contient déjà des fichiers de ce nom :\n{fichiers}\n\
             Renommez-les, ou gardez une version du projet, puis recommencez."
        );
    }
    if dit("already exists") {
        return "Cette branche existe déjà : choisissez-la dans la liste".into();
    }
    if dit("already used by worktree") || dit("already checked out") {
        return "Cette branche est ouverte dans un autre dossier".into();
    }
    if dit("cannot switch branch while") || dit("resolve your current index first") {
        return "Finissez d'abord la fusion en cours, puis changez de branche".into();
    }
    format!("Git a refusé : {faute}")
}

impl Ide {
    /// Ouvre la liste des branches ; Git la remplit un instant plus tard.
    pub(super) fn choisir_une_branche(&mut self) {
        self.dialogue = Some(Dialogue::Choix {
            liste: Liste::Branches(Vec::new()),
            texte: String::new(),
            rang: 0,
        });
        let dossier = self.dossier.clone();
        self.demander_a_git(move || Reponse::Branches(lister(&dossier)));
    }

    pub(super) fn recevoir_les_branches(&mut self, lues: Result<Vec<Branche>, String>) {
        let Some(Dialogue::Choix {
            liste: Liste::Branches(toutes),
            ..
        }) = &mut self.dialogue
        else {
            return;
        };
        match lues {
            Ok(b) => *toutes = b,
            // Le panneau dit ce qui manque : Git, ou un dépôt.
            Err(_) => {
                self.dialogue = None;
                self.voir_cote(Cote::Git);
            }
        }
    }

    /// Va sur une branche, après avoir proposé d'enregistrer.
    pub(super) fn changer_de_branche(&mut self, b: Branche) {
        if b.ici {
            return self.dire(format!("Vous êtes déjà sur « {} »", b.nom));
        }
        if b.ailleurs {
            return self.dire(format!("« {} » est ouverte dans un autre dossier", b.nom));
        }
        // Ses changements se mêleraient à ceux de l'autre branche.
        if self.causerie.as_ref().is_some_and(|c| c.attend()) {
            return self.dire("Attendez que l'assistant ait fini, puis changez de branche");
        }
        match self.onglets.iter().any(Onglet::modifie) {
            true => self.dialogue = Some(Dialogue::ChangerDeBranche(b)),
            false => self.aller_sur(&b),
        }
    }

    pub(super) fn aller_sur(&mut self, b: &Branche) {
        let dit = format!("Vous êtes sur la branche « {} »", b.nom);
        match &b.distante {
            Some(d) => self.basculer(&["switch", "--track", &format!("{d}/{}", b.nom)], dit),
            None => self.basculer(&["switch", "--no-guess", &b.nom], dit),
        }
    }

    /// Crée une branche à partir d'ici. Aucun fichier ne change, pas même un
    /// onglet qui n'est pas enregistré.
    pub(super) fn nouvelle_branche(&mut self, texte: &str) -> Result<(), String> {
        let nom = nom_de_branche(texte)?;
        let dit = format!("Vous êtes sur la nouvelle branche « {nom} »");
        self.basculer(&["switch", "-c", &nom], dit);
        Ok(())
    }

    pub(super) fn demander_une_branche(&mut self, texte: String, erreur: String) {
        self.dialogue = Some(Dialogue::Saisie {
            quoi: Saisie::Branche,
            texte,
            erreur,
        });
    }

    fn basculer(&mut self, a: &[&str], dit: String) {
        if std::mem::replace(&mut self.branche_en_cours, true) {
            return self.dire("Git change déjà de branche");
        }
        let a: Vec<String> = a.iter().map(|m| m.to_string()).collect();
        // Depuis la racine : le dossier ouvert peut manquer dans l'autre branche.
        let racine = self.racine().unwrap_or_else(|| self.dossier.clone());
        let ouverts: Vec<PathBuf> = (self.onglets.iter())
            .map(|o| o.chemin.clone())
            .filter(|c| c.exists())
            .collect();
        self.demander_a_git(move || {
            let mots: Vec<&str> = a.iter().map(String::as_str).collect();
            let fait = match git(&racine, &mots, None) {
                Ok(s) if s.bon => Ok(dit),
                Ok(s) => Err(expliquer(&s.faute)),
                Err(e) => Err(e.to_string()),
            };
            Reponse::Branche(fait, ouverts)
        });
    }

    /// Les fichiers ne sont plus les mêmes : ceux qui sont ouverts se relisent,
    /// ceux que l'autre branche n'a pas se ferment.
    pub(super) fn arriver_sur_une_branche(
        &mut self,
        m: &mut Moteur,
        fait: Result<String, String>,
        ouverts: &[PathBuf],
    ) {
        self.branche_en_cours = false;
        let dit = match fait {
            Ok(dit) => dit,
            Err(e) => return self.montrer_un_refus(&e),
        };
        self.difference = None;
        self.regarder_le_disque(m);
        for i in (0..self.onglets.len()).rev() {
            let o = &self.onglets[i];
            if ouverts.contains(&o.chemin) && !o.chemin.exists() && !o.modifie() {
                self.fermer(m, i);
            }
        }
        match self.racine() {
            Some(r) if !self.dossier.is_dir() => self.changer_dossier(r),
            _ => drop(self.relire_le_dossier()),
        }
        // Une question posée avant le changement ne vaut plus.
        self.git_regarde = false;
        self.regarder_git();
        self.dire(dit);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn les_branches_se_lisent() {
        let b = lire_les_branches(
            " \0refs/heads/essai\0\x0002/01/2026\0D:/autre\n\
             \x20\0refs/remotes/origin/HEAD\0refs/remotes/origin/main\x0001/01/2026\0\n\
             \x20\0refs/remotes/origin/main\0\x0001/01/2026\0\n\
             \x20\0refs/remotes/origin/équipe/tva\0\x0001/01/2026\0\n\
             \x20\0refs/heads/-f\0\x0001/01/2026\0\n\
             *\0refs/heads/main\0\x0001/01/2026\0D:/ici\n",
        );
        let lus: Vec<_> = b.iter().map(|b| (b.nom.as_str(), b.detail())).collect();
        assert_eq!(
            lus,
            [
                ("main", "branche actuelle".to_string()),
                ("essai", "ouverte dans un autre dossier".into()),
                ("équipe/tva", "sur origin, 01/01/2026".into()),
            ]
        );
    }

    #[test]
    fn un_nom_de_branche_se_corrige_ou_se_refuse() {
        assert_eq!(nom_de_branche("  calcul  TVA "), Ok("calcul-TVA".into()));
        assert_eq!(nom_de_branche("équipe/été"), Ok("équipe/été".into()));
        for refuse in [
            "", " ", "-f", "a..b", "a:b", "a?", "/a", "a/", "a//b", ".a", "a.lock", "HEAD", "@",
            "x@{1}", "fin.",
        ] {
            assert!(nom_de_branche(refuse).is_err(), "{refuse}");
        }
    }

    #[test]
    fn un_refus_nomme_les_fichiers() {
        let e = expliquer(
            "error: Your local changes to the following files would be overwritten by checkout:\n\ta.fe\n\tété.fe\nPlease commit",
        );
        assert!(e.contains("\n  a.fe\n  été.fe\n"), "{e}");
        assert!(expliquer("fatal: autre").ends_with("fatal: autre"));
    }
}
