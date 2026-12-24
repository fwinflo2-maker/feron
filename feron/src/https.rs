//! Branche le paquet `feron-https` sur le module `réseau`.

use feron::reseau::{Flux, Protection};
use std::io::{self, Read, Write};
use std::net::TcpStream;
use std::time::Duration;

pub struct Https;

struct Protege(::https::Protegee);

impl Protection for Https {
    fn proteger(&self, hote: &str, flux: TcpStream) -> io::Result<Box<dyn Flux>> {
        Ok(Box::new(Protege(::https::proteger(hote, flux)?)))
    }
}

impl Flux for Protege {
    fn patienter(&self, delai: Duration) -> io::Result<()> {
        self.0.flux().patienter(delai)
    }
}

impl Read for Protege {
    fn read(&mut self, vers: &mut [u8]) -> io::Result<usize> {
        self.0.read(vers)
    }
}

impl Write for Protege {
    fn write(&mut self, octets: &[u8]) -> io::Result<usize> {
        self.0.write(octets)
    }

    fn flush(&mut self) -> io::Result<()> {
        self.0.flush()
    }
}
