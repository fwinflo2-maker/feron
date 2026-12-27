//! État d'une interface : identités, focus, saisie, animations.

use crate::arbre::{self, Genre, Noeud};
use crate::disposition::Disposition;
use crate::police::Polices;
use crate::theme::Theme;
use crate::toile::{Rect, Toile};
use std::collections::{HashMap, HashSet};
use std::hash::{BuildHasherDefault, DefaultHasher, Hash, Hasher};

/// Un numéro d'élément est déjà un résumé : il sert tel quel.
#[derive(Default)]
pub struct TelQuel(u64);

impl Hasher for TelQuel {
    fn finish(&self) -> u64 {
        self.0
    }
    fn write(&mut self, octets: &[u8]) {
        for o in octets {
            self.0 = self.0.rotate_left(8) ^ u64::from(*o);
        }
    }
    fn write_u64(&mut self, n: u64) {
        self.0 = n;
    }
}

pub type ParId<T> = HashMap<u64, T, BuildHasherDefault<TelQuel>>;

#[derive(Debug, Clone, PartialEq, Default)]
pub enum Valeur {
    #[default]
    Rien,
    Oui(bool),
    Nombre(f32),
    Texte(String),
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Touche {
    Tab,
    Entree,
    Echap,
    Espace,
    Gauche,
    Droite,
    Haut,
    Bas,
    Debut,
    Fin,
    PageHaut,
    PageBas,
    Retour,
    Suppr,
    Fonction(u8),
    Lettre(char),
}

/// Ce que la fenêtre transmet.
#[derive(Debug, Clone, PartialEq)]
pub enum Entree {
    Souris(f32, f32),
    Bas(f32, f32),
    Haut(f32, f32),
    /// Position, puis nombre de crans vers le bas.
    Molette(f32, f32, f32),
    /// La même, de gauche à droite.
    MoletteLarge(f32, f32, f32),
    Parti,
    Touche {
        touche: Touche,
        maj: bool,
        ctrl: bool,
    },
    Lettre(char),
    Coller(String),
    Redimension(usize, usize, f32),
    Fermer,
    /// Gestes d'une aide technique, qui désigne un élément par son numéro.
    Activer(u64),
    Viser(u64),
    Fixer(u64, Valeur),
}

#[derive(Debug, Clone, PartialEq)]
pub enum Action {
    Clic,
    Changement,
    Validation,
    Fermeture,
    /// Une zone montre une autre partie de son contenu.
    Defilement,
    /// Le curseur d'un éditeur a changé de place.
    Curseur,
    /// Clic sur un numéro de ligne d'un éditeur ; la valeur est la ligne.
    Marge,
    /// Un élément déplacé à la souris arrive ici.
    Depot(crate::depot::Place),
    /// Un élément posé librement ici, à cette distance du bord gauche et du
    /// haut.
    Pose(f32, f32),
    /// Largeur et hauteur données à la souris ; sans valeur, elle n'a pas
    /// changé. Si un élément posé librement a changé de place, la valeur du
    /// geste est « gauche haut ».
    Taille(Option<arbre::Taille>, Option<arbre::Taille>),
    /// Une touche que rien n'a retenue, comme « ctrl+s ».
    Raccourci(String),
    Fermer,
}

/// Ce que le programme doit savoir. `noeud` est le rang de l'élément dans la
/// description, parents d'abord ; il est absent pour la fenêtre elle-même.
#[derive(Debug, Clone, PartialEq)]
pub struct Sortie {
    pub noeud: Option<usize>,
    pub action: Action,
    pub valeur: Valeur,
}

pub struct Element {
    pub noeud: Noeud,
    pub id: u64,
    pub parent: Option<usize>,
    pub enfants: Vec<usize>,
    pub rect: Rect,
    pub coupe: Rect,
    /// Hauteur du contenu d'une zone qui défile.
    pub contenu: f32,
    /// Sa largeur, si la zone défile aussi de gauche à droite.
    pub contenu_large: f32,
    /// Place montrée pendant une animation, et opacité avec celle des parents.
    pub montre: Rect,
    pub coupe_montree: Rect,
    pub opacite: f32,
    /// Résumé de ce que la description change à l'image.
    pub empreinte: u64,
}

/// Ce qui survit d'une description à la suivante.
#[derive(Default, Clone)]
pub struct Etat {
    pub defilement: f32,
    /// Le même, de gauche à droite.
    pub decalage: f32,
    pub texte: String,
    pub curseur: usize,
    pub ancre: usize,
    pub glisse: f32,
    /// De 0 à 1.
    pub survol: f32,
    /// Valeur montrée par une barre de progression.
    pub valeur: Option<f32>,
    place: Option<Rect>,
    depart: (f32, f32),
    debut: f64,
    pub apparu: f64,
    /// Défilement et hauteur visible déjà dits au programme.
    dit: Option<(f32, f32)>,
}

/// Travail fait pour la dernière image.
#[derive(Debug, Clone, Copy, Default)]
pub struct Mesures {
    pub elements: usize,
    pub disposition_us: u64,
    pub peinture_us: u64,
    pub pixels: usize,
    pub images: u64,
}

pub struct Moteur {
    pub elements: Vec<Element>,
    pub etats: ParId<Etat>,
    /// Textes des éditeurs, par clé. Ils restent quand l'éditeur disparaît.
    pub documents: HashMap<String, crate::editeur::Document>,
    pub polices: Polices,
    pub theme: Theme,
    pub toile: Toile,
    pub survole: Option<u64>,
    pub presse: Option<u64>,
    pub focus: Option<u64>,
    pub prise: Option<crate::depot::Prise>,
    pub(crate) marques: Vec<crate::depot::Marque>,
    /// Le focus vient du clavier : il faut le montrer.
    pub focus_visible: bool,
    pub souris: (f32, f32),
    pub inspecteur: bool,
    /// F12 appartient au programme, et non à l'inspecteur.
    pub f12_libre: bool,
    /// Les animations sont remplacées par leur résultat.
    pub calme: bool,
    pub mesures: Mesures,
    /// Texte à placer dans le presse-papiers du système.
    pub copie: Option<String>,
    pub(crate) images: ParId<(Rect, u64)>,
    pub(crate) icones: HashMap<(usize, usize), crate::icones::Images>,
    /// Heure où la souris est arrivée sur l'élément survolé.
    pub(crate) survole_depuis: f64,
    /// Séparateur tenu : son numéro, sa valeur et la place de la souris au départ.
    pub(crate) poignee: Option<(u64, f32, f32)>,
    /// Bord d'un élément tenu par la souris, puis l'heure du dernier clic sur
    /// un bord.
    pub(crate) etirement: Option<crate::etirer::Etirement>,
    pub(crate) clic_de_bord: Option<(u64, f64)>,
    pub(crate) heure: f64,
    pub(crate) tout: bool,
    pub(crate) anime: bool,
}

pub(crate) const DUREE_SURVOL: f64 = 110.0;
const DUREE_APPARITION: f64 = 160.0;

fn adoucir(t: f32) -> f32 {
    1.0 - (1.0 - t).powi(3)
}

impl Moteur {
    pub fn nouveau(
        largeur: usize,
        hauteur: usize,
        echelle: f32,
        theme: Theme,
    ) -> Result<Self, String> {
        Ok(Self {
            elements: Vec::new(),
            etats: ParId::default(),
            documents: HashMap::new(),
            polices: Polices::du_systeme()?,
            theme,
            toile: Toile::nouvelle(largeur, hauteur, echelle),
            survole: None,
            presse: None,
            focus: None,
            prise: None,
            marques: Vec::new(),
            focus_visible: false,
            souris: (-1.0, -1.0),
            inspecteur: false,
            f12_libre: false,
            calme: false,
            mesures: Mesures::default(),
            copie: None,
            images: ParId::default(),
            icones: HashMap::new(),
            survole_depuis: 0.0,
            poignee: None,
            etirement: None,
            clic_de_bord: None,
            heure: 0.0,
            tout: true,
            anime: false,
        })
    }

    pub fn fenetre(&self) -> Rect {
        let e = self.toile.echelle;
        Rect::new(
            0.0,
            0.0,
            self.toile.largeur as f32 / e,
            self.toile.hauteur as f32 / e,
        )
    }

    pub fn changer_theme(&mut self, theme: Theme) {
        if self.theme != theme {
            self.theme = theme;
            self.tout = true;
        }
    }

    /// Remplace la description. L'état des éléments qui restent est gardé.
    pub fn montrer(&mut self, racine: Noeud) {
        self.elements.clear();
        self.ajouter(racine, None, 0, 0);
        let vivants: HashSet<u64, BuildHasherDefault<TelQuel>> =
            self.elements.iter().map(|e| e.id).collect();
        self.etats.retain(|id, _| vivants.contains(id));
        for cible in [&mut self.survole, &mut self.presse, &mut self.focus] {
            if cible.is_some_and(|id| !vivants.contains(&id)) {
                *cible = None;
            }
        }
        self.prise = self.prise.filter(|p| vivants.contains(&p.id));
        self.poignee = self.poignee.filter(|p| vivants.contains(&p.0));
        if (self.etirement.as_ref()).is_some_and(|e| !vivants.contains(&e.id)) {
            self.etirement = None;
        }
        // Une description qui arrive pendant le geste ne l'interrompt pas.
        self.imposer_la_taille();
        for e in &self.elements {
            let nouveau = !self.etats.contains_key(&e.id);
            let etat = self.etats.entry(e.id).or_default();
            if nouveau {
                etat.apparu = self.heure;
            }
            if let (Genre::Champ, Valeur::Texte(t)) = (e.noeud.genre, &e.noeud.valeur) {
                if *t != etat.texte {
                    etat.texte.clone_from(t);
                    let fin = t.chars().count();
                    (etat.curseur, etat.ancre) = match nouveau {
                        true => (fin, fin),
                        false => (etat.curseur.min(fin), etat.ancre.min(fin)),
                    };
                }
            }
        }
        self.accorder_les_documents();
        // Un dialogue prend le focus, puis le rend.
        if let Some(d) = self.dialogue() {
            if !self
                .focus
                .and_then(|f| self.rang(f))
                .is_some_and(|f| self.dans(f, d))
            {
                self.focus = self.focusables().first().map(|i| self.elements[*i].id);
            }
        }
        self.disposer();
    }

    fn ajouter(&mut self, mut noeud: Noeud, parent: Option<usize>, id_parent: u64, rang: usize) {
        let mut h = DefaultHasher::new();
        (id_parent, noeud.genre).hash(&mut h);
        match &noeud.cle {
            Some(cle) => cle.hash(&mut h),
            None => rang.hash(&mut h),
        }
        let id = h.finish();
        let enfants = std::mem::take(&mut noeud.enfants);
        let i = self.elements.len();
        let fige = noeud.fige || noeud.inerte;
        let empreinte = crate::peinture::empreinte(&noeud);
        self.elements.push(Element {
            noeud,
            id,
            parent,
            enfants: Vec::with_capacity(enfants.len()),
            rect: Rect::default(),
            coupe: Rect::default(),
            contenu: 0.0,
            contenu_large: 0.0,
            montre: Rect::default(),
            coupe_montree: Rect::default(),
            opacite: 1.0,
            empreinte,
        });
        for (rang, mut enfant) in enfants.into_iter().enumerate() {
            enfant.inerte = fige;
            let e = self.elements.len();
            self.elements[i].enfants.push(e);
            self.ajouter(enfant, Some(i), id, rang);
        }
    }

    pub fn disposer(&mut self) {
        if self.elements.is_empty() {
            return;
        }
        let depart = std::time::Instant::now();
        let f = self.fenetre();
        let nombre = self.elements.len();
        let leve = self.vol_de().zip(self.prise);
        let mut d = Disposition {
            elements: &mut self.elements,
            polices: &self.polices,
            etats: &mut self.etats,
            memoire: vec![Vec::new(); nombre],
        };
        d.placer(0, f, f, f);
        if let Some(((pris, _), prise)) = leve {
            d.alleger(pris, prise.depart.0, f);
        }
        // Un élément animé qui change de place part de celle qu'il montrait.
        for e in &self.elements {
            let etat = self.etats.entry(e.id).or_default();
            let anime = e.noeud.style.animer > 0.0 && !self.calme;
            if let (true, Some(avant)) = (anime, etat.place) {
                if (avant.x, avant.y) != (e.rect.x, e.rect.y) {
                    let reste = Self::reste(etat, e.noeud.style.animer, self.heure);
                    etat.depart = (
                        avant.x + etat.depart.0 * reste - e.rect.x,
                        avant.y + etat.depart.1 * reste - e.rect.y,
                    );
                    etat.debut = self.heure;
                }
            }
            etat.place = Some(e.rect);
        }
        self.mesures.elements = self.elements.len();
        self.mesures.disposition_us = depart.elapsed().as_micros() as u64;
        self.avancer(self.heure);
    }

    fn reste(etat: &Etat, duree: f32, heure: f64) -> f32 {
        let t = ((heure - etat.debut) as f32 / duree.max(1.0)).clamp(0.0, 1.0);
        1.0 - adoucir(t)
    }

    /// Met les animations à l'heure donnée, en millisecondes. Vrai tant qu'il
    /// en reste une en cours.
    pub fn avancer(&mut self, heure: f64) -> bool {
        let passe = (heure - self.heure).max(0.0);
        let ecoule = (passe / DUREE_SURVOL) as f32;
        self.heure = heure;
        let avance = passe > 0.0 && self.suivre_le_vol(passe as f32);
        self.anime = avance;
        let vol = self.vol().map(|v| (v.pris, v.page, v.ecart));
        for i in 0..self.elements.len() {
            // L'élément tenu suit la souris, avec ce qu'il contient, et sans
            // sortir de la page.
            let emporte = vol
                .filter(|v| self.dans(i, v.0))
                .map(|(pris, page, ecart)| {
                    let page = self.elements[page].coupe_montree;
                    (if i == pris { ecart } else { (0.0, 0.0) }, i == pris, page)
                });
            let (dx, dy, opacite) = match self.elements[i].parent {
                Some(p) => {
                    let p = &self.elements[p];
                    (p.montre.x - p.rect.x, p.montre.y - p.rect.y, p.opacite)
                }
                None => (0.0, 0.0, 1.0),
            };
            let e = &mut self.elements[i];
            let etat = self.etats.entry(e.id).or_default();
            let duree = e.noeud.style.animer;
            let mut propre = (0.0, 0.0);
            if duree > 0.0 && !self.calme && etat.depart != (0.0, 0.0) {
                let reste = Self::reste(etat, duree, heure);
                propre = (etat.depart.0 * reste, etat.depart.1 * reste);
                match reste > 0.0 {
                    true => self.anime = true,
                    false => etat.depart = (0.0, 0.0),
                }
            }
            let mut o = e.noeud.style.opacite.unwrap_or(1.0);
            // La première image est complète ; seul ce qui arrive ensuite
            // apparaît peu à peu.
            let entre = duree > 0.0 || e.noeud.genre == Genre::Dialogue;
            if entre && !self.calme && etat.apparu > 0.0 {
                let duree = if duree > 0.0 {
                    duree as f64
                } else {
                    DUREE_APPARITION
                };
                let t = ((heure - etat.apparu) / duree).clamp(0.0, 1.0) as f32;
                self.anime |= t < 1.0;
                o *= adoucir(t);
            }
            let racine = e.noeud.genre == Genre::Dialogue;
            let (dx, dy) = if racine { (0.0, 0.0) } else { (dx, dy) };
            e.montre = e.rect.deplace(dx + propre.0, dy + propre.1);
            e.coupe_montree = e.coupe.deplace(dx, dy);
            if let Some((ecart, pris, page)) = emporte {
                e.montre = e.montre.deplace(ecart.0, ecart.1);
                e.coupe_montree = match pris {
                    true => page,
                    false => e.coupe_montree.commun(&page),
                };
            }
            e.opacite = opacite * o;
            let but = f32::from(self.survole == Some(e.id));
            if etat.survol != but {
                let pas = if self.calme { 1.0 } else { ecoule };
                etat.survol = match but > etat.survol {
                    true => (etat.survol + pas).min(but),
                    false => (etat.survol - pas).max(but),
                };
                self.anime |= etat.survol != but;
            }
            if let (Genre::Progression, Valeur::Nombre(v)) = (e.noeud.genre, &e.noeud.valeur) {
                let avant = *etat.valeur.get_or_insert(*v);
                let ecart = v - avant;
                let pas = if self.calme {
                    1.0
                } else {
                    (ecoule * 0.6).min(1.0)
                };
                let fini = ecart.abs() < 0.002 * (e.noeud.bornes.1 - e.noeud.bornes.0).abs();
                etat.valeur = Some(if fini { *v } else { avant + ecart * pas });
                self.anime |= !fini;
            }
        }
        self.anime |= self.bulle_attendue();
        self.anime
    }

    /// Règle l'heure sans faire avancer les animations d'un coup : après une
    /// longue attente, un survol commence à l'instant présent.
    pub fn heure_de(&mut self, heure: f64) {
        self.heure = heure;
    }

    pub fn heure(&self) -> f64 {
        self.heure
    }

    pub fn inspecter_ou_non(&mut self, montrer: bool) {
        self.inspecteur = montrer;
        self.tout = true;
    }

    pub fn anime(&self) -> bool {
        self.anime
    }

    pub fn rang(&self, id: u64) -> Option<usize> {
        self.elements.iter().position(|e| e.id == id)
    }

    pub fn dans(&self, mut i: usize, ancetre: usize) -> bool {
        loop {
            if i == ancetre {
                return true;
            }
            match self.elements[i].parent {
                Some(p) => i = p,
                None => return false,
            }
        }
    }

    /// Le dialogue ouvert, s'il y en a un : le dernier décrit.
    pub fn dialogue(&self) -> Option<usize> {
        self.elements
            .iter()
            .rposition(|e| e.noeud.genre == Genre::Dialogue)
    }

    /// Ordre de peinture : les parents, puis les enfants, puis ce qui a sa
    /// propre place, puis les dialogues.
    pub fn ordre(&self) -> Vec<usize> {
        // Un élément qui suit la souris passe devant les autres.
        let tenu = self.vol_de().map(|(pris, _)| pris);
        fn suivre(
            m: &Moteur,
            i: usize,
            tenu: Option<usize>,
            sortie: &mut Vec<usize>,
            dialogues: &mut Vec<usize>,
        ) {
            sortie.push(i);
            let e = &m.elements[i];
            for absolu in [false, true] {
                for k in &e.enfants {
                    let n = &m.elements[*k].noeud;
                    if n.style.absolu.is_some() != absolu || tenu == Some(*k) {
                        continue;
                    }
                    match n.genre {
                        Genre::Dialogue => dialogues.push(*k),
                        _ => suivre(m, *k, tenu, sortie, dialogues),
                    }
                }
            }
        }
        let mut sortie = Vec::with_capacity(self.elements.len());
        let mut dialogues = Vec::new();
        if !self.elements.is_empty() {
            suivre(self, 0, tenu, &mut sortie, &mut dialogues);
        }
        if let Some(i) = tenu {
            suivre(self, i, None, &mut sortie, &mut dialogues);
        }
        let mut k = 0;
        while k < dialogues.len() {
            let d = dialogues[k];
            suivre(self, d, tenu, &mut sortie, &mut dialogues);
            k += 1;
        }
        sortie
    }

    fn agit(n: &Noeud) -> bool {
        let saisie = matches!(
            n.genre,
            Genre::Bouton | Genre::Champ | Genre::Editeur | Genre::Case | Genre::Curseur
        );
        !n.desactive && !n.inerte && (saisie || n.actions & arbre::CLIC != 0)
    }

    pub fn focusables(&self) -> Vec<usize> {
        let d = self.dialogue();
        (0..self.elements.len())
            .filter(|i| Self::agit(&self.elements[*i].noeud) && d.is_none_or(|d| self.dans(*i, d)))
            .collect()
    }

    /// Élément visible sous un point, le plus haut d'abord.
    pub(crate) fn sous(
        &self,
        x: f32,
        y: f32,
        convient: impl Fn(&Element) -> bool,
    ) -> Option<usize> {
        let d = self.dialogue();
        self.ordre().into_iter().rev().find(|i| {
            let e = &self.elements[*i];
            e.montre.contient(x, y)
                && e.coupe_montree.contient(x, y)
                && d.is_none_or(|d| self.dans(*i, d))
                && convient(e)
        })
    }

    pub fn recevoir(&mut self, entree: Entree) -> Vec<Sortie> {
        let mut sorties = Vec::new();
        match entree {
            Entree::Souris(x, y) => {
                self.souris = (x, y);
                if self.suivre_le_bord(x, y) {
                    self.survole = None;
                    return sorties;
                }
                if self.tirer_la_poignee(x, y, &mut sorties) {
                    return sorties;
                }
                if self.tirer(x, y) {
                    self.survole = None;
                    self.avancer(self.heure);
                    self.anime = true;
                    return sorties;
                }
                if let Some(i) = self.presse.and_then(|id| self.rang(id)) {
                    self.glisser(i, x, y, &mut sorties);
                }
                self.survoler();
            }
            Entree::Parti => {
                self.souris = (-1.0, -1.0);
                self.survoler();
            }
            Entree::Bas(x, y) => {
                self.souris = (x, y);
                self.survoler();
                self.survole_depuis = f64::INFINITY;
                if self.prendre_un_bord(x, y) || self.prendre_la_poignee(x, y) {
                    return sorties;
                }
                self.focus_visible = false;
                let vise = self.sous(x, y, |e| Self::agit(&e.noeud));
                self.focus = vise.map(|i| self.elements[i].id);
                self.presse = self.focus;
                if let Some(i) = vise {
                    if self.elements[i].noeud.genre == Genre::Champ {
                        let place = self.lettre_sous(i, x, y);
                        let etat = self.etat(i);
                        (etat.curseur, etat.ancre) = (place, place);
                    }
                    if self.elements[i].noeud.genre == Genre::Editeur {
                        self.appuyer(i, x, y, &mut sorties);
                        return sorties;
                    }
                    self.glisser(i, x, y, &mut sorties);
                }
                self.prendre(x, y);
            }
            Entree::Haut(x, y) => {
                if self.lacher_le_bord(&mut sorties) || self.poignee.take().is_some() {
                    self.survoler();
                    return sorties;
                }
                if self.lacher(x, y, &mut sorties) {
                    self.survoler();
                    return sorties;
                }
                let vise = self.sous(x, y, |e| Self::agit(&e.noeud));
                let presse = self.presse.take().and_then(|id| self.rang(id));
                if let (Some(i), true) = (vise, vise == presse) {
                    self.activer(i, &mut sorties);
                }
            }
            Entree::Molette(x, y, crans) => {
                if self.rouler(x, y, crans) {
                    return sorties;
                }
                let cible = self.sous(x, y, |e| {
                    let defile = self.etats.get(&e.id).map_or(0.0, |s| s.defilement);
                    let trop = e.contenu - e.rect.h;
                    e.noeud.style.defiler
                        && trop > 0.5
                        && if crans > 0.0 {
                            defile < trop - 0.5
                        } else {
                            defile > 0.5
                        }
                });
                if let Some(i) = cible {
                    self.defiler_de(i, 0.0, crans * 60.0);
                    self.survoler();
                }
            }
            Entree::MoletteLarge(x, y, crans) => {
                let cible = self.sous(x, y, |e| {
                    e.noeud.style.defiler_large && e.contenu_large > e.rect.l + 0.5
                });
                if let Some(i) = cible {
                    self.defiler_de(i, crans * 60.0, 0.0);
                    self.survoler();
                }
            }
            Entree::Touche { touche, maj, ctrl } => self.touche(touche, maj, ctrl, &mut sorties),
            Entree::Lettre(c) if !c.is_control() => self.ecrire(&c.to_string(), &mut sorties),
            Entree::Lettre(_) => {}
            Entree::Coller(t) => {
                if let Some(i) = self.editeur_actif() {
                    self.saisir(i, &t, &mut sorties);
                    return sorties;
                }
                let lignes = self
                    .champ_actif()
                    .is_some_and(|i| self.elements[i].noeud.plusieurs);
                let propre: String = t
                    .replace("\r\n", "\n")
                    .chars()
                    .map(|c| match c {
                        '\n' if lignes => c,
                        c if c.is_control() => ' ',
                        c => c,
                    })
                    .collect();
                self.ecrire(&propre, &mut sorties);
            }
            Entree::Redimension(l, h, echelle) => {
                if (l, h, echelle) != (self.toile.largeur, self.toile.hauteur, self.toile.echelle) {
                    self.toile = Toile::nouvelle(l, h, echelle);
                    self.tout = true;
                    // La fenêtre bouge : rien ne doit traîner derrière.
                    self.etats.values_mut().for_each(|e| e.place = None);
                    self.disposer();
                }
            }
            Entree::Fermer => sorties.push(Sortie {
                noeud: None,
                action: Action::Fermer,
                valeur: Valeur::Rien,
            }),
            Entree::Activer(id) => {
                if let Some(i) = self.agissant(id) {
                    self.donner_focus(i);
                    self.activer(i, &mut sorties);
                }
            }
            Entree::Viser(id) => {
                if let Some(i) = self.agissant(id) {
                    self.donner_focus(i);
                }
            }
            Entree::Fixer(id, valeur) => {
                if let Some(i) = self.agissant(id) {
                    match (self.elements[i].noeud.genre, valeur) {
                        (Genre::Champ, Valeur::Texte(t)) => {
                            self.donner_focus(i);
                            self.ecrire(&t, &mut sorties);
                        }
                        (Genre::Editeur, Valeur::Texte(t)) => {
                            self.touche_d_editeur(
                                i,
                                Touche::Lettre('a'),
                                false,
                                true,
                                &mut sorties,
                            );
                            self.saisir(i, &t, &mut sorties);
                        }
                        (Genre::Curseur, Valeur::Nombre(v)) => self.regler(i, v, &mut sorties),
                        _ => {}
                    }
                }
            }
        }
        self.dire_les_defilements(&mut sorties);
        sorties
    }

    /// Un élément sur lequel on peut agir en ce moment.
    fn agissant(&self, id: u64) -> Option<usize> {
        let i = self.rang(id)?;
        let permis = self.dialogue().is_none_or(|d| self.dans(i, d));
        (permis && Self::agit(&self.elements[i].noeud)).then_some(i)
    }

    /// Dit quelle partie d'une longue liste est visible, si elle a changé.
    pub fn dire_les_defilements(&mut self, sorties: &mut Vec<Sortie>) {
        for i in 0..self.elements.len() {
            let e = &self.elements[i];
            if e.noeud.actions & arbre::DEFILEMENT == 0 {
                continue;
            }
            let hauteur = e.rect.h;
            let etat = self.etat(i);
            let vu = (etat.defilement, hauteur);
            if etat.dit != Some(vu) {
                etat.dit = Some(vu);
                let valeur = Valeur::Texte(format!("{} {}", vu.0, vu.1));
                self.demander(i, Action::Defilement, valeur, sorties);
            }
        }
    }

    pub(crate) fn etat(&mut self, i: usize) -> &mut Etat {
        self.etats.entry(self.elements[i].id).or_default()
    }

    fn survoler(&mut self) {
        let (x, y) = self.souris;
        let vise = self.poignee_sous(x, y).or_else(|| {
            self.sous(x, y, |e| {
                Self::agit(&e.noeud) || matches!(e.noeud.genre, Genre::Courbe | Genre::Barres)
            })
        });
        let vise = vise.map(|i| self.elements[i].id);
        if self.survole != vise {
            self.survole = vise;
            self.survole_depuis = self.heure;
        }
        self.avancer(self.heure);
        // Le changement de couleur demande des images de plus.
        self.anime = true;
    }

    pub(crate) fn demander(
        &self,
        i: usize,
        action: Action,
        valeur: Valeur,
        sorties: &mut Vec<Sortie>,
    ) {
        let bit = match action {
            Action::Clic => arbre::CLIC,
            Action::Changement => arbre::CHANGEMENT,
            Action::Validation => arbre::VALIDATION,
            Action::Defilement => arbre::DEFILEMENT,
            Action::Curseur => arbre::CURSEUR,
            Action::Marge => arbre::MARGE,
            _ => arbre::FERMETURE,
        };
        if self.elements[i].noeud.actions & bit != 0 {
            sorties.push(Sortie {
                noeud: Some(i),
                action,
                valeur,
            });
        }
    }

    fn activer(&mut self, i: usize, sorties: &mut Vec<Sortie>) {
        let n = &self.elements[i].noeud;
        if n.genre == Genre::Case {
            let coche = n.valeur == Valeur::Oui(true);
            return self.demander(i, Action::Changement, Valeur::Oui(!coche), sorties);
        }
        self.demander(i, Action::Clic, Valeur::Rien, sorties);
    }

    fn glisser(&mut self, i: usize, x: f32, y: f32, sorties: &mut Vec<Sortie>) {
        match self.elements[i].noeud.genre {
            Genre::Champ => {
                let place = self.lettre_sous(i, x, y);
                self.etat(i).curseur = place;
                self.suivre_curseur(i);
            }
            Genre::Editeur => self.etirer(i, x, y, sorties),
            Genre::Curseur => {
                let e = &self.elements[i];
                let part = ((x - e.montre.x - 9.0) / (e.montre.l - 18.0).max(1.0)).clamp(0.0, 1.0);
                let (a, b) = e.noeud.bornes;
                self.regler(i, a + part * (b - a), sorties);
            }
            _ => {}
        }
    }

    pub(crate) fn regler(&mut self, i: usize, v: f32, sorties: &mut Vec<Sortie>) {
        let n = &mut self.elements[i].noeud;
        let (a, b) = n.bornes;
        let v = match n.pas > 0.0 {
            true => a + ((v - a) / n.pas).round() * n.pas,
            false => v,
        };
        let v = v.clamp(a.min(b), b.max(a));
        if n.valeur != Valeur::Nombre(v) {
            n.valeur = Valeur::Nombre(v);
            self.elements[i].empreinte = crate::peinture::empreinte(&self.elements[i].noeud);
            self.demander(i, Action::Changement, Valeur::Nombre(v), sorties);
        }
    }

    /// Texte tel qu'il est montré : un champ secret ne montre que des points.
    pub fn texte_montre(&self, i: usize) -> String {
        let e = &self.elements[i];
        if let (Genre::Editeur, Some(d)) = (e.noeud.genre, self.document(i)) {
            return d.texte();
        }
        let texte = self.etats.get(&e.id).map_or("", |s| &s.texte);
        match e.noeud.secret {
            true => "•".repeat(texte.chars().count()),
            false => texte.to_string(),
        }
    }

    fn lettre_sous(&self, i: usize, x: f32, y: f32) -> usize {
        let e = &self.elements[i];
        if e.noeud.plusieurs {
            return self.lettre_du_champ(i, x, y);
        }
        let taille = crate::disposition::corps(&e.noeud.style);
        let glisse = self.etats.get(&e.id).map_or(0.0, |s| s.glisse);
        let mut reste = x - e.montre.x - 10.0 + glisse;
        let texte = self.texte_montre(i);
        for (rang, c) in texte.chars().enumerate() {
            let a = self.polices.avance(c, taille, false);
            if reste < a / 2.0 {
                return rang;
            }
            reste -= a;
        }
        texte.chars().count()
    }

    fn champ_actif(&self) -> Option<usize> {
        let i = self.focus.and_then(|f| self.rang(f))?;
        (self.elements[i].noeud.genre == Genre::Champ).then_some(i)
    }

    /// Remplace la sélection, ou insère à la place du curseur.
    fn ecrire(&mut self, ajout: &str, sorties: &mut Vec<Sortie>) {
        if let Some(i) = self.editeur_actif() {
            return self.saisir(i, ajout, sorties);
        }
        let Some(i) = self.champ_actif() else { return };
        let s = self.etat(i);
        let (a, b) = (s.curseur.min(s.ancre), s.curseur.max(s.ancre));
        let avant: String = s.texte.chars().take(a).collect();
        let apres: String = s.texte.chars().skip(b).collect();
        s.texte = avant + ajout + &apres;
        s.curseur = a + ajout.chars().count();
        s.ancre = s.curseur;
        if self.elements[i].noeud.plusieurs {
            self.disposer();
        }
        self.suivre_curseur(i);
        let texte = self.etat(i).texte.clone();
        self.demander(i, Action::Changement, Valeur::Texte(texte), sorties);
    }

    /// Fait glisser le texte d'un champ pour garder le curseur visible.
    fn suivre_curseur(&mut self, i: usize) {
        if self.elements[i].noeud.plusieurs {
            return self.suivre_la_ligne(i);
        }
        let taille = crate::disposition::corps(&self.elements[i].noeud.style);
        let texte = self.texte_montre(i);
        let place = (self.elements[i].rect.l - 20.0).max(0.0);
        let curseur = self.etat(i).curseur;
        let avant: String = texte.chars().take(curseur).collect();
        let x = self.polices.largeur(&avant, taille, false);
        let total = self.polices.largeur(&texte, taille, false);
        let s = self.etat(i);
        s.glisse = s
            .glisse
            .clamp((x - place).max(0.0), x)
            .min((total - place + 2.0).max(0.0));
    }

    fn touche(&mut self, t: Touche, maj: bool, ctrl: bool, sorties: &mut Vec<Sortie>) {
        if t == Touche::Fonction(12) && !self.f12_libre {
            self.inspecteur = !self.inspecteur;
            self.tout = true;
            return;
        }
        if t == Touche::Echap && self.renoncer_a_etirer() {
            return;
        }
        if t == Touche::Echap && self.prise.take().is_some_and(|p| p.tire) {
            self.disposer();
            self.anime = true;
            return;
        }
        if self.touche_de_terminal(t, maj, ctrl, sorties) {
            return;
        }
        if let Some(i) = self.editeur_actif() {
            if self.touche_d_editeur(i, t, maj, ctrl, sorties) {
                return;
            }
        }
        if t == Touche::Tab {
            let tous = self.focusables();
            if tous.is_empty() {
                return;
            }
            let ici = self
                .focus
                .and_then(|f| tous.iter().position(|i| self.elements[*i].id == f));
            let suivant = match (ici, maj) {
                (Some(k), false) => (k + 1) % tous.len(),
                (Some(k), true) => (k + tous.len() - 1) % tous.len(),
                (None, false) => 0,
                (None, true) => tous.len() - 1,
            };
            return self.donner_focus(tous[suivant]);
        }
        if let Some(i) = self.champ_actif() {
            // Une liste accompagne ce champ : les flèches la parcourent.
            let liste = self.elements[i]
                .noeud
                .editeur
                .as_ref()
                .is_some_and(|e| e.liste);
            if let (true, Touche::Haut | Touche::Bas) = (liste, t) {
                let nom = if t == Touche::Haut { "haut" } else { "bas" };
                return sorties.push(Sortie {
                    noeud: None,
                    action: Action::Raccourci(nom.into()),
                    valeur: Valeur::Rien,
                });
            }
            if self.touche_de_champ(i, t, maj, ctrl, sorties) {
                return;
            }
        } else if let Some(i) = self.focus.and_then(|f| self.rang(f)) {
            let n = &self.elements[i].noeud;
            // Un élément posé librement se pousse point par point.
            let libre = n.deplacable.is_some() && n.style.absolu.is_some();
            let cote = match t {
                Touche::Gauche => "gauche",
                Touche::Droite => "droite",
                Touche::Haut => "haut",
                Touche::Bas => "bas",
                _ => "",
            };
            if libre && !ctrl && !cote.is_empty() && self.page_libre(i).is_some() {
                let maj = if maj { "maj+" } else { "" };
                return sorties.push(Sortie {
                    noeud: None,
                    action: Action::Raccourci(format!("pousser {maj}{cote}")),
                    valeur: Valeur::Rien,
                });
            }
            match (n.genre, t) {
                (Genre::Curseur, Touche::Gauche | Touche::Droite | Touche::Haut | Touche::Bas) => {
                    let sens = if matches!(t, Touche::Droite | Touche::Haut) {
                        1.0
                    } else {
                        -1.0
                    };
                    let (Valeur::Nombre(v), pas) = (&n.valeur, n.pas) else {
                        return;
                    };
                    let v = v + sens
                        * if pas > 0.0 {
                            pas
                        } else {
                            (n.bornes.1 - n.bornes.0) / 20.0
                        };
                    self.focus_visible = true;
                    return self.regler(i, v, sorties);
                }
                (Genre::Editeur, _) => {}
                (_, Touche::Entree | Touche::Espace) if !ctrl => {
                    self.focus_visible = true;
                    return self.activer(i, sorties);
                }
                _ => {}
            }
        }
        if let (Touche::Echap, Some(d)) = (t, self.dialogue()) {
            return self.demander(d, Action::Fermeture, Valeur::Rien, sorties);
        }
        let page = self.fenetre().h * 0.8;
        let pas = match t {
            Touche::Bas => 40.0,
            Touche::Haut => -40.0,
            Touche::PageBas => page,
            Touche::PageHaut => -page,
            Touche::Debut => -1e9,
            Touche::Fin => 1e9,
            _ => 0.0,
        };
        if pas != 0.0 && !ctrl {
            // La plus grande zone qui défile, sauf si le focus est dans une autre.
            let zones = |i: &usize| {
                self.elements[*i].noeud.style.defiler
                    && self.elements[*i].contenu > self.elements[*i].rect.h
            };
            let ici = self.focus.and_then(|f| self.rang(f));
            let proche = ici.and_then(|i| (0..=i).rev().filter(zones).find(|z| self.dans(i, *z)));
            let aire = |i: &usize| (self.elements[*i].rect.l * self.elements[*i].rect.h) as i64;
            if let Some(z) =
                proche.or_else(|| (0..self.elements.len()).filter(zones).max_by_key(aire))
            {
                self.etat(z).defilement += pas;
                self.disposer();
            }
            return;
        }
        let nom = match t {
            Touche::Lettre(c) if ctrl => c.to_lowercase().to_string(),
            Touche::Fonction(n) => format!("f{n}"),
            Touche::Echap => "échap".into(),
            Touche::Entree if ctrl => "entrée".into(),
            Touche::Espace if ctrl => "espace".into(),
            Touche::Suppr => "suppr".into(),
            _ => return,
        };
        let nom = format!(
            "{}{}{nom}",
            if ctrl { "ctrl+" } else { "" },
            if maj { "maj+" } else { "" }
        );
        sorties.push(Sortie {
            noeud: None,
            action: Action::Raccourci(nom),
            valeur: Valeur::Rien,
        });
    }

    pub fn donner_focus(&mut self, i: usize) {
        self.focus = Some(self.elements[i].id);
        self.focus_visible = true;
        if self.elements[i].noeud.genre == Genre::Champ {
            let s = self.etat(i);
            (s.ancre, s.curseur) = (0, s.texte.chars().count());
            self.suivre_curseur(i);
        }
        self.amener(i);
    }

    /// La zone qui défile et porte cette clé.
    fn zone(&self, cle: &str) -> Option<usize> {
        let ici = |e: &Element| e.noeud.style.defiler && e.noeud.cle.as_deref() == Some(cle);
        self.elements.iter().position(ici)
    }

    /// Vrai si la fin de cette zone est visible, ou presque.
    pub fn a_la_fin(&self, cle: &str) -> bool {
        self.zone(cle).is_none_or(|i| {
            let e = &self.elements[i];
            let haut = self.etats.get(&e.id).map_or(0.0, |s| s.defilement);
            haut + e.rect.h + 40.0 >= e.contenu
        })
    }

    pub fn defiler_a_la_fin(&mut self, cle: &str) {
        if let Some(i) = self.zone(cle) {
            self.etat(i).defilement = 1e9;
            self.disposer();
        }
    }

    /// Fait défiler chaque zone autour d'un élément jusqu'à le montrer.
    pub fn amener(&mut self, i: usize) {
        let mut parent = self.elements[i].parent;
        while let Some(p) = parent {
            if self.elements[p].noeud.style.defiler {
                let (r, z) = (self.elements[i].rect, self.elements[p].rect);
                let bas = (r.y + r.h + 12.0 - z.y - z.h).max(0.0);
                let haut = (z.y + 12.0 - r.y).max(0.0);
                self.etat(p).defilement += if haut > 0.0 { -haut } else { bas };
                self.disposer();
            }
            parent = self.elements[p].parent;
        }
    }

    /// Vrai si le champ a retenu la touche.
    fn touche_de_champ(
        &mut self,
        i: usize,
        t: Touche,
        maj: bool,
        ctrl: bool,
        sorties: &mut Vec<Sortie>,
    ) -> bool {
        let secret = self.elements[i].noeud.secret;
        let vers = match (self.elements[i].noeud.plusieurs, t) {
            (true, Touche::Entree) if maj => {
                self.ecrire("\n", sorties);
                return true;
            }
            (true, Touche::Haut) => Some(self.lettre_voisine(i, -1)),
            (true, Touche::Bas) => Some(self.lettre_voisine(i, 1)),
            (true, Touche::Debut) if !ctrl => Some(self.bout_de_ligne(i, false)),
            (true, Touche::Fin) if !ctrl => Some(self.bout_de_ligne(i, true)),
            _ => None,
        };
        let s = self.etat(i);
        let lettres: Vec<char> = s.texte.chars().collect();
        let choisi = s.curseur != s.ancre;
        let (a, b) = (s.curseur.min(s.ancre), s.curseur.max(s.ancre));
        let mot = |sens: i32| {
            let lettre = |k: usize| lettres.get(k).is_some_and(|c| c.is_alphanumeric());
            let mut k = s.curseur;
            if sens < 0 {
                while k > 0 && !lettre(k - 1) {
                    k -= 1;
                }
                while k > 0 && lettre(k - 1) {
                    k -= 1;
                }
            } else {
                while k < lettres.len() && lettre(k) {
                    k += 1;
                }
                while k < lettres.len() && !lettre(k) {
                    k += 1;
                }
            }
            k
        };
        let place = match t {
            _ if vers.is_some() => vers.unwrap_or(0),
            Touche::Gauche if ctrl => mot(-1),
            Touche::Droite if ctrl => mot(1),
            Touche::Gauche if choisi && !maj => a,
            Touche::Droite if choisi && !maj => b,
            Touche::Gauche => s.curseur.saturating_sub(1),
            Touche::Droite => (s.curseur + 1).min(lettres.len()),
            Touche::Debut => 0,
            Touche::Fin => lettres.len(),
            Touche::Retour | Touche::Suppr => {
                if !choisi {
                    s.ancre = match (t, ctrl) {
                        (Touche::Retour, true) => mot(-1),
                        (Touche::Retour, false) => s.curseur.saturating_sub(1),
                        (_, true) => mot(1),
                        (_, false) => (s.curseur + 1).min(lettres.len()),
                    };
                }
                if s.ancre != s.curseur {
                    self.ecrire("", sorties);
                }
                return true;
            }
            Touche::Entree => {
                let texte = Valeur::Texte(s.texte.clone());
                self.demander(i, Action::Validation, texte, sorties);
                return true;
            }
            Touche::Espace => return true,
            Touche::Lettre('a') if ctrl => {
                (s.ancre, s.curseur) = (0, lettres.len());
                return true;
            }
            Touche::Lettre('c' | 'x') if ctrl => {
                // Un secret ne quitte pas son champ.
                if choisi && !secret {
                    self.copie = Some(lettres[a..b].iter().collect());
                    if t == Touche::Lettre('x') {
                        self.ecrire("", sorties);
                    }
                }
                return true;
            }
            _ => return false,
        };
        s.curseur = place;
        if !maj {
            s.ancre = place;
        }
        self.suivre_curseur(i);
        true
    }

    /// Rôle d'un élément pour une aide technique ; rien s'il ne sert qu'à la
    /// mise en page.
    pub fn role(&self, i: usize) -> Option<&'static str> {
        let n = &self.elements[i].noeud;
        if n.muet || n.inerte {
            return None;
        }
        Some(match n.genre {
            Genre::Texte if n.style.taille.is_some_and(|t| t >= 20.0) => "titre",
            Genre::Texte => "texte",
            Genre::Bouton => "bouton",
            Genre::Champ | Genre::Editeur => "champ de texte",
            Genre::Case => "case à cocher",
            Genre::Curseur => "curseur",
            Genre::Progression => "progression",
            Genre::Courbe | Genre::Barres => "graphique",
            Genre::Dialogue => "dialogue",
            _ if n.actions & arbre::CLIC != 0 => "bouton",
            _ if !n.nom.is_empty() => "groupe",
            _ => return None,
        })
    }

    pub fn nom(&self, i: usize) -> String {
        let n = &self.elements[i].noeud;
        let noms = [&n.nom, &n.texte, &n.indication];
        if let Some(nom) = noms.into_iter().find(|t| !t.is_empty()) {
            return nom.clone();
        }
        // Un dialogue ou une ligne active sans nom porte son premier texte.
        if matches!(n.genre, Genre::Dialogue) || n.actions & arbre::CLIC != 0 {
            let dedans = (i + 1..self.elements.len()).take_while(|k| self.dans(*k, i));
            let mut textes = dedans.map(|k| &self.elements[k].noeud.texte);
            return textes.find(|t| !t.is_empty()).cloned().unwrap_or_default();
        }
        String::new()
    }

    /// Les nombres d'un graphique, en toutes lettres.
    pub fn details(&self, i: usize) -> String {
        let n = &self.elements[i].noeud;
        let points = n.points.iter().enumerate().take(60);
        let lignes: Vec<String> = points
            .map(|(k, v)| match n.etiquettes.get(k) {
                Some(nom) => format!("{nom} : {v}"),
                None => v.to_string(),
            })
            .collect();
        lignes.join(" ; ").replace('.', ",")
    }

    pub fn actionnable(&self, i: usize) -> bool {
        Self::agit(&self.elements[i].noeud)
    }

    /// Éléments qu'une aide technique parcourt ; un dialogue cache le reste.
    pub fn lisibles(&self) -> Vec<usize> {
        let d = self.dialogue();
        (0..self.elements.len())
            .filter(|i| self.role(*i).is_some() && d.is_none_or(|d| self.dans(*i, d)))
            .collect()
    }

    /// Ce qu'une aide technique lirait : profondeur, rôle, nom et état.
    pub fn accessibilite(&self) -> Vec<(usize, &'static str, String, String)> {
        let mut lignes = Vec::new();
        for (i, e) in self.elements.iter().enumerate() {
            let n = &e.noeud;
            let Some(role) = self.role(i) else { continue };
            let mut etat = match (&n.valeur, n.genre) {
                (Valeur::Oui(true), _) => "cochée".into(),
                (Valeur::Oui(false), _) => "non cochée".into(),
                (Valeur::Nombre(v), _) => v.to_string(),
                (Valeur::Texte(_), Genre::Champ) if n.secret => "masqué".into(),
                (Valeur::Texte(t), Genre::Champ) => t.clone(),
                _ => String::new(),
            };
            if n.desactive {
                etat.push_str(" (inactif)");
            }
            if self.focus == Some(e.id) {
                etat.push_str(" (focus)");
            }
            let mut profondeur = 0;
            let mut p = e.parent;
            while let Some(i) = p {
                profondeur += 1;
                p = self.elements[i].parent;
            }
            lignes.push((profondeur, role, self.nom(i), etat.trim().to_string()));
        }
        lignes
    }
}
