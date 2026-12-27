//! Taille et place de chaque élément.
//!
//! `mesurer` donne la taille souhaitée dans une largeur ; `placer` fixe la
//! position. Les mesures sont gardées le temps d'un calcul : le coût reste
//! proportionnel au nombre d'éléments, même très imbriqués.

use crate::arbre::{Aligner, Genre, Repartir, Style, Taille};
use crate::moteur::{Element, Etat, ParId};
use crate::police::Polices;
use crate::toile::Rect;

pub const CORPS: f32 = 14.0;
pub const LARGEUR_DIALOGUE: f32 = 440.0;

pub struct Disposition<'a> {
    pub elements: &'a mut [Element],
    pub polices: &'a Polices,
    pub etats: &'a mut ParId<Etat>,
    /// Tailles déjà calculées de chaque élément, avec la largeur offerte.
    pub memoire: Vec<Vec<(u32, (f32, f32))>>,
}

fn borner(v: f32, min: f32, max: Option<f32>) -> f32 {
    v.min(max.unwrap_or(f32::MAX)).max(min)
}

fn fixe(t: Taille, offerte: f32) -> Option<f32> {
    match t {
        Taille::Auto => None,
        Taille::Points(p) => Some(p),
        Taille::Part(p) => Some(p * offerte),
    }
}

pub fn corps(s: &Style) -> f32 {
    s.taille.unwrap_or(CORPS)
}

impl Disposition<'_> {
    /// Enfants placés à la suite, sans ceux qui ont leur propre place.
    fn suite(&self, i: usize) -> Vec<usize> {
        let enfants = self.elements[i].enfants.iter().copied();
        enfants
            .filter(|e| {
                let n = &self.elements[*e].noeud;
                n.style.absolu.is_none() && n.genre != Genre::Dialogue
            })
            .collect()
    }

    pub fn mesurer(&mut self, i: usize, offerte: f32) -> (f32, f32) {
        let offerte = offerte.max(0.0);
        let cle = offerte.to_bits();
        if let Some((_, taille)) = self.memoire[i].iter().find(|(c, _)| *c == cle) {
            return *taille;
        }
        let s = self.elements[i].noeud.style.clone();
        let [haut, droite, bas, gauche] = s.interieur;
        let imposee = fixe(s.largeur, offerte);
        let max = borner(imposee.unwrap_or(offerte), s.largeur_min, s.largeur_max);
        let (l, h) = self.contenu(i, &s, (max - gauche - droite).max(0.0));
        let l = borner(
            imposee.unwrap_or(l + gauche + droite),
            s.largeur_min,
            s.largeur_max,
        );
        let h = match s.hauteur {
            Taille::Points(p) => p,
            _ => h + haut + bas,
        };
        let taille = (l, borner(h, s.hauteur_min, s.hauteur_max));
        self.memoire[i].push((cle, taille));
        taille
    }

    fn contenu(&mut self, i: usize, s: &Style, place: f32) -> (f32, f32) {
        let suite = self.suite(i);
        let trous = s.espace * suite.len().saturating_sub(1) as f32;
        let n = &self.elements[i].noeud;
        let (corps, gras) = (corps(s), s.gras);
        let ligne = self.polices.ligne(corps, gras).1;
        match n.genre {
            Genre::Colonne | Genre::Dialogue => {
                let tailles: Vec<_> = suite.iter().map(|e| self.mesurer(*e, place)).collect();
                let l = tailles.iter().fold(0.0, |m: f32, t| m.max(t.0));
                (l, tailles.iter().map(|t| t.1).sum::<f32>() + trous)
            }
            Genre::Pile => suite.iter().fold((0.0, 0.0), |(l, h), e| {
                let t = self.mesurer(*e, place);
                (f32::max(l, t.0), f32::max(h, t.1))
            }),
            Genre::Ligne if s.retour => {
                let rangs = self.rangs(&suite, s, place);
                let h = rangs.iter().map(|(_, h)| h).sum::<f32>();
                let l = match rangs.len() {
                    0 | 1 => suite.iter().map(|e| self.mesurer(*e, place).0).sum::<f32>() + trous,
                    _ => place,
                };
                (
                    l.min(place),
                    h + s.espace * rangs.len().saturating_sub(1) as f32,
                )
            }
            Genre::Ligne => {
                let l: f32 = suite.iter().map(|e| self.mesurer(*e, place).0).sum();
                let largeurs = self.largeurs(&suite, s, place);
                let h = self.plus_haut(&suite, &largeurs);
                ((l + trous).min(place), h)
            }
            Genre::Grille => {
                let colonnes = colonnes(s, place, suite.len());
                let hauteurs = self.hauteurs_de_grille(&suite, &colonnes);
                let h = hauteurs.iter().sum::<f32>();
                (
                    place,
                    h + s.espace * hauteurs.len().saturating_sub(1) as f32,
                )
            }
            Genre::Texte if n.icone.is_some() => {
                let cote = crate::icones::cote(corps);
                (cote, cote)
            }
            Genre::Texte if s.abreger => (
                self.polices
                    .largeur(&n.texte, corps, gras)
                    .ceil()
                    .min(place),
                ligne,
            ),
            Genre::Texte => {
                let lignes = self.polices.couper(&n.texte, corps, gras, place);
                let l = lignes.iter().map(|t| self.polices.largeur(t, corps, gras));
                (l.fold(0.0, f32::max).ceil(), lignes.len() as f32 * ligne)
            }
            Genre::Bouton => {
                let icone = match n.icone.is_some() || n.image.is_some() {
                    true => crate::icones::cote(corps),
                    false => 0.0,
                };
                let l = match (n.texte.is_empty(), icone > 0.0) {
                    (true, true) => icone + 12.0,
                    (_, avec) => {
                        let ecart = if avec { crate::peinture::ECART } else { 0.0 };
                        self.polices.largeur(&n.texte, corps, gras).ceil() + 28.0 + icone + ecart
                    }
                };
                (l, 36.0)
            }
            Genre::Champ if n.plusieurs => {
                let etat = self.etats.get(&self.elements[i].id);
                (place, crate::champ::hauteur(self.polices, etat, n, place))
            }
            Genre::Champ => (place.min(240.0), 36.0),
            Genre::Editeur => (place, 240.0),
            Genre::Case => (
                self.polices.largeur(&n.texte, corps, gras).ceil() + 28.0,
                ligne.max(24.0),
            ),
            Genre::Curseur => (place.min(240.0), 28.0),
            Genre::Progression => (place.min(240.0), 8.0),
            Genre::Courbe | Genre::Barres => (place, 180.0),
            Genre::Separateur => (0.0, 1.0),
        }
    }

    fn plus_haut(&mut self, suite: &[usize], largeurs: &[f32]) -> f32 {
        let paires = suite.iter().zip(largeurs);
        paires.fold(0.0, |h: f32, (e, l)| h.max(self.mesurer(*e, *l).1))
    }

    /// Largeur de chaque enfant d'une ligne : d'abord ceux qui ont la leur,
    /// puis l'espace qui reste, partagé entre ceux qui grandissent.
    fn largeurs(&mut self, suite: &[usize], s: &Style, place: f32) -> Vec<f32> {
        let place = (place - s.espace * suite.len().saturating_sub(1) as f32).max(0.0);
        let styles: Vec<(f32, bool, f32)> = suite
            .iter()
            .map(|e| {
                let s = &self.elements[*e].noeud.style;
                (s.grandir, s.largeur != Taille::Auto, s.largeur_min)
            })
            .collect();
        let mut largeurs: Vec<f32> = suite
            .iter()
            .zip(&styles)
            .map(|(e, (grandir, ..))| match *grandir > 0.0 {
                true => 0.0,
                false => self.mesurer(*e, place).0,
            })
            .collect();
        let prise: f32 = largeurs.iter().sum();
        let souples: f32 = (0..suite.len())
            .filter(|k| !styles[*k].1)
            .map(|k| largeurs[k])
            .sum();
        if prise > place && souples > 0.0 {
            // La place manque : les largeurs imposées tiennent, les autres cèdent.
            let part = ((souples - (prise - place)) / souples).max(0.0);
            for (l, (_, imposee, min)) in largeurs.iter_mut().zip(&styles) {
                if !imposee {
                    *l = (*l * part).max(*min);
                }
            }
        }
        let mut libre = (place - largeurs.iter().sum::<f32>()).max(0.0);
        let mut poids: f32 = styles.iter().map(|s| s.0).sum();
        // Un minimum pris par l'un réduit la part des autres.
        let mut restants: Vec<usize> = (0..suite.len()).filter(|k| styles[*k].0 > 0.0).collect();
        while !restants.is_empty() {
            let serre = restants
                .iter()
                .position(|k| styles[*k].2 > libre * styles[*k].0 / poids);
            let Some(rang) = serre else { break };
            let k = restants.remove(rang);
            largeurs[k] = styles[k].2;
            libre = (libre - styles[k].2).max(0.0);
            poids -= styles[k].0;
        }
        for k in restants {
            largeurs[k] = libre * styles[k].0 / poids;
        }
        largeurs
    }

    /// Enfants de chaque rang d'une ligne qui revient, et hauteur du rang.
    fn rangs(&mut self, suite: &[usize], s: &Style, place: f32) -> Vec<(Vec<usize>, f32)> {
        let mut rangs: Vec<(Vec<usize>, f32)> = Vec::new();
        let mut prise = 0.0;
        for e in suite {
            let (l, h) = self.mesurer(*e, place);
            match rangs.last_mut() {
                Some((rang, haut)) if prise + s.espace + l <= place + 0.5 => {
                    rang.push(*e);
                    *haut = haut.max(h);
                    prise += s.espace + l;
                }
                _ => {
                    rangs.push((vec![*e], h));
                    prise = l;
                }
            }
        }
        rangs
    }

    fn hauteurs_de_grille(&mut self, suite: &[usize], colonnes: &[f32]) -> Vec<f32> {
        let rangs = suite.chunks(colonnes.len());
        rangs
            .map(|rang| self.plus_haut(rang, &colonnes[..rang.len()]))
            .collect()
    }

    /// Un enfant de grille remplit sa case, sauf dans le sens où il a sa
    /// propre taille.
    fn dans_la_case(&mut self, e: usize, s: &Style, case: Rect) -> Rect {
        let enfant = self.elements[e].noeud.style.clone();
        let l = match fixe(enfant.largeur, case.l) {
            Some(l) => borner(l, enfant.largeur_min, enfant.largeur_max),
            None => case.l,
        };
        let h = match fixe(enfant.hauteur, case.h) {
            Some(h) => borner(h, enfant.hauteur_min, enfant.hauteur_max),
            None => case.h,
        };
        let x = match s.aligner {
            Some(Aligner::Centre) => (case.l - l) / 2.0,
            Some(Aligner::Fin) => case.l - l,
            _ => 0.0,
        };
        Rect::new(case.x + x, case.y, l, h)
    }

    pub fn placer(&mut self, i: usize, r: Rect, coupe: Rect, fenetre: Rect) {
        // Des bords sur des points entiers restent nets.
        let (x, y) = (r.x.round(), r.y.round());
        let r = Rect::new(x, y, (r.x + r.l).round() - x, (r.y + r.h).round() - y);
        let s = self.elements[i].noeud.style.clone();
        let genre = self.elements[i].noeud.genre;
        let r = match genre {
            Genre::Dialogue => {
                let place = (fenetre.l - 48.0).min(s.largeur_max.unwrap_or(LARGEUR_DIALOGUE));
                let h = self.mesurer(i, place).1.min(fenetre.h - 48.0);
                let x = ((fenetre.l - place) / 2.0).round();
                Rect::new(x, ((fenetre.h - h) / 2.5).round(), place, h.round())
            }
            _ => r,
        };
        let coupe = if genre == Genre::Dialogue {
            fenetre
        } else {
            coupe
        };
        let [haut, droite, bas, gauche] = s.interieur;
        let mut dedans = Rect::new(
            r.x + gauche,
            r.y + haut,
            r.l - gauche - droite,
            r.h - haut - bas,
        );
        let e = &mut self.elements[i];
        (e.rect, e.coupe, e.contenu, e.contenu_large) = (r, coupe, 0.0, 0.0);
        let coupe = if s.defiler { coupe.commun(&r) } else { coupe };
        let suite = self.suite(i);
        if s.defiler {
            let h = self.contenu(i, &s, dedans.l).1;
            let trop = (h - dedans.h).max(0.0);
            let etat = self.etats.entry(self.elements[i].id).or_default();
            etat.defilement = etat.defilement.clamp(0.0, trop);
            dedans.y -= etat.defilement;
            self.elements[i].contenu = h + haut + bas;
            dedans.h = dedans.h.max(h);
        }
        if s.defiler_large {
            let largeurs = suite.iter().map(|e| self.mesurer(*e, dedans.l).0);
            let l = largeurs.fold(0.0, f32::max);
            let trop = (l - dedans.l).max(0.0);
            let etat = self.etats.entry(self.elements[i].id).or_default();
            etat.decalage = etat.decalage.clamp(0.0, trop);
            dedans.x -= etat.decalage;
            self.elements[i].contenu_large = l + gauche + droite;
        }
        match genre {
            Genre::Colonne | Genre::Dialogue => {
                self.placer_colonne(&suite, &s, dedans, coupe, fenetre)
            }
            Genre::Ligne if s.retour => {
                let mut y = dedans.y;
                for (rang, h) in self.rangs(&suite, &s, dedans.l) {
                    let place = Rect::new(dedans.x, y, dedans.l, h);
                    self.placer_ligne(&rang, &s, place, coupe, fenetre);
                    y += h + s.espace;
                }
            }
            Genre::Ligne => self.placer_ligne(&suite, &s, dedans, coupe, fenetre),
            Genre::Grille => {
                let colonnes = colonnes(&s, dedans.l, suite.len());
                let hauteurs = self.hauteurs_de_grille(&suite, &colonnes);
                let mut y = dedans.y;
                for (rang, h) in suite.chunks(colonnes.len()).zip(hauteurs) {
                    let mut x = dedans.x;
                    for (e, l) in rang.iter().zip(&colonnes) {
                        let case = Rect::new(x, y, *l, h);
                        let place = self.dans_la_case(*e, &s, case);
                        self.placer(*e, place, coupe, fenetre);
                        x += l + s.espace;
                    }
                    y += h + s.espace;
                }
            }
            Genre::Pile => {
                for e in &suite {
                    self.placer(*e, dedans, coupe, fenetre);
                }
            }
            _ => {}
        }
        for e in self.elements[i].enfants.clone() {
            let n = &self.elements[e].noeud;
            if n.genre == Genre::Dialogue {
                self.placer(e, fenetre, fenetre, fenetre);
            } else if let Some([haut, droite, bas, gauche]) = n.style.absolu {
                let (l, h) = self.mesurer(e, r.l - gauche.unwrap_or(0.0) - droite.unwrap_or(0.0));
                let l = match (gauche, droite) {
                    (Some(g), Some(d)) => r.l - g - d,
                    _ => l,
                };
                let h = match (haut, bas) {
                    (Some(a), Some(b)) => r.h - a - b,
                    _ => h,
                };
                let x = gauche.unwrap_or_else(|| r.l - l - droite.unwrap_or(r.l - l));
                let y = haut.unwrap_or_else(|| r.h - h - bas.unwrap_or(r.h - h));
                self.placer(e, Rect::new(r.x + x, r.y + y, l, h), coupe, fenetre);
            }
        }
    }

    /// Un élément étiré par son cadre reprend sa propre largeur dès qu'on le
    /// soulève : aussi large que la page, il ne pourrait pas bouger. Les autres
    /// restent où ils sont.
    pub fn alleger(&mut self, i: usize, saisi: f32, fenetre: Rect) {
        const MINIMUM: f32 = 240.0;
        let e = &self.elements[i];
        let (r, coupe, fige) = (e.rect, e.coupe, e.noeud.fige);
        if e.noeud.style.absolu.is_some() || e.noeud.style.largeur != Taille::Auto {
            return;
        }
        let propre = self.mesurer(i, r.l).0;
        // Un cadre presque vide et un trait n'ont pas de largeur utile.
        let l = match fige && propre >= 8.0 {
            true => propre,
            false => propre.max(MINIMUM),
        };
        if l >= r.l {
            return;
        }
        // Il reste sous la souris.
        let x = match saisi > r.x + l - 8.0 {
            true => (saisi - l / 2.0).min(r.x + r.l - l),
            false => r.x,
        };
        self.placer(i, Rect::new(x, r.y, l, r.h), coupe, fenetre);
    }

    fn placer_colonne(&mut self, suite: &[usize], s: &Style, r: Rect, coupe: Rect, f: Rect) {
        let mut tailles: Vec<(f32, f32)> = Vec::new();
        for e in suite {
            let (l, h) = self.mesurer(*e, r.l);
            let enfant = &self.elements[*e].noeud.style;
            let etire = s.aligner.unwrap_or(Aligner::Etirer) == Aligner::Etirer;
            let l = match etire && enfant.largeur == Taille::Auto {
                true => borner(r.l, enfant.largeur_min, enfant.largeur_max),
                false => l,
            };
            let h = match enfant.hauteur {
                Taille::Part(p) => p * r.h,
                // Une zone qui défile prend la place qui reste, pas celle
                // de tout son contenu.
                Taille::Auto if enfant.grandir > 0.0 && enfant.defiler => enfant.hauteur_min,
                _ => h,
            };
            tailles.push((l, h));
        }
        let trous = s.espace * suite.len().saturating_sub(1) as f32;
        let libre = (r.h - trous - tailles.iter().map(|t| t.1).sum::<f32>()).max(0.0);
        let poids: f32 = suite
            .iter()
            .map(|e| self.elements[*e].noeud.style.grandir)
            .sum();
        let (mut y, ecart) = repartir(s, if poids > 0.0 { 0.0 } else { libre }, suite.len());
        y += r.y;
        for (e, (l, h)) in suite.iter().zip(tailles) {
            let part = match poids > 0.0 {
                true => libre * self.elements[*e].noeud.style.grandir / poids,
                false => 0.0,
            };
            let x = match s.aligner {
                Some(Aligner::Centre) => (r.l - l) / 2.0,
                Some(Aligner::Fin) => r.l - l,
                _ => 0.0,
            };
            self.placer(*e, Rect::new(r.x + x, y, l, h + part), coupe, f);
            y += h + part + s.espace + ecart;
        }
    }

    fn placer_ligne(&mut self, suite: &[usize], s: &Style, r: Rect, coupe: Rect, f: Rect) {
        let largeurs = self.largeurs(suite, s, r.l);
        let trous = s.espace * suite.len().saturating_sub(1) as f32;
        let libre = (r.l - trous - largeurs.iter().sum::<f32>()).max(0.0);
        let (mut x, ecart) = repartir(s, libre, suite.len());
        x += r.x;
        for (e, l) in suite.iter().zip(largeurs) {
            let h = self.mesurer(*e, l).1;
            let enfant = &self.elements[*e].noeud.style;
            let h = match (s.aligner, enfant.hauteur) {
                (_, Taille::Part(p)) => p * r.h,
                (Some(Aligner::Etirer), Taille::Auto) => {
                    borner(r.h, enfant.hauteur_min, enfant.hauteur_max)
                }
                _ => h,
            };
            let y = match s.aligner {
                Some(Aligner::Debut | Aligner::Etirer) => 0.0,
                Some(Aligner::Fin) => r.h - h,
                _ => (r.h - h) / 2.0,
            };
            self.placer(*e, Rect::new(x, r.y + y, l, h), coupe, f);
            x += l + s.espace + ecart;
        }
    }
}

/// Décalage du premier enfant, et écart ajouté entre deux enfants.
fn repartir(s: &Style, libre: f32, nombre: usize) -> (f32, f32) {
    match s.repartir {
        Repartir::Debut => (0.0, 0.0),
        Repartir::Centre => (libre / 2.0, 0.0),
        Repartir::Fin => (libre, 0.0),
        Repartir::Entre => (0.0, libre / nombre.saturating_sub(1).max(1) as f32),
    }
}

/// Largeur de chaque colonne d'une grille.
pub(crate) fn colonnes(s: &Style, place: f32, enfants: usize) -> Vec<f32> {
    let poids: Vec<f32> = if s.colonne_min > 0.0 {
        let nombre = ((place + s.espace) / (s.colonne_min + s.espace)).floor() as usize;
        vec![1.0; nombre.clamp(1, enfants.max(1))]
    } else if s.colonnes.is_empty() {
        vec![1.0; 2]
    } else {
        s.colonnes.clone()
    };
    let total: f32 = poids.iter().sum::<f32>().max(1e-6);
    let place = (place - s.espace * (poids.len() - 1) as f32).max(0.0);
    poids.iter().map(|p| place * p / total).collect()
}
