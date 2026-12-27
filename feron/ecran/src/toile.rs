//! Surface de pixels et tracé logiciel, avec bords lissés.

use crate::image::Image;

/// Rouge, vert, bleu, opacité.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct Couleur(pub u8, pub u8, pub u8, pub u8);

impl Couleur {
    pub const fn rvb(c: u32) -> Self {
        Self((c >> 16) as u8, (c >> 8) as u8, c as u8, 255)
    }

    /// `#rrggbb` ou `#rrggbbaa`.
    pub fn lire(texte: &str) -> Option<Self> {
        let chiffres = texte.strip_prefix('#')?;
        let n = u32::from_str_radix(chiffres, 16).ok()?;
        match chiffres.len() {
            6 => Some(Self::rvb(n)),
            8 => Some(Self(
                (n >> 24) as u8,
                (n >> 16) as u8,
                (n >> 8) as u8,
                n as u8,
            )),
            _ => None,
        }
    }

    pub fn opacite(self, o: f32) -> Self {
        Self(
            self.0,
            self.1,
            self.2,
            (self.3 as f32 * o.clamp(0.0, 1.0)).round() as u8,
        )
    }

    pub fn meler(self, autre: Self, part: f32) -> Self {
        let m = |a: u8, b: u8| (a as f32 + (b as f32 - a as f32) * part).round() as u8;
        Self(
            m(self.0, autre.0),
            m(self.1, autre.1),
            m(self.2, autre.2),
            m(self.3, autre.3),
        )
    }

    /// Luminance relative, selon les règles d'accessibilité du Web.
    pub fn luminance(self) -> f32 {
        let l = |c: u8| {
            let c = c as f32 / 255.0;
            match c <= 0.04045 {
                true => c / 12.92,
                false => ((c + 0.055) / 1.055).powf(2.4),
            }
        };
        0.2126 * l(self.0) + 0.7152 * l(self.1) + 0.0722 * l(self.2)
    }

    /// Rapport de contraste, de 1 à 21.
    pub fn contraste(self, autre: Self) -> f32 {
        let (a, b) = (self.luminance(), autre.luminance());
        (a.max(b) + 0.05) / (a.min(b) + 0.05)
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub struct Rect {
    pub x: f32,
    pub y: f32,
    pub l: f32,
    pub h: f32,
}

impl Rect {
    pub const fn new(x: f32, y: f32, l: f32, h: f32) -> Self {
        Self { x, y, l, h }
    }

    pub fn contient(&self, x: f32, y: f32) -> bool {
        x >= self.x && y >= self.y && x < self.x + self.l && y < self.y + self.h
    }

    pub fn commun(&self, r: &Self) -> Self {
        let (x, y) = (self.x.max(r.x), self.y.max(r.y));
        let l = (self.x + self.l).min(r.x + r.l) - x;
        let h = (self.y + self.h).min(r.y + r.h) - y;
        Self::new(x, y, l.max(0.0), h.max(0.0))
    }

    pub fn vide(&self) -> bool {
        self.l <= 0.0 || self.h <= 0.0
    }

    pub fn agrandi(&self, d: f32) -> Self {
        Self::new(self.x - d, self.y - d, self.l + 2.0 * d, self.h + 2.0 * d)
    }

    pub fn deplace(&self, dx: f32, dy: f32) -> Self {
        Self::new(self.x + dx, self.y + dy, self.l, self.h)
    }

    pub fn union(&self, r: &Self) -> Self {
        if self.vide() {
            return *r;
        }
        if r.vide() {
            return *self;
        }
        let (x, y) = (self.x.min(r.x), self.y.min(r.y));
        let (a, b) = (
            (self.x + self.l).max(r.x + r.l),
            (self.y + self.h).max(r.y + r.h),
        );
        Self::new(x, y, a - x, b - y)
    }

    fn fois(&self, e: f32) -> Self {
        Self::new(self.x * e, self.y * e, self.l * e, self.h * e)
    }
}

/// Pixels d'une fenêtre, `0x00RRVVBB`, ligne par ligne depuis le haut.
///
/// Les mesures sont en points ; `echelle` les convertit en pixels.
pub struct Toile {
    pub largeur: usize,
    pub hauteur: usize,
    pub echelle: f32,
    pub pixels: Vec<u32>,
    /// Limites du tracé, en pixels.
    coupe: [i32; 4],
    /// Pixels écrits depuis la dernière remise à zéro.
    pub ecrits: usize,
}

impl Toile {
    pub fn nouvelle(largeur: usize, hauteur: usize, echelle: f32) -> Self {
        Self {
            largeur,
            hauteur,
            echelle,
            pixels: vec![0; largeur * hauteur],
            coupe: [0, 0, largeur as i32, hauteur as i32],
            ecrits: 0,
        }
    }

    pub fn couper(&mut self, r: Rect) {
        let r = r.fois(self.echelle);
        self.coupe = [
            (r.x.floor() as i32).max(0),
            (r.y.floor() as i32).max(0),
            ((r.x + r.l).ceil() as i32).min(self.largeur as i32),
            ((r.y + r.h).ceil() as i32).min(self.hauteur as i32),
        ];
    }

    #[inline]
    fn poser(&mut self, i: usize, c: Couleur, couverture: f32) {
        let a = (c.3 as f32 * couverture + 0.5) as u32;
        if a == 0 {
            return;
        }
        self.ecrits += 1;
        if a >= 255 {
            self.pixels[i] = (c.0 as u32) << 16 | (c.1 as u32) << 8 | c.2 as u32;
            return;
        }
        let p = self.pixels[i];
        let m = |fond: u32, dessus: u8| (fond * (255 - a) + dessus as u32 * a + 127) / 255;
        self.pixels[i] = m(p >> 16 & 255, c.0) << 16 | m(p >> 8 & 255, c.1) << 8 | m(p & 255, c.2);
    }

    /// Peint selon la distance de chaque pixel à une forme arrondie.
    /// `couverture` reçoit cette distance, négative à l'intérieur.
    fn forme(
        &mut self,
        r: Rect,
        rayon: f32,
        bord: f32,
        c: Couleur,
        couverture: impl Fn(f32) -> f32,
    ) {
        let r = r.fois(self.echelle);
        if r.vide() || c.3 == 0 {
            return;
        }
        let rayon = (rayon * self.echelle)
            .min(r.l / 2.0)
            .min(r.h / 2.0)
            .max(0.0);
        let (cx, cy) = (r.x + r.l / 2.0, r.y + r.h / 2.0);
        let distance = |x: f32, y: f32| {
            let qx = (x - cx).abs() - r.l / 2.0 + rayon;
            let qy = (y - cy).abs() - r.h / 2.0 + rayon;
            qx.max(0.0).hypot(qy.max(0.0)) + qx.max(qy).min(0.0) - rayon
        };
        let borne = |v: f32, a: i32, b: i32| (v as i32).clamp(a, b);
        let [x0, y0, x1, y1] = self.coupe;
        let gauche = borne((r.x - bord).floor(), x0, x1.max(x0));
        let droite = borne((r.x + r.l + bord).ceil(), gauche, x1.max(gauche));
        let haut = borne((r.y - bord).floor(), y0, y1.max(y0));
        let bas = borne((r.y + r.h + bord).ceil(), haut, y1.max(haut));
        // Entre ces deux colonnes, seule la ligne compte pour la distance.
        let marge = rayon.max(bord) + 2.0;
        let plat = (
            borne((r.x + marge).ceil(), gauche, droite),
            borne((r.x + r.l - marge).floor(), gauche, droite),
        );
        for y in haut..bas {
            let ligne = y as usize * self.largeur;
            let py = y as f32 + 0.5;
            let milieu = couverture(distance(cx, py));
            for x in gauche..droite {
                let au_milieu = x >= plat.0 && x < plat.1;
                let part = match au_milieu {
                    true => milieu,
                    false => couverture(distance(x as f32 + 0.5, py)),
                };
                if part > 0.0 {
                    self.poser(ligne + x as usize, c, part);
                }
            }
        }
    }

    pub fn rectangle(&mut self, r: Rect, rayon: f32, c: Couleur) {
        self.forme(r, rayon, 0.0, c, |d| (0.5 - d).clamp(0.0, 1.0));
    }

    pub fn contour(&mut self, r: Rect, rayon: f32, epaisseur: f32, c: Couleur) {
        let e = (epaisseur * self.echelle).max(1.0);
        self.forme(r, rayon, 0.0, c, |d| {
            (0.5 - d).clamp(0.0, 1.0) - (0.5 - d - e).clamp(0.0, 1.0)
        });
    }

    pub fn ombre(&mut self, r: Rect, rayon: f32, flou: f32, c: Couleur) {
        let f = flou * self.echelle;
        self.forme(r, rayon, f, c, |d| {
            let t = (1.0 - (d + f) / (2.0 * f)).clamp(0.0, 1.0);
            t * t * (3.0 - 2.0 * t)
        });
    }

    /// Trait à bouts ronds.
    pub fn trait_(&mut self, a: (f32, f32), b: (f32, f32), epaisseur: f32, c: Couleur) {
        let e = self.echelle;
        let (ax, ay, bx, by) = (a.0 * e, a.1 * e, b.0 * e, b.1 * e);
        let demi = (epaisseur * e / 2.0).max(0.5);
        let [x0, y0, x1, y1] = self.coupe;
        let gauche = ((ax.min(bx) - demi - 1.0).floor() as i32).max(x0);
        let droite = ((ax.max(bx) + demi + 1.0).ceil() as i32).min(x1);
        let haut = ((ay.min(by) - demi - 1.0).floor() as i32).max(y0);
        let bas = ((ay.max(by) + demi + 1.0).ceil() as i32).min(y1);
        let (dx, dy) = (bx - ax, by - ay);
        let carre = (dx * dx + dy * dy).max(1e-6);
        for y in haut..bas {
            for x in gauche..droite {
                let (px, py) = (x as f32 + 0.5 - ax, y as f32 + 0.5 - ay);
                let t = ((px * dx + py * dy) / carre).clamp(0.0, 1.0);
                let d = (px - t * dx).hypot(py - t * dy) - demi;
                let part = (0.5 - d).clamp(0.0, 1.0);
                if part > 0.0 {
                    self.poser(y as usize * self.largeur + x as usize, c, part);
                }
            }
        }
    }

    /// Pose une image de couverture, celle d'une lettre, à un endroit en pixels.
    pub fn masque(&mut self, x: i32, y: i32, l: usize, couvertures: &[u8], c: Couleur) {
        let [x0, y0, x1, y1] = self.coupe;
        for (rang, ligne) in couvertures.chunks_exact(l.max(1)).enumerate() {
            let py = y + rang as i32;
            if py < y0 || py >= y1 {
                continue;
            }
            for (colonne, part) in ligne.iter().enumerate() {
                let px = x + colonne as i32;
                if *part > 0 && px >= x0 && px < x1 {
                    self.poser(
                        py as usize * self.largeur + px as usize,
                        c,
                        *part as f32 / 255.0,
                    );
                }
            }
        }
    }

    /// Une image entière dans un carré de ce côté.
    pub fn image(&mut self, x: f32, y: f32, cote: f32, image: &Image, opacite: f32) {
        let e = self.echelle;
        let (x, y) = ((x * e).round() as i32, (y * e).round() as i32);
        let l = (cote * e).round().max(1.0) as usize;
        let [x0, y0, x1, y1] = self.coupe;
        for (rang, c) in image.carree(l).pixels.iter().enumerate() {
            let (px, py) = (x + (rang % l) as i32, y + (rang / l) as i32);
            if px >= x0 && px < x1 && py >= y0 && py < y1 {
                self.poser(py as usize * self.largeur + px as usize, *c, opacite);
            }
        }
    }

    pub fn lire(&self, x: usize, y: usize) -> Couleur {
        Couleur::rvb(self.pixels[y * self.largeur + x])
    }
}
