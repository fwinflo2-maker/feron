//! Expressions régulières du module `motifs`.
//!
//! Toutes les possibilités avancent ensemble dans le texte, un caractère à la
//! fois. Une recherche prend donc au plus un temps proportionnel à la taille du
//! texte et à celle du motif. En
//! contrepartie, il n'y a ni renvoi à un groupe (`\1`), ni regard alentour.

/// Taille d'un motif, une fois ses répétitions développées.
const INSTRUCTIONS_MAX: usize = 5000;
const IMBRICATION_MAX: usize = 100;
const REPETITIONS_MAX: usize = 1000;
const ABSENT: usize = usize::MAX;

#[derive(Clone, Copy)]
enum Genre {
    Chiffre,
    Mot,
    Blanc,
}

#[derive(Clone, Default)]
struct Ensemble {
    sauf: bool,
    plages: Vec<(char, char)>,
    genres: Vec<(Genre, bool)>,
}

#[derive(Clone, Copy)]
enum Ancre {
    Debut,
    Fin,
    DebutLigne,
    FinLigne,
    Bord,
    PasBord,
}

enum Noeud {
    Vide,
    Un(Ensemble),
    Ancre(Ancre),
    Suite(Vec<Noeud>),
    Choix(Vec<Noeud>),
    /// Contenu, minimum, maximum, et vrai pour en prendre le plus possible.
    Repete(Box<Noeud>, usize, Option<usize>, bool),
    Groupe(Box<Noeud>, usize),
}

enum Instruction {
    Un(Ensemble),
    Ancre(Ancre),
    Noter(usize),
    /// Deux suites possibles, la préférée d'abord.
    Choix(usize, usize),
    Aller(usize),
    Gagne,
}

pub struct Motif {
    programme: Vec<Instruction>,
    sans_casse: bool,
    entier: bool,
    /// Nom de chaque groupe, dans l'ordre des parenthèses.
    pub groupes: Vec<Option<String>>,
}

/// Début et fin de chaque groupe, en octets. Le groupe 0 est tout le passage.
pub type Passage = Vec<Option<(usize, usize)>>;

fn chiffre(c: char) -> bool {
    c.is_ascii_digit()
}

fn mot(c: char) -> bool {
    c.is_alphanumeric() || c == '_'
}

/// La même lettre en minuscule, si elle en a une seule.
fn minuscule(c: char) -> char {
    let mut suite = c.to_lowercase();
    match (suite.next(), suite.next()) {
        (Some(m), None) => m,
        _ => c,
    }
}

fn majuscule(c: char) -> char {
    let mut suite = c.to_uppercase();
    match (suite.next(), suite.next()) {
        (Some(m), None) => m,
        _ => c,
    }
}

impl Ensemble {
    fn seul(c: char) -> Self {
        Self {
            plages: vec![(c, c)],
            ..Self::default()
        }
    }

    fn a(&self, c: char) -> bool {
        self.plages.iter().any(|(a, b)| (*a..=*b).contains(&c))
            || self.genres.iter().any(|(genre, voulu)| {
                *voulu
                    == match genre {
                        Genre::Chiffre => chiffre(c),
                        Genre::Mot => mot(c),
                        Genre::Blanc => c.is_whitespace(),
                    }
            })
    }

    fn accepte(&self, c: char, sans_casse: bool) -> bool {
        let trouve = self.a(c) || sans_casse && (self.a(minuscule(c)) || self.a(majuscule(c)));
        trouve != self.sauf
    }
}

struct Lecteur {
    motif: Vec<char>,
    pos: usize,
    profondeur: usize,
    groupes: Vec<Option<String>>,
    sans_casse: bool,
    lignes: bool,
    tout: bool,
}

type Lu<T> = Result<T, String>;

impl Lecteur {
    fn voir(&self) -> Option<char> {
        self.motif.get(self.pos).copied()
    }

    fn suit(&self, attendu: &str) -> bool {
        attendu
            .chars()
            .enumerate()
            .all(|(i, c)| self.motif.get(self.pos + i) == Some(&c))
    }

    fn prendre(&mut self, attendu: &str) -> bool {
        let suit = self.suit(attendu);
        if suit {
            self.pos += attendu.chars().count();
        }
        suit
    }

    fn faute<T>(&self, message: &str) -> Lu<T> {
        Err(format!("{message}, au caractère {}", self.pos + 1))
    }

    /// `(?i)` au début : sans tenir compte des majuscules ; `m` : `^` et `$` à
    /// chaque ligne ; `s` : le point accepte la fin de ligne.
    fn reglages(&mut self) {
        let mut fin = self.pos + 2;
        while matches!(self.motif.get(fin), Some('i' | 'm' | 's')) {
            fin += 1;
        }
        if self.suit("(?") && fin > self.pos + 2 && self.motif.get(fin) == Some(&')') {
            for c in &self.motif[self.pos + 2..fin] {
                match c {
                    'i' => self.sans_casse = true,
                    'm' => self.lignes = true,
                    _ => self.tout = true,
                }
            }
            self.pos = fin + 1;
        }
    }

    fn choix(&mut self) -> Lu<Noeud> {
        self.profondeur += 1;
        if self.profondeur > IMBRICATION_MAX {
            return self.faute("trop de parenthèses imbriquées");
        }
        let mut branches = vec![self.suite()?];
        while self.prendre("|") {
            branches.push(self.suite()?);
        }
        self.profondeur -= 1;
        Ok(match branches.len() {
            1 => branches.remove(0),
            _ => Noeud::Choix(branches),
        })
    }

    fn suite(&mut self) -> Lu<Noeud> {
        let mut morceaux = Vec::new();
        while !matches!(self.voir(), None | Some('|' | ')')) {
            let debut = self.pos;
            let mut morceau = self.element()?;
            if let Some((minimum, maximum)) = self.repetition()? {
                if matches!(morceau, Noeud::Ancre(_)) {
                    self.pos = debut;
                    return self.faute("une position ne se répète pas");
                }
                let gourmand = !self.prendre("?");
                if self.repetition()?.is_some() {
                    return self.faute("deux répétitions se suivent");
                }
                morceau = Noeud::Repete(Box::new(morceau), minimum, maximum, gourmand);
            }
            morceaux.push(morceau);
        }
        Ok(match morceaux.len() {
            0 => Noeud::Vide,
            1 => morceaux.remove(0),
            _ => Noeud::Suite(morceaux),
        })
    }

    fn repetition(&mut self) -> Lu<Option<(usize, Option<usize>)>> {
        let bornes = match self.voir() {
            Some('*') => (0, None),
            Some('+') => (1, None),
            Some('?') => (0, Some(1)),
            Some('{') => {
                self.pos += 1;
                let Some(minimum) = self.nombre()? else {
                    return self.faute(
                        "un nombre est attendu après « { » ; écrivez \\{ pour ce caractère",
                    );
                };
                let maximum = match self.prendre(",") {
                    true => self.nombre()?,
                    false => Some(minimum),
                };
                if self.voir() != Some('}') {
                    return self.faute("« } » est attendu");
                }
                if maximum.is_some_and(|m| m < minimum) {
                    return self.faute("le maximum est plus petit que le minimum");
                }
                (minimum, maximum)
            }
            _ => return Ok(None),
        };
        self.pos += 1;
        Ok(Some(bornes))
    }

    fn nombre(&mut self) -> Lu<Option<usize>> {
        let mut lu = None;
        while let Some(c) = self.voir().and_then(|c| c.to_digit(10)) {
            let n = lu.unwrap_or(0) * 10 + c as usize;
            if n > REPETITIONS_MAX {
                return self.faute("1000 répétitions au plus");
            }
            lu = Some(n);
            self.pos += 1;
        }
        Ok(lu)
    }

    fn element(&mut self) -> Lu<Noeud> {
        let Some(c) = self.voir() else {
            return Ok(Noeud::Vide);
        };
        match c {
            '(' => return self.groupe(),
            '[' => return self.crochets().map(Noeud::Un),
            '\\' => return self.barre(),
            '*' | '+' | '?' | '{' => return self.faute("rien à répéter"),
            _ => {}
        }
        self.pos += 1;
        Ok(match c {
            '^' if self.lignes => Noeud::Ancre(Ancre::DebutLigne),
            '^' => Noeud::Ancre(Ancre::Debut),
            '$' if self.lignes => Noeud::Ancre(Ancre::FinLigne),
            '$' => Noeud::Ancre(Ancre::Fin),
            '.' if self.tout => Noeud::Un(Ensemble {
                sauf: true,
                ..Ensemble::default()
            }),
            '.' => Noeud::Un(Ensemble {
                sauf: true,
                ..Ensemble::seul('\n')
            }),
            _ => Noeud::Un(Ensemble::seul(c)),
        })
    }

    fn groupe(&mut self) -> Lu<Noeud> {
        let ouverture = self.pos;
        self.pos += 1;
        let mut numero = None;
        if self.prendre("?:") {
        } else if self.suit("?<=") || self.suit("?<!") || self.suit("?=") || self.suit("?!") {
            return self.faute("regarder autour n'est pas proposé");
        } else if self.prendre("?<") {
            let mut nom = String::new();
            while let Some(c) = self.voir().filter(|c| mot(*c)) {
                nom.push(c);
                self.pos += 1;
            }
            if nom.is_empty() || nom.starts_with(|c: char| c.is_numeric()) || !self.prendre(">") {
                return self.faute("un groupe nommé s'écrit (?<nom>...)");
            }
            if self.groupes.iter().flatten().any(|n| *n == nom) {
                return self.faute(&format!("le groupe « {nom} » existe déjà"));
            }
            self.groupes.push(Some(nom));
            numero = Some(self.groupes.len());
        } else if self.voir() == Some('?') {
            return self.faute("(? doit être suivi de : ou de <nom> ; les réglages vont au début");
        } else {
            self.groupes.push(None);
            numero = Some(self.groupes.len());
        }
        let contenu = self.choix()?;
        if !self.prendre(")") {
            self.pos = ouverture;
            return self.faute("cette parenthèse n'est pas fermée");
        }
        Ok(match numero {
            Some(n) => Noeud::Groupe(Box::new(contenu), n),
            // Garde le contenu entier si une répétition suit.
            None => Noeud::Suite(vec![contenu]),
        })
    }

    /// Un genre comme `\d`, ou le caractère que désigne la barre.
    fn echappe(&mut self) -> Lu<Ensemble> {
        self.pos += 1;
        let Some(c) = self.voir() else {
            return self.faute("il manque un caractère après la barre");
        };
        let genre = |genre, voulu| Ensemble {
            genres: vec![(genre, voulu)],
            ..Ensemble::default()
        };
        let lu = match c {
            'd' => genre(Genre::Chiffre, true),
            'D' => genre(Genre::Chiffre, false),
            'w' => genre(Genre::Mot, true),
            'W' => genre(Genre::Mot, false),
            's' => genre(Genre::Blanc, true),
            'S' => genre(Genre::Blanc, false),
            'n' => Ensemble::seul('\n'),
            't' => Ensemble::seul('\t'),
            'r' => Ensemble::seul('\r'),
            '1'..='9' => return self.faute("renvoyer à un groupe n'est pas proposé"),
            _ if mot(c) => return self.faute(&format!("\\{c} n'existe pas")),
            _ => Ensemble::seul(c),
        };
        self.pos += 1;
        Ok(lu)
    }

    fn barre(&mut self) -> Lu<Noeud> {
        for (ecrit, ancre) in [("\\b", Ancre::Bord), ("\\B", Ancre::PasBord)] {
            if self.prendre(ecrit) {
                return Ok(Noeud::Ancre(ancre));
            }
        }
        self.echappe().map(Noeud::Un)
    }

    fn crochets(&mut self) -> Lu<Ensemble> {
        let ouverture = self.pos;
        self.pos += 1;
        let mut ensemble = Ensemble {
            sauf: self.prendre("^"),
            ..Ensemble::default()
        };
        let mut premier = true;
        loop {
            let Some(c) = self.voir() else {
                self.pos = ouverture;
                return self.faute("ce crochet n'est pas fermé");
            };
            if c == ']' && !premier {
                self.pos += 1;
                return Ok(ensemble);
            }
            premier = false;
            let debut = self.un_du_crochet()?;
            let plage = self.voir() == Some('-')
                && !matches!(self.motif.get(self.pos + 1), None | Some(']'));
            if plage {
                self.pos += 1;
                let fin = self.un_du_crochet()?;
                match (&debut.plages[..], &fin.plages[..]) {
                    ([(a, _)], [(b, _)]) if a <= b => ensemble.plages.push((*a, *b)),
                    _ => return self.faute("cet intervalle est impossible"),
                }
            } else {
                ensemble.plages.extend(debut.plages);
                ensemble.genres.extend(debut.genres);
            }
        }
    }

    fn un_du_crochet(&mut self) -> Lu<Ensemble> {
        match self.voir() {
            Some('\\') => self.echappe(),
            Some(c) => {
                self.pos += 1;
                Ok(Ensemble::seul(c))
            }
            None => self.faute("ce crochet n'est pas fermé"),
        }
    }
}

struct Compilateur {
    programme: Vec<Instruction>,
    etapes: usize,
}

impl Compilateur {
    fn ajouter(&mut self, i: Instruction) -> usize {
        self.programme.push(i);
        self.programme.len() - 1
    }

    fn compiler(&mut self, noeud: &Noeud) -> Lu<()> {
        // Une répétition de rien n'ajoute aucune instruction, mais prend du temps.
        self.etapes += 1;
        if self.programme.len() > INSTRUCTIONS_MAX || self.etapes > 20 * INSTRUCTIONS_MAX {
            return Err("motif trop grand".into());
        }
        match noeud {
            Noeud::Vide => {}
            Noeud::Un(ensemble) => {
                self.ajouter(Instruction::Un(ensemble.clone()));
            }
            Noeud::Ancre(ancre) => {
                self.ajouter(Instruction::Ancre(*ancre));
            }
            Noeud::Suite(morceaux) => {
                for morceau in morceaux {
                    self.compiler(morceau)?;
                }
            }
            Noeud::Choix(branches) => {
                let mut sorties = Vec::new();
                for (rang, branche) in branches.iter().enumerate() {
                    if rang + 1 == branches.len() {
                        self.compiler(branche)?;
                        break;
                    }
                    let ici = self.ajouter(Instruction::Choix(0, 0));
                    self.compiler(branche)?;
                    sorties.push(self.ajouter(Instruction::Aller(0)));
                    self.programme[ici] = Instruction::Choix(ici + 1, self.programme.len());
                }
                for sortie in sorties {
                    self.programme[sortie] = Instruction::Aller(self.programme.len());
                }
            }
            Noeud::Groupe(contenu, n) => {
                self.ajouter(Instruction::Noter(2 * n));
                self.compiler(contenu)?;
                self.ajouter(Instruction::Noter(2 * n + 1));
            }
            Noeud::Repete(contenu, minimum, maximum, gourmand) => {
                for _ in 0..*minimum {
                    self.compiler(contenu)?;
                }
                let choix = |dedans, dehors| match gourmand {
                    true => Instruction::Choix(dedans, dehors),
                    false => Instruction::Choix(dehors, dedans),
                };
                match maximum {
                    None => {
                        let ici = self.ajouter(Instruction::Choix(0, 0));
                        self.compiler(contenu)?;
                        self.ajouter(Instruction::Aller(ici));
                        self.programme[ici] = choix(ici + 1, self.programme.len());
                    }
                    Some(maximum) => {
                        let mut entrees = Vec::new();
                        for _ in *minimum..*maximum {
                            entrees.push(self.ajouter(Instruction::Choix(0, 0)));
                            self.compiler(contenu)?;
                        }
                        for ici in entrees {
                            self.programme[ici] = choix(ici + 1, self.programme.len());
                        }
                    }
                }
            }
        }
        Ok(())
    }
}

/// Possibilités en cours, de la préférée à la dernière.
struct File {
    fils: Vec<(usize, Vec<usize>)>,
    /// Dernière position où chaque instruction a été atteinte.
    vues: Vec<usize>,
}

/// Ce qui entoure une position du texte.
struct Lieu {
    pos: usize,
    avant: Option<char>,
    apres: Option<char>,
}

impl Lieu {
    fn convient(&self, ancre: Ancre) -> bool {
        let bord = self.avant.is_some_and(mot) != self.apres.is_some_and(mot);
        match ancre {
            Ancre::Debut => self.avant.is_none(),
            Ancre::Fin => self.apres.is_none(),
            Ancre::DebutLigne => matches!(self.avant, None | Some('\n')),
            Ancre::FinLigne => matches!(self.apres, None | Some('\n')),
            Ancre::Bord => bord,
            Ancre::PasBord => !bord,
        }
    }
}

impl Motif {
    /// `entier` : le motif doit couvrir tout le texte.
    pub fn nouveau(ecrit: &str, entier: bool) -> Result<Self, String> {
        let mut lecteur = Lecteur {
            motif: ecrit.chars().collect(),
            pos: 0,
            profondeur: 0,
            groupes: Vec::new(),
            sans_casse: false,
            lignes: false,
            tout: false,
        };
        lecteur.reglages();
        let arbre = lecteur.choix()?;
        if lecteur.voir().is_some() {
            return lecteur.faute("cette parenthèse n'a pas été ouverte");
        }
        let mut compilateur = Compilateur {
            programme: Vec::new(),
            etapes: 0,
        };
        compilateur.compiler(&arbre)?;
        if entier {
            compilateur.ajouter(Instruction::Ancre(Ancre::Fin));
        }
        compilateur.ajouter(Instruction::Gagne);
        Ok(Self {
            programme: compilateur.programme,
            sans_casse: lecteur.sans_casse,
            entier,
            groupes: lecteur.groupes,
        })
    }

    /// Suit les instructions qui ne lisent aucun caractère.
    fn avancer(&self, file: &mut File, depart: usize, notes: Vec<usize>, lieu: &Lieu) {
        let mut pile = vec![(depart, notes)];
        while let Some((i, mut notes)) = pile.pop() {
            if file.vues[i] == lieu.pos {
                continue;
            }
            file.vues[i] = lieu.pos;
            match &self.programme[i] {
                Instruction::Aller(suite) => pile.push((*suite, notes)),
                Instruction::Choix(preferee, autre) => {
                    pile.push((*autre, notes.clone()));
                    pile.push((*preferee, notes));
                }
                Instruction::Noter(n) => {
                    notes[*n] = lieu.pos;
                    pile.push((i + 1, notes));
                }
                Instruction::Ancre(ancre) => {
                    if lieu.convient(*ancre) {
                        pile.push((i + 1, notes));
                    }
                }
                Instruction::Un(_) | Instruction::Gagne => file.fils.push((i, notes)),
            }
        }
    }

    /// Premier passage qui convient à partir de `depart`, une position en octets.
    pub fn chercher(&self, texte: &str, depart: usize) -> Option<Passage> {
        let vide = || File {
            fils: Vec::new(),
            vues: vec![ABSENT; self.programme.len()],
        };
        let (mut file, mut suivante) = (vide(), vide());
        let mut gagnant: Option<Vec<usize>> = None;
        let mut lieu = Lieu {
            pos: depart,
            avant: texte[..depart].chars().next_back(),
            apres: None,
        };
        let mut lettres = texte[depart..].chars();
        loop {
            lieu.apres = lettres.next();
            // Un nouveau départ passe après ceux déjà engagés. `file` contient
            // déjà les suites de la position précédente.
            if gagnant.is_none() && (!self.entier || lieu.pos == depart) {
                let mut notes = vec![ABSENT; 2 * (self.groupes.len() + 1)];
                notes[0] = lieu.pos;
                self.avancer(&mut file, 0, notes, &lieu);
            }
            if file.fils.is_empty() && (gagnant.is_some() || self.entier) {
                break;
            }
            let prochain = Lieu {
                pos: lieu.pos + lieu.apres.map_or(0, char::len_utf8),
                avant: lieu.apres,
                apres: lettres.clone().next(),
            };
            for (i, mut notes) in file.fils.drain(..) {
                match (&self.programme[i], lieu.apres) {
                    (Instruction::Gagne, _) => {
                        notes[1] = lieu.pos;
                        gagnant = Some(notes);
                        // Les possibilités restantes étaient moins bonnes.
                        break;
                    }
                    (Instruction::Un(ensemble), Some(c))
                        if ensemble.accepte(c, self.sans_casse) =>
                    {
                        self.avancer(&mut suivante, i + 1, notes, &prochain);
                    }
                    _ => {}
                }
            }
            if lieu.apres.is_none() {
                break;
            }
            lieu = prochain;
            std::mem::swap(&mut file, &mut suivante);
        }
        gagnant.map(|notes| {
            notes
                .chunks(2)
                .map(|n| (n[0] != ABSENT && n[1] != ABSENT).then(|| (n[0], n[1])))
                .collect()
        })
    }
}

#[cfg(test)]
mod tests {
    use super::Motif;

    fn premier(motif: &str, texte: &str) -> Option<String> {
        let motif = Motif::nouveau(motif, false).unwrap_or_else(|e| panic!("{motif} : {e}"));
        let passage = motif.chercher(texte, 0)?;
        let (debut, fin) = passage[0]?;
        Some(texte[debut..fin].into())
    }

    #[test]
    fn recherches() {
        for (motif, texte, attendu) in [
            ("a|ab", "ab", Some("a")),
            ("(?:a|ab)c", "abc", Some("abc")),
            ("a+?", "aaa", Some("a")),
            ("a{2,3}", "aaaa", Some("aaa")),
            ("é+", "caféé", Some("éé")),
            ("(?i)ÉTÉ", "un été", Some("été")),
            (r"\bmot\b", "motif mot", Some("mot")),
            ("^b", "a\nb", None),
            ("(?m)^b$", "a\nb\nc", Some("b")),
            ("a.b", "a\nb", None),
            ("(?s)a.b", "a\nb", Some("a\nb")),
            ("[^a-c]+", "abcd-e", Some("d-e")),
            ("[]a]+", "x]a", Some("]a")),
            (r"[\d-]+", "le 12-3", Some("12-3")),
            ("(a*)*", "b", Some("")),
            ("", "abc", Some("")),
        ] {
            assert_eq!(premier(motif, texte).as_deref(), attendu, "{motif}");
        }
    }

    #[test]
    fn motifs_refuses() {
        for motif in [
            "(",
            ")",
            "[a",
            "*",
            "a**",
            "a{3,1}",
            "a{",
            "a{2000}",
            r"\",
            r"\1",
            r"\q",
            "(?=a)",
            "(?<n>a)(?<n>b)",
            "[z-a]",
            "^*",
            "((a{1000}){1000}){1000}",
            "(?:(?:(?:){1000}){1000}){1000}",
        ] {
            assert!(Motif::nouveau(motif, false).is_err(), "{motif}");
        }
        assert!(Motif::nouveau(&"(".repeat(100_000), false).is_err());
    }

    /// Avec un moteur à retours en arrière, ce motif demanderait des siècles.
    #[test]
    fn motif_piege() {
        let texte = "a".repeat(5000) + "b";
        assert_eq!(premier("^(a+)+$", &texte), None);
        assert_eq!(premier("^(a|a)*c", &texte), None);
    }
}
