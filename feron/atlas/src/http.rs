//! Lire une demande HTTP/1.1 sans rien croire de ce qu'elle annonce : tailles
//! bornées, temps borné, et aucun message que deux programmes pourraient couper
//! différemment.

use std::io::{self, BufRead, BufReader, Read, Write};
use std::net::TcpStream;
use std::time::{Duration, Instant};

/// Taille de toutes les lignes avant le corps.
const ENTETE_MAX: usize = 64 * 1024;

const ENTETES_MAX: usize = 200;

/// Ceux-là décrivent le message lui-même : les laisser au programme
/// permettrait d'en glisser un second dans le premier.
const RESERVES: [&str; 4] = ["host", "content-length", "transfer-encoding", "connection"];

pub type Entetes = Vec<(String, String)>;

/// Échange en cours avec une autre machine.
pub(crate) trait Flux: Read + Write {
    /// Durée maximale de chaque attente.
    fn patienter(&self, delai: Duration) -> io::Result<()>;
}

impl Flux for TcpStream {
    fn patienter(&self, delai: Duration) -> io::Result<()> {
        self.set_read_timeout(Some(delai))?;
        self.set_write_timeout(Some(delai))
    }
}

#[derive(Default)]
pub struct Recue {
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

/// L'inverse. Ce qui ne donne pas de l'UTF-8 est remplacé par « � ».
pub fn decoder(ecrit: &str, plus: bool) -> String {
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
pub(crate) fn verifier(entetes: Entetes) -> Result<Entetes, String> {
    let mut faits: Entetes = Vec::with_capacity(entetes.len());
    for (nom, contenu) in entetes {
        let nom = nom.to_ascii_lowercase();
        let permis = |c: u8| c.is_ascii_alphanumeric() || b"!#$%&'*+-.^_`|~".contains(&c);
        if nom.is_empty() || !nom.bytes().all(permis) {
            return Err(format!("« {nom} » n'est pas un nom d'entête"));
        }
        if RESERVES.contains(&nom.as_str()) {
            return Err(format!("Atlas écrit lui-même l'entête « {nom} »"));
        }
        if contenu.chars().any(|c| c.is_control() && c != '\t') {
            return Err(format!(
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

pub(crate) fn lire_demande(
    liaison: &mut BufReader<TcpStream>,
    delai: Duration,
    maximum: u64,
) -> Result<Recue, Refusee> {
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

#[cfg(test)]
mod essais {
    use super::*;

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
    }

    #[test]
    fn longueurs_ambigues() {
        let lire = |t: &str| lire_entetes(&mut t.as_bytes(), &mut 1024);
        assert!(lire("Content-Length: 3\r\nContent-Length: 4\r\n\r\n").is_err());
        assert!(lire("Content-Length : 3\r\n\r\n").is_err());
        let lus = lire("Content-Length: +3\r\n\r\n").unwrap();
        assert!(longueur(&lus).is_err());
    }

    #[test]
    fn entetes_refuses() {
        let un = |nom: &str, contenu: &str| verifier(vec![(nom.into(), contenu.into())]);
        assert!(un("X-Nom", "Awa").is_ok());
        assert!(un("x", "a\r\nset-cookie: b=c").is_err());
        assert!(un("content-length", "3").is_err());
        assert!(un("a b", "c").is_err());
    }

    #[test]
    fn adresses_decodees() {
        assert_eq!(decoder("%C3%A9t%C3%A9+x", true), "été x");
        assert_eq!(decoder("a+b%2", false), "a+b%2");
    }
}
