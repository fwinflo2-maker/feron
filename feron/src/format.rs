//! Formats des textes `f"{valeur:format}"`, comme en Python :
//! `[[remplissage]alignement][signe][0][largeur][,][.précision][type]`.

use crate::exact::{Arrondi, Exact};
use crate::valeurs::Valeur;

struct Format {
    remplissage: char,
    alignement: Option<char>,
    /// `0` devant la largeur : le vide se remplit de zéros.
    zeros: bool,
    signe: char,
    largeur: usize,
    separateur: Option<char>,
    precision: Option<usize>,
    genre: Option<char>,
}

fn lire(format: &str) -> Option<Format> {
    let c: Vec<char> = format.chars().collect();
    let mut i = 0;
    let voir = |i: usize| c.get(i).copied();
    let est_alignement = |c: Option<char>| matches!(c, Some('<' | '>' | '^' | '='));
    let mut f = Format {
        remplissage: ' ',
        alignement: None,
        zeros: false,
        signe: '-',
        largeur: 0,
        separateur: None,
        precision: None,
        genre: None,
    };
    if est_alignement(voir(1)) {
        f.remplissage = c[0];
        f.alignement = voir(1);
        i = 2;
    } else if est_alignement(voir(0)) {
        f.alignement = voir(0);
        i = 1;
    }
    if let Some(signe @ ('+' | '-' | ' ')) = voir(i) {
        f.signe = signe;
        i += 1;
    }
    if voir(i) == Some('0') && f.alignement.is_none() {
        f.remplissage = '0';
        f.zeros = true;
        i += 1;
    }
    let nombre = |i: &mut usize| -> Option<usize> {
        let debut = *i;
        while voir(*i).is_some_and(|c| c.is_ascii_digit()) {
            *i += 1;
        }
        let texte: String = c[debut..*i].iter().collect();
        // Une largeur démesurée remplirait la mémoire.
        texte.parse().ok().filter(|n| *n <= 10_000)
    };
    if voir(i).is_some_and(|c| c.is_ascii_digit()) {
        f.largeur = nombre(&mut i)?;
    }
    if let Some(s @ (',' | '_' | ' ')) = voir(i) {
        f.separateur = Some(s);
        i += 1;
    }
    if voir(i) == Some('.') {
        i += 1;
        f.precision = Some(nombre(&mut i)?);
    }
    if let Some(genre) = voir(i) {
        f.genre = Some(genre);
        i += 1;
    }
    (i == c.len()).then_some(f)
}

/// Sépare les milliers de la partie entière.
fn grouper(chiffres: &str, separateur: char) -> String {
    let (entiere, suite) = chiffres.split_at(
        chiffres
            .find(|c: char| !c.is_ascii_hexdigit() || c == 'e')
            .unwrap_or(chiffres.len()),
    );
    let mut sortie = String::new();
    for (i, c) in entiere.chars().enumerate() {
        if i > 0 && (entiere.len() - i) % 3 == 0 {
            sortie.push(separateur);
        }
        sortie.push(c);
    }
    sortie + suite
}

/// `None` si le format n'est pas reconnu ou ne convient pas à la valeur.
pub fn formater(v: &Valeur, texte: &str, format: &str) -> Option<String> {
    let f = lire(format)?;
    let exposant = |d: f64, p: usize| {
        let t = format!("{d:.p$e}");
        let (base, exposant) = t.split_once('e').unwrap_or((&t, "0"));
        let (signe, valeur) = match exposant.strip_prefix('-') {
            Some(valeur) => ('-', valeur),
            None => ('+', exposant),
        };
        format!("{base}e{signe}{valeur:0>2}")
    };
    let decimal = |d: f64| -> Option<String> {
        let d = d.abs();
        let p = f.precision.unwrap_or(6);
        Some(match f.genre {
            Some('f' | 'F') => format!("{d:.p$}"),
            Some('%') => format!("{:.p$}%", d * 100.0),
            Some('e') => exposant(d, p),
            None if f.precision.is_none() => format!("{d:?}"),
            _ => return None,
        })
    };
    let (negatif, corps, nombre) = match v {
        Valeur::Entier(n) => {
            let absolu = n.unsigned_abs();
            let corps = match f.genre {
                None | Some('d') if f.precision.is_none() => absolu.to_string(),
                Some('x') => format!("{absolu:x}"),
                Some('X') => format!("{absolu:X}"),
                Some('b') => format!("{absolu:b}"),
                Some('o') => format!("{absolu:o}"),
                Some(_) => decimal(*n as f64)?,
                None => return None,
            };
            (*n < 0, corps, true)
        }
        Valeur::Grand(n) => {
            let corps = match f.genre {
                None | Some('d') if f.precision.is_none() => n.absolu().to_string(),
                Some('x') => n.chiffres(4),
                Some('X') => n.chiffres(4).to_uppercase(),
                Some('b') => n.chiffres(1),
                Some('o') => n.chiffres(3),
                Some(_) => decimal(n.decimal()?)?,
                None => return None,
            };
            (n.est_negatif(), corps, true)
        }
        Valeur::Exact(x) => {
            let p = u8::try_from(f.precision.unwrap_or(6)).ok()?;
            let arrondi = |x: Exact| x.arrondi(p, Arrondi::Commercial).ok();
            let absolu = x.absolu();
            let corps = match f.genre {
                Some('f' | 'F') => arrondi(absolu)?.to_string(),
                Some('%') => format!("{}%", arrondi(absolu.fois(Exact::from(100)).ok()?)?),
                None if f.precision.is_none() => absolu.to_string(),
                _ => return None,
            };
            (x.est_negatif(), corps, true)
        }
        Valeur::Decimal(d) => (d.is_sign_negative(), decimal(*d)?, true),
        _ if matches!(f.genre, None | Some('s')) && f.separateur.is_none() => {
            let corps = match f.precision {
                Some(p) => texte.chars().take(p).collect(),
                None => texte.to_string(),
            };
            (false, corps, false)
        }
        _ => return None,
    };
    let signe = match (negatif, f.signe) {
        _ if !nombre => "",
        (true, _) => "-",
        (_, '+') => "+",
        (_, ' ') => " ",
        _ => "",
    };
    let alignement = f.alignement.unwrap_or(match (nombre, f.zeros) {
        (true, true) => '=',
        (true, false) => '>',
        (false, _) => '<',
    });
    let corps = match f.separateur {
        Some(s) => {
            let mut chiffres = corps;
            let mut groupe = grouper(&chiffres, s);
            // Les zéros ajoutés devant se groupent comme les autres chiffres.
            while alignement == '='
                && f.remplissage == '0'
                && groupe.len() + signe.len() < f.largeur
            {
                chiffres.insert(0, '0');
                groupe = grouper(&chiffres, s);
            }
            groupe
        }
        None => corps,
    };
    let manque = f
        .largeur
        .saturating_sub(corps.chars().count() + signe.len());
    let remplir = |n: usize| f.remplissage.to_string().repeat(n);
    Some(match alignement {
        '<' => format!("{signe}{corps}{}", remplir(manque)),
        '^' => format!(
            "{}{signe}{corps}{}",
            remplir(manque / 2),
            remplir(manque - manque / 2)
        ),
        '=' if nombre => format!("{signe}{}{corps}", remplir(manque)),
        '=' => return None,
        _ => format!("{}{signe}{corps}", remplir(manque)),
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn formats_courants() {
        let d = Valeur::Decimal(1234.5678);
        let n = Valeur::Entier(-42);
        for (v, format, attendu) in [
            (&d, ".2f", "1234.57"),
            (&d, ",.1f", "1,234.6"),
            (&d, " .0f", " 1235"),
            (&d, "12.2f", "     1234.57"),
            (&d, ".3e", "1.235e+03"),
            (&n, "06", "-00042"),
            (&n, "x", "-2a"),
            (&n, ">6", "   -42"),
            (&n, "*^7", "**-42**"),
            (&Valeur::Entier(1_234_567), ",", "1,234,567"),
            (&Valeur::Decimal(0.256), ".1%", "25.6%"),
            (&Valeur::texte("ab"), "5", "ab   "),
            (&Valeur::texte("abc"), ".2", "ab"),
        ] {
            let texte = v.representation().trim_matches('"').to_string();
            assert_eq!(
                formater(v, &texte, format).as_deref(),
                Some(attendu),
                "{format}"
            );
        }
        assert!(formater(&n, "", "z").is_none());
        assert!(formater(&n, "", "99999999999").is_none());
    }
}
