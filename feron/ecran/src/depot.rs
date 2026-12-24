//! Glisser-déposer à la souris : prendre un élément, montrer où il ira, le
//! lâcher. Le programme reçoit ce qui est déplacé et la place choisie.

use crate::arbre::{Depot, Genre, DEPOT};
use crate::moteur::{Action, Element, Moteur, Sortie, Valeur};
use crate::toile::Rect;

/// En deçà, un clic qui tremble reste un clic.
const SEUIL: f32 = 5.0;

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
}

impl Marque {
    pub fn zone(&self) -> Rect {
        match self {
            Self::Cadre(r) | Self::Trait(r) | Self::Nom(r, _) => r.agrandi(3.0),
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
            return Vec::new();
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
