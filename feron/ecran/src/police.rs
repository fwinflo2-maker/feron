//! Lecture des polices TrueType et tracé des lettres.
//!
//! Les polices sont celles du système : aucune n'est copiée dans Feron. Une
//! lettre absente de la première est cherchée dans les suivantes. Ni les
//! ligatures, ni l'écriture de droite à gauche ne sont gérées.

use crate::toile::{Couleur, Toile};
use std::collections::HashMap;
use std::path::PathBuf;
use std::rc::Rc;

struct Police {
    octets: Vec<u8>,
    glyf: usize,
    loca: usize,
    hmtx: usize,
    cmap: (usize, u16),
    loca_long: bool,
    unites: f32,
    montee: f32,
    descente: f32,
    lettres: usize,
    avances: usize,
}

type Point = (f32, f32);

impl Police {
    fn u16(&self, i: usize) -> usize {
        match self.octets.get(i..i + 2) {
            Some(o) => u16::from_be_bytes([o[0], o[1]]) as usize,
            None => 0,
        }
    }

    fn i16(&self, i: usize) -> f32 {
        self.u16(i) as u16 as i16 as f32
    }

    fn u32(&self, i: usize) -> usize {
        self.u16(i) << 16 | self.u16(i + 2)
    }

    fn lire(octets: Vec<u8>) -> Option<Self> {
        let mut p = Self {
            octets,
            glyf: 0,
            loca: 0,
            hmtx: 0,
            cmap: (0, 0),
            loca_long: false,
            unites: 1.0,
            montee: 0.0,
            descente: 0.0,
            lettres: 0,
            avances: 0,
        };
        if p.u32(0) != 0x0001_0000 {
            return None;
        }
        let table = |p: &Self, nom: &[u8]| {
            (0..p.u16(4))
                .map(|i| 12 + 16 * i)
                .find(|i| p.octets.get(*i..*i + 4) == Some(nom))
                .map(|i| p.u32(i + 8))
        };
        let tete = table(&p, b"head")?;
        let hhea = table(&p, b"hhea")?;
        let cmap = table(&p, b"cmap")?;
        p.glyf = table(&p, b"glyf")?;
        p.loca = table(&p, b"loca")?;
        p.hmtx = table(&p, b"hmtx")?;
        p.lettres = p.u16(table(&p, b"maxp")? + 4);
        p.unites = p.u16(tete + 18).max(1) as f32;
        p.loca_long = p.u16(tete + 50) == 1;
        p.montee = p.i16(hhea + 4) / p.unites;
        p.descente = -p.i16(hhea + 6) / p.unites;
        p.avances = p.u16(hhea + 34).max(1);
        p.cmap = (0..p.u16(cmap + 2))
            .map(|i| {
                let place = cmap + p.u32(cmap + 8 + 8 * i);
                (place, p.u16(place) as u16)
            })
            .filter(|(_, format)| matches!(format, 4 | 12))
            .max_by_key(|(_, format)| *format)?;
        Some(p)
    }

    /// Rang d'une lettre dans la police ; 0 si elle manque.
    fn rang(&self, c: char) -> usize {
        let (t, format) = self.cmap;
        let c = c as usize;
        if format == 12 {
            let (mut bas, mut haut) = (0, self.u32(t + 12));
            while bas < haut {
                let milieu = (bas + haut) / 2;
                let g = t + 16 + 12 * milieu;
                if c < self.u32(g) {
                    haut = milieu;
                } else if c > self.u32(g + 4) {
                    bas = milieu + 1;
                } else {
                    return self.u32(g + 8) + c - self.u32(g);
                }
            }
            return 0;
        }
        let double = self.u16(t + 6);
        for i in (0..double).step_by(2) {
            if c > self.u16(t + 14 + i) {
                continue;
            }
            let debut = self.u16(t + 16 + double + i);
            if c < debut {
                return 0;
            }
            let delta = self.u16(t + 16 + 2 * double + i);
            let place = t + 16 + 3 * double + i;
            let ecart = self.u16(place);
            let g = match ecart {
                0 => c,
                _ => self.u16(place + ecart + 2 * (c - debut)),
            };
            return if g == 0 { 0 } else { (g + delta) & 0xffff };
        }
        0
    }

    fn avance(&self, g: usize) -> f32 {
        self.u16(self.hmtx + 4 * g.min(self.avances - 1)) as f32 / self.unites
    }

    /// Contours d'une lettre, en unités de la police.
    fn contours(&self, g: usize, profondeur: usize, sortie: &mut Vec<Vec<(Point, bool)>>) {
        if g >= self.lettres || profondeur > 6 {
            return;
        }
        let place = |i: usize| match self.loca_long {
            true => self.u32(self.loca + 4 * i),
            false => 2 * self.u16(self.loca + 2 * i),
        };
        let (debut, fin) = (place(g), place(g + 1));
        if fin <= debut {
            return;
        }
        let t = self.glyf + debut;
        let nombre = self.i16(t);
        if nombre < 0.0 {
            return self.composee(t + 10, profondeur, sortie);
        }
        let nombre = nombre as usize;
        let fins: Vec<usize> = (0..nombre).map(|i| self.u16(t + 10 + 2 * i)).collect();
        let points = fins.last().map_or(0, |f| f + 1);
        let mut i = t + 10 + 2 * nombre;
        i += 2 + self.u16(i);
        let octet = |i: usize| self.octets.get(i).copied().unwrap_or(0);
        let mut marques = Vec::with_capacity(points);
        while marques.len() < points {
            let m = octet(i);
            i += 1;
            marques.push(m);
            if m & 8 != 0 {
                let fois = octet(i) as usize;
                i += 1;
                marques.extend(std::iter::repeat_n(m, fois.min(points - marques.len())));
            }
        }
        let mut axe = |court: u8, meme: u8| {
            let mut v = 0.0;
            let valeurs: Vec<f32> = marques
                .iter()
                .map(|m| {
                    if m & court != 0 {
                        let d = octet(i) as f32;
                        i += 1;
                        v += if m & meme != 0 { d } else { -d };
                    } else if m & meme == 0 {
                        v += self.i16(i);
                        i += 2;
                    }
                    v
                })
                .collect();
            valeurs
        };
        let xs = axe(2, 16);
        let ys = axe(4, 32);
        let mut debut = 0;
        for f in fins {
            if f >= debut && f < points {
                let contour = (debut..=f).map(|k| ((xs[k], ys[k]), marques[k] & 1 != 0));
                sortie.push(contour.collect());
            }
            debut = f + 1;
        }
    }

    /// Lettre faite de plusieurs autres, comme « é ».
    fn composee(&self, mut i: usize, profondeur: usize, sortie: &mut Vec<Vec<(Point, bool)>>) {
        loop {
            let (m, g) = (self.u16(i), self.u16(i + 2));
            i += 4;
            let (dx, dy);
            if m & 1 != 0 {
                (dx, dy) = (self.i16(i), self.i16(i + 2));
                i += 4;
            } else {
                let mot = self.u16(i);
                (dx, dy) = ((mot >> 8) as u8 as i8 as f32, mot as u8 as i8 as f32);
                i += 2;
            }
            let f = |i: usize| self.i16(i) / 16384.0;
            let (mut a, mut b, mut c, mut d) = (1.0, 0.0, 0.0, 1.0);
            if m & 8 != 0 {
                a = f(i);
                d = a;
                i += 2;
            } else if m & 0x40 != 0 {
                (a, d) = (f(i), f(i + 2));
                i += 4;
            } else if m & 0x80 != 0 {
                (a, b, c, d) = (f(i), f(i + 2), f(i + 4), f(i + 6));
                i += 8;
            }
            let avant = sortie.len();
            self.contours(g, profondeur + 1, sortie);
            let (dx, dy) = if m & 2 != 0 { (dx, dy) } else { (0.0, 0.0) };
            for ((x, y), _) in sortie[avant..].iter_mut().flatten() {
                (*x, *y) = (a * *x + c * *y + dx, b * *x + d * *y + dy);
            }
            if m & 0x20 == 0 {
                return;
            }
        }
    }
}

/// Image d'une lettre, à placer par rapport à la ligne d'écriture.
struct Image {
    x: i32,
    y: i32,
    l: usize,
    couvertures: Vec<u8>,
}

/// Accumule l'aire couverte par chaque trait ; une somme de gauche à droite
/// donne ensuite la part couverte de chaque pixel.
struct Aire {
    l: usize,
    h: usize,
    cases: Vec<f32>,
}

impl Aire {
    fn segment(&mut self, a: Point, b: Point) {
        if a.1 == b.1 {
            return;
        }
        let (sens, a, b) = if a.1 < b.1 { (1.0, a, b) } else { (-1.0, b, a) };
        let pente = (b.0 - a.0) / (b.1 - a.1);
        let mut x = a.0;
        for y in a.1.max(0.0) as usize..self.h.min(b.1.ceil() as usize) {
            let ligne = y * self.l;
            let dy = (y as f32 + 1.0).min(b.1) - (y as f32).max(a.1);
            let suivant = x + pente * dy;
            let d = dy * sens;
            let (x0, x1) = if x < suivant {
                (x, suivant)
            } else {
                (suivant, x)
            };
            let (i0, i1) = (x0.floor(), x1.ceil());
            let (r0, r1) = (i0 as usize, i1 as usize);
            let cases = &mut self.cases[ligne..];
            if r1 <= r0 + 1 {
                let part = 0.5 * (x + suivant) - i0;
                cases[r0] += d - d * part;
                cases[r0 + 1] += d * part;
            } else {
                let s = 1.0 / (x1 - x0);
                let f0 = x0 - i0;
                let a0 = 0.5 * s * (1.0 - f0) * (1.0 - f0);
                let f1 = x1 - i1 + 1.0;
                let am = 0.5 * s * f1 * f1;
                cases[r0] += d * a0;
                if r1 == r0 + 2 {
                    cases[r0 + 1] += d * (1.0 - a0 - am);
                } else {
                    let a1 = s * (1.5 - f0);
                    cases[r0 + 1] += d * (a1 - a0);
                    for case in &mut cases[r0 + 2..r1 - 1] {
                        *case += d * s;
                    }
                    let a2 = a1 + (r1 - r0 - 3) as f32 * s;
                    cases[r1 - 1] += d * (1.0 - a2 - am);
                }
                cases[r1] += d * am;
            }
            x = suivant;
        }
    }

    fn courbe(&mut self, a: Point, c: Point, b: Point) {
        let ecart = (a.0 - 2.0 * c.0 + b.0).hypot(a.1 - 2.0 * c.1 + b.1);
        let n = (ecart.sqrt() * 1.5).ceil().clamp(1.0, 24.0) as usize;
        let mut avant = a;
        for i in 1..=n {
            let t = i as f32 / n as f32;
            let u = 1.0 - t;
            let p = (
                u * u * a.0 + 2.0 * u * t * c.0 + t * t * b.0,
                u * u * a.1 + 2.0 * u * t * c.1 + t * t * b.1,
            );
            self.segment(avant, p);
            avant = p;
        }
    }
}

/// Les polices d'une interface, et les lettres déjà tracées.
pub struct Polices {
    normales: Vec<Rc<Police>>,
    grasses: Vec<Rc<Police>>,
    /// Lettres de même largeur, pour le code, puis les autres.
    fixes: Vec<Rc<Police>>,
    images: HashMap<(usize, usize, u32, u8), Rc<Image>>,
}

/// Fichiers essayés, du préféré au dernier recours.
fn candidats(gras: bool) -> Vec<PathBuf> {
    let windows = std::env::var("WINDIR").unwrap_or_else(|_| "C:\\Windows".into());
    let noms: [&str; 7] = match gras {
        true => [
            "segoeuib", "arialbd", "seguisb", "segoeui", "arial", "seguisym", "",
        ],
        false => ["segoeui", "arial", "seguisym", "", "", "", ""],
    };
    let w = noms.iter().filter(|n| !n.is_empty());
    let mut tous: Vec<PathBuf> = w
        .map(|n| format!("{windows}\\Fonts\\{n}.ttf").into())
        .collect();
    let suffixe = if gras { "-Bold" } else { "" };
    tous.push(format!("/usr/share/fonts/truetype/dejavu/DejaVuSans{suffixe}.ttf").into());
    let suffixe = if gras { "Bold" } else { "Regular" };
    tous.push(format!("/usr/share/fonts/truetype/liberation/LiberationSans-{suffixe}.ttf").into());
    let suffixe = if gras { " Bold" } else { "" };
    tous.push(format!("/System/Library/Fonts/Supplemental/Arial{suffixe}.ttf").into());
    tous
}

fn fixes() -> Vec<PathBuf> {
    let windows = std::env::var("WINDIR").unwrap_or_else(|_| "C:\\Windows".into());
    vec![
        format!("{windows}\\Fonts\\consola.ttf").into(),
        format!("{windows}\\Fonts\\cour.ttf").into(),
        "/usr/share/fonts/truetype/dejavu/DejaVuSansMono.ttf".into(),
        "/usr/share/fonts/truetype/liberation/LiberationMono-Regular.ttf".into(),
        "/System/Library/Fonts/Supplemental/Courier New.ttf".into(),
    ]
}

/// Rang de chaque famille.
const FIXE: usize = 2;

/// Vrai si une ligne peut finir à l'espace placée entre ces deux lettres. Un
/// guillemet reste avec son mot, et « ! », « ? », « : » ou « ; » avec le leur.
pub(crate) fn se_coupe(avant: Option<char>, apres: Option<char>) -> bool {
    avant != Some('«') && !apres.is_some_and(|c| "»!?:;".contains(c))
}

/// Les mots d'une ligne, chacun avec l'espace qui le suit.
fn mots(t: &str) -> Vec<&str> {
    let mut b = Vec::new();
    let (mut debut, mut avant) = (0, None);
    for (i, c) in t.char_indices() {
        if c == ' ' && se_coupe(avant, t[i + 1..].chars().next()) {
            b.push(&t[debut..=i]);
            debut = i + 1;
        }
        avant = Some(c);
    }
    if debut < t.len() {
        b.push(&t[debut..]);
    }
    b
}

impl Polices {
    pub fn du_systeme() -> Result<Self, String> {
        let charger = |fichiers: Vec<PathBuf>| -> Vec<Rc<Police>> {
            let fichiers = fichiers.into_iter();
            let lus = fichiers.filter_map(|f| Police::lire(std::fs::read(f).ok()?));
            lus.map(Rc::new).collect()
        };
        let normales = charger(candidats(false));
        let mut grasses = charger(candidats(true));
        if normales.is_empty() {
            return Err("aucune police TrueType connue sur ce système".into());
        }
        if grasses.is_empty() {
            grasses = normales.clone();
        }
        let mut fixes = charger(fixes());
        fixes.extend(normales.iter().cloned());
        Ok(Self {
            normales,
            grasses,
            fixes,
            images: HashMap::new(),
        })
    }

    fn famille(&self, f: usize) -> &[Rc<Police>] {
        match f {
            0 => &self.normales,
            FIXE => &self.fixes,
            _ => &self.grasses,
        }
    }

    /// Largeur d'une lettre de code.
    pub fn case(&self, taille: f32) -> f32 {
        let (i, g) = self.trouver('0', FIXE);
        self.fixes[i].avance(g) * taille
    }

    pub fn ligne_de_code(&self, taille: f32) -> f32 {
        (self.fixes[0].montee + self.fixes[0].descente) * taille
    }

    /// Écrit du code : chaque lettre occupe une case, une tabulation quatre.
    pub fn ecrire_code(
        &mut self,
        toile: &mut Toile,
        texte: impl Iterator<Item = char>,
        x: f32,
        y: f32,
        taille: f32,
        c: Couleur,
    ) {
        let e = toile.echelle;
        let base = ((y + self.fixes[0].montee * taille) * e).round() as i32;
        let case = self.case(taille) * e;
        let mut stylo = x * e;
        for lettre in texte {
            if !lettre.is_whitespace() {
                self.lettre(toile, lettre, stylo, base, taille * e, FIXE, c);
            }
            stylo += if lettre == '\t' { 4.0 * case } else { case };
        }
    }

    #[allow(clippy::too_many_arguments)]
    fn lettre(
        &mut self,
        toile: &mut Toile,
        lettre: char,
        stylo: f32,
        base: i32,
        corps: f32,
        f: usize,
        c: Couleur,
    ) {
        let (i, g) = self.trouver(lettre, f);
        // Quatre positions par pixel : l'espacement reste régulier.
        let quart = ((stylo - stylo.floor()) * 4.0) as u8;
        let image = self.image(i, g, corps, f, quart);
        if image.l > 0 {
            let gauche = stylo.floor() as i32 + image.x;
            toile.masque(gauche, base + image.y, image.l, &image.couvertures, c);
        }
    }

    /// Police et rang d'une lettre.
    fn trouver(&self, c: char, f: usize) -> (usize, usize) {
        let famille = self.famille(f);
        let trouvee = famille
            .iter()
            .enumerate()
            .find_map(|(i, p)| match p.rang(c) {
                0 => None,
                g => Some((i, g)),
            });
        trouvee.unwrap_or((0, 0))
    }

    pub fn avance(&self, c: char, taille: f32, gras: bool) -> f32 {
        // Une tabulation vaut quatre espaces ; un accent isolé n'avance pas.
        if c == '\t' {
            return 4.0 * self.avance(' ', taille, gras);
        }
        let (i, g) = self.trouver(c, gras.into());
        self.famille(gras.into())[i].avance(g) * taille
    }

    pub fn largeur(&self, texte: &str, taille: f32, gras: bool) -> f32 {
        texte.chars().map(|c| self.avance(c, taille, gras)).sum()
    }

    /// Distance du haut de la ligne à la ligne d'écriture, puis hauteur totale.
    pub fn ligne(&self, taille: f32, gras: bool) -> (f32, f32) {
        let p = &self.famille(gras.into())[0];
        (p.montee * taille, (p.montee + p.descente) * taille)
    }

    /// Coupe un texte en lignes qui tiennent dans une largeur.
    pub fn couper(&self, texte: &str, taille: f32, gras: bool, largeur: f32) -> Vec<String> {
        let mut lignes = Vec::new();
        for paragraphe in texte.split('\n') {
            let (mut ligne, mut prise) = (String::new(), 0.0);
            for mot in mots(paragraphe) {
                let utile = self.largeur(mot.trim_end(), taille, gras);
                if prise + utile > largeur + 0.5 && !ligne.is_empty() {
                    lignes.push(std::mem::take(&mut ligne).trim_end().to_string());
                    prise = 0.0;
                }
                if utile <= largeur + 0.5 {
                    ligne.push_str(mot);
                    prise += self.largeur(mot, taille, gras);
                    continue;
                }
                // Un mot plus long que la ligne se coupe où il faut.
                for c in mot.chars() {
                    let a = self.avance(c, taille, gras);
                    if prise + a > largeur && !ligne.is_empty() {
                        lignes.push(std::mem::take(&mut ligne));
                        prise = 0.0;
                    }
                    ligne.push(c);
                    prise += a;
                }
            }
            lignes.push(ligne.trim_end().to_string());
        }
        lignes
    }

    /// Raccourcit un texte avec « … » s'il dépasse.
    pub fn abreger(&self, texte: &str, taille: f32, gras: bool, largeur: f32) -> String {
        // Un texte vide tient partout, même quand une icône a pris toute la place.
        if texte.is_empty() || self.largeur(texte, taille, gras) <= largeur + 0.5 {
            return texte.to_string();
        }
        let mut reste = largeur - self.avance('…', taille, gras);
        let gardees = texte.chars().take_while(|c| {
            reste -= self.avance(*c, taille, gras);
            reste >= 0.0
        });
        let court: String = gardees.collect();
        format!("{}…", court.trim_end())
    }

    /// Écrit une ligne ; `y` est le haut de la ligne.
    #[allow(clippy::too_many_arguments)]
    pub fn ecrire(
        &mut self,
        toile: &mut Toile,
        texte: &str,
        x: f32,
        y: f32,
        taille: f32,
        gras: bool,
        c: Couleur,
    ) {
        let e = toile.echelle;
        let base = ((y + self.ligne(taille, gras).0) * e).round() as i32;
        let mut stylo = x * e;
        for lettre in texte.chars() {
            let avance = self.avance(lettre, taille, gras) * e;
            if !lettre.is_whitespace() {
                self.lettre(toile, lettre, stylo, base, taille * e, gras.into(), c);
            }
            stylo += avance;
        }
    }

    fn image(&mut self, i: usize, g: usize, corps: f32, f: usize, quart: u8) -> Rc<Image> {
        let cle = (i + 100 * f, g, corps.to_bits(), quart);
        if let Some(image) = self.images.get(&cle) {
            return image.clone();
        }
        // Une animation de taille ne doit pas remplir la mémoire.
        if self.images.len() > 8000 {
            self.images.clear();
        }
        let p = &self.famille(f)[i];
        let mut contours = Vec::new();
        p.contours(g, 0, &mut contours);
        let e = corps / p.unites;
        let tous = contours.iter().flatten().map(|(p, _)| *p);
        let (mut x0, mut y0, mut x1, mut y1) = (f32::MAX, f32::MAX, f32::MIN, f32::MIN);
        for (x, y) in tous {
            (x0, x1) = (x0.min(x), x1.max(x));
            (y0, y1) = (y0.min(y), y1.max(y));
        }
        let mut image = Image {
            x: 0,
            y: 0,
            l: 0,
            couvertures: Vec::new(),
        };
        if x1 >= x0 && (x1 - x0) * e < 4000.0 && (y1 - y0) * e < 4000.0 {
            let glisse = quart as f32 / 4.0;
            let gauche = (x0 * e + glisse).floor();
            let haut = (-y1 * e).floor();
            let l = ((x1 * e + glisse).ceil() - gauche) as usize + 2;
            let h = ((-y0 * e).ceil() - haut) as usize + 1;
            let mut aire = Aire {
                l,
                h,
                cases: vec![0.0; l * h + 2],
            };
            let place = |(x, y): Point| (x * e + glisse - gauche, -y * e - haut);
            for contour in &contours {
                tracer(contour, &place, &mut aire);
            }
            let mut couvertures = Vec::with_capacity(l * h);
            for ligne in aire.cases[..l * h].chunks_exact(l) {
                let mut somme = 0.0;
                couvertures.extend(ligne.iter().map(|c| {
                    somme += c;
                    (f32::abs(somme).min(1.0) * 255.0 + 0.5) as u8
                }));
            }
            image = Image {
                x: gauche as i32,
                y: haut as i32,
                l,
                couvertures,
            };
        }
        let image = Rc::new(image);
        self.images.insert(cle, image.clone());
        image
    }
}

/// Part couverte de chaque pixel par une forme fermée, dans une image donnée.
pub(crate) fn couvrir(points: &[Point], l: usize, h: usize) -> Vec<u8> {
    let mut aire = Aire {
        l,
        h,
        cases: vec![0.0; l * h + 2],
    };
    for (k, a) in points.iter().enumerate() {
        aire.segment(*a, points[(k + 1) % points.len()]);
    }
    let mut parts = Vec::with_capacity(l * h);
    for ligne in aire.cases[..l * h].chunks_exact(l) {
        let mut somme = 0.0;
        parts.extend(ligne.iter().map(|c| {
            somme += c;
            (f32::abs(somme).min(1.0) * 255.0 + 0.5) as u8
        }));
    }
    parts
}

/// Suit un contour : entre deux points de contrôle, le milieu est sur la courbe.
fn tracer(contour: &[(Point, bool)], place: &impl Fn(Point) -> Point, aire: &mut Aire) {
    let n = contour.len();
    if n < 2 {
        return;
    }
    let milieu = |a: Point, b: Point| ((a.0 + b.0) / 2.0, (a.1 + b.1) / 2.0);
    let premier = contour.iter().position(|(_, sur)| *sur);
    let debut = match premier {
        Some(i) => contour[i].0,
        None => milieu(contour[0].0, contour[n - 1].0),
    };
    let decale = premier.map_or(0, |i| i + 1);
    let mut ici = debut;
    let mut controle: Option<Point> = None;
    let nombre = if premier.is_some() { n - 1 } else { n };
    for k in 0..nombre {
        let (p, sur) = contour[(decale + k) % n];
        match (controle, sur) {
            (None, true) => {
                aire.segment(place(ici), place(p));
                ici = p;
            }
            (None, false) => controle = Some(p),
            (Some(c), true) => {
                aire.courbe(place(ici), place(c), place(p));
                ici = p;
                controle = None;
            }
            (Some(c), false) => {
                let m = milieu(c, p);
                aire.courbe(place(ici), place(c), place(m));
                ici = m;
                controle = Some(p);
            }
        }
    }
    match controle {
        Some(c) => aire.courbe(place(ici), place(c), place(debut)),
        None => aire.segment(place(ici), place(debut)),
    }
}

#[cfg(test)]
mod tests {
    use super::mots;

    #[test]
    fn un_signe_reste_avec_son_mot() {
        assert_eq!(mots("dans « Nom » ici"), ["dans ", "« Nom » ", "ici"]);
        assert_eq!(mots("Prêt ? Oui !"), ["Prêt ? ", "Oui !"]);
        assert_eq!(mots("a  b "), ["a ", " ", "b "]);
        assert!(mots("").is_empty());
    }
}
