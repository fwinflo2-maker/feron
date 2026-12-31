//! Empreintes SHA-256 et sceaux HMAC : ils prouvent qu'un cookie ou l'état
//! d'un composant vient bien de ce site. Rien n'est chiffré ici.

use std::hash::{BuildHasher, Hasher};
use std::path::Path;
use std::sync::OnceLock;

const RACINES: [u32; 64] = [
    0x428a2f98, 0x71374491, 0xb5c0fbcf, 0xe9b5dba5, 0x3956c25b, 0x59f111f1, 0x923f82a4, 0xab1c5ed5,
    0xd807aa98, 0x12835b01, 0x243185be, 0x550c7dc3, 0x72be5d74, 0x80deb1fe, 0x9bdc06a7, 0xc19bf174,
    0xe49b69c1, 0xefbe4786, 0x0fc19dc6, 0x240ca1cc, 0x2de92c6f, 0x4a7484aa, 0x5cb0a9dc, 0x76f988da,
    0x983e5152, 0xa831c66d, 0xb00327c8, 0xbf597fc7, 0xc6e00bf3, 0xd5a79147, 0x06ca6351, 0x14292967,
    0x27b70a85, 0x2e1b2138, 0x4d2c6dfc, 0x53380d13, 0x650a7354, 0x766a0abb, 0x81c2c92e, 0x92722c85,
    0xa2bfe8a1, 0xa81a664b, 0xc24b8b70, 0xc76c51a3, 0xd192e819, 0xd6990624, 0xf40e3585, 0x106aa070,
    0x19a4c116, 0x1e376c08, 0x2748774c, 0x34b0bcb5, 0x391c0cb3, 0x4ed8aa4a, 0x5b9cca4f, 0x682e6ff3,
    0x748f82ee, 0x78a5636f, 0x84c87814, 0x8cc70208, 0x90befffa, 0xa4506ceb, 0xbef9a3f7, 0xc67178f2,
];

fn sha256(message: &[u8]) -> [u8; 32] {
    let mut etat: [u32; 8] = [
        0x6a09e667, 0xbb67ae85, 0x3c6ef372, 0xa54ff53a, 0x510e527f, 0x9b05688c, 0x1f83d9ab,
        0x5be0cd19,
    ];
    let mut complet = message.to_vec();
    complet.push(0x80);
    while complet.len() % 64 != 56 {
        complet.push(0);
    }
    complet.extend((message.len() as u64 * 8).to_be_bytes());
    for bloc in complet.as_chunks::<64>().0 {
        let mut w = [0u32; 64];
        for (mot, octets) in w.iter_mut().zip(bloc.as_chunks::<4>().0) {
            *mot = u32::from_be_bytes(*octets);
        }
        for i in 16..64 {
            let (a, b) = (w[i - 15], w[i - 2]);
            let s0 = a.rotate_right(7) ^ a.rotate_right(18) ^ (a >> 3);
            let s1 = b.rotate_right(17) ^ b.rotate_right(19) ^ (b >> 10);
            w[i] = w[i - 16]
                .wrapping_add(s0)
                .wrapping_add(w[i - 7])
                .wrapping_add(s1);
        }
        let [mut a, mut b, mut c, mut d, mut e, mut f, mut g, mut h] = etat;
        for i in 0..64 {
            let s1 = e.rotate_right(6) ^ e.rotate_right(11) ^ e.rotate_right(25);
            let t1 = h
                .wrapping_add(s1)
                .wrapping_add((e & f) ^ (!e & g))
                .wrapping_add(RACINES[i])
                .wrapping_add(w[i]);
            let s0 = a.rotate_right(2) ^ a.rotate_right(13) ^ a.rotate_right(22);
            let t2 = s0.wrapping_add((a & b) ^ (a & c) ^ (b & c));
            (h, g, f, e) = (g, f, e, d.wrapping_add(t1));
            (d, c, b, a) = (c, b, a, t1.wrapping_add(t2));
        }
        for (mot, v) in etat.iter_mut().zip([a, b, c, d, e, f, g, h]) {
            *mot = mot.wrapping_add(v);
        }
    }
    let mut resultat = [0; 32];
    for (place, mot) in resultat.as_chunks_mut::<4>().0.iter_mut().zip(etat) {
        *place = mot.to_be_bytes();
    }
    resultat
}

fn hmac(cle: &[u8], message: &[u8]) -> [u8; 32] {
    let mut bloc = [0u8; 64];
    match cle.len() > 64 {
        true => bloc[..32].copy_from_slice(&sha256(cle)),
        false => bloc[..cle.len()].copy_from_slice(cle),
    }
    let mut dedans: Vec<u8> = bloc.iter().map(|o| o ^ 0x36).collect();
    dedans.extend(message);
    let mut dehors: Vec<u8> = bloc.iter().map(|o| o ^ 0x5c).collect();
    dehors.extend(sha256(&dedans));
    sha256(&dehors)
}

fn en_hexa(octets: &[u8]) -> String {
    octets.iter().map(|o| format!("{o:02x}")).collect()
}

/// Trente-deux octets que personne ne peut deviner. La bibliothèque standard
/// tire ses clés de hachage du générateur du système : 128 bits, une fois par
/// fil. Sous Unix, le générateur se lit directement.
fn hasard() -> [u8; 32] {
    use std::io::Read;
    let mut lus = [0; 32];
    if cfg!(unix) {
        let source = std::fs::File::open("/dev/urandom");
        if source.and_then(|mut f| f.read_exact(&mut lus)).is_ok() {
            return lus;
        }
    }
    let mut matiere = Vec::new();
    for rang in 0..8u64 {
        let mut melange = std::collections::hash_map::RandomState::new().build_hasher();
        melange.write_u64(rang);
        matiere.extend(melange.finish().to_le_bytes());
    }
    let instant = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH);
    matiere.extend(instant.map_or(0, |d| d.as_nanos()).to_le_bytes());
    sha256(&matiere)
}

/// Un mot que personne ne peut deviner.
pub fn jeton() -> String {
    en_hexa(&hasard())
}

static CLE: OnceLock<Vec<u8>> = OnceLock::new();

/// Clé du site : `ATLAS_SECRET`, sinon le fichier `.atlas/secret` du projet,
/// écrit la première fois. Un projet où l'on ne peut pas écrire reçoit une clé
/// neuve à chaque lancement.
fn cle(racine: Option<&Path>) -> &'static [u8] {
    CLE.get_or_init(|| {
        if let Some(choisie) = std::env::var_os("ATLAS_SECRET").filter(|v| !v.is_empty()) {
            return choisie.to_string_lossy().into_owned().into_bytes();
        }
        let neuve = en_hexa(&hasard()).into_bytes();
        let Some(racine) = racine else { return neuve };
        let fichier = racine.join(".atlas").join("secret");
        let lire = || std::fs::read(&fichier).ok().filter(|c| c.len() >= 32);
        if let Some(gardee) = lire() {
            return gardee;
        }
        let _ = std::fs::create_dir_all(racine.join(".atlas"));
        // Deux lancements à la fois : le premier fichier écrit l'emporte.
        let ouvert = std::fs::OpenOptions::new()
            .write(true)
            .create_new(true)
            .open(&fichier);
        match ouvert {
            Ok(mut f) => {
                let _ = std::io::Write::write_all(&mut f, &neuve);
                neuve
            }
            Err(_) => lire().unwrap_or(neuve),
        }
    })
}

pub fn sceller(racine: Option<&Path>, texte: &str) -> String {
    en_hexa(&hmac(cle(racine), texte.as_bytes()))
}

/// Compare sans révéler par la durée où les deux diffèrent.
pub fn juste(racine: Option<&Path>, texte: &str, sceau: &str) -> bool {
    let attendu = sceller(racine, texte);
    let ecart = attendu.bytes().zip(sceau.bytes());
    attendu.len() == sceau.len() && ecart.fold(0, |e, (a, b)| e | (a ^ b)) == 0
}

#[cfg(test)]
mod essais {
    use super::*;

    #[test]
    fn empreintes_connues() {
        let vide = "e3b0c44298fc1c149afbf4c8996fb92427ae41e4649b934ca495991b7852b855";
        assert_eq!(en_hexa(&sha256(b"")), vide);
        let abc = "ba7816bf8f01cfea414140de5dae2223b00361a396177a9cb410ff61f20015ad";
        assert_eq!(en_hexa(&sha256(b"abc")), abc);
        let long = "248d6a61d20638b8e5c026930c3e6039a33ce45964ff2167f6ecedd419db06c1";
        let texte = b"abcdbcdecdefdefgefghfghighijhijkijkljklmklmnlmnomnopnopq";
        assert_eq!(en_hexa(&sha256(texte)), long);
    }

    #[test]
    fn sceau_connu() {
        // RFC 4231, cas 2.
        let attendu = "5bdcc146bf60754e6a042426089575c75a003f089d2739839dec58b964ec3843";
        let obtenu = hmac(b"Jefe", b"what do ya want for nothing?");
        assert_eq!(en_hexa(&obtenu), attendu);
    }
}
