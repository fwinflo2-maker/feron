//! Images PNG, lues et mises à l'échelle sans dépendance.

use crate::toile::Couleur;

/// Côté le plus long accepté : au-delà, l'image pèserait plus que l'interface.
const COTE_MAX: usize = 4096;

#[derive(Debug, Clone, PartialEq)]
pub struct Image {
    pub largeur: usize,
    pub hauteur: usize,
    /// Ligne par ligne depuis le haut, avec l'opacité.
    pub pixels: Vec<Couleur>,
}

impl Image {
    /// Lit un fichier PNG ; l'erreur est une phrase à montrer.
    pub fn lire(octets: &[u8]) -> Result<Self, String> {
        let Some(suite) = octets.strip_prefix(b"\x89PNG\r\n\x1a\n") else {
            return Err("ce n'est pas une image PNG".into());
        };
        let e = Entete::lire(suite).ok_or("cette image PNG est abîmée")?;
        if e.largeur.max(e.hauteur) > COTE_MAX {
            return Err(format!(
                "cette image est trop grande : {COTE_MAX} pixels de côté au plus"
            ));
        }
        e.pixels(suite)
            .ok_or_else(|| "cette image PNG est abîmée".into())
    }

    /// La même, entière au milieu d'un carré de ce côté.
    pub fn carree(&self, cote: usize) -> Self {
        let grand = self.largeur.max(self.hauteur) as f32;
        let pas = grand / cote.max(1) as f32;
        let marges = (
            (grand - self.largeur as f32) / 2.0,
            (grand - self.hauteur as f32) / 2.0,
        );
        // Ce qu'un pixel d'arrivée couvre au départ : chaque rang et sa part.
        let parts = |rang: usize, marge: f32, fin: usize| {
            let (a, b) = (rang as f32 * pas - marge, (rang + 1) as f32 * pas - marge);
            let rangs = a.max(0.0) as usize..(b.max(0.0).ceil() as usize).min(fin);
            rangs
                .map(|s| (s, (b.min(s as f32 + 1.0) - a.max(s as f32)).max(0.0)))
                .collect::<Vec<_>>()
        };
        let colonnes: Vec<_> = (0..cote)
            .map(|x| parts(x, marges.0, self.largeur))
            .collect();
        let mut pixels = Vec::with_capacity(cote * cote);
        for y in 0..cote {
            let lignes = parts(y, marges.1, self.hauteur);
            for colonne in &colonnes {
                // Une couleur compte autant qu'elle se voit : les bords d'un
                // logo ne prennent pas celle, cachée, du vide autour.
                let mut somme = [0.0f32; 4];
                for (sy, py) in &lignes {
                    for (sx, px) in colonne {
                        let c = self.pixels[sy * self.largeur + sx];
                        let poids = px * py * c.3 as f32;
                        somme[0] += c.0 as f32 * poids;
                        somme[1] += c.1 as f32 * poids;
                        somme[2] += c.2 as f32 * poids;
                        somme[3] += poids;
                    }
                }
                let n = |v: f32| (v / somme[3].max(1e-6)).round() as u8;
                pixels.push(Couleur(
                    n(somme[0]),
                    n(somme[1]),
                    n(somme[2]),
                    (somme[3] / (pas * pas)).round() as u8,
                ));
            }
        }
        Self {
            largeur: cote,
            hauteur: cote,
            pixels,
        }
    }
}

struct Entete {
    largeur: usize,
    hauteur: usize,
    /// Bits par valeur.
    bits: usize,
    sorte: u8,
    entrelacee: bool,
}

/// Le contenu de chaque morceau qui porte ce nom.
fn morceaux<'a>(mut suite: &'a [u8], voulu: &'a [u8; 4]) -> impl Iterator<Item = &'a [u8]> {
    std::iter::from_fn(move || loop {
        let taille = u32::from_be_bytes(suite.get(..4)?.try_into().ok()?) as usize;
        let nom = suite.get(4..8)?;
        let contenu = suite.get(8..8usize.checked_add(taille)?)?;
        suite = suite.get(taille + 12..).unwrap_or(&[]);
        if nom == voulu {
            return Some(contenu);
        }
    })
}

impl Entete {
    fn lire(suite: &[u8]) -> Option<Self> {
        let c = morceaux(suite, b"IHDR").next()?;
        let cote = |k: usize| Some(u32::from_be_bytes(c.get(k..k + 4)?.try_into().ok()?) as usize);
        let e = Self {
            largeur: cote(0)?,
            hauteur: cote(4)?,
            bits: *c.get(8)? as usize,
            sorte: *c.get(9)?,
            entrelacee: *c.get(12)? == 1,
        };
        let permis: &[usize] = match e.sorte {
            0 => &[1, 2, 4, 8, 16],
            3 => &[1, 2, 4, 8],
            2 | 4 | 6 => &[8, 16],
            _ => &[],
        };
        (e.largeur > 0 && e.hauteur > 0 && permis.contains(&e.bits)).then_some(e)
    }

    /// Valeurs par pixel.
    fn valeurs(&self) -> usize {
        match self.sorte {
            2 => 3,
            4 => 2,
            6 => 4,
            _ => 1,
        }
    }

    fn pixels(&self, suite: &[u8]) -> Option<Image> {
        let palette: Vec<[u8; 3]> = morceaux(suite, b"PLTE")
            .next()
            .map_or(Vec::new(), |p| p.as_chunks::<3>().0.to_vec());
        let vide = morceaux(suite, b"tRNS").next().unwrap_or(&[]);
        // Départ et pas de chaque passe, en largeur puis en hauteur.
        let passes: &[[usize; 4]] = match self.entrelacee {
            false => &[[0, 1, 0, 1]],
            true => &[
                [0, 8, 0, 8],
                [4, 8, 0, 8],
                [0, 4, 4, 8],
                [2, 4, 0, 4],
                [0, 2, 2, 4],
                [1, 2, 0, 2],
                [0, 1, 1, 2],
            ],
        };
        let bits = self.bits * self.valeurs();
        let mesures = |p: &[usize; 4]| {
            let l = self.largeur.saturating_sub(p[0]).div_ceil(p[1]);
            let h = self.hauteur.saturating_sub(p[2]).div_ceil(p[3]);
            (l, if l == 0 { 0 } else { h }, (l * bits).div_ceil(8))
        };
        let attendus: usize = passes
            .iter()
            .map(|p| mesures(p).1 * (mesures(p).2 + 1))
            .sum();
        let flux = morceaux(suite, b"IDAT").collect::<Vec<_>>().concat();
        let mut brut = deplier(flux.get(2..)?, attendus)?;
        let mut pixels = vec![Couleur(0, 0, 0, 0); self.largeur * self.hauteur];
        let mut place = 0;
        for p in passes {
            let (l, h, large) = mesures(p);
            let mut avant = vec![0u8; large];
            for y in 0..h {
                let ligne = brut.get_mut(place..place + large + 1)?;
                place += large + 1;
                let (filtre, ligne) = ligne.split_first_mut()?;
                defiltrer(*filtre, ligne, &avant, bits.div_ceil(8))?;
                for x in 0..l {
                    let c = self.couleur(ligne, x, &palette, vide)?;
                    pixels[(p[2] + y * p[3]) * self.largeur + p[0] + x * p[1]] = c;
                }
                avant.copy_from_slice(ligne);
            }
        }
        Some(Image {
            largeur: self.largeur,
            hauteur: self.hauteur,
            pixels,
        })
    }

    fn couleur(&self, ligne: &[u8], x: usize, palette: &[[u8; 3]], vide: &[u8]) -> Option<Couleur> {
        let n = self.valeurs();
        let lue = |k: usize| {
            let rang = x * n + k;
            match self.bits {
                16 => u16::from_be_bytes([ligne[rang * 2], ligne[rang * 2 + 1]]),
                8 => ligne[rang] as u16,
                b => {
                    let decalage = 8 - b - rang * b % 8;
                    (ligne[rang * b / 8] as u16 >> decalage) & ((1 << b) - 1)
                }
            }
        };
        // Une valeur ramenée entre 0 et 255.
        let v = |k: usize| match self.bits {
            16 => (lue(k) >> 8) as u8,
            b => (lue(k) * 255 / ((1 << b) - 1)) as u8,
        };
        // La couleur désignée comme transparente.
        let percee = || {
            let voulue = |k: usize| {
                Some(u16::from_be_bytes([
                    *vide.get(k * 2)?,
                    *vide.get(k * 2 + 1)?,
                ]))
            };
            (0..n).all(|k| voulue(k) == Some(lue(k)))
        };
        let opaque = |percee: bool| if percee { 0 } else { 255 };
        Some(match self.sorte {
            0 => Couleur(v(0), v(0), v(0), opaque(percee())),
            2 => Couleur(v(0), v(1), v(2), opaque(percee())),
            3 => {
                let rang = lue(0) as usize;
                let c = palette.get(rang)?;
                Couleur(c[0], c[1], c[2], vide.get(rang).copied().unwrap_or(255))
            }
            4 => Couleur(v(0), v(0), v(0), v(1)),
            _ => Couleur(v(0), v(1), v(2), v(3)),
        })
    }
}

/// Rend à une ligne ses vraies valeurs, d'après la ligne du dessus.
fn defiltrer(filtre: u8, ligne: &mut [u8], avant: &[u8], pas: usize) -> Option<()> {
    for k in 0..ligne.len() {
        let a = if k >= pas { ligne[k - pas] } else { 0 };
        let b = avant[k];
        let c = if k >= pas { avant[k - pas] } else { 0 };
        let ajout = match filtre {
            0 => 0,
            1 => a,
            2 => b,
            3 => ((a as u16 + b as u16) / 2) as u8,
            4 => {
                let p = a as i32 + b as i32 - c as i32;
                let ecart = |v: u8| (p - v as i32).abs();
                match (ecart(a), ecart(b), ecart(c)) {
                    (x, y, z) if x <= y && x <= z => a,
                    (_, y, z) if y <= z => b,
                    _ => c,
                }
            }
            _ => return None,
        };
        ligne[k] = ligne[k].wrapping_add(ajout);
    }
    Some(())
}

// ------------------------------------------------------- Décompression

struct Bits<'a> {
    octets: &'a [u8],
    garde: u32,
    nombre: u32,
}

impl Bits<'_> {
    fn lire(&mut self, n: u32) -> Option<usize> {
        while self.nombre < n {
            let (o, suite) = self.octets.split_first()?;
            self.garde |= (*o as u32) << self.nombre;
            self.nombre += 8;
            self.octets = suite;
        }
        let v = self.garde & ((1 << n) - 1);
        self.garde >>= n;
        self.nombre -= n;
        Some(v as usize)
    }
}

/// Les codes d'un bloc : combien de chaque longueur, et ce qu'ils désignent.
struct Codes {
    nombres: [usize; 16],
    symboles: Vec<usize>,
}

impl Codes {
    fn nouveaux(longueurs: &[usize]) -> Self {
        let mut nombres = [0; 16];
        longueurs.iter().for_each(|l| nombres[*l] += 1);
        nombres[0] = 0;
        let mut places = [0; 16];
        for l in 1..16 {
            places[l] = places[l - 1] + nombres[l - 1];
        }
        let mut symboles = vec![0; longueurs.len()];
        for (s, l) in longueurs.iter().enumerate().filter(|(_, l)| **l > 0) {
            symboles[places[*l]] = s;
            places[*l] += 1;
        }
        Self { nombres, symboles }
    }

    fn lire(&self, b: &mut Bits) -> Option<usize> {
        let (mut code, mut premier, mut rang) = (0usize, 0usize, 0usize);
        for n in &self.nombres[1..] {
            code |= b.lire(1)?;
            let ecart = code.checked_sub(premier)?;
            if ecart < *n {
                return self.symboles.get(rang + ecart).copied();
            }
            rang += n;
            premier = (premier + n) << 1;
            code <<= 1;
        }
        None
    }
}

/// Première valeur et bits en plus de chaque longueur, puis de chaque distance.
const LONGUEURS: [(usize, u32); 29] = [
    (3, 0),
    (4, 0),
    (5, 0),
    (6, 0),
    (7, 0),
    (8, 0),
    (9, 0),
    (10, 0),
    (11, 1),
    (13, 1),
    (15, 1),
    (17, 1),
    (19, 2),
    (23, 2),
    (27, 2),
    (31, 2),
    (35, 3),
    (43, 3),
    (51, 3),
    (59, 3),
    (67, 4),
    (83, 4),
    (99, 4),
    (115, 4),
    (131, 5),
    (163, 5),
    (195, 5),
    (227, 5),
    (258, 0),
];

/// Les distances doublent toutes les deux valeurs.
fn distance(rang: usize, b: &mut Bits) -> Option<usize> {
    match rang {
        0..=3 => Some(rang + 1),
        4..=29 => {
            let plus = rang as u32 / 2 - 1;
            Some(((2 + (rang & 1)) << plus) + 1 + b.lire(plus)?)
        }
        _ => None,
    }
}

/// Décompresse un flux « deflate », jusqu'aux octets attendus.
fn deplier(octets: &[u8], attendus: usize) -> Option<Vec<u8>> {
    let mut b = Bits {
        octets,
        garde: 0,
        nombre: 0,
    };
    let mut sortie: Vec<u8> = Vec::with_capacity(attendus);
    while sortie.len() < attendus {
        let dernier = b.lire(1)? == 1;
        let (lettres, distances) = match b.lire(2)? {
            0 => {
                // Le bloc copié commence à un octet entier.
                b.lire(b.nombre % 8)?;
                let taille = b.lire(16)?;
                b.lire(16)?;
                for _ in 0..taille {
                    sortie.push(b.lire(8)? as u8);
                }
                if dernier {
                    break;
                }
                continue;
            }
            1 => {
                let mut l = [8; 288];
                l[144..256].fill(9);
                l[256..280].fill(7);
                (Codes::nouveaux(&l), Codes::nouveaux(&[5; 30]))
            }
            2 => codes_du_bloc(&mut b)?,
            _ => return None,
        };
        loop {
            match lettres.lire(&mut b)? {
                256 => break,
                s @ 0..=255 => sortie.push(s as u8),
                s => {
                    let (base, plus) = LONGUEURS.get(s - 257)?;
                    let n = base + b.lire(*plus)?;
                    let rang = distances.lire(&mut b)?;
                    let depart = sortie.len().checked_sub(distance(rang, &mut b)?)?;
                    for k in depart..depart + n {
                        sortie.push(sortie[k]);
                    }
                }
            }
            if sortie.len() > attendus + 258 {
                break;
            }
        }
        if dernier {
            break;
        }
    }
    (sortie.len() >= attendus).then_some(sortie)
}

fn codes_du_bloc(b: &mut Bits) -> Option<(Codes, Codes)> {
    const ORDRE: [usize; 19] = [
        16, 17, 18, 0, 8, 7, 9, 6, 10, 5, 11, 4, 12, 3, 13, 2, 14, 1, 15,
    ];
    let (l, d, n) = (b.lire(5)? + 257, b.lire(5)? + 1, b.lire(4)? + 4);
    let mut courtes = [0; 19];
    for k in &ORDRE[..n] {
        courtes[*k] = b.lire(3)?;
    }
    let codes = Codes::nouveaux(&courtes);
    let mut toutes: Vec<usize> = Vec::with_capacity(l + d);
    while toutes.len() < l + d {
        let (valeur, fois) = match codes.lire(b)? {
            16 => (*toutes.last()?, 3 + b.lire(2)?),
            17 => (0, 3 + b.lire(3)?),
            18 => (0, 11 + b.lire(7)?),
            s => (s, 1),
        };
        toutes.extend(std::iter::repeat_n(valeur, fois));
    }
    let (a, z) = toutes.split_at(l);
    Some((Codes::nouveaux(a), Codes::nouveaux(z.get(..d)?)))
}
