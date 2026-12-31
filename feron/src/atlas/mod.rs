//! Atlas : le cadre web de Feron, et le moteur qui le fait tourner.
//!
//! [`moteur`] tient le réseau. Ce qui décide d'une page est écrit en Feron,
//! dans `fournis/atlas.fe`. Ce fichier-ci relie les deux : les ouvriers, les
//! commandes `feron atlas …` et les fonctions natives du module.

pub(crate) mod moteur;
mod sceau;

use crate::commande::{signaler, ECHEC, SUCCES, USAGE};
use crate::erreurs::{Erreur, Etendue, Genre};
use crate::eval::{refus_isole, Donnees, Evaluateur, Resultat};
use crate::internes::{attendu, erreur_de_valeur, Interne};
use crate::monde::{a_besoin_de_python, Contexte};
use crate::reseau::{decoder, verifier, Panne};
use crate::valeurs::{Table, Valeur};
use crate::Session;
use moteur::{prendre, Attente, Garde, Moteur, Reponse};
use std::collections::HashMap;
use std::io::Write as _;
use std::net::TcpListener;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, Ordering::Relaxed};
use std::sync::mpsc::{channel, Sender};
use std::sync::{Arc, Mutex};
use std::time::Duration;

/// Étapes permises à une seule demande : une boucle sans fin s'arrête là, et
/// son ouvrier reprend le travail.
const TOURS_MAX: u64 = 300_000_000;
const PORT: u16 = 3000;
const OUVRIERS_MAX: usize = 64;

/// Vrai avec `feron atlas développer`.
static ATELIER: AtomicBool = AtomicBool::new(false);

/// Valeurs que tous les ouvriers voient : version et contenu, en JSON.
static COMMUN: Mutex<Option<HashMap<String, (u64, String)>>> = Mutex::new(None);

/// De quoi donner un interpréteur à chaque ouvrier.
pub enum Fabrique<'a> {
    /// Autant qu'on en veut, un par fil.
    Fils(fn(&Path) -> Contexte),
    /// Un seul, sur ce fil : Python n'en permet pas d'autre.
    Seul(&'a dyn Fn(&Path) -> Contexte),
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

/// Dossier du site si l'un de ses programmes a besoin de Python.
pub fn projet_python(arguments: &[&str]) -> Option<PathBuf> {
    let [commande, suite @ ..] = arguments else {
        return None;
    };
    if *commande == "nouveau" {
        return None;
    }
    let projet = choisir(suite).ok()?.projet;
    let mut fichiers = Vec::new();
    parcourir(&projet, "", 0, &mut fichiers);
    let besoin = fichiers.iter().any(|nom| {
        // Les essais ne tournent pas avec le site.
        let programme = nom.ends_with(".fe") || nom.ends_with(".feron");
        let source = || std::fs::read_to_string(projet.join(nom)).unwrap_or_default();
        programme && !nom.starts_with("tests/") && {
            a_besoin_de_python(&source(), Some(&projet), None)
        }
    });
    besoin.then_some(projet)
}

/// Commandes `feron atlas …`.
pub fn commander(arguments: &[&str], fabrique: Fabrique) -> i32 {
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
        "développer" | "developper" => servir(&choix, fabrique, true),
        "servir" => servir(&choix, fabrique, false),
        "construire" => match simple(&fabrique, "atlas.exporter(\"sortie\")") {
            SUCCES => ecrire_le_client(),
            code => code,
        },
        "routes" => simple(&fabrique, "atlas.montrer_les_routes()"),
        autre => mal_ecrit(&format!("Atlas ne connaît pas « {autre} »")),
    }
}

/// Exécute une seule instruction du module, dans le dossier du site.
fn simple(fabrique: &Fabrique, instruction: &str) -> i32 {
    let ici = Path::new(".");
    let contexte = match fabrique {
        Fabrique::Fils(faire) => faire(ici),
        Fabrique::Seul(faire) => faire(ici),
    };
    let source = format!("importer atlas\n{instruction}\n");
    crate::commande::executer(contexte, &source, "atlas", None, false)
}

fn ecrire_le_client() -> i32 {
    let dossier = Path::new("sortie/_atlas");
    let ecrit = std::fs::create_dir_all(dossier)
        .and_then(|()| std::fs::write(dossier.join("client.js"), moteur::CLIENT));
    match ecrit {
        Ok(()) => SUCCES,
        Err(cause) => signaler(&format!("Erreur de fichier : {cause}")),
    }
}

fn servir(choix: &Choix, fabrique: Fabrique, atelier: bool) -> i32 {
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
    match fabrique {
        Fabrique::Seul(faire) => {
            let mut ouvrier = Ouvrier::nouveau(moteur.clone());
            if let Err(erreur) = ouvrier.commencer(faire(Path::new("."))) {
                if !atelier {
                    return signaler(&erreur);
                }
            }
            recevoir(&moteur, ouvert);
            annoncer(1);
            ouvrier.travailler(&|| faire(Path::new(".")))
        }
        Fabrique::Fils(faire) => {
            let coeurs = crate::parallele::coeurs().clamp(2, 16);
            let nombre = choix.ouvriers.unwrap_or(if atelier { 2 } else { coeurs });
            let (dire, prets) = channel();
            for _ in 0..nombre {
                let (moteur, dire) = (moteur.clone(), dire.clone());
                let fil = std::thread::Builder::new().stack_size(crate::PILE);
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
fn embaucher(moteur: &Arc<Moteur>, faire: fn(&Path) -> Contexte, dire: Sender<Result<(), String>>) {
    let mut dire = Some(dire);
    loop {
        let premier = dire.take();
        let travail = std::panic::AssertUnwindSafe(|| {
            let mut ouvrier = Ouvrier::nouveau(moteur.clone());
            let etat = ouvrier.commencer(faire(Path::new(".")));
            if let Some(dire) = premier {
                let _ = dire.send(etat);
            }
            ouvrier.travailler(&|| faire(Path::new(".")));
        });
        let _ = std::panic::catch_unwind(travail);
    }
}

struct Ouvrier {
    moteur: Arc<Moteur>,
    session: Option<Session>,
    /// État des fichiers quand la session a commencé.
    version: u64,
    /// Pourquoi le site ne démarre pas.
    faute: Option<String>,
}

impl Ouvrier {
    fn nouveau(moteur: Arc<Moteur>) -> Self {
        Self {
            moteur,
            session: None,
            version: 0,
            faute: None,
        }
    }

    fn commencer(&mut self, contexte: Contexte) -> Result<(), String> {
        // L'ancienne d'abord : elle rend sa mémoire et ses fichiers.
        self.session = None;
        self.faute = None;
        if self.moteur.atelier {
            self.version = self.moteur.version();
        }
        let mut session = Session::nouvelle(contexte);
        let resultat = session
            .preparer(None)
            .and_then(|()| session.executer("importer atlas\natlas.préparer()\n"));
        let _ = session.vider_la_sortie();
        self.session = Some(session);
        resultat.map(drop).map_err(|erreur| {
            let texte = erreur.afficher("", "atlas");
            self.faute = Some(texte.clone());
            texte
        })
    }

    fn travailler(&mut self, faire: &dyn Fn() -> Contexte) -> i32 {
        loop {
            let pont = self.session.as_ref().and_then(|s| s.monde().pont.clone());
            let delai = match &pont {
                Some(_) => Duration::from_millis(50),
                None => Duration::from_secs(5),
            };
            let attente = self.moteur.suivante(delai);
            if let Some(Err(_)) = pont.map(|p| p.respirer()) {
                // Ctrl+C, reçu par Python.
                return SUCCES;
            }
            let Some(attente) = attente else { continue };
            if self.moteur.atelier && self.moteur.version() != self.version {
                if let Err(erreur) = self.commencer(faire()) {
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
        let Some(session) = &mut self.session else {
            return Reponse::refus(500);
        };
        session.monde().permettre_tours(TOURS_MAX);
        let recue = &attente.recue;
        let paires = |entetes: &[(String, String)]| {
            let paire = |(nom, contenu): &(String, String)| {
                Valeur::tuple(vec![Valeur::texte(nom), Valeur::texte(contenu)])
            };
            Valeur::liste(entetes.iter().map(paire).collect())
        };
        let corps = recue.corps.as_ref().map_or(Valeur::Rien, Valeur::texte);
        let donnees = vec![
            Valeur::texte(&recue.methode),
            Valeur::texte(&recue.chemin),
            paires(&recue.parametres),
            paires(&recue.entetes),
            corps,
            Valeur::texte(&recue.origine),
        ];
        let resultat = appeler(session, "répondre", donnees);
        let _ = session.vider_la_sortie();
        let erreur = match resultat {
            Ok(reponse) => return reponse,
            Err(erreur) => erreur.afficher("", "atlas"),
        };
        signaler(&format!("{} {}\n{erreur}", recue.methode, recue.chemin));
        if self.moteur.atelier {
            return self.montrer(&erreur);
        }
        session.monde().permettre_tours(TOURS_MAX);
        // Le détail reste ici : le visiteur n'a pas à le connaître.
        let donnees = vec![Valeur::texte(&recue.chemin)];
        appeler(session, "en_panne", donnees).unwrap_or_else(|_| Reponse::refus(500))
    }

    /// La page d'erreur de l'atelier. Elle se remplace seule une fois le
    /// fichier corrigé.
    fn montrer(&self, erreur: &str) -> Reponse {
        if !self.moteur.atelier {
            return Reponse::refus(500);
        }
        let page = include_str!("erreur.html").replace("{erreur}", &echapper(erreur));
        Reponse::simple(500, "text/html; charset=utf-8", &page)
    }
}

/// Appelle une fonction du module `atlas`, qui rend une réponse.
fn appeler(session: &mut Session, nom: &str, donnees: Vec<Valeur>) -> Result<Reponse, Box<Erreur>> {
    let monde = session.monde().clone();
    let module = monde.modules.borrow().get("atlas").cloned();
    let fonction = module.as_ref().and_then(|m| {
        let globales = m.globales.borrow();
        globales.propre(nom).cloned()
    });
    let (Some(module), Some(fonction)) = (module, fonction) else {
        return Err(Erreur::ailleurs(Genre::Nom, "le module atlas n'est pas prêt").into());
    };
    let rendue = Evaluateur::rappeler(&fonction, &module, Donnees::simples(donnees))?;
    lire_reponse(&rendue)
        .ok_or_else(|| Erreur::ailleurs(Genre::Type, "réponse mal formée").into())
        .and_then(
            |mut reponse| match verifier(std::mem::take(&mut reponse.entetes)) {
                Ok(entetes) => {
                    reponse.entetes = entetes;
                    Ok(reponse)
                }
                Err(Panne::Valeur(message) | Panne::Reseau(message)) => {
                    Err(Erreur::ailleurs(Genre::Valeur, message).into())
                }
            },
        )
}

/// `(code, entêtes, corps, garde, oubliés)`
fn lire_reponse(valeur: &Valeur) -> Option<Reponse> {
    let Valeur::Tuple(t) = valeur else {
        return None;
    };
    let [Valeur::Entier(code), Valeur::Liste(entetes), Valeur::Texte(corps), garde, Valeur::Liste(oublies)] =
        t.0.as_slice()
    else {
        return None;
    };
    let mut lus = Vec::new();
    for paire in entetes.0.borrow().iter() {
        let Valeur::Tuple(paire) = paire else {
            return None;
        };
        let [Valeur::Texte(nom), Valeur::Texte(contenu)] = paire.0.as_slice() else {
            return None;
        };
        lus.push((nom.to_string(), contenu.to_string()));
    }
    let oublies = oublies.0.borrow();
    let oublies = oublies.iter().filter_map(|v| match v {
        Valeur::Texte(t) => Some(t.to_string()),
        _ => None,
    });
    Some(Reponse {
        code: u16::try_from(*code)
            .ok()
            .filter(|c| (200..600).contains(c))?,
        entetes: lus,
        corps: corps.as_bytes().into(),
        garde: match garde {
            Valeur::Booleen(true) => Garde::Toujours,
            Valeur::Entier(n @ 1..) => Garde::Secondes(*n as u64),
            _ => Garde::Non,
        },
        oublies: oublies.collect(),
    })
}

fn nouveau(nom: &str) -> i32 {
    const FICHIERS: [(&str, &str); 11] = [
        ("reglages.fe", include_str!("modele/reglages.fe")),
        ("pages/cadre.fe", include_str!("modele/pages/cadre.fe")),
        ("pages/page.fe", include_str!("modele/pages/page.fe")),
        (
            "pages/introuvable.fe",
            include_str!("modele/pages/introuvable.fe"),
        ),
        (
            "pages/bonjour/[nom]/page.fe",
            include_str!("modele/pages/bonjour/page.fe"),
        ),
        (
            "pages/api/heure/route.fe",
            include_str!("modele/pages/api/route.fe"),
        ),
        (
            "composants/compteur.fe",
            include_str!("modele/composants/compteur.fe"),
        ),
        ("public/style.css", include_str!("modele/public/style.css")),
        (
            "tests/test_site.fe",
            include_str!("modele/tests/test_site.fe"),
        ),
        ("LISEZMOI.md", include_str!("modele/LISEZMOI.md")),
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

fn echapper(texte: &str) -> String {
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

impl Evaluateur {
    /// Fonctions du module `atlas` écrites en Rust.
    pub(crate) fn native_atlas(
        &mut self,
        f: Interne,
        arguments: &[Valeur],
        e: Etendue,
    ) -> Resultat<Valeur> {
        let texte = |rang: usize| match &arguments[rang] {
            Valeur::Texte(t) => Ok(t.as_str()),
            v => Err(attendu(f.nom(), "un texte", v, e)),
        };
        let libre = [Interne::EchapperHtml, Interne::MembreDe, Interne::EnAtelier];
        if self.monde.isole && !libre.contains(&f) {
            return Err(refus_isole(&format!("{}()", f.nom()), e));
        }
        let monde = self.monde.clone();
        let racine = monde.racine.as_deref();
        let dossier = |nom: &str| racine.map_or_else(|| nom.into(), |r| r.join(nom));
        Ok(match f {
            // Change avec le fichier, pour qu'un navigateur oublie l'ancien.
            Interne::VersionPublique => {
                use std::time::UNIX_EPOCH;
                let infos = std::fs::metadata(dossier("public").join(texte(0)?)).ok();
                let date = infos.and_then(|i| i.modified().ok());
                let age = date.and_then(|d| d.duration_since(UNIX_EPOCH).ok());
                Valeur::texte(age.map_or_else(String::new, |a| format!("{:x}", a.as_millis())))
            }
            Interne::EchapperHtml => Valeur::texte(echapper(texte(0)?)),
            Interne::EnAtelier => Valeur::Booleen(ATELIER.load(Relaxed)),
            Interne::Sceller => Valeur::texte(sceau::sceller(racine, texte(0)?)),
            Interne::SceauJuste => Valeur::Booleen(sceau::juste(racine, texte(0)?, texte(1)?)),
            Interne::Jeton => Valeur::texte(sceau::en_hexa(&sceau::hasard())),
            Interne::DecoderAdresse => {
                let plus = matches!(arguments[1], Valeur::Booleen(true));
                Valeur::texte(decoder(texte(0)?, plus))
            }
            Interne::Parcourir => {
                let mut trouves = Vec::new();
                parcourir(&dossier(texte(0)?), "", 0, &mut trouves);
                trouves.sort();
                Valeur::liste(trouves.into_iter().map(Valeur::texte).collect())
            }
            Interne::ChargerPage => self.charger_page(texte(0)?, e)?,
            Interne::MembreDe => self.membre_de(&arguments[0], texte(1)?, e)?,
            Interne::EtatDe => {
                let Valeur::Objet(objet) = &arguments[0] else {
                    return Err(attendu(f.nom(), "un objet", &arguments[0], e).into());
                };
                let mut dico = crate::valeurs::Dico::default();
                for (nom, v) in &objet.attributs.borrow().0 {
                    let nom = Valeur::texte(&**nom);
                    dico.inserer(crate::operations::cle(&nom, e)?, nom, v.clone());
                }
                Valeur::dictionnaire(dico)
            }
            Interne::OrigineDe => {
                let Valeur::Objet(objet) = &arguments[0] else {
                    return Err(attendu(f.nom(), "un objet", &arguments[0], e).into());
                };
                // Le module d'une classe est celui de ses fonctions.
                let membres = objet.classe.membres.borrow();
                let module = membres.0.iter().find_map(|(_, v)| match v {
                    Valeur::Fonction(f) => Some(f.module.nom.clone()),
                    _ => None,
                });
                let Some(module) = module else {
                    return Err(erreur_de_valeur(
                        format!("la classe « {} » n'a aucune méthode", objet.classe.nom),
                        e,
                    )
                    .into());
                };
                Valeur::texte(format!("{module}|{}", objet.classe.nom))
            }
            Interne::Refaire => {
                let origine = texte(0)?;
                let etat = self.paires(&arguments[1], e)?;
                let introuvable = || {
                    let message = format!("le composant « {origine} » n'existe plus");
                    Box::new(erreur_de_valeur(message, e))
                };
                let (module, nom) = origine.split_once('|').ok_or_else(introuvable)?;
                let module = match module.starts_with("pages/") {
                    true => self.charger_page(&format!("{module}.fe"), e)?,
                    false => self.importer(module, true, e)?,
                };
                let classe = self.membre_de(&module, nom, e)?;
                let Valeur::Classe(classe) = &classe else {
                    return Err(introuvable());
                };
                let mut attributs = Table::default();
                for (nom, v) in etat {
                    if let Valeur::Texte(nom) = nom {
                        attributs.ranger(&nom.as_str().into(), v);
                    }
                }
                self.monde.objet(classe, attributs)
            }
            Interne::LireCommun => {
                let commun = prendre(&COMMUN);
                let garde = commun.as_ref().and_then(|c| c.get(texte(0).ok()?));
                match garde {
                    Some((version, contenu)) => Valeur::tuple(vec![
                        Valeur::Entier(*version as i64),
                        Valeur::texte(contenu),
                    ]),
                    None => Valeur::tuple(vec![Valeur::Entier(0), Valeur::Rien]),
                }
            }
            Interne::EcrireCommun => {
                let (cle, contenu) = (texte(0)?, texte(2)?);
                let Valeur::Entier(vue) = arguments[1] else {
                    return Err(attendu(f.nom(), "un numéro de version", &arguments[1], e).into());
                };
                let mut commun = prendre(&COMMUN);
                let commun = commun.get_or_insert_default();
                let version = commun.get(cle).map_or(0, |(v, _)| *v as i64);
                if version != vue {
                    // Un autre ouvrier a écrit entre-temps.
                    return Ok(Valeur::Booleen(false));
                }
                commun.insert(cle.into(), (vue as u64 + 1, contenu.into()));
                Valeur::Booleen(true)
            }
            _ => return Err(erreur_de_valeur("fonction inconnue d'Atlas", e).into()),
        })
    }

    /// Module d'un fichier de `pages/`, dont le nom peut avoir des crochets.
    fn charger_page(&mut self, chemin: &str, e: Etendue) -> Resultat<Valeur> {
        let nom = chemin.strip_suffix(".fe").unwrap_or(chemin);
        if let Some(module) = self.monde.modules.borrow().get(nom) {
            return Ok(Valeur::Module(module.clone()));
        }
        let fichier = match self.monde.racine.as_deref() {
            Some(racine) => racine.join(chemin),
            None => chemin.into(),
        };
        let module = self.monde.module(nom);
        let modules = &self.monde.clone().modules;
        modules.borrow_mut().insert(nom.into(), module.clone());
        if let Err(erreur) = self.executer_module(&module, &fichier, e) {
            modules.borrow_mut().remove(nom);
            return Err(erreur);
        }
        Ok(Valeur::Module(module))
    }

    /// Ce qu'un module, une classe ou un objet a sous ce nom, ou `rien`.
    fn membre_de(&mut self, porteur: &Valeur, nom: &str, e: Etendue) -> Resultat<Valeur> {
        let existe = match porteur {
            Valeur::Module(m) => {
                let globales = m.globales.borrow();
                return Ok(globales.propre(nom).cloned().unwrap_or(Valeur::Rien));
            }
            Valeur::Classe(c) => return Ok(c.membre(nom).unwrap_or(Valeur::Rien)),
            Valeur::Objet(o) => {
                o.attributs.borrow().obtenir(nom).is_some() || o.classe.membre(nom).is_some()
            }
            _ => false,
        };
        match existe {
            true => self.attribut(porteur, nom, e),
            false => Ok(Valeur::Rien),
        }
    }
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
