//! Découpe un programme Python en jetons et en lignes logiques.
//!
//! Chaque jeton garde ce qui le précède, espaces et commentaires compris : la
//! traduction rend ainsi la mise en page de l'auteur.

use super::Remarque;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Genre {
    Nom,
    Nombre,
    /// Un texte entier, avec ses lettres de tête et ses guillemets.
    Texte,
    Signe,
}

#[derive(Debug, Clone)]
pub struct Jeton {
    pub genre: Genre,
    pub texte: String,
    /// Ce qui le sépare du jeton précédent de la même ligne logique.
    pub avant: String,
    pub ligne: usize,
}

/// Une instruction, ou plusieurs séparées par des points-virgules.
#[derive(Debug)]
pub struct Ligne {
    pub debut: usize,
    pub fin: usize,
    pub niveau: usize,
    /// Lignes vides et commentaires qui précèdent, avec leur niveau.
    pub avant: Vec<(usize, String)>,
    pub commentaire: String,
}

pub struct Programme {
    pub jetons: Vec<Jeton>,
    /// Pour une parenthèse, le rang de celle qui lui répond.
    pub paires: Vec<usize>,
    pub lignes: Vec<Ligne>,
    /// Commentaires qui suivent la dernière instruction.
    pub fin: Vec<(usize, String)>,
}

/// Les signes longs passent avant leurs préfixes.
const SIGNES: [&str; 27] = [
    "**=", "//=", ">>=", "<<=", "...", "!=", "==", "<=", ">=", "->", ":=", "+=", "-=", "*=", "/=",
    "%=", "@=", "&=", "|=", "^=", "**", "//", "<<", ">>", "<", ">", "!",
];
const SIMPLES: &str = "+-*/%@&|^~()[]{},:.;=";

pub fn est_guillemet(c: char) -> bool {
    c == '"' || c == '\''
}

/// Trois guillemets de suite à cette place.
fn est_triple(car: &[char], p: usize) -> bool {
    car.get(p + 1) == car.get(p) && car.get(p + 2) == car.get(p)
}

/// Place qui suit un texte, dont le premier guillemet est en `p`.
pub fn fin_de_texte(car: &[char], mut p: usize, format: bool) -> Option<usize> {
    let guillemet = *car.get(p)?;
    let triple = est_triple(car, p);
    let largeur = if triple { 3 } else { 1 };
    p += largeur;
    loop {
        let c = *car.get(p)?;
        if c == '\\' {
            p += 2;
        } else if c == guillemet && (!triple || est_triple(car, p)) {
            return Some(p + largeur);
        } else if c == '\n' && !triple {
            return None;
        } else if format && c == '{' {
            if car.get(p + 1) == Some(&'{') {
                p += 2;
            } else {
                p = fin_d_insertion(car, p + 1)?;
            }
        } else {
            p += 1;
        }
    }
}

/// Place qui suit l'accolade fermant l'insertion dont le contenu commence en `p`.
pub fn fin_d_insertion(car: &[char], mut p: usize) -> Option<usize> {
    let mut ouverts = 0_usize;
    let mut en_format = false;
    loop {
        let c = *car.get(p)?;
        match c {
            _ if est_guillemet(c) && !en_format => {
                let format = p > 0 && matches!(car[p - 1], 'f' | 'F');
                p = fin_de_texte(car, p, format)?;
                continue;
            }
            '(' | '[' | '{' => ouverts += 1,
            '}' if ouverts == 0 => return Some(p + 1),
            ')' | ']' | '}' => ouverts = ouverts.saturating_sub(1),
            ':' if ouverts == 0 => en_format = true,
            _ => {}
        }
        p += 1;
    }
}

struct Lecteur {
    car: Vec<char>,
    pos: usize,
    ligne: usize,
    jetons: Vec<Jeton>,
    paires: Vec<usize>,
    ouverts: Vec<usize>,
}

/// Découpe `source` ; `ligne` est le numéro de sa première ligne.
pub fn lire(source: &str, ligne: usize) -> Result<Programme, Remarque> {
    let source = source.strip_prefix('\u{feff}').unwrap_or(source);
    let mut lecteur = Lecteur {
        car: source.replace("\r\n", "\n").chars().collect(),
        pos: 0,
        ligne,
        jetons: Vec::new(),
        paires: Vec::new(),
        ouverts: Vec::new(),
    };
    let mut niveaux = vec![0_usize];
    let mut lignes: Vec<Ligne> = Vec::new();
    loop {
        let avant = lecteur.entre_deux(&niveaux);
        if lecteur.pos >= lecteur.car.len() {
            return Ok(Programme {
                jetons: lecteur.jetons,
                paires: lecteur.paires,
                lignes,
                fin: avant,
            });
        }
        let largeur = lecteur.indentation();
        while niveaux.last().is_some_and(|n| *n > largeur) {
            niveaux.pop();
        }
        if niveaux.last() != Some(&largeur) {
            niveaux.push(largeur);
        }
        let debut = lecteur.jetons.len();
        let commentaire = lecteur.instruction()?;
        lignes.push(Ligne {
            debut,
            fin: lecteur.jetons.len(),
            niveau: niveaux.len() - 1,
            avant,
            commentaire,
        });
    }
}

impl Lecteur {
    fn voir(&self, decalage: usize) -> Option<char> {
        self.car.get(self.pos + decalage).copied()
    }

    fn faute(&self, message: &str) -> Remarque {
        Remarque {
            ligne: self.ligne,
            message: message.into(),
            bloquante: true,
        }
    }

    /// Passe les espaces du début de la ligne et donne leur largeur.
    fn indentation(&mut self) -> usize {
        let mut largeur = 0;
        loop {
            match self.voir(0) {
                Some(' ') => largeur += 1,
                Some('\t') => largeur = (largeur / 8 + 1) * 8,
                Some('\u{c}') => largeur = 0,
                _ => return largeur,
            }
            self.pos += 1;
        }
    }

    fn jusqu_a_la_fin(&mut self) -> String {
        let debut = self.pos;
        while self.voir(0).is_some_and(|c| c != '\n') {
            self.pos += 1;
        }
        let texte: String = self.car[debut..self.pos].iter().collect();
        texte.trim_end().into()
    }

    /// Lignes vides et commentaires, jusqu'au début de l'instruction suivante.
    fn entre_deux(&mut self, niveaux: &[usize]) -> Vec<(usize, String)> {
        let mut lignes = Vec::new();
        loop {
            let depart = self.pos;
            let largeur = self.indentation();
            match self.voir(0) {
                Some('#') => {
                    let niveau = niveaux.iter().position(|n| *n >= largeur);
                    lignes.push((niveau.unwrap_or(niveaux.len()), self.jusqu_a_la_fin()));
                }
                Some('\n') => lignes.push((0, String::new())),
                None => return lignes,
                Some(_) => {
                    self.pos = depart;
                    return lignes;
                }
            }
            if self.voir(0) == Some('\n') {
                self.pos += 1;
                self.ligne += 1;
            }
        }
    }

    fn ajouter(&mut self, genre: Genre, fin: usize, avant: &mut String) {
        let texte: String = self.car[self.pos..fin].iter().collect();
        let ligne = self.ligne;
        self.ligne += texte.matches('\n').count();
        self.pos = fin;
        self.paires.push(self.jetons.len());
        self.jetons.push(Jeton {
            genre,
            texte,
            avant: std::mem::take(avant),
            ligne,
        });
    }

    /// Lit une instruction entière ; rend le commentaire qui la termine.
    fn instruction(&mut self) -> Result<String, Remarque> {
        let mut avant = String::new();
        loop {
            let Some(c) = self.voir(0) else {
                return self.finir(String::new());
            };
            match c {
                '\n' if self.ouverts.is_empty() => {
                    self.pos += 1;
                    self.ligne += 1;
                    return self.finir(String::new());
                }
                '\n' => {
                    avant.push('\n');
                    self.pos += 1;
                    self.ligne += 1;
                }
                '#' => {
                    let commentaire = self.jusqu_a_la_fin();
                    if self.ouverts.is_empty() {
                        if self.voir(0) == Some('\n') {
                            self.pos += 1;
                            self.ligne += 1;
                        }
                        return self.finir(commentaire);
                    }
                    avant.push_str(&commentaire);
                }
                ' ' | '\u{c}' => {
                    avant.push(' ');
                    self.pos += 1;
                }
                '\t' => {
                    avant.push_str("    ");
                    self.pos += 1;
                }
                // Feron joint les lignes par les parenthèses ou par la barre ;
                // une seule ligne convient toujours.
                '\\' if self.voir(1) == Some('\n') => {
                    self.pos += 2;
                    self.ligne += 1;
                    while matches!(self.voir(0), Some(' ' | '\t')) {
                        self.pos += 1;
                    }
                    if !avant.ends_with(' ') {
                        avant.push(' ');
                    }
                }
                _ => self.jeton(c, &mut avant)?,
            }
        }
    }

    fn finir(&self, commentaire: String) -> Result<String, Remarque> {
        match self.ouverts.last() {
            None => Ok(commentaire),
            Some(rang) => Err(Remarque {
                ligne: self.jetons[*rang].ligne,
                message: format!("« {} » n'est jamais refermé", self.jetons[*rang].texte),
                bloquante: true,
            }),
        }
    }

    fn jeton(&mut self, c: char, avant: &mut String) -> Result<(), Remarque> {
        if let Some(lettres) = self.tete_de_texte() {
            let format = (0..lettres).any(|i| matches!(self.voir(i), Some('f' | 'F' | 't' | 'T')));
            let fin = fin_de_texte(&self.car, self.pos + lettres, format)
                .filter(|fin| *fin <= self.car.len())
                .ok_or_else(|| self.faute("ce texte n'est jamais refermé"))?;
            self.ajouter(Genre::Texte, fin, avant);
            return Ok(());
        }
        if c.is_ascii_digit() || c == '.' && self.voir(1).is_some_and(|s| s.is_ascii_digit()) {
            let fin = self.fin_de_nombre();
            self.ajouter(Genre::Nombre, fin, avant);
            return Ok(());
        }
        if c.is_alphabetic() || c == '_' {
            let mut fin = self.pos;
            while self
                .car
                .get(fin)
                .is_some_and(|c| c.is_alphanumeric() || *c == '_')
            {
                fin += 1;
            }
            self.ajouter(Genre::Nom, fin, avant);
            return Ok(());
        }
        let long = SIGNES.iter().find(|s| {
            s.chars()
                .enumerate()
                .all(|(i, attendu)| self.voir(i) == Some(attendu))
        });
        let largeur = match long {
            Some(signe) => signe.chars().count(),
            None if SIMPLES.contains(c) => 1,
            None => return Err(self.faute(&format!("« {c} » n'a pas de sens ici en Python"))),
        };
        let rang = self.jetons.len();
        self.ajouter(Genre::Signe, self.pos + largeur, avant);
        match c {
            '(' | '[' | '{' => self.ouverts.push(rang),
            ')' | ']' | '}' => {
                let ouvrant = self.ouverts.pop().filter(|o| {
                    let ouvre = self.jetons[*o].texte.as_str();
                    matches!((ouvre, c), ("(", ')') | ("[", ']') | ("{", '}'))
                });
                let Some(ouvrant) = ouvrant else {
                    return Err(self.faute(&format!("« {c} » ne referme rien")));
                };
                self.paires[rang] = ouvrant;
                self.paires[ouvrant] = rang;
            }
            _ => {}
        }
        Ok(())
    }

    /// Nombre de lettres placées devant un texte ; `None` si rien n'en ouvre un.
    fn tete_de_texte(&self) -> Option<usize> {
        for i in 0..3 {
            match self.voir(i)? {
                c if est_guillemet(c) => return Some(i),
                'r' | 'R' | 'b' | 'B' | 'u' | 'U' | 'f' | 'F' | 't' | 'T' => {}
                _ => return None,
            }
        }
        None
    }

    fn fin_de_nombre(&self) -> usize {
        let mut fin = self.pos;
        let base = self.voir(0) == Some('0')
            && matches!(self.voir(1), Some('x' | 'X' | 'b' | 'B' | 'o' | 'O'));
        while let Some(c) = self.car.get(fin) {
            let exposant = matches!(c, '+' | '-')
                && !base
                && fin > self.pos
                && matches!(self.car[fin - 1], 'e' | 'E');
            if !(c.is_ascii_alphanumeric() || matches!(c, '_' | '.') || exposant) {
                break;
            }
            fin += 1;
        }
        fin
    }
}
