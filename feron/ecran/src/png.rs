//! Enregistre une toile au format PNG, sans compression.

use crate::toile::Toile;

fn somme(table: &[u32; 256], octets: &[u8], mut c: u32) -> u32 {
    for o in octets {
        c = table[((c ^ *o as u32) & 255) as usize] ^ (c >> 8);
    }
    c
}

pub fn encoder(toile: &Toile) -> Vec<u8> {
    let mut table = [0u32; 256];
    for (n, case) in table.iter_mut().enumerate() {
        *case = (0..8).fold(n as u32, |c, _| match c & 1 {
            1 => 0xEDB8_8320 ^ (c >> 1),
            _ => c >> 1,
        });
    }
    let mut brut = Vec::with_capacity(toile.pixels.len() * 3 + toile.hauteur);
    for ligne in toile.pixels.chunks_exact(toile.largeur.max(1)) {
        brut.push(0);
        for p in ligne {
            brut.extend([(p >> 16) as u8, (p >> 8) as u8, *p as u8]);
        }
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
    for o in &brut {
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
    entete.extend((toile.largeur as u32).to_be_bytes());
    entete.extend((toile.hauteur as u32).to_be_bytes());
    entete.extend([8, 2, 0, 0, 0]);
    morceau(b"IHDR", &entete);
    morceau(b"IDAT", &flux);
    morceau(b"IEND", &[]);
    sortie
}
