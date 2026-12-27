//! Les versions du projet, par le programme `git` : fichiers changés,
//! différences, et enregistrement d'une version.
//!
//! Rien n'est demandé à Git depuis la fenêtre : chaque question a son fil.

use super::branches::Branche;
use super::differences::{comparer, Sorte};
use super::{nom_de, Cote, Dialogue, Ide};
use ecran::{windows, Moteur};
use std::collections::HashMap;
use std::io::Write;
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::sync::mpsc::{channel, Receiver, TryRecvError};

#[derive(Clone, PartialEq, Debug)]
pub struct Change {
    /// Depuis la racine du dépôt, avec des « / ».
    pub chemin: String,
    /// La lettre de Git : M, A, D, R, U, ou « ? » pour un fichier neuf.
    pub sorte: char,
    /// Ira dans la prochaine version.
    pub prepare: bool,
}

impl Change {
    pub fn mot(&self) -> &'static str {
        match self.sorte {
            'A' | '?' => "nouveau",
            'D' => "supprimé",
            'R' | 'C' => "renommé",
            'U' => "en conflit",
            _ => "modifié",
        }
    }
}

#[derive(Clone, PartialEq, Debug, Default)]
pub struct Etat {
    pub racine: PathBuf,
    pub changes: Vec<Change>,
    /// Versions à envoyer, et à recevoir ; rien sans dépôt distant suivi.
    pub ecart: Option<(usize, usize)>,
    /// Où est le dossier ouvert dans le dépôt : « site/ », ou rien.
    pub prefixe: String,
    /// La lettre de chaque fichier changé, et des dossiers qui en contiennent.
    pub signes: HashMap<String, char>,
}

impl Etat {
    fn signer(&mut self) {
        // Un conflit se voit avant un changement, et un changement avant un ajout.
        let force = |s: char| match s {
            'U' => 2,
            'A' | '?' => 0,
            _ => 1,
        };
        for c in &self.changes {
            let dossiers = c.chemin.match_indices('/').map(|(i, _)| &c.chemin[..i]);
            for nom in dossiers.chain([c.chemin.as_str()]) {
                let signe = self.signes.entry(nom.into()).or_insert(c.sorte);
                if force(c.sorte) > force(*signe) {
                    *signe = c.sorte;
                }
            }
        }
    }
}

/// Ce que Git a répondu à la dernière question.
#[derive(Clone, PartialEq, Debug)]
pub enum Depot {
    /// Pas encore de réponse.
    Inconnu,
    /// Le programme `git` n'est pas installé.
    SansGit,
    /// Ce dossier n'a pas de versions, ou Git refuse de le lire.
    Aucun(String),
    Pret(Etat),
}

/// Deux états d'un fichier, à lire ensemble.
#[derive(Clone, PartialEq, Debug)]
pub struct Difference {
    pub titre: String,
    pub texte: String,
    /// Lignes ajoutées (vrai) ou retirées.
    pub lignes: Vec<(usize, bool)>,
    pub feron: bool,
}

impl Difference {
    pub fn entre(titre: String, avant: &str, apres: &str) -> Self {
        let mut texte = String::new();
        let mut lignes = Vec::new();
        for (i, (sorte, l)) in comparer(avant, apres).into_iter().enumerate() {
            if i > 0 {
                texte.push('\n');
            }
            texte.push_str(l);
            if sorte != Sorte::Pareille {
                lignes.push((i, sorte == Sorte::Ajoutee));
            }
        }
        Self {
            titre,
            texte,
            lignes,
            feron: false,
        }
    }
}

pub enum Reponse {
    Etat(Depot),
    Fait(Result<String, String>),
    Difference(Result<Difference, String>),
    /// Un fichier ouvert, tel que la dernière version le garde.
    Base(PathBuf, Option<String>),
    Branches(Result<Vec<Branche>, String>),
    /// Un changement de branche, et les fichiers qui étaient ouverts.
    Branche(Result<String, String>, Vec<PathBuf>),
}

pub(super) fn git(
    dossier: &Path,
    arguments: &[&str],
    entree: Option<&str>,
) -> std::io::Result<Sortie> {
    let mut c = Command::new("git");
    c.current_dir(dossier)
        // Un projet venu d'ailleurs ne lance pas ses propres programmes parce
        // qu'on regarde ses changements.
        .args(["-c", "core.fsmonitor=false", "-c", "core.quotepath=false"])
        .args(arguments)
        .env("GIT_OPTIONAL_LOCKS", "0")
        .env("GIT_TERMINAL_PROMPT", "0")
        // L'IDE reconnaît certains refus : ils viennent toujours en anglais.
        .env("LC_ALL", "C.UTF-8")
        .env("LANGUAGE", "en")
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped());
    #[cfg(windows)]
    {
        use std::os::windows::process::CommandExt;
        c.creation_flags(0x0800_0000);
    }
    let mut enfant = c.spawn()?;
    if let Some(mut f) = enfant.stdin.take() {
        let _ = f.write_all(entree.unwrap_or_default().as_bytes());
    }
    let s = enfant.wait_with_output()?;
    Ok(Sortie {
        bon: s.status.success(),
        ecrit: s.stdout,
        faute: String::from_utf8_lossy(&s.stderr).trim().to_string(),
    })
}

pub(super) struct Sortie {
    pub bon: bool,
    pub ecrit: Vec<u8>,
    pub faute: String,
}

/// Lit la réponse de `git status --porcelain=v1 -z -b`.
fn lire_l_etat(ecrit: &str) -> Etat {
    let mut etat = Etat::default();
    let mut morceaux = ecrit.split('\0');
    while let Some(m) = morceaux.next() {
        if let Some(tete) = m.strip_prefix("## ") {
            let Some((_, suite)) = tete.split_once("...") else {
                continue;
            };
            let nombre = |mot: &str| {
                let apres = suite.split_once(mot)?.1;
                let fin = apres.find(|c: char| !c.is_ascii_digit());
                apres[..fin.unwrap_or(apres.len())].parse().ok()
            };
            if !suite.ends_with("[gone]") {
                etat.ecart = Some((
                    nombre("ahead ").unwrap_or(0),
                    nombre("behind ").unwrap_or(0),
                ));
            }
            continue;
        }
        let mut lettres = m.chars();
        let (Some(x), Some(y)) = (lettres.next(), lettres.next()) else {
            continue;
        };
        let chemin = m.get(3..).unwrap_or_default().to_string();
        if matches!(x, 'R' | 'C') {
            // L'ancien nom suit.
            morceaux.next();
        }
        let conflit = x == 'U' || y == 'U' || (x, y) == ('A', 'A') || (x, y) == ('D', 'D');
        let mut noter = |sorte, prepare| {
            etat.changes.push(Change {
                chemin: chemin.clone(),
                sorte,
                prepare,
            });
        };
        match (x, y) {
            _ if conflit => noter('U', false),
            ('?', _) => noter('?', false),
            ('!', _) => {}
            _ => {
                if x != ' ' {
                    noter(x, true);
                }
                if y != ' ' {
                    noter(y, false);
                }
            }
        }
    }
    etat
}

fn regarder(dossier: &Path) -> Depot {
    let demande = ["rev-parse", "--show-toplevel", "--show-prefix"];
    let lieu = match git(dossier, &demande, None) {
        Err(_) => return Depot::SansGit,
        Ok(s) if !s.bon => return Depot::Aucun(s.faute),
        Ok(s) => String::from_utf8_lossy(&s.ecrit).into_owned(),
    };
    let mut lieu = lieu.lines();
    let racine = PathBuf::from(lieu.next().unwrap_or_default());
    let prefixe = lieu.next().unwrap_or_default().to_string();
    let demande = [
        "status",
        "--porcelain=v1",
        "-z",
        "-b",
        "--untracked-files=all",
    ];
    match git(&racine, &demande, None) {
        Ok(s) if s.bon => {
            let mut etat = Etat {
                racine,
                prefixe,
                ..lire_l_etat(&String::from_utf8_lossy(&s.ecrit))
            };
            etat.signer();
            Depot::Pret(etat)
        }
        Ok(s) => Depot::Aucun(s.faute),
        Err(_) => Depot::SansGit,
    }
}

/// Un fichier dans une version (« HEAD »), ou tel qu'il est préparé (rien).
fn garde(racine: &Path, version: &str, chemin: &str) -> Option<Vec<u8>> {
    let quoi = format!("{version}:{chemin}");
    let s = git(racine, &["show", "--no-textconv", &quoi], None).ok()?;
    s.bon.then_some(s.ecrit)
}

fn differer(racine: &Path, c: &Change) -> Result<Difference, String> {
    let disque = || std::fs::read(racine.join(&c.chemin)).unwrap_or_default();
    let (avant, apres) = match c.prepare {
        true => (
            garde(racine, "HEAD", &c.chemin).unwrap_or_default(),
            garde(racine, "", &c.chemin).unwrap_or_default(),
        ),
        false => (garde(racine, "", &c.chemin).unwrap_or_default(), disque()),
    };
    let lire = |o: Vec<u8>| {
        let texte = String::from_utf8(o).ok().filter(|t| !t.contains('\0'));
        texte.ok_or_else(|| format!("« {} » n'est pas du texte", c.chemin))
    };
    let suite = match c.prepare {
        true => "préparé pour la prochaine version",
        false => "changements pas encore préparés",
    };
    let titre = format!("{} : {suite}", c.chemin);
    let mut d = Difference::entre(titre, &lire(avant)?, &lire(apres)?);
    d.feron = feron::monde::est_un_programme(Path::new(&c.chemin));
    Ok(d)
}

impl Ide {
    pub(super) fn demander_a_git(&mut self, faire: impl FnOnce() -> Reponse + Send + 'static) {
        let (envoi, reponse) = channel();
        std::thread::spawn(move || {
            // Sans personne pour la lire, la réponse se perd.
            let _ = envoi.send(faire());
        });
        self.questions.push(reponse);
    }

    pub(super) fn regarder_git(&mut self) {
        if self.git_regarde || !self.ouvert {
            return;
        }
        self.git_regarde = true;
        let dossier = self.dossier.clone();
        self.demander_a_git(move || Reponse::Etat(regarder(&dossier)));
    }

    pub(super) fn racine(&self) -> Option<PathBuf> {
        match &self.depot {
            Depot::Pret(e) => Some(e.racine.clone()),
            _ => None,
        }
    }

    /// Fait faire à Git une suite d'actions ; la première qui échoue arrête.
    fn faire_par_git(
        &mut self,
        dossier: PathBuf,
        actions: Vec<Vec<String>>,
        entree: Option<String>,
        dit: String,
    ) {
        self.demander_a_git(move || {
            for a in actions {
                let mots: Vec<&str> = a.iter().map(String::as_str).collect();
                match git(&dossier, &mots, entree.as_deref()) {
                    Ok(s) if s.bon => {}
                    Ok(s) if s.faute.is_empty() => {
                        return Reponse::Fait(Err(String::from_utf8_lossy(&s.ecrit).into()))
                    }
                    Ok(s) => return Reponse::Fait(Err(s.faute)),
                    Err(e) => return Reponse::Fait(Err(e.to_string())),
                }
            }
            Reponse::Fait(Ok(dit))
        });
    }

    /// Prépare des changements pour la prochaine version, ou les en retire.
    pub(super) fn preparer(&mut self, chemins: Vec<String>, oui: bool) {
        let Some(racine) = self.racine() else { return };
        // Une liste vide voudrait dire « tout » : Git ne doit pas la deviner.
        if chemins.is_empty() {
            return;
        }
        let mut a: Vec<String> = match oui {
            true => vec!["add".into(), "-A".into(), "--".into()],
            false => vec!["reset".into(), "-q".into(), "--".into()],
        };
        // Un nom avec « * » reste un nom.
        a.extend(chemins.iter().map(|c| format!(":(literal){c}")));
        self.faire_par_git(racine, vec![a], None, String::new());
    }

    pub(super) fn creer_un_depot(&mut self) {
        let actions = vec![vec!["init".to_string()]];
        let dit = "Le projet garde maintenant ses versions".into();
        self.faire_par_git(self.dossier.clone(), actions, None, dit);
    }

    /// Garde une version : ce qui est préparé, ou tout si rien ne l'est.
    pub(super) fn garder_une_version(&mut self) {
        let Depot::Pret(e) = &self.depot else { return };
        let message = self.message_de_version.trim().to_string();
        if e.changes.is_empty() {
            return self.dire("Rien n'a changé depuis la dernière version");
        }
        if e.changes.iter().any(|c| c.sorte == 'U') {
            return self.dire("Réglez d'abord les fichiers en conflit, puis préparez-les");
        }
        if message.is_empty() {
            return self.dire("Dites d'abord en une ligne ce qui a changé");
        }
        let (racine, tout) = (e.racine.clone(), !e.changes.iter().any(|c| c.prepare));
        if !self.enregistrer_tout() {
            return;
        }
        let mut actions: Vec<Vec<String>> = Vec::new();
        if tout {
            actions.push(vec!["add".into(), "-A".into()]);
        }
        actions.push(vec!["commit".into(), "-F".into(), "-".into()]);
        let dit = format!("Version gardée : {}", message.lines().next().unwrap_or(""));
        self.version_en_cours = true;
        self.faire_par_git(racine, actions, Some(message), dit);
    }

    pub(super) fn voir_la_difference(&mut self, c: Change) {
        let Some(racine) = self.racine() else { return };
        self.demander_a_git(move || Reponse::Difference(differer(&racine, &c)));
    }

    /// Rend un fichier à son dernier état connu de Git. Ce qu'il contenait va
    /// d'abord à la corbeille : le geste se rattrape.
    pub(super) fn abandonner(&mut self, m: &mut Moteur, c: &Change) {
        let Some(racine) = self.racine() else { return };
        let fichier = racine.join(&c.chemin);
        if fichier.exists() {
            if let Err(e) = windows::corbeille(&fichier) {
                return self.dire(e);
            }
        }
        if c.sorte == '?' {
            if let Some(i) = self.position(&fichier) {
                self.fermer(m, i);
            }
            self.relire_le_dossier();
            return self.regarder_git();
        }
        let chemin = format!(":(literal){}", c.chemin);
        let actions = vec![vec!["restore".into(), "--".into(), chemin]];
        let dit = format!("« {} » est revenu en arrière", nom_de(&fichier));
        self.faire_par_git(racine, actions, None, dit);
    }

    pub(super) fn demander_a_abandonner(&mut self, c: Change) {
        self.dialogue = Some(Dialogue::Abandonner(c));
    }

    /// Demande ce que la dernière version garde d'un fichier ouvert.
    fn chercher_la_base(&mut self, chemin: PathBuf) {
        let Some(racine) = self.racine() else { return };
        self.demander_a_git(move || {
            // Git donne ses chemins avec des « / », et parfois une autre casse.
            let dossier = chemin.parent().unwrap_or(&racine);
            let nom = format!("./{}", nom_de(&chemin));
            let base = garde(dossier, "", &nom).and_then(|o| String::from_utf8(o).ok());
            Reponse::Base(chemin, base.map(|b| b.replace("\r\n", "\n")))
        });
    }

    pub(super) fn vivre_avec_git(&mut self, m: &mut Moteur) -> bool {
        let mut change = false;
        let mut i = 0;
        while i < self.questions.len() {
            let reponse = match self.questions[i].try_recv() {
                Err(TryRecvError::Empty) => {
                    i += 1;
                    continue;
                }
                Err(TryRecvError::Disconnected) => None,
                Ok(r) => Some(r),
            };
            drop::<Receiver<Reponse>>(self.questions.remove(i));
            match reponse {
                None => (self.git_regarde, self.branche_en_cours) = (false, false),
                Some(Reponse::Branches(b)) => {
                    change = true;
                    self.recevoir_les_branches(b);
                }
                Some(Reponse::Branche(fait, ouverts)) => {
                    change = true;
                    self.arriver_sur_une_branche(m, fait, &ouverts);
                }
                Some(Reponse::Etat(d)) => {
                    self.git_regarde = false;
                    change |= self.depot != d;
                    self.depot = d;
                    let ouverts: Vec<PathBuf> = self
                        .onglet()
                        .map(|o| o.chemin.clone())
                        .into_iter()
                        .collect();
                    ouverts.into_iter().for_each(|c| self.chercher_la_base(c));
                }
                Some(Reponse::Fait(r)) => {
                    change = true;
                    let version = std::mem::take(&mut self.version_en_cours);
                    match r {
                        Ok(dit) => {
                            if version {
                                self.message_de_version.clear();
                            }
                            if !dit.is_empty() {
                                self.dire(dit);
                            }
                        }
                        Err(e) => self.montrer_un_refus(&format!("Git a refusé : {}", e.trim())),
                    }
                    self.regarder_git();
                }
                Some(Reponse::Difference(d)) => {
                    change = true;
                    match d {
                        Ok(d) => self.difference = Some(d),
                        Err(e) => self.dire(e),
                    }
                }
                Some(Reponse::Base(chemin, base)) => {
                    if let Some(o) = self.onglets.iter_mut().find(|o| o.chemin == chemin) {
                        if o.base != base {
                            o.base = base;
                            o.comparer_a_la_base();
                            change = true;
                        }
                    }
                }
            }
        }
        change
    }

    /// La première ligne en bas de la fenêtre, et le tout dans la sortie : un
    /// refus tient souvent en plusieurs lignes.
    pub(super) fn montrer_un_refus(&mut self, e: &str) {
        self.dire(e.lines().next().unwrap_or_default());
        if e.lines().count() > 1 && self.commande.is_none() {
            self.preparer_la_sortie("git");
            self.noter(&format!("{e}\n"));
        }
    }

    /// La lettre de Git pour un fichier du dossier ouvert, ou pour un dossier
    /// qui contient des changements.
    pub fn signe(&self, chemin: &Path) -> Option<char> {
        let Depot::Pret(e) = &self.depot else {
            return None;
        };
        if e.signes.is_empty() {
            return None;
        }
        let ici = chemin.strip_prefix(&self.dossier).ok()?;
        let ici = ici.to_string_lossy().replace('\\', "/");
        e.signes.get(&format!("{}{ici}", e.prefixe)).copied()
    }

    /// Combien de fichiers ont changé.
    pub fn nombre_de_changes(&self) -> usize {
        match &self.depot {
            Depot::Pret(e) => {
                let mut noms: Vec<&str> = e.changes.iter().map(|c| c.chemin.as_str()).collect();
                noms.dedup();
                noms.len()
            }
            _ => 0,
        }
    }

    pub(super) fn git_montre(&self) -> bool {
        self.cote == Some(Cote::Git)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn l_etat_se_lit() {
        let e = lire_l_etat(
            "## main...origin/main [ahead 2, behind 13]\0 M a b.fe\0MM c.fe\0R  neuf.fe\0vieux.fe\0?? é.fe\0UU x.fe\0",
        );
        assert_eq!(e.ecart, Some((2, 13)));
        let lus: Vec<_> = (e.changes.iter())
            .map(|c| (c.chemin.as_str(), c.sorte, c.prepare))
            .collect();
        assert_eq!(
            lus,
            [
                ("a b.fe", 'M', false),
                ("c.fe", 'M', true),
                ("c.fe", 'M', false),
                ("neuf.fe", 'R', true),
                ("é.fe", '?', false),
                ("x.fe", 'U', false),
            ]
        );
        assert_eq!(lire_l_etat("## No commits yet on main\0"), Etat::default());
    }
}
