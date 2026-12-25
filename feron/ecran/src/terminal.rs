//! L'écran d'un terminal : reçoit ce qu'un programme écrit, avec ses ordres de
//! couleur et de déplacement, et garde le texte à montrer.
//!
//! Les couleurs du programme deviennent des [`Encre`] : le thème choisit la
//! teinte exacte, et le contraste reste bon partout.

use crate::editeur::{Couleurs, Encre, Place};
use std::collections::VecDeque;

const PASSE_MAX: usize = 3000;

type Case = (char, Option<Encre>);
type Ligne = Vec<Case>;

const VIDE: Case = (' ', None);
/// Seconde moitié d'une lettre large ; elle ne se montre pas.
const SUITE: char = '\0';

#[derive(Default, PartialEq)]
enum Etat {
    #[default]
    Texte,
    Echappement,
    /// Un jeu de lettres suit : on l'ignore.
    Jeu,
    /// Ordre commencé par « ESC [ ».
    Ordre,
    /// Titre de fenêtre et autres messages, jusqu'à leur fin.
    Message,
    FinDeMessage,
}

pub struct Terminal {
    colonnes: usize,
    rangs: usize,
    passe: VecDeque<Ligne>,
    ecran: Vec<Ligne>,
    /// Rang et colonne ; la colonne peut valoir la largeur, avant un retour.
    curseur: Place,
    garde: Place,
    /// Écran ordinaire, mis de côté par un programme en pleine fenêtre.
    dessous: Option<(Vec<Ligne>, Place)>,
    marges: (usize, usize),
    encre: Option<Encre>,
    pub curseur_visible: bool,
    /// Le programme veut distinguer ce qui est collé de ce qui est tapé.
    pub colle_encadre: bool,
    etat: Etat,
    ordre: String,
    /// Octets d'une lettre pas encore complète.
    attente: Vec<u8>,
    /// Ce que le terminal doit répondre au programme.
    reponse: String,
}

/// Place que prend une lettre : 0, 1 ou 2 cases.
fn largeur(c: char) -> usize {
    match c as u32 {
        0x300..=0x36F | 0x200B..=0x200F | 0xFE00..=0xFE0F | 0x20D0..=0x20FF => 0,
        0x1100..=0x115F
        | 0x2E80..=0x303E
        | 0x3041..=0xA4CF
        | 0xAC00..=0xD7A3
        | 0xF900..=0xFAFF
        | 0xFE30..=0xFE6F
        | 0xFF00..=0xFF60
        | 0xFFE0..=0xFFE6
        | 0x1F300..=0x1F64F
        | 0x1F680..=0x1F6FF
        | 0x1F900..=0x1F9FF
        | 0x20000..=0x3FFFD => 2,
        _ => 1,
    }
}

/// Les huit couleurs de base : noir, rouge, vert, jaune, bleu, violet, cyan, blanc.
fn de_base(n: usize) -> Option<Encre> {
    match n {
        0 => Some(Encre::Commentaire),
        1 => Some(Encre::Faute),
        2 => Some(Encre::Texte),
        3 => Some(Encre::Nombre),
        4 | 6 => Some(Encre::Mot),
        5 => Some(Encre::Appel),
        _ => None,
    }
}

/// La couleur de base la plus proche d'un mélange de rouge, vert et bleu.
fn proche(r: usize, v: usize, b: usize) -> Option<Encre> {
    let (haut, bas) = (r.max(v).max(b), r.min(v).min(b));
    if haut - bas < 40 {
        return de_base(if haut < 160 { 0 } else { 7 });
    }
    let seuil = bas + (haut - bas) / 2;
    let n = usize::from(r > seuil) + 2 * usize::from(v > seuil) + 4 * usize::from(b > seuil);
    de_base(n)
}

fn parmi_256(n: usize) -> Option<Encre> {
    match n {
        0..=7 => de_base(n),
        8..=15 => de_base(n - 8),
        16..=231 => {
            let n = n - 16;
            proche(n / 36 * 51, n / 6 % 6 * 51, n % 6 * 51)
        }
        _ => de_base(if n < 246 { 0 } else { 7 }),
    }
}

impl Terminal {
    pub fn nouveau(colonnes: usize, rangs: usize) -> Self {
        let (colonnes, rangs) = (colonnes.max(2), rangs.max(1));
        Self {
            colonnes,
            rangs,
            passe: VecDeque::new(),
            ecran: vec![vec![VIDE; colonnes]; rangs],
            curseur: (0, 0),
            garde: (0, 0),
            dessous: None,
            marges: (0, rangs - 1),
            encre: None,
            curseur_visible: true,
            colle_encadre: false,
            etat: Etat::Texte,
            ordre: String::new(),
            attente: Vec::new(),
            reponse: String::new(),
        }
    }

    pub fn taille(&self) -> (usize, usize) {
        (self.colonnes, self.rangs)
    }

    pub fn redimensionner(&mut self, colonnes: usize, rangs: usize) {
        let (colonnes, rangs) = (colonnes.max(2), rangs.max(1));
        while self.ecran.len() > rangs {
            // Les lignes vides du bas partent d'abord, puis celles du haut.
            if self.curseur.0 + 1 < self.ecran.len() {
                self.ecran.pop();
            } else {
                let l = self.ecran.remove(0);
                self.ranger(l);
                self.curseur.0 = self.curseur.0.saturating_sub(1);
            }
        }
        self.ecran.resize(rangs, Vec::new());
        self.ecran.iter_mut().for_each(|l| l.resize(colonnes, VIDE));
        if let Some((dessous, place)) = &mut self.dessous {
            dessous.resize(rangs, Vec::new());
            dessous.iter_mut().for_each(|l| l.resize(colonnes, VIDE));
            *place = (place.0.min(rangs - 1), place.1.min(colonnes - 1));
        }
        (self.colonnes, self.rangs) = (colonnes, rangs);
        self.marges = (0, rangs - 1);
        self.curseur = (
            self.curseur.0.min(rangs - 1),
            self.curseur.1.min(colonnes - 1),
        );
        self.garde = (self.garde.0.min(rangs - 1), self.garde.1.min(colonnes - 1));
    }

    fn ranger(&mut self, l: Ligne) {
        if self.dessous.is_some() {
            return;
        }
        self.passe.push_back(l);
        if self.passe.len() > PASSE_MAX {
            self.passe.pop_front();
        }
    }

    /// Reçoit ce que le programme écrit ; une lettre peut arriver en deux fois.
    pub fn ecrire(&mut self, octets: &[u8]) {
        self.attente.extend_from_slice(octets);
        let octets = std::mem::take(&mut self.attente);
        let mut reste = octets.as_slice();
        while !reste.is_empty() {
            let (bon, faute) = match std::str::from_utf8(reste) {
                Ok(t) => (t.len(), 0),
                Err(e) => match e.error_len() {
                    Some(n) => (e.valid_up_to(), n),
                    None => {
                        self.attente = reste[e.valid_up_to()..].to_vec();
                        (e.valid_up_to(), self.attente.len())
                    }
                },
            };
            let texte = std::str::from_utf8(&reste[..bon]).unwrap_or_default();
            texte.chars().for_each(|c| self.lettre(c));
            if faute > 0 && self.attente.is_empty() {
                self.lettre('\u{FFFD}');
            }
            reste = &reste[bon + faute..];
        }
    }

    pub fn reponse(&mut self) -> String {
        std::mem::take(&mut self.reponse)
    }

    fn lettre(&mut self, c: char) {
        match self.etat {
            Etat::Texte => match c {
                '\x1b' => self.etat = Etat::Echappement,
                '\r' => self.curseur.1 = 0,
                '\n' | '\x0b' | '\x0c' => self.descendre(),
                '\x08' => {
                    self.curseur.1 = self.curseur.1.min(self.colonnes - 1).saturating_sub(1);
                }
                '\t' => self.curseur.1 = (self.curseur.1 / 8 * 8 + 8).min(self.colonnes - 1),
                c if c.is_control() => {}
                c => self.poser(c),
            },
            Etat::Echappement => {
                self.etat = Etat::Texte;
                match c {
                    '[' => {
                        self.ordre.clear();
                        self.etat = Etat::Ordre;
                    }
                    ']' | 'P' | '_' | '^' | 'X' => self.etat = Etat::Message,
                    '(' | ')' | '*' | '+' | '#' | '%' => self.etat = Etat::Jeu,
                    '7' => self.garde = self.curseur,
                    '8' => self.curseur = self.garde,
                    'D' => self.descendre(),
                    'E' => {
                        self.curseur.1 = 0;
                        self.descendre();
                    }
                    'M' if self.curseur.0 == self.marges.0 => {
                        self.inserer_lignes(self.marges.0, 1);
                    }
                    'M' => self.curseur.0 = self.curseur.0.saturating_sub(1),
                    'c' => {
                        let passe = std::mem::take(&mut self.passe);
                        *self = Self::nouveau(self.colonnes, self.rangs);
                        self.passe = passe;
                    }
                    _ => {}
                }
            }
            Etat::Jeu => self.etat = Etat::Texte,
            Etat::Message => match c {
                '\x07' => self.etat = Etat::Texte,
                '\x1b' => self.etat = Etat::FinDeMessage,
                _ => {}
            },
            Etat::FinDeMessage => {
                self.etat = if c == '\\' {
                    Etat::Texte
                } else {
                    Etat::Message
                };
            }
            Etat::Ordre => match c {
                '\x1b' => self.etat = Etat::Echappement,
                '@'..='~' => {
                    self.etat = Etat::Texte;
                    let ordre = std::mem::take(&mut self.ordre);
                    self.obeir(&ordre, c);
                }
                // Un ordre sans fin ne remplit pas la mémoire.
                c if self.ordre.len() < 256 => self.ordre.push(c),
                _ => {}
            },
        }
    }

    fn poser(&mut self, c: char) {
        let large = largeur(c);
        if large == 0 {
            return;
        }
        if self.curseur.1 + large > self.colonnes {
            self.curseur.1 = 0;
            self.descendre();
        }
        let (l, col) = self.curseur;
        self.ecran[l][col] = (c, self.encre);
        if large == 2 {
            self.ecran[l][col + 1] = (SUITE, self.encre);
        }
        self.curseur.1 += large;
    }

    fn descendre(&mut self) {
        let (haut, bas) = self.marges;
        if self.curseur.0 == bas {
            let l = self.ecran.remove(haut);
            if haut == 0 {
                self.ranger(l);
            }
            self.ecran.insert(bas, vec![VIDE; self.colonnes]);
        } else if self.curseur.0 + 1 < self.rangs {
            self.curseur.0 += 1;
        }
    }

    fn inserer_lignes(&mut self, ou: usize, n: usize) {
        let bas = self.marges.1;
        if ou < self.marges.0 || ou > bas {
            return;
        }
        for _ in 0..n.min(bas - ou + 1) {
            self.ecran.remove(bas);
            self.ecran.insert(ou, vec![VIDE; self.colonnes]);
        }
    }

    fn oter_lignes(&mut self, ou: usize, n: usize) {
        let bas = self.marges.1;
        if ou < self.marges.0 || ou > bas {
            return;
        }
        for _ in 0..n.min(bas - ou + 1) {
            self.ecran.remove(ou);
            self.ecran.insert(bas, vec![VIDE; self.colonnes]);
        }
    }

    fn obeir(&mut self, ordre: &str, fin: char) {
        let prive = ordre.starts_with(['?', '>', '=', '<']);
        let nombres: Vec<usize> = ordre
            .trim_start_matches(['?', '>', '=', '<'])
            .split([';', ':'])
            .map(|n| n.parse().unwrap_or(0))
            .collect();
        let n = nombres[0];
        let un = n.clamp(1, 9999);
        let (l, c) = (self.curseur.0, self.curseur.1.min(self.colonnes - 1));
        let (rangs, colonnes) = (self.rangs, self.colonnes);
        if prive {
            match fin {
                'h' | 'l' => nombres.iter().for_each(|n| self.regler(*n, fin == 'h')),
                _ => {}
            }
            return;
        }
        match fin {
            'A' => self.curseur = (l.saturating_sub(un), c),
            'B' | 'e' => self.curseur = ((l + un).min(rangs - 1), c),
            'C' | 'a' => self.curseur = (l, (c + un).min(colonnes - 1)),
            'D' => self.curseur = (l, c.saturating_sub(un)),
            'E' => self.curseur = ((l + un).min(rangs - 1), 0),
            'F' => self.curseur = (l.saturating_sub(un), 0),
            'G' | '`' => self.curseur = (l, (un - 1).min(colonnes - 1)),
            'd' => self.curseur = ((un - 1).min(rangs - 1), c),
            'H' | 'f' => {
                let colonne = nombres.get(1).copied().unwrap_or(1).max(1);
                self.curseur = ((un - 1).min(rangs - 1), (colonne - 1).min(colonnes - 1));
            }
            'J' => {
                match n {
                    0 => {
                        self.ecran[l][c..].fill(VIDE);
                        self.ecran[l + 1..].iter_mut().for_each(|l| l.fill(VIDE));
                    }
                    1 => {
                        self.ecran[l][..=c].fill(VIDE);
                        self.ecran[..l].iter_mut().for_each(|l| l.fill(VIDE));
                    }
                    3 => self.passe.clear(),
                    _ => self.ecran.iter_mut().for_each(|l| l.fill(VIDE)),
                };
            }
            'K' => match n {
                0 => self.ecran[l][c..].fill(VIDE),
                1 => self.ecran[l][..=c].fill(VIDE),
                _ => self.ecran[l].fill(VIDE),
            },
            'X' => self.ecran[l][c..(c + un).min(colonnes)].fill(VIDE),
            'P' => {
                let ligne = &mut self.ecran[l];
                ligne.drain(c..(c + un).min(colonnes));
                ligne.resize(colonnes, VIDE);
            }
            '@' => {
                let ligne = &mut self.ecran[l];
                let place = un.min(colonnes - c);
                ligne.splice(c..c, std::iter::repeat_n(VIDE, place));
                ligne.truncate(colonnes);
            }
            'L' => self.inserer_lignes(l, un),
            'M' => self.oter_lignes(l, un),
            'S' => self.oter_lignes(self.marges.0, un),
            'T' => self.inserer_lignes(self.marges.0, un),
            'r' => {
                let bas = nombres.get(1).copied().filter(|b| *b > 0).unwrap_or(rangs);
                let (haut, bas) = (un - 1, bas.min(rangs) - 1);
                self.marges = if haut < bas {
                    (haut, bas)
                } else {
                    (0, rangs - 1)
                };
                self.curseur = (0, 0);
            }
            's' => self.garde = self.curseur,
            'u' => self.curseur = self.garde,
            'm' => self.colorer(&nombres),
            // Le programme demande qui est là, et où est le curseur.
            'c' => self.reponse.push_str("\x1b[?61c"),
            'n' if n == 5 => self.reponse.push_str("\x1b[0n"),
            'n' if n == 6 => {
                self.reponse.push_str(&format!("\x1b[{};{}R", l + 1, c + 1));
            }
            _ => {}
        }
    }

    fn regler(&mut self, quoi: usize, oui: bool) {
        match quoi {
            25 => self.curseur_visible = oui,
            2004 => self.colle_encadre = oui,
            47 | 1047 | 1049 => match (oui, self.dessous.is_some()) {
                (true, false) => {
                    let neuf = vec![vec![VIDE; self.colonnes]; self.rangs];
                    let avant = std::mem::replace(&mut self.ecran, neuf);
                    self.dessous = Some((avant, self.curseur));
                }
                (false, true) => {
                    if let Some((avant, place)) = self.dessous.take() {
                        (self.ecran, self.curseur) = (avant, place);
                    }
                }
                _ => {}
            },
            _ => {}
        }
    }

    fn colorer(&mut self, nombres: &[usize]) {
        let mut suite = nombres.iter().copied();
        while let Some(n) = suite.next() {
            match n {
                0 | 39 => self.encre = None,
                2 => self.encre = self.encre.or(Some(Encre::Commentaire)),
                30..=37 => self.encre = de_base(n - 30),
                90..=97 => self.encre = de_base(n - 90),
                38 | 48 => {
                    let choix = match suite.next() {
                        Some(5) => suite.next().and_then(parmi_256),
                        Some(2) => {
                            let mut un = || suite.next().unwrap_or(0).min(255);
                            proche(un(), un(), un())
                        }
                        _ => None,
                    };
                    if n == 38 {
                        self.encre = choix;
                    }
                }
                _ => {}
            }
        }
    }

    /// Place du curseur dans le texte entier, historique compris.
    pub fn place(&self) -> Place {
        let (l, c) = self.curseur;
        let ligne = &self.ecran[l];
        let c = c.min(self.colonnes);
        let caches = ligne[..c].iter().filter(|c| c.0 == SUITE).count();
        (self.passe.len() + l, c - caches)
    }

    /// Le texte à montrer, sans les blancs du bout, et ses couleurs.
    pub fn montrer(&self) -> (String, Couleurs) {
        let place = self.place();
        let pleine = |l: &Ligne| l.iter().any(|c| c.0 != ' ');
        let fin = self.ecran.iter().rposition(pleine).unwrap_or(0);
        let fin = self.passe.len() + fin.max(self.curseur.0) + 1;
        let mut texte = String::new();
        let mut couleurs = Couleurs::with_capacity(fin);
        for (i, l) in self.passe.iter().chain(&self.ecran).take(fin).enumerate() {
            if i > 0 {
                texte.push('\n');
            }
            let mut cases: Vec<Case> = l.iter().copied().filter(|c| c.0 != SUITE).collect();
            let long = cases.iter().rposition(|c| c.0 != ' ').map_or(0, |p| p + 1);
            // Le curseur a besoin de ses blancs pour être à sa place.
            cases.resize(
                if i == place.0 {
                    long.max(place.1)
                } else {
                    long
                },
                VIDE,
            );
            let mut morceaux: Vec<(usize, usize, Encre)> = Vec::new();
            for (k, (c, encre)) in cases.iter().enumerate() {
                texte.push(*c);
                let Some(e) = encre else { continue };
                match morceaux.last_mut() {
                    Some(m) if m.1 == k && m.2 == *e => m.1 = k + 1,
                    _ => morceaux.push((k, k + 1, *e)),
                }
            }
            couleurs.push(morceaux);
        }
        (texte, couleurs)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn apres(t: &str) -> Terminal {
        let mut e = Terminal::nouveau(10, 3);
        e.ecrire(t.as_bytes());
        e
    }

    #[test]
    fn le_texte_se_place_et_defile() {
        let e = apres("un\r\ndeux\r\ntrois\r\nquatre");
        // La première ligne est passée dans l'historique.
        assert_eq!(e.montrer().0, "un\ndeux\ntrois\nquatre");
        assert_eq!(e.place(), (3, 6));
        // Une ligne trop longue continue dessous, seulement quand il le faut.
        let mut e = apres("0123456789");
        assert_eq!(e.montrer().0, "0123456789");
        e.ecrire(b"a");
        assert_eq!(e.montrer().0, "0123456789\na");
    }

    #[test]
    fn les_ordres_effacent_et_deplacent() {
        assert_eq!(apres("abcdef\x1b[3G\x1b[K").montrer().0, "ab");
        assert_eq!(apres("abcdef\x1b[2G\x1b[2P").montrer().0, "adef");
        assert_eq!(apres("abc\x1b[1G\x1b[2@x").montrer().0, "x abc");
        assert_eq!(apres("a\r\nb\r\nc\x1b[2;1H\x1b[M").montrer().0, "a\nc");
        assert_eq!(apres("a\r\nb\x1b[1;1H\x1b[Lz").montrer().0, "z\na\nb");
        assert_eq!(apres("abc\x1b[2J\x1b[H").montrer().0, "");
        // Un titre de fenêtre ne s'écrit pas.
        assert_eq!(
            apres("\x1b]0;titre\x07ok\x1b]0;b\x1b\\!").montrer().0,
            "ok!"
        );
    }

    #[test]
    fn les_couleurs_deviennent_des_encres() {
        let (texte, c) = apres("\x1b[31mnon\x1b[0m \x1b[38;5;2moui\x1b[m").montrer();
        assert_eq!(texte, "non oui");
        assert_eq!(c[0], [(0, 3, Encre::Faute), (4, 7, Encre::Texte)]);
        // Une couleur de fond ne change pas celle du texte.
        assert!(apres("\x1b[48;2;255;0;0mx").montrer().1[0].is_empty());
        assert_eq!(
            apres("\x1b[38;2;250;30;20mx").montrer().1[0][0].2,
            Encre::Faute
        );
    }

    #[test]
    fn un_programme_en_pleine_fenetre_rend_l_ecran() {
        let mut e = apres("avant\x1b[?1049h\x1b[Hdedans");
        assert_eq!(e.montrer().0, "dedans");
        e.ecrire(b"\x1b[?1049l");
        assert_eq!(e.montrer().0, "avant");
    }

    #[test]
    fn une_lettre_coupee_et_une_lettre_large() {
        let mut e = Terminal::nouveau(10, 3);
        e.ecrire(&[b'a', 0xC3]);
        e.ecrire(&[0xA9]);
        assert_eq!(e.montrer().0, "aé");
        e.ecrire("日b".as_bytes());
        assert_eq!(e.montrer().0, "aé日b");
        assert_eq!(e.place(), (0, 4));
        // Un octet perdu ne bloque pas la suite.
        e.ecrire(&[0xFF, b'z']);
        assert_eq!(e.montrer().0, "aé日b\u{FFFD}z");
    }

    #[test]
    fn rien_ne_fait_tomber_l_ecran() {
        // Des ordres quelconques, tirés d'une suite toujours la même.
        let mut graine = 12345u32;
        let mut e = Terminal::nouveau(7, 4);
        let ordres = "ABCDEFGHJKLMPSTXdfhlmnrsu@";
        for i in 0..20_000 {
            graine = graine.wrapping_mul(1_103_515_245).wrapping_add(12345);
            let n = (graine >> 16) as usize;
            let fin = ordres.as_bytes()[n % ordres.len()] as char;
            let t = match n % 5 {
                0 => "日x\n".to_string(),
                1 => format!("\x1b[?{}{fin}", [1, 25, 1049][n % 3]),
                2 => "\x1bM\x1b7\x1b8\t\x08".into(),
                _ => format!("\x1b[{};{}{fin}", n % 11, n % 13),
            };
            e.ecrire(t.as_bytes());
            if i % 50 == 0 {
                e.redimensionner(1 + n % 12, n % 7);
                let (texte, couleurs) = e.montrer();
                assert_eq!(texte.split('\n').count(), couleurs.len());
                assert!(e.place().0 < couleurs.len());
            }
        }
    }

    #[test]
    fn le_terminal_repond_aux_questions() {
        let mut e = apres("ab\x1b[6n");
        assert_eq!(e.reponse(), "\x1b[1;3R");
        assert_eq!(e.reponse(), "");
    }
}
