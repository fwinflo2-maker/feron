//! `rustls`, avec les certificats du système.

use rustls::pki_types::ServerName;
use rustls::{CertificateError, ClientConfig, ClientConnection, RootCertStore, StreamOwned};
use std::io::{self, Read, Write};
use std::net::TcpStream;
use std::sync::{Arc, OnceLock};

pub(crate) struct Chiffre(StreamOwned<ClientConnection, TcpStream>);

/// Les certificats du système se lisent une fois par programme.
fn reglages() -> io::Result<Arc<ClientConfig>> {
    static REGLAGES: OnceLock<Result<Arc<ClientConfig>, String>> = OnceLock::new();
    let lire = || {
        let mut autorites = RootCertStore::empty();
        autorites.add_parsable_certificates(rustls_native_certs::load_native_certs().certs);
        if autorites.is_empty() {
            return Err("aucun certificat d'autorité sur cet ordinateur".to_string());
        }
        // Déconseillé par `rustls` pour une seule raison : `ring` n'a pas
        // d'échange de clés à l'épreuve d'un ordinateur quantique. L'autre
        // moteur demande une bibliothèque en C bien plus lourde à construire.
        #[allow(deprecated)]
        let chiffrement = Arc::new(rustls::crypto::ring::default_provider());
        let reglages = ClientConfig::builder_with_provider(chiffrement)
            .with_safe_default_protocol_versions()
            .map_err(|cause| cause.to_string())?
            .with_root_certificates(autorites)
            .with_no_client_auth();
        Ok(Arc::new(reglages))
    };
    REGLAGES.get_or_init(lire).clone().map_err(io::Error::other)
}

pub(crate) fn ouvrir(hote: &str, mut flux: TcpStream) -> io::Result<Chiffre> {
    let nom = ServerName::try_from(hote.to_string()).map_err(io::Error::other)?;
    let mut liaison = ClientConnection::new(reglages()?, nom).map_err(io::Error::other)?;
    while liaison.is_handshaking() {
        liaison.complete_io(&mut flux).map_err(expliquer)?;
    }
    Ok(Chiffre(StreamOwned::new(liaison, flux)))
}

/// Les refus courants, en français.
fn expliquer(cause: io::Error) -> io::Error {
    use rustls::Error::{AlertReceived, InvalidCertificate, InvalidMessage};
    let origine = cause.get_ref().and_then(|c| c.downcast_ref());
    let phrase = match origine {
        Some(InvalidCertificate(defaut)) => match defaut {
            CertificateError::Expired
            | CertificateError::ExpiredContext { .. }
            | CertificateError::NotValidYet
            | CertificateError::NotValidYetContext { .. } => {
                "son certificat a expiré, ou n'est pas encore valable"
            }
            CertificateError::NotValidForName | CertificateError::NotValidForNameContext { .. } => {
                "son certificat est celui d'un autre site"
            }
            CertificateError::Revoked => "son certificat a été révoqué",
            _ => "son certificat ne vient pas d'une autorité reconnue",
        },
        Some(AlertReceived(_) | InvalidMessage(_)) => "il refuse la connexion protégée",
        _ => return cause,
    };
    io::Error::new(io::ErrorKind::InvalidData, phrase)
}

impl Chiffre {
    pub(crate) fn flux(&self) -> &TcpStream {
        &self.0.sock
    }
}

impl Read for Chiffre {
    fn read(&mut self, vers: &mut [u8]) -> io::Result<usize> {
        // Une fin sans annonce donne ici une erreur, comme sous Windows.
        self.0.read(vers)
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
