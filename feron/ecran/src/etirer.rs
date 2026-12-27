//! Changer la taille d'un élément à la souris : huit poignées autour de lui,
//! une taille qui s'aligne sur ses voisins, et le résultat donné au programme
//! quand la souris se relève.

use crate::arbre::{Aligner, Genre, Style, Taille, DEPOT};
use crate::depot::Marque;
use crate::moteur::{Action, Moteur, Sortie, Valeur};
use crate::toile::Rect;
use std::rc::Rc;

/// Une taille tombe sur un multiple de ce nombre de points…
const PAS: f32 = 4.0;
/// … sauf si celle d'un voisin, ou son bord, est à cette distance.
const ACCROCHE: f32 = 5.0;
const MIN: f32 = 8.0;
const HAUT_MAX: f32 = 2000.0;
/// En deçà, un clic qui tremble reste un clic.
const SEUIL: f32 = 2.0;
/// Durée d'un double-clic, en ms.
const DOUBLE: f64 = 450.0;
/// Portée d'un bord : dehors, puis dedans.
const DEHORS: f32 = 6.0;
const DEDANS: f32 = 4.0;
const POIGNEE: f32 = 8.0;

/// Le bord tenu, de gauche à droite puis de haut en bas : -1, 0 ou 1.
pub type Bord = (i8, i8);

#[derive(Debug, Clone)]
pub(crate) struct Etirement {
    pub id: u64,
    bord: Bord,
    depart: (f32, f32),
    taille: (f32, f32),
    avant: Rc<Style>,
    voulue: (Option<f32>, Option<f32>),
    /// Pour un élément posé librement : celui qui porte la place, celle qu'il
    /// avait et celle qu'il prend, depuis la gauche et le haut.
    pose: Option<Pose>,
    pub bouge: bool,
    guides: Vec<Marque>,
}

#[derive(Debug, Clone, Copy)]
struct Pose {
    id: u64,
    avant: (f32, f32),
    voulue: (f32, f32),
}

impl Moteur {
    fn se_regle(&self, i: usize) -> (bool, bool) {
        self.elements[i].noeud.redimensionnable
    }

    /// Un menu ou une fenêtre posé par-dessus cache ce point de l'élément.
    fn recouvert(&self, i: usize, x: f32, y: f32) -> bool {
        let mut ici = self.sous(x, y, |_| true);
        while let Some(j) = ici {
            let e = &self.elements[j];
            let pose = e.noeud.style.absolu.is_some() || e.noeud.genre == Genre::Dialogue;
            // Un autre élément de la page n'empêche pas de régler celui-ci.
            if pose && !self.dans(i, j) && e.noeud.deplacable.is_none() {
                return true;
            }
            ici = e.parent;
        }
        false
    }

    /// Le bord que la souris prendrait ici.
    pub fn bord_sous(&self, x: f32, y: f32) -> Option<(usize, Bord)> {
        if self.dialogue().is_some() {
            return None;
        }
        let i = (0..self.elements.len()).find(|i| self.se_regle(*i) != (false, false))?;
        let e = &self.elements[i];
        let r = e.montre;
        let visible = e.coupe_montree.agrandi(DEHORS).contient(x, y);
        if !visible || !r.agrandi(DEHORS).contient(x, y) || self.recouvert(i, x, y) {
            return None;
        }
        let cote = |v: f32, debut: f32, long: f32, dedans: f32| {
            if v >= debut + long - dedans {
                1
            } else if v <= debut + dedans {
                -1
            } else {
                0
            }
        };
        // Un petit élément garde de la place pour être déplacé.
        let fin = |long: f32| DEDANS.min(long / 6.0);
        let dx = cote(x, r.x, r.l, fin(r.l));
        let dy = cote(y, r.y, r.h, fin(r.h));
        // Près d'un coin, le coin l'emporte.
        let coin = |long: f32| if long > 40.0 { 10.0 } else { fin(long) };
        let dy = if dx != 0 && dy == 0 {
            cote(y, r.y, r.h, coin(r.h))
        } else {
            dy
        };
        let dx = if dy != 0 && dx == 0 {
            cote(x, r.x, r.l, coin(r.l))
        } else {
            dx
        };
        let (large, haut) = self.se_regle(i);
        match (if large { dx } else { 0 }, if haut { dy } else { 0 }) {
            (0, 0) => None,
            bord => Some((i, bord)),
        }
    }

    /// Le bord tenu, ou celui qui le serait : la forme du curseur en dépend.
    pub fn bord_montre(&self) -> Option<Bord> {
        match &self.etirement {
            Some(e) => Some(e.bord),
            None if self.prise.is_some_and(|p| p.tire) => None,
            None => self.bord_sous(self.souris.0, self.souris.1).map(|(_, b)| b),
        }
    }

    pub(crate) fn prendre_un_bord(&mut self, x: f32, y: f32) -> bool {
        let Some((i, bord)) = self.bord_sous(x, y) else {
            return false;
        };
        let e = &self.elements[i];
        let porteur = &self.elements[self.enveloppe(i)];
        let pose = match porteur.noeud.style.absolu {
            Some([Some(haut), _, _, Some(gauche)]) => Some(Pose {
                id: porteur.id,
                avant: (gauche, haut),
                voulue: (gauche, haut),
            }),
            _ => None,
        };
        self.etirement = Some(Etirement {
            id: e.id,
            bord,
            depart: (x, y),
            taille: (e.rect.l, e.rect.h),
            avant: e.noeud.style.clone(),
            voulue: (None, None),
            pose,
            bouge: false,
            guides: Vec::new(),
        });
        self.presse = None;
        true
    }

    /// Suit la souris. Vrai si un bord est tenu.
    pub(crate) fn suivre_le_bord(&mut self, x: f32, y: f32) -> bool {
        let Some(mut e) = self.etirement.take() else {
            return false;
        };
        let Some(i) = self.rang(e.id) else {
            return false;
        };
        let (dx, dy) = (x - e.depart.0, y - e.depart.1);
        e.bouge |= dx.hypot(dy) > SEUIL;
        if e.bouge {
            e.guides.clear();
            let (large, haut) = (f32::from(e.bord.0), f32::from(e.bord.1));
            let centre = self.centre_en_largeur(i);
            let sens = if centre { 2.0 * large } else { large };
            if e.bord.0 != 0 {
                let l = e.taille.0 + sens * dx;
                let bord = (e.bord.0 > 0 && !centre).then_some(self.elements[i].rect.x);
                // Le bord gauche d'un élément libre va où va la souris, et
                // son bord droit ne bouge pas.
                let l = match e.pose.as_mut().filter(|_| e.bord.0 < 0) {
                    Some(p) => {
                        let max = (e.taille.0 + p.avant.0).max(MIN);
                        let l = l.clamp(MIN, max).round();
                        p.voulue.0 = p.avant.0 + e.taille.0 - l;
                        l
                    }
                    None => {
                        let l = self.accrocher(i, l, true, bord, &mut e.guides);
                        let max = self.place_offerte(i).max(e.taille.0).max(MIN);
                        l.clamp(MIN, max).round()
                    }
                };
                e.voulue.0 = Some(l);
            }
            if e.bord.1 != 0 {
                let h = e.taille.1 + haut * dy;
                let h = match e.pose.as_mut().filter(|_| e.bord.1 < 0) {
                    Some(p) => {
                        let max = (e.taille.1 + p.avant.1).max(MIN);
                        let h = h.clamp(MIN, max).round();
                        p.voulue.1 = p.avant.1 + e.taille.1 - h;
                        h
                    }
                    None => {
                        let h = self.accrocher(i, h, false, None, &mut e.guides);
                        h.clamp(MIN, HAUT_MAX).round()
                    }
                };
                e.voulue.1 = Some(h);
            }
        }
        self.etirement = Some(e);
        self.imposer_la_taille();
        self.disposer();
        self.anime = true;
        true
    }

    /// Pose la taille voulue sur l'élément : la description, elle, ne la
    /// connaît pas encore.
    pub(crate) fn imposer_la_taille(&mut self) {
        let Some(e) = self.etirement.as_ref().filter(|e| e.bouge) else {
            return;
        };
        let ((l, h), id, pose) = (e.voulue, e.id, e.pose);
        let Some(i) = self.rang(id) else { return };
        if let Some(p) = pose {
            self.replacer(p.id, p.voulue);
        }
        let parent = self.elements[i].parent;
        let parent = parent.map(|p| self.elements[p].noeud.genre);
        let s = Rc::make_mut(&mut self.elements[i].noeud.style);
        if let Some(l) = l {
            s.largeur = Taille::Points(l);
            if parent == Some(Genre::Ligne) {
                s.grandir = 0.0;
            }
        }
        if let Some(h) = h {
            s.hauteur = Taille::Points(h);
            if parent == Some(Genre::Colonne) {
                s.grandir = 0.0;
            }
        }
    }

    fn replacer(&mut self, id: u64, (gauche, haut): (f32, f32)) {
        if let Some(i) = self.rang(id) {
            let s = Rc::make_mut(&mut self.elements[i].noeud.style);
            if let Some(cotes) = &mut s.absolu {
                (cotes[0], cotes[3]) = (Some(haut), Some(gauche));
            }
        }
    }

    /// Relâche le bord. Vrai s'il était tenu.
    pub(crate) fn lacher_le_bord(&mut self, sorties: &mut Vec<Sortie>) -> bool {
        let Some(e) = self.etirement.take() else {
            return false;
        };
        let points = |t: Option<f32>| t.map(Taille::Points);
        let auto = |bord: i8| (bord != 0).then_some(Taille::Auto);
        let choix = match (e.bouge, self.clic_de_bord.take()) {
            (true, _) => Some((points(e.voulue.0), points(e.voulue.1))),
            // Deux clics de suite rendent sa taille naturelle à l'élément.
            (false, Some((id, quand))) if id == e.id && self.heure - quand < DOUBLE => {
                Some((auto(e.bord.0), auto(e.bord.1)))
            }
            _ => {
                self.clic_de_bord = Some((e.id, self.heure));
                None
            }
        };
        let deplace = e.pose.filter(|p| e.bouge && p.voulue != p.avant);
        if let (Some((l, h)), Some(i)) = (choix, self.rang(e.id)) {
            sorties.push(Sortie {
                noeud: Some(i),
                action: Action::Taille(l, h),
                valeur: match deplace {
                    Some(p) => Valeur::Texte(format!("{} {}", p.voulue.0, p.voulue.1)),
                    None => Valeur::Rien,
                },
            });
        }
        self.anime = true;
        true
    }

    /// Échap rend à l'élément la taille qu'il avait. Vrai si un bord était tenu.
    pub(crate) fn renoncer_a_etirer(&mut self) -> bool {
        let Some(e) = self.etirement.take() else {
            return false;
        };
        if let Some(i) = self.rang(e.id) {
            self.elements[i].noeud.style = e.avant;
            if let Some(p) = e.pose {
                self.replacer(p.id, p.avant);
            }
            self.disposer();
        }
        self.anime = true;
        true
    }

    /// L'élément déplaçable auquel appartient celui-ci : lui-même, ou celui qui
    /// l'enveloppe.
    fn enveloppe(&self, i: usize) -> usize {
        let mut ici = Some(i);
        while let Some(j) = ici {
            if self.elements[j].noeud.deplacable.is_some() {
                return j;
            }
            ici = self.elements[j].parent;
        }
        i
    }

    /// La partie d'un élément déplaçable dont la taille se compare : pour un
    /// champ, la zone où l'on écrit et non son étiquette.
    fn corps_de(&self, j: usize) -> usize {
        let e = &self.elements[j];
        let champ = |k: &&usize| self.elements[**k].noeud.genre == Genre::Champ;
        let dedans = e.enfants.iter().find(champ).filter(|_| e.noeud.fige);
        dedans.copied().unwrap_or(j)
    }

    fn centre_en_largeur(&self, i: usize) -> bool {
        let libre = self.elements[i].noeud.style.absolu.is_some();
        !libre
            && self.elements[i].parent.is_some_and(|p| {
                let n = &self.elements[p].noeud;
                n.genre == Genre::Colonne && n.style.aligner == Some(Aligner::Centre)
            })
    }

    /// Largeur que son parent peut lui donner. Un cadre qui suit la taille de
    /// son contenu s'élargit avec lui : la place vient alors de plus haut.
    fn place_offerte(&self, i: usize) -> f32 {
        let moi = self.enveloppe(i);
        let Some(mut p) = self.elements[moi].parent else {
            return f32::MAX;
        };
        if self.elements[moi].noeud.style.absolu.is_some() {
            let r = self.elements[p].rect;
            return r.x + r.l - self.elements[moi].rect.x;
        }
        if self.elements[p].noeud.genre == Genre::Grille {
            let e = &self.elements[p];
            let s = &e.noeud.style;
            let place = e.rect.l - s.interieur[1] - s.interieur[3];
            let colonnes = crate::disposition::colonnes(s, place, e.enfants.len());
            let rang = e.enfants.iter().position(|j| *j == moi).unwrap_or(0);
            return colonnes[rang % colonnes.len()];
        }
        while let Some(plus_haut) = self.elements[p].parent {
            let s = &self.elements[p].noeud.style;
            let suit = s.largeur == Taille::Auto && s.grandir == 0.0;
            if !suit || self.elements[plus_haut].noeud.genre != Genre::Ligne {
                break;
            }
            p = plus_haut;
        }
        let e = &self.elements[p];
        let [_, droite, _, gauche] = e.noeud.style.interieur;
        match self.elements[moi].parent == Some(p) {
            true => e.rect.l - gauche - droite,
            false => e.rect.x + e.rect.l - droite - self.elements[moi].rect.x,
        }
    }

    /// Le plus grand cadre qui reçoit des éléments autour de celui-ci : la page.
    pub(crate) fn page_de(&self, i: usize) -> usize {
        let (mut page, mut ici) = (i, Some(i));
        while let Some(j) = ici {
            if self.elements[j].noeud.actions & DEPOT != 0 {
                page = j;
            }
            ici = self.elements[j].parent;
        }
        page
    }

    /// Rapproche une taille de celle d'un voisin, puis du bord d'un autre
    /// élément, et sinon du pas. `debut` est le bord gauche, s'il ne bouge pas.
    fn accrocher(
        &self,
        i: usize,
        voulue: f32,
        en_largeur: bool,
        debut: Option<f32>,
        guides: &mut Vec<Marque>,
    ) -> f32 {
        let long = |r: &Rect| if en_largeur { r.l } else { r.h };
        let proche = |v: f32| (v - voulue).abs() <= ACCROCHE;
        let moi = self.enveloppe(i);
        let page = self.page_de(moi);
        let autres: Vec<usize> = (0..self.elements.len())
            .filter(|j| self.elements[*j].noeud.deplacable.is_some())
            .filter(|j| self.dans(*j, page))
            .filter(|j| !self.dans(*j, moi) && !self.dans(moi, *j))
            .collect();
        let parent = self.elements[moi].parent;
        let voisins = autres
            .iter()
            .filter(|j| self.elements[**j].parent == parent);
        let ecart = |v: f32| (v - voulue).abs();
        let pareil = voisins
            .map(|j| self.elements[self.corps_de(*j)].rect)
            .filter(|r| proche(long(r)))
            .min_by(|a, b| ecart(long(a)).total_cmp(&ecart(long(b))));
        if let Some(r) = pareil {
            guides.push(Marque::Pareil(r));
            return long(&r);
        }
        if en_largeur && proche(self.place_offerte(i)) {
            return self.place_offerte(i);
        }
        // Ce qui suit dans une ligne se déplace avec ce bord : on ne s'y fie pas.
        let mut ligne = None;
        let mut ici = parent;
        while let Some(p) = ici.filter(|p| self.dans(*p, page)) {
            if self.elements[p].noeud.genre == Genre::Ligne {
                ligne = Some(p);
            }
            ici = self.elements[p].parent;
        }
        let bords = autres
            .iter()
            .filter(|j| ligne.is_none_or(|l| !self.dans(**j, l)))
            .flat_map(|j| {
                let r = self.elements[self.corps_de(*j)].rect;
                [r.x, r.x + r.l].map(|b| (b, r))
            });
        let vise = debut.and_then(|d| {
            bords
                .filter(|(b, _)| proche(b - d) && b - d >= MIN)
                .min_by(|a, b| ecart(a.0 - d).total_cmp(&ecart(b.0 - d)))
                .map(|(b, r)| (b, b - d, r))
        });
        if let Some((b, taille, r)) = vise {
            let ici = self.elements[i].rect;
            let (haut, bas) = (ici.y.min(r.y), (ici.y + ici.h).max(r.y + r.h));
            guides.push(Marque::Guide(Rect::new(b - 0.5, haut, 1.0, bas - haut)));
            return taille;
        }
        (voulue / PAS).round() * PAS
    }

    /// Le cadre et les poignées de l'élément choisi, puis sa taille et ce sur
    /// quoi elle s'aligne pendant le geste.
    pub(crate) fn marques_de_taille(&self) -> Vec<Marque> {
        let choisi = (0..self.elements.len()).find(|i| self.se_regle(*i) != (false, false));
        let Some(i) = choisi.filter(|_| self.dialogue().is_none()) else {
            return Vec::new();
        };
        let e = &self.elements[i];
        let (r, coupe) = (e.montre, e.coupe_montree);
        let visible = r.commun(&coupe);
        let milieu = (visible.x + visible.l / 2.0, visible.y + visible.h / 2.0);
        if visible.l < 1.0 || visible.h < 1.0 || self.recouvert(i, milieu.0, milieu.1) {
            return Vec::new();
        }
        let mut marques = vec![Marque::Choisi(visible)];
        let tenu = self.etirement.as_ref().filter(|t| t.bouge);
        if let Some(t) = tenu {
            marques.extend(t.guides.iter().cloned());
        }
        let (large, haut) = self.se_regle(i);
        for (dx, dy) in [
            (0, 0),
            (1, 0),
            (2, 0),
            (0, 1),
            (2, 1),
            (0, 2),
            (1, 2),
            (2, 2),
        ] {
            let montre = match (dx, dy) {
                (1, _) => haut && r.l >= 40.0,
                (_, 1) => large && (r.h >= 40.0 || !haut),
                _ => large && haut,
            };
            let x = r.x + r.l * dx as f32 / 2.0;
            let y = r.y + r.h * dy as f32 / 2.0;
            if montre && coupe.agrandi(1.0).contient(x, y) && !self.recouvert(i, x, y) {
                let cote = POIGNEE / 2.0;
                marques.push(Marque::Poignee(Rect::new(
                    (x - cote).round(),
                    (y - cote).round(),
                    POIGNEE,
                    POIGNEE,
                )));
            }
        }
        if tenu.is_some() {
            marques.push(self.legende(&r, format!("{} × {}", r.l.round(), r.h.round())));
        }
        marques
    }
}
