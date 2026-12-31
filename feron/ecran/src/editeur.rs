//! Texte de plusieurs lignes, pour écrire un programme : curseur, sélection,
//! annulation, retrait automatique et couleurs.
//!
//! Le moteur garde un [`Document`] par clé d'élément. Il survit quand l'éditeur
//! quitte l'écran : revenir à un fichier retrouve la place et l'annulation.

use crate::arbre::Genre;
use crate::moteur::{Action, Element, Moteur, Sortie, Touche, Valeur};
use crate::toile::Rect;
use std::collections::BTreeSet;
use std::rc::Rc;

/// Rang de la ligne et de la lettre, à partir de zéro.
pub type Place = (usize, usize);

/// Rôle d'un morceau de texte ; le thème choisit sa couleur.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Encre {
    Mot,
    Texte,
    Nombre,
    Commentaire,
    /// Nom de ce qu'on appelle ou définit.
    Appel,
    Faute,
}

/// Pour chaque ligne : début, fin et rôle des morceaux colorés.
pub type Couleurs = Vec<Vec<(usize, usize, Encre)>>;

/// Ce qu'un éditeur montre en plus de son texte.
#[derive(Clone, Default)]
pub struct Editeur {
    pub colorer: Option<fn(&str) -> Couleurs>,
    /// Place et longueur de ce qu'il faut souligner.
    pub fautes: Vec<(Place, usize)>,
    /// Lignes marquées d'un point d'arrêt.
    pub points: Vec<usize>,
    /// Ligne où un programme est arrêté.
    pub arret: Option<usize>,
    /// Se lit et se copie, sans se modifier ; sans numéros de ligne.
    pub lecture: bool,
    /// Une liste est ouverte sous le curseur : les flèches, Entrée, Tab et
    /// Échap lui reviennent, comme des raccourcis.
    pub liste: bool,
    /// Le texte entier, en tout petit, sur le bord droit.
    pub miniature: bool,
    /// Un terminal : les touches vont au programme, sous la forme qu'il attend.
    pub terminal: bool,
    /// Couleurs données avec le texte, au lieu d'être trouvées.
    pub couleurs: Option<Rc<Couleurs>>,
    /// Curseur que montre un terminal.
    pub curseur: Option<Place>,
    /// Lignes sur fond de couleur : ajoutées (vrai) ou retirées.
    pub teintes: Vec<(usize, bool)>,
    /// Lignes marquées d'un trait dans la marge : elles ont changé.
    pub marques: Vec<usize>,
    /// Texte proposé à cette place, pas encore écrit. Tab et Échap reviennent
    /// alors au programme, comme des raccourcis.
    pub fantome: Option<(Place, String)>,
}

type Resume<'a> = (
    &'a Vec<(Place, usize)>,
    &'a Vec<usize>,
    Option<usize>,
    bool,
    bool,
    bool,
    bool,
    &'a Option<Rc<Couleurs>>,
    Option<Place>,
    (
        &'a Vec<(usize, bool)>,
        &'a Vec<usize>,
        &'a Option<(Place, String)>,
    ),
);

impl Editeur {
    fn resume(&self) -> Resume<'_> {
        (
            &self.fautes,
            &self.points,
            self.arret,
            self.lecture,
            self.liste,
            self.miniature,
            self.terminal,
            &self.couleurs,
            self.curseur,
            (&self.teintes, &self.marques, &self.fantome),
        )
    }
}

impl std::fmt::Debug for Editeur {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_tuple("Editeur").field(&self.resume()).finish()
    }
}

/// La fonction de couleur ne change pas en cours de route : elle ne compte pas.
impl PartialEq for Editeur {
    fn eq(&self, autre: &Self) -> bool {
        self.resume() == autre.resume()
    }
}

impl std::hash::Hash for Editeur {
    fn hash<H: std::hash::Hasher>(&self, h: &mut H) {
        self.resume().hash(h);
    }
}

pub const RETRAIT: usize = 4;
const ANNULATIONS: usize = 2000;
const BARRE: f32 = 12.0;
/// Largeur de la miniature, et hauteur d'une de ses lignes.
const MINIATURE: f32 = 86.0;
const PAS_MINI: f32 = 2.0;
/// À gauche du texte : fin des numéros, trait des lignes changées, chevron.
const APRES_NUMEROS: f32 = 28.0;
const TRAIT: f32 = 24.0;
const CHEVRON: f32 = 18.0;

/// Ce que la souris tient sur le bord droit.
#[derive(Default, Clone, Copy, PartialEq)]
enum Bord {
    #[default]
    Rien,
    Barre,
    Miniature,
}

#[derive(Clone, Copy)]
struct Crochet {
    colonne: usize,
    profondeur: usize,
    /// L'autre parenthèse de la paire ; sans elle, c'est une faute.
    paire: Option<Place>,
}

/// Titres de blocs gardés en haut, au plus.
const TITRES: usize = 3;

struct Geste {
    debut: Place,
    retire: String,
    ajoute: String,
    avant: (Place, Place),
    /// Les gestes d'un même numéro s'annulent ensemble ; zéro reste seul.
    groupe: u64,
}

#[derive(Default)]
pub struct Document {
    lignes: Vec<Vec<char>>,
    pub curseur: Place,
    pub ancre: Place,
    /// Colonne que les flèches Haut et Bas essaient de garder.
    voulue: Option<usize>,
    /// Partie montrée, en points.
    pub haut: f32,
    pub gauche: f32,
    passe: Vec<Geste>,
    futur: Vec<Geste>,
    /// La lettre suivante rejoint le geste précédent.
    ecrit: bool,
    pub version: u64,
    couleurs: Couleurs,
    /// Les autres curseurs, et le début de leur choix ; le principal est à part.
    autres: Vec<(Place, Place)>,
    /// Numéro du geste en cours à plusieurs curseurs ; zéro sinon.
    groupe: u64,
    groupes: u64,
    /// Pour chaque ligne : place, profondeur et vis-à-vis de ses parenthèses.
    crochets: Vec<Vec<Crochet>>,
    coloree: Option<u64>,
    clic: (f64, Place),
    barre: Bord,
    /// Après Échap, Tab quitte l'éditeur au lieu d'écrire.
    sortir: bool,
    /// Premières lignes des blocs repliés.
    plis: BTreeSet<usize>,
    /// Lignes montrées, dans l'ordre ; vide quand rien n'est replié.
    montrees: Vec<usize>,
    /// Change à chaque pli, pour repeindre.
    pliage: u64,
}

/// Place de la fin d'un texte posé à `debut`.
fn fin_de(debut: Place, texte: &str) -> Place {
    match texte.rsplit_once('\n') {
        Some((avant, reste)) => (
            debut.0 + 1 + avant.matches('\n').count(),
            reste.chars().count(),
        ),
        None => (debut.0, debut.1 + texte.chars().count()),
    }
}

impl Document {
    pub fn nouveau(texte: &str) -> Self {
        Self {
            lignes: texte.split('\n').map(|l| l.chars().collect()).collect(),
            ..Self::default()
        }
    }

    pub fn texte(&self) -> String {
        let mut t = String::new();
        for (i, l) in self.lignes.iter().enumerate() {
            if i > 0 {
                t.push('\n');
            }
            t.extend(l);
        }
        t
    }

    pub fn nombre_de_lignes(&self) -> usize {
        self.lignes.len()
    }

    /// Donne ses couleurs au texte, et relie ses parenthèses. Celles d'un texte
    /// entre guillemets ou d'un commentaire ne comptent pas.
    fn colorier(&mut self, couleurs: Couleurs) {
        let mut crochets: Vec<Vec<Crochet>> = vec![Vec::new(); self.lignes.len()];
        let mut ouverts: Vec<(char, Place, usize)> = Vec::new();
        // Sans couleurs, rien ne dit où commence un texte.
        let lignes = if couleurs.is_empty() {
            &[]
        } else {
            &self.lignes[..]
        };
        for (l, ligne) in lignes.iter().enumerate() {
            let muets = couleurs.get(l).map(Vec::as_slice).unwrap_or_default();
            for (c, lettre) in ligne.iter().enumerate() {
                if !"()[]{}".contains(*lettre) {
                    continue;
                }
                let muet = |m: &&(usize, usize, Encre)| {
                    (m.0..m.1).contains(&c) && matches!(m.2, Encre::Texte | Encre::Commentaire)
                };
                if muets.iter().find(muet).is_some() {
                    continue;
                }
                let mut un = Crochet {
                    colonne: c,
                    profondeur: ouverts.len(),
                    paire: None,
                };
                if let Some(i) = "([{".find(*lettre) {
                    let fin = [')', ']', '}'][i];
                    ouverts.push((fin, (l, c), crochets[l].len()));
                } else if let Some((_, debut, rang)) = ouverts.pop_if(|o| o.0 == *lettre) {
                    un.profondeur = ouverts.len();
                    un.paire = Some(debut);
                    crochets[debut.0][rang].paire = Some((l, c));
                }
                crochets[l].push(un);
            }
        }
        (self.couleurs, self.crochets) = (couleurs, crochets);
    }

    /// La paire de parenthèses que touche le curseur.
    fn paire(&self) -> Option<(Place, Place)> {
        let (l, c) = self.curseur;
        let ici = self.crochets.get(l)?;
        let trouver = |c: usize| ici.iter().find(|k| k.colonne == c);
        let k = c.checked_sub(1).and_then(trouver).or_else(|| trouver(c))?;
        Some(((l, k.colonne), k.paire?))
    }

    /// Les titres des blocs où se trouve une ligne, du plus large au plus étroit.
    fn titres(&self, l: usize) -> Vec<usize> {
        let retrait = |l: &Vec<char>| {
            let vides = l.iter().take_while(|c| **c == ' ').count();
            (vides < l.len()).then_some(vides)
        };
        let reste = self.lignes.get(l..).unwrap_or_default();
        let mut place = reste.iter().take(100).find_map(retrait).unwrap_or(0);
        let mut titres = Vec::new();
        // Une limite : ceci se calcule à chaque image.
        for i in (l.saturating_sub(3000)..l).rev() {
            if place == 0 {
                break;
            }
            if let Some(v) = retrait(&self.lignes[i]).filter(|v| *v < place) {
                // La fin d'un appel écrit sur plusieurs lignes n'est pas un
                // titre : le sien est plus haut, au même retrait.
                if matches!(self.lignes[i].get(v), Some(')' | ']' | '}')) {
                    place = v + 1;
                } else {
                    place = v;
                    titres.push(i);
                }
            }
        }
        titres.reverse();
        titres.truncate(TITRES);
        titres
    }

    /// Retrait d'une ligne et rang de sa première lettre ; rien si elle est vide.
    fn retrait(&self, l: usize) -> Option<(usize, usize)> {
        let ligne = self.lignes.get(l)?;
        let c = ligne.iter().position(|c| !matches!(c, ' ' | '\t'))?;
        Some((self.cases((l, c)), c))
    }

    /// Une ligne qui commence par une parenthèse fermante finit ce qui la précède.
    fn ferme(&self, l: usize, c: usize) -> bool {
        matches!(self.lignes[l].get(c), Some(')' | ']' | '}'))
    }

    /// Dernière ligne du bloc qu'une ligne ouvre : ce qui la suit, plus en retrait.
    fn bloc(&self, l: usize) -> Option<usize> {
        let (tete, c) = self.retrait(l)?;
        if self.ferme(l, c) {
            return None;
        }
        let mut fin = None;
        for i in l + 1..self.lignes.len() {
            let Some((v, c)) = self.retrait(i) else {
                continue;
            };
            // « ): » après des arguments sur plusieurs lignes ne finit pas le bloc.
            if v > tete || (v == tete && fin.is_some() && self.ferme(i, c)) {
                fin = Some(i);
            } else {
                break;
            }
        }
        fin
    }

    /// À appeler quand les plis ou les lignes changent.
    fn accorder_les_plis(&mut self) {
        self.pliage += 1;
        self.montrees.clear();
        let mut plis = std::mem::take(&mut self.plis);
        plis.retain(|l| self.bloc(*l).is_some());
        self.plis = plis;
        if self.plis.is_empty() {
            return;
        }
        let mut l = 0;
        while l < self.lignes.len() {
            self.montrees.push(l);
            let pli = self.plis.contains(&l).then(|| self.bloc(l)).flatten();
            l = pli.unwrap_or(l) + 1;
        }
    }

    /// Rang à l'écran d'une ligne ; une ligne cachée a celui du bloc replié.
    fn rangee(&self, l: usize) -> usize {
        match self.montrees.is_empty() {
            true => l,
            false => self.montrees.partition_point(|m| *m <= l).saturating_sub(1),
        }
    }

    fn ligne_de(&self, rangee: usize) -> usize {
        match self.montrees.is_empty() {
            true => rangee.min(self.lignes.len() - 1),
            false => self.montrees[rangee.min(self.montrees.len() - 1)],
        }
    }

    fn nombre_de_rangees(&self) -> usize {
        match self.montrees.is_empty() {
            true => self.lignes.len(),
            false => self.montrees.len(),
        }
    }

    fn cachee(&self, l: usize) -> bool {
        self.ligne_de(self.rangee(l)) != l
    }

    /// Un curseur ne reste jamais dans un bloc replié : le bloc se rouvre.
    fn sortir_des_plis(&mut self) {
        if self.plis.is_empty() {
            return;
        }
        let mut places = vec![self.curseur.0, self.ancre.0];
        places.extend(self.autres.iter().flat_map(|(c, a)| [c.0, a.0]));
        let mut ouverts = false;
        for l in places {
            while self.cachee(l) {
                let tete = self.ligne_de(self.rangee(l));
                self.plis.remove(&tete);
                self.accorder_les_plis();
                ouverts = true;
            }
        }
        if ouverts {
            self.ecrit = false;
        }
    }

    /// Replie le bloc qu'ouvre cette ligne, ou le déplie. Un curseur qui s'y
    /// trouvait va au bout de la ligne qui reste.
    fn basculer(&mut self, l: usize) {
        if !self.plis.remove(&l) {
            let Some(fin) = self.bloc(l) else { return };
            self.plis.insert(l);
            let dedans = |p: Place| (l + 1..=fin).contains(&p.0);
            if dedans(self.curseur) || dedans(self.ancre) {
                self.curseur = (l, self.lignes[l].len());
                self.ancre = self.curseur;
            }
            self.autres.clear();
        }
        self.ecrit = false;
        self.accorder_les_plis();
    }

    /// Replie le bloc où se trouve le curseur, ou déplie celui de sa ligne.
    pub fn replier(&mut self) {
        let l = self.curseur.0;
        let autour = |i: &usize| self.bloc(*i).is_some_and(|fin| fin >= l);
        if let Some(l) = (0..=l).rev().find(autour) {
            self.basculer(l);
        }
    }

    pub fn tout_replier(&mut self) {
        self.plis = (0..self.lignes.len()).collect();
        self.accorder_les_plis();
        self.autres.clear();
        let l = self.curseur.0;
        if self.cachee(l) || self.cachee(self.ancre.0) {
            let l = self.ligne_de(self.rangee(l));
            self.curseur = (l, self.lignes[l].len());
            self.ancre = self.curseur;
        }
        self.ecrit = false;
    }

    pub fn tout_deplier(&mut self) {
        self.plis.clear();
        self.accorder_les_plis();
    }

    /// Premières lignes des blocs repliés.
    pub fn lignes_repliees(&self) -> Vec<usize> {
        self.plis.iter().copied().collect()
    }

    /// Replie les blocs qu'ouvrent ces lignes ; une ligne sans bloc est ignorée.
    pub fn replier_les_lignes(&mut self, lignes: impl IntoIterator<Item = usize>) {
        self.plis = lignes.into_iter().collect();
        self.ecrit = false;
        self.accorder_les_plis();
        self.sortir_des_plis();
    }

    /// Combien de blocs sont repliés.
    pub fn plis(&self) -> usize {
        self.plis.len()
    }

    fn borner(&self, (l, c): Place) -> Place {
        let l = l.min(self.lignes.len().saturating_sub(1));
        (l, c.min(self.lignes[l].len()))
    }

    fn fin_au_plus(&self, p: Place) -> Place {
        match p.0 < self.lignes.len() {
            true => self.borner(p),
            false => self.borner((p.0, usize::MAX)),
        }
    }

    pub fn choix(&self) -> (Place, Place) {
        (self.curseur.min(self.ancre), self.curseur.max(self.ancre))
    }

    pub fn extrait(&self, a: Place, b: Place) -> String {
        if a.0 == b.0 {
            return self.lignes[a.0][a.1..b.1].iter().collect();
        }
        let mut t: String = self.lignes[a.0][a.1..].iter().collect();
        for l in &self.lignes[a.0 + 1..b.0] {
            t.push('\n');
            t.extend(l);
        }
        t.push('\n');
        t.extend(&self.lignes[b.0][..b.1]);
        t
    }

    /// Échange une partie du texte, sans rien noter.
    fn poser(&mut self, a: Place, b: Place, ajout: &str) {
        // Une ligne coupée avant sa première lettre emporte son pli avec elle.
        let avant = |p: Place| self.retrait(p.0).is_some_and(|(_, c)| p.1 <= c);
        let (debut_efface, fin_entiere) = (avant(a), avant(b));
        let suite = self.lignes[b.0].split_off(b.1);
        self.lignes[a.0].truncate(a.1);
        self.lignes.drain(a.0 + 1..=b.0.max(a.0));
        let mut morceaux = ajout.split('\n');
        self.lignes[a.0].extend(morceaux.next().unwrap_or("").chars());
        let neuves: Vec<Vec<char>> = morceaux.map(|m| m.chars().collect()).collect();
        let derniere = a.0 + neuves.len();
        self.lignes.splice(a.0 + 1..a.0 + 1, neuves);
        self.lignes[derniere].extend(suite);
        self.version += 1;
        if self.plis.is_empty() {
            return;
        }
        let pareil = derniere == b.0;
        let suivre = |l: &usize| match *l {
            l if l == b.0 && fin_entiere => Some(derniere),
            l if l > b.0 => Some(l - b.0 + derniere),
            l if l < a.0 || pareil => Some(l),
            l if l == a.0 && (a.0 == b.0 || !debut_efface) => Some(l),
            _ => None,
        };
        self.plis = self.plis.iter().filter_map(suivre).collect();
        self.accorder_les_plis();
    }

    /// Échange une partie du texte ; le geste peut s'annuler. Une place au-delà
    /// de la fin, comme les serveurs de langage en donnent, vaut la fin.
    pub fn remplacer(&mut self, a: Place, b: Place, ajout: &str) {
        let a = self.fin_au_plus(a);
        let b = self.fin_au_plus(b).max(a);
        if a == b && ajout.is_empty() {
            return;
        }
        let retire = self.extrait(a, b);
        let avant = (self.curseur, self.ancre);
        self.poser(a, b, ajout);
        let lettre = retire.is_empty() && ajout.chars().count() == 1 && ajout != "\n";
        let suite = self.passe.last_mut().filter(|g| {
            self.ecrit && lettre && !ajout.starts_with(' ') && fin_de(g.debut, &g.ajoute) == a
        });
        match suite {
            Some(g) => g.ajoute.push_str(ajout),
            None => {
                self.passe.push(Geste {
                    debut: a,
                    retire,
                    ajoute: ajout.into(),
                    avant,
                    groupe: self.groupe,
                });
                if self.passe.len() > ANNULATIONS {
                    // Un geste à plusieurs curseurs s'oublie en entier.
                    let vieux = self.passe.remove(0).groupe;
                    while vieux != 0
                        && vieux != self.groupe
                        && self.passe.first().is_some_and(|g| g.groupe == vieux)
                    {
                        self.passe.remove(0);
                    }
                }
            }
        }
        self.ecrit = lettre;
        self.futur.clear();
        self.curseur = fin_de(a, ajout);
        self.ancre = self.curseur;
        self.voulue = None;
    }

    /// Prend un texte venu d'ailleurs en ne changeant que ce qui diffère : le
    /// curseur et l'annulation restent utiles.
    pub fn recevoir(&mut self, texte: &str) {
        let neuves: Vec<Vec<char>> = texte.split('\n').map(|l| l.chars().collect()).collect();
        if neuves == self.lignes {
            return;
        }
        self.autres.clear();
        let paires = || self.lignes.iter().zip(&neuves);
        let tete = paires().take_while(|(a, b)| a == b).count();
        let court = self.lignes.len().min(neuves.len());
        let tete = tete.min(court - 1);
        let queue = (self.lignes.iter().rev().zip(neuves.iter().rev()))
            .take_while(|(a, b)| a == b)
            .count()
            .min(court - 1 - tete);
        let (fin, fin_neuve) = (self.lignes.len() - 1 - queue, neuves.len() - 1 - queue);
        let ajout: Vec<String> = neuves[tete..=fin_neuve]
            .iter()
            .map(|l| l.iter().collect())
            .collect();
        let curseur = self.curseur;
        self.ecrit = false;
        self.remplacer((tete, 0), (fin, self.lignes[fin].len()), &ajout.join("\n"));
        self.ecrit = false;
        let decale = match curseur.0 > fin {
            true => (curseur.0 + fin_neuve - fin, curseur.1),
            false => curseur,
        };
        self.curseur = self.borner(decale);
        self.ancre = self.curseur;
        self.sortir_des_plis();
    }

    pub fn annuler(&mut self) -> bool {
        self.autres.clear();
        let groupe = self.passe.last().map_or(0, |g| g.groupe);
        let fait = self.annuler_un();
        while groupe != 0 && self.passe.last().is_some_and(|g| g.groupe == groupe) {
            self.annuler_un();
        }
        fait
    }

    fn annuler_un(&mut self) -> bool {
        let Some(g) = self.passe.pop() else {
            return false;
        };
        self.poser(g.debut, fin_de(g.debut, &g.ajoute), &g.retire);
        (self.curseur, self.ancre) = (self.borner(g.avant.0), self.borner(g.avant.1));
        self.futur.push(g);
        self.ecrit = false;
        true
    }

    pub fn retablir(&mut self) -> bool {
        self.autres.clear();
        let groupe = self.futur.last().map_or(0, |g| g.groupe);
        let fait = self.retablir_un();
        while groupe != 0 && self.futur.last().is_some_and(|g| g.groupe == groupe) {
            self.retablir_un();
        }
        fait
    }

    fn retablir_un(&mut self) -> bool {
        let Some(g) = self.futur.pop() else {
            return false;
        };
        self.poser(g.debut, fin_de(g.debut, &g.retire), &g.ajoute);
        self.curseur = fin_de(g.debut, &g.ajoute);
        self.ancre = self.curseur;
        self.passe.push(g);
        self.ecrit = false;
        true
    }

    /// Vrai si plusieurs curseurs écrivent à la fois.
    pub fn plusieurs(&self) -> bool {
        !self.autres.is_empty()
    }

    /// Fait le même geste à chaque curseur, du bas vers le haut : un changement
    /// ne déplace alors que des places déjà passées. Celles-ci se retiennent
    /// depuis la fin du texte, qui ne bouge plus.
    fn partout(&mut self, mut geste: impl FnMut(&mut Self)) {
        if self.autres.is_empty() {
            return geste(self);
        }
        let mut tous: Vec<(Place, Place, bool)> = std::mem::take(&mut self.autres)
            .into_iter()
            .map(|(c, a)| (self.borner(c), self.borner(a), false))
            .collect();
        tous.push((self.curseur, self.ancre, true));
        tous.sort_by_key(|(c, a, _)| std::cmp::Reverse((*c).max(*a)));
        self.groupe = self.groupes + 1;
        self.groupes += 1;
        let mut faits = Vec::new();
        for (c, a, principal) in tous {
            (self.curseur, self.ancre) = (self.borner(c), self.borner(a));
            geste(self);
            let fin = |p: Place| (self.lignes.len() - p.0, self.lignes[p.0].len() - p.1);
            faits.push((fin(self.curseur), fin(self.ancre), principal));
        }
        self.groupe = 0;
        self.ecrit = false;
        let place = |(l, c): Place| {
            let l = self.lignes.len().saturating_sub(l);
            (l, self.lignes[l].len().saturating_sub(c))
        };
        let mut places: Vec<(Place, Place, bool)> = faits
            .into_iter()
            .map(|(c, a, principal)| (place(c), place(a), principal))
            .collect();
        if let Some(i) = places.iter().position(|p| p.2) {
            let (c, a, _) = places.remove(i);
            (self.curseur, self.ancre) = (c, a);
        }
        // Deux curseurs arrivés au même endroit n'en font plus qu'un.
        let mut vus = std::collections::HashSet::from([self.curseur]);
        self.autres = places
            .into_iter()
            .filter(|p| vus.insert(p.0))
            .map(|(c, a, _)| (c, a))
            .collect();
    }

    /// Les choix de tous les curseurs, dans l'ordre du texte.
    fn tous_les_choix(&self) -> Vec<(Place, Place)> {
        let mut tous = vec![self.choix()];
        tous.extend(self.autres.iter().map(|(c, a)| {
            let (c, a) = (self.borner(*c), self.borner(*a));
            (c.min(a), c.max(a))
        }));
        tous.sort_unstable();
        tous
    }

    fn extraits(&self) -> String {
        let tous = self.tous_les_choix().into_iter();
        let pris = tous.filter(|(a, b)| a != b);
        let textes: Vec<String> = pris.map(|(a, b)| self.extrait(a, b)).collect();
        textes.join("\n")
    }

    /// Choisit le mot, puis à chaque appel le même un peu plus loin, avec un
    /// curseur de plus.
    pub fn choisir_le_suivant(&mut self) {
        let (a, b) = self.choix();
        if a == b {
            let (a, b) = self.mot();
            (self.ancre, self.curseur) = (a, b);
            return;
        }
        let mot = self.extrait(a, b);
        if mot.contains('\n') {
            return;
        }
        let long = b.1 - a.1;
        let pris: Vec<Place> = self.tous_les_choix().iter().map(|c| c.0).collect();
        let places = self.places(&mot);
        let apres = places.iter().filter(|p| **p > a);
        let tour = apres.chain(places.iter().filter(|p| **p < a));
        if let Some(p) = tour.into_iter().find(|p| !pris.contains(p)) {
            self.autres.push((self.curseur, self.ancre));
            (self.ancre, self.curseur) = (*p, (p.0, p.1 + long));
        }
        self.ecrit = false;
    }

    /// Un curseur à chaque endroit où se trouve le mot, ou le texte choisi.
    pub fn choisir_les_pareils(&mut self) {
        let (a, b) = match self.choix() {
            (a, b) if a == b => self.mot(),
            choix => choix,
        };
        let mot = self.extrait(a, b);
        if a == b || mot.contains('\n') {
            return;
        }
        let long = b.1 - a.1;
        (self.ancre, self.curseur) = (a, b);
        let places = self.places(&mot).into_iter().filter(|p| *p != a);
        self.autres = places.map(|p| ((p.0, p.1 + long), p)).collect();
        self.ecrit = false;
    }

    pub fn ecrire(&mut self, ajout: &str) {
        let (a, b) = self.choix();
        self.remplacer(a, b, ajout);
    }

    /// Échange tout le texte, sans garder de quoi revenir en arrière.
    fn refaire(&mut self, texte: &str) {
        if self.texte() == texte {
            return;
        }
        self.lignes = texte.split('\n').map(|l| l.chars().collect()).collect();
        self.version += 1;
        self.curseur = self.borner(self.curseur);
        self.ancre = self.borner(self.ancre);
        if !self.plis.is_empty() {
            self.tout_deplier();
        }
    }

    pub fn ligne(&self, l: usize) -> String {
        self.lignes.get(l).into_iter().flatten().collect()
    }

    /// Le mot où se trouve le curseur, ou que le curseur termine.
    pub fn mot(&self) -> (Place, Place) {
        self.mot_sous(self.curseur)
    }

    /// Rôle de la lettre qui précède le curseur.
    pub fn encre(&self) -> Option<Encre> {
        let (l, c) = self.curseur;
        let morceaux = self.couleurs.get(l)?;
        let dedans = morceaux.iter().find(|m| m.0 < c && c <= m.1);
        dedans.map(|m| m.2)
    }

    /// Choisit une partie du texte ; le curseur va à la fin.
    pub fn choisir(&mut self, a: Place, b: Place) {
        (self.ancre, self.curseur) = (self.borner(a), self.borner(b));
        (self.voulue, self.ecrit) = (None, false);
    }

    /// Lignes que touche la sélection.
    fn lignes_choisies(&self) -> (usize, usize) {
        let (a, b) = self.choix();
        (a.0, if b.1 == 0 && b.0 > a.0 { b.0 - 1 } else { b.0 })
    }

    /// Les mêmes, avec tout le bloc si la dernière est repliée.
    fn lignes_entieres(&self) -> (usize, usize) {
        let (a, b) = self.lignes_choisies();
        (a, self.fin_du_pli(b))
    }

    fn fin_du_pli(&self, l: usize) -> usize {
        let pli = self.plis.contains(&l).then(|| self.bloc(l)).flatten();
        pli.unwrap_or(l)
    }

    fn echanger_les_lignes(&mut self, (a, b): (usize, usize), neuves: &[String]) {
        self.ecrit = false;
        self.remplacer((a, 0), (b, self.lignes[b].len()), &neuves.join("\n"));
        self.ecrit = false;
    }

    /// Met les lignes choisies en commentaire, ou les en sort.
    pub fn commenter(&mut self) {
        let (a, b) = self.lignes_choisies();
        let lignes: Vec<String> = (a..=b).map(|l| self.ligne(l)).collect();
        let pleines = || lignes.iter().filter(|l| !l.trim().is_empty());
        let retrait = |l: &String| l.chars().take_while(|c| *c == ' ').count();
        let Some(marge) = pleines().map(retrait).min() else {
            return;
        };
        let deja = pleines().all(|l| l.trim_start().starts_with('#'));
        let neuves: Vec<String> = lignes
            .iter()
            .map(|l| match l.trim_start() {
                "" => l.clone(),
                suite if deja => {
                    let suite = suite.strip_prefix('#').unwrap_or(suite);
                    " ".repeat(retrait(l)) + suite.strip_prefix(' ').unwrap_or(suite)
                }
                _ => format!("{}# {}", " ".repeat(marge), &l[marge..]),
            })
            .collect();
        let (curseur, ancre) = (self.curseur, self.ancre);
        self.echanger_les_lignes((a, b), &neuves);
        let suivre = |d: &Self, (l, c): Place| {
            let ecart = match (a..=b).contains(&l) {
                true => {
                    neuves[l - a].chars().count() as isize - lignes[l - a].chars().count() as isize
                }
                false => 0,
            };
            d.borner((l, c.saturating_add_signed(ecart)))
        };
        (self.curseur, self.ancre) = (suivre(self, curseur), suivre(self, ancre));
    }

    pub fn dupliquer(&mut self) {
        let (a, b) = self.lignes_entieres();
        let plis = self.plis.clone();
        let lignes: Vec<String> = (a..=b).map(|l| self.ligne(l)).collect();
        let (curseur, ancre) = (self.curseur, self.ancre);
        let n = lignes.len();
        self.echanger_les_lignes((a, b), &[lignes.clone(), lignes].concat());
        if !plis.is_empty() {
            let gardes = plis.iter().filter(|l| **l <= b).copied();
            let doubles = plis.iter().filter(|l| **l >= a).map(|l| l + n);
            self.plis = gardes.chain(doubles).collect();
            self.accorder_les_plis();
        }
        self.curseur = self.borner((curseur.0 + n, curseur.1));
        self.ancre = self.borner((ancre.0 + n, ancre.1));
    }

    /// Échange les lignes choisies avec celle d'avant, ou d'après. Un bloc
    /// replié se déplace, et se franchit, d'un seul coup.
    pub fn deplacer(&mut self, bas: bool) {
        let (a, b) = self.lignes_entieres();
        if (!bas && a == 0) || (bas && b + 1 >= self.lignes.len()) {
            return;
        }
        let zone = match bas {
            true => (a, self.fin_du_pli(b + 1)),
            false => (self.ligne_de(self.rangee(a) - 1), b),
        };
        let mut lignes: Vec<String> = (zone.0..=zone.1).map(|l| self.ligne(l)).collect();
        let franchies = lignes.len() - (b + 1 - a);
        match bas {
            true => lignes.rotate_right(franchies),
            false => lignes.rotate_left(franchies),
        }
        let suivre = |l: usize| match (l, bas) {
            (l, _) if l < zone.0 || l > zone.1 => l,
            (l, true) if l <= b => l + franchies,
            (l, false) if l >= a => l - franchies,
            (l, true) => l - (b + 1 - a),
            (l, false) => l + (b + 1 - a),
        };
        let plis: BTreeSet<usize> = self.plis.iter().map(|l| suivre(*l)).collect();
        let (curseur, ancre) = (self.curseur, self.ancre);
        let pas = |l: usize| match bas {
            true => l + franchies,
            false => l - franchies,
        };
        self.echanger_les_lignes(zone, &lignes);
        self.curseur = self.borner((pas(curseur.0), curseur.1));
        self.ancre = self.borner((pas(ancre.0), ancre.1));
        if !plis.is_empty() {
            self.plis = plis;
            self.accorder_les_plis();
        }
    }

    /// Remplace partout un texte, d'un seul geste. Renvoie le nombre de places.
    pub fn remplacer_tout(&mut self, mot: &str, neuf: &str) -> usize {
        let places = self.places(mot);
        if places.is_empty() {
            return 0;
        }
        let long = mot.chars().count();
        let neuf: Vec<char> = neuf.chars().collect();
        let mut lignes = self.lignes.clone();
        let mut libre = (usize::MAX, 0);
        let mut faites = 0;
        // De la fin vers le début, sans compter deux fois une même lettre.
        for (l, c) in places.into_iter().rev() {
            if l == libre.0 && c + long > libre.1 {
                continue;
            }
            lignes[l].splice(c..c + long, neuf.iter().copied());
            libre = (l, c);
            faites += 1;
        }
        let textes: Vec<String> = lignes.iter().map(|l| l.iter().collect()).collect();
        let curseur = self.curseur;
        self.echanger_les_lignes((0, self.lignes.len() - 1), &textes);
        self.curseur = self.borner(curseur);
        self.ancre = self.curseur;
        faites
    }

    /// Une ligne neuve reprend le retrait, et l'augmente après « : ».
    fn aller_a_la_ligne(&mut self) {
        let (a, mut b) = self.choix();
        let avant = &self.lignes[a.0][..a.1];
        // Les espaces qui suivent le curseur s'ajouteraient à ce retrait.
        if avant.iter().any(|c| *c != ' ') {
            let suite = self.lignes[b.0][b.1..].iter();
            b.1 += suite.take_while(|c| **c == ' ').count();
        }
        let mut retrait = avant.iter().take_while(|c| **c == ' ').count();
        if avant.iter().rev().find(|c| **c != ' ') == Some(&':') {
            retrait += RETRAIT;
        }
        self.remplacer(a, b, &format!("\n{}", " ".repeat(retrait)));
    }

    /// Décale les lignes choisies vers la droite ou vers la gauche.
    fn decaler(&mut self, droite: bool) {
        let (a, b) = self.choix();
        if droite && a.0 == b.0 {
            let trous = RETRAIT - a.1 % RETRAIT;
            return self.ecrire(&" ".repeat(trous));
        }
        // Une ligne où rien n'est choisi ne bouge pas.
        let fin = if b.1 == 0 && b.0 > a.0 { b.0 - 1 } else { b.0 };
        let mut lignes = Vec::new();
        let mut pas = Vec::new();
        for l in &self.lignes[a.0..=fin] {
            let vides = l.iter().take(RETRAIT).take_while(|c| **c == ' ').count();
            let (n, t): (isize, String) = match droite {
                true if l.is_empty() => (0, String::new()),
                true => (
                    RETRAIT as isize,
                    " ".repeat(RETRAIT) + &l.iter().collect::<String>(),
                ),
                false => (-(vides as isize), l[vides..].iter().collect()),
            };
            pas.push(n);
            lignes.push(t);
        }
        if pas.iter().all(|n| *n == 0) {
            return;
        }
        let (curseur, ancre) = (self.curseur, self.ancre);
        self.remplacer((a.0, 0), (fin, self.lignes[fin].len()), &lignes.join("\n"));
        let suivre = |(l, c): Place| match pas.get(l.wrapping_sub(a.0)) {
            Some(n) if c > 0 => (l, c.saturating_add_signed(*n)),
            _ => (l, c),
        };
        self.curseur = self.borner(suivre(curseur));
        self.ancre = self.borner(suivre(ancre));
    }

    fn avant(&self, (l, c): Place) -> Place {
        match (l, c) {
            (0, 0) => (0, 0),
            (l, 0) => (l - 1, self.lignes[l - 1].len()),
            (l, c) => (l, c - 1),
        }
    }

    fn apres(&self, (l, c): Place) -> Place {
        if c < self.lignes[l].len() {
            (l, c + 1)
        } else if l + 1 < self.lignes.len() {
            (l + 1, 0)
        } else {
            (l, c)
        }
    }

    fn lettre(&self, (l, c): Place) -> bool {
        let c = self.lignes[l].get(c);
        c.is_some_and(|c| c.is_alphanumeric() || *c == '_')
    }

    fn mot_avant(&self, p: Place) -> Place {
        if p.1 == 0 {
            return self.avant(p);
        }
        let mut c = p.1;
        while c > 0 && !self.lettre((p.0, c - 1)) {
            c -= 1;
        }
        while c > 0 && self.lettre((p.0, c - 1)) {
            c -= 1;
        }
        (p.0, c)
    }

    fn mot_apres(&self, p: Place) -> Place {
        let long = self.lignes[p.0].len();
        if p.1 == long {
            return self.apres(p);
        }
        let mut c = p.1;
        while c < long && self.lettre((p.0, c)) {
            c += 1;
        }
        while c < long && !self.lettre((p.0, c)) {
            c += 1;
        }
        (p.0, c)
    }

    fn mot_sous(&self, p: Place) -> (Place, Place) {
        let (mut a, mut b) = (p.1, p.1);
        while a > 0 && self.lettre((p.0, a - 1)) {
            a -= 1;
        }
        while self.lettre((p.0, b)) {
            b += 1;
        }
        ((p.0, a), (p.0, b))
    }

    /// Cherche un texte après le curseur, puis depuis le début, sans tenir
    /// compte des majuscules. Le choisit s'il existe.
    pub fn chercher(&mut self, mot: &str, arriere: bool) -> bool {
        let places = self.places(mot);
        let (a, b) = self.choix();
        let vise = match arriere {
            false => places.iter().find(|p| **p >= b).or(places.first()),
            true => places.iter().rev().find(|p| **p < a).or(places.last()),
        };
        let Some((l, c)) = vise.copied() else {
            return false;
        };
        self.choisir((l, c), (l, c + mot.chars().count()));
        true
    }

    /// Places d'un texte, sans tenir compte des majuscules.
    pub fn places(&self, mot: &str) -> Vec<Place> {
        let bas = |c: char| c.to_lowercase().next().unwrap_or(c);
        let mot: Vec<char> = mot.chars().map(bas).collect();
        if mot.is_empty() || mot.contains(&'\n') {
            return Vec::new();
        }
        let mut places = Vec::new();
        for (l, ligne) in self.lignes.iter().enumerate() {
            let ligne: Vec<char> = ligne.iter().map(|c| bas(*c)).collect();
            let trouvees = ligne.windows(mot.len()).enumerate();
            places.extend(trouvees.filter(|(_, w)| *w == mot).map(|(c, _)| (l, c)));
        }
        places
    }

    /// Cases qu'occupe le début d'une ligne : une tabulation en prend quatre.
    fn cases(&self, (l, c): Place) -> usize {
        let avant = self.lignes[l].iter().take(c);
        avant.map(|c| if *c == '\t' { RETRAIT } else { 1 }).sum()
    }

    fn lettre_a(&self, l: usize, x: f32) -> usize {
        let mut cases = 0.0;
        for (c, lettre) in self.lignes[l].iter().enumerate() {
            let large = if *lettre == '\t' { RETRAIT as f32 } else { 1.0 };
            if x < cases + large / 2.0 {
                return c;
            }
            cases += large;
        }
        self.lignes[l].len()
    }
}

fn encre_de(t: &crate::Theme, encre: Option<Encre>) -> crate::Couleur {
    let propre = |n: usize, sinon| t.syntaxe.map_or(sinon, |s| s[n]);
    match encre {
        Some(Encre::Mot) => propre(0, t.accent),
        Some(Encre::Texte) => propre(1, t.succes),
        Some(Encre::Nombre) => propre(2, t.alerte),
        Some(Encre::Commentaire) => propre(3, t.discret),
        Some(Encre::Appel) => propre(4, t.info),
        Some(Encre::Faute) => t.danger,
        None => t.texte,
    }
}

/// Mesures d'un éditeur à l'écran.
#[derive(Clone, Copy)]
struct Mesure {
    /// Zone du texte, sans les numéros de ligne.
    zone: Rect,
    ligne: f32,
    case: f32,
    taille: f32,
    lecture: bool,
    /// Largeur de la miniature ; zéro sans elle.
    mini: f32,
}

impl Moteur {
    fn mesure(&self, e: &Element, d: &Document) -> Mesure {
        let taille = crate::disposition::corps(&e.noeud.style);
        let case = self.polices.case(taille);
        let chiffres = d.lignes.len().to_string().len().max(3) as f32;
        let marge = match Self::lecture(e) {
            true => 12.0,
            false => (chiffres * case + 22.0 + APRES_NUMEROS).ceil(),
        };
        let r = e.montre;
        let voulue = e.noeud.editeur.as_ref().is_some_and(|e| e.miniature);
        // Dans une zone étroite, la place revient au texte.
        let mini = if voulue && r.l > 560.0 {
            MINIATURE
        } else {
            0.0
        };
        Mesure {
            mini,
            zone: Rect::new(r.x + marge, r.y, (r.l - marge - mini).max(1.0), r.h),
            ligne: (taille * 1.55).round(),
            case,
            taille,
            lecture: Self::lecture(e),
        }
    }

    fn lecture(e: &Element) -> bool {
        e.noeud.editeur.as_ref().is_some_and(|e| e.lecture)
    }

    fn cle(e: &Element) -> &str {
        e.noeud.cle.as_deref().unwrap_or("")
    }

    /// Le document d'un élément, s'il est un éditeur.
    pub fn document(&self, i: usize) -> Option<&Document> {
        self.documents.get(Self::cle(&self.elements[i]))
    }

    /// Accorde les documents aux textes de la description.
    pub(crate) fn accorder_les_documents(&mut self) {
        for e in &self.elements {
            if e.noeud.genre != Genre::Editeur {
                continue;
            }
            let Valeur::Texte(t) = &e.noeud.valeur else {
                continue;
            };
            let cle = Self::cle(e);
            match self.documents.get_mut(cle) {
                Some(d) if Self::lecture(e) => d.refaire(t),
                Some(d) => d.recevoir(t),
                None => {
                    self.documents.insert(cle.into(), Document::nouveau(t));
                }
            }
            let d = self.documents.get_mut(cle).expect("vient d'être rangé");
            if let Some(c) = e.noeud.editeur.as_ref().and_then(|e| e.couleurs.as_ref()) {
                d.colorier(c.as_ref().clone());
            } else if d.coloree != Some(d.version) {
                d.coloree = Some(d.version);
                let colorer = e.noeud.editeur.as_ref().and_then(|e| e.colorer);
                let couleurs = colorer.map(|c| c(&d.texte())).unwrap_or_default();
                d.colorier(couleurs);
            }
        }
    }

    pub(crate) fn editeur_actif(&self) -> Option<usize> {
        let i = self.focus.and_then(|f| self.rang(f))?;
        (self.elements[i].noeud.genre == Genre::Editeur).then_some(i)
    }

    /// Fait un changement, puis montre le curseur et prévient le programme.
    fn agir(&mut self, i: usize, sorties: &mut Vec<Sortie>, geste: impl FnOnce(&mut Document)) {
        let cle = Self::cle(&self.elements[i]).to_string();
        let Some(d) = self.documents.get_mut(&cle) else {
            return;
        };
        let (avant, place) = (d.version, d.curseur);
        geste(d);
        let (change, bouge) = (d.version != avant, d.curseur != place);
        if change {
            d.coloree = Some(d.version);
            let texte = d.texte();
            let colorer = self.elements[i].noeud.editeur.as_ref();
            let couleurs = colorer
                .and_then(|e| e.colorer)
                .map(|c| c(&texte))
                .unwrap_or_default();
            d.colorier(couleurs);
            self.elements[i].noeud.valeur = Valeur::Texte(texte.clone());
            self.demander(i, Action::Changement, Valeur::Texte(texte), sorties);
        }
        if change || bouge {
            self.montrer_curseur(i);
            self.demander(i, Action::Curseur, Valeur::Rien, sorties);
        }
    }

    pub(crate) fn montrer_curseur(&mut self, i: usize) {
        let e = &self.elements[i];
        if let Some(d) = self.documents.get_mut(Self::cle(e)) {
            d.sortir_des_plis();
        }
        let Some(d) = self.document(i) else { return };
        let m = self.mesure(e, d);
        let y = d.rangee(d.curseur.0) as f32 * m.ligne;
        let x = d.cases(d.curseur) as f32 * m.case;
        let titres = if m.lecture {
            0
        } else {
            d.titres(d.curseur.0).len()
        };
        let marge = (1 + titres) as f32 * m.ligne;
        let cle = Self::cle(e).to_string();
        let Some(d) = self.documents.get_mut(&cle) else {
            return;
        };
        let bas = (y + 2.0 * m.ligne - m.zone.h).max(0.0);
        d.haut = d.haut.clamp(bas.min(y), (y - marge).max(0.0).max(bas));
        let droite = (x + 4.0 * m.case - m.zone.l + BARRE).max(0.0);
        d.gauche = d
            .gauche
            .clamp(droite.min(x), (x - 2.0 * m.case).max(0.0).max(droite));
    }

    /// Montre une place et y met le curseur, par exemple celle d'une erreur.
    pub fn aller_a(&mut self, cle: &str, place: Place, longueur: usize) {
        let Some(d) = self.documents.get_mut(cle) else {
            return;
        };
        d.autres.clear();
        d.ancre = d.borner(place);
        d.curseur = d.borner((place.0, place.1 + longueur));
        d.voulue = None;
        d.ecrit = false;
        d.sortir_des_plis();
        self.viser_editeur(cle);
    }

    /// Montre un passage et le choisit, sans prendre le clavier à l'élément
    /// qui l'a.
    pub fn montrer_le_passage(&mut self, cle: &str, place: Place, longueur: usize) {
        let (focus, visible) = (self.focus, self.focus_visible);
        self.aller_a(cle, place, longueur);
        (self.focus, self.focus_visible) = (focus, visible);
    }

    /// Donne le clavier à un éditeur et montre son curseur.
    pub fn viser_editeur(&mut self, cle: &str) {
        let vise = self
            .elements
            .iter()
            .position(|e| e.noeud.genre == Genre::Editeur && Self::cle(e) == cle);
        if let Some(i) = vise {
            self.focus = Some(self.elements[i].id);
            self.focus_visible = false;
            let e = &self.elements[i];
            if let Some(d) = self.document(i) {
                // Une place hors de l'écran arrive au milieu, pas au bord.
                let m = self.mesure(e, d);
                let y = d.rangee(d.curseur.0) as f32 * m.ligne;
                if y < d.haut || y + m.ligne > d.haut + m.zone.h {
                    if let Some(d) = self.documents.get_mut(cle) {
                        d.haut = (y - m.zone.h / 2.0).max(0.0);
                    }
                }
            }
            self.montrer_curseur(i);
        }
    }

    /// Change un texte depuis le programme. Renvoie le nouveau texte s'il a
    /// changé ; le curseur reste visible.
    pub fn modifier(&mut self, cle: &str, geste: impl FnOnce(&mut Document)) -> Option<String> {
        let d = self.documents.get_mut(cle)?;
        let avant = d.version;
        geste(d);
        if d.version != avant {
            d.autres.clear();
        }
        let texte = (d.version != avant).then(|| d.texte());
        let ici = |e: &Element| e.noeud.genre == Genre::Editeur && Self::cle(e) == cle;
        if let Some(i) = self.elements.iter().position(ici) {
            if let Some(t) = &texte {
                self.elements[i].noeud.valeur = Valeur::Texte(t.clone());
            }
            self.montrer_curseur(i);
        }
        texte
    }

    /// Fait voir les dernières lignes, comme un terminal.
    pub fn montrer_la_fin(&mut self, cle: &str) {
        let ici = |e: &Element| e.noeud.genre == Genre::Editeur && Self::cle(e) == cle;
        let Some(i) = self.elements.iter().position(ici) else {
            return;
        };
        let Some(d) = self.document(i) else { return };
        let haut = Self::haut_max(&self.mesure(&self.elements[i], d), d);
        if let Some(d) = self.documents.get_mut(cle) {
            d.haut = haut;
        }
    }

    /// Vrai si les dernières lignes sont visibles.
    pub fn voit_la_fin(&self, cle: &str) -> bool {
        let ici = |e: &&Element| e.noeud.genre == Genre::Editeur && Self::cle(e) == cle;
        let (Some(e), Some(d)) = (self.elements.iter().find(ici), self.documents.get(cle)) else {
            return true;
        };
        let m = self.mesure(e, d);
        d.haut + m.ligne >= Self::haut_max(&m, d)
    }

    /// Combien de lettres et de lignes tiennent dans un éditeur.
    pub fn cases_de(&self, cle: &str) -> Option<(usize, usize)> {
        let ici = |e: &&Element| e.noeud.genre == Genre::Editeur && Self::cle(e) == cle;
        let e = self.elements.iter().find(ici)?;
        let m = self.mesure(e, self.documents.get(cle)?);
        let cases = ((m.zone.l - BARRE) / m.case) as usize;
        Some((cases.max(2), ((m.zone.h / m.ligne) as usize).max(1)))
    }

    /// Place du curseur dans la fenêtre : gauche, haut, hauteur de ligne.
    pub fn place_du_curseur(&self, cle: &str) -> Option<(f32, f32, f32)> {
        let ici = |e: &&Element| e.noeud.genre == Genre::Editeur && Self::cle(e) == cle;
        let e = self.elements.iter().find(ici)?;
        let d = self.documents.get(cle)?;
        let m = self.mesure(e, d);
        let y = m.zone.y + d.rangee(d.curseur.0) as f32 * m.ligne - d.haut;
        let x = m.zone.x + d.cases(d.curseur) as f32 * m.case - d.gauche;
        Some((x, y, m.ligne))
    }

    fn haut_max(m: &Mesure, d: &Document) -> f32 {
        // La dernière ligne peut monter, pour écrire ailleurs qu'en bas.
        ((d.nombre_de_rangees() as f32 + if m.lecture { 0.5 } else { 3.0 }) * m.ligne - m.zone.h)
            .max(0.0)
    }

    /// Un long texte dépasse aussi de sa miniature : de combien elle remonte.
    fn glisse_mini(m: &Mesure, d: &Document, h: f32) -> f32 {
        let trop = (d.nombre_de_rangees() as f32 * PAS_MINI - h).max(0.0);
        trop * (d.haut / Self::haut_max(m, d).max(1.0)).min(1.0)
    }

    fn peindre_la_miniature(&mut self, r: Rect, m: &Mesure, d: &Document, o: f32) {
        let t = self.theme.clone();
        let case = 0.95;
        let gauche = r.x + r.l - m.mini + 4.0;
        let place = ((m.mini - BARRE - 6.0) / case) as usize;
        let glisse = Self::glisse_mini(m, d, r.h);
        let y = |l: f32| r.y + l * PAS_MINI - glisse;
        let vue = Rect::new(
            gauche - 4.0,
            y(d.haut / m.ligne),
            m.mini - BARRE + 2.0,
            r.h / m.ligne * PAS_MINI,
        );
        self.toile
            .rectangle(vue.commun(&r), 0.0, t.texte.opacite(o * 0.07));
        let premiere = (glisse / PAS_MINI) as usize;
        let derniere = d
            .nombre_de_rangees()
            .min(premiere + (r.h / PAS_MINI) as usize + 1);
        for rangee in premiere..derniere {
            let l = d.ligne_de(rangee);
            let ligne = &d.lignes[l];
            let long = ligne.len().min(place);
            let couleurs = d.couleurs.get(l).map(Vec::as_slice).unwrap_or_default();
            let mut c = ligne.iter().take_while(|c| **c == ' ').count();
            while c < long {
                let morceau = couleurs.iter().find(|m| m.1 > c);
                let (fin, encre) = match morceau {
                    Some((debut, fin, encre)) if *debut <= c => (*fin, encre_de(&t, Some(*encre))),
                    Some((debut, ..)) => (*debut, t.discret),
                    None => (long, t.discret),
                };
                let fin = fin.clamp(c + 1, long);
                if ligne[c..fin].iter().any(|c| *c != ' ') {
                    let x = gauche + c as f32 * case;
                    let trait_ = Rect::new(x, y(rangee as f32), (fin - c) as f32 * case, 1.3);
                    self.toile.rectangle(trait_, 0.0, encre.opacite(o * 0.6));
                }
                c = fin;
            }
        }
    }

    /// Fait défiler l'éditeur sous la souris. Vrai s'il y en a un.
    pub(crate) fn rouler(&mut self, x: f32, y: f32, crans: f32) -> bool {
        let Some(i) = self.sous(x, y, |e| e.noeud.genre == Genre::Editeur) else {
            return false;
        };
        let Some(d) = self.document(i) else {
            return false;
        };
        let m = self.mesure(&self.elements[i], d);
        let haut = (d.haut + crans * 3.0 * m.ligne).clamp(0.0, Self::haut_max(&m, d));
        let cle = Self::cle(&self.elements[i]).to_string();
        if let Some(d) = self.documents.get_mut(&cle) {
            d.haut = haut.round();
        }
        true
    }

    fn place_sous(&self, i: usize, x: f32, y: f32) -> Option<Place> {
        let d = self.document(i)?;
        let m = self.mesure(&self.elements[i], d);
        let l = ((y - m.zone.y + d.haut) / m.ligne).floor().max(0.0) as usize;
        let mut l = d.ligne_de(l);
        // Un titre gardé en haut mène à sa vraie ligne.
        if !m.lecture && y >= m.zone.y {
            let titres = d.titres(d.ligne_de((d.haut / m.ligne) as usize));
            if let Some(t) = titres.get(((y - m.zone.y) / m.ligne) as usize) {
                l = *t;
            }
        }
        Some((l, d.lettre_a(l, (x - m.zone.x + d.gauche) / m.case)))
    }

    /// La souris appuie dans un éditeur.
    pub(crate) fn appuyer(&mut self, i: usize, x: f32, y: f32, sorties: &mut Vec<Sortie>) {
        let Some(p) = self.place_sous(i, x, y) else {
            return;
        };
        let r = self.elements[i].montre;
        let mesure = self.document(i).map(|d| self.mesure(&self.elements[i], d));
        let (marge, mini) = mesure.map_or((r.x, 0.0), |m| (m.zone.x, m.mini));
        if let (Some(m), Some(d)) = (mesure, self.document(i)) {
            let fin = m.zone.x + d.cases((p.0, usize::MAX)) as f32 * m.case - d.gauche;
            let chevron = x >= marge - CHEVRON - 2.0 && x < marge && d.bloc(p.0).is_some();
            // Les trois points qui remplacent le bloc le rouvrent.
            let points = x >= marge.max(fin) && x < fin + 4.0 * m.case && d.plis.contains(&p.0);
            if !m.lecture && x < r.x + r.l - mini.max(BARRE) && (chevron || points) {
                self.presse = None;
                return self.agir(i, sorties, |d| {
                    d.basculer(p.0);
                    // Replié depuis son titre gardé en haut, il reste à l'écran.
                    d.haut = d.haut.min(d.rangee(p.0) as f32 * m.ligne);
                });
            }
        }
        if x < marge && !Self::lecture(&self.elements[i]) {
            self.presse = None;
            return self.demander(i, Action::Marge, Valeur::Nombre(p.0 as f32), sorties);
        }
        let barre = match r.x + r.l - x {
            d if d < BARRE => Bord::Barre,
            d if d < mini => Bord::Miniature,
            _ => Bord::Rien,
        };
        let heure = self.heure;
        let double = |d: &Document| heure - d.clic.0 < 400.0 && d.clic.1 == p;
        self.agir(i, sorties, |d| {
            d.barre = barre;
            if barre != Bord::Rien {
                return;
            }
            d.autres.clear();
            (d.ancre, d.curseur) = match double(d) {
                true => d.mot_sous(p),
                false => (p, p),
            };
            d.clic = (heure, p);
            (d.voulue, d.ecrit, d.sortir) = (None, false, false);
        });
        if barre != Bord::Rien {
            self.etirer(i, x, y, sorties);
        }
    }

    /// La souris, tenue, se déplace dans un éditeur.
    pub(crate) fn etirer(&mut self, i: usize, x: f32, y: f32, sorties: &mut Vec<Sortie>) {
        let (Some(p), Some(d)) = (self.place_sous(i, x, y), self.document(i)) else {
            return;
        };
        let r = self.elements[i].montre;
        let m = self.mesure(&self.elements[i], d);
        let haut =
            Self::haut_max(&m, d) * ((y - r.y - 12.0) / (r.h - 24.0).max(1.0)).clamp(0.0, 1.0);
        let trop = Self::haut_max(&m, d);
        let vise = (y - r.y + Self::glisse_mini(&m, d, r.h)) / PAS_MINI * m.ligne;
        let vise = (vise - r.h / 2.0).clamp(0.0, trop);
        self.agir(i, sorties, |d| match d.barre {
            Bord::Barre => d.haut = haut.round(),
            Bord::Miniature => d.haut = vise.round(),
            // Le second clic d'un double ne défait pas le mot choisi.
            Bord::Rien if d.clic.1 == p => {}
            Bord::Rien => {
                d.curseur = p;
                d.clic.0 = 0.0;
            }
        });
    }

    /// Texte tapé ou collé.
    pub(crate) fn saisir(&mut self, i: usize, ajout: &str, sorties: &mut Vec<Sortie>) {
        let terminal = self.terminal_actif() == Some(i);
        if Self::lecture(&self.elements[i]) && !terminal {
            return;
        }
        let propre: String = ajout
            .replace("\r\n", "\n")
            .chars()
            .map(|c| if c == '\r' { '\n' } else { c })
            .filter(|c| !c.is_control() || matches!(c, '\n' | '\t'))
            .collect();
        if terminal {
            return self.demander(i, Action::Changement, Valeur::Texte(propre), sorties);
        }
        self.agir(i, sorties, |d| d.partout(|d| d.ecrire(&propre)));
    }

    fn terminal_actif(&self) -> Option<usize> {
        let i = self.editeur_actif()?;
        let e = self.elements[i].noeud.editeur.as_ref();
        e.is_some_and(|e| e.terminal).then_some(i)
    }

    /// Dans un terminal, la touche va au programme. Restent à la fenêtre les
    /// touches de fonction et Ctrl+Maj, pour toujours pouvoir en sortir.
    pub(crate) fn touche_de_terminal(
        &mut self,
        t: Touche,
        maj: bool,
        ctrl: bool,
        sorties: &mut Vec<Sortie>,
    ) -> bool {
        let Some(i) = self.terminal_actif() else {
            return false;
        };
        let copier = self.document(i).map(|d| (d.choix(), d));
        if let (Touche::Lettre('c'), true, Some(((a, b), d))) = (t, ctrl, copier) {
            // Avec un texte choisi, Ctrl+C copie ; sinon il interrompt.
            if a != b {
                let extrait = d.extrait(a, b);
                self.copie = Some(extrait);
                let cle = Self::cle(&self.elements[i]).to_string();
                if let Some(d) = self.documents.get_mut(&cle) {
                    d.ancre = d.curseur;
                }
                return true;
            }
        }
        let fleche = |l: char| match (maj, ctrl) {
            (false, false) => format!("\x1b[{l}"),
            (maj, ctrl) => format!("\x1b[1;{}{l}", 1 + u8::from(maj) + 4 * u8::from(ctrl)),
        };
        let envoi = match t {
            Touche::Fonction(_) => return false,
            Touche::Lettre(_) if maj => return false,
            // Ctrl+J cache le panneau, comme partout ailleurs dans la fenêtre.
            Touche::Lettre('j') => return false,
            Touche::Lettre(c @ 'a'..='z') if ctrl => char::from(c as u8 - b'a' + 1).to_string(),
            Touche::Lettre(_) => return false,
            Touche::PageHaut | Touche::PageBas if maj => return false,
            Touche::Entree => "\r".into(),
            Touche::Tab if maj => "\x1b[Z".into(),
            Touche::Tab => "\t".into(),
            Touche::Echap => "\x1b".into(),
            // Un blanc ordinaire arrive comme une lettre.
            Touche::Espace => return true,
            Touche::Retour if ctrl => "\x17".into(),
            Touche::Retour => "\x7f".into(),
            Touche::Suppr => "\x1b[3~".into(),
            Touche::PageHaut => "\x1b[5~".into(),
            Touche::PageBas => "\x1b[6~".into(),
            Touche::Haut => fleche('A'),
            Touche::Bas => fleche('B'),
            Touche::Droite => fleche('C'),
            Touche::Gauche => fleche('D'),
            Touche::Debut => fleche('H'),
            Touche::Fin => fleche('F'),
        };
        self.demander(i, Action::Changement, Valeur::Texte(envoi), sorties);
        true
    }

    /// Vrai si l'éditeur a retenu la touche.
    pub(crate) fn touche_d_editeur(
        &mut self,
        i: usize,
        t: Touche,
        maj: bool,
        ctrl: bool,
        sorties: &mut Vec<Sortie>,
    ) -> bool {
        let Some(d) = self.document(i) else {
            return false;
        };
        let m = self.mesure(&self.elements[i], d);
        let page = ((m.zone.h / m.ligne) as usize).saturating_sub(2).max(1);
        let sortir = d.sortir;
        let lecture = Self::lecture(&self.elements[i]);
        let plus = self.elements[i].noeud.editeur.as_ref();
        let liste = plus.is_some_and(|e| e.liste);
        let propose = plus.is_some_and(|e| {
            let place = e.fantome.as_ref().map(|f| f.0);
            place == Some(d.curseur)
        });
        if (liste || propose) && !ctrl && !maj {
            let nom = match t {
                Touche::Haut if liste => "haut",
                Touche::Bas if liste => "bas",
                Touche::Entree if liste => "entrée",
                Touche::Tab => "tab",
                Touche::Echap => "échap",
                _ => "",
            };
            if !nom.is_empty() {
                sorties.push(Sortie {
                    noeud: None,
                    action: Action::Raccourci(nom.into()),
                    valeur: Valeur::Rien,
                });
                return true;
            }
        }
        match t {
            Touche::Tab if lecture => return false,
            Touche::Lettre('z' | 'y') | Touche::Entree | Touche::Retour | Touche::Suppr
                if lecture =>
            {
                return true
            }
            Touche::Lettre('z') if ctrl && maj => {}
            Touche::Lettre(_) if ctrl && maj => return false,
            Touche::Espace if ctrl => return false,
            Touche::Tab if sortir => return false,
            Touche::Lettre('c' | 'x') if ctrl => {
                let extraits = d.extraits();
                if !extraits.is_empty() {
                    self.copie = Some(extraits);
                    if t == Touche::Lettre('x') && !lecture {
                        self.agir(i, sorties, |d| d.partout(|d| d.ecrire("")));
                    }
                }
                return true;
            }
            Touche::Lettre('a' | 'z' | 'y') if ctrl => {}
            Touche::Lettre(_) | Touche::Fonction(_) => return false,
            Touche::Entree if ctrl => return false,
            _ => {}
        }
        let mut retenue = true;
        // Ces gestes-là touchent des lignes entières ou tout le texte.
        let seul = match t {
            Touche::Lettre(_) | Touche::Echap => true,
            Touche::Haut | Touche::Bas => ctrl && maj,
            Touche::Tab => maj || d.tous_les_choix().iter().any(|(a, b)| a != b),
            _ => false,
        };
        let plusieurs = d.plusieurs();
        let mut un_geste = |d: &mut Document| {
            d.sortir = false;
            let p = d.curseur;
            let (a, b) = d.choix();
            let long = d.lignes[p.0].len();
            let fin = d.lignes.len() - 1;
            let vertical = |d: &mut Document, l: usize| {
                let voulue = d.voulue.unwrap_or(d.curseur.1);
                d.voulue = Some(voulue);
                d.borner((l, voulue))
            };
            let mut garder = false;
            let place = match t {
                Touche::Lettre('z') if !maj => {
                    d.annuler();
                    return;
                }
                Touche::Lettre('z' | 'y') => {
                    d.retablir();
                    return;
                }
                Touche::Lettre(_) => {
                    (d.ancre, d.curseur) = ((0, 0), (fin, d.lignes[fin].len()));
                    return;
                }
                Touche::Tab => return d.decaler(!maj),
                Touche::Entree => return d.aller_a_la_ligne(),
                Touche::Espace => return,
                Touche::Echap => {
                    // Rien n'est choisi : la touche sert au reste de la fenêtre.
                    retenue = a != b || plusieurs;
                    d.ancre = d.curseur;
                    d.sortir = true;
                    return;
                }
                Touche::Retour | Touche::Suppr => {
                    if a != b {
                        return d.ecrire("");
                    }
                    let avant = &d.lignes[p.0][..p.1];
                    let vide = p.1 > 0 && avant.iter().all(|c| *c == ' ');
                    let autre = match (t, ctrl) {
                        (Touche::Retour, _) if vide => (p.0, (p.1 - 1) / RETRAIT * RETRAIT),
                        (Touche::Retour, true) => d.mot_avant(p),
                        (Touche::Retour, false) => d.avant(p),
                        (_, true) => d.mot_apres(p),
                        (_, false) => d.apres(p),
                    };
                    return d.remplacer(p.min(autre), p.max(autre), "");
                }
                Touche::Gauche if ctrl => d.mot_avant(p),
                Touche::Droite if ctrl => d.mot_apres(p),
                Touche::Gauche if a != b && !maj => a,
                Touche::Droite if a != b && !maj => b,
                Touche::Gauche => d.avant(p),
                Touche::Droite => d.apres(p),
                Touche::Debut if ctrl => (0, 0),
                Touche::Fin if ctrl => (fin, d.lignes[fin].len()),
                // D'abord le début du texte, puis celui de la ligne.
                Touche::Debut => {
                    let debut = d.lignes[p.0].iter().take_while(|c| **c == ' ').count();
                    (p.0, if p.1 == debut { 0 } else { debut })
                }
                Touche::Fin => (p.0, long),
                Touche::Haut | Touche::Bas if ctrl && maj => {
                    if !lecture {
                        d.deplacer(t == Touche::Bas);
                    }
                    return;
                }
                Touche::Haut | Touche::PageHaut | Touche::Bas | Touche::PageBas => {
                    garder = true;
                    let pas = match t {
                        Touche::PageHaut | Touche::PageBas => page,
                        _ => 1,
                    };
                    let (ici, bout) = (d.rangee(p.0), d.nombre_de_rangees() - 1);
                    match t {
                        Touche::Haut | Touche::PageHaut if ici == 0 => (0, 0),
                        Touche::Haut | Touche::PageHaut => {
                            vertical(d, d.ligne_de(ici.saturating_sub(pas)))
                        }
                        _ if ici == bout => (p.0, long),
                        _ => vertical(d, d.ligne_de(ici + pas)),
                    }
                }
                Touche::Fonction(_) => return,
            };
            // Gauche et Droite passent par-dessus un bloc replié.
            let place = match t {
                Touche::Gauche if d.cachee(place.0) => {
                    let l = d.ligne_de(d.rangee(place.0));
                    (l, d.lignes[l].len())
                }
                Touche::Droite if d.cachee(place.0) => {
                    let suite = d.rangee(place.0) + 1;
                    match suite < d.nombre_de_rangees() {
                        true => (d.ligne_de(suite), 0),
                        false => p,
                    }
                }
                _ => place,
            };
            d.curseur = place;
            if !maj {
                d.ancre = place;
            }
            if !garder {
                d.voulue = None;
            }
            d.ecrit = false;
        };
        self.agir(i, sorties, |d| {
            if seul {
                d.autres.clear();
                un_geste(d);
            } else {
                d.partout(un_geste);
            }
        });
        retenue
    }

    /// Écrit une ligne avec ses couleurs, à partir de cette place.
    fn peindre_le_code(&mut self, d: &Document, l: usize, m: &Mesure, (x, y): (f32, f32), o: f32) {
        let t = self.theme.clone();
        let ligne = &d.lignes[l];
        let couleurs = d.couleurs.get(l).map(Vec::as_slice).unwrap_or_default();
        let crochets = d.crochets.get(l).map(Vec::as_slice).unwrap_or_default();
        let (mut suivant, mut crochet) = (0, 0);
        let mut c = 0;
        while c < ligne.len() {
            while couleurs.get(suivant).is_some_and(|m| m.1 <= c) {
                suivant += 1;
            }
            while crochets.get(crochet).is_some_and(|k| k.colonne < c) {
                crochet += 1;
            }
            let (fin, encre) = match couleurs.get(suivant) {
                Some((debut, fin, encre)) if *debut <= c => (*fin, Some(*encre)),
                Some((debut, ..)) => (*debut, None),
                None => (ligne.len(), None),
            };
            let mut fin = fin.clamp(c + 1, ligne.len());
            let mut encre = encre_de(&t, encre);
            if let Some(k) = crochets.get(crochet) {
                if k.colonne == c {
                    fin = c + 1;
                    encre = match (k.paire, k.profondeur % 3) {
                        (None, _) => t.danger,
                        (_, 0) => t.alerte,
                        (_, 1) => t.info,
                        _ => t.succes,
                    };
                } else {
                    fin = fin.min(k.colonne);
                }
            }
            self.polices.ecrire_code(
                &mut self.toile,
                ligne[c..fin].iter().copied(),
                x + d.cases((l, c)) as f32 * m.case,
                y,
                m.taille,
                encre.opacite(o),
            );
            c = fin;
        }
    }

    pub(crate) fn peindre_editeur(&mut self, i: usize, r: Rect, o: f32, visible: Rect) {
        let t = self.theme.clone();
        let e = &self.elements[i];
        let cle = Self::cle(e).to_string();
        // Sorti le temps de peindre : la toile et les polices restent libres.
        let Some(mut d) = self.documents.remove(&cle) else {
            return;
        };
        let m = self.mesure(e, &d);
        // Le texte a pu raccourcir depuis le dernier défilement.
        d.haut = d.haut.min(Self::haut_max(&m, &d));
        let actif = self.focus == Some(e.id);
        let survol = self.etats.get(&e.id).map_or(0.0, |s| s.survol);
        let fautes = e.noeud.editeur.as_ref().map(|e| e.fautes.clone());
        let fautes = fautes.unwrap_or_default();
        let plus = e.noeud.editeur.clone().unwrap_or_default();
        // Une ligne à moitié défilée ne sort pas du cadre, son numéro non plus.
        self.toile.couper(visible.commun(&r));
        self.toile.rectangle(r, 0.0, t.surface.opacite(o));
        let haut = d.haut.round();
        let premiere = (haut / m.ligne) as usize;
        let combien = (r.h / m.ligne).ceil() as usize + 1;
        let derniere = (premiere + combien).min(d.nombre_de_rangees());
        let lignes: Vec<usize> = (premiere..derniere).map(|k| d.ligne_de(k)).collect();
        // Ce que cache un bloc replié se marque sur la ligne qui en reste.
        let y = |l: usize| r.y + d.rangee(l) as f32 * m.ligne - haut;
        let a_l_ecran = |l: &usize| (premiere..derniere).contains(&d.rangee(*l));
        let visible_ici = |l: &usize| a_l_ecran(l) && !d.cachee(*l);
        let x = |p: Place| m.zone.x + d.cases(p) as f32 * m.case - d.gauche;
        let retrait = (m.ligne - self.polices.ligne_de_code(m.taille)) / 2.0;
        let (a, b) = d.choix();
        if a == b && !plus.lecture {
            let ici = Rect::new(r.x, y(d.curseur.0), r.l, m.ligne);
            self.toile.rectangle(
                ici,
                0.0,
                t.relief.opacite(if actif { o * 0.6 } else { o * 0.3 }),
            );
        }
        if let Some(l) = plus.arret.filter(a_l_ecran) {
            let ici = Rect::new(r.x, y(l), r.l, m.ligne);
            self.toile.rectangle(ici, 0.0, t.alerte.opacite(o * 0.22));
        }
        for (l, ajoutee) in &plus.teintes {
            if visible_ici(l) {
                let encre = if *ajoutee { t.succes } else { t.danger };
                let ici = Rect::new(r.x, y(*l), r.l, m.ligne);
                self.toile.rectangle(ici, 0.0, encre.opacite(o * 0.16));
                let bord = Rect::new(r.x, y(*l), 3.0, m.ligne);
                self.toile.rectangle(bord, 0.0, encre.opacite(o));
            }
        }
        for l in &plus.marques {
            if a_l_ecran(l) {
                let bord = Rect::new(m.zone.x - TRAIT, y(*l), 3.0, m.ligne);
                self.toile.rectangle(bord, 1.0, t.info.opacite(o));
            }
        }
        for l in plus.points.iter().filter(|l| a_l_ecran(l)) {
            let o = if d.cachee(*l) { o * 0.45 } else { o };
            let g = 5.0;
            let rond = Rect::new(r.x + 6.0, y(*l) + m.ligne / 2.0 - g, 2.0 * g, 2.0 * g);
            self.toile.rectangle(rond, g, t.danger.opacite(o));
        }
        for &l in &lignes {
            if plus.lecture {
                break;
            }
            let numero = (l + 1).to_string();
            let large = numero.len() as f32 * m.case;
            let faute = fautes.iter().any(|(p, _)| d.ligne_de(d.rangee(p.0)) == l);
            let encre = match (faute, l == d.curseur.0) {
                (true, _) => t.danger,
                (_, true) => t.texte,
                _ => t.discret,
            };
            self.polices.ecrire_code(
                &mut self.toile,
                numero.chars(),
                m.zone.x - APRES_NUMEROS - large,
                y(l) + retrait,
                m.taille,
                encre.opacite(o),
            );
            // Le chevron se montre sous la souris, ou sur un bloc replié.
            let plie = d.plis.contains(&l);
            let force = if plie { 1.0 } else { survol };
            if force > 0.0 && d.bloc(l).is_some() {
                let cote = 12.0;
                self.icone(
                    if plie { "plié" } else { "déplié" },
                    m.zone.x - CHEVRON,
                    y(l) + (m.ligne - cote) / 2.0,
                    cote,
                    if plie { t.accent } else { t.discret }.opacite(o * force),
                );
            }
        }
        self.toile.couper(visible.commun(&m.zone));
        // Un trait par niveau : les blocs se suivent de l'œil.
        let mut niveaux = 0;
        for &l in &lignes {
            if plus.lecture {
                break;
            }
            let ligne = &d.lignes[l];
            let vides = ligne.iter().take_while(|c| **c == ' ').count();
            if vides < ligne.len() {
                niveaux = vides.div_ceil(RETRAIT);
            } else if niveaux > 0 {
                // Une ligne vide garde les traits du bloc, s'il continue après elle.
                let suite = d.lignes[l..].iter().take(100).find_map(|s| {
                    let vides = s.iter().take_while(|c| **c == ' ').count();
                    (vides < s.len()).then(|| vides.div_ceil(RETRAIT))
                });
                niveaux = niveaux.min(suite.unwrap_or(0));
            }
            for k in 0..niveaux {
                let ici = (m.zone.x + (k * RETRAIT) as f32 * m.case - d.gauche).round();
                let fil = Rect::new(ici, y(l), 1.0, m.ligne);
                self.toile.rectangle(fil, 0.0, t.bordure.opacite(o * 0.55));
            }
        }
        let choix = d.tous_les_choix();
        for &l in &lignes {
            let ligne = &d.lignes[l];
            if d.plis.contains(&l) {
                let fond = Rect::new(m.zone.x, y(l), m.zone.l, m.ligne);
                self.toile.rectangle(fond, 0.0, t.accent.opacite(o * 0.07));
                let bout = x((l, ligne.len())) + m.case * 0.8;
                let h = (m.ligne * 0.62).round();
                let pastille = Rect::new(bout, y(l) + (m.ligne - h) / 2.0, m.case * 2.8, h);
                self.toile
                    .rectangle(pastille, 4.0, t.accent.opacite(o * 0.2));
                for k in 0..3 {
                    let milieu = bout + m.case * (0.7 + 0.7 * k as f32);
                    let point = Rect::new(milieu - 1.0, y(l) + m.ligne / 2.0 - 1.0, 2.0, 2.0);
                    self.toile.rectangle(point, 1.0, t.accent.opacite(o));
                }
            }
            for (a, b) in choix
                .iter()
                .filter(|(a, b)| a != b && (a.0..=b.0).contains(&l))
            {
                let (a, b) = (*a, *b);
                let debut = if l == a.0 { x(a) } else { x((l, 0)) };
                // Le retour à la ligne choisi se voit aussi.
                let fin = match l == b.0 {
                    true => x(b),
                    false => x((l, ligne.len())) + m.case * 0.6,
                };
                let zone = Rect::new(debut, y(l), fin - debut, m.ligne);
                let force = if actif { 0.28 } else { 0.16 };
                self.toile.rectangle(zone, 0.0, t.accent.opacite(o * force));
            }
            self.peindre_le_code(&d, l, &m, (x((l, 0)), y(l) + retrait), o);
        }
        for ((l, c), long) in &fautes {
            if *l < d.lignes.len() && visible_ici(l) {
                let c = (*c).min(d.lignes[*l].len());
                let fin = (c + long.max(&1)).min(d.lignes[*l].len().max(c + 1));
                let debut = x((*l, c));
                let large = (fin - c) as f32 * m.case;
                let trait_ = Rect::new(debut, y(*l) + m.ligne - 3.0, large.max(6.0), 2.0);
                self.toile.rectangle(trait_, 1.0, t.danger.opacite(o));
            }
        }
        let place = match plus.terminal {
            true => plus.curseur,
            false => (actif && !plus.lecture).then_some(d.curseur),
        };
        if let Some(p) = place.filter(|p| visible_ici(&p.0)) {
            // Sans le clavier, le curseur d'un terminal s'efface à demi.
            let o = if actif { o } else { o * 0.35 };
            let curseur = Rect::new(x(p).round() - 1.0, y(p.0) + 2.0, 2.0, m.ligne - 4.0);
            self.toile.rectangle(curseur, 0.0, t.texte.opacite(o));
        }
        if actif && !plus.lecture {
            for (p, _) in &d.autres {
                let p = d.borner(*p);
                if visible_ici(&p.0) {
                    let ici = Rect::new(x(p).round() - 1.0, y(p.0) + 2.0, 2.0, m.ligne - 4.0);
                    self.toile.rectangle(ici, 0.0, t.accent.opacite(o));
                }
            }
        }
        if !plus.lecture {
            if let Some((a, b)) = d.paire() {
                for p in [a, b] {
                    if visible_ici(&p.0) {
                        let ici = Rect::new(x(p), y(p.0) + m.ligne - 3.0, m.case, 2.0);
                        self.toile.rectangle(ici, 0.0, t.texte.opacite(o * 0.8));
                    }
                }
            }
        }
        let propose = plus.fantome.as_ref();
        if let Some((p, suite)) = propose.filter(|(p, _)| place == Some(*p) && visible_ici(&p.0)) {
            let encre = t.discret.opacite(o);
            let mut lignes = suite.split('\n');
            let premier = lignes.next().unwrap_or_default();
            let debut = (x(*p), y(p.0) + retrait);
            let toile = &mut self.toile;
            self.polices
                .ecrire_code(toile, premier.chars(), debut.0, debut.1, m.taille, encre);
            let lignes: Vec<&str> = lignes.collect();
            // Les lignes suivantes se posent sur le code, sans le déplacer.
            let haut = y(p.0) + m.ligne;
            let h = lignes.len() as f32 * m.ligne;
            let fond = Rect::new(m.zone.x, haut, m.zone.l, h);
            toile.rectangle(fond, 0.0, t.relief.opacite(o));
            for (k, l) in lignes.iter().enumerate() {
                let ici = haut + k as f32 * m.ligne + retrait;
                let gauche = x((p.0, 0));
                self.polices
                    .ecrire_code(toile, l.chars(), gauche, ici, m.taille, encre);
            }
        }
        self.toile.couper(visible.commun(&r));
        let titres = match plus.lecture {
            true => Vec::new(),
            false => d.titres(d.ligne_de(premiere)),
        };
        if !titres.is_empty() {
            let large = r.l - m.mini;
            let h = titres.len() as f32 * m.ligne;
            let fond = Rect::new(r.x, r.y, large, h);
            self.toile.rectangle(fond, 0.0, t.surface.opacite(o));
            for (k, l) in titres.iter().enumerate() {
                let haut = r.y + k as f32 * m.ligne + retrait;
                let numero = (l + 1).to_string();
                self.polices.ecrire_code(
                    &mut self.toile,
                    numero.chars(),
                    m.zone.x - APRES_NUMEROS - numero.len() as f32 * m.case,
                    haut,
                    m.taille,
                    t.discret.opacite(o),
                );
                self.toile.couper(visible.commun(&m.zone));
                self.peindre_le_code(&d, *l, &m, (m.zone.x - d.gauche, haut), o);
                self.toile.couper(visible.commun(&r));
            }
            let bord = Rect::new(r.x, r.y + h, large, 1.0);
            self.toile.rectangle(bord, 0.0, t.bordure.opacite(o));
        }
        self.toile.couper(visible);
        if m.mini > 0.0 {
            self.peindre_la_miniature(r, &m, &d, o);
        }
        let trop = Self::haut_max(&m, &d);
        for ((l, _), _) in &fautes {
            // Toutes les fautes du fichier se voient au bord.
            let part = d.rangee(*l) as f32 / d.nombre_de_rangees() as f32;
            let marque = Rect::new(r.x + r.l - 4.0, r.y + part * (r.h - 4.0), 4.0, 3.0);
            self.toile.rectangle(marque, 0.0, t.danger.opacite(o));
        }
        if trop > 0.5 {
            let h = (r.h * r.h / (r.h + trop)).max(28.0);
            let place = r.y + (r.h - h) * (haut / trop).min(1.0);
            let barre = Rect::new(r.x + r.l - 9.0, place + 2.0, 6.0, h - 4.0);
            self.toile.rectangle(barre, 3.0, t.discret.opacite(o * 0.6));
        }
        self.documents.insert(cle, d);
    }

    /// Ce qui change l'image d'un éditeur, pour ne repeindre qu'à propos.
    pub(crate) fn resume_editeur(&self, e: &Element) -> (u64, u64, Place, Place, u32, u32) {
        self.documents
            .get(Self::cle(e))
            .map_or((0, 0, (0, 0), (0, 0), 0, 0), |d| {
                (
                    d.version,
                    d.pliage,
                    d.curseur,
                    d.ancre,
                    d.haut.to_bits(),
                    d.gauche.to_bits(),
                )
            })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn plusieurs_curseurs_ecrivent_ensemble() {
        let depart = "prix = 1\nafficher(prix, prix)\nfin";
        let mut d = Document::nouveau(depart);
        d.curseur = (1, 11);
        d.ancre = d.curseur;
        d.choisir_le_suivant();
        assert_eq!(d.choix(), ((1, 9), (1, 13)));
        d.choisir_le_suivant();
        assert_eq!(d.tous_les_choix(), [((1, 9), (1, 13)), ((1, 15), (1, 19))]);
        // Au bout du texte, la recherche reprend au début ; puis tout est pris.
        d.choisir_le_suivant();
        d.choisir_le_suivant();
        assert_eq!(d.tous_les_choix().len(), 3);
        d.partout(|d| d.ecrire("à"));
        d.partout(|d| d.ecrire("\n"));
        assert_eq!(d.texte(), "à\n = 1\nafficher(à\n, à\n)\nfin");
        // Une suite de gestes, faite de loin, garde chaque curseur à sa place.
        d.partout(|d| d.ecrire("b"));
        assert_eq!(d.texte(), "à\nb = 1\nafficher(à\nb, à\nb)\nfin");
        assert!(d.annuler() && d.annuler());
        assert_eq!(d.texte(), "à = 1\nafficher(à, à)\nfin");
        assert!(d.annuler());
        assert_eq!((d.texte().as_str(), d.plusieurs()), (depart, false));
        assert!(!d.annuler());
        assert!(d.retablir());
        assert_eq!(d.texte(), "à = 1\nafficher(à, à)\nfin");
    }

    #[test]
    fn les_curseurs_reunis_n_en_font_plus_qu_un() {
        let mut d = Document::nouveau("aa");
        (d.ancre, d.curseur) = ((0, 0), (0, 1));
        d.choisir_les_pareils();
        assert_eq!(d.extraits(), "a\na");
        d.partout(|d| d.ecrire(""));
        assert_eq!((d.texte().as_str(), d.plusieurs()), ("", false));
    }

    #[test]
    fn les_parentheses_se_relient() {
        let mut d = Document::nouveau("a(b[1], \")\")\n(c]");
        d.colorier(vec![vec![(8, 11, Encre::Texte)], vec![]]);
        let lus = |l: usize| -> Vec<_> {
            let k = d.crochets[l].iter();
            k.map(|k| (k.colonne, k.profondeur, k.paire)).collect()
        };
        assert_eq!(
            lus(0),
            [
                (1, 0, Some((0, 11))),
                (3, 1, Some((0, 5))),
                (5, 1, Some((0, 3))),
                (11, 0, Some((0, 1)))
            ]
        );
        // Une parenthèse seule reste sans vis-à-vis.
        assert!(lus(1).iter().all(|k| k.2.is_none()));
        d.curseur = (0, 2);
        assert_eq!(d.paire(), Some(((0, 1), (0, 11))));
        d.curseur = (1, 1);
        assert_eq!(d.paire(), None);
    }

    /// Les lignes que l'écran montrerait.
    fn vues(d: &Document) -> Vec<usize> {
        (0..d.nombre_de_rangees()).map(|r| d.ligne_de(r)).collect()
    }

    const PLIABLE: &str = "f(\n    x\n):\n    si x:\n        y\n\n    z\n\nfin\ng:\n    w";

    #[test]
    fn un_bloc_se_replie_et_se_deplie() {
        let mut d = Document::nouveau(PLIABLE);
        assert_eq!((d.bloc(0), d.bloc(2), d.bloc(3)), (Some(6), None, Some(4)));
        assert_eq!((d.bloc(5), d.bloc(8), d.bloc(10)), (None, None, None));
        // Depuis l'intérieur, le bloc le plus proche ; le curseur en sort.
        d.choisir((4, 3), (4, 3));
        d.replier();
        assert_eq!(vues(&d), [0, 1, 2, 3, 5, 6, 7, 8, 9, 10]);
        assert_eq!((d.curseur, d.ancre), ((3, 9), (3, 9)));
        assert_eq!((d.rangee(4), d.rangee(6)), (3, 5));
        assert!(d.cachee(4) && !d.cachee(5));
        d.tout_replier();
        assert_eq!((vues(&d), d.curseur), (vec![0, 7, 8, 9], (0, 2)));
        // Déplier le grand laisse le petit replié.
        d.replier();
        assert_eq!(vues(&d), [0, 1, 2, 3, 5, 6, 7, 8, 9]);
        d.tout_deplier();
        assert_eq!((vues(&d).len(), d.plis()), (11, 0));
    }

    #[test]
    fn un_curseur_rouvre_le_bloc_ou_il_entre() {
        let mut d = Document::nouveau(PLIABLE);
        d.tout_replier();
        d.choisir((4, 0), (4, 1));
        d.sortir_des_plis();
        assert!(!d.cachee(4));
        assert_eq!(vues(&d).last(), Some(&9));
    }

    #[test]
    fn les_plis_suivent_leurs_lignes() {
        let mut d = Document::nouveau(PLIABLE);
        d.basculer(9);
        d.remplacer((8, 0), (8, 0), "a\nb\n");
        assert_eq!(d.plis, BTreeSet::from([11]));
        // Une ligne neuve juste avant le titre le pousse avec son pli.
        d.remplacer((11, 0), (11, 0), "\n");
        assert_eq!(d.plis, BTreeSet::from([12]));
        assert!(d.annuler() && d.annuler());
        assert_eq!(
            (d.texte().as_str(), &d.plis),
            (PLIABLE, &BTreeSet::from([9]))
        );
        // Effacer le titre efface le pli.
        d.remplacer((9, 0), (10, 0), "");
        assert_eq!((d.plis(), d.montrees.len()), (0, 0));
    }

    #[test]
    fn un_bloc_replie_se_deplace_et_se_double_entier() {
        let mut d = Document::nouveau("a:\n    b\nc:\n    e\nf");
        d.tout_replier();
        d.choisir((0, 1), (0, 1));
        d.deplacer(true);
        assert_eq!(d.texte(), "c:\n    e\na:\n    b\nf");
        assert_eq!((vues(&d), d.curseur), (vec![0, 2, 4], (2, 1)));
        d.deplacer(false);
        assert_eq!(d.texte(), "a:\n    b\nc:\n    e\nf");
        assert_eq!((vues(&d), d.curseur), (vec![0, 2, 4], (0, 1)));
        d.dupliquer();
        assert_eq!(d.texte(), "a:\n    b\na:\n    b\nc:\n    e\nf");
        assert_eq!((vues(&d), d.curseur), (vec![0, 2, 4, 6], (2, 1)));
    }

    #[test]
    fn les_titres_des_blocs_entourent_une_ligne() {
        let d = Document::nouveau(
            "classe A:\n    fonction f(\n        x\n    ):\n        si x:\n\n            y\nz",
        );
        assert_eq!(d.titres(6), [0, 1, 4]);
        assert_eq!(d.titres(5), [0, 1, 4]);
        assert!(d.titres(7).is_empty());
        assert!(d.titres(0).is_empty());
    }

    fn hasard(graine: &mut u64) -> usize {
        *graine = graine.wrapping_mul(6364136223846793005).wrapping_add(1);
        (*graine >> 33) as usize
    }

    #[test]
    fn annuler_defait_n_importe_quelle_suite_de_gestes() {
        let mut g = 7;
        for _ in 0..200 {
            let depart = "un\n  deux :\n\ntrois é";
            let mut d = Document::nouveau(depart);
            for _ in 0..40 {
                let l = hasard(&mut g) % d.lignes.len();
                let p = d.borner((l, hasard(&mut g) % 9));
                d.curseur = p;
                if hasard(&mut g).is_multiple_of(2) {
                    d.ancre = p;
                } else {
                    d.ancre = d.borner(d.ancre);
                }
                match hasard(&mut g) % 9 {
                    0 => d.ecrire("x"),
                    1 => d.ecrire("a\nb\n"),
                    2 => d.ecrire(""),
                    3 => d.aller_a_la_ligne(),
                    4 => d.decaler(true),
                    5 => d.decaler(false),
                    6 => d.replier(),
                    7 => d.tout_replier(),
                    _ => {
                        let t = d.texte().replacen('u', "\nU", 1);
                        d.recevoir(&t);
                        assert_eq!(d.texte(), t);
                    }
                }
                // Les lignes montrées restent dans l'ordre, et le curseur en est.
                d.sortir_des_plis();
                assert!(!d.cachee(d.curseur.0) && !d.cachee(d.ancre.0));
                assert!(vues(&d).is_sorted_by(|a, b| a < b));
                assert!(vues(&d).iter().all(|l| *l < d.lignes.len()));
            }
            let fin = d.texte();
            while d.annuler() {}
            assert_eq!(d.texte(), depart);
            while d.retablir() {}
            assert_eq!(d.texte(), fin);
        }
    }

    #[test]
    fn le_retrait_suit_les_blocs() {
        let mut d = Document::nouveau("si vrai:");
        d.curseur = (0, 8);
        d.ancre = d.curseur;
        d.aller_a_la_ligne();
        d.ecrire("x");
        d.aller_a_la_ligne();
        assert_eq!(d.texte(), "si vrai:\n    x\n    ");
        d.decaler(false);
        assert_eq!(d.texte(), "si vrai:\n    x\n");
    }

    #[test]
    fn le_retrait_ne_s_ajoute_pas_a_celui_qui_suit() {
        let apres = |texte: &str, place: Place| {
            let mut d = Document::nouveau(texte);
            (d.curseur, d.ancre) = (place, place);
            d.aller_a_la_ligne();
            (d.texte(), d.curseur)
        };
        // Une ligne écrite devant une autre, déjà en retrait.
        let (texte, curseur) = apres("    exige x    renvoyer x", (0, 11));
        assert_eq!(
            (texte.as_str(), curseur),
            ("    exige x\n    renvoyer x", (1, 4))
        );
        assert_eq!(apres("si x:  y", (0, 5)).0, "si x:\n    y");
        // Au début ou au milieu de son retrait, la ligne descend telle quelle.
        assert_eq!(apres("    x", (0, 0)).0, "\n    x");
        assert_eq!(apres("    x", (0, 2)).0, "  \n    x");
    }

    #[test]
    fn chercher_fait_le_tour() {
        let mut d = Document::nouveau("Été\nété");
        assert!(d.chercher("été", false));
        assert_eq!(d.choix().0, (0, 0));
        assert!(d.chercher("été", false));
        assert_eq!(d.choix().0, (1, 0));
        assert!(d.chercher("été", false));
        assert_eq!(d.choix().0, (0, 0));
        assert!(d.chercher("été", true));
        assert_eq!(d.choix().0, (1, 0));
        assert!(!d.chercher("hiver", false));
        assert_eq!(d.remplacer_tout("été", "an"), 2);
        assert_eq!(d.texte(), "an\nan");
        assert!(d.annuler());
        assert_eq!(d.texte(), "Été\nété");
    }

    #[test]
    fn les_lignes_se_commentent_se_doublent_et_se_deplacent() {
        let mut d = Document::nouveau("a:\n    b\n\n    c\nfin");
        d.choisir((0, 0), (4, 0));
        d.commenter();
        assert_eq!(d.texte(), "# a:\n#     b\n\n#     c\nfin");
        d.commenter();
        assert_eq!(d.texte(), "a:\n    b\n\n    c\nfin");
        d.choisir((0, 1), (0, 1));
        d.dupliquer();
        assert_eq!(d.texte(), "a:\na:\n    b\n\n    c\nfin");
        assert_eq!(d.curseur, (1, 1));
        d.choisir((2, 0), (2, 0));
        d.deplacer(false);
        assert_eq!(d.texte(), "a:\n    b\na:\n\n    c\nfin");
        assert_eq!(d.curseur, (1, 0));
        d.deplacer(true);
        assert_eq!(d.texte(), "a:\na:\n    b\n\n    c\nfin");
    }

    #[test]
    fn une_place_au_dela_de_la_fin_vaut_la_fin() {
        let mut d = Document::nouveau("x=1\ny\n");
        d.remplacer((0, 0), (3, 0), "x = 1\ny\n");
        assert_eq!(d.texte(), "x = 1\ny\n");
        d.remplacer((9, 4), (12, 7), "fin");
        assert_eq!(d.texte(), "x = 1\ny\nfin");
        d.remplacer((1, 0), (1, 80), "z");
        assert_eq!(d.texte(), "x = 1\nz\nfin");
        while d.annuler() {}
        assert_eq!(d.texte(), "x=1\ny\n");
    }
}
