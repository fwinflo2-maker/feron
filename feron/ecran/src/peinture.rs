//! Peinture de l'interface, limitée aux zones qui ont changé.

use crate::arbre::{Genre, Noeud};
use crate::disposition::corps;
use crate::moteur::{Element, Moteur, Valeur};
use crate::toile::{Couleur, Rect};
use std::hash::{DefaultHasher, Hash, Hasher};

/// Zones repeintes séparément ; au-delà, elles sont réunies.
const ZONES_MAX: usize = 6;
/// Entre une icône et le texte qui la suit.
pub(crate) const ECART: f32 = 7.0;

fn bits(h: &mut DefaultHasher, valeurs: &[f32]) {
    valeurs.iter().for_each(|v| v.to_bits().hash(h));
}

/// Résumé de ce qu'une description change à l'image d'un élément.
pub fn empreinte(n: &Noeud) -> u64 {
    let mut h = DefaultHasher::new();
    let s = &n.style;
    (
        n.genre,
        &n.texte,
        &n.indication,
        &n.variante,
        n.desactive,
        n.secret,
        n.plusieurs,
        n.icone,
        n.image.as_ref().map(|i| &i.pixels),
    )
        .hash(&mut h);
    (
        &s.fond,
        &s.couleur,
        s.bordure,
        &s.contour,
        s.ombre,
        s.gras,
        s.abreger,
        &n.etiquettes,
    )
        .hash(&mut h);
    bits(
        &mut h,
        &[s.rayon.unwrap_or(-1.0), corps(s), n.bornes.0, n.bornes.1],
    );
    bits(&mut h, &n.points);
    n.editeur.hash(&mut h);
    match &n.valeur {
        Valeur::Rien => 0.hash(&mut h),
        Valeur::Oui(b) => b.hash(&mut h),
        Valeur::Nombre(v) => bits(&mut h, &[*v]),
        Valeur::Texte(t) => t.hash(&mut h),
    }
    h.finish()
}

/// Nombre court, à la française.
fn nombre(v: f32) -> String {
    let (v, unite) = match v.abs() {
        a if a >= 1e9 => (v / 1e9, " Md"),
        a if a >= 1e6 => (v / 1e6, " M"),
        a if a >= 1e4 => (v / 1e3, " k"),
        _ => (v, ""),
    };
    let texte = if (v - v.round()).abs() < 0.05 {
        format!("{v:.0}")
    } else {
        format!("{v:.1}")
    };
    texte.replace('.', ",") + unite
}

/// Graduations rondes qui couvrent une étendue : départ, pas, nombre.
fn graduer(min: f32, max: f32) -> (f32, f32, usize) {
    let etendue = (max - min).max(1e-6);
    let brut = etendue / 4.0;
    let dix = 10f32.powf(brut.log10().floor());
    let pas = [1.0, 2.0, 2.5, 5.0, 10.0]
        .map(|m| m * dix)
        .into_iter()
        .find(|p| *p >= brut * 0.999);
    let pas = pas.unwrap_or(dix * 10.0);
    let depart = (min / pas).floor() * pas;
    (
        depart,
        pas,
        ((max - depart) / pas - 0.001).ceil().max(1.0) as usize,
    )
}

impl Moteur {
    /// Repeint ce qui a changé. Renvoie les zones touchées, en points.
    pub fn peindre(&mut self) -> Vec<Rect> {
        let depart = std::time::Instant::now();
        let fenetre = self.fenetre();
        let ordre = self.ordre();
        let mut zones: Vec<Rect> = Vec::new();
        let mut images = crate::moteur::ParId::default();
        images.reserve(ordre.len());
        for (rang, i) in ordre.iter().enumerate() {
            let e = &self.elements[*i];
            let (place, resume) = (self.etendue(e), self.resume(e, rang));
            match self.images.remove(&e.id) {
                Some((ancienne, avant)) if avant == resume => debug_assert!(ancienne == place),
                Some((ancienne, _)) => zones.extend([ancienne, place]),
                None => zones.push(place),
            }
            images.insert(e.id, (place, resume));
        }
        // Ce qui reste a disparu.
        zones.extend(self.images.drain().map(|(_, (place, _))| place));
        self.images = images;
        let marques = self.marques();
        if marques != self.marques {
            zones.extend(self.marques.iter().chain(&marques).map(|m| m.zone()));
        }
        self.marques.clone_from(&marques);
        let zones = if std::mem::take(&mut self.tout) || self.inspecteur {
            vec![fenetre]
        } else {
            reunir(zones, &fenetre)
        };
        self.toile.ecrits = 0;
        for zone in &zones {
            self.toile.couper(*zone);
            self.toile.rectangle(fenetre, 0.0, self.theme.fond);
            // Une zone finie, ses barres passent devant ce qu'elle montrait.
            let mut ouvertes: Vec<usize> = Vec::new();
            for i in &ordre {
                while let Some(z) = ouvertes.last().copied().filter(|z| !self.dans(*i, *z)) {
                    ouvertes.pop();
                    self.barres_de_defilement(z, zone);
                }
                self.element(*i, zone);
                if self.elements[*i].noeud.style.defiler {
                    ouvertes.push(*i);
                }
            }
            for z in ouvertes.into_iter().rev() {
                self.barres_de_defilement(z, zone);
            }
            self.marquer(&marques, zone);
            if self.inspecteur {
                self.inspecter(&ordre);
            }
        }
        if !zones.is_empty() {
            self.mesures.images += 1;
            self.mesures.pixels = self.toile.ecrits;
            self.mesures.peinture_us = depart.elapsed().as_micros() as u64;
        }
        zones
    }

    /// Zone que l'élément peut peindre, ombre et focus compris.
    fn etendue(&self, e: &Element) -> Rect {
        if e.noeud.genre == Genre::Dialogue {
            return e.coupe_montree;
        }
        let bord = if e.noeud.style.ombre { 26.0 } else { 4.0 };
        e.montre.agrandi(bord).commun(&e.coupe_montree)
    }

    fn resume(&self, e: &Element, rang: usize) -> u64 {
        let mut h = DefaultHasher::new();
        // Le rang compte : deux éléments superposés peuvent s'échanger.
        let superpose = e.noeud.style.absolu.is_some() || e.noeud.genre == Genre::Dialogue;
        (e.empreinte, if superpose { rang } else { 0 }).hash(&mut h);
        let (r, c) = (e.montre, e.coupe_montree);
        bits(
            &mut h,
            &[r.x, r.y, r.l, r.h, c.x, c.y, c.l, c.h, e.opacite, e.contenu],
        );
        bits(&mut h, &[e.contenu_large]);
        let focus = self.focus == Some(e.id);
        (
            self.presse == Some(e.id),
            focus,
            focus && self.focus_visible,
        )
            .hash(&mut h);
        if let Some(s) = self.etats.get(&e.id) {
            bits(
                &mut h,
                &[
                    s.survol,
                    s.defilement,
                    s.decalage,
                    s.glisse,
                    s.valeur.unwrap_or(0.0),
                ],
            );
            if e.noeud.genre == Genre::Editeur {
                self.resume_editeur(e).hash(&mut h);
            }
            if e.noeud.genre == Genre::Champ {
                (&s.texte, s.curseur, s.ancre).hash(&mut h);
            }
        }
        if self.survole == Some(e.id) && matches!(e.noeud.genre, Genre::Courbe | Genre::Barres) {
            self.point_vise(e).hash(&mut h);
        }
        h.finish()
    }

    fn couleur(&self, nom: &Option<String>, sinon: Couleur) -> Couleur {
        nom.as_ref()
            .and_then(|n| self.theme.couleur(n))
            .unwrap_or(sinon)
    }

    fn element(&mut self, i: usize, zone: &Rect) {
        let e = &self.elements[i];
        let visible = zone.commun(&e.coupe_montree);
        if e.opacite <= 0.0 || self.etendue(e).commun(&visible).vide() {
            return;
        }
        let (r, o, id) = (e.montre, e.opacite, e.id);
        let n = Noeud {
            enfants: Vec::new(),
            ..e.noeud.clone()
        };
        let s = &n.style;
        let etat = self.etats.get(&id).cloned().unwrap_or_default();
        let t = self.theme.clone();
        let rayon = s.rayon.unwrap_or(t.rayon);
        let o = if n.desactive { o * 0.5 } else { o };
        let texte = self.couleur(&s.couleur, t.texte).opacite(o);
        let presse = self.presse == Some(id);
        self.toile.couper(visible);
        if n.genre == Genre::Dialogue {
            let f = self.fenetre();
            self.toile
                .rectangle(f, 0.0, Couleur(0, 0, 0, 120).opacite(o));
            self.toile.ombre(
                r.deplace(0.0, 8.0),
                rayon,
                24.0,
                Couleur(0, 0, 0, 90).opacite(o),
            );
            self.toile
                .rectangle(r, rayon, self.couleur(&s.fond, t.surface).opacite(o));
            self.toile.contour(r, rayon, 1.0, t.bordure.opacite(o));
        } else if !matches!(n.genre, Genre::Bouton | Genre::Champ | Genre::Progression) {
            let clic = n.actions & crate::arbre::CLIC != 0;
            if s.ombre {
                self.toile.ombre(
                    r.deplace(0.0, 3.0),
                    rayon,
                    10.0,
                    Couleur(0, 0, 0, 36).opacite(o),
                );
            }
            if let Some(fond) = s.fond.as_ref().and_then(|f| t.couleur(f)) {
                self.toile.rectangle(r, rayon, fond.opacite(o));
            }
            if clic && etat.survol > 0.0 {
                let force = if presse { 0.14 } else { 0.07 };
                self.toile
                    .rectangle(r, rayon, t.texte.opacite(o * etat.survol * force));
            }
            if s.bordure {
                self.toile.contour(r, rayon, 1.0, t.bordure.opacite(o));
            }
            if s.contour.is_some() {
                let trait_choisi = self.couleur(&s.contour, t.accent);
                // Dehors : sur un bouton coloré, le trait se confondrait avec lui.
                self.toile
                    .contour(r.agrandi(3.0), rayon + 3.0, 2.0, trait_choisi.opacite(o));
            }
        }
        let taille = corps(s);
        let ligne = self.polices.ligne(taille, s.gras).1;
        match n.genre {
            Genre::Texte if n.icone.is_some() => {
                let cote = crate::icones::cote(taille);
                let [_, droite, _, gauche] = s.interieur;
                let x = r.x + gauche + (r.l - gauche - droite - cote) / 2.0;
                let y = r.y + (r.h - cote) / 2.0;
                self.icone(n.icone.unwrap_or_default(), x, y, cote, texte);
            }
            Genre::Texte => {
                let [haut, droite, _, gauche] = s.interieur;
                let place = r.l - gauche - droite;
                let lignes = match s.abreger {
                    true => vec![self.polices.abreger(&n.texte, taille, s.gras, place)],
                    false => self.polices.couper(&n.texte, taille, s.gras, place),
                };
                for (k, l) in lignes.iter().enumerate() {
                    let libre = place - self.polices.largeur(l, taille, s.gras);
                    let x = match s.aligner {
                        Some(crate::arbre::Aligner::Centre) => libre / 2.0,
                        Some(crate::arbre::Aligner::Fin) => libre,
                        _ => 0.0,
                    };
                    let y = r.y + haut + k as f32 * ligne;
                    self.polices.ecrire(
                        &mut self.toile,
                        l,
                        r.x + gauche + x,
                        y,
                        taille,
                        s.gras,
                        texte,
                    );
                }
            }
            Genre::Bouton => {
                let (fond, encre, bord) = match n.variante.as_str() {
                    "principal" => (t.accent, t.sur_accent, None),
                    "danger" => (t.surface, t.danger, Some(t.danger)),
                    "discret" => (Couleur(0, 0, 0, 0), t.texte, None),
                    _ => (t.surface, t.texte, Some(t.bordure)),
                };
                let fond = self.couleur(&s.fond, fond);
                let encre = self.couleur(&s.couleur, encre);
                self.toile.rectangle(r, rayon, fond.opacite(o));
                let force = etat.survol * 0.08 + if presse { 0.08 } else { 0.0 };
                self.toile.rectangle(r, rayon, encre.opacite(o * force));
                if let Some(bord) = bord {
                    self.toile.contour(r, rayon, 1.0, bord.opacite(o));
                }
                let cote = match n.icone.is_some() || n.image.is_some() {
                    true => crate::icones::cote(taille),
                    false => 0.0,
                };
                let devant = match cote > 0.0 && !n.texte.is_empty() {
                    true => cote + ECART,
                    false => cote,
                };
                let place = r.l - 12.0 - devant;
                let mot = self.polices.abreger(&n.texte, taille, s.gras, place);
                let l = self.polices.largeur(&mot, taille, s.gras) + devant;
                let x = match s.aligner {
                    Some(crate::arbre::Aligner::Debut) => r.x + 14.0_f32.min((r.l - l) / 2.0),
                    _ => r.x + (r.l - l) / 2.0,
                };
                if let Some(image) = &n.image {
                    let y = r.y + (r.h - cote) / 2.0;
                    self.toile.image(x, y, cote, image, o);
                } else if let Some(nom) = n.icone {
                    let y = r.y + (r.h - cote) / 2.0;
                    self.icone(nom, x, y, cote, encre.opacite(o));
                }
                let x = x + devant;
                let y = r.y + (r.h - ligne) / 2.0;
                self.polices.ecrire(
                    &mut self.toile,
                    &mot,
                    x,
                    y,
                    taille,
                    s.gras,
                    encre.opacite(o),
                );
            }
            Genre::Editeur => self.peindre_editeur(i, r, o, visible),
            Genre::Champ => self.champ(i, &n, r, o, rayon, &etat, visible),
            Genre::Case => {
                let coche = n.valeur == Valeur::Oui(true);
                let b = Rect::new(r.x, r.y + (r.h - 18.0) / 2.0, 18.0, 18.0);
                let coin = t.rayon.min(5.0);
                let fond = if coche { t.accent } else { t.surface };
                self.toile.rectangle(b, coin, fond.opacite(o));
                if !coche {
                    let bord = t.discret.meler(t.accent, etat.survol);
                    self.toile.contour(b, coin, 1.5, bord.opacite(o));
                } else {
                    let c = t.sur_accent.opacite(o);
                    self.toile
                        .trait_((b.x + 4.5, b.y + 9.5), (b.x + 7.7, b.y + 12.7), 2.0, c);
                    self.toile
                        .trait_((b.x + 7.7, b.y + 12.7), (b.x + 13.5, b.y + 5.8), 2.0, c);
                }
                let y = r.y + (r.h - ligne) / 2.0;
                self.polices.ecrire(
                    &mut self.toile,
                    &n.texte,
                    r.x + 28.0,
                    y,
                    taille,
                    s.gras,
                    texte,
                );
            }
            Genre::Curseur | Genre::Progression => {
                let curseur = n.genre == Genre::Curseur;
                let (a, b) = n.bornes;
                let v = match n.valeur {
                    Valeur::Nombre(v) if curseur => v,
                    _ => etat.valeur.unwrap_or(a),
                };
                let part = ((v - a) / (b - a).max(1e-6)).clamp(0.0, 1.0);
                let marge = if curseur { 9.0 } else { 0.0 };
                let h = if curseur { 4.0 } else { r.h };
                let piste = Rect::new(r.x + marge, r.y + (r.h - h) / 2.0, r.l - 2.0 * marge, h);
                let c = self.couleur(&s.couleur, t.accent).opacite(o);
                self.toile.rectangle(piste, h / 2.0, t.bordure.opacite(o));
                self.toile
                    .rectangle(Rect::new(piste.x, piste.y, piste.l * part, h), h / 2.0, c);
                if curseur {
                    let x = piste.x + piste.l * part;
                    let y = r.y + r.h / 2.0;
                    let g = 8.0 + etat.survol;
                    self.toile
                        .rectangle(Rect::new(x - g, y - g, 2.0 * g, 2.0 * g), g, c);
                    let d = 3.0;
                    let centre = t.surface.opacite(o);
                    self.toile
                        .rectangle(Rect::new(x - d, y - d, 2.0 * d, 2.0 * d), d, centre);
                }
            }
            Genre::Separateur => self.toile.rectangle(r, 0.0, t.bordure.opacite(o)),
            Genre::Courbe | Genre::Barres => self.graphique(i, &n, r, o),
            _ => {}
        }
        if self.focus == Some(id) && self.focus_visible {
            self.toile
                .contour(r.agrandi(3.0), rayon + 3.0, 2.0, t.accent.opacite(o));
        }
    }

    /// Les barres d'une zone qui défile, par-dessus ce qu'elle contient.
    fn barres_de_defilement(&mut self, i: usize, zone: &Rect) {
        let e = &self.elements[i];
        let visible = e.montre.commun(&e.coupe_montree).commun(zone);
        if visible.vide() {
            return;
        }
        let (r, o, contenu, large) = (e.montre, e.opacite, e.contenu, e.contenu_large);
        let (haute, longue) = (e.noeud.style.defiler, e.noeud.style.defiler_large);
        let etat = self.etats.get(&e.id).cloned().unwrap_or_default();
        let couleur = self.theme.discret.opacite(o * 0.6);
        self.toile.couper(visible);
        if haute && contenu > r.h + 0.5 {
            let part = r.h / contenu;
            let h = (r.h * part).max(24.0);
            let y = r.y + (r.h - h) * etat.defilement / (contenu - r.h);
            let b = Rect::new(r.x + r.l - 7.0, y + 2.0, 4.0, h - 4.0);
            self.toile.rectangle(b, 2.0, couleur);
        }
        if longue && large > r.l + 0.5 {
            let l = (r.l * r.l / large).max(24.0);
            let x = r.x + (r.l - l) * etat.decalage / (large - r.l);
            let b = Rect::new(x + 2.0, r.y + r.h - 7.0, l - 4.0, 4.0);
            self.toile.rectangle(b, 2.0, couleur);
        }
    }

    #[allow(clippy::too_many_arguments)]
    fn champ(
        &mut self,
        i: usize,
        n: &Noeud,
        r: Rect,
        o: f32,
        rayon: f32,
        etat: &crate::moteur::Etat,
        visible: Rect,
    ) {
        let t = self.theme.clone();
        let actif = self.focus == Some(self.elements[i].id);
        let erreur = n.variante == "danger";
        self.toile.rectangle(r, rayon, t.surface.opacite(o));
        let bord = match (erreur, actif) {
            (true, _) => t.danger,
            (_, true) => t.accent,
            _ => t.bordure.meler(t.discret, etat.survol),
        };
        self.toile
            .contour(r, rayon, if actif { 2.0 } else { 1.0 }, bord.opacite(o));
        if n.plusieurs {
            let dedans = Rect::new(r.x + 2.0, r.y + 4.0, r.l - 4.0, r.h - 8.0);
            self.toile.couper(visible.commun(&dedans));
            self.peindre_le_champ(i, r, o, etat, actif);
            return self.toile.couper(visible);
        }
        let taille = corps(&n.style);
        let ligne = self.polices.ligne(taille, false).1;
        let y = r.y + (r.h - ligne) / 2.0;
        let dedans = Rect::new(r.x + 9.0, r.y, r.l - 18.0, r.h);
        self.toile.couper(visible.commun(&dedans));
        let texte = self.texte_montre(i);
        if texte.is_empty() {
            let c = t.discret.opacite(o);
            self.polices.ecrire(
                &mut self.toile,
                &n.indication,
                r.x + 10.0,
                y,
                taille,
                false,
                c,
            );
        }
        let gauche = r.x + 10.0 - etat.glisse;
        let place = |p: &crate::police::Polices, k: usize| {
            let avant: String = texte.chars().take(k).collect();
            gauche + p.largeur(&avant, taille, false)
        };
        if actif && etat.curseur != etat.ancre {
            let a = place(&self.polices, etat.curseur.min(etat.ancre));
            let b = place(&self.polices, etat.curseur.max(etat.ancre));
            let c = t.accent.opacite(o * 0.3);
            self.toile.rectangle(Rect::new(a, y, b - a, ligne), 2.0, c);
        }
        self.polices.ecrire(
            &mut self.toile,
            &texte,
            gauche,
            y,
            taille,
            false,
            t.texte.opacite(o),
        );
        if actif {
            let x = place(&self.polices, etat.curseur).round();
            self.toile.rectangle(
                Rect::new(x, y + 1.0, 1.5, ligne - 2.0),
                0.0,
                t.texte.opacite(o),
            );
        }
        self.toile.couper(visible);
    }

    /// Zone où un graphique trace ses points.
    fn trace(r: Rect) -> Rect {
        Rect::new(
            r.x + 46.0,
            r.y + 18.0,
            (r.l - 54.0).max(1.0),
            (r.h - 44.0).max(1.0),
        )
    }

    /// Point d'un graphique le plus proche de la souris.
    fn point_vise(&self, e: &Element) -> Option<usize> {
        let nombre = e.noeud.points.len();
        let z = Self::trace(e.montre);
        let x = self.souris.0 - z.x;
        if nombre == 0 || self.survole != Some(e.id) || x < -8.0 || x > z.l + 8.0 {
            return None;
        }
        let k = match e.noeud.genre {
            Genre::Barres => (x / z.l * nombre as f32).floor(),
            _ => (x / z.l * (nombre.max(2) - 1) as f32).round(),
        };
        Some((k.max(0.0) as usize).min(nombre - 1))
    }

    fn graphique(&mut self, i: usize, n: &Noeud, r: Rect, o: f32) {
        let t = self.theme.clone();
        let vise = self.point_vise(&self.elements[i]);
        let z = Self::trace(r);
        let c = self.couleur(&n.style.couleur, t.accent).opacite(o);
        let discret = t.discret.opacite(o);
        if n.points.is_empty() {
            self.polices.ecrire(
                &mut self.toile,
                "Aucune donnée",
                z.x,
                z.y,
                12.0,
                false,
                discret,
            );
            return;
        }
        let barres = n.genre == Genre::Barres;
        let min = n.points.iter().copied().fold(f32::MAX, f32::min);
        let max = n.points.iter().copied().fold(f32::MIN, f32::max);
        // Une barre se compare à zéro : son axe le montre toujours.
        let (min, max) = if barres {
            (min.min(0.0), max.max(0.0))
        } else {
            (min, max)
        };
        let (bas, pas, rangs) = graduer(min, if max > min { max } else { min + 1.0 });
        let haut = bas + pas * rangs as f32;
        let y = |v: f32| z.y + z.h * (haut - v) / (haut - bas);
        for k in 0..=rangs {
            let v = bas + pas * k as f32;
            let fil = Rect::new(z.x, y(v).round(), z.l, 1.0);
            self.toile.rectangle(fil, 0.0, t.bordure.opacite(o * 0.7));
            let mot = nombre_axe(v);
            let l = self.polices.largeur(&mot, 11.0, false);
            self.polices.ecrire(
                &mut self.toile,
                &mot,
                z.x - 8.0 - l,
                y(v) - 7.5,
                11.0,
                false,
                discret,
            );
        }
        let quantite = n.points.len();
        let case = z.l / quantite as f32;
        let x = |k: usize| match barres {
            true => z.x + case * (k as f32 + 0.5),
            false => z.x + z.l * k as f32 / (quantite.max(2) - 1) as f32,
        };
        // Les étiquettes se suivent sans se toucher.
        let mut libre = f32::MIN;
        for (k, mot) in n.etiquettes.iter().take(quantite).enumerate() {
            let l = self.polices.largeur(mot, 11.0, false);
            let gauche = (x(k) - l / 2.0).clamp(r.x, (r.x + r.l - l).max(r.x));
            if gauche > libre {
                self.polices.ecrire(
                    &mut self.toile,
                    mot,
                    gauche,
                    z.y + z.h + 7.0,
                    11.0,
                    false,
                    discret,
                );
                libre = gauche + l + 8.0;
            }
        }
        if barres {
            let l = (case * 0.62).clamp(2.0, 56.0);
            for (k, v) in n.points.iter().enumerate() {
                let (a, b) = (y(v.max(0.0)), y(v.min(0.0)));
                let force = if vise.is_none_or(|vu| vu == k) {
                    1.0
                } else {
                    0.45
                };
                let barre = Rect::new(x(k) - l / 2.0, a, l, (b - a).max(1.0));
                self.toile.rectangle(
                    barre,
                    t.rayon.min(3.0),
                    c.opacite(c.3 as f32 / 255.0 * force),
                );
            }
        } else {
            for k in 1..quantite {
                let (a, b) = (n.points[k - 1], n.points[k]);
                self.toile.trait_((x(k - 1), y(a)), (x(k), y(b)), 2.0, c);
            }
        }
        if let Some(k) = vise {
            let v = n.points[k];
            if !barres {
                let fil = Rect::new(x(k).round(), z.y, 1.0, z.h);
                self.toile.rectangle(fil, 0.0, t.discret.opacite(o * 0.6));
                self.toile
                    .rectangle(Rect::new(x(k) - 4.5, y(v) - 4.5, 9.0, 9.0), 4.5, c);
            }
            let mut mot = nombre(v);
            if let Some(nom) = n.etiquettes.get(k) {
                mot = format!("{nom} : {mot}");
            }
            let l = self.polices.largeur(&mot, 12.0, true) + 16.0;
            let gauche = (x(k) - l / 2.0).clamp(r.x, (r.x + r.l - l).max(r.x));
            let bulle = Rect::new(gauche, (y(v.max(0.0)) - 32.0).max(r.y), l, 24.0);
            self.toile
                .rectangle(bulle, t.rayon.min(6.0), t.texte.opacite(o));
            let encre = t.surface.opacite(o);
            self.polices.ecrire(
                &mut self.toile,
                &mot,
                gauche + 8.0,
                bulle.y + 4.0,
                12.0,
                true,
                encre,
            );
        }
    }

    /// Montre l'élément sous la souris : son contour, son genre et sa taille.
    fn inspecter(&mut self, ordre: &[usize]) {
        let f = self.fenetre();
        self.toile.couper(f);
        let (x, y) = self.souris;
        let vise = ordre.iter().rev().find(|i| {
            let e = &self.elements[**i];
            e.montre.contient(x, y) && e.coupe_montree.contient(x, y)
        });
        for i in ordre {
            let r = self.elements[*i].montre;
            self.toile
                .contour(r, 0.0, 1.0, self.theme.accent.opacite(0.25));
        }
        let Some(i) = vise else { return };
        let e = &self.elements[*i];
        let r = e.montre;
        let cle = e
            .noeud
            .cle
            .as_ref()
            .map(|c| format!(" « {c} »"))
            .unwrap_or_default();
        let mot = format!(
            "{}{cle}  {} × {}  en {}, {}",
            e.noeud.genre.nom(),
            r.l,
            r.h,
            r.x,
            r.y
        );
        self.toile
            .rectangle(r, 0.0, self.theme.accent.opacite(0.15));
        self.toile.contour(r, 0.0, 2.0, self.theme.accent);
        let l = self.polices.largeur(&mot, 12.0, true) + 16.0;
        let haut = if r.y > 26.0 {
            r.y - 26.0
        } else {
            (r.y + r.h + 2.0).min(f.h - 24.0)
        };
        let b = Rect::new(r.x.min(f.l - l).max(0.0), haut, l, 24.0);
        self.toile.rectangle(b, 3.0, self.theme.texte);
        let encre = self.theme.fond;
        self.polices.ecrire(
            &mut self.toile,
            &mot,
            b.x + 8.0,
            b.y + 4.0,
            12.0,
            true,
            encre,
        );
    }
}

fn nombre_axe(v: f32) -> String {
    nombre(if v.abs() < 1e-6 { 0.0 } else { v })
}

/// Réunit les zones qui se touchent, puis tout s'il en reste trop.
fn reunir(zones: Vec<Rect>, fenetre: &Rect) -> Vec<Rect> {
    let mut finales: Vec<Rect> = Vec::new();
    for zone in zones {
        let mut zone = zone.commun(fenetre);
        if zone.vide() {
            continue;
        }
        while let Some(k) = finales.iter().position(|z| !z.commun(&zone).vide()) {
            zone = zone.union(&finales.swap_remove(k));
        }
        finales.push(zone);
    }
    if finales.len() > ZONES_MAX {
        let tout = finales.iter().fold(Rect::default(), |a, b| a.union(b));
        finales = vec![tout];
    }
    finales
}
