//! Bibliothèques écrites dans un autre langage que Feron ou Python :
//! `importer lodash depuis javascript`.
//!
//! Le langage tourne dans son propre programme, que Feron lance au premier
//! import. Un petit hôte, écrit dans ce langage, y charge les bibliothèques et
//! répond aux demandes. Les nombres, les textes, les listes et les
//! dictionnaires sont copiés ; tout autre objet reste chez lui, et Feron s'en
//! sert à distance, à travers [`Pont`]. Une bibliothèque qui s'effondre
//! n'emporte donc pas Feron avec elle.

mod protocole;

use crate::ast::{OpBinaire, OpComparaison, OpUnaire};
use crate::erreurs::{Erreur, Genre};
use crate::eval::{Donnees, Evaluateur};
use crate::internes::Interne;
use crate::monde::{Module, Monde, Nommee, Pont};
use crate::valeurs::{Externe, Forme, Resultat, Table, Valeur};
use protocole::{coder, Lecture};
use std::any::Any;
use std::cell::{Cell, RefCell};
use std::fmt::Write as _;
use std::io::{BufRead, BufReader, Write as _};
use std::path::{Path, PathBuf};
use std::process::{Child, ChildStdin, ChildStdout, Command, Stdio};
use std::rc::{Rc, Weak};
use std::sync::OnceLock;

/// Python du projet, qui charge les bibliothèques C.
pub static PYTHON: OnceLock<fn(&Path) -> Option<PathBuf>> = OnceLock::new();

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Langage {
    JavaScript,
    Java,
    Php,
    Ruby,
    CSharp,
    C,
}

impl Langage {
    /// Le langage, le module qui l'ouvre, son nom écrit en entier.
    pub const TOUS: [(Langage, &'static str, &'static str); 6] = [
        (Langage::JavaScript, "javascript", "JavaScript"),
        (Langage::Java, "java", "Java"),
        (Langage::Php, "php", "PHP"),
        (Langage::Ruby, "ruby", "Ruby"),
        (Langage::CSharp, "csharp", "C#"),
        (Langage::C, "c", "C"),
    ];

    /// `java.util` : le langage, puis ce qui suit.
    pub fn de_module(chemin: &str) -> Option<(Langage, &str)> {
        let (premier, reste) = chemin.split_once('.').unwrap_or((chemin, ""));
        let trouve = Self::TOUS.iter().find(|(_, module, _)| *module == premier);
        trouve.map(|(langage, ..)| (*langage, reste))
    }

    /// Comme [`Self::de_module`], sauf si le projet a un module Python de ce nom.
    pub fn du_module<'c>(chemin: &'c str, racine: Option<&Path>) -> Option<(Langage, &'c str)> {
        let trouve = Self::de_module(chemin)?;
        let premier = chemin.split('.').next().unwrap_or(chemin);
        let base = racine.unwrap_or(Path::new("")).join(premier);
        let local = base.with_extension("py").is_file() || base.join("__init__.py").is_file();
        (!local).then_some(trouve)
    }

    pub fn nom(self) -> &'static str {
        let trouve = Self::TOUS.iter().find(|(langage, ..)| *langage == self);
        trouve.map_or("", |(.., nom)| nom)
    }

    /// Variable d'environnement qui choisit le programme à lancer.
    fn variable(self) -> &'static str {
        match self {
            Self::JavaScript => "FERON_JAVASCRIPT",
            Self::Java => "FERON_JAVA",
            Self::Php => "FERON_PHP",
            Self::Ruby => "FERON_RUBY",
            Self::CSharp => "FERON_CSHARP",
            Self::C => "FERON_PYTHON",
        }
    }

    fn aide(self) -> &'static str {
        match self {
            Self::JavaScript => "installez Node.js depuis https://nodejs.org",
            Self::Java => "installez un JDK 11 ou plus récent, par exemple depuis https://adoptium.net",
            Self::Php => "installez PHP 8 depuis https://www.php.net",
            Self::Ruby => "installez Ruby depuis https://www.ruby-lang.org",
            Self::CSharp => "installez PowerShell 7 depuis https://learn.microsoft.com/powershell ; Windows l'a déjà",
            Self::C => "les bibliothèques C passent par Python ; tapez « feron python » pour savoir comment l'installer",
        }
    }

    /// Programmes à essayer, dans l'ordre.
    fn programmes(self, racine: &Path) -> Vec<PathBuf> {
        if let Some(choisi) = std::env::var_os(self.variable()).filter(|v| !v.is_empty()) {
            return vec![choisi.into()];
        }
        let noms: &[&str] = match self {
            Self::JavaScript => &["node"],
            Self::Java => &["java"],
            Self::Php => &["php"],
            Self::Ruby => &["ruby"],
            Self::CSharp if cfg!(windows) => &["pwsh", "powershell"],
            Self::CSharp => &["pwsh"],
            Self::C if cfg!(windows) => &["python"],
            Self::C => &["python3", "python"],
        };
        let mut programmes: Vec<PathBuf> = Vec::new();
        if self == Self::Java {
            if let Some(dossier) = std::env::var_os("JAVA_HOME").filter(|v| !v.is_empty()) {
                let nom = if cfg!(windows) { "java.exe" } else { "java" };
                programmes.push(Path::new(&dossier).join("bin").join(nom));
            }
        }
        if self == Self::C {
            programmes.extend(PYTHON.get().and_then(|trouver| trouver(racine)));
        }
        programmes.extend(noms.iter().map(PathBuf::from));
        programmes
    }

    /// Commande qui lance l'hôte. Java et C# veulent un fichier : il est écrit
    /// dans `dossier`, effacé dès que l'hôte a répondu.
    fn commande(
        self,
        programme: &Path,
        racine: &Path,
        dossier: &mut Option<PathBuf>,
    ) -> std::io::Result<Command> {
        let mut c = Command::new(programme);
        match self {
            Self::JavaScript => {
                c.args(["-e", include_str!("hotes/hote.js"), "--"]);
            }
            Self::Php => {
                // Le texte commence par « <?php », que -r ne veut pas.
                let hote = include_str!("hotes/hote.php").trim_start_matches("<?php");
                c.args(["-d", "display_errors=stderr", "-r", hote, "--"]);
            }
            Self::Ruby => {
                c.args(["-e", include_str!("hotes/hote.rb"), "--"]);
            }
            Self::C => {
                c.args(["-c", include_str!("hotes/hote.py")]);
            }
            Self::Java => {
                let fichier = ecrire_hote(dossier, "Hote.java", include_str!("hotes/Hote.java"))?;
                c.args(["-Dfile.encoding=UTF-8", "-cp"]);
                c.arg(archives_java(racine)).arg(fichier);
            }
            Self::CSharp => {
                let fichier = ecrire_hote(dossier, "Hote.cs", include_str!("hotes/Hote.cs"))?;
                // Le chemin passe par l'environnement : rien n'est à protéger.
                c.env("FERON_HOTE", fichier);
                c.args(["-NoLogo", "-NoProfile", "-NonInteractive"]);
                c.args(["-InputFormat", "None", "-Command"]);
                c.arg("$ErrorActionPreference='Stop'; Add-Type -TypeDefinition ([IO.File]::ReadAllText($env:FERON_HOTE)); [Hote]::Lancer($env:FERON_RACINE)");
            }
        }
        if !matches!(self, Self::CSharp) {
            c.arg(racine);
        }
        c.env("FERON_RACINE", racine);
        Ok(c)
    }
}

/// Écrit l'hôte dans un dossier neuf, que ce programme vient de créer.
fn ecrire_hote(place: &mut Option<PathBuf>, nom: &str, texte: &str) -> std::io::Result<PathBuf> {
    let instant = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH);
    let instant = instant.map_or(0, |d| d.as_nanos());
    let dossier = std::env::temp_dir().join(format!("feron-{}-{instant}", std::process::id()));
    std::fs::create_dir(&dossier)?;
    let fichier = dossier.join(nom);
    *place = Some(dossier);
    std::fs::write(&fichier, texte)?;
    Ok(fichier)
}

/// Dossier `bibliotheques/nom` du projet qui contient `racine`.
pub fn dossier_du_langage(racine: &Path, nom: &str) -> Option<PathBuf> {
    let dossiers = racine
        .ancestors()
        .map(|d| d.join("bibliotheques").join(nom));
    dossiers.into_iter().find(|d| d.is_dir())
}

fn archives_java(racine: &Path) -> std::ffi::OsString {
    let mut chemins = vec![racine.to_path_buf()];
    if let Some(dossier) = dossier_du_langage(racine, "java") {
        chemins.push(dossier.join("*"));
    }
    std::env::join_paths(&chemins).unwrap_or_else(|_| racine.into())
}

struct Lien {
    enfant: Child,
    entree: ChildStdin,
    sortie: BufReader<ChildStdout>,
}

/// Un langage en marche, et ce que Feron et lui se sont prêté.
pub struct Hote {
    pub langage: Langage,
    moi: Weak<Hote>,
    monde: Weak<Monde>,
    lien: RefCell<Option<Lien>>,
    /// Objets dont Feron ne se sert plus ; l'hôte l'apprend à la demande suivante.
    rendus: RefCell<Vec<i64>>,
    /// Fonctions de Feron connues de l'hôte, par leur rang.
    pretees: RefCell<Vec<Valeur>>,
    /// Erreurs de Feron qui traversent l'hôte pour revenir telles quelles.
    #[allow(clippy::vec_box, reason = "une erreur circule toujours dans sa boîte")]
    erreurs: RefCell<Vec<Box<Erreur>>>,
    /// Demandes en cours, les unes dans les autres.
    niveau: Cell<usize>,
}

/// Objet resté chez l'hôte. Le numéro 0 désigne le langage lui-même.
pub struct Lointain {
    hote: Rc<Hote>,
    numero: i64,
    genre: String,
}

impl Externe for Lointain {
    fn en_tout(&self) -> &dyn Any {
        self
    }

    fn adresse(&self) -> *const () {
        // Deux références au même objet ont le même numéro. L'adresse obtenue
        // ne sert qu'à comparer ; celle de l'hôte sépare les langages.
        let hote = Rc::as_ptr(&self.hote) as usize;
        hote.wrapping_add((self.numero as usize).wrapping_mul(1 << 20) | 1) as *const ()
    }

    fn nom_type(&self) -> String {
        self.genre.clone()
    }

    fn texte(&self) -> String {
        format!("<{} de {}>", self.genre, self.hote.langage.nom())
    }

    fn pont(&self) -> Option<Rc<dyn Pont>> {
        Some(self.hote.clone())
    }
}

impl Drop for Lointain {
    fn drop(&mut self) {
        if self.numero != 0 {
            if let Ok(mut rendus) = self.hote.rendus.try_borrow_mut() {
                rendus.push(self.numero);
            }
        }
    }
}

impl Hote {
    /// Lance l'hôte et attend qu'il se présente.
    pub fn lancer(langage: Langage, monde: &Rc<Monde>) -> Resultat<Rc<Self>> {
        let ici = monde.racine.clone().unwrap_or_default();
        let racine = std::path::absolute(if ici.as_os_str().is_empty() {
            Path::new(".")
        } else {
            &ici
        })
        .unwrap_or(ici);
        let programmes = langage.programmes(&racine);
        let mut refus = None;
        for programme in &programmes {
            let mut dossier = None;
            let fait = Self::essayer(langage, monde, programme, &racine, &mut dossier);
            if let Some(dossier) = dossier {
                let _ = std::fs::remove_dir_all(dossier);
            }
            match fait {
                Ok(Some(hote)) => return Ok(hote),
                Ok(None) => {}
                Err(erreur) => refus = refus.or(Some(erreur)),
            }
        }
        Err(refus.unwrap_or_else(|| {
            let nom = langage.nom();
            let message = format!("{nom} est introuvable sur cet ordinateur");
            Erreur::ailleurs(Genre::Import, message)
                .avec_aide(langage.aide())
                .into()
        }))
    }

    /// `None` si ce programme n'existe pas.
    fn essayer(
        langage: Langage,
        monde: &Rc<Monde>,
        programme: &Path,
        racine: &Path,
        dossier: &mut Option<PathBuf>,
    ) -> Resultat<Option<Rc<Self>>> {
        let nom = langage.nom();
        let echec = |cause: std::io::Error| {
            Erreur::ailleurs(
                Genre::Import,
                format!("impossible de lancer {nom} ({cause})"),
            )
            .avec_aide(langage.aide())
        };
        let mut commande = langage
            .commande(programme, racine, dossier)
            .map_err(echec)?;
        let lance = commande
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .spawn();
        let mut enfant = match lance {
            Ok(enfant) => enfant,
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => return Ok(None),
            Err(e) => return Err(echec(e).into()),
        };
        let (Some(entree), Some(sortie)) = (enfant.stdin.take(), enfant.stdout.take()) else {
            return Ok(None);
        };
        let hote = Rc::new_cyclic(|moi| Self {
            langage,
            moi: moi.clone(),
            monde: Rc::downgrade(monde),
            lien: RefCell::new(Some(Lien {
                enfant,
                entree,
                sortie: BufReader::new(sortie),
            })),
            rendus: RefCell::default(),
            pretees: RefCell::default(),
            erreurs: RefCell::default(),
            niveau: Cell::new(0),
        });
        hote.demander("bonjour", &[]).map_err(|e| {
            Erreur::ailleurs(
                Genre::Import,
                format!("{nom} n'a pas démarré : {}", e.message),
            )
            .avec_aide(langage.aide())
        })?;
        Ok(Some(hote))
    }

    /// Le langage lui-même : ses noms, et `charger`.
    pub fn racine(&self) -> Option<Valeur> {
        self.objet(0, "module".into())
    }

    fn objet(&self, numero: i64, genre: String) -> Option<Valeur> {
        Some(Valeur::externe(Lointain {
            hote: self.moi.upgrade()?,
            numero,
            genre,
        }))
    }

    /// Ferme le programme. Les fonctions prêtées retenaient leur module.
    pub fn fermer(&self) {
        drop(self.pretees.take());
        if let Some(mut lien) = self.lien.take() {
            drop(lien.entree);
            // Une bibliothèque peut garder son programme en vie.
            let _ = lien.enfant.kill();
            let _ = lien.enfant.wait();
        }
    }

    fn preter(&self, f: &Valeur) -> usize {
        let mut pretees = self.pretees.borrow_mut();
        let connue = pretees.iter().position(|p| p.est_le_meme(f));
        connue.unwrap_or_else(|| {
            pretees.push(f.clone());
            pretees.len() - 1
        })
    }

    fn pretee(&self, rang: usize) -> Option<Valeur> {
        self.pretees.borrow().get(rang).cloned()
    }

    fn python(&self) -> Option<Rc<dyn Pont>> {
        self.monde.upgrade()?.pont.clone()
    }

    fn montrer(&self, texte: &str) -> Resultat<()> {
        let Some(monde) = self.monde.upgrade() else {
            return Ok(());
        };
        if let Some(pont) = &monde.pont {
            return pont.ecrire(texte);
        }
        let fait = monde.sortie.borrow_mut().write_all(texte.as_bytes());
        fait.map_err(|cause| {
            let message = format!("impossible d'écrire le résultat ({cause})");
            Erreur::ailleurs(Genre::Sortie, message).into()
        })
    }

    fn arrete(&self) -> Box<Erreur> {
        let nom = self.langage.nom();
        let code = self.lien.borrow_mut().take().and_then(|mut lien| {
            drop(lien.entree);
            lien.enfant.wait().ok()?.code()
        });
        let message = match code {
            Some(code) => format!("{nom} s'est arrêté en cours de route (code {code})"),
            None => format!("{nom} s'est arrêté en cours de route"),
        };
        Erreur::ailleurs(Genre::Langage, message).into()
    }

    fn envoyer(&self, mut message: String) -> Resultat<()> {
        message.push('\n');
        let envoye = match self.lien.borrow_mut().as_mut() {
            Some(lien) => {
                let ecrit = lien.entree.write_all(message.as_bytes());
                ecrit.and_then(|()| lien.entree.flush()).is_ok()
            }
            None => false,
        };
        match envoye {
            true => Ok(()),
            false => Err(self.arrete()),
        }
    }

    /// Le message suivant. Ce qu'une bibliothèque écrit d'elle-même sur sa
    /// sortie va à l'écran.
    fn recevoir(&self) -> Resultat<Vec<Valeur>> {
        const MARQUE: &[u8] = b"\x01F";
        loop {
            let mut ligne = Vec::new();
            let lus = match self.lien.borrow_mut().as_mut() {
                Some(lien) => lien.sortie.read_until(b'\n', &mut ligne).unwrap_or(0),
                None => 0,
            };
            if lus == 0 {
                return Err(self.arrete());
            }
            let place = ligne.windows(MARQUE.len()).position(|f| f == MARQUE);
            let avant = &ligne[..place.unwrap_or(ligne.len())];
            if !avant.is_empty() {
                self.montrer(&String::from_utf8_lossy(avant).replace("\r\n", "\n"))?;
            }
            let Some(place) = place else { continue };
            let lue = Lecture::nouvelle(self, &ligne[place + MARQUE.len()..]).valeur(0);
            return match lue {
                Some(Valeur::Liste(l)) => Ok(l.0.take()),
                _ => {
                    let nom = self.langage.nom();
                    let message = format!("la réponse de {nom} est illisible");
                    Err(Erreur::ailleurs(Genre::Langage, message).into())
                }
            };
        }
    }

    /// Envoie une demande et sert l'hôte jusqu'à sa réponse.
    fn demander(&self, quoi: &str, valeurs: &[Valeur]) -> Resultat<Valeur> {
        let mut message = String::new();
        let _ = write!(message, "l{};", valeurs.len() + 2);
        protocole::texte(quoi, &mut message);
        // Écrit avant de rendre les numéros : une valeur refusée les garde.
        let mut suite = String::new();
        for v in valeurs {
            coder(self, v, &mut suite, 0)?;
        }
        let rendus = self.rendus.take();
        let _ = write!(message, "l{};", rendus.len());
        for numero in rendus {
            let _ = write!(message, "i{numero};");
        }
        message.push_str(&suite);
        if let Some(monde) = self.monde.upgrade() {
            // L'autre langage peut écrire ou attendre longtemps.
            match &monde.pont {
                Some(pont) => pont.vider()?,
                None => drop(monde.sortie.borrow_mut().flush()),
            }
        }
        self.envoyer(message)?;
        self.niveau.set(self.niveau.get() + 1);
        let reponse = self.servir();
        self.niveau.set(self.niveau.get() - 1);
        if self.niveau.get() == 0 {
            self.erreurs.borrow_mut().clear();
        }
        reponse
    }

    fn servir(&self) -> Resultat<Valeur> {
        loop {
            let message = self.recevoir()?;
            let mot = match message.first() {
                Some(Valeur::Texte(mot)) => mot.to_string(),
                _ => String::new(),
            };
            match (mot.as_str(), &message[..]) {
                ("rendu", [_, v]) => {
                    // `quitter` et Ctrl+C ne se laissent pas rattraper par
                    // l'autre langage.
                    let mut erreurs = self.erreurs.borrow_mut();
                    let arret = erreurs.iter().position(|e| e.genre == Genre::Interruption);
                    return match arret {
                        Some(place) => Err(erreurs.remove(place)),
                        None => Ok(v.clone()),
                    };
                }
                ("faute", [_, genre, texte, origine, objet]) => {
                    return Err(self.faute(genre, texte, origine, objet));
                }
                ("ecrit", [_, Valeur::Texte(t)]) => self.montrer(t)?,
                ("appel", [_, f, Valeur::Liste(l)]) => {
                    let positions = l.0.borrow().clone();
                    let mut reponse = String::from("l2;");
                    protocole::texte("rendu", &mut reponse);
                    let fait = self
                        .rappeler(f, positions)
                        .and_then(|v| coder(self, &v, &mut reponse, 0));
                    if let Err(erreur) = fait {
                        reponse = String::from("l3;");
                        protocole::texte("faute", &mut reponse);
                        protocole::texte(&erreur.message, &mut reponse);
                        let mut erreurs = self.erreurs.borrow_mut();
                        erreurs.push(erreur);
                        let _ = write!(reponse, "i{};", erreurs.len() - 1);
                    }
                    self.envoyer(reponse)?;
                }
                _ => {
                    let nom = self.langage.nom();
                    let message = format!("{nom} a envoyé un message inconnu");
                    return Err(Erreur::ailleurs(Genre::Langage, message).into());
                }
            }
        }
    }

    fn faute(
        &self,
        genre: &Valeur,
        texte: &Valeur,
        origine: &Valeur,
        objet: &Valeur,
    ) -> Box<Erreur> {
        // L'erreur vient de Feron et n'a fait que passer.
        if let Valeur::Entier(rang) = origine {
            let erreurs = self.erreurs.borrow();
            if let Some(erreur) = usize::try_from(*rang).ok().and_then(|r| erreurs.get(r)) {
                return erreur.clone();
            }
        }
        let lire = |v: &Valeur| match v {
            Valeur::Texte(t) => t.to_string(),
            _ => String::new(),
        };
        let (genre, texte) = (lire(genre), lire(texte));
        let connu = match genre.as_str() {
            "import" => Genre::Import,
            "attribut" => Genre::Attribut,
            "acces" => Genre::Acces,
            "type" => Genre::Type,
            _ => Genre::Langage,
        };
        let message = match connu {
            Genre::Langage => format!("{} signale {genre} : {texte}", self.langage.nom()),
            _ => texte,
        };
        let erreur = Erreur::ailleurs(connu, message);
        match objet {
            Valeur::Rien => erreur.into(),
            objet => erreur.avec_exception(objet.clone(), None).into(),
        }
    }

    fn rappeler(&self, f: &Valeur, positions: Vec<Valeur>) -> Resultat<Valeur> {
        let module: Option<Rc<Module>> = self.monde.upgrade().map(|monde| {
            let principal = monde.principal.borrow().upgrade();
            principal.unwrap_or_else(|| monde.module("__main__"))
        });
        match module {
            Some(module) => Evaluateur::rappeler(f, &module, Donnees::simples(positions)),
            None => Err(Erreur::ailleurs(Genre::Interruption, "le programme est terminé").into()),
        }
    }

    fn sans(&self, quoi: &str) -> Box<Erreur> {
        let message = format!("{quoi} ne s'emploie pas avec {}", self.langage.nom());
        Erreur::ailleurs(Genre::Type, message).into()
    }
}

fn en_vrai(v: &Valeur) -> bool {
    v.est_vrai() == Some(true)
}

fn en_dictionnaire(nommes: &[Nommee]) -> Resultat<Valeur> {
    let mut dico = crate::dico::Dico::default();
    let ici = crate::erreurs::Etendue::nouvelle(0, 0, 0);
    for (nom, valeur) in nommes {
        let nom = Valeur::texte(&**nom);
        dico.inserer(crate::operations::cle(&nom, ici)?, nom, valeur.clone());
    }
    Ok(Valeur::dictionnaire(dico))
}

impl Pont for Hote {
    fn est_python(&self) -> bool {
        false
    }

    fn accepte(&self, f: Interne) -> bool {
        matches!(
            f,
            Interne::Longueur | Interne::Attendre | Interne::Dictionnaire | Interne::EstUn
        )
    }

    fn preparer(&self, _: &Rc<Module>, _: Option<&Path>) -> Resultat<()> {
        Ok(())
    }

    fn vider(&self) -> Resultat<()> {
        Ok(())
    }

    fn montrer_trace(&self, _: &Erreur) {}

    fn ecrire(&self, texte: &str) -> Resultat<()> {
        self.montrer(texte)
    }

    fn demander(&self, _: &str) -> Resultat<String> {
        Err(self.sans("demander()"))
    }

    fn importer(&self, module: &str) -> Resultat<Valeur> {
        self.demander("charger", &[Valeur::texte(module)])
    }

    fn depuis(&self, module: &str, nom: &str) -> Resultat<Valeur> {
        self.demander("depuis", &[Valeur::texte(module), Valeur::texte(nom)])
    }

    fn appeler(&self, f: &Valeur, positions: &[Valeur], nommes: &[Nommee]) -> Resultat<Valeur> {
        let positions = Valeur::liste(positions.to_vec());
        self.demander("appeler", &[f.clone(), positions, en_dictionnaire(nommes)?])
    }

    fn methode(
        &self,
        objet: &Valeur,
        nom: &str,
        positions: &[Valeur],
        nommes: &[Nommee],
    ) -> Resultat<Valeur> {
        let positions = Valeur::liste(positions.to_vec());
        let nommes = en_dictionnaire(nommes)?;
        self.demander(
            "methode",
            &[objet.clone(), Valeur::texte(nom), positions, nommes],
        )
    }

    fn attribut(&self, objet: &Valeur, nom: &str) -> Resultat<Valeur> {
        self.demander("attribut", &[objet.clone(), Valeur::texte(nom)])
    }

    fn changer_attribut(&self, objet: &Valeur, nom: &str, valeur: Option<&Valeur>) -> Resultat<()> {
        let nom = Valeur::texte(nom);
        match valeur {
            Some(v) => self.demander("changer", &[objet.clone(), nom, v.clone()]),
            None => self.demander("retirer", &[objet.clone(), nom]),
        }
        .map(drop)
    }

    fn element(&self, objet: &Valeur, rang: &Valeur) -> Resultat<Valeur> {
        self.demander("element", &[objet.clone(), rang.clone()])
    }

    fn changer_element(
        &self,
        objet: &Valeur,
        rang: &Valeur,
        valeur: Option<&Valeur>,
    ) -> Resultat<()> {
        match valeur {
            Some(v) => self.demander("changer_element", &[objet.clone(), rang.clone(), v.clone()]),
            None => self.demander("retirer_element", &[objet.clone(), rang.clone()]),
        }
        .map(drop)
    }

    fn binaire(&self, op: OpBinaire, a: &Valeur, b: &Valeur, _: bool) -> Resultat<Valeur> {
        let op = Valeur::texte(op.to_string());
        self.demander("calculer", &[op, a.clone(), b.clone()])
    }

    fn unaire(&self, op: OpUnaire, _: &Valeur) -> Resultat<Valeur> {
        Err(self.sans(&format!("« {op} »")))
    }

    fn comparer(&self, op: OpComparaison, a: &Valeur, b: &Valeur) -> Resultat<Valeur> {
        // Une valeur que l'autre langage ne peut pas recevoir n'est égale à
        // aucun de ses objets.
        let egalite = matches!(op, OpComparaison::Egal | OpComparaison::Different);
        let mut essai = String::new();
        if egalite
            && (coder(self, a, &mut essai, 0).is_err() || coder(self, b, &mut essai, 0).is_err())
        {
            return Ok(Valeur::Booleen(op == OpComparaison::Different));
        }
        let op = Valeur::texte(op.to_string());
        self.demander("comparer", &[op, a.clone(), b.clone()])
    }

    fn copiable(&self, _: &Valeur) -> Resultat<bool> {
        Ok(false)
    }

    fn vrai(&self, v: &Valeur) -> Resultat<bool> {
        self.demander("vrai", std::slice::from_ref(v))
            .map(|v| en_vrai(&v))
    }

    fn forme(&self, v: &Valeur, _: bool) -> Resultat<Forme> {
        match self.demander("texte", std::slice::from_ref(v))? {
            Valeur::Texte(t) => Ok(Forme::Texte(t.to_string())),
            autre => Ok(Forme::Texte(autre.representation())),
        }
    }

    fn format(&self, v: &Valeur, format: &str) -> Resultat<String> {
        let message = format!("le format « {format} » ne convient pas à {}", v.article());
        Err(Erreur::ailleurs(Genre::Valeur, message)
            .avec_aide("convertissez d'abord la valeur, par exemple avec texte()")
            .into())
    }

    fn interne(&self, f: Interne, positions: &[Valeur], nommes: &[Nommee]) -> Resultat<Valeur> {
        let quoi = match f {
            Interne::Longueur => "longueur",
            Interne::Attendre => "attendre",
            Interne::Dictionnaire => "paires",
            Interne::EstUn => "est_un",
            _ => return Err(self.sans(&format!("{}()", f.nom()))),
        };
        if let Some((nom, _)) = nommes.first() {
            let message = format!("{}() n'a pas de paramètre « {nom} »", f.nom());
            return Err(Erreur::ailleurs(Genre::Type, message).into());
        }
        self.demander(quoi, positions)
    }

    fn iterer(&self, v: &Valeur) -> Resultat<Valeur> {
        self.demander("iterer", std::slice::from_ref(v))
    }

    fn suivant(&self, iterateur: &Valeur) -> Resultat<Option<Valeur>> {
        match self.demander("suivant", std::slice::from_ref(iterateur))? {
            Valeur::Liste(l) => Ok(l.0.borrow_mut().pop()),
            _ => Ok(None),
        }
    }

    fn parent(&self, _: &Valeur, _: &Valeur) -> Resultat<Valeur> {
        Err(self.sans("parent()"))
    }

    fn creer_classe(
        &self,
        nom: &str,
        _: &[Valeur],
        _: &[Nommee],
        _: &Table,
        _: &[Nommee],
    ) -> Resultat<Valeur> {
        let langage = self.langage.nom();
        let message = format!("la classe {nom} ne peut pas hériter d'une classe de {langage}");
        Err(Erreur::ailleurs(Genre::Type, message)
            .avec_aide("gardez l'objet dans un attribut de votre classe, et appelez-le de là")
            .into())
    }

    fn lever(&self, v: &Valeur) -> Box<Erreur> {
        match self.forme(v, true) {
            Ok(Forme::Texte(message)) => Erreur::ailleurs(Genre::Langage, message)
                .avec_exception(v.clone(), None)
                .into(),
            Ok(_) => Erreur::ailleurs(Genre::Langage, v.nom_type()).into(),
            Err(erreur) => erreur,
        }
    }

    fn correspond(&self, erreur: &Erreur, types: &Valeur) -> Resultat<bool> {
        let Some(exception) = &erreur.exception else {
            return Ok(false);
        };
        let mut essai = String::new();
        if coder(self, &exception.valeur, &mut essai, 0).is_err() {
            return Ok(false);
        }
        let reponse = self.demander("est_un", &[exception.valeur.clone(), types.clone()])?;
        Ok(en_vrai(&reponse))
    }

    fn entrer(&self, v: &Valeur) -> Resultat<Valeur> {
        Ok(v.clone())
    }

    fn sortir(&self, v: &Valeur, _: Option<&Erreur>) -> Resultat<bool> {
        self.demander("fermer", std::slice::from_ref(v))?;
        Ok(false)
    }

    fn respirer(&self) -> Resultat<()> {
        Ok(())
    }

    fn plancher(&self) -> usize {
        0
    }

    fn relayer(&self, travail: &mut dyn FnMut()) {
        travail();
    }
}
