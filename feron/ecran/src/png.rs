//! Enregistre une toile ou une image au format PNG, sans compression.

use crate::image::Image;
use crate::toile::Toile;

fn somme(table: &[u32; 256], octets: &[u8], mut c: u32) -> u32 {
    for o in octets {
        c = table[((c ^ *o as u32) & 255) as usize] ^ (c >> 8);
    }
    c
}

pub fn encoder(toile: &Toile) -> Vec<u8> {
    let mut brut = Vec::with_capacity(toile.pixels.len() * 3 + toile.hauteur);
    for ligne in toile.pixels.chunks_exact(toile.largeur.max(1)) {
        brut.push(0);
        for p in ligne {
            brut.extend([(p >> 16) as u8, (p >> 8) as u8, *p as u8]);
        }
    }
    ecrire(toile.largeur, toile.hauteur, 2, &brut)
}

/// Garde l'opacité de chaque pixel.
pub fn encoder_image(image: &Image) -> Vec<u8> {
    let mut brut = Vec::with_capacity(image.pixels.len() * 4 + image.hauteur);
    for ligne in image.pixels.chunks_exact(image.largeur.max(1)) {
        brut.push(0);
        for c in ligne {
            brut.extend([c.0, c.1, c.2, c.3]);
        }
    }
    ecrire(image.largeur, image.hauteur, 6, &brut)
}

/// `sorte` est celle du format : 2 sans opacité, 6 avec.
fn ecrire(largeur: usize, hauteur: usize, sorte: u8, brut: &[u8]) -> Vec<u8> {
    let mut table = [0u32; 256];
    for (n, case) in table.iter_mut().enumerate() {
        *case = (0..8).fold(n as u32, |c, _| match c & 1 {
            1 => 0xEDB8_8320 ^ (c >> 1),
            _ => c >> 1,
        });
    }
    // Un flux « zlib » fait de blocs copiés tels quels.
    let mut flux = vec![0x78, 0x01];
    let mut blocs = brut.chunks(65535).peekable();
    while let Some(bloc) = blocs.next() {
        let n = bloc.len() as u16;
        flux.push(u8::from(blocs.peek().is_none()));
        flux.extend(n.to_le_bytes());
        flux.extend((!n).to_le_bytes());
        flux.extend(bloc);
    }
    let (mut a, mut b) = (1u32, 0u32);
    for o in brut {
        a = (a + *o as u32) % 65521;
        b = (b + a) % 65521;
    }
    flux.extend((b << 16 | a).to_be_bytes());
    let mut sortie = b"\x89PNG\r\n\x1a\n".to_vec();
    let mut morceau = |nom: &[u8], contenu: &[u8]| {
        sortie.extend((contenu.len() as u32).to_be_bytes());
        sortie.extend(nom);
        sortie.extend(contenu);
        let c = somme(&table, contenu, somme(&table, nom, u32::MAX));
        sortie.extend((!c).to_be_bytes());
    };
    let mut entete = Vec::new();
    entete.extend((largeur as u32).to_be_bytes());
    entete.extend((hauteur as u32).to_be_bytes());
    entete.extend([8, sorte, 0, 0, 0]);
    morceau(b"IHDR", &entete);
    morceau(b"IDAT", &flux);
    morceau(b"IEND", &[]);
    sortie
}
