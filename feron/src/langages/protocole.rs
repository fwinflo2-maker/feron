//! Ce que Feron et un autre langage s'écrivent : une ligne par message, faite
//! d'une seule valeur. Chaque hôte la lit en quelques lignes, sans
//! bibliothèque.
//!
//! `n` rien, `t` vrai, `f` faux, `i12;` entier, `d1.5;` décimal, `e1.50;`
//! exact, `sBASE64;` texte, `l2;` suivi de deux valeurs, `m1;` suivi d'une clé
//! et de sa valeur, `r3;` objet de l'hôte, `c4;` fonction de Feron. L'hôte
//! présente un objet à lui avec `o3;BASE64;`, son numéro et son type.

use super::{Hote, Lointain};
use crate::dico::Dico;
use crate::erreurs::{Erreur, Etendue, Genre};
use crate::exact::Exact;
use crate::grand::Grand;
use crate::valeurs::{Forme, Resultat, Valeur};
use std::fmt::Write;
use std::rc::Rc;

/// Au-delà, une valeur se contient sans doute elle-même.
const PROFONDEUR_MAX: usize = 200;
const LETTRES: &[u8; 64] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/";

pub fn texte(t: &str, sortie: &mut String) {
    sortie.push('s');
    for trois in t.as_bytes().chunks(3) {
        let n = trois
            .iter()
            .chain([0, 0].iter())
            .take(3)
            .fold(0u32, |n, o| n << 8 | u32::from(*o));
        for rang in 0..4 {
            sortie.push(if rang <= trois.len() {
                char::from(LETTRES[(n >> (18 - 6 * rang) & 63) as usize])
            } else {
                '='
            });
        }
    }
    sortie.push(';');
}

fn octets(base64: &[u8]) -> Option<Vec<u8>> {
    let mut lus = Vec::with_capacity(base64.len() / 4 * 3);
    let (mut n, mut bits) = (0u32, 0);
    for o in base64.iter().filter(|o| **o != b'=') {
        let rang = match o {
            b'A'..=b'Z' => o - b'A',
            b'a'..=b'z' => o - b'a' + 26,
            b'0'..=b'9' => o - b'0' + 52,
            b'+' => 62,
            b'/' => 63,
            _ => return None,
        };
        n = n << 6 | u32::from(rang);
        bits += 6;
        if bits >= 8 {
            bits -= 8;
            lus.push((n >> bits) as u8);
            n &= (1 << bits) - 1;
        }
    }
    Some(lus)
}

/// Écrit une valeur de Feron pour l'hôte.
pub fn coder(hote: &Hote, v: &Valeur, sortie: &mut String, profondeur: usize) -> Resultat<()> {
    if profondeur > PROFONDEUR_MAX {
        let message = "cette valeur est trop profonde, ou se contient elle-même";
        return Err(Erreur::ailleurs(Genre::Limite, message).into());
    }
    if let Some(Valeur::Externe(x)) = v.ailleurs() {
        return coder_ailleurs(hote, v, x.0.en_tout().downcast_ref(), sortie, profondeur);
    }
    let plus = profondeur + 1;
    let suite = |valeurs: &[Valeur], sortie: &mut String| {
        let _ = write!(sortie, "l{};", valeurs.len());
        valeurs
            .iter()
            .try_for_each(|v| coder(hote, v, sortie, plus))
    };
    // Écrire dans un `String` n'échoue jamais.
    let _ = match v {
        Valeur::Rien => write!(sortie, "n"),
        Valeur::Booleen(b) => write!(sortie, "{}", if *b { 't' } else { 'f' }),
        Valeur::Entier(n) => write!(sortie, "i{n};"),
        Valeur::Grand(n) => write!(sortie, "i{n};"),
        Valeur::Decimal(d) if d.is_nan() => write!(sortie, "dNaN;"),
        Valeur::Decimal(d) if d.is_infinite() => {
            write!(sortie, "d{}Infinity;", if *d < 0.0 { "-" } else { "" })
        }
        Valeur::Decimal(d) => write!(sortie, "d{d:?};"),
        Valeur::Exact(x) => write!(sortie, "e{x};"),
        Valeur::Texte(t) => {
            texte(t, sortie);
            Ok(())
        }
        Valeur::Liste(l) => {
            let valeurs = l.0.borrow().clone();
            return suite(&valeurs, sortie);
        }
        Valeur::Tuple(t) => return suite(&t.0, sortie),
        Valeur::Intervalle(i) => {
            let valeurs: Vec<_> = (0..i.longueur())
                .map(|rang| Valeur::Entier(i.element(rang)))
                .collect();
            return suite(&valeurs, sortie);
        }
        Valeur::Dictionnaire(d) => {
            let paires: Vec<_> = d.0.borrow().paires().cloned().collect();
            let _ = write!(sortie, "m{};", paires.len());
            return paires.iter().try_for_each(|(c, v)| {
                coder(hote, c, sortie, plus)?;
                coder(hote, v, sortie, plus)
            });
        }
        Valeur::Fonction(_) | Valeur::Interne(_) | Valeur::Methode(_) | Valeur::Classe(_) => {
            write!(sortie, "c{};", hote.preter(v))
        }
        _ => return Err(refus(hote, v)),
    };
    Ok(())
}

fn refus(hote: &Hote, v: &Valeur) -> Box<Erreur> {
    let nom = hote.langage.nom();
    Erreur::ailleurs(
        Genre::Type,
        format!("{} ne se donne pas à {nom}", v.article()),
    )
    .avec_aide("donnez un nombre, un texte, une liste, un dictionnaire ou une fonction")
    .into()
}

fn coder_ailleurs(
    hote: &Hote,
    v: &Valeur,
    lointain: Option<&Lointain>,
    sortie: &mut String,
    profondeur: usize,
) -> Resultat<()> {
    if let Some(l) = lointain {
        if !std::ptr::eq(Rc::as_ptr(&l.hote), hote) {
            return Err(refus(hote, v));
        }
        let _ = write!(sortie, "r{};", l.numero);
        return Ok(());
    }
    // Une liste passée chez Python se lit à travers lui.
    let forme = match hote.python() {
        Some(pont) => pont.forme(v, false)?,
        None => return Err(refus(hote, v)),
    };
    match forme {
        Forme::Liste(valeurs) => coder(hote, &Valeur::liste(valeurs), sortie, profondeur),
        Forme::Dictionnaire(paires) => {
            let _ = write!(sortie, "m{};", paires.len());
            paires.iter().try_for_each(|(c, v)| {
                coder(hote, c, sortie, profondeur + 1)?;
                coder(hote, v, sortie, profondeur + 1)
            })
        }
        Forme::Texte(_) => Err(refus(hote, v)),
    }
}

pub struct Lecture<'a> {
    hote: &'a Hote,
    reste: &'a [u8],
}

impl<'a> Lecture<'a> {
    pub fn nouvelle(hote: &'a Hote, ligne: &'a [u8]) -> Self {
        Self { hote, reste: ligne }
    }

    /// Ce qui précède le prochain `;`.
    fn champ(&mut self) -> Option<&'a str> {
        let fin = self.reste.iter().position(|o| *o == b';')?;
        let champ = std::str::from_utf8(&self.reste[..fin]).ok()?;
        self.reste = &self.reste[fin + 1..];
        Some(champ)
    }

    fn texte(&mut self) -> Option<String> {
        let lus = octets(self.champ()?.as_bytes())?;
        Some(String::from_utf8_lossy(&lus).into_owned())
    }

    /// La valeur suivante, ou `None` si la ligne est abîmée.
    pub fn valeur(&mut self, profondeur: usize) -> Option<Valeur> {
        if profondeur > PROFONDEUR_MAX * 2 {
            return None;
        }
        let (genre, reste) = self.reste.split_first()?;
        self.reste = reste;
        Some(match genre {
            b'n' => Valeur::Rien,
            b't' => Valeur::Booleen(true),
            b'f' => Valeur::Booleen(false),
            b'i' => {
                let champ = self.champ()?;
                match champ.parse() {
                    Ok(n) => Valeur::Entier(n),
                    Err(_) => Grand::lire(champ)?.ok()?.en_valeur(),
                }
            }
            b'd' => Valeur::Decimal(self.champ()?.parse().ok()?),
            b'e' => {
                let champ = self.champ()?;
                match Exact::lire(champ) {
                    Some(Ok(x)) => Valeur::exact(x),
                    _ => Valeur::Decimal(champ.parse().ok()?),
                }
            }
            b's' => Valeur::texte(self.texte()?),
            b'l' => {
                let combien: usize = self.champ()?.parse().ok()?;
                let mut valeurs = Vec::new();
                for _ in 0..combien {
                    valeurs.push(self.valeur(profondeur + 1)?);
                }
                Valeur::liste(valeurs)
            }
            b'm' => {
                let combien: usize = self.champ()?.parse().ok()?;
                let mut dico = Dico::default();
                for _ in 0..combien {
                    let cle = self.valeur(profondeur + 1)?;
                    let valeur = self.valeur(profondeur + 1)?;
                    let rangee = crate::operations::cle(&cle, Etendue::nouvelle(0, 0, 0)).ok()?;
                    dico.inserer(rangee, cle, valeur);
                }
                Valeur::dictionnaire(dico)
            }
            b'o' => {
                let numero = self.champ()?.parse().ok()?;
                let nom = self.texte()?;
                self.hote.objet(numero, nom)?
            }
            b'c' => self.hote.pretee(self.champ()?.parse().ok()?)?,
            _ => return None,
        })
    }
}
