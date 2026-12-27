//! Icônes dessinées pour Feron, sur une grille de 16 points.
//!
//! Une suite de lettres décrit chaque trait : `M` pose le crayon, `L` trace une
//! ligne, `C` une courbe, `Z` referme, `O` un cercle, `R` un rectangle arrondi.
//! `f` remplit les formes qui suivent ; `b` et `o` leur donnent le bleu et la
//! flamme de Feron, quel que soit le thème.

use crate::moteur::Moteur;
use crate::toile::Couleur;

const BLEU: Couleur = Couleur::rvb(0x2f8fd0);
const FLAMME: Couleur = Couleur::rvb(0xff7f33);

pub const ICONES: &[(&str, &str)] = &[
    ("feron", "f b M1.73 14.93 L1.73 7.47 C1.73 3.73 4.67 1.07 8.4 1.07 L14.27 1.07 C13.73 3.2 11.87 4.53 9.47 4.53 L8.67 4.53 C6.53 4.53 5.2 5.87 5.2 8 L5.2 11.47 C5.2 13.33 3.87 14.67 1.73 14.93 Z o M6.27 11.47 L6.27 9.6 C6.27 7.47 7.6 6.13 9.73 6.13 L12.67 6.13 C12.13 8 10.8 9.07 8.93 9.33 C7.6 9.6 6.8 10.13 6.27 11.47 Z"),
    ("fichiers", "R 5.4 1.8 8.2 9.6 1.6 M10.4 14.2 L4 14.2 C3 14.2 2.4 13.6 2.4 12.6 L2.4 5"),
    ("recherche", "O 7 7 4.4 M10.2 10.2 L14 14"),
    ("plan", "M2.5 3.2 L10.5 3.2 M5.8 8 L13.5 8 M5.8 12.8 L11.5 12.8 M2.5 6 L2.5 8 L3.6 8 M2.5 8 L2.5 12.8 L3.6 12.8"),
    ("débogueur", "O 8 9.2 3.7 M8 5.6 L8 12.8 M4.6 7.6 L2 6 M4.3 9.6 L1.6 9.6 M4.9 11.4 L2.6 13.2 M11.4 7.6 L14 6 M11.7 9.6 L14.4 9.6 M11.1 11.4 L13.4 13.2 M6.2 5.8 L5.2 3.2 M9.8 5.8 L10.8 3.2"),
    ("extensions", "R 2.2 8.6 5.2 5.2 1 R 8.6 8.6 5.2 5.2 1 R 2.2 2.2 5.2 5.2 1 M11.3 1.2 L14.6 4.5 L11.3 7.8 L8 4.5 Z"),
    ("essais", "M4.8 2 L11.2 2 M6 2 L6 6.4 L2.8 12.2 C2.2 13.3 2.8 14 3.8 14 L12.2 14 C13.2 14 13.8 13.3 13.2 12.2 L10 6.4 L10 2 M4.6 9.8 L11.4 9.8"),
    ("dessin", "M2.8 13.2 L3.6 9.8 L10.6 2.8 L13.2 5.4 L6.2 12.4 Z M8.9 4.5 L11.5 7.1"),
    ("éléments", "R 2.2 2.2 5.2 5.2 1 O 11.2 4.8 2.7 M4.8 8.8 L7.6 13.8 L2 13.8 Z R 8.6 8.6 5.2 5.2 1"),
    ("annuler", "M5.6 3 L2.6 6 L5.6 9 M2.8 6 L9.6 6 C12 6 13.6 7.6 13.6 9.8 C13.6 12 12 13.4 9.8 13.4 L6.4 13.4"),
    ("rétablir", "M10.4 3 L13.4 6 L10.4 9 M13.2 6 L6.4 6 C4 6 2.4 7.6 2.4 9.8 C2.4 12 4 13.4 6.2 13.4 L9.6 13.4"),
    ("exécuter", "f M4.4 2.4 L13.2 8 L4.4 13.6 Z"),
    ("continuer", "M3 3 L3 13 f M6 2.8 L13.8 8 L6 13.2 Z"),
    ("arrêter", "f R 3.4 3.4 9.2 9.2 1.6"),
    ("pause", "M5.4 3.4 L5.4 12.6 M10.6 3.4 L10.6 12.6"),
    ("pas", "M2.4 8.4 C3.4 3.4 10.4 2.6 12.8 7 M13 3.4 L12.9 7.1 L9.3 6.9 f O 8 12.2 1.6"),
    ("entrer", "M8 1.8 L8 9 M4.9 6 L8 9.1 L11.1 6 f O 8 13 1.6"),
    ("sortir", "M8 9.2 L8 2 M4.9 5.1 L8 2 L11.1 5.1 f O 8 13 1.6"),
    ("fermer", "M4.2 4.2 L11.8 11.8 M11.8 4.2 L4.2 11.8"),
    ("point", "f O 8 8 3.6"),
    ("fichier_neuf", "M7.4 14 L4.6 14 C3.7 14 3.2 13.5 3.2 12.6 L3.2 3.4 C3.2 2.5 3.7 2 4.6 2 L9 2 L12.6 5.6 L12.6 7.4 M9 2 L9 5.6 L12.6 5.6 M11.6 9.4 L11.6 14.4 M9.1 11.9 L14.1 11.9"),
    ("dossier_neuf", "M7.6 13 L3.2 13 C2.4 13 1.9 12.5 1.9 11.7 L1.9 4.1 C1.9 3.4 2.4 2.9 3.1 2.9 L6 2.9 L7.5 4.6 L12.8 4.6 C13.6 4.6 14.1 5.1 14.1 5.9 L14.1 7.4 M11.6 9.2 L11.6 14.2 M9.1 11.7 L14.1 11.7"),
    ("réduire", "M4 8.5 L12 8.5"),
    ("agrandir", "R 4 4 8 8 0.8"),
    ("dossier", "M3.2 13 C2.4 13 1.9 12.5 1.9 11.7 L1.9 4.1 C1.9 3.4 2.4 2.9 3.1 2.9 L6 2.9 L7.5 4.6 L12.8 4.6 C13.6 4.6 14.1 5.1 14.1 5.9 L14.1 11.7 C14.1 12.5 13.6 13 12.8 13 Z"),
    ("données", "M6 2.4 C4.6 2.4 4.2 3 4.2 4.2 L4.2 6 C4.2 7.2 3.6 8 2.4 8 C3.6 8 4.2 8.8 4.2 10 L4.2 11.8 C4.2 13 4.6 13.6 6 13.6 M10 2.4 C11.4 2.4 11.8 3 11.8 4.2 L11.8 6 C11.8 7.2 12.4 8 13.6 8 C12.4 8 11.8 8.8 11.8 10 L11.8 11.8 C11.8 13 11.4 13.6 10 13.6"),
    ("tableau", "R 2 2.8 12 10.4 1.4 M2 6.4 L14 6.4 M2 9.8 L14 9.8 M6.4 2.8 L6.4 13.2"),
    ("image", "R 2 2.8 12 10.4 1.4 O 5.6 6.2 1.1 M2.4 12 L6.6 8.6 L8.8 10.4 L11 8 L13.8 10.6"),
    ("document", "M4.6 14 C3.7 14 3.2 13.5 3.2 12.6 L3.2 3.4 C3.2 2.5 3.7 2 4.6 2 L9 2 L12.8 5.8 L12.8 12.6 C12.8 13.5 12.3 14 11.4 14 Z M9 2 L9 5.8 L12.8 5.8"),
    ("conversation", "M4 2.9 L12 2.9 C13.3 2.9 14.1 3.7 14.1 5 L14.1 9 C14.1 10.3 13.3 11.1 12 11.1 L8 11.1 L4.7 13.9 L4.7 11.1 L4 11.1 C2.7 11.1 1.9 10.3 1.9 9 L1.9 5 C1.9 3.7 2.7 2.9 4 2.9 Z M5.2 6 L10.8 6 M5.2 8.3 L8.8 8.3"),
    ("souffler", "f M8 1.8 C8.5 5.6 10.4 7.5 14.2 8 C10.4 8.5 8.5 10.4 8 14.2 C7.5 10.4 5.6 8.5 1.8 8 C5.6 7.5 7.5 5.6 8 1.8 Z"),
    ("envoyer", "M8 13.4 L8 2.8 M3.8 7 L8 2.8 L12.2 7"),
    ("plus", "M8 3 L8 13 M3 8 L13 8"),
    ("plié", "M6.2 3.8 L10.4 8 L6.2 12.2"),
    ("déplié", "M3.8 6.2 L8 10.4 L12.2 6.2"),
    ("corbeille", "M2.8 4.4 L13.2 4.4 M6 4.4 L6 2.6 L10 2.6 L10 4.4 M4.1 4.4 L4.7 13.6 L11.3 13.6 L11.9 4.4 M6.7 7 L6.9 11 M9.3 7 L9.1 11"),
    ("renommer", "M2.6 11.4 L2.6 4.6 L7 4.6 M7 11.4 L2.6 11.4 M9.8 2.4 L9.8 13.6 M8 2.4 L11.6 2.4 M8 13.6 L11.6 13.6 M12.4 4.6 L13.8 4.6 L13.8 11.4 L12.4 11.4"),
    ("panneau_gauche", "R 1.9 2.9 12.2 10.2 1.8 M6.2 2.9 L6.2 13.1"),
    ("panneau_bas", "R 1.9 2.9 12.2 10.2 1.8 M1.9 9.2 L14.1 9.2"),
    ("branche", "O 4.5 3.6 1.7 O 4.5 12.4 1.7 O 11.5 5.2 1.7 M4.5 5.3 L4.5 10.7 M11.5 6.9 C11.5 9.4 7.5 8.6 5.4 10.9"),
    ("erreur", "O 8 8 5.8 M6 6 L10 10 M10 6 L6 10"),
    ("valide", "M3 8.4 L6.5 12 L13 4.4"),
    ("thème", "O 8 8 5.8 f M8 2.2 C15.4 2.2 15.4 13.8 8 13.8 Z"),
    ("commandes", "M3 4.2 L6.8 8 L3 11.8 M8.4 12 L13.4 12"),
    ("clavier", "R 1.5 4 13 8.2 1.6 M4 6.8 L4.4 6.8 M6.6 6.8 L7 6.8 M9.2 6.8 L9.6 6.8 M11.8 6.8 L12.2 6.8 M5 9.6 L11 9.6"),
    ("code", "M5.4 4 L1.8 8 L5.4 12 M10.6 4 L14.2 8 L10.6 12"),
    ("libre", "M8 1.8 L8 14.2 M1.8 8 L14.2 8 M6.2 3.6 L8 1.8 L9.8 3.6 M6.2 12.4 L8 14.2 L9.8 12.4 M3.6 6.2 L1.8 8 L3.6 9.8 M12.4 6.2 L14.2 8 L12.4 9.8"),
    ("deux", "R 1.9 2.9 12.2 10.2 1.8 M8 2.9 L8 13.1"),
    ("monter", "M8 13.2 L8 3 M4 7 L8 3 L12 7"),
    ("descendre", "M8 2.8 L8 13 M4 9 L8 13 L12 9"),
    ("copier", "R 5.4 5.4 8.4 8.4 1.6 M10.6 2.4 L4 2.4 C3 2.4 2.4 3 2.4 4 L2.4 10.6"),
    ("remplacer", "M2.6 5 L12.6 5 M10 2.4 L12.6 5 L10 7.6 M13.4 11 L3.4 11 M6 8.4 L3.4 11 L6 13.6"),
    ("projet", "M8 1.8 L13.6 4.9 L13.6 11.1 L8 14.2 L2.4 11.1 L2.4 4.9 Z M2.4 4.9 L8 8 L13.6 4.9 M8 8 L8 14.2"),
    ("fonction", "M11 2.9 C8.8 2.3 8 3.6 7.7 5.4 L6.6 11 C6.2 12.9 5.2 13.6 3.8 13.1 M4.8 6.8 L10.2 6.8"),
    ("classe", "R 5.4 1.8 5.2 4 1 R 1.6 10.2 5.2 4 1 R 9.2 10.2 5.2 4 1 M8 5.8 L8 8 M4.2 10.2 L4.2 8 L11.8 8 L11.8 10.2"),
    ("Colonne", "R 2.8 2 10.4 3 1 R 2.8 6.5 10.4 3 1 R 2.8 11 10.4 3 1"),
    ("Ligne", "R 2 2.8 3 10.4 1 R 6.5 2.8 3 10.4 1 R 11 2.8 3 10.4 1"),
    ("Grille", "R 2.2 2.2 4.8 4.8 1 R 9 2.2 4.8 4.8 1 R 2.2 9 4.8 4.8 1 R 9 9 4.8 4.8 1"),
    ("Carte", "R 1.8 2.8 12.4 10.4 2.2 M4.6 6.4 L9 6.4 M4.6 9.6 L11.4 9.6"),
    ("Défilant", "R 2.8 1.8 10.4 12.4 1.8 M10.4 4.6 L10.4 8"),
    ("Titre", "M3 5 L3 3 L13 3 L13 5 M8 3 L8 13.2 M6 13.2 L10 13.2"),
    ("Texte", "M2.6 4 L13.4 4 M2.6 8 L13.4 8 M2.6 12 L8.6 12"),
    ("Bouton", "R 1.4 4.6 13.2 6.8 3.4 M5.4 8 L10.6 8"),
    ("Champ", "R 1.6 4.2 12.8 7.6 1.6 M4.6 6.4 L4.6 9.6"),
    ("Case", "R 2.4 2.4 11.2 11.2 2.4 M5.2 8.2 L7.2 10.2 L11 5.8"),
    ("Curseur", "M1.8 8 L4.8 8 M9.4 8 L14.2 8 O 7.1 8 2.3"),
    ("Progression", "R 1.6 5.6 12.8 4.8 2.4 f R 1.6 5.6 7.4 4.8 2.4"),
    ("Séparateur", "M1.8 8 L14.2 8"),
    ("Ressort", "M2 8 L14 8 M4.6 5.4 L2 8 L4.6 10.6 M11.4 5.4 L14 8 L11.4 10.6"),
];

type Point = (f32, f32);

#[derive(Debug, Clone)]
struct Forme {
    points: Vec<Point>,
    pleine: bool,
    teinte: Option<Couleur>,
}

fn courbe(points: &mut Vec<Point>, b: Point, c: Point, d: Point) {
    let a = points.last().copied().unwrap_or(b);
    for k in 1..=10 {
        let t = k as f32 / 10.0;
        let u = 1.0 - t;
        let m = |a: f32, b: f32, c: f32, d: f32| {
            u * u * u * a + 3.0 * u * u * t * b + 3.0 * u * t * t * c + t * t * t * d
        };
        points.push((m(a.0, b.0, c.0, d.0), m(a.1, b.1, c.1, d.1)));
    }
}

/// Un cercle, ou un rectangle dont chaque coin est un quart de cercle.
fn arrondi(x: f32, y: f32, l: f32, h: f32, r: f32) -> Vec<Point> {
    let coins = [
        (x + l - r, y + r, -90.0),
        (x + l - r, y + h - r, 0.0),
        (x + r, y + h - r, 90.0),
        (x + r, y + r, 180.0),
    ];
    let mut points = Vec::new();
    for (cx, cy, depart) in coins {
        for k in 0..=6 {
            let a = (depart + k as f32 * 15.0_f32).to_radians();
            points.push((cx + r * a.cos(), cy + r * a.sin()));
        }
    }
    points.push(points[0]);
    points
}

fn lire(trace: &str) -> Vec<Forme> {
    let mut formes: Vec<Forme> = Vec::new();
    let (mut pleine, mut teinte) = (false, None);
    let mut mots = trace.split_whitespace().peekable();
    let debut = |formes: &mut Vec<Forme>, points, pleine, teinte| {
        formes.push(Forme {
            points,
            pleine,
            teinte,
        });
    };
    while let Some(mot) = mots.next() {
        let (lettre, reste) = mot.split_at(1);
        let mut nombres = Vec::new();
        nombres.extend(reste.parse::<f32>().ok());
        while let Some(n) = mots.peek().and_then(|m| m.parse::<f32>().ok()) {
            nombres.push(n);
            mots.next();
        }
        match (lettre, nombres.as_slice()) {
            ("f", _) => pleine = true,
            ("b", _) => teinte = Some(BLEU),
            ("o", _) => teinte = Some(FLAMME),
            ("M", [x, y]) => debut(&mut formes, vec![(*x, *y)], pleine, teinte),
            ("O", [x, y, r]) => {
                let cercle = arrondi(x - r, y - r, 2.0 * r, 2.0 * r, *r);
                debut(&mut formes, cercle, pleine, teinte);
            }
            ("R", [x, y, l, h, r]) => {
                debut(&mut formes, arrondi(*x, *y, *l, *h, *r), pleine, teinte);
            }
            (_, n) => {
                let Some(f) = formes.last_mut() else { continue };
                match (lettre, n) {
                    ("L", [x, y]) => f.points.push((*x, *y)),
                    ("C", [a, b, c, d, x, y]) => {
                        courbe(&mut f.points, (*a, *b), (*c, *d), (*x, *y));
                    }
                    ("Z", _) => f.points.push(f.points[0]),
                    _ => debug_assert!(false, "trait inconnu : {mot}"),
                }
            }
        }
    }
    formes
}

/// Côté d'une icône posée à côté d'un texte de cette taille.
pub(crate) fn cote(taille: f32) -> f32 {
    (taille * 1.24).round()
}

/// Images déjà tracées : une par forme, avec sa couleur propre.
pub(crate) type Images = Vec<(Vec<u8>, Option<Couleur>)>;

/// Part couverte de chaque pixel par un trait à bouts ronds. Les morceaux d'une
/// courbe se recouvrent : seule la plus forte part compte.
fn tracer(points: &[Point], epaisseur: f32, l: usize) -> Vec<u8> {
    let mut parts = vec![0u8; l * l];
    for paire in points.windows(2) {
        let ((ax, ay), (bx, by)) = (paire[0], paire[1]);
        let (dx, dy) = (bx - ax, by - ay);
        let carre = (dx * dx + dy * dy).max(1e-6);
        for (k, part) in parts.iter_mut().enumerate() {
            let (px, py) = ((k % l) as f32 + 0.5 - ax, (k / l) as f32 + 0.5 - ay);
            let t = ((px * dx + py * dy) / carre).clamp(0.0, 1.0);
            let d = (px - t * dx).hypot(py - t * dy) - epaisseur / 2.0;
            *part = (*part).max(((0.5 - d).clamp(0.0, 1.0) * 255.0) as u8);
        }
    }
    parts
}

impl Moteur {
    pub(crate) fn icone(&mut self, nom: &str, x: f32, y: f32, cote: f32, encre: Couleur) {
        let Some(rang) = ICONES.iter().position(|(n, _)| *n == nom) else {
            return;
        };
        let e = self.toile.echelle;
        let pixels = (cote * e).round().max(1.0);
        let l = pixels as usize + 2;
        let images = self.icones.entry((rang, l)).or_insert_with(|| {
            let e = pixels / 16.0;
            let formes = lire(ICONES[rang].1).into_iter().map(|f| {
                let place = |(x, y): &Point| (x * e + 1.0, y * e + 1.0);
                let points: Vec<Point> = f.points.iter().map(place).collect();
                let parts = match f.pleine {
                    true => crate::police::couvrir(&points, l, l),
                    false => tracer(&points, (1.25 * e).max(1.15), l),
                };
                (parts, f.teinte)
            });
            formes.collect()
        });
        let (x, y) = ((x * e).round() as i32 - 1, (y * e).round() as i32 - 1);
        for (parts, teinte) in images.iter() {
            let c = match teinte {
                Some(t) => t.opacite(encre.3 as f32 / 255.0),
                None => encre,
            };
            self.toile.masque(x, y, l, parts, c);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn chaque_icone_tient_dans_sa_grille() {
        for (nom, trace) in ICONES {
            let formes = lire(trace);
            assert!(!formes.is_empty(), "{nom}");
            for (x, y) in formes.iter().flat_map(|f| &f.points) {
                assert!(
                    (0.5..=15.5).contains(x) && (0.5..=15.5).contains(y),
                    "{nom} : {x}, {y}"
                );
            }
        }
    }
}
