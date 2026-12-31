//! Atlas, le cadre web de Feron, et le moteur qui le fait tourner.
//!
//! [`moteur`] tient le réseau : connexions, fichiers, pages gardées, ouvriers.
//! Ce qui décide d'une page est écrit en Feron, dans `cadre/atlas.fe`. Atlas ne
//! connaît pas l'interpréteur : Feron le lui prête par [`Interprete`].
#![forbid(unsafe_code)]

mod http;
pub mod moteur;
mod sceau;

pub use http::{decoder, Entetes, Recue};
pub use moteur::{Garde, Reponse};
pub use sceau::{jeton, juste, sceller};

use moteur::{prendre, Attente, Moteur};
use std::collections::HashMap;
use std::io::Write as _;
use std::net::TcpListener;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, Ordering::Relaxed};
use std::sync::mpsc::{channel, Sender};
use std::sync::{Arc, Mutex};
use std::time::{Duration, UNIX_EPOCH};

/// Le module `atlas`, tel que Feron l'importe.
pub const MODULE: &str = include_str!("../cadre/atlas.fe");
/// Version de ce paquet.
pub const VERSION: &str = env!("CARGO_PKG_VERSION");

const SUCCES: i32 = 0;
const ECHEC: i32 = 1;
const USAGE: i32 = 2;
const PORT: u16 = 3000;
const OUVRIERS_MAX: usize = 64;

/// Vrai avec `feron atlas développer`.
static ATELIER: AtomicBool = AtomicBool::new(false);

/// Valeurs que tous les ouvriers voient : version et contenu, en JSON.
static COMMUN: Mutex<Option<HashMap<String, (u64, String)>>> = Mutex::new(None);

/// Ce que Python, s'il est là, a vu pendant une attente.
#[derive(Clone, Copy, PartialEq)]
pub enum Souffle {
    /// Personne à consulter.
    Libre,
    /// Rien à signaler : à consulter souvent.
    Continue,
    /// Ctrl+C.
    Arret,
}

/// Un interpréteur prêt à servir le site du dossier courant. Les erreurs sont
/// des textes déjà rédigés pour qui écrit le site.
pub trait Interprete {
    /// Lit tous les programmes du site.
    fn preparer(&mut self) -> Result<(), String>;
    fn repondre(&mut self, recue: &Recue) -> Result<Reponse, String>;
    /// La page à montrer quand `repondre` a échoué.
    fn en_panne(&mut self, chemin: &str) -> Result<Reponse, String>;
    fn souffler(&self) -> Souffle {
        Souffle::Libre
    }
}

pub type Neuf = Box<dyn Interprete>;

/// De quoi donner un interpréteur à chaque ouvrier.
pub enum Fabrique<'a> {
    /// Autant qu'on en veut, un par fil.
    Fils(fn() -> Neuf),
    /// Un seul, sur ce fil : Python n'en permet pas d'autre.
    Seul(&'a dyn Fn() -> Neuf),
}

/// Ce que Feron prête à Atlas.
pub struct Hote<'a> {
    pub fabrique: Fabrique<'a>,
    /// Exécute un programme dans le dossier courant et rend son code de sortie.
    pub executer: &'a dyn Fn(&str) -> i32,
    /// Pile de chaque ouvrier, en octets.
    pub pile: usize,
}

fn signaler(texte: &str) -> i32 {
    // Si même la sortie d'erreur est fermée, il ne reste que le code retour.
    let _ = writeln!(std::io::stderr(), "{texte}");
    ECHEC
}

struct Choix {
    projet: PathBuf,
    hote: String,
    /// Absent si la commande ne le dit pas : l'atelier peut alors en changer.
    port: Option<u16>,
    ouvriers: Option<usize>,
}

fn choisir(arguments: &[&str]) -> Result<Choix, String> {
    let mut choix = Choix {
        projet: ".".into(),
        hote: "127.0.0.1".into(),
        port: std::env::var("PORT").ok().and_then(|p| p.parse().ok()),
        ouvriers: None,
    };
    let mut nomme = false;
    let mut suite = arguments.iter();
    while let Some(argument) = suite.next() {
        let mut nombre = |quoi: &str| {
            let lu = suite.next().and_then(|n| n.parse::<u16>().ok());
            lu.ok_or(format!("{argument} attend {quoi}"))
        };
        match *argument {
            "--port" => choix.port = Some(nombre("un numéro de port, de 0 à 65535")?),
            "--ouvriers" => match usize::from(nombre("un nombre d'ouvriers")?) {
                n @ 1..=OUVRIERS_MAX => choix.ouvriers = Some(n),
                _ => return Err(format!("--ouvriers va de 1 à {OUVRIERS_MAX}")),
            },
            "--hôte" | "--hote" => match suite.next() {
                Some(hote) => choix.hote = hote.to_string(),
                None => return Err(format!("{argument} attend une adresse, comme 0.0.0.0")),
            },
            option if option.starts_with('-') => {
                return Err(format!("« {option} » est une option inconnue"))
            }
            dossier if !nomme => {
                choix.projet = dossier.into();
                nomme = true;
            }
            autre => return Err(format!("« {autre} » est de trop")),
        }
    }
    Ok(choix)
}

/// Dossier du site si `besoin` reconnaît l'un de ses programmes : Feron s'en
/// sert pour savoir s'il doit réveiller Python.
pub fn projet_avec(arguments: &[&str], besoin: &dyn Fn(&str, &Path) -> bool) -> Option<PathBuf> {
    let [commande, suite @ ..] = arguments else {
        return None;
    };
    if *commande == "nouveau" {
        return None;
    }
    let projet = choisir(suite).ok()?.projet;
    let mut fichiers = Vec::new();
    parcourir(&projet, "", 0, &mut fichiers);
    let trouve = fichiers.iter().any(|nom| {
        // Les essais ne tournent pas avec le site.
        let programme = nom.ends_with(".fe") || nom.ends_with(".feron");
        let source = || std::fs::read_to_string(projet.join(nom)).unwrap_or_default();
        programme && !nom.starts_with("tests/") && besoin(&source(), &projet)
    });
    trouve.then_some(projet)
}

/// Commandes `feron atlas …`.
pub fn commander(arguments: &[&str], hote: Hote) -> i32 {
    let mal_ecrit = |message: &str| {
        signaler(&format!("{message}\n   = aide : feron aide atlas"));
        USAGE
    };
    let (commande, suite) = match arguments {
        [commande, suite @ ..] => (*commande, suite),
        [] => return mal_ecrit("il manque ce qu'Atlas doit faire : nouveau, développer, servir"),
    };
    if commande == "nouveau" {
        return match suite {
            [nom] if !nom.starts_with('-') => nouveau(nom),
            _ => mal_ecrit("feron atlas nouveau attend le nom du site"),
        };
    }
    let choix = match choisir(suite) {
        Ok(choix) => choix,
        Err(message) => return mal_ecrit(&message),
    };
    if !choix.projet.join("pages").is_dir() {
        return signaler(&format!(
            "Erreur de fichier : il n'y a pas de dossier « pages » dans « {} »\n   = aide : feron atlas nouveau mon-site en crée un",
            choix.projet.display()
        ));
    }
    // Un site lit ses fichiers depuis son propre dossier, d'où qu'on le lance.
    if let Err(cause) = std::env::set_current_dir(&choix.projet) {
        return signaler(&format!("Erreur de fichier : {cause}"));
    }
    match commande {
        "développer" | "developper" => servir(&choix, hote, true),
        "servir" => servir(&choix, hote, false),
        "construire" => match (hote.executer)("importer atlas\natlas.exporter(\"sortie\")\n") {
            SUCCES => ecrire_le_client(),
            code => code,
        },
        "routes" => (hote.executer)("importer atlas\natlas.montrer_les_routes()\n"),
        autre => mal_ecrit(&format!("Atlas ne connaît pas « {autre} »")),
    }
}

fn ecrire_le_client() -> i32 {
    let dossier = Path::new("sortie/_atlas");
    let ecrit = std::fs::create_dir_all(dossier).and_then(|()| {
        moteur::SCRIPTS
            .iter()
            .try_for_each(|(nom, script)| std::fs::write(dossier.join(nom), script))
    });
    match ecrit {
        Ok(()) => SUCCES,
        Err(cause) => signaler(&format!("Erreur de fichier : {cause}")),
    }
}

fn servir(choix: &Choix, cadre: Hote, atelier: bool) -> i32 {
    ATELIER.store(atelier, Relaxed);
    let voulu = choix.port.unwrap_or(PORT);
    // Dans l'atelier, un port déjà pris ne doit arrêter personne.
    let essais = if atelier && choix.port.is_none() {
        20
    } else {
        1
    };
    let ports = (0..essais).filter_map(|n| voulu.checked_add(n));
    let mut dernier = None;
    let ouvert = ports.into_iter().find_map(|port| {
        TcpListener::bind((choix.hote.as_str(), port))
            .map_err(|cause| dernier = Some(cause))
            .ok()
    });
    let Some(ouvert) = ouvert else {
        let cause = dernier.map_or_else(String::new, |c| c.to_string());
        return signaler(&format!(
            "Erreur de réseau : impossible d'ouvrir le port {voulu} de « {} » ({cause})\n   = aide : choisissez-en un autre avec --port",
            choix.hote
        ));
    };
    let ici = std::env::current_dir().unwrap_or_else(|_| ".".into());
    let moteur = Moteur::nouveau(&ici, atelier);
    let port = ouvert.local_addr().map_or(voulu, |a| a.port());
    let annoncer = |ouvriers: usize| {
        let adresse = match choix.hote.as_str() {
            "127.0.0.1" | "0.0.0.0" => "localhost",
            autre => autre,
        };
        let s = if ouvriers > 1 { "s" } else { "" };
        let quoi = match atelier {
            true => "Atlas suit vos fichiers",
            false => "Atlas sert le site",
        };
        println!("{quoi} : http://{adresse}:{port}  ({ouvriers} ouvrier{s}, Ctrl+C pour arrêter)");
        let _ = std::io::stdout().flush();
    };
    let recevoir = |moteur: &Arc<Moteur>, ouvert: TcpListener| {
        let moteur = moteur.clone();
        std::thread::spawn(move || moteur.ecouter(ouvert));
    };
    match cadre.fabrique {
        Fabrique::Seul(faire) => {
            let mut ouvrier = Ouvrier::nouveau(moteur.clone());
            if let Err(erreur) = ouvrier.commencer(faire) {
                if !atelier {
                    return signaler(&erreur);
                }
            }
            recevoir(&moteur, ouvert);
            annoncer(1);
            ouvrier.travailler(faire)
        }
        Fabrique::Fils(faire) => {
            let coeurs = std::thread::available_parallelism()
                .map_or(1, usize::from)
                .clamp(2, 16);
            let nombre = choix.ouvriers.unwrap_or(if atelier { 2 } else { coeurs });
            let (dire, prets) = channel();
            for _ in 0..nombre {
                let (moteur, dire) = (moteur.clone(), dire.clone());
                let fil = std::thread::Builder::new().stack_size(cadre.pile);
                if let Err(cause) = fil.spawn(move || embaucher(&moteur, faire, dire)) {
                    return signaler(&format!("Erreur de limite : {cause}"));
                }
            }
            for etat in prets.iter().take(nombre) {
                // Une faute dans une page se voit au départ, pas à la première
                // visite. L'atelier, lui, l'affiche dans le navigateur.
                match etat {
                    Err(erreur) if !atelier => return signaler(&erreur),
                    Err(erreur) => {
                        signaler(&erreur);
                    }
                    Ok(()) => {}
                }
            }
            recevoir(&moteur, ouvert);
            annoncer(nombre);
            loop {
                std::thread::park();
            }
        }
    }
}

/// Un ouvrier et ses remplaçants : une panique de l'interpréteur ne coûte que
/// la demande en cours.
fn embaucher(moteur: &Arc<Moteur>, faire: fn() -> Neuf, dire: Sender<Result<(), String>>) {
    let mut dire = Some(dire);
    loop {
        let premier = dire.take();
        let travail = std::panic::AssertUnwindSafe(|| {
            let mut ouvrier = Ouvrier::nouveau(moteur.clone());
            let etat = ouvrier.commencer(&faire);
            if let Some(dire) = premier {
                let _ = dire.send(etat);
            }
            ouvrier.travailler(&faire);
        });
        let _ = std::panic::catch_unwind(travail);
    }
}

struct Ouvrier {
    moteur: Arc<Moteur>,
    interprete: Option<Neuf>,
    /// État des fichiers quand l'interpréteur a commencé.
    version: u64,
    /// Pourquoi le site ne démarre pas.
    faute: Option<String>,
}

impl Ouvrier {
    fn nouveau(moteur: Arc<Moteur>) -> Self {
        Self {
            moteur,
            interprete: None,
            version: 0,
            faute: None,
        }
    }

    fn commencer(&mut self, faire: &dyn Fn() -> Neuf) -> Result<(), String> {
        // L'ancien d'abord : il rend sa mémoire et ses fichiers.
        self.interprete = None;
        self.faute = None;
        if self.moteur.atelier {
            self.version = self.moteur.version();
        }
        let interprete = self.interprete.insert(faire());
        let resultat = interprete.preparer();
        self.faute = resultat.as_ref().err().cloned();
        resultat
    }

    fn travailler(&mut self, faire: &dyn Fn() -> Neuf) -> i32 {
        loop {
            let souffle = |i: &Option<Neuf>| i.as_ref().map_or(Souffle::Libre, |i| i.souffler());
            let delai = match souffle(&self.interprete) {
                Souffle::Libre => Duration::from_secs(5),
                Souffle::Continue => Duration::from_millis(50),
                Souffle::Arret => return SUCCES,
            };
            let attente = self.moteur.suivante(delai);
            if souffle(&self.interprete) == Souffle::Arret {
                return SUCCES;
            }
            let Some(attente) = attente else { continue };
            if self.moteur.atelier && self.moteur.version() != self.version {
                if let Err(erreur) = self.commencer(faire) {
                    signaler(&erreur);
                }
            }
            let epoque = self.moteur.epoque();
            let reponse = self.repondre(&attente);
            self.moteur.terminer(attente, reponse, epoque);
        }
    }

    fn repondre(&mut self, attente: &Attente) -> Reponse {
        if let Some(faute) = &self.faute {
            return self.montrer(faute);
        }
        let Some(interprete) = &mut self.interprete else {
            return Reponse::refus(500);
        };
        let recue = &attente.recue;
        let erreur = match interprete.repondre(recue).and_then(verifiee) {
            Ok(reponse) => return reponse,
            Err(erreur) => erreur,
        };
        signaler(&format!("{} {}\n{erreur}", recue.methode, recue.chemin));
        if self.moteur.atelier {
            return self.montrer(&erreur);
        }
        // Le détail reste ici : le visiteur n'a pas à le connaître.
        let panne = interprete.en_panne(&recue.chemin).and_then(verifiee);
        panne.unwrap_or_else(|_| Reponse::refus(500))
    }

    /// La page d'erreur de l'atelier. Elle se remplace seule une fois le
    /// fichier corrigé.
    fn montrer(&self, erreur: &str) -> Reponse {
        if !self.moteur.atelier {
            return Reponse::refus(500);
        }
        let page = include_str!("../cadre/erreur.html").replace("{erreur}", &echapper(erreur));
        Reponse::simple(500, "text/html; charset=utf-8", &page)
    }
}

/// Un entête mal écrit permettrait de glisser une réponse dans une autre.
fn verifiee(mut reponse: Reponse) -> Result<Reponse, String> {
    if !(200..600).contains(&reponse.code) {
        return Err(format!(
            "Erreur de valeur : {} n'est pas un code de réponse",
            reponse.code
        ));
    }
    let entetes = http::verifier(std::mem::take(&mut reponse.entetes));
    reponse.entetes = entetes.map_err(|cause| format!("Erreur de valeur : {cause}"))?;
    Ok(reponse)
}

fn nouveau(nom: &str) -> i32 {
    const FICHIERS: [(&str, &str); 11] = [
        ("reglages.fe", include_str!("../modele/reglages.fe")),
        ("pages/cadre.fe", include_str!("../modele/pages/cadre.fe")),
        ("pages/page.fe", include_str!("../modele/pages/page.fe")),
        (
            "pages/introuvable.fe",
            include_str!("../modele/pages/introuvable.fe"),
        ),
        (
            "pages/bonjour/[nom]/page.fe",
            include_str!("../modele/pages/bonjour/page.fe"),
        ),
        (
            "pages/api/heure/route.fe",
            include_str!("../modele/pages/api/route.fe"),
        ),
        (
            "composants/compteur.fe",
            include_str!("../modele/composants/compteur.fe"),
        ),
        (
            "public/style.css",
            include_str!("../modele/public/style.css"),
        ),
        (
            "tests/test_site.fe",
            include_str!("../modele/tests/test_site.fe"),
        ),
        ("LISEZMOI.md", include_str!("../modele/LISEZMOI.md")),
        (".gitignore", ".atlas/\nsortie/\n.venv/\n__pycache__/\n"),
    ];
    let dossier = Path::new(nom);
    let occupe = std::fs::read_dir(dossier).is_ok_and(|mut contenu| contenu.next().is_some());
    if occupe || dossier.is_file() {
        return signaler(&format!(
            "Erreur de fichier : « {nom} » existe déjà\n   = aide : choisissez un autre nom"
        ));
    }
    let court = dossier.file_name().unwrap_or(dossier.as_os_str());
    // Ce nom s'écrit dans des textes de Feron.
    let titre = court.to_string_lossy().replace(['"', '\\', '{', '}'], "");
    for (chemin, contenu) in FICHIERS {
        let fichier = dossier.join(chemin);
        let parent = fichier.parent().unwrap_or(dossier);
        let ecrit = std::fs::create_dir_all(parent)
            .and_then(|()| std::fs::write(&fichier, contenu.replace("MON_SITE", &titre)));
        if let Err(cause) = ecrit {
            return signaler(&format!(
                "Erreur de fichier : impossible d'écrire « {} » ({cause})",
                fichier.display()
            ));
        }
    }
    let nom = match nom.contains(' ') {
        true => format!("\"{nom}\""),
        false => nom.into(),
    };
    let suite =
        format!("Site « {titre} » créé. Pour le voir :\n  cd {nom}\n  feron atlas développer");
    match writeln!(std::io::stdout(), "{suite}") {
        Ok(()) => SUCCES,
        Err(_) => ECHEC,
    }
}

// --- Ce que le module `atlas` demande à Rust ---

pub fn en_atelier() -> bool {
    ATELIER.load(Relaxed)
}

/// Version et contenu, en JSON, d'une valeur commune à tous les ouvriers.
pub fn lire_commun(cle: &str) -> Option<(u64, String)> {
    prendre(&COMMUN).as_ref()?.get(cle).cloned()
}

/// Faux si un autre ouvrier a écrit depuis la version `vue`.
pub fn ecrire_commun(cle: &str, vue: u64, contenu: &str) -> bool {
    let mut commun = prendre(&COMMUN);
    let commun = commun.get_or_insert_default();
    let version = commun.get(cle).map_or(0, |(v, _)| *v);
    if version != vue {
        return false;
    }
    commun.insert(cle.into(), (vue + 1, contenu.into()));
    true
}

/// Change avec le fichier de `public`, pour qu'un navigateur oublie l'ancien.
/// Vide s'il n'existe pas.
pub fn version_publique(racine: &Path, nom: &str) -> String {
    let infos = std::fs::metadata(racine.join("public").join(nom)).ok();
    let date = infos.and_then(|i| i.modified().ok());
    let age = date.and_then(|d| d.duration_since(UNIX_EPOCH).ok());
    age.map_or_else(String::new, |a| format!("{:x}", a.as_millis()))
}

/// Tous les fichiers d'un dossier, dans l'ordre des noms.
pub fn fichiers(dossier: &Path) -> Vec<String> {
    let mut trouves = Vec::new();
    parcourir(dossier, "", 0, &mut trouves);
    trouves.sort();
    trouves
}

/// Fichiers d'un dossier et de ses sous-dossiers, avec des « / », sans ceux
/// que l'on cache ni ceux des bibliothèques.
fn parcourir(dossier: &Path, avant: &str, niveau: usize, trouves: &mut Vec<String>) {
    let Ok(contenu) = std::fs::read_dir(dossier) else {
        return;
    };
    for entree in contenu.flatten() {
        let nom = entree.file_name().to_string_lossy().into_owned();
        let bibliotheque = ["node_modules", "vendor", "sortie", "__pycache__"];
        if nom.starts_with('.') && nom != ".well-known" || bibliotheque.contains(&nom.as_str()) {
            continue;
        }
        let chemin = format!("{avant}{nom}");
        match entree.path() {
            p if p.is_dir() && niveau < 32 => {
                parcourir(&p, &format!("{chemin}/"), niveau + 1, trouves);
            }
            p if p.is_file() => trouves.push(chemin),
            _ => {}
        }
    }
}

/// Écrit un texte dans du HTML sans qu'il puisse en devenir.
pub fn echapper(texte: &str) -> String {
    let mut sur = String::with_capacity(texte.len() + texte.len() / 8);
    let mut depuis = 0;
    for (rang, octet) in texte.bytes().enumerate() {
        let remplace = match octet {
            b'&' => "&amp;",
            b'<' => "&lt;",
            b'>' => "&gt;",
            b'"' => "&quot;",
            b'\'' => "&#39;",
            _ => continue,
        };
        sur.push_str(&texte[depuis..rang]);
        sur.push_str(remplace);
        depuis = rang + 1;
    }
    sur.push_str(&texte[depuis..]);
    sur
}

#[cfg(test)]
mod essais {
    use super::*;

    #[test]
    fn texte_sans_danger() {
        assert_eq!(
            echapper("<é a=\"1\" b='2'>&"),
            "&lt;é a=&quot;1&quot; b=&#39;2&#39;&gt;&amp;"
        );
        assert_eq!(echapper("sans rien"), "sans rien");
    }

    #[test]
    fn options() {
        let choix = choisir(&["mon-site", "--port", "8080", "--ouvriers", "4"]).unwrap();
        assert_eq!(choix.projet, Path::new("mon-site"));
        assert_eq!((choix.port, choix.ouvriers), (Some(8080), Some(4)));
        for refuses in [
            &["--port"][..],
            &["--port", "x"],
            &["--ouvriers", "0"],
            &["--inconnue"],
            &["a", "b"],
        ] {
            assert!(choisir(refuses).is_err(), "{refuses:?}");
        }
    }
}
