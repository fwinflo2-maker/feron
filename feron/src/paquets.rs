//! Commande `feron paquet` : des modules écrits en Feron, à partager.
//!
//! Un paquet est un dossier qui contient `paquet.txt` et des fichiers
//! `.fe`. Il vient d'un autre dossier ou d'un dépôt Git, et il est copié
//! dans `paquets/`. Rien de ce qu'il contient n'est exécuté à ce moment-là.

use crate::catalogue;
use crate::projet::racine_du_projet;
use feron::commande::{signaler, SUCCES, USAGE};
use feron::fournis;
use feron::lexer::{decouper, TypeJeton};
use feron::monde::{LISTE_DES_PAQUETS, PAQUETS};
use std::collections::{BTreeMap, HashSet};
use std::fs;
use std::io;
use std::path::{Path, PathBuf};
use std::process::Command;

macro_rules! dire {
    ($($texte:tt)*) => {{
        use std::io::Write;
        let _ = writeln!(io::stdout(), $($texte)*);
    }};
}

const DESCRIPTION: &str = "paquet.txt";
/// Version exacte de chaque dépôt Git installé, dépendances comprises.
const VERROU: &str = "paquets.verrou";
/// Dossier de travail, dans `paquets/`.
const EN_COURS: &str = ".en-cours";
/// Au-delà, ce n'est sans doute pas un paquet.
const FICHIERS_MAX: usize = 2000;
const OCTETS_MAX: u64 = 50 * 1024 * 1024;

/// D'où vient un paquet : un dossier, ou une adresse Git avec au besoin un
/// dossier du dépôt et une version.
#[derive(Clone, PartialEq, Debug)]
struct Source {
    lieu: String,
    dossier: Option<String>,
    version: Option<String>,
}

impl Source {
    /// Lit « ../geo », « https://... @v1 » ou « https://...#dossier @v1 ».
    fn lire(texte: &str) -> Self {
        let (lieu, version) = match texte.rsplit_once(" @") {
            Some((lieu, version)) => (lieu.trim(), Some(version.trim().to_string())),
            None => (texte.trim(), None),
        };
        // « # » peut faire partie du nom d'un dossier de l'ordinateur.
        let (lieu, dossier) = match lieu.rsplit_once('#') {
            Some((depot, dossier)) if adresse_git(depot) => (depot, Some(dossier.to_string())),
            _ => (lieu, None),
        };
        Self {
            lieu: lieu.into(),
            dossier,
            version,
        }
    }

    fn est_git(&self) -> bool {
        adresse_git(&self.lieu)
    }

    /// Paquet désigné par un chemin depuis celui-ci, dans le même dépôt.
    fn voisin(&self, chemin: &str) -> Option<Self> {
        let mut morceaux: Vec<&str> = self.dossier.iter().flat_map(|d| d.split('/')).collect();
        if chemin.starts_with(['/', '\\']) || chemin.contains(':') {
            return None;
        }
        for morceau in chemin.split(['/', '\\']) {
            match morceau {
                "" | "." => {}
                ".." => drop(morceaux.pop()?),
                nom => morceaux.push(nom),
            }
        }
        Some(Self {
            lieu: self.lieu.clone(),
            dossier: (!morceaux.is_empty()).then(|| morceaux.join("/")),
            version: self.version.clone(),
        })
    }
}

pub fn adresse_git(lieu: &str) -> bool {
    let debuts = ["https://", "ssh://", "file://", "git@"];
    debuts.iter().any(|d| lieu.starts_with(d))
}

impl std::fmt::Display for Source {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(&self.lieu)?;
        if let Some(dossier) = &self.dossier {
            write!(f, "#{dossier}")?;
        }
        match &self.version {
            Some(version) => write!(f, " @{version}"),
            None => Ok(()),
        }
    }
}

/// Contenu de `paquet.txt`.
#[derive(Default, Debug)]
struct Description {
    nom: String,
    version: String,
    resume: String,
    /// Paquets dont celui-ci a besoin.
    besoins: Vec<(String, Source)>,
}

/// Lignes « clé = valeur », sans les commentaires.
pub fn reglages(texte: &str) -> impl Iterator<Item = (&str, &str)> {
    texte
        .trim_start_matches('\u{feff}')
        .lines()
        .filter(|l| !l.trim_start().starts_with('#'))
        .filter_map(|l| l.split_once('='))
        .map(|(cle, valeur)| (cle.trim(), valeur.trim()))
}

impl Description {
    fn lire(dossier: &Path) -> Result<Self, String> {
        let chemin = dossier.join(DESCRIPTION);
        let texte = fs::read_to_string(&chemin).map_err(|_| {
            format!(
                "Erreur de paquet : « {} » n'a pas de fichier {DESCRIPTION}\n   = aide : feron paquet nouveau crée un paquet complet",
                dossier.display()
            )
        })?;
        let mut lue = Self::default();
        for (cle, valeur) in reglages(&texte) {
            match cle {
                "nom" => lue.nom = valeur.into(),
                "version" => lue.version = valeur.into(),
                "description" => lue.resume = valeur.into(),
                "dépend" => {
                    let Some((nom, source)) = valeur.split_once(char::is_whitespace) else {
                        return Err(format!(
                            "Erreur de paquet : « dépend = {valeur} » est incomplet\n   = aide : dépend = nom adresse"
                        ));
                    };
                    lue.besoins.push((nom.into(), Source::lire(source)));
                }
                _ => {}
            }
        }
        verifier_nom(&lue.nom)?;
        Ok(lue)
    }
}

/// Le nom d'un paquet s'écrit après `importer`, et devient un dossier.
pub fn verifier_nom(nom: &str) -> Result<(), String> {
    let jetons = decouper(nom).unwrap_or_default();
    let importable =
        matches!(jetons.first(), Some(j) if matches!(&j.genre, TypeJeton::Nom(n) if n == nom));
    if !importable {
        return Err(format!(
            "Erreur de paquet : « {nom} » n'est pas un nom de paquet\n   = aide : écrivez un seul mot, avec des lettres, des chiffres et « _ »"
        ));
    }
    if reserve_par_windows(nom) {
        return Err(format!(
            "Erreur de paquet : « {nom} » est un nom réservé par Windows, qui ne peut pas en faire un dossier\n   = aide : choisissez un autre nom"
        ));
    }
    if fournis::noms().any(|n| n == nom) {
        return Err(format!(
            "Erreur de paquet : « {nom} » est déjà un module fourni avec Feron\n   = aide : choisissez un autre nom"
        ));
    }
    Ok(())
}

/// Les périphériques de Windows. Refusés partout : un paquet se partage.
fn reserve_par_windows(nom: &str) -> bool {
    let nom = nom.to_ascii_uppercase();
    matches!(nom.as_str(), "CON" | "PRN" | "AUX" | "NUL")
        || ["COM", "LPT"].iter().any(|debut| {
            let numero = nom.strip_prefix(debut);
            numero.is_some_and(|n| n.len() == 1 && matches!(n.as_bytes()[0], b'1'..=b'9'))
        })
}

/// Exécute `feron paquet ...`.
pub fn commander(arguments: &[&str]) -> i32 {
    let racine = racine_du_projet();
    let fait = match arguments {
        [] => montrer(&racine),
        ["nouveau", nom] => nouveau(nom),
        ["ajouter", lieu] if !lieu.starts_with('-') => ajouter(&racine, lieu, None),
        ["ajouter", lieu, version] if !lieu.starts_with('-') => {
            ajouter(&racine, lieu, Some(version))
        }
        ["chercher", mots @ ..] => chercher(&racine, mots),
        ["actualiser"] => actualiser(&racine, None),
        ["actualiser", nom] if !nom.starts_with('-') => actualiser(&racine, Some(nom)),
        ["retirer", nom] => retirer(&racine, nom),
        _ => {
            signaler(
                "Utilisation :\n  feron paquet\n  feron paquet nouveau nom\n  feron paquet chercher [mots]\n  feron paquet ajouter nom\n  feron paquet ajouter dossier-ou-adresse [version]\n  feron paquet actualiser [nom]\n  feron paquet retirer nom",
            );
            return USAGE;
        }
    };
    match fait {
        Ok(()) => SUCCES,
        Err(message) => signaler(&message),
    }
}

fn erreur(quoi: &str, chemin: &Path, cause: &io::Error) -> String {
    format!(
        "Erreur de fichier : impossible {quoi} « {} » ({cause})",
        chemin.display()
    )
}

/// Paquets demandés par le projet.
fn demandes(racine: &Path) -> Result<BTreeMap<String, Source>, String> {
    lire_liste(&racine.join(LISTE_DES_PAQUETS))
}

fn lire_liste(liste: &Path) -> Result<BTreeMap<String, Source>, String> {
    let texte = match fs::read_to_string(liste) {
        Ok(texte) => texte,
        Err(e) if e.kind() == io::ErrorKind::NotFound => String::new(),
        Err(e) => return Err(erreur("de lire", liste, &e)),
    };
    let mut lus = BTreeMap::new();
    for (nom, source) in reglages(&texte) {
        verifier_nom(nom)?;
        lus.insert(nom.to_string(), Source::lire(source));
    }
    Ok(lus)
}

fn noter(racine: &Path, demandes: &BTreeMap<String, Source>) -> Result<(), String> {
    let mut texte = String::from("# Paquets Feron du projet : nom = dossier ou adresse Git\n");
    for (nom, source) in demandes {
        texte.push_str(&format!("{nom} = {source}\n"));
    }
    let liste = racine.join(LISTE_DES_PAQUETS);
    fs::write(&liste, texte).map_err(|e| erreur("d'écrire", &liste, &e))
}

fn montrer(racine: &Path) -> Result<(), String> {
    let demandes = demandes(racine)?;
    if demandes.is_empty() {
        dire!("Ce projet n'a pas de paquet Feron.");
        dire!("Exemple : feron paquet ajouter ../geo");
    }
    for (nom, source) in &demandes {
        match Description::lire(&racine.join(PAQUETS).join(nom)) {
            Ok(d) => {
                let version = [" ", &d.version].concat();
                let resume = match d.resume.as_str() {
                    "" => String::new(),
                    resume => format!(" : {resume}"),
                };
                dire!("{nom}{}{resume}", version.trim_end());
            }
            Err(_) => dire!("{nom} : pas encore installé, lancez feron installer"),
        }
        dire!("  {source}");
    }
    Ok(())
}

fn nouveau(chemin: &str) -> Result<(), String> {
    let dossier = Path::new(chemin);
    let nom = dossier
        .file_name()
        .map(|n| n.to_string_lossy().into_owned())
        .unwrap_or_default();
    verifier_nom(&nom)?;
    if fs::read_dir(dossier).is_ok_and(|mut d| d.next().is_some()) || dossier.is_file() {
        return Err(format!(
            "Erreur de fichier : « {chemin} » existe déjà\n   = aide : choisissez un autre nom"
        ));
    }
    let description = format!(
        "nom = {nom}\nversion = 0.1.0\ndescription = Ce que fait ce paquet, en une phrase.\n# Un autre paquet dont celui-ci a besoin :\n# dépend = nom adresse\n"
    );
    let code = "fonction saluer(nom: texte):\n    retourner f\"Bonjour, {nom} !\"\n";
    let presentation = format!(
        "# {nom}\n\n```\nferon paquet ajouter adresse-de-ce-dossier\n```\n\n```\nimporter {nom}\nafficher({nom}.saluer(\"Awa\"))\n```\n"
    );
    let ecrire = || -> io::Result<()> {
        fs::create_dir_all(dossier)?;
        fs::write(dossier.join(DESCRIPTION), description)?;
        fs::write(dossier.join("__init__.fe"), code)?;
        fs::write(dossier.join("LISEZMOI.md"), presentation)
    };
    ecrire().map_err(|e| erreur("de créer", dossier, &e))?;
    dire!("Paquet « {nom} » créé. Pour l'essayer, depuis un projet voisin :");
    dire!("  feron paquet ajouter ../{nom}");
    Ok(())
}

/// Un seul mot désigne un paquet du catalogue, sauf si un dossier porte ce nom.
fn nom_du_catalogue(lieu: &str) -> bool {
    !adresse_git(lieu) && verifier_nom(lieu).is_ok() && !Path::new(lieu).exists()
}

fn trouver(travail: &Path, nom: &str) -> Result<Source, String> {
    let entrees = catalogue::charger(travail)?;
    let Some(entree) = entrees.iter().find(|e| e.nom == nom) else {
        let noms = entrees.iter().map(|e| e.nom.as_str());
        let aide = match feron::internes::proche(nom, noms) {
            Some(proche) => format!("vouliez-vous écrire « {proche} » ?"),
            None => "feron paquet chercher montre ceux du catalogue ; pour une bibliothèque Python : feron installer".into(),
        };
        return Err(format!(
            "Erreur de paquet : « {nom} » n'est ni un dossier ni un paquet du catalogue\n   = aide : {aide}"
        ));
    };
    let mut source = Source::lire(&entree.adresse);
    source.version = Some(entree.empreinte.clone());
    Ok(source)
}

/// Montre les paquets du catalogue qui contiennent ces mots, ou tous.
fn chercher(racine: &Path, mots: &[&str]) -> Result<(), String> {
    let chantier = Chantier::ouvrir(racine)?;
    let entrees = catalogue::charger(&chantier.travail)?;
    let trouvees = catalogue::chercher(&entrees, mots);
    for e in &trouvees {
        dire!("{} {} : {}", e.nom, e.version, e.description);
    }
    match trouvees.first() {
        Some(e) => dire!("\nPour en ajouter un : feron paquet ajouter {}", e.nom),
        None => dire!("Aucun paquet du catalogue ne correspond."),
    }
    Ok(())
}

fn ajouter(racine: &Path, lieu: &str, version: Option<&str>) -> Result<(), String> {
    let mut chantier = Chantier::ouvrir(racine)?;
    let mut source = Source::lire(lieu);
    let du_catalogue = nom_du_catalogue(lieu);
    if du_catalogue {
        if version.is_some() {
            return Err(
                "Erreur de paquet : le catalogue donne la version relue\n   = aide : pour une autre, donnez l'adresse Git du paquet"
                    .into(),
            );
        }
        source = trouver(&chantier.travail, lieu)?;
    }
    if let Some(version) = version {
        source.version = Some(version.into());
    }
    if !source.est_git() {
        if version.is_some() {
            return Err("Erreur de paquet : seule une adresse Git a des versions".into());
        }
        // La liste se lit depuis la racine du projet.
        let ici = std::env::current_dir().unwrap_or_default();
        if ici != racine {
            source.lieu = ici.join(lieu).display().to_string();
        }
    }
    let voulu = du_catalogue.then_some(lieu);
    let (nom, source) = chantier.preparer(voulu, source, racine)?;
    let mut demandes = demandes(racine)?;
    demandes.insert(nom.clone(), source);
    // Les autres paquets doivent rester compatibles avec le nouveau.
    for (autre, source) in &demandes {
        if *autre != nom {
            chantier.preparer(Some(autre), source.clone(), racine)?;
        }
    }
    chantier.terminer()?;
    noter(racine, &demandes)?;
    dire!("Paquet « {nom} » ajouté. Dans un programme : importer {nom}");
    Ok(())
}

/// Installe tous les paquets de la liste. Faux si elle est vide.
pub fn installer_la_liste(racine: &Path) -> Result<bool, String> {
    let demandes = demandes(racine)?;
    if demandes.is_empty() {
        return Ok(false);
    }
    let mut chantier = Chantier::ouvrir(racine)?;
    for (nom, source) in &demandes {
        chantier.preparer(Some(nom), source.clone(), racine)?;
    }
    let noms: Vec<&str> = chantier.prets.keys().map(String::as_str).collect();
    dire!("Paquets installés : {}", noms.join(", "));
    chantier.terminer()?;
    Ok(true)
}

fn retirer(racine: &Path, nom: &str) -> Result<(), String> {
    let mut demandes = demandes(racine)?;
    if demandes.remove(nom).is_none() {
        return Err(absent(nom));
    }
    noter(racine, &demandes)?;
    // Ce que les autres demandent, directement ou non, reste en place.
    let utiles = nettoyer(racine, &demandes)?;
    if utiles.contains(nom) {
        dire!("« {nom} » reste installé : un autre paquet en a besoin.");
    } else {
        dire!("Paquet « {nom} » retiré.");
    }
    Ok(())
}

/// Ces paquets installés, et ceux dont ils ont besoin, directement ou non.
fn atteints<'a>(paquets: &Path, noms: impl Iterator<Item = &'a String>) -> HashSet<String> {
    let mut vus = HashSet::new();
    let mut a_voir: Vec<String> = noms.cloned().collect();
    while let Some(nom) = a_voir.pop() {
        if vus.contains(&nom) {
            continue;
        }
        if let Ok(d) = Description::lire(&paquets.join(&nom)) {
            a_voir.extend(d.besoins.into_iter().map(|(n, _)| n));
        }
        vus.insert(nom);
    }
    vus
}

/// Efface les paquets installés dont le projet n'a plus besoin, et rend les
/// autres.
fn nettoyer(racine: &Path, demandes: &BTreeMap<String, Source>) -> Result<HashSet<String>, String> {
    let paquets = racine.join(PAQUETS);
    let utiles = atteints(&paquets, demandes.keys());
    for entree in fs::read_dir(&paquets).into_iter().flatten().flatten() {
        let installe = entree.path();
        let inutile = !utiles.contains(&*entree.file_name().to_string_lossy());
        if inutile && installe.join(DESCRIPTION).is_file() {
            fs::remove_dir_all(&installe).map_err(|e| erreur("d'effacer", &installe, &e))?;
        }
    }
    Ok(utiles)
}

/// Prend la version suivante d'un paquet, ou de tous : celle du catalogue pour
/// un paquet du catalogue, la dernière de son dépôt pour les autres.
fn actualiser(racine: &Path, nom: Option<&str>) -> Result<(), String> {
    let mut demandes = demandes(racine)?;
    if let Some(nom) = nom.filter(|n| !demandes.contains_key(*n)) {
        return Err(absent(nom));
    }
    if demandes.is_empty() {
        dire!("Ce projet n'a pas de paquet Feron.");
        return Ok(());
    }
    let choisi = |autre: &String| nom.is_none_or(|n| n == autre);
    let mut chantier = Chantier::ouvrir(racine)?;
    let avant = chantier.verrou.clone();
    // Les besoins d'un paquet choisi avancent avec lui, sauf ceux que le projet
    // a demandés lui-même.
    for besoin in atteints(&chantier.paquets, demandes.keys().filter(|n| choisi(n))) {
        if choisi(&besoin) || !demandes.contains_key(&besoin) {
            chantier.verrou.remove(&besoin);
        }
    }
    let du_depot = |(nom, source): (&String, &Source)| choisi(nom) && source.est_git();
    let entrees = match demandes.iter().any(du_depot) {
        true => catalogue::charger(&chantier.travail)?,
        false => Vec::new(),
    };
    for (nom, source) in &mut demandes {
        if choisi(nom) && source.est_git() {
            source.version = entrees.iter().find_map(|e| {
                let connue = Source::lire(&e.adresse);
                (e.nom == *nom && connue.lieu == source.lieu && connue.dossier == source.dossier)
                    .then(|| e.empreinte.clone())
            });
        }
        *source = chantier.preparer(Some(nom), source.clone(), racine)?.1;
    }
    let changements = chantier.changements(&avant);
    chantier.terminer()?;
    noter(racine, &demandes)?;
    nettoyer(racine, &demandes)?;
    if changements.is_empty() {
        dire!("Les paquets sont à jour.");
    }
    for changement in changements {
        dire!("{changement}");
    }
    Ok(())
}

fn absent(nom: &str) -> String {
    format!(
        "Erreur de paquet : « {nom} » n'est pas dans la liste du projet\n   = aide : feron paquet montre cette liste"
    )
}

/// Installation en cours : tout est préparé à part, puis mis en place d'un
/// coup. Un échec laisse le projet comme il était.
struct Chantier {
    paquets: PathBuf,
    travail: PathBuf,
    prets: BTreeMap<String, Source>,
    verrou: BTreeMap<String, Source>,
    clones: Vec<(Source, PathBuf, String)>,
}

impl Drop for Chantier {
    fn drop(&mut self) {
        let _ = effacer_clone(&self.travail);
        // Seulement s'il est resté vide.
        let _ = fs::remove_dir(&self.paquets);
    }
}

/// Git protège ses fichiers contre l'écriture, ce qui empêche Windows de les
/// effacer.
fn effacer_clone(dossier: &Path) -> io::Result<()> {
    if fs::remove_dir_all(dossier).is_ok() || !dossier.exists() {
        return Ok(());
    }
    let mut a_voir = vec![dossier.to_path_buf()];
    while let Some(d) = a_voir.pop() {
        for entree in fs::read_dir(d)?.flatten() {
            let genre = entree.file_type()?;
            if genre.is_dir() {
                a_voir.push(entree.path());
            } else if genre.is_file() {
                let mut droits = entree.metadata()?.permissions();
                #[allow(clippy::permissions_set_readonly_false)]
                droits.set_readonly(false);
                fs::set_permissions(entree.path(), droits)?;
            }
        }
    }
    fs::remove_dir_all(dossier)
}

impl Chantier {
    fn ouvrir(racine: &Path) -> Result<Self, String> {
        let paquets = racine.join(PAQUETS);
        let travail = paquets.join(EN_COURS);
        effacer_clone(&travail)
            .and_then(|()| fs::create_dir_all(travail.join("prets")))
            .map_err(|e| erreur("de préparer", &travail, &e))?;
        Ok(Self {
            paquets,
            travail,
            prets: BTreeMap::new(),
            verrou: lire_liste(&racine.join(VERROU))?,
            clones: Vec::new(),
        })
    }

    /// Copie le paquet, et ceux dont il a besoin, dans le dossier de travail.
    /// Rend son nom et sa source, avec la version exacte pour un dépôt Git.
    fn preparer(
        &mut self,
        attendu: Option<&str>,
        mut source: Source,
        depuis: &Path,
    ) -> Result<(String, Source), String> {
        // Sans version demandée, celle de la dernière installation reste.
        if source.version.is_none() {
            let connue = attendu.and_then(|nom| self.verrou.get(nom));
            if let Some(connue) =
                connue.filter(|c| c.lieu == source.lieu && c.dossier == source.dossier)
            {
                source.version.clone_from(&connue.version);
            }
        }
        let (dossier, exacte) = if source.est_git() {
            self.cloner(&source)?
        } else {
            let dossier = depuis.join(&source.lieu);
            let dossier = dossier.canonicalize().map_err(|_| {
                format!(
                    "Erreur de paquet : le dossier « {} » n'existe pas",
                    dossier.display()
                )
            })?;
            // Deux chemins différents peuvent mener au même dossier.
            let lieu = dossier.display().to_string();
            let exacte = Source {
                lieu,
                dossier: None,
                version: None,
            };
            (dossier, exacte)
        };
        let description = Description::lire(&dossier)?;
        let nom = description.nom.clone();
        if attendu.is_some_and(|a| a != nom) {
            return Err(format!(
                "Erreur de paquet : « {source} » contient le paquet « {nom} », pas « {} »",
                attendu.unwrap_or_default()
            ));
        }
        // La liste garde ce que l'utilisateur a écrit, avec la version trouvée.
        let notee = Source {
            version: exacte.version.clone(),
            ..source
        };
        match self.prets.get(&nom) {
            Some(deja) if *deja == exacte => return Ok((nom, notee)),
            Some(deja) => {
                return Err(format!(
                    "Erreur de paquet : « {nom} » est demandé deux fois, depuis deux endroits\n   = premier : {deja}\n   = second : {exacte}"
                ))
            }
            None => {}
        }
        copier(&dossier, &self.travail.join("prets").join(&nom))?;
        // Noté avant ses besoins : deux paquets peuvent se demander l'un l'autre.
        self.prets.insert(nom.clone(), exacte.clone());
        for (besoin, mut source) in description.besoins {
            // Un paquet venu d'un dépôt ne désigne pas un dossier de l'ordinateur.
            if exacte.est_git() && !source.est_git() {
                source = exacte.voisin(&source.lieu).ok_or_else(|| {
                    format!("Erreur de paquet : « {nom} » demande « {source} », hors de son dépôt")
                })?;
            }
            self.preparer(Some(&besoin), source, &dossier)
                .map_err(|e| format!("{e}\n   = demandé par : {nom}"))?;
        }
        Ok((nom, notee))
    }

    fn cloner(&mut self, source: &Source) -> Result<(PathBuf, Source), String> {
        let depot = Source {
            dossier: None,
            ..source.clone()
        };
        let connu = self.clones.iter().find(|(d, _, tete)| {
            *d == depot || d.lieu == depot.lieu && depot.version.as_ref() == Some(tete)
        });
        let (clone, tete) = match connu {
            Some((_, clone, tete)) => (clone.clone(), tete.clone()),
            None => {
                let (clone, tete) = self.telecharger(&depot)?;
                self.clones.push((depot, clone.clone(), tete.clone()));
                (clone, tete)
            }
        };
        let exacte = Source {
            version: Some(tete),
            ..source.clone()
        };
        let Some(dossier) = &source.dossier else {
            return Ok((clone, exacte));
        };
        // Ni « .. » ni raccourci ne font sortir du dépôt.
        let choisi = clone.canonicalize().and_then(|depot| {
            let choisi = depot.join(dossier).canonicalize()?;
            Ok(choisi.starts_with(&depot).then_some(choisi))
        });
        match choisi {
            Ok(Some(choisi)) if choisi.is_dir() => Ok((choisi, exacte)),
            _ => Err(format!(
                "Erreur de paquet : « {} » n'a pas de dossier « {dossier} »",
                source.lieu
            )),
        }
    }

    /// Clone un dépôt et rend son dossier, avec sa version exacte.
    fn telecharger(&self, source: &Source) -> Result<(PathBuf, String), String> {
        let clone = self.travail.join(format!("clone{}", self.clones.len() + 1));
        if let Some(version) = source.version.as_ref().filter(|v| v.starts_with('-')) {
            return Err(format!(
                "Erreur de paquet : « {version} » n'est pas une version"
            ));
        }
        dire!("Téléchargement de {}...", source.lieu);
        // Un mot de passe manquant est une erreur, pas une question.
        let git = || {
            let mut git = Command::new("git");
            git.env("GIT_TERMINAL_PROMPT", "0");
            // Une adresse ne lance pas de commande, et aucun crochet ne s'exécute.
            git.args(["-c", "protocol.ext.allow=never"]);
            git.args(["-c", "core.hooksPath=/dev/null"]);
            // Les mêmes octets partout : sous Windows, Git changerait les fins de ligne.
            git.args(["-c", "core.autocrlf=false", "-c", "core.eol=lf"]);
            git
        };
        let mut commande = git();
        commande.args(["clone", "--quiet", "--no-recurse-submodules"]);
        if source.version.is_none() {
            commande.args(["--depth", "1"]);
        }
        let statut = commande.arg("--").arg(&source.lieu).arg(&clone).status();
        match statut {
            Ok(s) if s.success() => {}
            Ok(_) => {
                return Err(format!(
                    "Erreur de paquet : « {} » n'a pas pu être téléchargé, le détail est affiché plus haut",
                    source.lieu
                ))
            }
            Err(_) => {
                return Err(
                    "Erreur de paquet : Git est introuvable\n   = aide : installez-le depuis https://git-scm.com, ou donnez un dossier"
                        .into(),
                )
            }
        }
        if let Some(version) = &source.version {
            let choisie = git()
                .arg("-C")
                .arg(&clone)
                .args(["checkout", "--quiet", "--detach", version])
                .status();
            if !choisie.is_ok_and(|s| s.success()) {
                return Err(format!(
                    "Erreur de paquet : « {} » n'a pas de version « {version} »",
                    source.lieu
                ));
            }
        }
        let tete = git()
            .arg("-C")
            .arg(&clone)
            .args(["rev-parse", "HEAD"])
            .output();
        let exacte = tete
            .ok()
            .filter(|s| s.status.success())
            .map(|s| String::from_utf8_lossy(&s.stdout).trim().to_string())
            .ok_or("Erreur de paquet : Git ne dit pas quelle version il a trouvée")?;
        Ok((clone, exacte))
    }

    /// Une phrase par paquet qui va changer de version.
    fn changements(&self, avant: &BTreeMap<String, Source>) -> Vec<String> {
        let decrire = |dossier: PathBuf, source: Option<&Source>| {
            let version = Description::lire(&dossier).map_or(String::new(), |d| d.version);
            let empreinte = source.and_then(|s| s.version.as_deref()).unwrap_or("");
            let courte: String = empreinte.chars().take(7).collect();
            format!("{version} ({courte})").trim_start().to_string()
        };
        let mut phrases = Vec::new();
        for (nom, source) in &self.prets {
            let ancienne = avant.get(nom);
            if !source.est_git() || ancienne == Some(source) {
                continue;
            }
            let nouvelle = decrire(self.travail.join("prets").join(nom), Some(source));
            let installe = self.paquets.join(nom);
            phrases.push(match installe.join(DESCRIPTION).is_file() {
                true => format!("{nom} : {} → {nouvelle}", decrire(installe, ancienne)),
                false => format!("{nom} : {nouvelle}, nouveau"),
            });
        }
        phrases
    }

    /// Remplace les anciens paquets par les nouveaux.
    fn terminer(self) -> Result<(), String> {
        for nom in self.prets.keys() {
            let but = self.paquets.join(nom);
            if but.exists() && !but.join(DESCRIPTION).is_file() {
                return Err(format!(
                    "Erreur de paquet : « {} » existe déjà et n'est pas un paquet installé\n   = aide : déplacez ce dossier, puis recommencez",
                    but.display()
                ));
            }
        }
        // Paquets déjà en place, pour les défaire si l'un des suivants échoue.
        let mut faits: Vec<(&String, bool)> = Vec::new();
        for nom in self.prets.keys() {
            let (pret, but) = (self.travail.join("prets").join(nom), self.paquets.join(nom));
            let ancien = self.travail.join(format!("ancien-{nom}"));
            let remplace = but.exists();
            let mut echange = Ok(());
            if remplace {
                echange = fs::rename(&but, &ancien);
            }
            echange = echange.and_then(|()| {
                fs::rename(&pret, &but).inspect_err(|_| {
                    if remplace {
                        let _ = fs::rename(&ancien, &but);
                    }
                })
            });
            if let Err(cause) = echange {
                self.defaire(&faits);
                return Err(erreur("d'installer", &but, &cause));
            }
            faits.push((nom, remplace));
        }
        self.verrouiller()
    }

    /// Remet les anciens paquets, du dernier placé au premier.
    fn defaire(&self, faits: &[(&String, bool)]) {
        for (nom, remplace) in faits.iter().rev() {
            let but = self.paquets.join(nom);
            let retire = fs::rename(&but, self.travail.join("prets").join(nom));
            if retire.is_ok() && *remplace {
                let _ = fs::rename(self.travail.join(format!("ancien-{nom}")), &but);
            }
        }
    }

    /// Note les versions installées ; un dossier local n'en a pas.
    fn verrouiller(&self) -> Result<(), String> {
        let versions: Vec<String> = self
            .prets
            .iter()
            .filter(|(_, source)| source.version.is_some())
            .map(|(nom, source)| format!("{nom} = {source}\n"))
            .collect();
        let verrou = self.paquets.with_file_name(VERROU);
        if versions.is_empty() && !verrou.exists() {
            return Ok(());
        }
        let texte = format!(
            "# Écrit par Feron : versions exactes des paquets. À garder avec le projet.\n# Pour prendre les dernières versions : feron paquet actualiser\n{}",
            versions.concat()
        );
        fs::write(&verrou, texte).map_err(|e| erreur("d'écrire", &verrou, &e))
    }
}

/// Copie un paquet, sans les fichiers cachés, les liens ni les dossiers
/// produits par des outils.
fn copier(source: &Path, but: &Path) -> Result<(), String> {
    let mut fichiers: Vec<(PathBuf, PathBuf)> = Vec::new();
    let mut a_voir = vec![(source.to_path_buf(), but.to_path_buf())];
    let mut total = 0;
    while let Some((d, vers)) = a_voir.pop() {
        let entrees = fs::read_dir(&d).map_err(|e| erreur("de lire", &d, &e))?;
        for entree in entrees.flatten() {
            let nom = entree.file_name();
            let lisible = nom.to_string_lossy();
            let Ok(genre) = entree.file_type() else {
                continue;
            };
            if lisible.starts_with('.') || genre.is_symlink() {
                continue;
            }
            if genre.is_dir() {
                if !matches!(&*lisible, PAQUETS | "node_modules" | "__pycache__") {
                    a_voir.push((entree.path(), vers.join(&nom)));
                }
                continue;
            }
            total += entree.metadata().map_or(0, |m| m.len());
            fichiers.push((entree.path(), vers.join(&nom)));
            if fichiers.len() > FICHIERS_MAX || total > OCTETS_MAX {
                return Err(format!(
                    "Erreur de paquet : « {} » est trop gros (2000 fichiers et 50 Mio au plus)",
                    source.display()
                ));
            }
        }
    }
    for (de, vers) in fichiers {
        if let Some(parent) = vers.parent() {
            fs::create_dir_all(parent).map_err(|e| erreur("de créer", parent, &e))?;
        }
        fs::copy(&de, &vers).map_err(|e| erreur("de copier", &de, &e))?;
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::{verifier_nom, Chantier, Source, DESCRIPTION, PAQUETS};
    use std::fs;

    #[test]
    fn noms_et_sources() {
        for nom in ["geo", "géométrie", "outils_2"] {
            assert_eq!(verifier_nom(nom), Ok(()));
        }
        for nom in ["", "..", "a/b", "a b", "si", "dates", "2d", "a.b", ".."] {
            assert!(verifier_nom(nom).is_err(), "{nom}");
        }
        for nom in [
            "CON", "con", "Prn", "aux", "nul", "COM1", "com9", "LPT1", "lpt9",
        ] {
            let refus = verifier_nom(nom).unwrap_err();
            assert!(refus.contains("réservé par Windows"), "{refus}");
        }
        for nom in ["com", "com0", "com10", "lpt", "console", "nulle"] {
            assert_eq!(verifier_nom(nom), Ok(()));
        }
        for texte in [
            "../geo",
            "https://exemple.org/geo.git @v1",
            "git@exemple.org:geo",
            "https://exemple.org/outils.git#paquets/geo @v1",
            "../c#/geo",
        ] {
            assert_eq!(Source::lire(texte).to_string(), texte);
        }
        let web = Source::lire("https://exemple.org/o.git#paquets/web @v1");
        let voisin = |chemin| web.voisin(chemin).map(|s| s.to_string());
        assert_eq!(
            voisin("../journal").as_deref(),
            Some("https://exemple.org/o.git#paquets/journal @v1")
        );
        for dehors in ["../../../x", "/etc", "C:/x", "\\\\serveur\\x"] {
            assert_eq!(voisin(dehors), None, "{dehors}");
        }
    }

    #[test]
    fn un_echec_remet_tous_les_anciens_paquets() {
        let racine = std::env::temp_dir().join(format!("feron-retour-{}", std::process::id()));
        let _ = fs::remove_dir_all(&racine);
        let poser = |nom: &str, contenu: &str| {
            let dossier = racine.join(PAQUETS).join(nom);
            fs::create_dir_all(&dossier).unwrap();
            fs::write(dossier.join(DESCRIPTION), contenu).unwrap();
        };
        poser("alpha", "ancien");
        poser("gamma", "ancien");
        let mut chantier = Chantier::ouvrir(&racine).unwrap();
        // « gamma » n'a rien de préparé : sa mise en place échoue, après les autres.
        for nom in ["alpha", "beta", "gamma"] {
            let exacte = Source::lire("../ailleurs");
            chantier.prets.insert(nom.into(), exacte);
            if nom != "gamma" {
                let pret = chantier.travail.join("prets").join(nom);
                fs::create_dir_all(&pret).unwrap();
                fs::write(pret.join(DESCRIPTION), "nouveau").unwrap();
            }
        }
        assert!(chantier.terminer().is_err());
        let lu = |nom: &str| fs::read_to_string(racine.join(PAQUETS).join(nom).join(DESCRIPTION));
        assert_eq!(lu("alpha").unwrap(), "ancien");
        assert_eq!(lu("gamma").unwrap(), "ancien");
        assert!(!racine.join(PAQUETS).join("beta").exists());
        fs::remove_dir_all(&racine).unwrap();
    }
}
