//! Glisser-déposer à la souris : prendre un élément, montrer où il ira, le
//! lâcher. Le programme reçoit ce qui est déplacé et la place choisie.

use crate::arbre::{Depot, Genre, CHANGEMENT, DEPOT};
use crate::moteur::{Action, Element, Moteur, Sortie, Valeur};
use crate::toile::Rect;

/// En deçà, un clic qui tremble reste un clic.
const SEUIL: f32 = 5.0;
/// Un bord posé librement rejoint celui d'un voisin à cette distance.
const AIMANT: f32 = 4.0;
/// Du curseur au coin de ce qu'on apporte de la boîte à outils.
const COIN: (f32, f32) = (12.0, 10.0);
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
    pub depart: (f32, f32),
    /// La souris a assez bougé : ce n'est plus un clic.
    pub tire: bool,
}

/// Un élément qui suit la souris dans une page où l'on pose librement.
#[derive(Debug, Clone)]
pub(crate) struct Vol {
    pub pris: usize,
    pub page: usize,
    /// Où il est montré, et de combien il s'est écarté de sa place.
    r: Rect,
    pub ecart: (f32, f32),
    guides: Vec<Marque>,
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
        let avant = p.tire;
        if (x - p.depart.0).hypot(y - p.depart.1) > SEUIL {
            p.tire = true;
        }
        let (tire, debut) = (p.tire, p.tire && !avant);
        if tire {
            self.presse = None;
        }
        if debut {
            self.disposer();
        }
        tire
    }

    /// Lâche l'élément tenu. Vrai s'il avait bougé.
    pub(crate) fn lacher(&mut self, x: f32, y: f32, sorties: &mut Vec<Sortie>) -> bool {
        self.souris = (x, y);
        let Some(p) = self.prise.filter(|p| p.tire) else {
            self.prise = None;
            return false;
        };
        let cible = self.cible(x, y);
        let vol = self.vol();
        self.prise = None;
        let pris = self.rang(p.id);
        if let (Some((i, place)), Some(pris)) = (cible, pris) {
            let quoi = self.elements[pris].noeud.deplacable.clone();
            let r = self.elements[i].montre;
            let action = match (self.elements[i].noeud.depot, vol) {
                (Depot::Libre, Some(v)) => Action::Pose(v.r.x - r.x, v.r.y - r.y),
                (Depot::Libre, None) => Action::Pose(
                    (x + COIN.0 - r.x).clamp(0.0, (r.l - 20.0).max(0.0)).round(),
                    (y + COIN.1 - r.y).clamp(0.0, (r.h - 20.0).max(0.0)).round(),
                ),
                _ => Action::Depot(place),
            };
            sorties.push(Sortie {
                noeud: Some(i),
                action,
                valeur: Valeur::Texte(quoi.unwrap_or_default()),
            });
        } else {
            // Lâché nulle part : il revient à sa place.
            self.disposer();
        }
        true
    }

    /// Où irait l'élément tenu s'il était lâché ici.
    pub fn cible(&self, x: f32, y: f32) -> Option<(usize, Place)> {
        let pris = self.rang(self.prise?.id)?;
        let d = self.dialogue();
        let ordre = self.ordre();
        let mut dessous = ordre.into_iter().rev().filter(|j| {
            let e = &self.elements[*j];
            e.noeud.actions & DEPOT != 0
                && e.montre.contient(x, y)
                && e.coupe_montree.contient(x, y)
                && d.is_none_or(|d| self.dans(*j, d))
        });
        let mut i = dessous.next()?;
        // Rien ne se range dans soi-même : ce qui est dessous le reçoit.
        if self.dans(i, pris) {
            i = dessous.find(|j| !self.dans(*j, pris))?;
            let libre = self.elements[i].noeud.depot == Depot::Libre;
            if self.elements[pris].parent == Some(i) && !libre {
                return None;
            }
        }
        Some((i, self.place(i, x, y)))
    }

    /// La page où cet élément se déplace librement.
    pub(crate) fn page_libre(&self, i: usize) -> Option<usize> {
        let mut ici = self.elements[i].parent;
        while let Some(j) = ici {
            let n = &self.elements[j].noeud;
            if n.depot == Depot::Libre && n.actions & DEPOT != 0 {
                return Some(self.page_de(i));
            }
            ici = self.elements[j].parent;
        }
        None
    }

    /// L'élément qui suit la souris, et sa page.
    pub(crate) fn vol_de(&self) -> Option<(usize, usize)> {
        let pris = self.rang(self.prise.filter(|p| p.tire)?.id)?;
        Some((pris, self.page_libre(pris)?))
    }

    /// Fait défiler une zone, par la molette ou parce qu'un élément tenu en
    /// touche le bord. Cet élément reste sous la souris.
    pub(crate) fn defiler_de(&mut self, zone: usize, dx: f32, dy: f32) {
        let pris = self.prise.and_then(|p| self.rang(p.id));
        let avant = pris.map(|i| self.elements[i].rect);
        let etat = self.etat(zone);
        etat.decalage += dx;
        etat.defilement += dy;
        self.disposer();
        if let (Some(i), Some(a), Some(p)) = (pris, avant, self.prise.as_mut()) {
            let r = self.elements[i].rect;
            p.depart.0 += r.x - a.x;
            p.depart.1 += r.y - a.y;
            self.avancer(self.heure);
        }
    }

    /// Près du bord de la zone visible, la page avance d'elle-même vers ce
    /// qu'elle cache. Vrai si elle a avancé.
    pub(crate) fn suivre_le_vol(&mut self, millisecondes: f32) -> bool {
        const BORD: f32 = 28.0;
        const VITESSE: f32 = 0.6;
        let Some((_, page)) = self.vol_de() else {
            return false;
        };
        let mut zone = self.elements[page].parent;
        while let Some(z) = zone.filter(|z| !self.elements[*z].noeud.style.defiler) {
            zone = self.elements[z].parent;
        }
        let Some(z) = zone else { return false };
        let ((x, y), r) = (self.souris, self.elements[z].montre);
        let pas = VITESSE * millisecondes.min(50.0);
        let vers = |v: f32, debut: f32, long: f32| match v {
            v if v < debut + BORD => -pas,
            v if v > debut + long - BORD => pas,
            _ => 0.0,
        };
        let large = self.elements[z].noeud.style.defiler_large;
        let dx = if large { vers(x, r.x, r.l) } else { 0.0 };
        let dy = vers(y, r.y, r.h);
        let place = |m: &Self| {
            let etat = m.etats.get(&m.elements[z].id);
            etat.map_or((0.0, 0.0), |e| (e.decalage, e.defilement))
        };
        let avant = place(self);
        if (dx, dy) != (0.0, 0.0) {
            self.defiler_de(z, dx, dy);
        }
        place(self) != avant
    }

    pub(crate) fn vol(&self) -> Option<Vol> {
        let (pris, page) = self.vol_de()?;
        let ((x, y), depart) = (self.souris, self.prise?.depart);
        let avant = self.elements[pris].rect;
        let mut r = avant.deplace(x - depart.0, y - depart.1);
        let mut guides = Vec::new();
        let arreter = |r: &mut Rect, p: &Rect| {
            r.x = r.x.min(p.x + p.l - r.l).max(p.x).round();
            r.y = r.y.min(p.y + p.h - r.h).max(p.y).round();
        };
        if let Some((cadre, _)) = self.cible(x, y) {
            let e = &self.elements[cadre];
            if e.noeud.depot == Depot::Libre {
                arreter(&mut r, &e.montre);
                guides = self.aimanter(pris, cadre, &mut r);
            }
        }
        // Les bords de la page arrêtent l'élément.
        arreter(&mut r, &self.elements[page].rect);
        Some(Vol {
            pris,
            page,
            r,
            ecart: (r.x - avant.x, r.y - avant.y),
            guides,
        })
    }

    /// Rapproche un élément des bords et du milieu de ses voisins, s'il en est
    /// tout près. Ailleurs, il reste au point près sous la souris.
    fn aimanter(&self, pris: usize, cadre: usize, r: &mut Rect) -> Vec<Marque> {
        let e = &self.elements[cadre];
        let c = e.montre;
        let [haut, droite, bas, gauche] = e.noeud.style.interieur;
        let mut reperes = vec![
            c,
            Rect::new(
                c.x + gauche,
                c.y + haut,
                c.l - gauche - droite,
                c.h - haut - bas,
            ),
        ];
        let voisins = e.enfants.iter().map(|j| (*j, &self.elements[*j]));
        reperes.extend(
            voisins
                .filter(|(j, v)| *j != pris && v.noeud.deplacable.is_some())
                .map(|(_, v)| v.montre),
        );
        let bouts = |debut: f32, long: f32| [debut, debut + long / 2.0, debut + long];
        // L'écart à combler, la ligne rejointe et le voisin qui la donne.
        let proche = |ici: [f32; 3], en_largeur: bool| -> Option<(f32, f32, Rect)> {
            let mut trouve: Option<(f32, f32, Rect)> = None;
            for v in &reperes {
                let eux = match en_largeur {
                    true => bouts(v.x, v.l),
                    false => bouts(v.y, v.h),
                };
                for (k, mien) in ici.iter().enumerate() {
                    for (j, sien) in eux.iter().enumerate() {
                        let ecart = sien - mien;
                        // Un milieu ne rejoint qu'un milieu.
                        if (k == 1) == (j == 1)
                            && ecart.abs() <= AIMANT
                            && trouve.is_none_or(|t| ecart.abs() < t.0.abs())
                        {
                            trouve = Some((ecart, *sien, *v));
                        }
                    }
                }
            }
            trouve
        };
        let (en_x, en_y) = (
            proche(bouts(r.x, r.l), true),
            proche(bouts(r.y, r.h), false),
        );
        r.x = (r.x + en_x.map_or(0.0, |t| t.0)).round();
        r.y = (r.y + en_y.map_or(0.0, |t| t.0)).round();
        let mut guides = Vec::new();
        if let Some((_, x, v)) = en_x {
            let (haut, bas) = (r.y.min(v.y), (r.y + r.h).max(v.y + v.h));
            guides.push(Marque::Guide(Rect::new(x - 0.5, haut, 1.0, bas - haut)));
        }
        if let Some((_, y, v)) = en_y {
            let (gauche, droite) = (r.x.min(v.x), (r.x + r.l).max(v.x + v.l));
            let trait_ = Rect::new(gauche, y - 0.5, droite - gauche, 1.0);
            guides.push(Marque::Guide(trait_));
        }
        guides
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
            Depot::Dans | Depot::Libre => Place::Dans,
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
        let vol = self.vol();
        let cible = self.cible(x, y);
        // Le cadre où il est déjà n'a pas besoin d'être montré.
        let chez_lui = |i: usize| vol.is_some() && self.elements[pris].parent == Some(i);
        if let Some((i, place)) = cible.filter(|c| !chez_lui(c.0)) {
            let e = &self.elements[i];
            // Une page plus grande que sa zone ne déborde pas sur le reste.
            let r = e.montre.commun(&e.coupe_montree);
            marques.push(match (place, self.en_ligne(e)) {
                (Place::Dans, _) => Marque::Cadre(r),
                (Place::Avant, false) => Marque::Trait(Rect::new(r.x, r.y - 2.0, r.l, 3.0)),
                (Place::Apres, false) => Marque::Trait(Rect::new(r.x, r.y + r.h - 1.0, r.l, 3.0)),
                (Place::Avant, true) => Marque::Trait(Rect::new(r.x - 2.0, r.y, 3.0, r.h)),
                (Place::Apres, true) => Marque::Trait(Rect::new(r.x + r.l - 1.0, r.y, 3.0, r.h)),
            });
        }
        if let Some(v) = vol {
            marques.extend(v.guides);
            let visible = v.r.commun(&self.elements[v.page].coupe_montree);
            marques.push(Marque::Choisi(visible));
            let libre = |c: &(usize, Place)| self.elements[c.0].noeud.depot == Depot::Libre;
            if let Some((i, _)) = cible.filter(libre) {
                let c = self.elements[i].montre;
                marques.push(self.legende(&v.r, format!("{}, {}", v.r.x - c.x, v.r.y - c.y)));
            }
            return marques;
        }
        let nom = self.nom(pris);
        let nom = self.polices.abreger(&nom, 13.0, true, 220.0);
        let l = self.polices.largeur(&nom, 13.0, true) + 20.0;
        marques.push(Marque::Nom(Rect::new(x + COIN.0, y + COIN.1, l, 28.0), nom));
        marques
    }

    /// Une mesure, écrite sous ce qu'elle décrit, ou au-dessus faute de place.
    pub(crate) fn legende(&self, r: &Rect, ecrit: String) -> Marque {
        let l = self.polices.largeur(&ecrit, 13.0, true).ceil() + 20.0;
        let f = self.fenetre();
        let dessous = r.y + r.h + 10.0;
        let y = match dessous + 28.0 > f.h {
            true => (r.y - 38.0).max(0.0),
            false => dessous,
        };
        let x = (r.x + (r.l - l) / 2.0).clamp(4.0, (f.l - l - 4.0).max(4.0));
        Marque::Nom(Rect::new(x, y, l, 28.0), ecrit)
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
