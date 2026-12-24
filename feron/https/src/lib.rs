//! Protège une connexion pour HTTPS, et refuse un serveur dont le certificat
//! n'est pas valable. Aucun réglage ne permet de passer outre.
#![forbid(unsafe_code)]

use std::io::{self, Read, Write};
use std::net::TcpStream;

#[cfg(unix)]
mod unix;
#[cfg(windows)]
mod windows;

#[cfg(unix)]
use unix::{ouvrir, Chiffre};
#[cfg(windows)]
use windows::{ouvrir, Chiffre};

/// Connexion chiffrée avec un serveur vérifié.
pub struct Protegee(Chiffre);

/// Ouvre une connexion protégée avec `hote`. L'erreur dit ce qui n'allait pas,
/// en français quand la cause est connue.
pub fn proteger(hote: &str, flux: TcpStream) -> io::Result<Protegee> {
    ouvrir(hote, flux).map(Protegee)
}

impl Protegee {
    /// La connexion d'origine, pour régler ses attentes.
    pub fn flux(&self) -> &TcpStream {
        self.0.flux()
    }
}

impl Read for Protegee {
    fn read(&mut self, vers: &mut [u8]) -> io::Result<usize> {
        self.0.read(vers)
    }
}

impl Write for Protegee {
    fn write(&mut self, octets: &[u8]) -> io::Result<usize> {
        self.0.write(octets)
    }

    fn flush(&mut self) -> io::Result<()> {
        self.0.flush()
    }
}
