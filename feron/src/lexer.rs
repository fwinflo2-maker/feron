//! Analyse lexicale : découpe le texte en jetons et transforme les
//! changements d'indentation en jetons `Indentation` / `Desindentation`.

use crate::erreurs::{Erreur, Etendue, Genre};
use crate::grand::Grand;
use std::fmt;
use std::rc::Rc;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum MotCle {
    Si,
    SinonSi,
    Sinon,
    Pour,
    Dans,
    TantQue,
    Arreter,
    Continuer,
    Fonction,
    Retourner,
    Importer,
    Comme,
    Depuis,
    Essayer,
    Sauf,
    Vrai,
    Faux,
    Rien,
    Et,
    Ou,
    Non,
}

impl MotCle {
    pub const TOUS: [Self; 21] = [
        Self::Si,
        Self::SinonSi,
        Self::Sinon,
        Self::Pour,
        Self::Dans,
        Self::TantQue,
        Self::Arreter,
        Self::Continuer,
        Self::Fonction,
        Self::Retourner,
        Self::Importer,
        Self::Comme,
        Self::Depuis,
        Self::Essayer,
        Self::Sauf,
        Self::Vrai,
        Self::Faux,
        Self::Rien,
        Self::Et,
        Self::Ou,
        Self::Non,
    ];

    pub fn texte(self) -> &'static str {
        match self {
            Self::Si => "si",
            Self::SinonSi => "sinon si",
            Self::Sinon => "sinon",
            Self::Pour => "pour",
            Self::Dans => "dans",
            Self::TantQue => "tant que",
            Self::Arreter => "arrêter",
            Self::Continuer => "continuer",
            Self::Fonction => "fonction",
            Self::Retourner => "retourner",
            Self::Importer => "importer",
            Self::Comme => "comme",
            Self::Depuis => "depuis",
            Self::Essayer => "essayer",
            Self::Sauf => "sauf",
            Self::Vrai => "vrai",
            Self::Faux => "faux",
            Self::Rien => "rien",
            Self::Et => "et",
            Self::Ou => "ou",
            Self::Non => "non",
        }
    }

    fn depuis_mot(mot: &str) -> Option<Self> {
        Some(match mot {
            "si" => Self::Si,
            "sinon" => Self::Sinon,
            "pour" => Self::Pour,
            "dans" => Self::Dans,
            "arrêter" => Self::Arreter,
            "continuer" => Self::Continuer,
            "fonction" => Self::Fonction,
            "retourner" => Self::Retourner,
            "importer" => Self::Importer,
            "comme" => Self::Comme,
            "depuis" => Self::Depuis,
            "essayer" => Self::Essayer,
            "sauf" => Self::Sauf,
            "vrai" => Self::Vrai,
            "faux" => Self::Faux,
            "rien" => Self::Rien,
            "et" => Self::Et,
            "ou" => Self::Ou,
            "non" => Self::Non,
            _ => return None,
        })
    }
}

#[derive(Debug, Clone, PartialEq)]
pub enum TypeJeton {
    Entier(i64),
    /// Entier de plus de 64 bits.
    Grand(Rc<Grand>),
    Decimal(f64),
    Texte(String),
    /// Texte formaté : `f"total : {prix:.2f}"`.
    Format(Vec<Fragment>),
    Nom(String),
    Mot(MotCle),
    /// Opérateur ou ponctuation, tel qu'écrit dans le code.
    Symbole(&'static str),
    NouvelleLigne,
    Indentation,
    Desindentation,
    Fin,
}

/// Négation de « est », lue comme un seul signe.
pub const N_EST_PAS: &str = "n'est pas";

#[derive(Debug, Clone, PartialEq)]
pub enum Fragment {
    Texte(String),
    /// Jetons d'une expression entre accolades, puis son format.
    Valeur(Vec<Jeton>, String),
}

impl fmt::Display for TypeJeton {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Entier(n) => write!(f, "{n}"),
            Self::Grand(n) => write!(f, "{n}"),
            Self::Decimal(d) => write!(f, "{d:?}"),
            Self::Texte(t) => write!(f, "{t:?}"),
            Self::Format(_) => f.write_str("texte formaté"),
            Self::Nom(n) => f.write_str(n),
            Self::Mot(m) => f.write_str(m.texte()),
            Self::Symbole(s) => f.write_str(s),
            Self::NouvelleLigne => f.write_str("fin de ligne"),
            Self::Indentation => f.write_str("indentation"),
            Self::Desindentation => f.write_str("retour d'indentation"),
            Self::Fin => f.write_str("fin du programme"),
        }
    }
}

impl TypeJeton {
    /// Nom de la famille du jeton, pour `--jetons` et le site.
    pub fn famille(&self) -> &'static str {
        match self {
            Self::Entier(_) | Self::Grand(_) => "entier",
            Self::Decimal(_) => "décimal",
            Self::Texte(_) | Self::Format(_) => "texte",
            Self::Nom(_) => "nom",
            Self::Mot(_) => "mot-clé",
            Self::Symbole(_) => "symbole",
            _ => "structure",
        }
    }
}

#[derive(Debug, Clone, PartialEq)]
pub struct Jeton {
    pub genre: TypeJeton,
    pub etendue: Etendue,
}

/// Les symboles longs passent avant leurs préfixes.
const SYMBOLES: [&str; 47] = [
    "**=", "//=", "<<=", ">>=", "...", "**", "//", "<<", ">>", "==", "!=", "<=", ">=", "->", "+=",
    "-=", "*=", "/=", "%=", "@=", "&=", "|=", "^=", "+", "-", "*", "/", "%", "@", "&", "|", "^",
    "~", "<", ">", "=", "(", ")", "[", "]", "{", "}", ",", ":", ".", ";", "!",
];

/// Accents que certains systèmes écrivent à part, après leur lettre.
const ACCENTS: [(char, &str, &str); 5] = [
    ('\u{300}', "aeiouAEIOU", "àèìòùÀÈÌÒÙ"),
    ('\u{301}', "aeiouyAEIOUY", "áéíóúýÁÉÍÓÚÝ"),
    ('\u{302}', "aeiouAEIOU", "âêîôûÂÊÎÔÛ"),
    ('\u{308}', "aeiouyAEIOU", "äëïöüÿÄËÏÖÜ"),
    ('\u{327}', "cC", "çÇ"),
];

fn est_accent(c: char) -> bool {
    ACCENTS.iter().any(|(accent, ..)| *accent == c)
}

/// Réunit chaque lettre et son accent : « é » s'écrit d'un ou de deux signes
/// selon le clavier et le système, et doit rester le même nom.
pub(crate) fn composer(texte: &str) -> String {
    let mut sortie = String::with_capacity(texte.len());
    for c in texte.chars() {
        let compose =
            ACCENTS
                .iter()
                .find(|(accent, ..)| *accent == c)
                .and_then(|(_, seules, composees)| {
                    let rang = seules.chars().position(|s| sortie.ends_with(s))?;
                    composees.chars().nth(rang)
                });
        if compose.is_some() {
            sortie.pop();
        }
        sortie.push(compose.unwrap_or(c));
    }
    sortie
}

pub fn decouper(source: &str) -> Result<Vec<Jeton>, Erreur> {
    let mut lexer = Lexer::nouveau(source);
    lexer.lire(true)?;
    Ok(lexer.jetons)
}

/// Un texte découpé, avec la place exacte de chaque jeton et les commentaires,
/// que l'exécution n'emploie pas.
pub struct Decoupe {
    pub car: Vec<char>,
    pub jetons: Vec<Jeton>,
    /// Début et fin de chaque jeton dans `car`.
    pub bornes: Vec<(usize, usize)>,
    /// Début et fin de chaque commentaire, « # » compris.
    pub commentaires: Vec<(usize, usize)>,
}

/// Comme [`decouper`], pour les outils qui réécrivent ou montrent le texte.
pub fn decouper_en_place(source: &str) -> Result<Decoupe, Erreur> {
    let mut lexer = Lexer::nouveau(source);
    lexer.lire(true)?;
    Ok(Decoupe {
        car: lexer.car,
        jetons: lexer.jetons,
        bornes: lexer.bornes,
        commentaires: lexer.commentaires,
    })
}

struct Lexer {
    car: Vec<char>,
    pos: usize,
    ligne: usize,
    debut_ligne: usize,
    jetons: Vec<Jeton>,
    niveaux: Vec<usize>,
    ouvrants: Vec<(&'static str, Etendue)>,
    /// Position où commence le jeton en cours de lecture.
    debut: usize,
    bornes: Vec<(usize, usize)>,
    commentaires: Vec<(usize, usize)>,
}

impl Lexer {
    fn nouveau(source: &str) -> Self {
        let source = source.strip_prefix('\u{feff}').unwrap_or(source);
        Self::a_partir_de(source.chars().collect(), 0, 1)
    }

    fn a_partir_de(car: Vec<char>, pos: usize, ligne: usize) -> Self {
        Self {
            car,
            pos,
            ligne,
            debut_ligne: 0,
            jetons: Vec::new(),
            niveaux: vec![0],
            ouvrants: Vec::new(),
            debut: pos,
            bornes: Vec::new(),
            commentaires: Vec::new(),
        }
    }

    fn voir(&self, decalage: usize) -> Option<char> {
        self.car.get(self.pos + decalage).copied()
    }

    /// Étendue allant de `debut` à la position courante.
    fn depuis(&self, debut: usize) -> Etendue {
        Etendue::nouvelle(
            self.ligne,
            debut - self.debut_ligne + 1,
            (self.pos - debut).max(1),
        )
    }

    fn ajouter(&mut self, genre: TypeJeton, etendue: Etendue) {
        self.bornes.push((self.debut, self.pos));
        self.jetons.push(Jeton { genre, etendue });
    }

    fn est_fin_ligne(&self) -> bool {
        match self.voir(0) {
            None | Some('\n') => true,
            Some('\r') => self.voir(1) == Some('\n'),
            _ => false,
        }
    }

    /// `debut_logique` est vrai si l'indentation compte dès le départ.
    fn lire(&mut self, mut debut_logique: bool) -> Result<(), Erreur> {
        let programme = debut_logique;
        while self.pos < self.car.len() {
            self.debut = self.pos;
            if debut_logique {
                debut_logique = false;
                self.indentation()?;
                continue;
            }
            let c = self.car[self.pos];
            match c {
                '\n' => {
                    // Entre parenthèses, un retour à la ligne ne compte pas.
                    if self.ouvrants.is_empty() {
                        self.finir_ligne();
                        debut_logique = true;
                    }
                    self.pos += 1;
                    self.ligne += 1;
                    self.debut_ligne = self.pos;
                }
                ' ' | '\t' => self.pos += 1,
                '\r' if self.voir(1) == Some('\n') => self.pos += 1,
                '#' => {
                    while !self.est_fin_ligne() {
                        self.pos += 1;
                    }
                    self.commentaires.push((self.debut, self.pos));
                }
                '"' | '\'' => self.texte(false, false)?,
                'f' | 'F' | 'r' | 'R' if self.prefixe().is_some() => {
                    let (brut, format) = self.prefixe().unwrap_or_default();
                    self.pos += usize::from(brut) + usize::from(format);
                    self.texte(brut, format)?;
                }
                _ if c.is_ascii_digit() => self.nombre()?,
                _ if c.is_alphabetic() || c == '_' => self.mot(),
                _ => self.symbole()?,
            }
        }
        if let Some((ouvrant, etendue)) = self.ouvrants.last() {
            return Err(Erreur::nouvelle(
                Genre::Syntaxe,
                format!("« {ouvrant} » n'est jamais refermé"),
                *etendue,
            )
            .avec_aide(format!("ajoutez « {} »", fermant(ouvrant)))
            .incomplete());
        }
        self.debut = self.pos;
        self.finir_ligne();
        let e = self.depuis(self.pos);
        for _ in 1..self.niveaux.len() {
            self.ajouter(TypeJeton::Desindentation, e);
        }
        self.ajouter(TypeJeton::Fin, e);
        crate::vocabulaire::traduire(&mut self.jetons, &mut self.bornes, programme);
        Ok(())
    }

    /// Ajoute une fin de ligne, sauf après une ligne vide ou un commentaire.
    fn finir_ligne(&mut self) {
        if !matches!(
            self.jetons.last().map(|j| &j.genre),
            None | Some(TypeJeton::NouvelleLigne)
        ) {
            let e = self.depuis(self.pos);
            self.ajouter(TypeJeton::NouvelleLigne, e);
        }
    }

    fn indentation(&mut self) -> Result<(), Erreur> {
        let debut = self.pos;
        while let Some(' ' | '\t') = self.voir(0) {
            self.pos += 1;
        }
        if self.est_fin_ligne() || self.voir(0) == Some('#') {
            return Ok(());
        }
        if let Some(i) = self.car[debut..self.pos].iter().position(|c| *c == '\t') {
            return Err(Erreur::nouvelle(
                Genre::Lexicale,
                "tabulation dans l'indentation",
                Etendue::nouvelle(self.ligne, i + 1, 1),
            )
            .avec_aide("indentez avec des espaces, quatre par niveau"));
        }
        let largeur = self.pos - debut;
        let e = Etendue::nouvelle(self.ligne, 1, largeur.max(1));
        let actuel = self.niveaux[self.niveaux.len() - 1];
        if largeur > actuel {
            self.niveaux.push(largeur);
            self.ajouter(TypeJeton::Indentation, e);
        } else if largeur < actuel {
            if !self.niveaux.contains(&largeur) {
                return Err(Erreur::nouvelle(
                    Genre::Lexicale,
                    "cette indentation ne correspond à aucun bloc ouvert",
                    e,
                )
                .avec_aide("alignez la ligne sur le début d'un bloc précédent"));
            }
            while self.niveaux[self.niveaux.len() - 1] > largeur {
                self.niveaux.pop();
                self.ajouter(TypeJeton::Desindentation, e);
            }
        }
        Ok(())
    }

    /// Lettres placées devant un texte : `r` (brut) et `f` (formaté).
    fn prefixe(&self) -> Option<(bool, bool)> {
        let (mut brut, mut format) = (false, false);
        for i in 0..3 {
            match self.voir(i)? {
                'r' | 'R' if !brut => brut = true,
                'f' | 'F' if !format => format = true,
                '"' | '\'' => return Some((brut, format)),
                _ => return None,
            }
        }
        None
    }

    fn texte(&mut self, brut: bool, format: bool) -> Result<(), Erreur> {
        let prefixe = usize::from(brut) + usize::from(format);
        let debut = self.pos - prefixe;
        let (ligne, debut_ligne) = (self.ligne, self.debut_ligne);
        let guillemet = self.car[self.pos];
        let triple = self.voir(1) == Some(guillemet) && self.voir(2) == Some(guillemet);
        self.pos += if triple { 3 } else { 1 };
        let ouverture = Etendue::nouvelle(ligne, debut - debut_ligne + 1, self.pos - debut);
        let mut contenu = String::new();
        let mut fragments = Vec::new();
        loop {
            let Some(c) = self.voir(0).filter(|_| triple || !self.est_fin_ligne()) else {
                return Err(if triple {
                    Erreur::nouvelle(Genre::Lexicale, "ce texte n'est jamais refermé", ouverture)
                        .avec_aide(format!("terminez-le par {guillemet}{guillemet}{guillemet}"))
                        .incomplete()
                } else {
                    Erreur::nouvelle(
                        Genre::Lexicale,
                        "ce texte n'est pas refermé avant la fin de la ligne",
                        self.depuis(debut),
                    )
                    .avec_aide(format!("ajoutez {guillemet} à la fin du texte"))
                });
            };
            if c == guillemet
                && (!triple || self.voir(1) == Some(guillemet) && self.voir(2) == Some(guillemet))
            {
                self.pos += if triple { 3 } else { 1 };
                break;
            }
            self.pos += 1;
            match c {
                // Un texte brut garde ses barres, mais \" n'y met pas fin.
                '\\' if brut => {
                    contenu.push('\\');
                    if let Some(suivant) = self.voir(0).filter(|s| *s == guillemet || *s == '\\') {
                        contenu.push(suivant);
                        self.pos += 1;
                    }
                }
                // En fin de ligne, la barre joint les deux lignes.
                '\\' if triple && self.est_fin_ligne() => {
                    self.pos += usize::from(self.voir(0) == Some('\r'));
                    self.pos += 1;
                    self.nouvelle_ligne();
                }
                '\\' => contenu.push(self.echappement()?),
                '\r' if self.voir(0) == Some('\n') => {}
                '\n' => {
                    contenu.push(c);
                    self.nouvelle_ligne();
                }
                '{' | '}' if format && self.voir(0) == Some(c) => {
                    contenu.push(c);
                    self.pos += 1;
                }
                '{' if format => {
                    if !contenu.is_empty() {
                        fragments.push(Fragment::Texte(std::mem::take(&mut contenu)));
                    }
                    fragments.push(self.valeur_formatee(guillemet)?);
                }
                '}' if format => {
                    return Err(Erreur::nouvelle(
                        Genre::Lexicale,
                        "« } » ne referme rien dans ce texte",
                        self.depuis(self.pos - 1),
                    )
                    .avec_aide("pour écrire une accolade, doublez-la : }}"))
                }
                c => contenu.push(c),
            }
        }
        let etendue = if self.ligne == ligne {
            self.depuis(debut)
        } else {
            ouverture
        };
        self.ajouter(
            if format {
                if !contenu.is_empty() {
                    fragments.push(Fragment::Texte(contenu));
                }
                TypeJeton::Format(fragments)
            } else {
                TypeJeton::Texte(contenu)
            },
            etendue,
        );
        Ok(())
    }

    fn nouvelle_ligne(&mut self) {
        self.ligne += 1;
        self.debut_ligne = self.pos;
    }

    /// Vrai sur l'apostrophe de « n'est pas », qui n'ouvre pas un texte.
    fn dans_n_est_pas(&self) -> bool {
        let est_lettre = |c: &char| c.is_alphanumeric() || *c == '_';
        let avant = &self.car[self.debut_ligne..self.pos];
        let seul = avant
            .split_last()
            .is_some_and(|(n, reste)| *n == 'n' && !reste.last().is_some_and(est_lettre));
        let suite: String = self.car[self.pos + 1..].iter().take(40).collect();
        seul && suite.strip_prefix("est").is_some_and(|s| {
            let pas = s.trim_start_matches([' ', '\t']);
            let apres = pas.strip_prefix("pas").map(|s| s.chars().next());
            pas.len() < s.len() && apres.is_some_and(|c| !c.as_ref().is_some_and(est_lettre))
        })
    }

    /// Lit `expression}` ou `expression:format}` après une accolade ouvrante.
    fn valeur_formatee(&mut self, guillemet: char) -> Result<Fragment, Erreur> {
        let debut = self.pos;
        let mut ouverts = 0_usize;
        let mut texte: Option<char> = None;
        let mut fin = None;
        while let Some(c) = self.voir(0).filter(|_| !self.est_fin_ligne()) {
            match (texte, c) {
                (_, c) if c == guillemet => break,
                (Some(q), c) if c == q => texte = None,
                (Some(_), _) => {}
                (None, '\'') if self.dans_n_est_pas() => {}
                (None, '"' | '\'') => texte = Some(c),
                (None, '(' | '[' | '{') => ouverts += 1,
                (None, '}') if ouverts == 0 => {
                    fin = Some(self.pos);
                    break;
                }
                (None, ')' | ']' | '}') => ouverts = ouverts.saturating_sub(1),
                (None, ':') if ouverts == 0 => {
                    fin = Some(self.pos);
                    break;
                }
                _ => {}
            }
            self.pos += 1;
        }
        let Some(fin) = fin else {
            return Err(Erreur::nouvelle(
                Genre::Lexicale,
                "« { » n'est pas refermée dans ce texte",
                Etendue::nouvelle(self.ligne, debut - self.debut_ligne, 1),
            )
            .avec_aide("pour écrire une accolade, doublez-la : {{"));
        };
        let mut format = String::new();
        if self.voir(0) == Some(':') {
            self.pos += 1;
            while let Some(c) = self.voir(0).filter(|c| *c != '}' && *c != guillemet) {
                if self.est_fin_ligne() {
                    break;
                }
                format.push(c);
                self.pos += 1;
            }
        }
        if self.voir(0) != Some('}') {
            return Err(Erreur::nouvelle(
                Genre::Lexicale,
                "« } » attendue après le format",
                self.depuis(self.pos),
            ));
        }
        self.pos += 1;
        // L'expression est lue à sa vraie place, pour situer ses erreurs.
        let mut interieur = Lexer::a_partir_de(
            self.car[self.debut_ligne..fin].to_vec(),
            debut - self.debut_ligne,
            self.ligne,
        );
        interieur.lire(false)?;
        let mut jetons = interieur.jetons;
        jetons.retain(|j| !matches!(j.genre, TypeJeton::NouvelleLigne));
        if jetons.len() < 2 {
            return Err(Erreur::nouvelle(
                Genre::Syntaxe,
                "valeur attendue entre les accolades",
                Etendue::nouvelle(self.ligne, debut - self.debut_ligne, 1),
            )
            .avec_aide("pour écrire une accolade, doublez-la : {{"));
        }
        Ok(Fragment::Valeur(jetons, format))
    }

    /// Lit la suite d'un `\` à l'intérieur d'un texte.
    fn echappement(&mut self) -> Result<char, Erreur> {
        let debut = self.pos - 1;
        let suivant = if self.est_fin_ligne() {
            None
        } else {
            self.voir(0)
        };
        if suivant.is_some() {
            self.pos += 1;
        }
        let resultat = match suivant {
            Some('n') => Some('\n'),
            Some('t') => Some('\t'),
            Some('r') => Some('\r'),
            Some(c @ ('\\' | '"' | '\'')) => Some(c),
            Some('u') if self.voir(0) == Some('{') => {
                self.pos += 1;
                let mut code = String::new();
                while let Some(c) = self.voir(0).filter(char::is_ascii_hexdigit) {
                    code.push(c);
                    self.pos += 1;
                }
                if self.voir(0) == Some('}') {
                    self.pos += 1;
                    u32::from_str_radix(&code, 16).ok().and_then(char::from_u32)
                } else {
                    None
                }
            }
            _ => None,
        };
        resultat.ok_or_else(|| {
            Erreur::nouvelle(
                Genre::Lexicale,
                "séquence d'échappement inconnue",
                self.depuis(debut),
            )
            .avec_aide("séquences acceptées : \\n \\t \\r \\\\ \\\" \\' \\u{e9}")
        })
    }

    /// Lit des chiffres, avec `_` permis entre deux chiffres.
    fn chiffres(&mut self, texte: &mut String) {
        while let Some(c) = self.voir(0) {
            let separateur = c == '_'
                && texte.ends_with(|p: char| p.is_ascii_digit())
                && self.voir(1).is_some_and(|s| s.is_ascii_digit());
            if c.is_ascii_digit() {
                texte.push(c);
            } else if !separateur {
                break;
            }
            self.pos += 1;
        }
    }

    fn nombre(&mut self) -> Result<(), Erreur> {
        let debut = self.pos;
        let mut texte = String::new();
        let mut decimal = false;
        self.chiffres(&mut texte);
        if self.voir(0) == Some('.') && self.voir(1).is_some_and(|c| c.is_ascii_digit()) {
            decimal = true;
            texte.push('.');
            self.pos += 1;
            self.chiffres(&mut texte);
        }
        if let Some('e' | 'E') = self.voir(0) {
            let signe = matches!(self.voir(1), Some('+' | '-'));
            let suite = 1 + usize::from(signe);
            if self.voir(suite).is_some_and(|c| c.is_ascii_digit()) {
                decimal = true;
                texte.push('e');
                if signe {
                    texte.extend(self.voir(1));
                }
                self.pos += suite;
                self.chiffres(&mut texte);
            }
        }
        if !self.lire_mot().is_empty() {
            return Err(
                Erreur::nouvelle(Genre::Lexicale, "nombre mal écrit", self.depuis(debut))
                    .avec_aide("un nom ne peut pas commencer par un chiffre"),
            );
        }
        let e = self.depuis(debut);
        let genre = if decimal {
            match texte.parse::<f64>() {
                Ok(d) if d.is_finite() => TypeJeton::Decimal(d),
                _ => {
                    return Err(Erreur::nouvelle(
                        Genre::Lexicale,
                        "ce décimal est trop grand",
                        e,
                    ))
                }
            }
        } else {
            match texte.parse::<i64>() {
                Ok(n) => TypeJeton::Entier(n),
                Err(_) => match Grand::lire(&texte) {
                    Some(Ok(n)) => TypeJeton::Grand(Rc::new(n)),
                    _ => return Err(entier_trop_grand(e)),
                },
            }
        };
        self.ajouter(genre, e);
        Ok(())
    }

    fn lire_mot(&mut self) -> String {
        let debut = self.pos;
        let mut separe = false;
        while let Some(c) = self.voir(0) {
            separe |= est_accent(c);
            if !(c.is_alphanumeric() || c == '_' || est_accent(c)) {
                break;
            }
            self.pos += 1;
        }
        let mot: String = self.car[debut..self.pos].iter().collect();
        if separe {
            composer(&mot)
        } else {
            mot
        }
    }

    fn mot(&mut self) {
        let debut = self.pos;
        let mot = self.lire_mot();
        // « n'est pas » : un nom collé à une apostrophe n'avait aucun sens, donc
        // aucun programme ne change.
        if mot == "n" && matches!(self.voir(0), Some('\'' | '’')) {
            let retour = self.pos;
            self.pos += 1;
            if self.lire_mot() == "est" {
                let fin = self.pos;
                while let Some(' ' | '\t') = self.voir(0) {
                    self.pos += 1;
                }
                if self.pos > fin && self.lire_mot() == "pas" {
                    let e = self.depuis(debut);
                    return self.ajouter(TypeJeton::Symbole(N_EST_PAS), e);
                }
            }
            self.pos = retour;
        }
        // « tant que » et « sinon si » forment chacun un seul mot-clé.
        let compose = match mot.as_str() {
            "tant" => Some(("que", MotCle::TantQue)),
            "sinon" => Some(("si", MotCle::SinonSi)),
            _ => None,
        };
        let mut genre = None;
        if let Some((second, mot_cle)) = compose {
            let retour = self.pos;
            while let Some(' ' | '\t') = self.voir(0) {
                self.pos += 1;
            }
            if self.pos > retour && self.lire_mot() == second {
                genre = Some(TypeJeton::Mot(mot_cle));
            } else {
                self.pos = retour;
            }
        }
        let genre = genre.unwrap_or_else(|| match MotCle::depuis_mot(&mot) {
            Some(m) => TypeJeton::Mot(m),
            None => TypeJeton::Nom(mot),
        });
        let e = self.depuis(debut);
        self.ajouter(genre, e);
    }

    fn symbole(&mut self) -> Result<(), Erreur> {
        let debut = self.pos;
        let trouve = SYMBOLES
            .iter()
            .find(|s| s.chars().enumerate().all(|(i, c)| self.voir(i) == Some(c)));
        let Some(symbole) = trouve.copied() else {
            let c = self.car[self.pos];
            self.pos += 1;
            let erreur = Erreur::nouvelle(
                Genre::Lexicale,
                format!("caractère inattendu : {c:?}"),
                self.depuis(debut),
            );
            return Err(match c {
                '«' | '»' | '“' | '”' | '‘' | '’' => {
                    erreur.avec_aide("les textes s'écrivent entre \" ou '")
                }
                '×' => erreur.avec_aide("la multiplication s'écrit *"),
                '÷' => erreur.avec_aide("la division s'écrit /"),
                '\u{a0}' | '\u{202f}' => {
                    erreur.avec_aide("remplacez l'espace insécable par une espace simple")
                }
                _ => erreur,
            });
        };
        self.pos += symbole.len();
        let e = self.depuis(debut);
        match symbole {
            "(" | "[" | "{" => self.ouvrants.push((symbole, e)),
            ")" | "]" | "}" => match self.ouvrants.pop() {
                Some((ouvrant, _)) if fermant(ouvrant) == symbole => {}
                Some((ouvrant, o)) => {
                    return Err(Erreur::nouvelle(
                        Genre::Syntaxe,
                        format!(
                            "« {symbole} » ne referme pas « {ouvrant} » (ligne {}, colonne {})",
                            o.ligne, o.colonne
                        ),
                        e,
                    )
                    .avec_aide(format!("écrivez « {} »", fermant(ouvrant))))
                }
                None => {
                    return Err(Erreur::nouvelle(
                        Genre::Syntaxe,
                        format!("« {symbole} » ne referme rien"),
                        e,
                    ))
                }
            },
            _ => {}
        }
        self.ajouter(TypeJeton::Symbole(symbole), e);
        Ok(())
    }
}

fn fermant(ouvrant: &str) -> &'static str {
    match ouvrant {
        "(" => ")",
        "[" => "]",
        _ => "}",
    }
}

fn entier_trop_grand(e: Etendue) -> Erreur {
    Erreur::nouvelle(Genre::Lexicale, "cet entier est trop grand", e)
        .avec_aide(crate::grand::LIMITE)
}

#[cfg(test)]
mod tests {
    use super::TypeJeton::*;
    use super::*;

    fn genres(source: &str) -> Vec<TypeJeton> {
        decouper(source)
            .unwrap()
            .into_iter()
            .map(|j| j.genre)
            .collect()
    }

    fn erreur(source: &str) -> Erreur {
        decouper(source).unwrap_err()
    }

    #[test]
    fn nombres() {
        assert_eq!(
            genres("12 3.5 1_000 2e3 1.5e-2"),
            vec![
                Entier(12),
                Decimal(3.5),
                Entier(1000),
                Decimal(2000.0),
                Decimal(0.015),
                NouvelleLigne,
                Fin
            ]
        );
        assert!(erreur("12abc").message.contains("nombre mal écrit"));
        assert!(erreur("1_").message.contains("nombre mal écrit"));
        assert_eq!(
            genres("9223372036854775807 009223372036854775808")[..2],
            [
                Entier(i64::MAX),
                TypeJeton::Grand(Rc::new((1_i128 << 63).into()))
            ]
        );
        assert!(erreur(&"9".repeat(400_000)).message.contains("trop grand"));
        assert!(erreur("1e999").message.contains("trop grand"));
    }

    #[test]
    fn textes_et_echappements() {
        assert_eq!(genres(r#""a\n\u{e9}""#)[0], Texte("a\né".into()));
        assert_eq!(genres(r#"'l\'été'"#)[0], Texte("l'été".into()));
        for source in [
            r#""abc"#,
            "\"abc\\",
            "\"abc\\\n\"",
            r#""\q""#,
            r#""\u{d800}""#,
            r#""\u{}""#,
        ] {
            assert_eq!(erreur(source).genre, Genre::Lexicale, "{source}");
        }
    }

    #[test]
    fn mots_cles_composes() {
        assert_eq!(genres("tant  que")[0], Mot(MotCle::TantQue));
        assert_eq!(genres("sinon si")[0], Mot(MotCle::SinonSi));
        assert_eq!(genres("sinon")[0], Mot(MotCle::Sinon));
        assert_eq!(
            genres("sinon six")[..2],
            [Mot(MotCle::Sinon), Nom("six".into())]
        );
        assert_eq!(genres("tant")[0], Nom("tant".into()));
        assert_eq!(genres("siècle")[0], Nom("siècle".into()));
    }

    #[test]
    fn chaque_mot_cle_se_relit() {
        for mot in [
            "si",
            "sinon si",
            "sinon",
            "pour",
            "dans",
            "tant que",
            "arrêter",
            "continuer",
            "fonction",
            "retourner",
            "importer",
            "comme",
            "depuis",
            "essayer",
            "sauf",
            "vrai",
            "faux",
            "rien",
            "et",
            "ou",
            "non",
        ] {
            match &genres(mot)[0] {
                Mot(m) => assert_eq!(m.texte(), mot),
                autre => panic!("{mot} lu comme {autre:?}"),
            }
        }
    }

    #[test]
    fn indentation_et_retours() {
        assert_eq!(
            genres("a\n    b\n        c\nd"),
            vec![
                Nom("a".into()),
                NouvelleLigne,
                Indentation,
                Nom("b".into()),
                NouvelleLigne,
                Indentation,
                Nom("c".into()),
                NouvelleLigne,
                Desindentation,
                Desindentation,
                Nom("d".into()),
                NouvelleLigne,
                Fin
            ]
        );
        // Un bloc encore ouvert à la fin du fichier est refermé.
        assert_eq!(genres("a\n  b")[4..], [NouvelleLigne, Desindentation, Fin]);
    }

    #[test]
    fn lignes_vides_et_commentaires_ignores() {
        assert_eq!(
            genres("a\n\n      # commentaire\n   \nb # fin\r\n"),
            vec![
                Nom("a".into()),
                NouvelleLigne,
                Nom("b".into()),
                NouvelleLigne,
                Fin
            ]
        );
        assert_eq!(genres(""), vec![Fin]);
        assert_eq!(genres("\u{feff}# seul"), vec![Fin]);
    }

    #[test]
    fn indentation_invalide() {
        let e = erreur("a\n    b\n  c");
        assert_eq!((e.etendue.ligne, e.etendue.colonne), (3, 1));
        let e = erreur("a\n  \tb");
        assert_eq!((e.etendue.ligne, e.etendue.colonne), (2, 3));
    }

    #[test]
    fn parentheses_sur_plusieurs_lignes() {
        assert_eq!(
            genres("(1 +\n      2) + 3\n4"),
            vec![
                Symbole("("),
                Entier(1),
                Symbole("+"),
                Entier(2),
                Symbole(")"),
                Symbole("+"),
                Entier(3),
                NouvelleLigne,
                Entier(4),
                NouvelleLigne,
                Fin
            ]
        );
        assert!(erreur("(1").incomplet);
        assert!(!erreur("(1]").incomplet);
        assert!(!erreur("1)").incomplet);
    }

    #[test]
    fn colonnes_en_caracteres() {
        let jetons = decouper("\"été\" + 1").unwrap();
        assert_eq!(jetons[1].etendue, Etendue::nouvelle(1, 7, 1));
    }
}
