//! Glisser-déposer à la souris : prendre un élément, montrer où il ira, le
//! lâcher. Le programme reçoit ce qui est déplacé et la place choisie.

use crate::arbre::{Depot, Genre, CHANGEMENT, DEPOT};
use crate::moteur::{Action, Element, Moteur, Sortie, Valeur};
use crate::toile::Rect;

/// En deçà, un clic qui tremble reste un clic.
const SEUIL: f32 = 5.0;
/// Attentes avant de montrer le nom d'un bouton, ou une poignée, en ms.
const DELAI_BULLE: f64 = 450.0;
const DELAI_POIGNEE: f64 = 140.0;

#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Place {
    Avant,
    Dans,
    Apres,
}

impl Place {
    pub const TOUTES: [(&'static str, Self); 3] = [
        ("avant", Self::Avant),
        ("dans", Self::Dans),
        ("après", Self::Apres),
    ];

    pub fn nom(self) -> &'static str {
        Self::TOUTES
            .iter()
            .find(|(_, p)| *p == self)
            .map_or("dans", |(nom, _)| nom)
    }
}

/// Un élément tenu par la souris.
#[derive(Debug, Clone, Copy)]
pub struct Prise {
    pub id: u64,
    depart: (f32, f32),
    /// La souris a assez bougé : ce n'est plus un clic.
    pub tire: bool,
}

/// Ce qui se dessine par-dessus l'interface pendant le geste.
#[derive(Debug, Clone, PartialEq)]
pub(crate) enum Marque {
    Cadre(Rect),
    Trait(Rect),
    Nom(Rect, String),
    Bulle(Rect, String),
    /// Le tour de l'élément choisi, puis ses poignées.
    Choisi(Rect),
    Poignee(Rect),
    /// Le trait d'un alignement, et un voisin de même taille.
    Guide(Rect),
    Pareil(Rect),
}

impl Marque {
    pub fn zone(&self) -> Rect {
        match self {
            Self::Cadre(r)
            | Self::Trait(r)
            | Self::Nom(r, _)
            | Self::Bulle(r, _)
            | Self::Choisi(r)
            | Self::Poignee(r)
            | Self::Guide(r)
            | Self::Pareil(r) => r.agrandi(3.0),
        }
    }
}

impl Moteur {
    pub(crate) fn prendre(&mut self, x: f32, y: f32) {
        // Glisser dans un champ choisit du texte, sur un curseur le règle.
        let retenu = self.presse.and_then(|id| self.rang(id)).is_some_and(|i| {
            matches!(
                self.elements[i].noeud.genre,
                Genre::Champ | Genre::Editeur | Genre::Curseur
            )
        });
        self.prise = match self.sous(x, y, |e| e.noeud.deplacable.is_some()) {
            Some(i) if !retenu && !self.elements[i].noeud.desactive => Some(Prise {
                id: self.elements[i].id,
                depart: (x, y),
                tire: false,
            }),
            _ => None,
        };
    }

    /// Vrai si le geste est un déplacement, et non un clic.
    pub(crate) fn tirer(&mut self, x: f32, y: f32) -> bool {
        let Some(p) = &mut self.prise else {
            return false;
        };
        if (x - p.depart.0).hypot(y - p.depart.1) > SEUIL {
            p.tire = true;
        }
        if p.tire {
            self.presse = None;
        }
        p.tire
    }

    /// Lâche l'élément tenu. Vrai s'il avait bougé.
    pub(crate) fn lacher(&mut self, x: f32, y: f32, sorties: &mut Vec<Sortie>) -> bool {
        let Some(p) = self.prise.filter(|p| p.tire) else {
            self.prise = None;
            return false;
        };
        let cible = self.cible(x, y);
        self.prise = None;
        let pris = self.rang(p.id);
        if let (Some((i, place)), Some(pris)) = (cible, pris) {
            let quoi = self.elements[pris].noeud.deplacable.clone();
            sorties.push(Sortie {
                noeud: Some(i),
                action: Action::Depot(place),
                valeur: Valeur::Texte(quoi.unwrap_or_default()),
            });
        }
        true
    }

    /// Où irait l'élément tenu s'il était lâché ici.
    pub fn cible(&self, x: f32, y: f32) -> Option<(usize, Place)> {
        let pris = self.rang(self.prise?.id)?;
        let i = self.sous(x, y, |e| e.noeud.actions & DEPOT != 0)?;
        // Rien ne se range dans soi-même.
        if self.dans(i, pris) {
            return None;
        }
        Some((i, self.place(i, x, y)))
    }

    /// Une ligne range ses enfants de gauche à droite, les autres cadres de
    /// haut en bas.
    fn en_ligne(&self, e: &Element) -> bool {
        let parent = e.parent.map(|p| self.elements[p].noeud.genre);
        matches!(parent, Some(Genre::Ligne | Genre::Grille))
    }

    fn place(&self, i: usize, x: f32, y: f32) -> Place {
        let e = &self.elements[i];
        let r = e.montre;
        let (depuis, long) = match self.en_ligne(e) {
            true => (x - r.x, r.l),
            false => (y - r.y, r.h),
        };
        let part = depuis / long.max(1.0);
        match e.noeud.depot {
            Depot::Dans => Place::Dans,
            Depot::Autour if part < 0.5 => Place::Avant,
            Depot::Autour => Place::Apres,
            Depot::Partout if part < 0.25 => Place::Avant,
            Depot::Partout if part > 0.75 => Place::Apres,
            Depot::Partout => Place::Dans,
        }
    }

    /// Un point où lâcher donne cette place, pour les essais.
    pub fn point_de_depot(&self, i: usize, place: Place) -> Option<(f32, f32)> {
        let e = &self.elements[i];
        let r = e.montre.commun(&e.coupe_montree);
        const N: usize = 40;
        let part = |k: usize| (k as f32 + 0.5) / N as f32;
        (0..N * N)
            .map(|k| (r.x + r.l * part(k % N), r.y + r.h * part(k / N)))
            .find(|(x, y)| self.cible(*x, *y) == Some((i, place)))
    }

    pub(crate) fn marques(&mut self) -> Vec<Marque> {
        let (Some(p), (x, y)) = (self.prise.filter(|p| p.tire), self.souris) else {
            let mut marques = self.marques_de_taille();
            marques.extend(self.marques_de_survol());
            return marques;
        };
        let Some(pris) = self.rang(p.id) else {
            return Vec::new();
        };
        let mut marques = Vec::new();
        if let Some((i, place)) = self.cible(x, y) {
            let e = &self.elements[i];
            let r = e.montre;
            marques.push(match (place, self.en_ligne(e)) {
                (Place::Dans, _) => Marque::Cadre(r),
                (Place::Avant, false) => Marque::Trait(Rect::new(r.x, r.y - 2.0, r.l, 3.0)),
                (Place::Apres, false) => Marque::Trait(Rect::new(r.x, r.y + r.h - 1.0, r.l, 3.0)),
                (Place::Avant, true) => Marque::Trait(Rect::new(r.x - 2.0, r.y, 3.0, r.h)),
                (Place::Apres, true) => Marque::Trait(Rect::new(r.x + r.l - 1.0, r.y, 3.0, r.h)),
            });
        }
        let nom = self.nom(pris);
        let nom = self.polices.abreger(&nom, 13.0, true, 220.0);
        let l = self.polices.largeur(&nom, 13.0, true) + 20.0;
        marques.push(Marque::Nom(Rect::new(x + 12.0, y + 10.0, l, 28.0), nom));
        marques
    }

    // ------------------------------------------------- Séparateurs et bulles

    fn est_une_poignee(e: &Element) -> bool {
        e.noeud.genre == Genre::Separateur && e.noeud.actions & CHANGEMENT != 0
    }

    /// Le séparateur à régler sous la souris, avec un peu de marge : son trait
    /// est trop fin pour être visé.
    pub(crate) fn poignee_sous(&self, x: f32, y: f32) -> Option<usize> {
        if self.dialogue().is_some() {
            return None;
        }
        self.elements
            .iter()
            .position(|e| Self::est_une_poignee(e) && e.montre.agrandi(3.0).contient(x, y))
    }

    /// Un trait debout se tire de gauche à droite.
    pub(crate) fn debout(&self, i: usize) -> bool {
        self.elements[i].montre.h > self.elements[i].montre.l
    }

    pub(crate) fn prendre_la_poignee(&mut self, x: f32, y: f32) -> bool {
        let Some(i) = self.poignee_sous(x, y) else {
            return false;
        };
        let Valeur::Nombre(v) = self.elements[i].noeud.valeur else {
            return false;
        };
        let ici = if self.debout(i) { x } else { y };
        self.poignee = Some((self.elements[i].id, v, ici));
        true
    }

    pub(crate) fn tirer_la_poignee(&mut self, x: f32, y: f32, sorties: &mut Vec<Sortie>) -> bool {
        let Some((id, v, depart)) = self.poignee else {
            return false;
        };
        if let Some(i) = self.rang(id) {
            let ecart = if self.debout(i) { x } else { y } - depart;
            let sens = match self.elements[i].noeud.variante == "inverse" {
                true => -1.0,
                false => 1.0,
            };
            self.regler(i, v + sens * ecart, sorties);
        }
        true
    }

    /// Le nom d'un bouton qui n'a qu'une icône.
    fn bulle_de(&self, i: usize) -> Option<&str> {
        let n = &self.elements[i].noeud;
        (n.genre == Genre::Bouton
            && (n.icone.is_some() || n.image.is_some())
            && n.texte.is_empty()
            && !n.nom.is_empty())
        .then_some(n.nom.as_str())
    }

    /// Une marque de survol va bientôt paraître.
    pub(crate) fn bulle_attendue(&self) -> bool {
        let Some(i) = self.survole.and_then(|id| self.rang(id)) else {
            return false;
        };
        let attend = match Self::est_une_poignee(&self.elements[i]) {
            true => DELAI_POIGNEE,
            false if self.bulle_de(i).is_some() => DELAI_BULLE,
            false => return false,
        };
        (0.0..attend).contains(&(self.heure - self.survole_depuis))
    }

    fn marques_de_survol(&self) -> Vec<Marque> {
        let tenue = self.poignee.map(|p| p.0);
        let Some(i) = tenue.or(self.survole).and_then(|id| self.rang(id)) else {
            return Vec::new();
        };
        let r = self.elements[i].montre;
        let passe = self.heure - self.survole_depuis;
        if Self::est_une_poignee(&self.elements[i]) {
            let (l, h) = if self.debout(i) {
                (3.0, r.h)
            } else {
                (r.l, 3.0)
            };
            let zone = Rect::new(r.x + (r.l - l) / 2.0, r.y + (r.h - h) / 2.0, l, h);
            return match tenue.is_some() || passe >= DELAI_POIGNEE {
                true => vec![Marque::Trait(zone)],
                false => Vec::new(),
            };
        }
        let Some(nom) = self.bulle_de(i).filter(|_| passe >= DELAI_BULLE) else {
            return Vec::new();
        };
        let f = self.fenetre();
        let l = self.polices.largeur(nom, 12.0, false).ceil() + 18.0;
        let (h, libre) = (26.0, (f.l - l - 6.0).max(0.0));
        // Le long du bord gauche, la bulle cacherait le bouton suivant.
        let (x, y) = match (r.x < 10.0 && r.l < 60.0, r.y + r.h + h + 8.0 > f.h) {
            (true, _) => (r.x + r.l + 6.0, r.y + (r.h - h) / 2.0),
            (_, true) => (r.x + (r.l - l) / 2.0, r.y - h - 5.0),
            _ => (r.x + (r.l - l) / 2.0, r.y + r.h + 5.0),
        };
        let place = Rect::new(x.clamp(6.0_f32.min(libre), libre).round(), y.round(), l, h);
        vec![Marque::Bulle(place, nom.into())]
    }

    pub(crate) fn marquer(&mut self, marques: &[Marque], zone: &Rect) {
        self.toile.couper(*zone);
        let accent = self.theme.accent;
        for m in marques {
            match m {
                Marque::Cadre(r) => {
                    self.toile.rectangle(*r, 6.0, accent.opacite(0.08));
                    self.toile.contour(*r, 6.0, 2.0, accent);
                }
                Marque::Trait(r) => self.toile.rectangle(*r, 1.5, accent),
                Marque::Choisi(r) => self.toile.contour(*r, 0.0, 1.5, accent),
                Marque::Poignee(r) => {
                    let fond = self.theme.surface;
                    self.toile.rectangle(*r, 2.0, fond);
                    self.toile.contour(*r, 2.0, 1.5, accent);
                }
                Marque::Guide(r) => {
                    let couleur = self.theme.danger;
                    self.toile.rectangle(*r, 0.0, couleur);
                }
                Marque::Pareil(r) => {
                    let couleur = self.theme.danger;
                    self.toile.contour(*r, 0.0, 1.0, couleur);
                }
                Marque::Bulle(r, nom) => {
                    let t = &self.theme;
                    let (fond, bord, encre) = (t.relief, t.bordure, t.texte);
                    self.toile.rectangle(*r, 5.0, fond);
                    self.toile.contour(*r, 5.0, 1.0, bord);
                    let haut = r.y + (r.h - self.polices.ligne(12.0, false).1) / 2.0;
                    let toile = &mut self.toile;
                    self.polices
                        .ecrire(toile, nom, r.x + 9.0, haut, 12.0, false, encre);
                }
                Marque::Nom(r, nom) => {
                    self.toile.rectangle(*r, 6.0, accent);
                    let haut = r.y + (r.h - self.polices.ligne(13.0, true).1) / 2.0;
                    let encre = self.theme.sur_accent;
                    let toile = &mut self.toile;
                    self.polices
                        .ecrire(toile, nom, r.x + 10.0, haut, 13.0, true, encre);
                }
            }
        }
    }
}
