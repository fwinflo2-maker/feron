//! Les extensions : des dossiers qui ajoutent des commandes à l'IDE.
//!
//! Une extension décrit ses commandes dans `extension.json`. Chacune lance un
//! programme Feron du dossier, ou un logiciel déjà installé. L'IDE n'exécute
//! rien au moment d'installer : il copie des fichiers.

use super::magasin::{lire_un_extrait, lire_un_habit, Extrait};
use super::{est_un_programme, nom_de, Commande, Dialogue, Ide, Saisie};
use ecran::editeur::Place;
use ecran::{Moteur, Theme};
use feron::dialogue::{champ, champ_liste, champ_texte, comprendre};
use feron::valeurs::Valeur;
use std::io::{self, Write};
use std::path::{Component, Path, PathBuf};
use std::process::{Command, Stdio};
use std::sync::atomic::{AtomicUsize, Ordering};

pub(super) const DESCRIPTION: &str = "extension.json";
/// Au-delà, ce n'est sans doute pas le bon dossier.
const FICHIERS_MAX: usize = 300;
const POIDS_MAX: u64 = 20_000_000;

type Fournie = (&'static str, &'static [(&'static str, &'static str)]);

/// Les extensions livrées avec l'IDE, à installer d'un clic.
const CATALOGUE: [Fournie; 3] = [
    (
        "claude-code",
        &[(
            DESCRIPTION,
            include_str!("catalogue/claude-code/extension.json"),
        )],
    ),
    (
        "compter-les-mots",
        &[
            (
                DESCRIPTION,
                include_str!("catalogue/compter-les-mots/extension.json"),
            ),
            (
                "compter.fe",
                include_str!("catalogue/compter-les-mots/compter.fe"),
            ),
        ],
    ),
    (
        "trier-les-lignes",
        &[
            (
                DESCRIPTION,
                include_str!("catalogue/trier-les-lignes/extension.json"),
            ),
            (
                "trier.fe",
                include_str!("catalogue/trier-les-lignes/trier.fe"),
            ),
        ],
    ),
];

/// Où va ce qu'une commande écrit.
#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Resultat {
    Sortie,
    /// À la place du texte choisi, ou de tout le fichier.
    Remplacer,
    /// Dans une fenêtre à part, où l'on peut répondre.
    Terminal,
}

#[derive(Clone, PartialEq, Debug)]
pub struct Ordre {
    pub nom: String,
    pub programme: String,
    pub arguments: Vec<String>,
    pub resultat: Resultat,
    /// Ce que l'IDE demande avant de lancer, pour `{question}`.
    pub demande: Option<String>,
}

impl Ordre {
    /// Vrai si la commande a besoin d'un fichier ouvert.
    pub fn veut(&self, mot: &str) -> bool {
        self.arguments.iter().any(|a| a.contains(mot))
    }
}

/// Un assistant avec qui l'on parle dans l'IDE.
#[derive(Clone, PartialEq, Debug)]
pub struct Echange {
    pub programme: String,
    pub arguments: Vec<String>,
    /// Ajoutés à partir du deuxième message, avec `{session}`.
    pub reprise: Vec<String>,
    pub modes: Vec<Permis>,
}

/// Un assistant qui propose la suite d'un programme : il lit la question sur son
/// entrée et n'écrit que le texte à insérer.
#[derive(Clone, PartialEq, Debug)]
pub struct Assistant {
    pub programme: String,
    pub arguments: Vec<String>,
}

/// Ce que l'assistant a le droit de faire, au choix.
#[derive(Clone, PartialEq, Debug)]
pub struct Permis {
    pub nom: String,
    pub aide: String,
    pub arguments: Vec<String>,
}

/// Un logiciel dont l'extension se sert, et la commande qui l'installe.
#[derive(Clone, PartialEq, Debug)]
pub struct Logiciel {
    pub nom: String,
    pub programme: String,
    pub installer: Vec<String>,
    pub site: String,
    pub avertissement: String,
}

#[derive(Clone, PartialEq, Debug, Default)]
pub struct Extension {
    /// Nom de son dossier.
    pub id: String,
    /// Son dossier, quand elle est installée.
    pub dossier: PathBuf,
    pub nom: String,
    pub version: String,
    pub auteur: String,
    pub description: String,
    pub logiciel: Option<Logiciel>,
    pub conversation: Option<Echange>,
    pub completion: Option<Assistant>,
    pub ordres: Vec<Ordre>,
    pub themes: Vec<Theme>,
    pub extraits: Vec<Extrait>,
}

impl Extension {
    /// Lit une description, et refuse celle qui ne se comprend pas.
    pub fn comprendre(id: &str, dossier: &Path, texte: &str) -> Result<Self, String> {
        let v = comprendre(texte)
            .filter(|v| matches!(v, Valeur::Dictionnaire(_)))
            .ok_or(format!("{DESCRIPTION} n'est pas un objet JSON"))?;
        let ecrit = |nom: &str| champ_texte(&v, nom).unwrap_or_default();
        let nom = ecrit("nom");
        if nom.trim().is_empty() {
            return Err(format!("« nom » manque dans {DESCRIPTION}"));
        }
        let ordres = champ_liste(&v, "commandes")
            .iter()
            .map(lire_un_ordre)
            .collect::<Result<Vec<_>, _>>()?;
        let conversation = match champ(&v, "conversation") {
            Some(c) => Some(lire_un_echange(&c)?),
            None => None,
        };
        let completion = match champ(&v, "complétion") {
            Some(c) => Some(lire_un_assistant(&c)?),
            None => None,
        };
        let themes = champ_liste(&v, "thèmes");
        let themes = themes.iter().map(lire_un_habit);
        let themes = themes.collect::<Result<Vec<_>, _>>()?;
        let extraits = champ_liste(&v, "extraits");
        let extraits = extraits.iter().map(lire_un_extrait);
        let extraits = extraits.collect::<Result<Vec<_>, _>>()?;
        let apporte = !themes.is_empty() || !extraits.is_empty();
        if ordres.is_empty() && conversation.is_none() && completion.is_none() && !apporte {
            return Err(format!("« commandes » manque dans {DESCRIPTION}"));
        }
        let installer = champ(&v, "logiciel").map(|l| textes(&l, "installer"));
        // Ces mots passent par l'invite de commandes, qui lit certains signes.
        let sur = |c: char| c.is_alphanumeric() || "-_./:@=+".contains(c);
        if !installer.iter().flatten().all(|m| m.chars().all(sur)) {
            return Err("« installer » contient un signe interdit".into());
        }
        let logiciel = champ(&v, "logiciel").and_then(|l| {
            let ecrit = |nom: &str| champ_texte(&l, nom).unwrap_or_default();
            Some(Logiciel {
                nom: champ_texte(&l, "nom")?,
                programme: champ_texte(&l, "programme")?,
                installer: textes(&l, "installer"),
                site: ecrit("site"),
                avertissement: ecrit("avertissement"),
            })
        });
        Ok(Self {
            id: id.into(),
            dossier: dossier.into(),
            nom,
            version: ecrit("version"),
            auteur: ecrit("auteur"),
            description: ecrit("description"),
            logiciel,
            conversation,
            completion,
            ordres,
            themes,
            extraits,
        })
    }

    pub fn lire(dossier: &Path) -> Result<Self, String> {
        let texte = std::fs::read_to_string(dossier.join(DESCRIPTION))
            .map_err(|_| format!("{DESCRIPTION} manque dans ce dossier"))?;
        let id = nom_de(dossier).to_lowercase().replace(' ', "-");
        let e = Self::comprendre(&id, dossier, texte.trim_start_matches('\u{feff}'))?;
        for p in e.lances() {
            if !est_un_programme(Path::new(p)) {
                continue;
            }
            let chemin = dossier.join(p);
            match std::fs::symlink_metadata(&chemin) {
                Ok(m) if m.file_type().is_file() => {}
                Ok(_) => {
                    return Err(format!(
                        "« {p} » doit être un fichier ordinaire, pas un lien symbolique"
                    ));
                }
                Err(_) => return Err(format!("« {p} » manque dans ce dossier")),
            }
        }
        Ok(e)
    }

    fn lances(&self) -> impl Iterator<Item = &str> {
        let ordres = self.ordres.iter().map(|o| o.programme.as_str());
        ordres
            .chain(self.conversation.iter().map(|c| c.programme.as_str()))
            .chain(self.completion.iter().map(|c| c.programme.as_str()))
    }

    /// Vrai si l'IDE livre une autre version de cette extension.
    pub fn a_mettre_a_jour(&self) -> bool {
        let livrees = catalogue();
        let livree = livrees.iter().find(|e| e.id == self.id);
        livree.is_some_and(|e| e.auteur == self.auteur && e.version != self.version)
    }

    /// Les programmes qu'elle lance, pour le dire avant de l'installer.
    pub fn programmes(&self) -> String {
        let mut noms: Vec<&str> = self.lances().collect();
        noms.sort_unstable();
        noms.dedup();
        noms.join(", ")
    }

    /// Le logiciel dont elle a besoin et qui n'est pas là.
    pub fn manque(&self) -> Option<&Logiciel> {
        self.logiciel
            .as_ref()
            .filter(|l| trouver(&l.programme).is_none())
    }
}

fn textes(v: &Valeur, nom: &str) -> Vec<String> {
    let texte = |v: &Valeur| match v {
        Valeur::Texte(t) => Some(t.to_string()),
        _ => None,
    };
    champ_liste(v, nom).iter().filter_map(texte).collect()
}

/// Un seul nom : ni un chemin, ni un fichier d'un autre dossier.
fn nom_simple(programme: &str) -> Result<(), String> {
    let mut morceaux = Path::new(programme).components();
    let simple = matches!(
        (morceaux.next(), morceaux.next()),
        (Some(Component::Normal(_)), None)
    );
    match simple && !programme.contains(['/', '\\', ':']) {
        true => Ok(()),
        false => Err(format!("« {programme} » doit être un nom sans dossier")),
    }
}

fn lire_un_echange(v: &Valeur) -> Result<Echange, String> {
    let programme =
        champ_texte(v, "programme").ok_or("la conversation n'a pas de « programme »")?;
    nom_simple(&programme)?;
    let modes = champ_liste(v, "modes");
    let modes = modes.iter().filter_map(|m| {
        Some(Permis {
            nom: champ_texte(m, "nom")?,
            aide: champ_texte(m, "aide").unwrap_or_default(),
            arguments: textes(m, "arguments"),
        })
    });
    Ok(Echange {
        programme,
        arguments: textes(v, "arguments"),
        reprise: textes(v, "reprise"),
        modes: modes.collect(),
    })
}

fn lire_un_assistant(v: &Valeur) -> Result<Assistant, String> {
    let programme = champ_texte(v, "programme").ok_or("la complétion n'a pas de « programme »")?;
    nom_simple(&programme)?;
    Ok(Assistant {
        programme,
        arguments: textes(v, "arguments"),
    })
}

fn lire_un_ordre(v: &Valeur) -> Result<Ordre, String> {
    let nom = champ_texte(v, "nom").ok_or("une commande n'a pas de « nom »")?;
    let programme =
        champ_texte(v, "programme").ok_or(format!("« {nom} » n'a pas de « programme »"))?;
    nom_simple(&programme)?;
    let resultat = match champ_texte(v, "résultat").as_deref() {
        None | Some("sortie") => Resultat::Sortie,
        Some("remplacer") => Resultat::Remplacer,
        Some("terminal") => Resultat::Terminal,
        Some(r) => return Err(format!("résultat inconnu : « {r} »")),
    };
    let arguments = textes(v, "arguments");
    let question = arguments.iter().any(|a| a.contains("{question}"));
    Ok(Ordre {
        demande: question.then(|| champ_texte(v, "demande").unwrap_or("Votre réponse".into())),
        nom,
        programme,
        arguments,
        resultat,
    })
}

/// Les extensions livrées, installées ou non.
pub fn catalogue() -> Vec<Extension> {
    let lire = |(id, fichiers): &Fournie| {
        let texte = fichiers.iter().find(|f| f.0 == DESCRIPTION)?.1;
        Extension::comprendre(id, Path::new(""), texte).ok()
    };
    CATALOGUE.iter().filter_map(lire).collect()
}

/// Les extensions installées, puis les dossiers illisibles et leur raison.
pub fn installees(racine: &Path) -> (Vec<Extension>, Vec<String>) {
    let (mut bonnes, mut refus) = (Vec::new(), Vec::new());
    let entrees = std::fs::read_dir(racine).into_iter().flatten().flatten();
    for entree in entrees {
        // file_type() ne suit pas les liens symboliques, contrairement à is_dir().
        if !entree.file_type().is_ok_and(|sorte| sorte.is_dir()) {
            continue;
        }
        let d = entree.path();
        match Extension::lire(&d) {
            // Le nom du dossier, tel quel : c'est lui qu'il faudra retirer.
            Ok(e) => bonnes.push(Extension {
                id: nom_de(&d),
                ..e
            }),
            Err(raison) => refus.push(format!("{} : {raison}", nom_de(&d))),
        }
    }
    bonnes.sort_by_cached_key(|e| super::plat(&e.nom));
    (bonnes, refus)
}

/// Écrit une extension du catalogue.
pub fn installer(id: &str, racine: &Path) -> Result<(), String> {
    let (_, fichiers) = CATALOGUE
        .iter()
        .find(|c| c.0 == id)
        .ok_or("extension inconnue")?;
    placer(id, racine, |vers| {
        fichiers
            .iter()
            .try_for_each(|(nom, contenu)| std::fs::write(vers.join(nom), contenu))
    })
}

/// Remplace un fichier sans écrire à travers un lien symbolique ou un lien physique.
fn remplacer_fichier(dossier: &Path, nom: &str, contenu: &str) -> io::Result<()> {
    static NUMERO: AtomicUsize = AtomicUsize::new(0);
    const ESSAIS_MAX: usize = 128;

    for _ in 0..ESSAIS_MAX {
        let n = NUMERO.fetch_add(1, Ordering::Relaxed);
        let temporaire = dossier.join(format!(".feron-mise-a-jour-{}-{n}.tmp", std::process::id()));
        let mut fichier = match std::fs::OpenOptions::new()
            .write(true)
            .create_new(true)
            .open(&temporaire)
        {
            Ok(fichier) => fichier,
            Err(e) if e.kind() == io::ErrorKind::AlreadyExists => continue,
            Err(e) => return Err(e),
        };

        if let Err(e) = fichier.write_all(contenu.as_bytes()) {
            drop(fichier);
            let _ = std::fs::remove_file(&temporaire);
            return Err(e);
        }
        drop(fichier);

        let destination = dossier.join(nom);
        if let Err(e) = std::fs::rename(&temporaire, &destination) {
            let _ = std::fs::remove_file(&temporaire);
            return Err(e);
        }
        return Ok(());
    }

    Err(io::Error::new(
        io::ErrorKind::AlreadyExists,
        "trop de fichiers temporaires portent déjà ce nom",
    ))
}

/// Récrit une extension du catalogue déjà installée.
fn actualiser(id: &str, racine: &Path) -> Result<(), String> {
    let (_, fichiers) = CATALOGUE
        .iter()
        .find(|c| c.0 == id)
        .ok_or("extension inconnue")?;
    let dossier = racine.join(id);
    let metadata = std::fs::symlink_metadata(&dossier)
        .map_err(|e| format!("impossible de mettre à jour « {id} » ({e})"))?;
    if !metadata.file_type().is_dir() {
        return Err(format!(
            "impossible de mettre à jour « {id} » : le dossier d'extension n'est pas ordinaire"
        ));
    }

    fichiers
        .iter()
        .try_for_each(|(nom, contenu)| remplacer_fichier(&dossier, nom, contenu))
        .map_err(|e| format!("impossible de mettre à jour « {id} » ({e})"))
}

/// Copie une extension depuis un dossier de l'ordinateur.
pub fn copier(depuis: &Path, racine: &Path) -> Result<Extension, String> {
    let e = Extension::lire(depuis)?;
    let mut fichiers = Vec::new();
    let mut poids = 0;
    relever(depuis, Path::new(""), &mut fichiers, &mut poids)?;
    placer(&e.id, racine, |vers| {
        for f in &fichiers {
            let cible = vers.join(f);
            if let Some(parent) = cible.parent() {
                std::fs::create_dir_all(parent)?;
            }
            std::fs::copy(depuis.join(f), cible)?;
        }
        Ok(())
    })?;
    Ok(e)
}

/// Les fichiers d'un dossier, sans suivre les liens.
fn relever(
    racine: &Path,
    ici: &Path,
    trouves: &mut Vec<PathBuf>,
    poids: &mut u64,
) -> Result<(), String> {
    let illisible = |e: io::Error| format!("dossier illisible ({e})");
    for entree in std::fs::read_dir(racine.join(ici)).map_err(illisible)? {
        let entree = entree.map_err(illisible)?;
        let (nom, sorte) = (entree.file_name(), entree.file_type().map_err(illisible)?);
        if nom.to_string_lossy().starts_with('.') {
            continue;
        }
        let chemin = ici.join(&nom);
        if sorte.is_dir() {
            relever(racine, &chemin, trouves, poids)?;
        } else if sorte.is_file() {
            *poids += entree.metadata().map_err(illisible)?.len();
            trouves.push(chemin);
        }
        if trouves.len() > FICHIERS_MAX || *poids > POIDS_MAX {
            return Err("ce dossier est trop gros pour une extension".into());
        }
    }
    Ok(())
}

/// Remplit un dossier provisoire, puis lui donne son nom : une extension est
/// entière ou absente.
pub(super) fn placer(
    id: &str,
    racine: &Path,
    remplir: impl FnOnce(&Path) -> io::Result<()>,
) -> Result<(), String> {
    let vers = racine.join(id);
    if vers.exists() {
        return Err(format!("« {id} » est déjà installée"));
    }
    let provisoire = racine.join(format!(".{id}-{}", std::process::id()));
    let fait = std::fs::create_dir_all(&provisoire)
        .and_then(|()| remplir(&provisoire))
        .and_then(|()| std::fs::rename(&provisoire, &vers));
    fait.map_err(|e| {
        let _ = std::fs::remove_dir_all(&provisoire);
        format!("impossible d'installer « {id} » ({e})")
    })
}

/// Cherche un logiciel là où Windows cherche, puis là où les installateurs
/// posent les leurs avant que l'IDE ne soit relancé.
pub fn trouver(programme: &str) -> Option<PathBuf> {
    let chemins = std::env::var_os("PATH").unwrap_or_default();
    let sous = |variable: &str, suite: &str| {
        std::env::var_os(variable).map(|d| PathBuf::from(d).join(suite))
    };
    let connus = [
        sous("USERPROFILE", r".local\bin"),
        sous("LOCALAPPDATA", r"Microsoft\WinGet\Links"),
        sous("APPDATA", "npm"),
    ];
    // Sans droit de créer un lien, WinGet laisse le programme dans son paquet.
    let paquets = sous("LOCALAPPDATA", r"Microsoft\WinGet\Packages")
        .and_then(|d| std::fs::read_dir(d).ok())
        .into_iter()
        .flatten()
        .flatten()
        .map(|e| e.path());
    let suffixes: &[&str] = if cfg!(windows) {
        &["exe", "cmd", "bat"]
    } else {
        &[""]
    };
    std::env::split_paths(&chemins)
        .chain(connus.into_iter().flatten())
        .chain(paquets)
        .filter(|d| d.is_absolute())
        .flat_map(|d| suffixes.iter().map(move |s| (d.clone(), s)))
        .map(|(d, s)| match s.is_empty() {
            true => d.join(programme),
            false => d.join(format!("{programme}.{s}")),
        })
        // Les raccourcis du Microsoft Store ne se laissent pas suivre.
        .find(|f| f.symlink_metadata().is_ok_and(|m| !m.is_dir()))
}

/// Lance un programme dans une fenêtre à lui, que l'IDE ne ferme pas.
pub fn ouvrir_un_terminal(
    programme: &Path,
    arguments: &[String],
    dossier: &Path,
) -> Result<(), String> {
    sans_danger_pour_un_script(programme, arguments)?;
    // `conhost` ouvre une fenêtre et y branche le programme. Une console
    // neuve ne suffit pas : lancé d'un terminal, l'IDE lui donnerait le sien.
    let mut c = Command::new("conhost.exe");
    c.arg(programme).args(arguments);
    detacher(c, dossier).map_err(|e| format!("impossible d'ouvrir la fenêtre ({e})"))
}

/// Un script `.cmd` est lu par l'interpréteur de Windows, pour qui « & » ou
/// « % » sont des ordres. Rust protège les arguments d'un script qu'il lance,
/// pas ceux d'un script lancé par `conhost` : ces signes sont donc refusés.
pub(super) fn sans_danger_pour_un_script(
    programme: &Path,
    arguments: &[String],
) -> Result<(), String> {
    let script = programme.extension().is_some_and(|e| {
        let e = e.to_string_lossy();
        e.eq_ignore_ascii_case("cmd") || e.eq_ignore_ascii_case("bat")
    });
    let chemin = programme.display().to_string();
    let signe = std::iter::once(&chemin)
        .chain(arguments)
        .flat_map(|a| a.chars())
        .find(|c| "&|<>^%!\"\r\n".contains(*c));
    match signe.filter(|_| script) {
        Some('\r' | '\n') => Err("Ce programme ne peut pas recevoir plusieurs lignes".into()),
        Some(c) => Err(format!(
            "Ce programme ne peut pas recevoir « {c} », présent dans la demande ou dans un nom de fichier"
        )),
        None => Ok(()),
    }
}

/// `cmd` cherche d'abord un programme dans le dossier ouvert : un projet
/// piégé y mettrait le sien. Cette variable le lui interdit.
pub(super) const SANS_DOSSIER: (&str, &str) = ("NoDefaultCurrentDirectoryInExePath", "1");

/// Un dossier qui n'est pas celui du projet.
pub(super) fn dossier_neutre() -> PathBuf {
    let maison = std::env::var_os("USERPROFILE").map(PathBuf::from);
    maison
        .filter(|d| d.is_dir())
        .unwrap_or_else(std::env::temp_dir)
}

/// Lance l'installateur d'un logiciel, tel qu'il a été montré, dans une
/// fenêtre qui reste ouverte pour lire ce qu'il a dit.
fn ouvrir_l_installateur(mots: &[String], dossier: &Path) -> io::Result<()> {
    let mut c = Command::new("conhost.exe");
    c.args(["cmd.exe", "/k"]).args(mots);
    detacher(c, dossier)
}

fn detacher(mut c: Command, dossier: &Path) -> io::Result<()> {
    c.current_dir(dossier)
        .env(SANS_DOSSIER.0, SANS_DOSSIER.1)
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .spawn()
        .map(drop)
}

// ------------------------------------------------------------- Dans l'IDE

/// Ce qu'une question propose de faire.
#[derive(Clone, PartialEq, Debug)]
pub enum Promesse {
    /// Copier une extension venue d'un dossier.
    Copier(PathBuf),
    /// Lancer l'installateur du logiciel d'une extension.
    Logiciel(String),
    Retirer(String),
    /// Envoyer ce qui entoure le curseur à chaque pause.
    Souffler,
}

/// Un texte attendu d'une extension, et la place où il ira.
pub(super) struct Remplacement {
    cle: String,
    version: usize,
    debut: Place,
    fin: Place,
    recu: String,
}

impl Ide {
    /// Relit les extensions installées et l'état de leurs logiciels.
    pub(super) fn relire_les_extensions(&mut self) -> bool {
        let Some(racine) = &self.greffes else {
            return false;
        };
        let (extensions, refus) = installees(racine);
        let absents: Vec<String> = extensions
            .iter()
            .filter(|e| e.manque().is_some())
            .map(|e| e.id.clone())
            .collect();
        // Un thème garde sa place même si d'autres arrivent ou partent avant lui.
        let porte = self.habit().nom.to_string();
        let change =
            extensions != self.extensions || refus != self.refusees || absents != self.absents;
        (self.extensions, self.refusees, self.absents) = (extensions, refus, absents);
        if !self.porter(&porte) {
            self.theme = super::SOMBRE;
        }
        change
    }

    fn extension(&self, id: &str) -> Option<&Extension> {
        self.extensions.iter().find(|e| e.id == id)
    }

    pub(super) fn actualiser_l_extension(&mut self, id: &str) {
        let Some(racine) = self.greffes.clone() else {
            return;
        };
        let fait = actualiser(id, &racine);
        self.relire_les_extensions();
        self.dire(match fait {
            Ok(()) => "L'extension est à jour".into(),
            Err(raison) => raison,
        });
    }

    pub(super) fn installer_l_extension(&mut self, id: &str) {
        let Some(racine) = self.greffes.clone() else {
            return self.dire("Aucun dossier où garder les extensions");
        };
        match installer(id, &racine) {
            Ok(()) => {
                self.relire_les_extensions();
                let nom = self.extension(id).map(|e| e.nom.clone());
                self.dire(format!(
                    "L'extension « {} » est installée",
                    nom.unwrap_or_default()
                ));
                // Le panneau de conversation dit lui-même ce qui manque.
                if self.extension(id).is_some_and(|e| e.conversation.is_some()) {
                    self.causer(Some(id));
                } else if self.absents.iter().any(|a| a == id) {
                    self.proposer_le_logiciel(id);
                }
            }
            Err(raison) => self.dire(raison),
        }
    }

    /// Demande avant de copier une extension que l'IDE ne connaît pas.
    pub(super) fn proposer_le_dossier(&mut self, dossier: &Path) -> Result<(), String> {
        let e = Extension::lire(dossier)?;
        let detail = match e.programmes() {
            p if p.is_empty() => "Elle ne lance aucun programme.".into(),
            p => format!(
                "Ses commandes lancent : {p}. Une extension peut lire et changer vos fichiers : n'installez que celles dont vous connaissez l'auteur."
            ),
        };
        self.dialogue = Some(Dialogue::Promettre {
            titre: format!("Installer « {} » ?", e.nom),
            detail,
            commande: String::new(),
            oui: "Installer".into(),
            quoi: Promesse::Copier(dossier.into()),
        });
        Ok(())
    }

    pub(super) fn proposer_le_logiciel(&mut self, id: &str) {
        let Some(l) = self.extension(id).and_then(|e| e.logiciel.clone()) else {
            return;
        };
        let detail = match l.installer.is_empty() {
            true => format!("Installez-le depuis {}, puis revenez ici.", l.site),
            false => format!(
                "{} L'installation se fait dans une fenêtre à part, avec cette commande :",
                l.avertissement
            ),
        };
        self.dialogue = Some(Dialogue::Promettre {
            titre: format!("Installer {} ?", l.nom),
            detail,
            commande: l.installer.join(" "),
            oui: match l.installer.is_empty() {
                true => "Compris".into(),
                false => "Installer".into(),
            },
            quoi: Promesse::Logiciel(id.into()),
        });
    }

    pub(super) fn proposer_de_retirer(&mut self, id: &str) {
        let Some(e) = self.extension(id) else { return };
        let detail = match &e.logiciel {
            Some(l) => format!("Le logiciel {} reste sur l'ordinateur.", l.nom),
            None => "Son dossier ira à la corbeille.".into(),
        };
        self.dialogue = Some(Dialogue::Promettre {
            titre: format!("Retirer « {} » ?", e.nom),
            detail,
            commande: String::new(),
            oui: "Retirer".into(),
            quoi: Promesse::Retirer(id.into()),
        });
    }

    pub(super) fn tenir(&mut self, quoi: Promesse) {
        if quoi == Promesse::Souffler {
            return self.activer_le_souffleur();
        }
        let Some(racine) = self.greffes.clone() else {
            return;
        };
        let fait = match quoi {
            Promesse::Copier(depuis) => {
                copier(&depuis, &racine).map(|e| format!("L'extension « {} » est installée", e.nom))
            }
            Promesse::Retirer(id) => match self.extension(&id).cloned() {
                Some(e) => ecran::windows::corbeille(&e.dossier)
                    .map(|()| format!("L'extension « {} » est retirée", e.nom)),
                None => return,
            },
            Promesse::Logiciel(id) => {
                let l = self.extension(&id).and_then(|e| e.logiciel.clone());
                match l.filter(|l| !l.installer.is_empty()) {
                    Some(l) => ouvrir_l_installateur(&l.installer, &dossier_neutre())
                        .map(|()| "Suivez l'installation dans la fenêtre ouverte".into())
                        .map_err(|e| format!("impossible d'ouvrir la fenêtre ({e})")),
                    None => return,
                }
            }
            Promesse::Souffler => return,
        };
        self.relire_les_extensions();
        match fait {
            Ok(t) | Err(t) => self.dire(t),
        }
    }

    /// Une commande d'extension a été choisie : il manque peut-être une réponse.
    pub(super) fn choisir_l_ordre(&mut self, m: &mut Moteur, id: &str, n: usize) {
        let Some(e) = self.extension(id) else { return };
        if e.manque().is_some() {
            return self.proposer_le_logiciel(id);
        }
        match e.ordres.get(n).map(|o| o.demande.is_some()) {
            Some(true) => self.demander(Saisie::Question(id.into(), n), ""),
            Some(false) => {
                if let Err(raison) = self.lancer_l_ordre(m, id, n, "") {
                    self.dire(raison);
                }
            }
            None => {}
        }
    }

    pub(super) fn lancer_l_ordre(
        &mut self,
        m: &mut Moteur,
        id: &str,
        n: usize,
        question: &str,
    ) -> Result<(), String> {
        let (dossier, ordre) = self
            .extension(id)
            .and_then(|e| Some((e.dossier.clone(), e.ordres.get(n)?.clone())))
            .ok_or("cette extension n'est plus là")?;
        if ordre.demande.is_some() && question.trim().is_empty() {
            return Err("Écrivez d'abord votre demande".into());
        }
        let en_fenetre = ordre.resultat == Resultat::Terminal;
        if self.occupe() && !en_fenetre {
            return Err("Arrêtez d'abord ce qui est en cours".into());
        }
        let vise = self.onglet().map(|o| o.chemin.clone());
        let remplace = ordre.resultat == Resultat::Remplacer;
        if vise.is_none() && (ordre.veut("{texte}") || remplace) {
            return Err("Ouvrez d'abord un fichier".into());
        }
        // Les programmes lisent les fichiers sur le disque.
        if !self.enregistrer_tout() {
            return Err("Un fichier ne s'enregistre pas".into());
        }
        let choisi = self.texte_vise(m);
        let extrait = match ordre.veut("{texte}") {
            true => Some(deposer_le_texte(choisi.as_ref().map_or("", |c| &c.recu))?),
            false => None,
        };
        let ecrit = |c: Option<&Path>| c.map(|c| c.display().to_string()).unwrap_or_default();
        let arguments = ordre.arguments.iter().map(|a| {
            remplir(
                a,
                &[
                    ("question", question),
                    ("fichier", &ecrit(vise.as_deref())),
                    ("dossier", &ecrit(Some(&self.dossier))),
                    ("extension", &ecrit(Some(&dossier))),
                    ("texte", &ecrit(extrait.as_ref().map(|d| d.0.as_path()))),
                ],
            )
        });
        let mut arguments: Vec<String> = arguments.collect();
        let programme = match est_un_programme(Path::new(&ordre.programme)) {
            true => {
                arguments.insert(0, dossier.join(&ordre.programme).display().to_string());
                self.feron.clone()
            }
            false => trouver(&ordre.programme)
                .ok_or(format!("« {} » n'est pas installé", ordre.programme))?,
        };
        if en_fenetre {
            ouvrir_un_terminal(&programme, &arguments, &self.dossier)?;
            // Sa fenêtre vit sans l'IDE : le texte reste jusqu'à la fermeture.
            self.deposes.extend(extrait.map(|f| (f, true)));
            return Ok(());
        }
        let titre = match question.is_empty() {
            true => ordre.nom.clone(),
            false => format!("{} : {question}", ordre.nom),
        };
        let mots: Vec<&str> = arguments.iter().map(String::as_str).collect();
        // Un avertissement n'a pas à entrer dans le fichier : il reste à part.
        let c = match remplace {
            true => Commande::demander(&programme, &mots, &self.dossier, String::new()),
            false => Commande::lancer(&programme, &mots, &self.dossier),
        }
        .map_err(|e| format!("impossible de lancer « {} » ({e})", ordre.programme))?;
        if remplace {
            self.remplacement = choisi.map(|c| Remplacement {
                recu: String::new(),
                ..c
            });
            self.dire(format!("{}…", ordre.nom));
        } else {
            self.preparer_la_sortie(&titre);
        }
        self.deposes.extend(extrait.map(|f| (f, false)));
        self.commande = Some((c, ordre.nom));
        Ok(())
    }

    /// Le texte choisi, ou tout le fichier, et sa place.
    fn texte_vise(&self, m: &Moteur) -> Option<Remplacement> {
        let o = self.onglet()?;
        let d = m.documents.get(&o.cle)?;
        let (mut debut, mut fin) = d.choix();
        if debut == fin {
            let l = d.nombre_de_lignes() - 1;
            (debut, fin) = ((0, 0), (l, d.ligne(l).chars().count()));
        }
        Some(Remplacement {
            cle: o.cle.clone(),
            version: o.version,
            debut,
            fin,
            recu: d.extrait(debut, fin),
        })
    }

    /// Reçoit ce qu'écrit une commande dont le résultat remplace le texte.
    /// Faux si la commande en cours écrit dans la sortie.
    pub(super) fn recevoir_le_remplacement(
        &mut self,
        m: &mut Moteur,
        ecrit: &str,
        code: Option<i32>,
    ) -> bool {
        let Some(r) = &mut self.remplacement else {
            return false;
        };
        r.recu.push_str(ecrit);
        let Some(code) = code else { return true };
        let Some(r) = self.remplacement.take() else {
            return true;
        };
        let (fautes, nom) = match self.commande.take() {
            Some((c, nom)) => (c.fautes(), nom),
            None => Default::default(),
        };
        if code != 0 || r.recu.is_empty() {
            self.preparer_la_sortie(&nom);
            self.noter(&r.recu);
            self.noter(&fautes);
            if code == 0 {
                self.noter("Rien n'a été répondu : le texte n'est pas remplacé.");
            }
            self.noter(&format!("\n[{nom} : terminé, code {code}]\n"));
            return true;
        }
        let vise = self.onglets.iter().position(|o| o.cle == r.cle);
        match vise.filter(|i| self.onglets[*i].version == r.version) {
            Some(i) => {
                let mut neuf = r.recu.replace("\r\n", "\n");
                // `afficher` finit la dernière ligne ; le texte choisi, peut-être pas.
                if !(r.fin.1 == 0 && r.fin.0 > r.debut.0) && neuf.ends_with('\n') {
                    neuf.pop();
                }
                self.ecrire(m, i, |d| {
                    d.choisir(r.debut, r.fin);
                    d.ecrire(&neuf);
                });
                if !fautes.is_empty() {
                    self.preparer_la_sortie(&nom);
                    self.noter(&fautes);
                }
                self.dire(format!("{nom} : terminé"));
            }
            None => self.dire(format!(
                "{nom} : le texte a changé entre-temps, rien n'est remplacé"
            )),
        }
        true
    }
}

/// Met chaque valeur à la place de son nom entre accolades, en une lecture :
/// une question qui contient « {fichier} » reste telle quelle.
fn remplir(modele: &str, valeurs: &[(&str, &str)]) -> String {
    let mut ecrit = String::new();
    let mut reste = modele;
    while let Some(i) = reste.find('{') {
        ecrit.push_str(&reste[..i]);
        reste = &reste[i..];
        let trouve = valeurs.iter().find_map(|(nom, valeur)| {
            let suite = reste.strip_prefix('{')?.strip_prefix(nom)?;
            Some((*valeur, suite.strip_prefix('}')?))
        });
        match trouve {
            Some((valeur, suite)) => {
                ecrit.push_str(valeur);
                reste = suite;
            }
            None => {
                ecrit.push('{');
                reste = &reste[1..];
            }
        }
    }
    ecrit + reste
}

/// Un fichier provisoire, effacé dès qu'il ne sert plus.
pub(super) struct Depose(pub(super) PathBuf);

impl Drop for Depose {
    fn drop(&mut self) {
        let _ = std::fs::remove_file(&self.0);
    }
}

/// Écrit un nouveau fichier sans jamais suivre ni remplacer un fichier existant.
fn ecrire_temporaire(chemin: &Path, texte: &str) -> io::Result<()> {
    let mut options = std::fs::OpenOptions::new();
    options.write(true).create_new(true);
    // Le texte peut contenir du code privé : aucun autre compte local ne doit
    // pouvoir le lire dans le répertoire temporaire partagé.
    #[cfg(unix)]
    {
        use std::os::unix::fs::OpenOptionsExt;
        options.mode(0o600);
    }
    let mut fichier = options.open(chemin)?;
    if let Err(erreur) = fichier.write_all(texte.as_bytes()) {
        drop(fichier);
        let _ = std::fs::remove_file(chemin);
        return Err(erreur);
    }
    Ok(())
}

/// Met un texte dans un fichier provisoire, que le programme lira.
fn deposer_le_texte(texte: &str) -> Result<Depose, String> {
    static NUMERO: AtomicUsize = AtomicUsize::new(0);
    const ESSAIS_MAX: usize = 128;

    for _ in 0..ESSAIS_MAX {
        let n = NUMERO.fetch_add(1, Ordering::Relaxed);
        let nom = format!("feron-ide-texte-{}-{n}.txt", std::process::id());
        let chemin = std::env::temp_dir().join(nom);
        match ecrire_temporaire(&chemin, texte) {
            Ok(()) => return Ok(Depose(chemin)),
            Err(e) if e.kind() == io::ErrorKind::AlreadyExists => continue,
            Err(e) => return Err(format!("texte impossible à transmettre ({e})")),
        }
    }

    Err("impossible de créer un fichier temporaire : trop de noms sont déjà utilisés".into())
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::time::{SystemTime, UNIX_EPOCH};

    fn dossier_essai() -> PathBuf {
        let instant = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .expect("l'horloge doit être après l'époque Unix")
            .as_nanos();
        let dossier = std::env::temp_dir().join(format!(
            "feron-ide-extensions-test-{}-{instant}",
            std::process::id()
        ));
        std::fs::create_dir(&dossier).expect("le dossier d'essai doit être créé");
        dossier
    }

    #[test]
    fn un_fichier_temporaire_existant_n_est_jamais_ecrase() {
        let dossier = dossier_essai();
        let chemin = dossier.join("deja-la.txt");
        std::fs::write(&chemin, "contenu original").expect("le fichier d'essai doit être écrit");

        let erreur = ecrire_temporaire(&chemin, "contenu hostile")
            .expect_err("la création exclusive doit refuser le fichier existant");

        assert_eq!(erreur.kind(), io::ErrorKind::AlreadyExists);
        assert_eq!(
            std::fs::read_to_string(&chemin).expect("le fichier doit rester lisible"),
            "contenu original"
        );
        std::fs::remove_dir_all(dossier).expect("le dossier d'essai doit être retiré");
    }

    #[cfg(unix)]
    #[test]
    fn remplacer_fichier_detache_un_lien_physique() {
        let dossier = dossier_essai();
        let cible = dossier.join("cible.txt");
        let destination = dossier.join("copie.txt");
        std::fs::write(&cible, "contenu original").expect("la cible doit être écrite");
        std::fs::hard_link(&cible, &destination).expect("le lien physique doit être créé");

        remplacer_fichier(&dossier, "copie.txt", "nouveau contenu")
            .expect("le remplacement atomique doit réussir");

        assert_eq!(
            std::fs::read_to_string(&cible).expect("la cible doit rester lisible"),
            "contenu original"
        );
        assert_eq!(
            std::fs::read_to_string(&destination).expect("le nouveau fichier doit être lisible"),
            "nouveau contenu"
        );
        std::fs::remove_dir_all(dossier).expect("le dossier d'essai doit être retiré");
    }

    #[cfg(unix)]
    #[test]
    fn actualiser_remplace_un_lien_symbolique_sans_ecrire_dans_sa_cible() {
        use std::os::unix::fs::symlink;

        let parent = dossier_essai();
        let racine = parent.join("extensions");
        let dossier = racine.join("compter-les-mots");
        let cible = parent.join("cible.json");
        std::fs::create_dir_all(&dossier).expect("le dossier de l'extension doit être créé");
        std::fs::write(&cible, "contenu extérieur").expect("le fichier extérieur doit être écrit");
        symlink(&cible, dossier.join(DESCRIPTION)).expect("le lien symbolique doit être créé");
        std::fs::write(dossier.join("compter.fe"), "ancien programme")
            .expect("l'ancien programme doit être écrit");

        actualiser("compter-les-mots", &racine)
            .expect("la mise à jour doit remplacer le lien, pas suivre sa cible");

        assert_eq!(
            std::fs::read_to_string(&cible).expect("la cible extérieure doit rester lisible"),
            "contenu extérieur"
        );
        let description = dossier.join(DESCRIPTION);
        assert!(
            std::fs::symlink_metadata(&description)
                .expect("la nouvelle description doit exister")
                .file_type()
                .is_file(),
            "le lien doit avoir été remplacé par un fichier ordinaire"
        );
        let contenu_attendu = CATALOGUE
            .iter()
            .find(|(id, _)| *id == "compter-les-mots")
            .expect("l'extension doit être dans le catalogue")
            .1
            .iter()
            .find(|(nom, _)| *nom == DESCRIPTION)
            .expect("la description doit être dans le catalogue")
            .1;
        assert_eq!(
            std::fs::read_to_string(description)
                .expect("la description mise à jour doit être lisible"),
            contenu_attendu
        );
        std::fs::remove_dir_all(parent).expect("le dossier d'essai doit être retiré");
    }

    #[cfg(unix)]
    #[test]
    fn actualiser_refuse_un_dossier_d_extension_symbolique() {
        use std::os::unix::fs::symlink;

        let parent = dossier_essai();
        let racine = parent.join("extensions");
        let cible = parent.join("extension-exterieure");
        std::fs::create_dir(&racine).expect("le dossier des extensions doit être créé");
        std::fs::create_dir(&cible).expect("le dossier extérieur doit être créé");
        std::fs::write(cible.join(DESCRIPTION), "contenu extérieur")
            .expect("la description extérieure doit être écrite");
        symlink(&cible, racine.join("compter-les-mots"))
            .expect("le lien vers le dossier extérieur doit être créé");

        let erreur = actualiser("compter-les-mots", &racine)
            .expect_err("un dossier d'extension symbolique doit être refusé");

        assert!(erreur.contains("n'est pas ordinaire"), "{erreur}");
        assert_eq!(
            std::fs::read_to_string(cible.join(DESCRIPTION))
                .expect("la description extérieure doit rester lisible"),
            "contenu extérieur"
        );
        std::fs::remove_dir_all(parent).expect("le dossier d'essai doit être retiré");
    }

    #[cfg(unix)]
    #[test]
    fn une_extension_refuse_un_script_symbolique_exterieur() {
        use std::os::unix::fs::symlink;

        let parent = dossier_essai();
        let extension = parent.join("extension");
        std::fs::create_dir(&extension).expect("le dossier d'extension doit être créé");
        let cible = parent.join("exterieur.fe");
        let script = extension.join("lancer.fe");
        std::fs::write(&cible, "afficher(\"hors extension\")")
            .expect("le script extérieur doit être écrit");
        symlink(&cible, &script).expect("le lien vers le script extérieur doit être créé");
        std::fs::write(
            extension.join(DESCRIPTION),
            r#"{"nom":"Extension de test","commandes":[{"nom":"Lancer","programme":"lancer.fe"}]}"#,
        )
        .expect("la description de l'extension doit être écrite");

        let erreur = Extension::lire(&extension)
            .expect_err("un script qui est un lien symbolique doit être refusé");

        assert!(erreur.contains("fichier ordinaire"), "{erreur}");
        std::fs::remove_dir_all(parent).expect("le dossier d'essai doit être retiré");
    }

    #[cfg(unix)]
    #[test]
    fn installees_ne_suit_pas_les_liens_symboliques_de_dossiers() {
        use std::os::unix::fs::symlink;

        let parent = dossier_essai();
        let racine = parent.join("extensions");
        let extension = parent.join("extension-exterieure");
        std::fs::create_dir(&racine).expect("le dossier des extensions doit être créé");
        std::fs::create_dir(&extension).expect("le dossier extérieur doit être créé");
        std::fs::write(extension.join("lancer.fe"), "")
            .expect("le programme de l'extension doit être créé");
        std::fs::write(
            extension.join(DESCRIPTION),
            r#"{"nom":"Extension extérieure","commandes":[{"nom":"Lancer","programme":"lancer.fe"}]}"#,
        )
        .expect("la description de l'extension doit être créée");
        symlink(&extension, racine.join("extension-liee"))
            .expect("le lien vers le dossier extérieur doit être créé");

        let (bonnes, refusees) = installees(&racine);

        assert!(
            bonnes.is_empty(),
            "un dossier symbolique ne doit pas être reconnu comme extension installée"
        );
        assert!(refusees.is_empty());
        std::fs::remove_dir_all(parent).expect("le dossier d'essai doit être retiré");
    }

    #[cfg(unix)]
    #[test]
    fn un_lien_symbolique_existant_n_est_pas_suivi() {
        use std::os::unix::fs::symlink;

        let dossier = dossier_essai();
        let cible = dossier.join("cible.txt");
        let lien = dossier.join("lien.txt");
        std::fs::write(&cible, "contenu original").expect("la cible doit être écrite");
        symlink(&cible, &lien).expect("le lien symbolique doit être créé");

        let erreur = ecrire_temporaire(&lien, "contenu hostile")
            .expect_err("la création exclusive doit refuser le lien existant");

        assert_eq!(erreur.kind(), io::ErrorKind::AlreadyExists);
        assert_eq!(
            std::fs::read_to_string(&cible).expect("la cible doit rester lisible"),
            "contenu original"
        );
        std::fs::remove_dir_all(dossier).expect("le dossier d'essai doit être retiré");
    }

    #[cfg(unix)]
    #[test]
    fn le_fichier_temporaire_est_prive() {
        use std::os::unix::fs::PermissionsExt;

        let dossier = dossier_essai();
        let chemin = dossier.join("prive.txt");
        ecrire_temporaire(&chemin, "texte privé").expect("le fichier privé doit être créé");

        let mode = std::fs::metadata(&chemin)
            .expect("les métadonnées doivent être accessibles")
            .permissions()
            .mode()
            & 0o777;
        assert_eq!(
            mode, 0o600,
            "seul le propriétaire doit avoir accès au fichier"
        );

        std::fs::remove_dir_all(dossier).expect("le dossier d'essai doit être retiré");
    }

    #[test]
    fn le_texte_depose_est_lisible_puis_supprime() {
        let fichier = deposer_le_texte("texte transmis à l'extension")
            .expect("le fichier temporaire doit être créé");
        let chemin = fichier.0.clone();

        assert_eq!(
            std::fs::read_to_string(&chemin).expect("le texte doit être lisible"),
            "texte transmis à l'extension"
        );

        drop(fichier);
        assert!(
            !chemin.exists(),
            "le fichier doit disparaître à la fin de son usage"
        );
    }
}
