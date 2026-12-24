//! Zones d'un enregistrement COBOL : textes EBCDIC, nombres étendus, condensés
//! (COMP-3) et binaires. Le module `cobol.fe` lit la description et l'emploie.
//!
//! Une zone est lue exactement ou refusée : un chiffre abîmé n'est jamais deviné.

use crate::exact::{Arrondi, Exact};

/// Codage des caractères d'un fichier.
#[derive(Clone, Copy, PartialEq)]
pub enum Page {
    /// Table vers Latin-1, et vrai si l'euro y remplace « ¤ ».
    Ebcdic(&'static [u8; 256], bool),
    Latin1,
    Windows,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Sorte {
    Texte,
    /// Un chiffre par octet ; le signe est dans le dernier.
    Zone,
    /// Un chiffre par octet, et un octet de plus pour le signe.
    SigneAvant,
    SigneApres,
    /// COMP-3 : deux chiffres par octet, le signe à la fin.
    Condense,
    /// COMP : complément à deux, octet fort en premier.
    Binaire,
}

/// Une zone sans son nom ni sa place.
#[derive(Clone, Copy)]
pub struct Zone {
    pub sorte: Sorte,
    pub signe: bool,
    /// Caractères d'un texte, ou chiffres d'un nombre.
    pub taille: usize,
    pub decimales: u8,
    pub page: Page,
}

impl Page {
    pub const NOMS: [(&'static str, Page); 8] = [
        ("cp037", Page::Ebcdic(&CP037, false)),
        ("cp297", Page::Ebcdic(&CP297, false)),
        ("cp500", Page::Ebcdic(&CP500, false)),
        ("cp1140", Page::Ebcdic(&CP037, true)),
        ("cp1147", Page::Ebcdic(&CP297, true)),
        ("cp1148", Page::Ebcdic(&CP500, true)),
        ("latin-1", Page::Latin1),
        ("cp1252", Page::Windows),
    ];

    pub fn lire(nom: &str) -> Option<Page> {
        Self::NOMS.iter().find(|(n, _)| *n == nom).map(|(_, p)| *p)
    }

    /// `None` si cet octet ne désigne rien.
    fn caractere(self, octet: u8) -> Option<char> {
        match self {
            Page::Ebcdic(_, true) if octet == 0x9F => Some('€'),
            Page::Ebcdic(table, _) => Some(table[usize::from(octet)].into()),
            Page::Windows if (0x80..0xA0).contains(&octet) => {
                Some(WINDOWS[usize::from(octet - 0x80)]).filter(|c| *c != '\0')
            }
            Page::Latin1 | Page::Windows => Some(octet.into()),
        }
    }

    fn octet(self, c: char) -> Option<u8> {
        (0..=255).find(|o| self.caractere(*o) == Some(c))
    }

    /// Octet du chiffre 0 ; les neuf autres le suivent.
    fn zero(self) -> u8 {
        match self {
            Page::Ebcdic(..) => 0xF0,
            _ => b'0',
        }
    }

    fn chiffre(self, octet: u8) -> Option<u8> {
        octet.checked_sub(self.zero()).filter(|n| *n <= 9)
    }

    /// Dernier chiffre d'un nombre étendu signé, et vrai s'il est négatif.
    fn chiffre_signe(self, octet: u8) -> Option<(u8, bool)> {
        if let Page::Ebcdic(..) = self {
            return Some((octet & 15, negatif(octet >> 4)?)).filter(|(n, _)| *n <= 9);
        }
        Some(match octet {
            b'0'..=b'9' => (octet - b'0', false),
            // Micro Focus et GnuCOBOL.
            b'p'..=b'y' => (octet - b'p', true),
            // Un fichier EBCDIC transféré comme un texte.
            b'{' => (0, false),
            b'A'..=b'I' => (octet - b'A' + 1, false),
            b'}' => (0, true),
            b'J'..=b'R' => (octet - b'J' + 1, true),
            _ => return None,
        })
    }

    fn signer(self, chiffre: u8, negatif: bool) -> u8 {
        match (self, negatif) {
            (Page::Ebcdic(..), false) => 0xC0 + chiffre,
            (Page::Ebcdic(..), true) => 0xD0 + chiffre,
            (_, false) => b'0' + chiffre,
            (_, true) => b'p' + chiffre,
        }
    }
}

/// Sens d'un demi-octet de signe. IBM en accepte plusieurs.
fn negatif(signe: u8) -> Option<bool> {
    match signe {
        0xA | 0xC | 0xE | 0xF => Some(false),
        0xB | 0xD => Some(true),
        _ => None,
    }
}

fn en_hexadecimal(octets: &[u8]) -> String {
    let ecrits: Vec<String> = octets.iter().map(|o| format!("{o:02X}")).collect();
    ecrits.join(" ")
}

impl Zone {
    pub const SORTES: [(&'static str, Sorte); 6] = [
        ("texte", Sorte::Texte),
        ("étendu", Sorte::Zone),
        ("signe avant", Sorte::SigneAvant),
        ("signe après", Sorte::SigneApres),
        ("condensé", Sorte::Condense),
        ("binaire", Sorte::Binaire),
    ];

    /// Une taille que cette sorte de zone permet.
    pub fn possible(&self) -> bool {
        let max = match self.sorte {
            Sorte::Texte => 1 << 20,
            Sorte::Binaire => 18,
            _ => 38,
        };
        (1..=max).contains(&self.taille) && usize::from(self.decimales) <= self.taille
    }

    /// Nombre d'octets.
    pub fn largeur(&self) -> usize {
        match self.sorte {
            Sorte::Texte | Sorte::Zone => self.taille,
            Sorte::SigneAvant | Sorte::SigneApres => self.taille + 1,
            Sorte::Condense => self.taille / 2 + 1,
            Sorte::Binaire => match self.taille {
                0..=4 => 2,
                5..=9 => 4,
                _ => 8,
            },
        }
    }

    /// Les espaces de la fin ne comptent pas.
    pub fn lire_texte(&self, octets: &[u8]) -> Result<String, String> {
        let mut lu = String::with_capacity(octets.len());
        for octet in octets {
            let c = self.page.caractere(*octet).ok_or_else(|| {
                format!("l'octet {octet:02X} n'est pas un caractère de cette page de codes")
            })?;
            lu.push(c);
        }
        lu.truncate(lu.trim_end_matches(' ').len());
        Ok(lu)
    }

    pub fn ecrire_texte(&self, texte: &str) -> Result<Vec<u8>, String> {
        let mut octets = Vec::with_capacity(self.taille);
        for c in texte.chars() {
            let octet = self.page.octet(c).ok_or_else(|| {
                format!("le caractère « {c} » n'existe pas dans cette page de codes")
            })?;
            octets.push(octet);
        }
        if octets.len() > self.taille {
            return Err(format!(
                "« {texte} » ne tient pas en {} caractères",
                self.taille
            ));
        }
        octets.resize(self.taille, self.page.octet(' ').unwrap_or(b' '));
        Ok(octets)
    }

    pub fn lire_nombre(&self, octets: &[u8]) -> Result<Exact, String> {
        let refus = || {
            format!(
                "{} n'est pas un nombre {} de {} chiffres",
                en_hexadecimal(octets),
                self.sorte.nom(),
                self.taille
            )
        };
        let unites = match self.sorte {
            Sorte::Binaire => self.lire_binaire(octets),
            _ => self.lire_chiffres(octets).ok_or_else(refus)?,
        };
        Exact::nouveau(unites, self.decimales).map_err(|_| refus())
    }

    fn lire_binaire(&self, octets: &[u8]) -> i128 {
        let signe = self.signe && octets.first().is_some_and(|o| *o >= 128);
        let debut = if signe { -1 } else { 0 };
        octets.iter().fold(debut, |n, o| (n << 8) | i128::from(*o))
    }

    fn lire_chiffres(&self, octets: &[u8]) -> Option<i128> {
        let (mut unites, mut moins) = (0_i128, false);
        let mut ajouter = |chiffre: u8| unites = unites * 10 + i128::from(chiffre);
        let signe = |octet: u8| match self.page.caractere(octet) {
            Some('+') => Some(false),
            Some('-') => Some(true),
            _ => None,
        };
        let (dernier, debut) = octets.split_last()?;
        match self.sorte {
            Sorte::Condense => {
                for (rang, octet) in octets.iter().enumerate() {
                    let (haut, bas) = (octet >> 4, octet & 15);
                    // Un nombre pair de chiffres laisse la première place vide.
                    if haut > 9 || rang == 0 && self.taille.is_multiple_of(2) && haut > 0 {
                        return None;
                    }
                    ajouter(haut);
                    if rang < debut.len() {
                        ajouter(Some(bas).filter(|n| *n <= 9)?);
                    } else {
                        moins = negatif(bas)?;
                    }
                }
            }
            Sorte::Zone if self.signe => {
                for octet in debut {
                    ajouter(self.page.chiffre(*octet)?);
                }
                let (chiffre, negatif) = self.page.chiffre_signe(*dernier)?;
                ajouter(chiffre);
                moins = negatif;
            }
            Sorte::SigneAvant => {
                moins = signe(octets[0])?;
                for octet in &octets[1..] {
                    ajouter(self.page.chiffre(*octet)?);
                }
            }
            Sorte::SigneApres => {
                moins = signe(*dernier)?;
                for octet in debut {
                    ajouter(self.page.chiffre(*octet)?);
                }
            }
            _ => {
                for octet in octets {
                    ajouter(self.page.chiffre(*octet)?);
                }
            }
        }
        if moins && !self.signe {
            return None;
        }
        Some(if moins { -unites } else { unites })
    }

    pub fn ecrire_nombre(&self, x: Exact) -> Result<Vec<u8>, String> {
        let coupe = x
            .arrondi(self.decimales, Arrondi::Tronque)
            .map_err(|_| format!("{x} a trop de chiffres"))?;
        if coupe != x {
            return Err(format!("{x} a plus de {} décimales", self.decimales));
        }
        let unites = coupe.unites();
        let absolu = unites.unsigned_abs();
        if absolu >= 10_u128.pow(self.taille as u32) {
            let entiers = self.taille - usize::from(self.decimales);
            return Err(format!("{x} dépasse {entiers} chiffres avant le point"));
        }
        let moins = unites < 0;
        if moins && !self.signe {
            return Err(format!(
                "cette zone n'a pas de signe et ne peut pas contenir {x}"
            ));
        }
        if self.sorte == Sorte::Binaire {
            let octets = unites.to_be_bytes();
            return Ok(octets[octets.len() - self.largeur()..].to_vec());
        }
        let chiffre = |rang: usize| (absolu / 10_u128.pow(rang as u32) % 10) as u8;
        if self.sorte == Sorte::Condense {
            let signe = match (self.signe, moins) {
                (false, _) => 0xF,
                (true, false) => 0xC,
                (true, true) => 0xD,
            };
            let demis = |rang: usize| if rang < self.taille { chiffre(rang) } else { 0 };
            let largeur = self.largeur();
            return Ok((0..largeur)
                .map(|i| {
                    let rang = 2 * (largeur - 1 - i);
                    demis(rang) << 4 | if rang == 0 { signe } else { demis(rang - 1) }
                })
                .collect());
        }
        let mut octets: Vec<u8> = (0..self.taille)
            .rev()
            .map(|rang| self.page.zero() + chiffre(rang))
            .collect();
        let signe = self.page.octet(if moins { '-' } else { '+' }).unwrap_or(0);
        match self.sorte {
            Sorte::SigneAvant => octets.insert(0, signe),
            Sorte::SigneApres => octets.push(signe),
            _ if self.signe => {
                octets.pop();
                octets.push(self.page.signer(chiffre(0), moins));
            }
            _ => {}
        }
        Ok(octets)
    }
}

impl Sorte {
    fn nom(self) -> &'static str {
        match self {
            Sorte::Condense => "condensé (COMP-3)",
            Sorte::SigneAvant | Sorte::SigneApres => "à signe séparé",
            _ => "étendu (DISPLAY)",
        }
    }
}

/// De 0x80 à 0x9F, ce qui distingue Windows de Latin-1.
const WINDOWS: [char; 32] = [
    '€', '\0', '‚', 'ƒ', '„', '…', '†', '‡', 'ˆ', '‰', 'Š', '‹', 'Œ', '\0', 'Ž', '\0', '\0', '‘',
    '’', '“', '”', '•', '–', '—', '˜', '™', 'š', '›', 'œ', '\0', 'ž', 'Ÿ',
];

// Tables données par Windows ; celles de Python, pour 037 et 500, sont les mêmes.

#[rustfmt::skip]
static CP037: [u8; 256] = [
    0x00, 0x01, 0x02, 0x03, 0x9C, 0x09, 0x86, 0x7F, 0x97, 0x8D, 0x8E, 0x0B, 0x0C, 0x0D, 0x0E, 0x0F,
    0x10, 0x11, 0x12, 0x13, 0x9D, 0x85, 0x08, 0x87, 0x18, 0x19, 0x92, 0x8F, 0x1C, 0x1D, 0x1E, 0x1F,
    0x80, 0x81, 0x82, 0x83, 0x84, 0x0A, 0x17, 0x1B, 0x88, 0x89, 0x8A, 0x8B, 0x8C, 0x05, 0x06, 0x07,
    0x90, 0x91, 0x16, 0x93, 0x94, 0x95, 0x96, 0x04, 0x98, 0x99, 0x9A, 0x9B, 0x14, 0x15, 0x9E, 0x1A,
    0x20, 0xA0, 0xE2, 0xE4, 0xE0, 0xE1, 0xE3, 0xE5, 0xE7, 0xF1, 0xA2, 0x2E, 0x3C, 0x28, 0x2B, 0x7C,
    0x26, 0xE9, 0xEA, 0xEB, 0xE8, 0xED, 0xEE, 0xEF, 0xEC, 0xDF, 0x21, 0x24, 0x2A, 0x29, 0x3B, 0xAC,
    0x2D, 0x2F, 0xC2, 0xC4, 0xC0, 0xC1, 0xC3, 0xC5, 0xC7, 0xD1, 0xA6, 0x2C, 0x25, 0x5F, 0x3E, 0x3F,
    0xF8, 0xC9, 0xCA, 0xCB, 0xC8, 0xCD, 0xCE, 0xCF, 0xCC, 0x60, 0x3A, 0x23, 0x40, 0x27, 0x3D, 0x22,
    0xD8, 0x61, 0x62, 0x63, 0x64, 0x65, 0x66, 0x67, 0x68, 0x69, 0xAB, 0xBB, 0xF0, 0xFD, 0xFE, 0xB1,
    0xB0, 0x6A, 0x6B, 0x6C, 0x6D, 0x6E, 0x6F, 0x70, 0x71, 0x72, 0xAA, 0xBA, 0xE6, 0xB8, 0xC6, 0xA4,
    0xB5, 0x7E, 0x73, 0x74, 0x75, 0x76, 0x77, 0x78, 0x79, 0x7A, 0xA1, 0xBF, 0xD0, 0xDD, 0xDE, 0xAE,
    0x5E, 0xA3, 0xA5, 0xB7, 0xA9, 0xA7, 0xB6, 0xBC, 0xBD, 0xBE, 0x5B, 0x5D, 0xAF, 0xA8, 0xB4, 0xD7,
    0x7B, 0x41, 0x42, 0x43, 0x44, 0x45, 0x46, 0x47, 0x48, 0x49, 0xAD, 0xF4, 0xF6, 0xF2, 0xF3, 0xF5,
    0x7D, 0x4A, 0x4B, 0x4C, 0x4D, 0x4E, 0x4F, 0x50, 0x51, 0x52, 0xB9, 0xFB, 0xFC, 0xF9, 0xFA, 0xFF,
    0x5C, 0xF7, 0x53, 0x54, 0x55, 0x56, 0x57, 0x58, 0x59, 0x5A, 0xB2, 0xD4, 0xD6, 0xD2, 0xD3, 0xD5,
    0x30, 0x31, 0x32, 0x33, 0x34, 0x35, 0x36, 0x37, 0x38, 0x39, 0xB3, 0xDB, 0xDC, 0xD9, 0xDA, 0x9F,
];

#[rustfmt::skip]
static CP297: [u8; 256] = [
    0x00, 0x01, 0x02, 0x03, 0x9C, 0x09, 0x86, 0x7F, 0x97, 0x8D, 0x8E, 0x0B, 0x0C, 0x0D, 0x0E, 0x0F,
    0x10, 0x11, 0x12, 0x13, 0x9D, 0x85, 0x08, 0x87, 0x18, 0x19, 0x92, 0x8F, 0x1C, 0x1D, 0x1E, 0x1F,
    0x80, 0x81, 0x82, 0x83, 0x84, 0x0A, 0x17, 0x1B, 0x88, 0x89, 0x8A, 0x8B, 0x8C, 0x05, 0x06, 0x07,
    0x90, 0x91, 0x16, 0x93, 0x94, 0x95, 0x96, 0x04, 0x98, 0x99, 0x9A, 0x9B, 0x14, 0x15, 0x9E, 0x1A,
    0x20, 0xA0, 0xE2, 0xE4, 0x40, 0xE1, 0xE3, 0xE5, 0x5C, 0xF1, 0xB0, 0x2E, 0x3C, 0x28, 0x2B, 0x21,
    0x26, 0x7B, 0xEA, 0xEB, 0x7D, 0xED, 0xEE, 0xEF, 0xEC, 0xDF, 0xA7, 0x24, 0x2A, 0x29, 0x3B, 0x5E,
    0x2D, 0x2F, 0xC2, 0xC4, 0xC0, 0xC1, 0xC3, 0xC5, 0xC7, 0xD1, 0xF9, 0x2C, 0x25, 0x5F, 0x3E, 0x3F,
    0xF8, 0xC9, 0xCA, 0xCB, 0xC8, 0xCD, 0xCE, 0xCF, 0xCC, 0xB5, 0x3A, 0xA3, 0xE0, 0x27, 0x3D, 0x22,
    0xD8, 0x61, 0x62, 0x63, 0x64, 0x65, 0x66, 0x67, 0x68, 0x69, 0xAB, 0xBB, 0xF0, 0xFD, 0xFE, 0xB1,
    0x5B, 0x6A, 0x6B, 0x6C, 0x6D, 0x6E, 0x6F, 0x70, 0x71, 0x72, 0xAA, 0xBA, 0xE6, 0xB8, 0xC6, 0xA4,
    0x60, 0xA8, 0x73, 0x74, 0x75, 0x76, 0x77, 0x78, 0x79, 0x7A, 0xA1, 0xBF, 0xD0, 0xDD, 0xDE, 0xAE,
    0xA2, 0x23, 0xA5, 0xB7, 0xA9, 0x5D, 0xB6, 0xBC, 0xBD, 0xBE, 0xAC, 0x7C, 0xAF, 0x7E, 0xB4, 0xD7,
    0xE9, 0x41, 0x42, 0x43, 0x44, 0x45, 0x46, 0x47, 0x48, 0x49, 0xAD, 0xF4, 0xF6, 0xF2, 0xF3, 0xF5,
    0xE8, 0x4A, 0x4B, 0x4C, 0x4D, 0x4E, 0x4F, 0x50, 0x51, 0x52, 0xB9, 0xFB, 0xFC, 0xA6, 0xFA, 0xFF,
    0xE7, 0xF7, 0x53, 0x54, 0x55, 0x56, 0x57, 0x58, 0x59, 0x5A, 0xB2, 0xD4, 0xD6, 0xD2, 0xD3, 0xD5,
    0x30, 0x31, 0x32, 0x33, 0x34, 0x35, 0x36, 0x37, 0x38, 0x39, 0xB3, 0xDB, 0xDC, 0xD9, 0xDA, 0x9F,
];

#[rustfmt::skip]
static CP500: [u8; 256] = [
    0x00, 0x01, 0x02, 0x03, 0x9C, 0x09, 0x86, 0x7F, 0x97, 0x8D, 0x8E, 0x0B, 0x0C, 0x0D, 0x0E, 0x0F,
    0x10, 0x11, 0x12, 0x13, 0x9D, 0x85, 0x08, 0x87, 0x18, 0x19, 0x92, 0x8F, 0x1C, 0x1D, 0x1E, 0x1F,
    0x80, 0x81, 0x82, 0x83, 0x84, 0x0A, 0x17, 0x1B, 0x88, 0x89, 0x8A, 0x8B, 0x8C, 0x05, 0x06, 0x07,
    0x90, 0x91, 0x16, 0x93, 0x94, 0x95, 0x96, 0x04, 0x98, 0x99, 0x9A, 0x9B, 0x14, 0x15, 0x9E, 0x1A,
    0x20, 0xA0, 0xE2, 0xE4, 0xE0, 0xE1, 0xE3, 0xE5, 0xE7, 0xF1, 0x5B, 0x2E, 0x3C, 0x28, 0x2B, 0x21,
    0x26, 0xE9, 0xEA, 0xEB, 0xE8, 0xED, 0xEE, 0xEF, 0xEC, 0xDF, 0x5D, 0x24, 0x2A, 0x29, 0x3B, 0x5E,
    0x2D, 0x2F, 0xC2, 0xC4, 0xC0, 0xC1, 0xC3, 0xC5, 0xC7, 0xD1, 0xA6, 0x2C, 0x25, 0x5F, 0x3E, 0x3F,
    0xF8, 0xC9, 0xCA, 0xCB, 0xC8, 0xCD, 0xCE, 0xCF, 0xCC, 0x60, 0x3A, 0x23, 0x40, 0x27, 0x3D, 0x22,
    0xD8, 0x61, 0x62, 0x63, 0x64, 0x65, 0x66, 0x67, 0x68, 0x69, 0xAB, 0xBB, 0xF0, 0xFD, 0xFE, 0xB1,
    0xB0, 0x6A, 0x6B, 0x6C, 0x6D, 0x6E, 0x6F, 0x70, 0x71, 0x72, 0xAA, 0xBA, 0xE6, 0xB8, 0xC6, 0xA4,
    0xB5, 0x7E, 0x73, 0x74, 0x75, 0x76, 0x77, 0x78, 0x79, 0x7A, 0xA1, 0xBF, 0xD0, 0xDD, 0xDE, 0xAE,
    0xA2, 0xA3, 0xA5, 0xB7, 0xA9, 0xA7, 0xB6, 0xBC, 0xBD, 0xBE, 0xAC, 0x7C, 0xAF, 0xA8, 0xB4, 0xD7,
    0x7B, 0x41, 0x42, 0x43, 0x44, 0x45, 0x46, 0x47, 0x48, 0x49, 0xAD, 0xF4, 0xF6, 0xF2, 0xF3, 0xF5,
    0x7D, 0x4A, 0x4B, 0x4C, 0x4D, 0x4E, 0x4F, 0x50, 0x51, 0x52, 0xB9, 0xFB, 0xFC, 0xF9, 0xFA, 0xFF,
    0x5C, 0xF7, 0x53, 0x54, 0x55, 0x56, 0x57, 0x58, 0x59, 0x5A, 0xB2, 0xD4, 0xD6, 0xD2, 0xD3, 0xD5,
    0x30, 0x31, 0x32, 0x33, 0x34, 0x35, 0x36, 0x37, 0x38, 0x39, 0xB3, 0xDB, 0xDC, 0xD9, 0xDA, 0x9F,
];

#[cfg(test)]
mod essais {
    use super::*;

    const EBCDIC: Page = Page::Ebcdic(&CP037, false);

    fn zone(sorte: Sorte, signe: bool, taille: usize, decimales: u8, page: Page) -> Zone {
        Zone {
            sorte,
            signe,
            taille,
            decimales,
            page,
        }
    }

    fn x(ecrit: &str) -> Exact {
        Exact::lire(ecrit).unwrap().unwrap()
    }

    /// Représentations données par la documentation d'IBM Enterprise COBOL
    /// pour +1234, -1234 et 1234.
    #[test]
    fn exemples_d_ibm() {
        use Sorte::{Binaire, Condense, SigneApres, SigneAvant, Zone as Etendu};
        for (sorte, signe, valeur, octets) in [
            (Etendu, true, "1234", &[0xF1, 0xF2, 0xF3, 0xC4][..]),
            (Etendu, true, "-1234", &[0xF1, 0xF2, 0xF3, 0xD4]),
            (Etendu, false, "1234", &[0xF1, 0xF2, 0xF3, 0xF4]),
            (SigneAvant, true, "1234", &[0x4E, 0xF1, 0xF2, 0xF3, 0xF4]),
            (SigneAvant, true, "-1234", &[0x60, 0xF1, 0xF2, 0xF3, 0xF4]),
            (SigneApres, true, "1234", &[0xF1, 0xF2, 0xF3, 0xF4, 0x4E]),
            (SigneApres, true, "-1234", &[0xF1, 0xF2, 0xF3, 0xF4, 0x60]),
            (Condense, true, "1234", &[0x01, 0x23, 0x4C]),
            (Condense, true, "-1234", &[0x01, 0x23, 0x4D]),
            (Condense, false, "1234", &[0x01, 0x23, 0x4F]),
            (Binaire, true, "1234", &[0x04, 0xD2]),
            (Binaire, true, "-1234", &[0xFB, 0x2E]),
            (Binaire, false, "1234", &[0x04, 0xD2]),
        ] {
            let z = zone(sorte, signe, 4, 0, EBCDIC);
            assert_eq!(z.lire_nombre(octets).unwrap(), x(valeur), "{sorte:?}");
            assert_eq!(z.ecrire_nombre(x(valeur)).unwrap(), octets, "{sorte:?}");
            assert_eq!(z.largeur(), octets.len());
        }
    }

    #[test]
    fn aller_et_retour() {
        for (_, sorte) in &Zone::SORTES[1..] {
            for page in [EBCDIC, Page::Latin1] {
                for taille in [1, 2, 3, 4, 5, 9, 10, 17, 18, 31, 38] {
                    let z = zone(*sorte, true, taille, 1, page);
                    if !z.possible() {
                        continue;
                    }
                    let plus_grand = 10_i128.pow(taille as u32) - 1;
                    for n in [0, 1, -1, 9, -9, plus_grand, -plus_grand, plus_grand / 7] {
                        let valeur = Exact::nouveau(n, 1).unwrap();
                        let octets = z.ecrire_nombre(valeur).unwrap();
                        assert_eq!(octets.len(), z.largeur());
                        assert_eq!(z.lire_nombre(&octets).unwrap(), valeur, "{sorte:?} {n}");
                    }
                    if taille < 38 {
                        let trop = Exact::nouveau(plus_grand + 1, 1).unwrap();
                        assert!(z.ecrire_nombre(trop).is_err());
                    }
                }
            }
        }
    }

    #[test]
    fn signes_et_refus() {
        let condense = zone(Sorte::Condense, true, 3, 2, EBCDIC);
        for (octets, attendu) in [
            ([0x12, 0x3A], Some("1.23")),
            ([0x12, 0x3B], Some("-1.23")),
            ([0x12, 0x3E], Some("1.23")),
            ([0x00, 0x0D], Some("0")),
            ([0x12, 0x34], None),
            ([0x1A, 0x3C], None),
            ([0x40, 0x40], None),
        ] {
            let lu = condense.lire_nombre(&octets).ok();
            assert_eq!(lu, attendu.map(x), "{octets:02X?}");
        }
        // Le demi-octet de trop doit être vide.
        let pair = zone(Sorte::Condense, true, 2, 0, EBCDIC);
        assert!(pair.lire_nombre(&[0x12, 0x3C]).is_err());
        // Un fichier EBCDIC devenu un texte garde ses signes : « 12} » vaut -120.
        let etendu = zone(Sorte::Zone, true, 3, 0, Page::Latin1);
        for (ecrit, attendu) in [
            ("12}", "-120"),
            ("12{", "120"),
            ("12A", "121"),
            ("12s", "-123"),
        ] {
            assert_eq!(etendu.lire_nombre(ecrit.as_bytes()).unwrap(), x(attendu));
        }
        assert!(etendu.lire_nombre(b"   ").is_err());
        assert!(etendu.lire_nombre(b"1 2").is_err());
        let sans_signe = zone(Sorte::Condense, false, 3, 0, EBCDIC);
        assert!(sans_signe.lire_nombre(&[0x12, 0x3D]).is_err());
        assert!(sans_signe.ecrire_nombre(x("-1")).is_err());
        assert!(condense.ecrire_nombre(x("1.234")).is_err());
    }

    #[test]
    fn textes() {
        let francaise = zone(Sorte::Texte, false, 10, 0, Page::lire("cp1147").unwrap());
        // Dans la page française, « é » est à la place de « { » et « à » de « @ ».
        assert_eq!(
            francaise
                .lire_texte(&[0xC1, 0xC0, 0x7C, 0x9F, 0x40])
                .unwrap(),
            "Aéà€"
        );
        let octets = francaise.ecrire_texte("Aéà€").unwrap();
        assert_eq!(
            octets,
            [0xC1, 0xC0, 0x7C, 0x9F, 0x40, 0x40, 0x40, 0x40, 0x40, 0x40]
        );
        assert!(francaise.ecrire_texte("œuf").is_err());
        assert!(francaise.ecrire_texte("onze lettres").is_err());
        for (nom, page) in Page::NOMS {
            let mut connus = 0;
            for octet in 0..=255 {
                if let Some(c) = page.caractere(octet) {
                    assert_eq!(page.octet(c), Some(octet), "{nom}");
                    connus += 1;
                }
            }
            assert_eq!(connus, if nom == "cp1252" { 251 } else { 256 }, "{nom}");
            let chiffres = zone(Sorte::Texte, false, 10, 0, page);
            let zero = page.zero();
            let octets: Vec<u8> = (zero..zero + 10).collect();
            assert_eq!(chiffres.lire_texte(&octets).unwrap(), "0123456789", "{nom}");
        }
    }
}
