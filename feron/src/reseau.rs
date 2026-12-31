//! Module `réseau` : HTTP/1.1, côté client et côté serveur, sans dépendance.
//!
//! HTTPS vient de l'extérieur, par [`Protection`] : ni le chiffrement ni la
//! vérification des certificats ne s'écrivent ici.
//!
//! Tout ce qui arrive du réseau est borné : lignes, entêtes, corps, attentes.

use crate::erreurs::{Erreur, Etendue, Genre};
use crate::eval::{situe, Evaluateur, Resultat};
use crate::internes::{attendu, erreur_de_valeur, Interne};
use crate::parallele::Tache;
use crate::valeurs::{Dico, Valeur, TEXTE_MAX};
use std::fmt::Write as _;
use std::io::{self, BufRead, BufReader, Read, Write};
use std::net::{IpAddr, Ipv6Addr, Shutdown, SocketAddr, TcpListener, TcpStream, ToSocketAddrs};
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::mpsc::{sync_channel, Receiver, SyncSender, TrySendError};
use std::sync::{Arc, Mutex};
use std::thread::JoinHandle;
use std::time::{Duration, Instant};

/// Taille de toutes les lignes avant le corps.
const ENTETE_MAX: usize = 64 * 1024;
const ENTETES_MAX: usize = 200;
/// Une connexion inemployée plus longtemps a sans doute été fermée en face.
const REPOS_MAX: Duration = Duration::from_secs(10);
const CONNEXIONS_MAX: usize = 8;
/// Connexions lues en même temps par un service, et demandes lues qu'il peut
/// garder en attente. Au-delà, le client reçoit un refus.
const LECTURES_MAX: usize = 64;
/// Temps donné à un client pour finir d'envoyer ce que personne ne lira.
const VIDAGE_MAX: Duration = Duration::from_secs(1);
/// Le corps d'une réponse dispose de ce nombre de fois le délai, plus une
/// seconde par [`DEBIT_MIN`] octets reçus.
const DELAIS_PAR_CORPS: u32 = 10;
const DEBIT_MIN: u64 = 1024;
/// Ces entêtes ne suivent pas une redirection vers un autre serveur.
const PRIVES: [&str; 3] = ["authorization", "cookie", "proxy-authorization"];
/// Ceux-là décrivent le corps : ils partent avec lui.
const DU_CORPS: [&str; 4] = [
    "content-type",
    "content-encoding",
    "content-language",
    "content-location",
];
/// Ceux-là décrivent le message lui-même : les laisser au programme
/// permettrait d'en glisser un second dans le premier.
const RESERVES: [&str; 4] = ["host", "content-length", "transfer-encoding", "connection"];

/// Échange en cours avec une autre machine.
pub trait Flux: Read + Write {
    /// Durée maximale de chaque attente.
    fn patienter(&self, delai: Duration) -> io::Result<()>;
}

impl Flux for Box<dyn Flux> {
    fn patienter(&self, delai: Duration) -> io::Result<()> {
        (**self).patienter(delai)
    }
}

impl Flux for TcpStream {
    fn patienter(&self, delai: Duration) -> io::Result<()> {
        self.set_read_timeout(Some(delai))?;
        self.set_write_timeout(Some(delai))
    }
}

/// Protège une connexion pour HTTPS, et vérifie que le certificat est valable
/// pour cet hôte.
pub trait Protection: Sync {
    fn proteger(&self, hote: &str, flux: TcpStream) -> io::Result<Box<dyn Flux>>;
}

/// Pourquoi un échange n'a pas eu lieu.
#[derive(Debug, PartialEq)]
pub(crate) enum Panne {
    /// Le programme a donné une valeur que HTTP n'accepte pas.
    Valeur(String),
    Reseau(String),
}

type Issue<T> = Result<T, Panne>;

fn valeur<T>(message: impl Into<String>) -> Issue<T> {
    Err(Panne::Valeur(message.into()))
}

fn reseau<T>(message: impl Into<String>) -> Issue<T> {
    Err(Panne::Reseau(message.into()))
}

pub(crate) type Entetes = Vec<(String, String)>;

#[derive(Clone, Debug, PartialEq)]
struct Adresse {
    protegee: bool,
    hote: String,
    port: u16,
    /// Chemin et question, prêts à envoyer.
    cible: String,
}

impl Adresse {
    fn lire(ecrite: &str) -> Issue<Self> {
        if ecrite.chars().any(|c| c <= ' ' || c.is_control()) {
            return valeur("une adresse web n'a ni espace ni retour à la ligne");
        }
        let debut = ecrite.split("://").next().unwrap_or("");
        let protegee = match debut.to_ascii_lowercase().as_str() {
            "https" => true,
            "http" => false,
            _ => {
                return valeur(format!(
                    "une adresse web commence par https:// ou http://, reçu : {ecrite}"
                ))
            }
        };
        let illisible = || Panne::Valeur(format!("adresse web illisible : {ecrite}"));
        let reste = ecrite.get(debut.len() + 3..).ok_or_else(illisible)?;
        let fin = reste.find(['/', '?', '#']).unwrap_or(reste.len());
        let (serveur, suite) = reste.split_at(fin);
        if serveur.contains('@') {
            return valeur(
                "un mot de passe ne s'écrit pas dans une adresse : utilisez les entêtes",
            );
        }
        let coupe = match serveur.rfind(']') {
            Some(crochet) => crochet + 1,
            None => serveur.find(':').unwrap_or(serveur.len()),
        };
        let (hote, port) = serveur.split_at(coupe);
        let port = match port.strip_prefix(':') {
            None if port.is_empty() => {
                if protegee {
                    443
                } else {
                    80
                }
            }
            Some(chiffres) if chiffres.bytes().all(|c| c.is_ascii_digit()) => chiffres
                .parse()
                .ok()
                .filter(|port| *port > 0)
                .ok_or_else(illisible)?,
            _ => return Err(illisible()),
        };
        Ok(Self {
            protegee,
            hote: nom_d_hote(hote).ok_or_else(illisible)?,
            port,
            cible: cible(suite),
        })
    }

    /// Adresse désignée par `suite` depuis celle-ci.
    fn suivre(&self, suite: &str) -> Issue<Self> {
        let suite: String = suite.trim().replace(' ', "%20");
        let avant_chemin = suite.find(['/', '?', '#']).unwrap_or(suite.len());
        if suite[..avant_chemin].contains(':') {
            return Self::lire(&suite);
        }
        let protocole = if self.protegee { "https" } else { "http" };
        if suite.starts_with("//") {
            return Self::lire(&format!("{protocole}:{suite}"));
        }
        let (ici, _) = self.cible.split_once('?').unwrap_or((&self.cible, ""));
        let complete = match suite.chars().next() {
            Some('/') => suite,
            Some('?') => format!("{ici}{suite}"),
            None | Some('#') => self.cible.clone(),
            _ => {
                let dossier = ici.rfind('/').map_or("/", |rang| &ici[..=rang]);
                format!("{dossier}{suite}")
            }
        };
        Ok(Self {
            cible: cible(&complete),
            ..self.clone()
        })
    }

    fn meme_serveur(&self, autre: &Self) -> bool {
        self.protegee == autre.protegee && self.hote == autre.hote && self.port == autre.port
    }

    /// Hôte et port, comme dans une adresse.
    fn serveur(&self) -> String {
        match (self.protegee, self.port) {
            (true, 443) | (false, 80) => self.hote.clone(),
            (_, port) => format!("{}:{port}", self.hote),
        }
    }

    fn ecrite(&self) -> String {
        let protocole = if self.protegee { "https" } else { "http" };
        format!("{protocole}://{}{}", self.serveur(), self.cible)
    }

    /// L'hôte sans les crochets d'une adresse IPv6.
    fn nu(&self) -> &str {
        self.hote.trim_start_matches('[').trim_end_matches(']')
    }
}

/// Nom de machine en minuscules et en ASCII, ou rien s'il est impossible.
fn nom_d_hote(ecrit: &str) -> Option<String> {
    if let Some(ip) = ecrit.strip_prefix('[') {
        let ip: Ipv6Addr = ip.strip_suffix(']')?.parse().ok()?;
        return Some(format!("[{ip}]"));
    }
    let nom = crate::unicode::composer(ecrit).to_lowercase();
    let mut parties = Vec::new();
    for partie in nom.trim_end_matches('.').split('.') {
        let ascii = match partie.is_ascii() {
            true => partie.to_string(),
            false if partie.chars().all(|c| c.is_alphanumeric() || c == '-') => {
                format!("xn--{}", punycode(partie)?)
            }
            false => return None,
        };
        let permis = |c: u8| c.is_ascii_alphanumeric() || c == b'-' || c == b'_';
        if ascii.is_empty() || ascii.len() > 63 || !ascii.bytes().all(permis) {
            return None;
        }
        parties.push(ascii);
    }
    Some(parties.join(".")).filter(|nom| nom.len() <= 253)
}

/// Écriture en ASCII d'un nom accentué (RFC 3492).
fn punycode(nom: &str) -> Option<String> {
    let lettres: Vec<u32> = nom.chars().map(u32::from).collect();
    let mut ecrit: String = nom.chars().filter(char::is_ascii).collect();
    let simples = ecrit.len() as u32;
    if simples > 0 {
        ecrit.push('-');
    }
    let (mut n, mut delta, mut biais, mut faits) = (128_u32, 0_u32, 72_u32, simples);
    while (faits as usize) < lettres.len() {
        let suivant = *lettres.iter().filter(|c| **c >= n).min()?;
        delta = delta.checked_add((suivant - n).checked_mul(faits + 1)?)?;
        n = suivant;
        for c in &lettres {
            if *c < n {
                delta = delta.checked_add(1)?;
            }
            if *c != n {
                continue;
            }
            let (mut q, mut k) = (delta, 36_u32);
            loop {
                let seuil = k.saturating_sub(biais).clamp(1, 26);
                let chiffre = match q < seuil {
                    true => q,
                    false => seuil + (q - seuil) % (36 - seuil),
                };
                ecrit.push(match chiffre {
                    0..=25 => (b'a' + chiffre as u8) as char,
                    _ => (b'0' + (chiffre - 26) as u8) as char,
                });
                if q < seuil {
                    break;
                }
                q = (q - seuil) / (36 - seuil);
                k += 36;
            }
            // Adaptation du biais.
            let mut d = if faits == simples {
                delta / 700
            } else {
                delta / 2
            };
            d += d / (faits + 1);
            let mut tours = 0;
            while d > 455 {
                d /= 35;
                tours += 36;
            }
            biais = tours + 36 * d / (d + 38);
            delta = 0;
            faits += 1;
        }
        delta = delta.checked_add(1)?;
        n += 1;
    }
    Some(ecrit)
}

/// Chemin et question prêts à envoyer : sans `..`, sans accents.
fn cible(suite: &str) -> String {
    let suite = suite.split('#').next().unwrap_or("");
    let (chemin, question) = match suite.split_once('?') {
        Some((chemin, question)) => (chemin, Some(question)),
        None => (suite, None),
    };
    let mut parties: Vec<&str> = Vec::new();
    let morceaux: Vec<&str> = chemin.split('/').skip(1).collect();
    for (rang, morceau) in morceaux.iter().enumerate() {
        let dernier = rang + 1 == morceaux.len();
        match *morceau {
            "." | ".." => {
                if *morceau == ".." {
                    parties.pop();
                }
                if dernier {
                    parties.push("");
                }
            }
            autre => parties.push(autre),
        }
    }
    let mut ecrite = format!("/{}", coder(&parties.join("/"), b"/%:@!$&'()*+,;=~-._"));
    if let Some(question) = question {
        ecrite.push('?');
        ecrite += &coder(question, b"/%:@!$&'()*+,;=~-._?");
    }
    ecrite
}

/// Remplace par `%XX` tout octet qui n'est ni une lettre, ni un chiffre, ni
/// dans `gardes`.
pub(crate) fn coder(texte: &str, gardes: &[u8]) -> String {
    let mut ecrit = String::with_capacity(texte.len());
    for octet in texte.bytes() {
        if octet.is_ascii_alphanumeric() || gardes.contains(&octet) {
            ecrit.push(octet as char);
        } else {
            let _ = write!(ecrit, "%{octet:02X}");
        }
    }
    ecrit
}

/// L'inverse. Ce qui ne donne pas de l'UTF-8 est remplacé par « � ».
pub(crate) fn decoder(ecrit: &str, plus: bool) -> String {
    let octets = ecrit.as_bytes();
    let chiffre = |rang: usize| octets.get(rang).and_then(|c| (*c as char).to_digit(16));
    let (mut lus, mut i) = (Vec::with_capacity(octets.len()), 0);
    while i < octets.len() {
        match (octets[i], chiffre(i + 1), chiffre(i + 2)) {
            (b'%', Some(a), Some(b)) => {
                lus.push((a * 16 + b) as u8);
                i += 3;
            }
            (octet, ..) => {
                lus.push(if plus && octet == b'+' { b' ' } else { octet });
                i += 1;
            }
        }
    }
    String::from_utf8_lossy(&lus).into_owned()
}

/// Texte d'un corps selon l'alphabet que son entête annonce. Rien si ce n'est
/// pas un texte.
fn texte_du_corps(octets: Vec<u8>, entetes: &Entetes) -> Option<String> {
    /// De 0x80 à 0x9F, ce que les navigateurs lisent sous le nom ISO-8859-1.
    const WINDOWS: &str = "€\u{81}‚ƒ„…†‡ˆ‰Š‹Œ\u{8d}Ž\u{8f}\u{90}‘’“”•–—˜™š›œ\u{9d}žŸ";
    let genre = entete(entetes, "content-type").unwrap_or("").to_lowercase();
    let alphabet = genre.split("charset=").nth(1).unwrap_or("utf-8");
    let alphabet = alphabet.split(';').next().unwrap_or("");
    match alphabet.trim().trim_matches('"') {
        "iso-8859-1" | "latin1" | "windows-1252" | "iso-8859-15" => {
            let euro = alphabet.contains("8859-15");
            let lettre = |octet: u8| match octet {
                0x80..=0x9F => WINDOWS
                    .chars()
                    .nth(usize::from(octet - 0x80))
                    .unwrap_or('�'),
                0xA4 if euro => '€',
                octet => octet as char,
            };
            Some(octets.into_iter().map(lettre).collect())
        }
        _ => {
            let texte = String::from_utf8(octets).ok()?;
            Some(match texte.strip_prefix('\u{feff}') {
                Some(suite) => suite.into(),
                None => texte,
            })
        }
    }
}

pub(crate) fn entete<'a>(entetes: &'a Entetes, nom: &str) -> Option<&'a str> {
    let trouve = entetes.iter().find(|(n, _)| n == nom);
    trouve.map(|(_, v)| v.as_str())
}

/// Vérifie les entêtes d'un programme et met leurs noms en minuscules.
pub(crate) fn verifier(entetes: Entetes) -> Issue<Entetes> {
    let mut faits: Entetes = Vec::with_capacity(entetes.len());
    for (nom, contenu) in entetes {
        let nom = nom.to_ascii_lowercase();
        let permis = |c: u8| c.is_ascii_alphanumeric() || b"!#$%&'*+-.^_`|~".contains(&c);
        if nom.is_empty() || !nom.bytes().all(permis) {
            return valeur(format!("« {nom} » n'est pas un nom d'entête"));
        }
        if RESERVES.contains(&nom.as_str()) {
            return valeur(format!("Feron écrit lui-même l'entête « {nom} »"));
        }
        if contenu.chars().any(|c| c.is_control() && c != '\t') {
            return valeur(format!(
                "l'entête « {nom} » contient un caractère invisible"
            ));
        }
        // Le dernier l'emporte, sauf pour les cookies qu'un serveur dépose.
        if nom != "set-cookie" {
            faits.retain(|(n, _)| *n != nom);
        }
        faits.push((nom, contenu));
    }
    Ok(faits)
}

type Liaison = BufReader<Box<dyn Flux>>;

/// Lecture qui doit finir avant une heure fixée : sans cela, qui envoie octet
/// par octet nous retiendrait sans fin.
struct Presse<'a, F>(&'a mut BufReader<F>, Instant);

impl<F: Flux> Presse<'_, F> {
    fn regler(&self) -> io::Result<()> {
        if !self.0.buffer().is_empty() {
            return Ok(());
        }
        let reste = self.1.saturating_duration_since(Instant::now());
        match reste.is_zero() {
            true => Err(io::ErrorKind::TimedOut.into()),
            false => self.0.get_ref().patienter(reste),
        }
    }
}

impl<F: Flux> Read for Presse<'_, F> {
    fn read(&mut self, vers: &mut [u8]) -> io::Result<usize> {
        self.regler()?;
        self.0.read(vers)
    }
}

impl<F: Flux> BufRead for Presse<'_, F> {
    fn fill_buf(&mut self) -> io::Result<&[u8]> {
        self.regler()?;
        self.0.fill_buf()
    }

    fn consume(&mut self, n: usize) {
        self.0.consume(n);
    }
}

/// Corps d'une réponse : chaque attente dure au plus `delai`, et le tout doit
/// avancer. Un gros corps a le temps qu'il lui faut ; un envoi au compte-gouttes
/// ne nous retient pas sans fin.
struct Corps<'a, F> {
    liaison: &'a mut BufReader<F>,
    delai: Duration,
    debut: Instant,
    recus: u64,
}

impl<'a, F: Flux> Corps<'a, F> {
    fn nouveau(liaison: &'a mut BufReader<F>, delai: Duration) -> Self {
        Self {
            liaison,
            delai,
            debut: Instant::now(),
            recus: 0,
        }
    }

    fn reste(&self) -> Duration {
        let merite = Duration::from_secs(self.recus / DEBIT_MIN);
        (self.delai * DELAIS_PAR_CORPS + merite).saturating_sub(self.debut.elapsed())
    }

    /// Règle l'attente suivante. Vrai si le temps laissé au corps l'écourte.
    fn regler(&self) -> io::Result<bool> {
        if !self.liaison.buffer().is_empty() {
            return Ok(false);
        }
        let reste = self.reste();
        if reste.is_zero() {
            return Err(trop_lente());
        }
        self.liaison.get_ref().patienter(reste.min(self.delai))?;
        Ok(reste < self.delai)
    }
}

fn trop_lente() -> io::Error {
    io::Error::other("la réponse arrive trop lentement")
}

/// Une attente écourtée qui expire : c'est le corps entier qui a trop duré.
fn juger(cause: io::Error, ecourtee: bool) -> io::Error {
    match ecourtee && lent(&cause) {
        true => trop_lente(),
        false => cause,
    }
}

impl<F: Flux> Read for Corps<'_, F> {
    fn read(&mut self, vers: &mut [u8]) -> io::Result<usize> {
        let ecourtee = self.regler()?;
        let n = self.liaison.read(vers).map_err(|e| juger(e, ecourtee))?;
        self.recus += n as u64;
        Ok(n)
    }
}

impl<F: Flux> BufRead for Corps<'_, F> {
    fn fill_buf(&mut self) -> io::Result<&[u8]> {
        let ecourtee = self.regler()?;
        self.liaison.fill_buf().map_err(|e| juger(e, ecourtee))
    }

    fn consume(&mut self, n: usize) {
        self.recus += n as u64;
        self.liaison.consume(n);
    }
}

/// Lit une ligne, sans sa fin. `reste` : octets encore permis.
fn ligne(liaison: &mut impl BufRead, reste: &mut usize) -> io::Result<String> {
    let mut lue = Vec::new();
    let permis = *reste as u64 + 1;
    let n = liaison.by_ref().take(permis).read_until(b'\n', &mut lue)?;
    if n == 0 {
        return Err(io::ErrorKind::UnexpectedEof.into());
    }
    if n > *reste {
        return Err(io::Error::other("les entêtes sont trop longs"));
    }
    *reste -= n;
    if lue.pop() != Some(b'\n') {
        return Err(io::ErrorKind::UnexpectedEof.into());
    }
    if lue.last() == Some(&b'\r') {
        lue.pop();
    }
    Ok(match String::from_utf8(lue) {
        Ok(lue) => lue,
        // Les anciens serveurs écrivent en ISO-8859-1.
        Err(autre) => autre.into_bytes().into_iter().map(char::from).collect(),
    })
}

fn lire_entetes(liaison: &mut impl BufRead, reste: &mut usize) -> io::Result<Entetes> {
    let mut entetes: Entetes = Vec::new();
    loop {
        let lue = ligne(liaison, reste)?;
        if lue.is_empty() {
            return Ok(entetes);
        }
        let mauvais = || io::Error::other("un entête est illisible");
        let (nom, contenu) = lue.split_once(':').ok_or_else(mauvais)?;
        if nom.is_empty() || nom.contains([' ', '\t']) {
            return Err(mauvais());
        }
        if entetes.len() == ENTETES_MAX {
            return Err(io::Error::other("il y a trop d'entêtes"));
        }
        let (nom, contenu) = (nom.to_ascii_lowercase(), contenu.trim());
        match entetes.iter_mut().find(|(n, _)| *n == nom) {
            // Deux longueurs différentes : impossible de savoir où finit le message.
            Some((_, deja)) if nom == "content-length" => {
                if deja != contenu {
                    return Err(mauvais());
                }
            }
            Some((_, deja)) => {
                // Un cookie peut contenir une virgule.
                *deja += if nom == "set-cookie" { "\n" } else { ", " };
                *deja += contenu;
            }
            None => entetes.push((nom, contenu.into())),
        }
    }
}

/// Façon dont la fin d'un corps se reconnaît.
enum Longueur {
    Connue(u64),
    Morceaux,
    /// Jusqu'à la fermeture : une réponse seulement.
    Fermeture,
}

fn longueur(entetes: &Entetes) -> io::Result<Option<Longueur>> {
    let illisible = || io::Error::other("la longueur du message est illisible");
    if let Some(codage) = entete(entetes, "transfer-encoding") {
        return match codage.eq_ignore_ascii_case("chunked") {
            true => Ok(Some(Longueur::Morceaux)),
            false => Err(io::Error::other(format!("codage inconnu : {codage}"))),
        };
    }
    let Some(ecrite) = entete(entetes, "content-length") else {
        return Ok(None);
    };
    if !ecrite.bytes().all(|c| c.is_ascii_digit()) {
        return Err(illisible());
    }
    Ok(Some(Longueur::Connue(
        ecrite.parse().map_err(|_| illisible())?,
    )))
}

fn trop_long(maximum: u64) -> io::Error {
    io::Error::new(
        io::ErrorKind::FileTooLarge,
        format!("elle dépasse {maximum} octets"),
    )
}

/// Copie exactement `n` octets.
fn transvaser(source: &mut impl Read, vers: &mut dyn Write, n: u64) -> io::Result<()> {
    match io::copy(&mut source.take(n), vers)? == n {
        true => Ok(()),
        false => Err(io::ErrorKind::UnexpectedEof.into()),
    }
}

fn lire_corps(
    liaison: &mut impl BufRead,
    longueur: Longueur,
    maximum: u64,
    vers: &mut dyn Write,
) -> io::Result<()> {
    match longueur {
        Longueur::Connue(n) if n > maximum => Err(trop_long(maximum)),
        Longueur::Connue(n) => transvaser(liaison, vers, n),
        Longueur::Fermeture => {
            let n = io::copy(&mut liaison.by_ref().take(maximum.saturating_add(1)), vers)?;
            match n > maximum {
                true => Err(trop_long(maximum)),
                false => Ok(()),
            }
        }
        Longueur::Morceaux => {
            let mut total = 0_u64;
            loop {
                let taille = ligne(liaison, &mut 1024)?;
                let taille = taille.split(';').next().unwrap_or("").trim();
                let chiffres = taille.bytes().all(|c| c.is_ascii_hexdigit());
                let taille = u64::from_str_radix(taille, 16)
                    .ok()
                    .filter(|_| chiffres)
                    .ok_or_else(|| io::Error::other("un morceau du message est illisible"))?;
                if taille == 0 {
                    // Des entêtes peuvent suivre : personne ne les demande.
                    lire_entetes(liaison, &mut ENTETE_MAX.clone())?;
                    return Ok(());
                }
                total = total.saturating_add(taille);
                if total > maximum {
                    return Err(trop_long(maximum));
                }
                transvaser(liaison, vers, taille)?;
                if !ligne(liaison, &mut 2)?.is_empty() {
                    return Err(io::Error::other("un morceau du message est illisible"));
                }
            }
        }
    }
}

/// Connexion gardée pour la demande suivante au même serveur.
pub(crate) struct Connexion {
    adresse: Adresse,
    depuis: Instant,
    liaison: Liaison,
}

pub(crate) struct Demande<'a> {
    pub methode: &'a str,
    pub adresse: &'a str,
    pub entetes: Entetes,
    pub corps: Option<&'a str>,
    pub delai: Duration,
    pub maximum: u64,
    pub redirections: usize,
}

pub(crate) struct Reponse {
    pub adresse: String,
    pub code: u16,
    pub entetes: Entetes,
    /// Rien si le corps n'est pas un texte.
    pub texte: Option<String>,
}

/// Où va le corps d'une réponse.
pub(crate) enum Vers<'a> {
    Memoire,
    /// Le fichier n'est créé que pour une réponse réussie.
    Fichier(&'a mut dyn FnMut() -> io::Result<std::fs::File>),
}

pub(crate) struct Client<'a> {
    pub protection: Option<&'static dyn Protection>,
    pub gardees: &'a mut Vec<Connexion>,
}

impl Client<'_> {
    /// Envoie une demande et suit les redirections.
    pub fn demander(&mut self, d: Demande, mut vers: Vers) -> Issue<Reponse> {
        let methode_valable = |m: &str| !m.is_empty() && m.bytes().all(|c| c.is_ascii_uppercase());
        if !methode_valable(d.methode) || d.methode == "CONNECT" {
            return valeur(format!("« {} » n'est pas une méthode HTTP", d.methode));
        }
        let mut entetes = verifier(d.entetes)?;
        for (nom, contenu) in [
            ("user-agent", "feron"),
            ("accept", "*/*"),
            // Aucun corps compressé : le noyau ne sait pas le lire.
            ("accept-encoding", "identity"),
        ] {
            if entete(&entetes, nom).is_none() {
                entetes.push((nom.into(), contenu.into()));
            }
        }
        let (mut methode, mut corps) = (d.methode, d.corps);
        let depart = Adresse::lire(d.adresse)?;
        let mut adresse = depart.clone();
        for _ in 0..=d.redirections {
            let reponse = self.echanger(
                methode, &adresse, &entetes, corps, d.delai, d.maximum, &mut vers,
            )?;
            let suite = match reponse.code {
                301 | 302 | 303 | 307 | 308 => entete(&reponse.entetes, "location"),
                _ => None,
            };
            let Some(suite) = suite.filter(|_| d.redirections > 0) else {
                return Ok(reponse);
            };
            let Ok(suivante) = adresse.suivre(suite) else {
                return reseau(format!(
                    "{} renvoie vers une adresse illisible",
                    adresse.ecrite()
                ));
            };
            if adresse.protegee && !suivante.protegee {
                return reseau(format!(
                    "{} renvoie vers une adresse non protégée",
                    adresse.ecrite()
                ));
            }
            if !suivante.meme_serveur(&adresse) {
                entetes.retain(|(nom, _)| !PRIVES.contains(&nom.as_str()));
            }
            // Comme les navigateurs : seuls 307 et 308 renvoient le même message.
            if matches!(reponse.code, 301..=303) && methode != "HEAD" {
                (methode, corps) = ("GET", None);
                entetes.retain(|(nom, _)| !DU_CORPS.contains(&nom.as_str()));
            }
            adresse = suivante;
        }
        reseau(format!(
            "plus de {} redirections depuis {}",
            d.redirections,
            depart.ecrite()
        ))
    }

    #[allow(clippy::too_many_arguments)]
    fn echanger(
        &mut self,
        methode: &str,
        adresse: &Adresse,
        entetes: &Entetes,
        corps: Option<&str>,
        delai: Duration,
        maximum: u64,
        vers: &mut Vers,
    ) -> Issue<Reponse> {
        let mut message = format!(
            "{methode} {} HTTP/1.1\r\nhost: {}\r\n",
            adresse.cible,
            adresse.serveur()
        );
        for (nom, contenu) in entetes {
            let _ = write!(message, "{nom}: {contenu}\r\n");
        }
        if corps.is_some() || matches!(methode, "POST" | "PUT" | "PATCH") {
            let _ = write!(message, "content-length: {}\r\n", corps.map_or(0, str::len));
        }
        message += "\r\n";
        message += corps.unwrap_or("");
        self.gardees.retain(|c| c.depuis.elapsed() < REPOS_MAX);
        // Le serveur a pu fermer une connexion gardée. Une demande qui modifie
        // quelque chose ne doit jamais partir deux fois : elle en ouvre une neuve.
        if matches!(methode, "GET" | "HEAD") {
            let connue = self
                .gardees
                .iter()
                .position(|c| c.adresse.meme_serveur(adresse));
            if let Some(rang) = connue {
                let mut liaison = self.gardees.remove(rang).liaison;
                let debut = liaison.get_ref().patienter(delai).and_then(|()| {
                    envoyer(&mut liaison, message.as_bytes(), Instant::now() + delai)
                });
                match debut {
                    Ok(debut) => {
                        return self
                            .recevoir(methode, adresse, liaison, debut, delai, maximum, vers)
                    }
                    Err(cause) if lent(&cause) => return Err(echec(adresse, delai, &cause)),
                    Err(_) => {}
                }
            }
        }
        let mut liaison = self.connecter(adresse, delai)?;
        let debut = envoyer(&mut liaison, message.as_bytes(), Instant::now() + delai)
            .map_err(|cause| echec(adresse, delai, &cause))?;
        self.recevoir(methode, adresse, liaison, debut, delai, maximum, vers)
    }

    fn connecter(&self, adresse: &Adresse, delai: Duration) -> Issue<Liaison> {
        let hote = adresse.nu();
        if adresse.protegee && self.protection.is_none() {
            return reseau("ce Feron a été construit sans HTTPS");
        }
        let machines = match hote.parse::<IpAddr>() {
            Ok(ip) => vec![(ip, adresse.port).into()],
            Err(_) => match (hote, adresse.port).to_socket_addrs() {
                Ok(trouvees) => trouvees.collect(),
                Err(_) => Vec::new(),
            },
        };
        let flux = joindre(adresse, &machines, delai)?;
        let regle = flux.set_nodelay(true).and_then(|()| flux.patienter(delai));
        regle.map_err(|cause| echec(adresse, delai, &cause))?;
        let flux: Box<dyn Flux> = match (adresse.protegee, self.protection) {
            (true, Some(protection)) => protection
                .proteger(hote, flux)
                .map_err(|cause| echec(adresse, delai, &cause))?,
            _ => Box::new(flux),
        };
        Ok(BufReader::new(flux))
    }

    #[allow(clippy::too_many_arguments)]
    fn recevoir(
        &mut self,
        methode: &str,
        adresse: &Adresse,
        mut liaison: Liaison,
        mut debut: String,
        delai: Duration,
        maximum: u64,
        vers: &mut Vers,
    ) -> Issue<Reponse> {
        let mut lire = || -> io::Result<(Reponse, bool)> {
            let mut reste = ENTETE_MAX;
            let mut presse = Presse(&mut liaison, Instant::now() + delai);
            let (code, moderne, entetes) = loop {
                let (code, moderne) = lire_statut(&debut)?;
                let entetes = lire_entetes(&mut presse, &mut reste)?;
                // Une réponse d'attente en annonce une autre.
                if !(100..200).contains(&code) {
                    break (code, moderne, entetes);
                }
                if code == 101 {
                    return Err(io::Error::other("il change de protocole"));
                }
                debut = ligne(&mut presse, &mut reste)?;
            };
            let vide = methode == "HEAD" || matches!(code, 204 | 304);
            let taille = match vide {
                true => Longueur::Connue(0),
                false => longueur(&entetes)?.unwrap_or(Longueur::Fermeture),
            };
            let ferme = entete(&entetes, "connection")
                .is_some_and(|c| c.to_ascii_lowercase().contains("close"));
            // Les deux longueurs à la fois : un intermédiaire a pu couper le
            // message autrement, la connexion ne resservira pas.
            let ambigu = ["transfer-encoding", "content-length"]
                .iter()
                .all(|nom| entete(&entetes, nom).is_some());
            let garder = moderne && !ferme && !ambigu && !matches!(taille, Longueur::Fermeture);
            let mut corps = Corps::nouveau(&mut liaison, delai);
            let mut octets = Vec::new();
            match vers {
                Vers::Fichier(ouvrir) if (200..300).contains(&code) => {
                    let mut fichier = io::BufWriter::new(ouvrir()?);
                    lire_corps(&mut corps, taille, maximum, &mut fichier)?;
                    fichier.flush()?;
                }
                // Même pour un téléchargement : un refus ou une redirection ne
                // va pas dans le fichier.
                _ => {
                    let maximum = maximum.min(TEXTE_MAX as u64);
                    lire_corps(&mut corps, taille, maximum, &mut octets)?;
                }
            }
            let reponse = Reponse {
                adresse: adresse.ecrite(),
                code,
                texte: texte_du_corps(octets, &entetes),
                entetes,
            };
            Ok((reponse, garder))
        };
        let (reponse, garder) = lire().map_err(|cause| echec(adresse, delai, &cause))?;
        // Rien ne doit rester à lire, sinon ce serait la réponse suivante.
        if garder && liaison.buffer().is_empty() && self.gardees.len() < CONNEXIONS_MAX {
            self.gardees.push(Connexion {
                adresse: adresse.clone(),
                depuis: Instant::now(),
                liaison,
            });
        }
        Ok(reponse)
    }
}

/// Essaie les machines d'un nom l'une après l'autre. Le délai vaut pour
/// l'ensemble : chacune reçoit une part égale de ce qui reste, pour qu'une
/// adresse muette ne prive pas les suivantes de leur tour.
fn joindre(adresse: &Adresse, machines: &[SocketAddr], delai: Duration) -> Issue<TcpStream> {
    let limite = Instant::now() + delai;
    let mut cause = None;
    for (rang, machine) in machines.iter().enumerate() {
        let reste = limite.saturating_duration_since(Instant::now());
        if reste.is_zero() {
            cause = Some(echec(adresse, delai, &io::ErrorKind::TimedOut.into()));
            break;
        }
        let restantes = u32::try_from(machines.len() - rang).unwrap_or(u32::MAX);
        // Une attente nulle n'est pas acceptée par le système.
        let part = (reste / restantes).max(Duration::from_millis(1));
        match TcpStream::connect_timeout(machine, part) {
            Ok(flux) => return Ok(flux),
            // Le système a renoncé de lui-même, avant le délai demandé.
            Err(refus) if lent(&refus) && refus.raw_os_error().is_some() => {
                let phrase = format!("{} n'a pas répondu", adresse.nu());
                cause = Some(Panne::Reseau(phrase));
            }
            Err(refus) => cause = Some(echec(adresse, delai, &refus)),
        }
    }
    match cause {
        Some(panne) => Err(panne),
        None => reseau(format!("le serveur {} est introuvable", adresse.nu())),
    }
}

/// Envoie un message et lit la première ligne de la réponse.
fn envoyer(liaison: &mut Liaison, message: &[u8], limite: Instant) -> io::Result<String> {
    liaison.get_mut().write_all(message)?;
    liaison.get_mut().flush()?;
    ligne(&mut Presse(liaison, limite), &mut ENTETE_MAX.clone())
}

/// Code d'une réponse, et si elle est en HTTP/1.1.
fn lire_statut(ligne: &str) -> io::Result<(u16, bool)> {
    let inconnu = || io::Error::other("il ne répond pas en HTTP");
    let mut mots = ligne.splitn(3, ' ');
    let version = mots.next().unwrap_or("");
    let code = mots.next().unwrap_or("");
    if !version.starts_with("HTTP/1.") || code.len() != 3 {
        return Err(inconnu());
    }
    let code = code.parse().map_err(|_| inconnu())?;
    match (100..600).contains(&code) {
        true => Ok((code, version == "HTTP/1.1")),
        false => Err(inconnu()),
    }
}

fn lent(cause: &io::Error) -> bool {
    matches!(
        cause.kind(),
        io::ErrorKind::TimedOut | io::ErrorKind::WouldBlock
    )
}

fn echec(adresse: &Adresse, delai: Duration, cause: &io::Error) -> Panne {
    let hote = adresse.nu();
    let phrase = match cause.kind() {
        _ if lent(cause) => {
            let secondes = delai.as_secs_f64();
            format!("{hote} n'a pas répondu en {secondes} s")
        }
        io::ErrorKind::ConnectionRefused => {
            format!("{hote} refuse la connexion sur le port {}", adresse.port)
        }
        io::ErrorKind::UnexpectedEof
        | io::ErrorKind::ConnectionReset
        | io::ErrorKind::ConnectionAborted
        | io::ErrorKind::BrokenPipe => format!("{hote} a coupé la connexion"),
        io::ErrorKind::FileTooLarge => format!("réponse de {hote} refusée : {cause}"),
        _ => format!("échange avec {hote} impossible : {cause}"),
    };
    Panne::Reseau(phrase)
}

/// Celui qui a envoyé une demande, et attend sa réponse.
struct Correspondant {
    liaison: BufReader<TcpStream>,
    /// Il ne veut que les entêtes.
    sans_corps: bool,
    delai: Duration,
}

type Travail = Box<dyn FnOnce() + Send>;

/// Fils gardés d'un travail au suivant, créés à mesure des besoins et jamais
/// plus de [`LECTURES_MAX`]. Au-delà, les travaux attendent leur tour, et
/// `confier` attend quand trop attendent déjà.
struct Equipe {
    travaux: SyncSender<Travail>,
    file: Arc<Mutex<Receiver<Travail>>>,
    /// Fils qui attendent un travail que personne ne leur a encore destiné.
    libres: Arc<AtomicUsize>,
    fils: Vec<JoinHandle<()>>,
}

impl Default for Equipe {
    fn default() -> Self {
        let (travaux, file) = sync_channel(LECTURES_MAX);
        Self {
            travaux,
            file: Arc::new(Mutex::new(file)),
            libres: Arc::new(AtomicUsize::new(0)),
            fils: Vec::new(),
        }
    }
}

impl Equipe {
    fn confier(&mut self, travail: impl FnOnce() + Send + 'static) {
        self.fils.retain(|fil| !fil.is_finished());
        // Lui seul retire des fils libres : le compte lu ne peut que monter.
        if self.libres.load(Ordering::SeqCst) > 0 {
            self.libres.fetch_sub(1, Ordering::SeqCst);
        } else if self.fils.len() < LECTURES_MAX {
            let (file, libres) = (self.file.clone(), self.libres.clone());
            let servir = move || loop {
                // Le verrou se rend avant de travailler.
                let recu = match file.lock() {
                    Ok(file) => file.recv(),
                    Err(_) => break,
                };
                let Ok(travail) = recu else { break };
                travail();
                libres.fetch_add(1, Ordering::SeqCst);
            };
            self.fils
                .extend(std::thread::Builder::new().spawn(servir).ok());
        }
        // Sans aucun fil, le travail est abandonné : sa connexion se ferme.
        if !self.fils.is_empty() {
            let _ = self.travaux.send(Box::new(travail));
        }
    }

    /// Attend que tous les travaux confiés soient faits.
    fn finir(self) {
        drop(self.travaux);
        for fil in self.fils {
            let _ = fil.join();
        }
    }
}

/// Port ouvert par un programme, et la demande à laquelle il répond.
///
/// Le programme répond à une demande à la fois, mais les connexions sont lues
/// et écrites par d'autres fils : un client lent ne fait pas attendre les
/// autres.
pub(crate) struct Ecoute {
    port: TcpListener,
    client: Option<Correspondant>,
    depot: SyncSender<(Recue, Correspondant)>,
    lues: Receiver<(Recue, Correspondant)>,
    /// Chaque lecture en cours en garde une copie : leur nombre est donc connu.
    lecteurs: Arc<()>,
    /// Une équipe de chaque côté : des clients lents à lire ne retardent pas
    /// les réponses.
    lectures: Equipe,
    envois: Equipe,
}

impl Drop for Ecoute {
    /// Le programme peut finir juste après : les réponses partent d'abord.
    fn drop(&mut self) {
        // Les lectures en cours, elles, ne sont attendues par personne.
        std::mem::take(&mut self.envois).finir();
    }
}

pub(crate) struct Recue {
    pub methode: String,
    pub chemin: String,
    pub parametres: Entetes,
    pub entetes: Entetes,
    pub corps: Option<String>,
    pub origine: String,
    /// HTTP/1.0 : la connexion ne sert qu'une fois.
    pub ancienne: bool,
}

/// Une demande que le programme n'a pas à voir : code à répondre.
pub(crate) struct Refusee(pub u16);

impl From<io::Error> for Refusee {
    fn from(cause: io::Error) -> Self {
        Self(match cause.kind() {
            io::ErrorKind::FileTooLarge => 413,
            io::ErrorKind::TimedOut | io::ErrorKind::WouldBlock => 408,
            _ => 400,
        })
    }
}

impl Ecoute {
    pub fn ouvrir(hote: &str, port: u16) -> io::Result<(Self, u16)> {
        let ouvert = TcpListener::bind((hote, port))?;
        ouvert.set_nonblocking(true)?;
        let numero = ouvert.local_addr()?.port();
        let (depot, lues) = sync_channel(LECTURES_MAX);
        let ecoute = Self {
            port: ouvert,
            client: None,
            depot,
            lues,
            lecteurs: Arc::new(()),
            lectures: Equipe::default(),
            envois: Equipe::default(),
        };
        Ok((ecoute, numero))
    }

    /// La demande suivante, si elle est déjà lue. Une demande abîmée reçoit sa
    /// réponse sans arriver ici.
    pub fn recevoir(&mut self, delai: Duration, maximum: u64) -> io::Result<Option<Recue>> {
        // Au-delà, les clients attendent que le système les laisse entrer.
        while Arc::strong_count(&self.lecteurs) <= LECTURES_MAX {
            match self.port.accept() {
                Ok((flux, origine)) => {
                    self.lire_a_part(flux, origine.ip().to_string(), delai, maximum);
                }
                // Un client parti avant d'être servi n'arrête pas le serveur.
                Err(cause) => match cause.kind() {
                    io::ErrorKind::WouldBlock => break,
                    io::ErrorKind::ConnectionReset
                    | io::ErrorKind::ConnectionAborted
                    | io::ErrorKind::Interrupted => {}
                    _ => return Err(cause),
                },
            }
        }
        Ok(self.lues.try_recv().ok().map(|(recue, client)| {
            self.client = Some(client);
            recue
        }))
    }

    fn lire_a_part(&mut self, flux: TcpStream, origine: String, delai: Duration, maximum: u64) {
        let regle = flux
            .set_nonblocking(false)
            .and_then(|()| flux.patienter(delai));
        if regle.is_err() {
            return;
        }
        let (depot, lecteur) = (self.depot.clone(), self.lecteurs.clone());
        let lire = move || {
            let _lecteur = lecteur;
            let mut liaison = BufReader::new(flux);
            match lire_demande(&mut liaison, delai, maximum) {
                Ok(mut recue) => {
                    recue.origine = origine;
                    let client = Correspondant {
                        liaison,
                        sans_corps: recue.methode == "HEAD",
                        delai,
                    };
                    // Sans attendre : le programme a peut-être trop de retard.
                    // Si le port s'est fermé entre-temps, rien à répondre.
                    if let Err(TrySendError::Full((_, client))) = depot.try_send((recue, client)) {
                        client.refuser(503);
                    }
                }
                Err(Refusee(code)) => {
                    let client = Correspondant {
                        liaison,
                        sans_corps: false,
                        delai,
                    };
                    client.refuser(code);
                }
            }
        };
        self.lectures.confier(lire);
    }

    /// Répond à la demande en cours, puis ferme sa connexion.
    pub fn repondre(&mut self, code: u16, entetes: Entetes, corps: &str) -> Issue<()> {
        let entetes = verifier(entetes)?;
        let Some(client) = self.client.take() else {
            return valeur("aucune demande n'attend de réponse");
        };
        let message = rediger(code, entetes, corps, client.sans_corps);
        self.envois.confier(move || client.recevoir(&message));
        Ok(())
    }
}

/// Le texte complet d'une réponse.
fn rediger(code: u16, entetes: Entetes, corps: &str, sans_corps: bool) -> String {
    let mut message = format!("HTTP/1.1 {code} {}\r\n", raison(code));
    for (nom, contenu) in entetes {
        let _ = write!(message, "{nom}: {contenu}\r\n");
    }
    let vide = matches!(code, 204 | 304);
    if !vide {
        let _ = write!(message, "content-length: {}\r\n", corps.len());
    }
    message += "connection: close\r\n\r\n";
    if !vide && !sans_corps {
        message += corps;
    }
    message
}

impl Correspondant {
    /// Répond à la place du programme, qui ne verra pas la demande.
    fn refuser(self, code: u16) {
        let corps = format!("{}\n", raison(code));
        let genre = vec![(
            "content-type".to_string(),
            "text/plain; charset=utf-8".to_string(),
        )];
        let message = rediger(code, genre, &corps, self.sans_corps);
        self.recevoir(&message);
    }

    /// Lui envoie sa réponse, puis ferme la connexion.
    fn recevoir(mut self, message: &str) {
        let flux = self.liaison.get_mut();
        // La lecture a pu ne laisser qu'un instant pour écrire.
        let _ = flux.patienter(self.delai);
        // Le client a pu partir : ce n'est pas une erreur du programme.
        if flux.write_all(message.as_bytes()).is_ok() {
            let _ = flux.shutdown(Shutdown::Write);
            // Fermer avec des octets non lus effacerait la réponse en route.
            let _ = flux.set_read_timeout(Some(Duration::from_millis(200)));
            let fin = Instant::now() + VIDAGE_MAX;
            let mut perdus = [0; 4096];
            while Instant::now() < fin && matches!(self.liaison.read(&mut perdus), Ok(n) if n > 0) {
            }
        }
    }
}

pub(crate) fn lire_demande(
    liaison: &mut BufReader<TcpStream>,
    delai: Duration,
    maximum: u64,
) -> Result<Recue, Refusee> {
    let maximum = maximum.min(TEXTE_MAX as u64);
    let mut presse = Presse(liaison, Instant::now() + delai);
    let mut reste = ENTETE_MAX;
    let debut = ligne(&mut presse, &mut reste)?;
    let mots: Vec<&str> = debut.split(' ').collect();
    let [methode, cible, version] = mots[..] else {
        return Err(Refusee(400));
    };
    if !version.starts_with("HTTP/1.") || !methode.bytes().all(|c| c.is_ascii_uppercase()) {
        return Err(Refusee(400));
    }
    if !cible.starts_with('/') {
        return Err(Refusee(400));
    }
    let entetes = lire_entetes(&mut presse, &mut reste)?;
    let doubles = ["transfer-encoding", "content-length"];
    // Les deux à la fois : deux programmes pourraient couper le message autrement.
    if doubles.iter().all(|nom| entete(&entetes, nom).is_some()) {
        return Err(Refusee(400));
    }
    if version == "HTTP/1.1" && entete(&entetes, "host").is_none() {
        return Err(Refusee(400));
    }
    let taille = longueur(&entetes)?.unwrap_or(Longueur::Connue(0));
    if matches!(taille, Longueur::Connue(n) if n > maximum) {
        return Err(Refusee(413));
    }
    if entete(&entetes, "expect").is_some_and(|x| x.eq_ignore_ascii_case("100-continue")) {
        presse
            .0
            .get_mut()
            .write_all(b"HTTP/1.1 100 Continue\r\n\r\n")?;
    }
    let mut octets = Vec::new();
    lire_corps(&mut presse, taille, maximum, &mut octets)?;
    let (chemin, question) = cible.split_once('?').unwrap_or((cible, ""));
    let parametres = question.split('&').filter(|p| !p.is_empty()).map(|p| {
        let (nom, contenu) = p.split_once('=').unwrap_or((p, ""));
        (decoder(nom, true), decoder(contenu, true))
    });
    Ok(Recue {
        methode: methode.into(),
        chemin: decoder(chemin, false),
        parametres: parametres.collect(),
        corps: texte_du_corps(octets, &entetes),
        entetes,
        origine: String::new(),
        ancienne: version == "HTTP/1.0",
    })
}

pub(crate) fn raison(code: u16) -> &'static str {
    match code {
        200 => "OK",
        201 => "Created",
        202 => "Accepted",
        204 => "No Content",
        206 => "Partial Content",
        301 => "Moved Permanently",
        302 => "Found",
        303 => "See Other",
        304 => "Not Modified",
        307 => "Temporary Redirect",
        308 => "Permanent Redirect",
        400 => "Bad Request",
        401 => "Unauthorized",
        403 => "Forbidden",
        404 => "Not Found",
        405 => "Method Not Allowed",
        408 => "Request Timeout",
        409 => "Conflict",
        413 => "Content Too Large",
        415 => "Unsupported Media Type",
        416 => "Range Not Satisfiable",
        422 => "Unprocessable Content",
        429 => "Too Many Requests",
        500 => "Internal Server Error",
        503 => "Service Unavailable",
        504 => "Gateway Timeout",
        _ => "",
    }
}

/// Attente entre deux regards vers un port où personne n'appelle.
const ATTENTE_MAX: Duration = Duration::from_millis(20);

fn en_dictionnaire(paires: Entetes, e: Etendue) -> Resultat<Valeur> {
    let mut dico = Dico::default();
    for (nom, contenu) in paires {
        let nom = Valeur::texte(nom);
        dico.inserer(
            crate::operations::cle(&nom, e)?,
            nom,
            Valeur::texte(contenu),
        );
    }
    Ok(Valeur::dictionnaire(dico))
}

impl Evaluateur {
    fn entetes(&mut self, f: Interne, v: &Valeur, e: Etendue) -> Resultat<Entetes> {
        let paires = self.paires(v, e)?.into_iter();
        paires
            .map(|paire| match paire {
                (Valeur::Texte(nom), Valeur::Texte(contenu)) => {
                    Ok((nom.to_string(), contenu.to_string()))
                }
                (nom, _) => Err(attendu(f.nom(), "des entêtes en texte", &nom, e).into()),
            })
            .collect()
    }

    /// Fonctions du module `réseau`. L'accès est refusé avant si le programme
    /// est isolé.
    pub(crate) fn native_reseau(
        &mut self,
        f: Interne,
        arguments: &[Valeur],
        e: Etendue,
    ) -> Resultat<Valeur> {
        let texte = |rang: usize| match &arguments[rang] {
            Valeur::Texte(t) => Ok(t.as_str()),
            v => Err(attendu(f.nom(), "un texte", v, e)),
        };
        let texte_ou_rien = |rang: usize| match &arguments[rang] {
            Valeur::Rien => Ok(None),
            _ => texte(rang).map(Some),
        };
        let entier = |rang: usize, quoi: &str, plafond: i64| match &arguments[rang] {
            Valeur::Entier(n) if (0..=plafond).contains(n) => Ok(*n as u64),
            v => Err(attendu(f.nom(), quoi, v, e)),
        };
        let duree = |rang: usize| {
            let secondes = match &arguments[rang] {
                Valeur::Entier(n) => *n as f64,
                Valeur::Decimal(d) => *d,
                v => return Err(attendu(f.nom(), "un délai en secondes", v, e)),
            };
            match (0.001..=86400.0).contains(&secondes) {
                true => Ok(Duration::from_secs_f64(secondes)),
                false => Err(erreur_de_valeur(
                    "un délai va d'une milliseconde à un jour",
                    e,
                )),
            }
        };
        let situer = |panne: Panne| -> Box<Erreur> {
            match panne {
                Panne::Valeur(message) => erreur_de_valeur(message, e),
                Panne::Reseau(message) => Erreur::nouvelle(Genre::Fichier, message, e),
            }
            .into()
        };
        const PORT: &str = "un numéro de port, de 0 à 65535";
        const TAILLE: &str = "un nombre d'octets";
        Ok(match f {
            Interne::Coder => Valeur::texte(coder(texte(0)?, b"-._~")),
            Interne::Echanger => {
                let entetes = self.entetes(f, &arguments[2], e)?;
                let demande = Demande {
                    methode: texte(0)?,
                    adresse: texte(1)?,
                    entetes,
                    corps: texte_ou_rien(3)?,
                    delai: duree(4)?,
                    maximum: entier(5, TAILLE, i64::MAX)?,
                    redirections: entier(6, "un nombre de redirections", 50)? as usize,
                };
                let monde = self.monde.clone();
                let mut gardees = monde.connexions.borrow_mut();
                let mut client = Client {
                    protection: monde.protection,
                    gardees: &mut gardees,
                };
                let recue = match texte_ou_rien(7)? {
                    None => client.demander(demande, Vers::Memoire).map_err(situer)?,
                    Some(chemin) => telecharger(&mut client, demande, chemin).map_err(situer)?,
                };
                Valeur::tuple(vec![
                    Valeur::texte(recue.adresse),
                    Valeur::Entier(recue.code.into()),
                    en_dictionnaire(recue.entetes, e)?,
                    recue.texte.map_or(Valeur::Rien, Valeur::texte),
                ])
            }
            Interne::OuvrirPort => {
                let (hote, port) = (texte(0)?, entier(1, PORT, 65535)? as u16);
                let (ecoute, numero) = Ecoute::ouvrir(hote, port).map_err(|cause| {
                    situer(Panne::Reseau(match cause.kind() {
                        io::ErrorKind::AddrInUse => format!("le port {port} est déjà pris"),
                        io::ErrorKind::PermissionDenied => {
                            format!("le système refuse d'ouvrir le port {port}")
                        }
                        _ => format!("impossible d'ouvrir le port {port} sur {hote} : {cause}"),
                    }))
                })?;
                self.monde.ecoutes.borrow_mut().insert(numero, ecoute);
                Valeur::Entier(numero.into())
            }
            Interne::Recevoir => {
                let numero = entier(0, PORT, 65535)? as u16;
                let (delai, maximum) = (duree(1)?, entier(2, TAILLE, i64::MAX)?);
                let mut attente = Duration::from_millis(1);
                let recue = loop {
                    let recue = match self.monde.ecoutes.borrow_mut().get_mut(&numero) {
                        Some(ecoute) => ecoute.recevoir(delai, maximum),
                        None => return Err(ferme(numero, e)),
                    };
                    let echec =
                        |cause| Panne::Reseau(format!("le port {numero} s'est fermé : {cause}"));
                    if let Some(recue) = recue.map_err(echec).map_err(situer)? {
                        break recue;
                    }
                    if let Some(pont) = self.pont() {
                        situe(pont.respirer(), e)?;
                    }
                    if self.monde.tache.as_ref().is_some_and(Tache::annulee) {
                        let message = "la tâche est annulée";
                        return Err(Erreur::nouvelle(Genre::Interruption, message, e).into());
                    }
                    std::thread::sleep(attente);
                    attente = (attente * 2).min(ATTENTE_MAX);
                };
                Valeur::tuple(vec![
                    Valeur::texte(recue.methode),
                    Valeur::texte(recue.chemin),
                    en_dictionnaire(recue.parametres, e)?,
                    en_dictionnaire(recue.entetes, e)?,
                    recue.corps.map_or(Valeur::Rien, Valeur::texte),
                    Valeur::texte(recue.origine),
                ])
            }
            Interne::Repondre => {
                let numero = entier(0, PORT, 65535)? as u16;
                let code = entier(1, "un code de réponse, de 200 à 599", 599)? as u16;
                if code < 200 {
                    return Err(erreur_de_valeur("un code de réponse va de 200 à 599", e).into());
                }
                let entetes = self.entetes(f, &arguments[2], e)?;
                match self.monde.ecoutes.borrow_mut().get_mut(&numero) {
                    Some(ecoute) => ecoute.repondre(code, entetes, texte(3)?).map_err(situer)?,
                    None => return Err(ferme(numero, e)),
                }
                Valeur::Rien
            }
            Interne::FermerPort => {
                let numero = entier(0, PORT, 65535)? as u16;
                self.monde.ecoutes.borrow_mut().remove(&numero);
                Valeur::Rien
            }
            _ => Valeur::Rien,
        })
    }
}

fn ferme(numero: u16, e: Etendue) -> Box<Erreur> {
    let message = format!("le port {numero} n'est pas ouvert par ce programme");
    erreur_de_valeur(message, e).into()
}

/// Reçoit dans un fichier provisoire, qui prend la place de l'autre à la fin.
fn telecharger(client: &mut Client, demande: Demande, chemin: &str) -> Issue<Reponse> {
    let provisoire = format!("{chemin}.{}.provisoire", std::process::id());
    let mut cree = false;
    let mut refus = None;
    let recue = client.demander(
        demande,
        Vers::Fichier(&mut || {
            let ouvert = std::fs::File::create_new(&provisoire);
            cree |= ouvert.is_ok();
            ouvert.map_err(|cause| {
                refus = Some(format!("impossible d'écrire « {chemin} » : {cause}"));
                io::Error::other("fichier")
            })
        }),
    );
    if let Some(refus) = refus {
        return reseau(refus);
    }
    if !cree {
        return recue;
    }
    let place = recue.and_then(|recue| {
        std::fs::rename(&provisoire, chemin)
            .map(|()| recue)
            .or_else(|cause| reseau(format!("impossible d'écrire « {chemin} » : {cause}")))
    });
    if place.is_err() {
        let _ = std::fs::remove_file(&provisoire);
    }
    place
}

#[cfg(test)]
mod tests {
    use super::*;

    fn lue(ecrite: &str) -> (bool, String, u16, String) {
        let a = Adresse::lire(ecrite).unwrap();
        (a.protegee, a.hote, a.port, a.cible)
    }

    #[test]
    fn adresses() {
        assert_eq!(
            lue("https://ex.org/été?a=1"),
            (true, "ex.org".into(), 443, "/%C3%A9t%C3%A9?a=1".into())
        );
        assert_eq!(
            lue("HTTP://Ex.org:8080"),
            (false, "ex.org".into(), 8080, "/".into())
        );
        assert_eq!(
            lue("http://[::1]:81/a/../b/./c#fin"),
            (false, "[::1]".into(), 81, "/b/c".into())
        );
        assert_eq!(
            lue("https://ex.org?q=é b".replace(' ', "+").as_str()).3,
            "/?q=%C3%A9+b"
        );
        for mauvaise in [
            "file:///etc/passwd",
            "ex.org",
            "http://",
            "http://a b/",
            "http://a/\r\nX: y",
            "http://moi:secret@ex.org/",
            "http://a:99999/",
            "http://a:0/",
            "http://a:+80/",
            "http://a\\b/",
            "http://a..b/",
            "http://[::1/",
            "http://a%2fb/",
        ] {
            assert!(
                matches!(Adresse::lire(mauvaise), Err(Panne::Valeur(_))),
                "{mauvaise}"
            );
        }
    }

    #[test]
    fn noms_accentues() {
        // Exemples vérifiés avec le module `idna` de Python.
        for (nom, ascii) in [
            ("bücher", "xn--bcher-kva"),
            ("École", "xn--cole-9oa"),
            ("münchen", "xn--mnchen-3ya"),
            ("été-à-paris", "xn--t--paris-0ya1gb"),
            ("例え", "xn--r8jz45g"),
        ] {
            assert_eq!(nom_d_hote(nom).as_deref(), Some(ascii), "{nom}");
        }
    }

    #[test]
    fn redirections() {
        let ici = Adresse::lire("https://ex.org/a/b?c=1").unwrap();
        for (suite, attendue) in [
            ("/x", "https://ex.org/x"),
            ("x?y", "https://ex.org/a/x?y"),
            ("../x", "https://ex.org/x"),
            ("?z", "https://ex.org/a/b?z"),
            ("//autre.org/x", "https://autre.org/x"),
            ("http://ex.org:81", "http://ex.org:81/"),
            ("/a:b", "https://ex.org/a:b"),
        ] {
            assert_eq!(ici.suivre(suite).unwrap().ecrite(), attendue, "{suite}");
        }
    }

    /// Fait passer une connexion ordinaire pour une connexion protégée.
    struct Fausse;

    impl Protection for Fausse {
        fn proteger(&self, _hote: &str, flux: TcpStream) -> io::Result<Box<dyn Flux>> {
            Ok(Box::new(flux))
        }
    }

    #[test]
    fn redirection_non_protegee() {
        let port = TcpListener::bind("127.0.0.1:0").unwrap();
        let hote = port.local_addr().unwrap();
        let serveur = std::thread::spawn(move || {
            let (mut flux, _) = port.accept().unwrap();
            let reponse = "HTTP/1.1 302 Found\r\nLocation: http://ex.org/\r\n\r\n";
            let _ = flux.read(&mut [0; 1024]);
            flux.write_all(reponse.as_bytes()).unwrap();
        });
        let demande = Demande {
            methode: "GET",
            adresse: &format!("https://{hote}/"),
            entetes: Vec::new(),
            corps: None,
            delai: Duration::from_secs(20),
            maximum: 1000,
            redirections: 5,
        };
        let mut client = Client {
            protection: Some(&Fausse),
            gardees: &mut Vec::new(),
        };
        let refus = client.demander(demande, Vers::Memoire).err();
        let attendu = format!("https://{hote}/ renvoie vers une adresse non protégée");
        assert_eq!(refus, Some(Panne::Reseau(attendu)));
        serveur.join().unwrap();
    }

    /// Trois machines qui ne répondent pas ne valent pas trois délais.
    #[test]
    fn un_delai_pour_toutes_les_machines() {
        let adresse = Adresse::lire("http://ex.org/").unwrap();
        // Adresses réservées à la documentation : personne n'y répond.
        let machines = ["192.0.2.1:9", "192.0.2.2:9", "192.0.2.3:9"].map(|m| m.parse().unwrap());
        let debut = Instant::now();
        assert!(joindre(&adresse, &machines, Duration::from_secs(1)).is_err());
        assert!(debut.elapsed() < Duration::from_millis(2500));
    }

    /// Une première adresse muette laisse son tour à la suivante.
    #[test]
    fn une_adresse_muette_ne_prend_pas_tout() {
        let adresse = Adresse::lire("http://ex.org/").unwrap();
        let port = TcpListener::bind("127.0.0.1:0").unwrap();
        let machines = ["192.0.2.1:9".parse().unwrap(), port.local_addr().unwrap()];
        assert!(joindre(&adresse, &machines, Duration::from_secs(4)).is_ok());
    }

    fn corps(message: &str, longueur: Longueur, maximum: u64) -> io::Result<String> {
        let mut vers = Vec::new();
        lire_corps(&mut message.as_bytes(), longueur, maximum, &mut vers)?;
        Ok(String::from_utf8(vers).unwrap())
    }

    #[test]
    fn corps_en_morceaux() {
        let message = "4;nom=x\r\nFero\r\nA\r\nn en ligne\r\n0\r\nFin: oui\r\n\r\n";
        assert_eq!(
            corps(message, Longueur::Morceaux, 14).unwrap(),
            "Feron en ligne"
        );
        assert!(corps(message, Longueur::Morceaux, 13).is_err());
        for mauvais in [
            "4\r\nFer",
            "+4\r\nFero\r\n0\r\n\r\n",
            "4\r\nFeronX\r\n",
            "FFFFFFFFFFFFFFFFF\r\n",
            "\r\n",
            "",
        ] {
            assert!(
                corps(mauvais, Longueur::Morceaux, 1 << 20).is_err(),
                "{mauvais:?}"
            );
        }
        assert!(corps("abc", Longueur::Connue(4), 10).is_err());
        assert_eq!(corps("abc", Longueur::Fermeture, 3).unwrap(), "abc");
        assert!(corps("abcd", Longueur::Fermeture, 3).is_err());
    }

    #[test]
    fn entetes_refuses() {
        let lire = |t: &str| lire_entetes(&mut t.as_bytes(), &mut ENTETE_MAX.clone());
        assert_eq!(
            lire("A: 1\r\na:2\r\n\r\n").unwrap(),
            [("a".to_string(), "1, 2".to_string())]
        );
        for mauvais in [
            "a : 1\r\n\r\n",
            " a: 1\r\n\r\n",
            "rien\r\n\r\n",
            "content-length: 1\r\ncontent-length: 2\r\n\r\n",
            "a: 1\r\n",
        ] {
            assert!(lire(mauvais).is_err(), "{mauvais:?}");
        }
        assert!(lire(&format!("a: {}\r\n\r\n", "x".repeat(ENTETE_MAX))).is_err());
        let un = |nom: &str, contenu: &str| verifier(vec![(nom.into(), contenu.into())]);
        assert!(un("X-A", "é").is_ok());
        for (nom, contenu) in [("a", "1\r\nb: 2"), ("a b", "1"), ("", "1"), ("Host", "x")] {
            assert!(un(nom, contenu).is_err(), "{nom}");
        }
    }

    /// Le programme ne prend aucune demande : la file se remplit, puis les
    /// suivantes sont refusées sans qu'aucun fil reste bloqué.
    #[test]
    fn file_pleine() {
        const EN_TROP: usize = 8;
        let (mut ecoute, port) = Ecoute::ouvrir("127.0.0.1", 0).unwrap();
        let clients: Vec<TcpStream> = (0..LECTURES_MAX + EN_TROP)
            .map(|_| {
                let mut client = TcpStream::connect(("127.0.0.1", port)).unwrap();
                client
                    .write_all(b"GET / HTTP/1.1\r\nHost: x\r\n\r\n")
                    .unwrap();
                let flux = loop {
                    match ecoute.port.accept() {
                        Ok((flux, _)) => break flux,
                        Err(cause) if cause.kind() == io::ErrorKind::WouldBlock => {
                            std::thread::sleep(Duration::from_millis(1));
                        }
                        Err(cause) => panic!("{cause}"),
                    }
                };
                ecoute.lire_a_part(flux, String::new(), Duration::from_secs(20), 1000);
                client
            })
            .collect();
        let limite = Instant::now() + Duration::from_secs(20);
        while Arc::strong_count(&ecoute.lecteurs) > 1 {
            assert!(
                Instant::now() < limite,
                "un fil de lecture est resté bloqué"
            );
            std::thread::sleep(Duration::from_millis(5));
        }
        // Lâcher les demandes en attente ferme leurs connexions sans réponse.
        assert_eq!(ecoute.lues.try_iter().count(), LECTURES_MAX);
        drop(ecoute);
        let refus = clients
            .into_iter()
            .filter(|client| {
                let mut recu = String::new();
                let _ = (&*client).read_to_string(&mut recu);
                recu.starts_with("HTTP/1.1 503 Service Unavailable\r\n")
                    && recu.contains("connection: close\r\n")
            })
            .count();
        assert_eq!(refus, EN_TROP);
    }

    #[test]
    fn un_fil_resservi() {
        let mut equipe = Equipe::default();
        let (fait, faits) = std::sync::mpsc::channel();
        for n in 0..100 {
            let fait = fait.clone();
            equipe.confier(move || fait.send(n).unwrap());
            assert_eq!(faits.recv_timeout(Duration::from_secs(10)), Ok(n));
            // Le fil se déclare libre juste après son travail.
            let limite = Instant::now() + Duration::from_secs(10);
            while equipe.libres.load(Ordering::SeqCst) == 0 {
                assert!(Instant::now() < limite);
                std::thread::yield_now();
            }
        }
        assert_eq!(equipe.fils.len(), 1);
        equipe.finir();
    }

    #[test]
    fn alphabets() {
        let genre = |g: &str| vec![("content-type".to_string(), g.to_string())];
        let lire = |octets: &[u8], g: &str| texte_du_corps(octets.to_vec(), &genre(g));
        assert_eq!(lire("été".as_bytes(), "text/html").as_deref(), Some("été"));
        assert_eq!(
            lire(b"\xe9t\xe9 \x80", "text/html; charset=ISO-8859-1").as_deref(),
            Some("été €")
        );
        assert_eq!(lire(b"\x89PNG\xff", "image/png"), None);
        assert_eq!(decoder("%C3%A9+%zz%", true), "é %zz%");
        assert_eq!(coder("a b&é", b""), "a%20b%26%C3%A9");
    }
}
