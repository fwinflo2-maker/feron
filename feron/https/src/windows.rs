//! Le chiffrement et les certificats de Windows.

use schannel::schannel_cred::{Direction, Protocol, SchannelCred};
use schannel::tls_stream::{Builder, HandshakeError, TlsStream};
use std::cell::Cell;
use std::io::{self, Read, Write};
use std::net::TcpStream;

/// Retient si le serveur a coupé la connexion.
struct Prise {
    flux: TcpStream,
    coupee: Cell<bool>,
}

impl Read for Prise {
    fn read(&mut self, vers: &mut [u8]) -> io::Result<usize> {
        let lus = self.flux.read(vers)?;
        self.coupee.set(lus == 0 && !vers.is_empty());
        Ok(lus)
    }
}

impl Write for Prise {
    fn write(&mut self, octets: &[u8]) -> io::Result<usize> {
        self.flux.write(octets)
    }

    fn flush(&mut self) -> io::Result<()> {
        self.flux.flush()
    }
}

pub(crate) struct Chiffre(TlsStream<Prise>);

pub(crate) fn ouvrir(hote: &str, flux: TcpStream) -> io::Result<Chiffre> {
    // Windows accepterait encore des protections dépassées.
    let identite = SchannelCred::builder()
        .enabled_protocols(&[Protocol::Tls12, Protocol::Tls13])
        .acquire(Direction::Outbound)?;
    let prise = Prise {
        flux,
        coupee: Cell::new(false),
    };
    match Builder::new().domain(hote).connect(identite, prise) {
        Ok(chiffre) => Ok(Chiffre(chiffre)),
        Err(HandshakeError::Failure(cause)) => Err(expliquer(cause)),
        // Seule une connexion qui n'attend pas s'arrête ici.
        Err(HandshakeError::Interrupted(_)) => Err(io::ErrorKind::TimedOut.into()),
    }
}

/// Les refus courants de Windows, en français.
fn expliquer(cause: io::Error) -> io::Error {
    let phrase = match cause.raw_os_error().map(|code| code as u32) {
        Some(0x800B_0101 | 0x8009_0328) => "son certificat a expiré, ou n'est pas encore valable",
        Some(0x800B_010F | 0x8009_0322) => "son certificat est celui d'un autre site",
        Some(0x800B_0109 | 0x800B_010A | 0x8009_0325 | 0x800B_0112) => {
            "son certificat ne vient pas d'une autorité reconnue"
        }
        Some(0x800B_010C | 0x8009_2010) => "son certificat a été révoqué",
        Some(0x8009_0326 | 0x8009_0331 | 0x8009_0308) => "il refuse la connexion protégée",
        _ => return cause,
    };
    io::Error::new(io::ErrorKind::InvalidData, phrase)
}

impl Chiffre {
    pub(crate) fn flux(&self) -> &TcpStream {
        &self.0.get_ref().flux
    }
}

impl Read for Chiffre {
    fn read(&mut self, vers: &mut [u8]) -> io::Result<usize> {
        let lus = self.0.read(vers)?;
        // Une fin normale est annoncée. Sans annonce, quelqu'un a pu couper la
        // réponse en route : la garder ferait prendre un morceau pour le tout.
        if lus == 0 && !vers.is_empty() && self.0.get_ref().coupee.get() {
            return Err(io::ErrorKind::UnexpectedEof.into());
        }
        Ok(lus)
    }
}

impl Write for Chiffre {
    fn write(&mut self, octets: &[u8]) -> io::Result<usize> {
        self.0.write(octets)
    }

    fn flush(&mut self) -> io::Result<()> {
        self.0.flush()
    }
}
