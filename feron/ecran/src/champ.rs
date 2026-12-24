//! Un champ qui va à la ligne : sa hauteur suit ce qu'on y écrit. Entrée le
//! valide ; Maj+Entrée ajoute une ligne.

use crate::arbre::Noeud;
use crate::disposition::corps;
use crate::moteur::{Element, Etat, Moteur};
use crate::police::{se_coupe, Polices};
use crate::toile::Rect;

/// Au-delà, le texte défile dans le champ.
const LIGNES_MAX: usize = 8;
/// Entre le bord du champ et son texte.
const MARGE: (f32, f32) = (10.0, 8.0);

/// Début et fin de chaque ligne montrée, en lettres. Une ligne coupée faute de
/// place finit où commence la suivante.
fn couper(p: &Polices, lettres: &[char], taille: f32, place: f32) -> Lignes {
    let mut lignes = Vec::new();
    let (mut debut, mut prise, mut coupure) = (0, 0.0, None);
    for (i, c) in lettres.iter().enumerate() {
        if *c == '\n' {
            lignes.push((debut, i));
            (debut, prise, coupure) = (i + 1, 0.0, None);
            continue;
        }
        let a = p.avance(*c, taille, false);
        // Une espace peut dépasser : elle ne se voit pas.
        if prise + a > place && *c != ' ' && i > debut {
            let ici = coupure.take().unwrap_or(i);
            lignes.push((debut, ici));
            debut = ici;
            let reste = lettres[ici..i].iter();
            prise = reste.map(|c| p.avance(*c, taille, false)).sum();
        }
        prise += a;
        let avant = i.checked_sub(1).map(|i| lettres[i]);
        if *c == ' ' && se_coupe(avant, lettres.get(i + 1).copied()) {
            coupure = Some(i + 1);
        }
    }
    lignes.push((debut, lettres.len()));
    lignes
}

/// Rang de la ligne où se trouve une lettre.
fn rang(lignes: &[(usize, usize)], lettre: usize) -> usize {
    lignes.iter().rposition(|l| l.0 <= lettre).unwrap_or(0)
}

type Lignes = Vec<(usize, usize)>;

fn lettres_et_lignes(p: &Polices, s: Option<&Etat>, n: &Noeud, large: f32) -> (Vec<char>, Lignes) {
    let lettres: Vec<char> = s.map_or("", |s| &s.texte).chars().collect();
    let place = (large - 2.0 * MARGE.0).max(1.0);
    let lignes = couper(p, &lettres, corps(&n.style), place);
    (lettres, lignes)
}

fn haut_de_ligne(p: &Polices, n: &Noeud) -> f32 {
    p.ligne(corps(&n.style), false).1.ceil()
}

/// Hauteur d'un tel champ, pour la largeur qu'on lui donne.
pub(crate) fn hauteur(p: &Polices, s: Option<&Etat>, n: &Noeud, large: f32) -> f32 {
    let lignes = lettres_et_lignes(p, s, n, large).1.len();
    lignes.min(LIGNES_MAX) as f32 * haut_de_ligne(p, n) + 2.0 * MARGE.1
}

impl Moteur {
    fn lettres_et_lignes(&self, e: &Element, large: f32) -> (Vec<char>, Lignes) {
        lettres_et_lignes(&self.polices, self.etats.get(&e.id), &e.noeud, large)
    }

    fn haut_de_ligne(&self, e: &Element) -> f32 {
        haut_de_ligne(&self.polices, &e.noeud)
    }

    /// Fait défiler le champ pour garder le curseur visible.
    pub(crate) fn suivre_la_ligne(&mut self, i: usize) {
        let e = &self.elements[i];
        let (_, lignes) = self.lettres_et_lignes(e, e.rect.l);
        let (id, h) = (e.id, self.haut_de_ligne(e));
        let visible = (e.rect.h - 2.0 * MARGE.1).max(h);
        let s = self.etats.entry(id).or_default();
        let y = rang(&lignes, s.curseur) as f32 * h;
        s.glisse = s
            .glisse
            .clamp((y + h - visible).max(0.0), y)
            .min((lignes.len() as f32 * h - visible).max(0.0));
    }

    /// La lettre la plus proche d'un point de la fenêtre.
    pub(crate) fn lettre_du_champ(&self, i: usize, x: f32, y: f32) -> usize {
        let e = &self.elements[i];
        let (lettres, lignes) = self.lettres_et_lignes(e, e.rect.l);
        let glisse = self.etats.get(&e.id).map_or(0.0, |s| s.glisse);
        let n = ((y - e.montre.y - MARGE.1 + glisse) / self.haut_de_ligne(e)).max(0.0) as usize;
        let ligne = lignes[n.min(lignes.len() - 1)];
        self.lettre_dans(e, &lettres, ligne, x - e.montre.x - MARGE.0)
    }

    fn lettre_dans(&self, e: &Element, lettres: &[char], l: (usize, usize), x: f32) -> usize {
        let taille = corps(&e.noeud.style);
        let mut reste = x;
        for (k, c) in lettres[l.0..l.1].iter().enumerate() {
            let a = self.polices.avance(*c, taille, false);
            if reste < a / 2.0 {
                return l.0 + k;
            }
            reste -= a;
        }
        Self::fin_de_ligne(lettres, l)
    }

    /// La dernière place d'une ligne : après une coupure faute de place, la
    /// lettre suivante est déjà sur l'autre ligne.
    fn fin_de_ligne(lettres: &[char], l: (usize, usize)) -> usize {
        match lettres.get(l.1) {
            Some(c) if *c != '\n' && l.1 > l.0 => l.1 - 1,
            _ => l.1,
        }
    }

    /// Où va le curseur, une ligne plus haut (-1) ou plus bas (1).
    pub(crate) fn lettre_voisine(&self, i: usize, sens: isize) -> usize {
        let e = &self.elements[i];
        let (lettres, lignes) = self.lettres_et_lignes(e, e.rect.l);
        let curseur = self.etats.get(&e.id).map_or(0, |s| s.curseur);
        let n = rang(&lignes, curseur);
        let Some(vers) = n.checked_add_signed(sens).and_then(|k| lignes.get(k)) else {
            return if sens < 0 { 0 } else { lettres.len() };
        };
        let x = self.large_de(e, &lettres[lignes[n].0..curseur]);
        self.lettre_dans(e, &lettres, *vers, x)
    }

    /// Le début ou la fin de la ligne du curseur.
    pub(crate) fn bout_de_ligne(&self, i: usize, fin: bool) -> usize {
        let e = &self.elements[i];
        let (lettres, lignes) = self.lettres_et_lignes(e, e.rect.l);
        let l = lignes[rang(&lignes, self.etats.get(&e.id).map_or(0, |s| s.curseur))];
        match fin {
            true => Self::fin_de_ligne(&lettres, l),
            false => l.0,
        }
    }

    fn large_de(&self, e: &Element, lettres: &[char]) -> f32 {
        let taille = corps(&e.noeud.style);
        let avances = lettres
            .iter()
            .map(|c| self.polices.avance(*c, taille, false));
        avances.sum()
    }

    /// Peint le texte, le choix et le curseur d'un tel champ.
    pub(crate) fn peindre_le_champ(&mut self, i: usize, r: Rect, o: f32, etat: &Etat, actif: bool) {
        let t = self.theme.clone();
        let e = &self.elements[i];
        let (taille, h) = (corps(&e.noeud.style), self.haut_de_ligne(e));
        let (x, haut) = (r.x + MARGE.0, r.y + MARGE.1 - etat.glisse);
        let (lettres, lignes) = self.lettres_et_lignes(e, e.rect.l);
        if lettres.is_empty() {
            let place = r.l - 2.0 * MARGE.0;
            let indication = &e.noeud.indication;
            let mot = self.polices.abreger(indication, taille, false, place);
            let c = t.discret.opacite(o);
            self.polices
                .ecrire(&mut self.toile, &mot, x, haut, taille, false, c);
        }
        let (a, b) = (etat.curseur.min(etat.ancre), etat.curseur.max(etat.ancre));
        for (n, l) in lignes.iter().enumerate() {
            let e = &self.elements[i];
            let y = haut + n as f32 * h;
            if y + h < r.y || y > r.y + r.h {
                continue;
            }
            if actif && a < b && a <= l.1 && b > l.0 {
                let de = self.large_de(e, &lettres[l.0..a.clamp(l.0, l.1)]);
                let mut vers = self.large_de(e, &lettres[l.0..b.clamp(l.0, l.1)]);
                // Une fin de ligne choisie se voit, même sur une ligne vide.
                if b > l.1 && lettres.get(l.1) == Some(&'\n') {
                    vers += 5.0;
                }
                let zone = Rect::new(x + de, y, vers - de, h);
                self.toile.rectangle(zone, 2.0, t.accent.opacite(o * 0.3));
            }
            let mot: String = lettres[l.0..l.1].iter().collect();
            let c = t.texte.opacite(o);
            self.polices
                .ecrire(&mut self.toile, &mot, x, y, taille, false, c);
        }
        if actif {
            let n = rang(&lignes, etat.curseur);
            let fin = etat.curseur.clamp(lignes[n].0, lettres.len());
            let ici = self.large_de(&self.elements[i], &lettres[lignes[n].0..fin]);
            let trait_ = Rect::new((x + ici).round(), haut + n as f32 * h + 1.0, 1.5, h - 2.0);
            self.toile.rectangle(trait_, 0.0, t.texte.opacite(o));
        }
    }
}

#[cfg(test)]
mod essais {
    use super::*;

    #[test]
    fn les_lignes_gardent_chaque_lettre() {
        let p = Polices::du_systeme().unwrap();
        let place = p.largeur("un deux trois", 14.0, false) + 1.0;
        let coupe = |t: &str| {
            let l: Vec<char> = t.chars().collect();
            let rendues = couper(&p, &l, 14.0, place);
            let texte = |r: &(usize, usize)| l[r.0..r.1].iter().collect::<String>();
            rendues.iter().map(texte).collect::<Vec<_>>()
        };
        assert_eq!(coupe(""), [""]);
        assert_eq!(coupe("un deux trois quatre"), ["un deux trois ", "quatre"]);
        assert_eq!(coupe("un\n\ndeux\n"), ["un", "", "deux", ""]);
        let long = "m".repeat(60);
        assert!(coupe(&long).len() > 2 && coupe(&long).concat() == long);
    }
}
