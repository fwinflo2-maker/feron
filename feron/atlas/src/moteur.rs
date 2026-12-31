//! Le moteur d'Atlas : il tient les connexions, sert les fichiers, garde les
//! pages déjà faites et confie le reste à ses ouvriers.
//!
//! Un ouvrier est un interpréteur complet dans son propre fil : deux
//! demandes se calculent vraiment en même temps, sur deux cœurs. Les
//! connexions ont leurs fils à elles ; un client lent n'occupe aucun ouvrier.

use crate::http::{entete, lire_demande, raison, Entetes, Flux, Recue, Refusee};
use std::collections::{HashMap, VecDeque};
use std::fmt::Write as _;
use std::fs::File;
use std::io::{self, BufRead, BufReader, Read, Seek, SeekFrom, Write};
use std::net::{Shutdown, TcpListener, TcpStream};
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::mpsc::{sync_channel, SyncSender};
use std::sync::{Arc, Condvar, Mutex, MutexGuard, PoisonError};
use std::time::{Duration, Instant, SystemTime, UNIX_EPOCH};

/// Connexions tenues à la fois. Les suivantes attendent que le système les
/// laisse entrer.
const CONNEXIONS_MAX: usize = 512;
/// Une connexion sans demande est rendue après ce temps.
const REPOS: Duration = Duration::from_secs(10);
/// Temps donné à un client pour envoyer sa demande, ou recevoir sa réponse.
const DELAI: Duration = Duration::from_secs(20);
/// Temps donné à une page pour se faire.
const CALCUL_MAX: Duration = Duration::from_secs(60);
const ATTENTES_MAX: usize = 1024;
const PAGES_MAX: usize = 10_000;
const PAGES_OCTETS_MAX: usize = 256 * 1024 * 1024;
const PILE_CONNEXION: usize = 256 * 1024;

/// Ce que le navigateur charge : le client dans chaque page, les scènes 3D
/// seulement là où il y en a une.
pub const SCRIPTS: [(&str, &str); 2] = [
    ("client.js", include_str!("../cadre/client.js")),
    ("scene.js", include_str!("../cadre/scene.js")),
];

/// Un verrou ne protège ici que des données simples : un fil tombé ne les a
/// pas laissées à moitié écrites.
pub(crate) fn prendre<T>(verrou: &Mutex<T>) -> MutexGuard<'_, T> {
    verrou.lock().unwrap_or_else(PoisonError::into_inner)
}

/// Combien de temps une page faite peut resservir.
#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Garde {
    Non,
    Secondes(u64),
    Toujours,
}

#[derive(Clone)]
pub struct Reponse {
    pub code: u16,
    pub entetes: Entetes,
    pub corps: Arc<[u8]>,
    pub garde: Garde,
    /// Chemins à refaire : ce qu'ils montrent a changé.
    pub oublies: Vec<String>,
}

impl Reponse {
    pub fn simple(code: u16, genre: &str, corps: &str) -> Self {
        Self {
            code,
            entetes: vec![
                ("content-type".into(), genre.into()),
                ("cache-control".into(), "no-store".into()),
                ("x-content-type-options".into(), "nosniff".into()),
            ],
            corps: corps.as_bytes().into(),
            garde: Garde::Non,
            oublies: Vec::new(),
        }
    }

    pub fn refus(code: u16) -> Self {
        Self::simple(
            code,
            "text/plain; charset=utf-8",
            &format!("{}\n", raison(code)),
        )
    }
}

pub(crate) struct Attente {
    pub recue: Recue,
    /// Absent pour une page refaite en arrière-plan.
    retour: Option<SyncSender<Reponse>>,
}

struct Page {
    reponse: Reponse,
    faite: Instant,
    /// Vrai si un ouvrier la refait déjà.
    en_cours: bool,
}

#[derive(Default)]
struct Pages {
    faites: HashMap<String, Page>,
    octets: usize,
    /// Change à chaque oubli : une page commencée avant n'est plus gardée.
    epoque: u64,
}

impl Pages {
    fn retirer(&mut self, chemin: &str) {
        if let Some(page) = self.faites.remove(chemin) {
            self.octets -= page.reponse.corps.len();
        }
    }
}

pub(crate) struct Moteur {
    projet: PathBuf,
    /// Relire les fichiers changés et montrer les erreurs dans la page.
    pub atelier: bool,
    maximum: u64,
    file: Mutex<VecDeque<Attente>>,
    signal: Condvar,
    pages: Mutex<Pages>,
    connexions: AtomicUsize,
    version: Mutex<(Option<Instant>, u64)>,
}

impl Moteur {
    pub fn nouveau(projet: &Path, atelier: bool) -> Arc<Self> {
        Arc::new(Self {
            projet: projet.into(),
            atelier,
            maximum: 4 * 1024 * 1024,
            file: Mutex::default(),
            signal: Condvar::new(),
            pages: Mutex::default(),
            connexions: AtomicUsize::new(0),
            version: Mutex::default(),
        })
    }

    /// Reçoit les connexions jusqu'à la fin du programme.
    pub fn ecouter(self: Arc<Self>, port: TcpListener) {
        for flux in port.incoming() {
            // Un client parti avant d'être servi n'arrête pas le moteur.
            let Ok(flux) = flux else { continue };
            while self.connexions.load(Ordering::Acquire) >= CONNEXIONS_MAX {
                std::thread::sleep(Duration::from_millis(2));
            }
            self.connexions.fetch_add(1, Ordering::AcqRel);
            let moi = self.clone();
            let tenir = move || {
                let _place = Place(&moi.connexions);
                let _ = moi.tenir(flux);
            };
            let fil = std::thread::Builder::new().stack_size(PILE_CONNEXION);
            if fil.spawn(tenir).is_err() {
                self.connexions.fetch_sub(1, Ordering::AcqRel);
            }
        }
    }

    /// Sert une connexion, d'une demande à la suivante.
    fn tenir(&self, flux: TcpStream) -> io::Result<()> {
        flux.set_nodelay(true)?;
        let origine = flux.peer_addr()?.ip().to_string();
        let mut liaison = BufReader::new(flux);
        loop {
            liaison.get_ref().patienter(REPOS)?;
            if liaison.fill_buf()?.is_empty() {
                return Ok(());
            }
            let mut recue = match lire_demande(&mut liaison, DELAI, self.maximum) {
                Ok(recue) => recue,
                Err(Refusee(code)) => {
                    liaison.get_ref().patienter(DELAI)?;
                    rendre(liaison.get_mut(), &Reponse::refus(code), false, true)?;
                    return finir(&mut liaison);
                }
            };
            recue.origine.clone_from(&origine);
            // Quand beaucoup de monde attend, chacun rend sa place.
            let charge = self.connexions.load(Ordering::Relaxed) > CONNEXIONS_MAX * 3 / 4;
            let ferme = charge
                || recue.ancienne
                || entete(&recue.entetes, "connection")
                    .is_some_and(|c| c.to_ascii_lowercase().contains("close"));
            liaison.get_ref().patienter(DELAI)?;
            self.repondre(liaison.get_mut(), recue, ferme)?;
            if ferme {
                return finir(&mut liaison);
            }
        }
    }

    fn repondre(&self, flux: &mut TcpStream, recue: Recue, ferme: bool) -> io::Result<()> {
        let sans_corps = recue.methode == "HEAD";
        let lecture = sans_corps || recue.methode == "GET";
        if lecture {
            if let Some(demande) = recue.chemin.strip_prefix("/_atlas/") {
                if let Some((_, script)) = SCRIPTS.iter().find(|(nom, _)| *nom == demande) {
                    let mut r = Reponse::simple(200, "text/javascript; charset=utf-8", script);
                    r.entetes[1].1 = duree_de(&recue, self.atelier).into();
                    return rendre(flux, &r, sans_corps, ferme);
                }
                if demande == "version" && self.atelier {
                    let version = format!("{:x}", self.version());
                    let r = Reponse::simple(200, "text/plain", &version);
                    return rendre(flux, &r, sans_corps, ferme);
                }
            }
            if let Some(fichier) = self.fichier_public(&recue.chemin) {
                return self.rendre_fichier(flux, &recue, &fichier, ferme);
            }
            if let Some(r) = self.gardee(&recue) {
                return rendre(flux, &r, sans_corps, ferme);
            }
        }
        let reponse = self.confier(recue);
        rendre(flux, &reponse, sans_corps, ferme)
    }

    /// Donne la demande à un ouvrier et attend ce qu'il en fait.
    fn confier(&self, recue: Recue) -> Reponse {
        let (retour, reponse) = sync_channel(1);
        {
            let mut file = prendre(&self.file);
            if file.len() >= ATTENTES_MAX {
                return Reponse::refus(503);
            }
            file.push_back(Attente {
                recue,
                retour: Some(retour),
            });
        }
        self.signal.notify_one();
        use std::sync::mpsc::RecvTimeoutError::{Disconnected, Timeout};
        match reponse.recv_timeout(CALCUL_MAX) {
            Ok(reponse) => reponse,
            Err(Timeout) => Reponse::refus(504),
            Err(Disconnected) => Reponse::refus(500),
        }
    }

    /// La demande suivante, ou `None` après `delai` sans rien.
    pub fn suivante(&self, delai: Duration) -> Option<Attente> {
        let file = prendre(&self.file);
        let attendu = self
            .signal
            .wait_timeout_while(file, delai, |file| file.is_empty());
        let (mut file, _) = attendu.unwrap_or_else(PoisonError::into_inner);
        file.pop_front()
    }

    /// À lire avant de faire une page, et à rendre à [`Self::terminer`].
    pub fn epoque(&self) -> u64 {
        prendre(&self.pages).epoque
    }

    pub fn terminer(&self, attente: Attente, reponse: Reponse, epoque: u64) {
        let chemin = attente.recue.chemin;
        {
            let mut pages = prendre(&self.pages);
            for oublie in &reponse.oublies {
                pages.epoque += 1;
                pages.retirer(oublie);
            }
            let lecture = matches!(attente.recue.methode.as_str(), "GET" | "HEAD");
            if lecture && reponse.garde != Garde::Non && !self.atelier && pages.epoque == epoque {
                pages.retirer(&chemin);
                let tient = pages.faites.len() < PAGES_MAX
                    && pages.octets + reponse.corps.len() <= PAGES_OCTETS_MAX;
                if tient {
                    pages.octets += reponse.corps.len();
                    let page = Page {
                        reponse: reponse.clone(),
                        faite: Instant::now(),
                        en_cours: false,
                    };
                    pages.faites.insert(chemin, page);
                }
            } else if let Some(page) = pages.faites.get_mut(&chemin) {
                // Elle n'a pas pu se refaire : la prochaine visite réessaiera.
                page.en_cours = false;
            }
        }
        if let Some(retour) = attente.retour {
            // Le client a pu se lasser.
            let _ = retour.try_send(reponse);
        }
    }

    /// Une page déjà faite. Trop vieille, elle sert encore cette fois, et un
    /// ouvrier la refait pour la suivante : personne n'attend.
    fn gardee(&self, recue: &Recue) -> Option<Reponse> {
        let mut pages = prendre(&self.pages);
        let page = pages.faites.get_mut(&recue.chemin)?;
        let reponse = page.reponse.clone();
        let vieille = match reponse.garde {
            Garde::Secondes(n) => page.faite.elapsed() >= Duration::from_secs(n),
            _ => false,
        };
        if vieille && !page.en_cours {
            let mut file = prendre(&self.file);
            if file.len() < ATTENTES_MAX {
                page.en_cours = true;
                // Ni cookie ni paramètre : la page est la même pour tous.
                file.push_back(Attente {
                    recue: Recue {
                        methode: "GET".into(),
                        chemin: recue.chemin.clone(),
                        parametres: Vec::new(),
                        entetes: Vec::new(),
                        corps: None,
                        origine: String::new(),
                        ancienne: false,
                    },
                    retour: None,
                });
                drop(file);
                self.signal.notify_one();
            }
        }
        Some(reponse)
    }

    /// Le fichier du dossier `public` qui a ce chemin.
    fn fichier_public(&self, chemin: &str) -> Option<PathBuf> {
        fichier_dans(&self.projet.join("public"), chemin)
    }

    fn rendre_fichier(
        &self,
        flux: &mut TcpStream,
        recue: &Recue,
        fichier: &Path,
        ferme: bool,
    ) -> io::Result<()> {
        let sans_corps = recue.methode == "HEAD";
        let ouvert = File::open(fichier).and_then(|f| f.metadata().map(|m| (f, m)));
        let Ok((mut ouvert, infos)) = ouvert else {
            return rendre(flux, &Reponse::refus(404), sans_corps, ferme);
        };
        let taille = infos.len();
        let date = infos.modified().ok();
        let date = date.and_then(|d| d.duration_since(UNIX_EPOCH).ok());
        let marque = format!("\"{taille:x}-{:x}\"", date.map_or(0, |d| d.as_nanos()));
        let mut tete = format!(
            "content-type: {}\r\nx-content-type-options: nosniff\r\naccept-ranges: bytes\r\netag: {marque}\r\ncache-control: {}\r\n",
            genre(fichier),
            duree_de(recue, self.atelier)
        );
        let connue = entete(&recue.entetes, "if-none-match")
            .is_some_and(|liste| liste.split(',').any(|m| m.trim() == marque));
        if connue {
            return flux.write_all(debut(304, &tete, None, ferme).as_bytes());
        }
        let morceau = entete(&recue.entetes, "range")
            .filter(|_| entete(&recue.entetes, "if-range").is_none_or(|m| m == marque))
            .and_then(|r| plage(r, taille));
        let (code, depuis, longueur) = match morceau {
            None => (200, 0, taille),
            Some(None) => {
                let _ = write!(tete, "content-range: bytes */{taille}\r\n");
                return flux.write_all(debut(416, &tete, Some(0), ferme).as_bytes());
            }
            Some(Some((a, b))) => {
                let _ = write!(tete, "content-range: bytes {a}-{b}/{taille}\r\n");
                (206, a, b - a + 1)
            }
        };
        flux.write_all(debut(code, &tete, Some(longueur), ferme).as_bytes())?;
        if !sans_corps {
            ouvert.seek(SeekFrom::Start(depuis))?;
            // Un fichier raccourci entre-temps : la longueur annoncée est
            // fausse, la connexion ne peut plus servir.
            if io::copy(&mut ouvert.take(longueur), flux)? != longueur {
                return Err(io::ErrorKind::UnexpectedEof.into());
            }
        }
        Ok(())
    }

    /// Nombre qui change avec les fichiers du projet.
    pub fn version(&self) -> u64 {
        let mut vue = prendre(&self.version);
        let recente = vue
            .0
            .is_some_and(|i| i.elapsed() < Duration::from_millis(150));
        if !recente {
            let mut somme = 0;
            empreinte(&self.projet, 0, &mut somme);
            *vue = (Some(Instant::now()), somme);
        }
        vue.1
    }
}

struct Place<'a>(&'a AtomicUsize);

impl Drop for Place<'_> {
    fn drop(&mut self) {
        self.0.fetch_sub(1, Ordering::AcqRel);
    }
}

/// Additionne ce qui distingue chaque fichier : l'ordre n'y change rien.
fn empreinte(dossier: &Path, niveau: usize, somme: &mut u64) {
    use std::hash::{DefaultHasher, Hash, Hasher};
    const A_PART: [&str; 6] = [
        "node_modules",
        "vendor",
        "sortie",
        "__pycache__",
        "target",
        "données",
    ];
    let Ok(contenu) = std::fs::read_dir(dossier) else {
        return;
    };
    for entree in contenu.flatten() {
        let nom = entree.file_name().to_string_lossy().into_owned();
        let Ok(infos) = entree.metadata() else {
            continue;
        };
        if nom.starts_with('.') || niveau == 0 && A_PART.contains(&nom.as_str()) {
            continue;
        }
        if infos.is_dir() {
            if niveau < 32 {
                empreinte(&entree.path(), niveau + 1, somme);
            }
            continue;
        }
        // Une base de données écrite par le site ne le recharge pas.
        let suivi = [
            "fe", "feron", "py", "css", "js", "html", "svg", "png", "jpg",
        ];
        let extension = Path::new(&nom).extension().and_then(|x| x.to_str());
        if !extension.is_some_and(|x| suivi.contains(&x)) {
            continue;
        }
        let mut melange = DefaultHasher::new();
        let date = infos.modified().unwrap_or(SystemTime::UNIX_EPOCH);
        (entree.path(), infos.len(), date).hash(&mut melange);
        *somme = somme.wrapping_add(melange.finish());
    }
}

/// `chemin`, qui vient du réseau, dans `dossier` et jamais ailleurs.
fn fichier_dans(dossier: &Path, chemin: &str) -> Option<PathBuf> {
    let mut fichier = dossier.to_path_buf();
    for nom in chemin.strip_prefix('/')?.split('/') {
        // Un nom caché, « .. », « C: », un flux Windows ou « \ » n'y sont pas.
        let refuse = nom.is_empty()
            || nom.starts_with('.') && nom != ".well-known"
            || nom.ends_with(['.', ' '])
            || nom.contains(['\\', ':', '\0']);
        if refuse {
            return None;
        }
        fichier.push(nom);
    }
    fichier.is_file().then_some(fichier)
}

/// Une adresse avec `?v=…` change quand son contenu change.
fn duree_de(recue: &Recue, atelier: bool) -> &'static str {
    match !atelier && recue.parametres.iter().any(|(nom, _)| nom == "v") {
        true => "public, max-age=31536000, immutable",
        false => "no-cache",
    }
}

/// `bytes=0-99` ; `None` si la demande ne se comprend pas, `Some(None)` si le
/// fichier est trop court.
fn plage(ecrite: &str, taille: u64) -> Option<Option<(u64, u64)>> {
    let (a, b) = ecrite.strip_prefix("bytes=")?.split_once('-')?;
    let nombre = |t: &str| t.trim().parse::<u64>().ok();
    let (a, b) = match (a.trim().is_empty(), b.trim().is_empty()) {
        (true, _) => (taille.saturating_sub(nombre(b)?), taille.checked_sub(1)),
        (false, true) => (nombre(a)?, taille.checked_sub(1)),
        (false, false) => {
            let (a, b) = (nombre(a)?, nombre(b)?);
            if b < a {
                return None;
            }
            (a, taille.checked_sub(1).map(|fin| b.min(fin)))
        }
    };
    Some(b.filter(|b| a <= *b).map(|b| (a, b)))
}

fn debut(code: u16, tete: &str, longueur: Option<u64>, ferme: bool) -> String {
    let mut message = format!("HTTP/1.1 {code} {}\r\n{tete}", raison(code));
    if let Some(n) = longueur {
        let _ = write!(message, "content-length: {n}\r\n");
    }
    message += match ferme {
        true => "connection: close\r\n\r\n",
        false => "\r\n",
    };
    message
}

fn rendre(
    flux: &mut TcpStream,
    reponse: &Reponse,
    sans_corps: bool,
    ferme: bool,
) -> io::Result<()> {
    let mut tete = String::new();
    for (nom, contenu) in &reponse.entetes {
        let _ = write!(tete, "{nom}: {contenu}\r\n");
    }
    let vide = matches!(reponse.code, 204 | 304);
    let longueur = (!vide).then_some(reponse.corps.len() as u64);
    let mut message = debut(reponse.code, &tete, longueur, ferme).into_bytes();
    if !vide && !sans_corps {
        message.extend_from_slice(&reponse.corps);
    }
    flux.write_all(&message)
}

/// Fermer avec des octets non lus effacerait la réponse en route.
fn finir(liaison: &mut BufReader<TcpStream>) -> io::Result<()> {
    let flux = liaison.get_ref();
    flux.shutdown(Shutdown::Write)?;
    flux.set_read_timeout(Some(Duration::from_millis(200)))?;
    let fin = Instant::now() + Duration::from_secs(1);
    let mut perdus = [0; 4096];
    while Instant::now() < fin && liaison.read(&mut perdus)? > 0 {}
    Ok(())
}

fn genre(fichier: &Path) -> &'static str {
    let extension = fichier.extension().and_then(|x| x.to_str()).unwrap_or("");
    match extension.to_ascii_lowercase().as_str() {
        "html" | "htm" => "text/html; charset=utf-8",
        "css" => "text/css; charset=utf-8",
        "js" | "mjs" => "text/javascript; charset=utf-8",
        "json" | "map" => "application/json; charset=utf-8",
        "webmanifest" => "application/manifest+json",
        "txt" | "md" | "fe" => "text/plain; charset=utf-8",
        "xml" => "application/xml; charset=utf-8",
        "csv" => "text/csv; charset=utf-8",
        "svg" => "image/svg+xml",
        "png" => "image/png",
        "jpg" | "jpeg" => "image/jpeg",
        "gif" => "image/gif",
        "webp" => "image/webp",
        "avif" => "image/avif",
        "ico" => "image/x-icon",
        "woff2" => "font/woff2",
        "woff" => "font/woff",
        "ttf" => "font/ttf",
        "otf" => "font/otf",
        "wasm" => "application/wasm",
        "pdf" => "application/pdf",
        "mp3" => "audio/mpeg",
        "ogg" => "audio/ogg",
        "wav" => "audio/wav",
        "mp4" => "video/mp4",
        "webm" => "video/webm",
        "zip" => "application/zip",
        _ => "application/octet-stream",
    }
}

#[cfg(test)]
mod essais {
    use super::*;

    #[test]
    fn rien_ne_sort_de_public() {
        let ici = std::env::temp_dir().join(format!("atlas-public-{}", std::process::id()));
        std::fs::create_dir_all(ici.join("public/a")).unwrap();
        for nom in ["secret.txt", "public/a/b.txt", "public/.cache"] {
            std::fs::write(ici.join(nom), "x").unwrap();
        }
        let public = ici.join("public");
        assert!(fichier_dans(&public, "/a/b.txt").is_some());
        for refuse in [
            "/../secret.txt",
            "/a/../../secret.txt",
            "/..\\secret.txt",
            "/.cache",
            "//secret.txt",
            "/a",
            "/",
            "",
            "/a/b.txt::$DATA",
            "/a/b.txt.",
        ] {
            assert_eq!(fichier_dans(&public, refuse), None, "{refuse}");
        }
        std::fs::remove_dir_all(ici).unwrap();
    }

    #[test]
    fn plages() {
        assert_eq!(plage("bytes=0-99", 1000), Some(Some((0, 99))));
        assert_eq!(plage("bytes=990-2000", 1000), Some(Some((990, 999))));
        assert_eq!(plage("bytes=990-", 1000), Some(Some((990, 999))));
        assert_eq!(plage("bytes=-10", 1000), Some(Some((990, 999))));
        assert_eq!(plage("bytes=1000-", 1000), Some(None));
        assert_eq!(plage("bytes=0-", 0), Some(None));
        assert_eq!(plage("bytes=5-1", 1000), None);
        assert_eq!(plage("octets=0-1", 1000), None);
    }
}
