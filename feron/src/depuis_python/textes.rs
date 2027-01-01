//! Textes et nombres : leurs écritures de Python que Feron n'a pas.

use super::lecture::{est_guillemet, fin_d_insertion, lire, Genre, Jeton};
use super::noms::Vue;
use super::Traducteur;
use std::fmt::Write as _;

/// Un texte de Python, séparé de ses guillemets.
struct Morceau {
    brut: bool,
    format: bool,
    octets: bool,
    guillemets: String,
    contenu: Vec<char>,
}

fn ouvrir(ecrit: &str) -> Morceau {
    let debut = ecrit.find(est_guillemet).unwrap_or(0);
    let (tete, reste) = ecrit.split_at(debut);
    let tete = tete.to_lowercase();
    let premier = reste.chars().next().unwrap_or('"');
    let triple: String = std::iter::repeat_n(premier, 3).collect();
    let guillemets = if reste.starts_with(&triple) {
        triple
    } else {
        premier.to_string()
    };
    let n = guillemets.len();
    Morceau {
        brut: tete.contains('r'),
        format: tete.contains('f'),
        octets: tete.contains('b'),
        contenu: reste[n..reste.len() - n].chars().collect(),
        guillemets,
    }
}

const SANS_GUILLEMETS: &str =
    "!r ou %r : Feron montre la valeur comme texte() le ferait, sans guillemets";

/// Une insertion `{valeur=!r:format}` d'un texte formaté.
struct Insertion {
    valeur: String,
    egal: bool,
    conversion: Option<char>,
    format: String,
}

fn decouper(dedans: &[char]) -> Insertion {
    let mut ouverts = 0_usize;
    let mut k = 0;
    let mut fin = dedans.len();
    let (mut conversion, mut format) = (None, String::new());
    while k < dedans.len() {
        let c = dedans[k];
        if est_guillemet(c) {
            k = super::lecture::fin_de_texte(dedans, k, false).unwrap_or(dedans.len());
            continue;
        }
        match c {
            '(' | '[' | '{' => ouverts += 1,
            ')' | ']' | '}' => ouverts = ouverts.saturating_sub(1),
            '!' if ouverts == 0 && dedans.get(k + 1) != Some(&'=') => {
                fin = fin.min(k);
                conversion = dedans.get(k + 1).copied();
                k += 1;
            }
            ':' if ouverts == 0 => {
                fin = fin.min(k);
                format = dedans[k + 1..].iter().collect();
                break;
            }
            _ => {}
        }
        k += 1;
    }
    let mut valeur: String = dedans[..fin].iter().collect();
    let avant_egal = valeur.trim_end().strip_suffix('=').map(str::to_string);
    let egal = match avant_egal {
        Some(v) if !v.ends_with(['=', '!', '<', '>']) => {
            valeur = v;
            true
        }
        _ => false,
    };
    Insertion {
        valeur,
        egal,
        conversion,
        format,
    }
}

impl Traducteur<'_> {
    /// Traduit les textes qui se suivent depuis `k` : Python les colle, Feron
    /// demande un « + ». Rend la place qui suit.
    pub(super) fn textes(
        &mut self,
        v: &Vue,
        a: usize,
        b: usize,
        k: usize,
        s: &mut String,
    ) -> usize {
        let mut fin = k + 1;
        while fin < b && v.genre(fin) == Some(Genre::Texte) {
            fin += 1;
        }
        if fin == k + 1 {
            s.push_str(&self.un_texte(&v.jetons[k]));
            return fin;
        }
        let seul = (k == a
            || ["(", "[", "{", ",", "=", ":"]
                .iter()
                .any(|t| v.est(k - 1, t)))
            && (fin == b || [")", "]", "}", ",", ":"].iter().any(|t| v.est(fin, t)));
        // À la fin d'une instruction, rien ne dit que la ligne continue.
        let seul = seul && !(k..fin).any(|i| i > k && v.jetons[i].avant.contains('\n') && fin == b);
        if !seul {
            s.push('(');
        }
        for (rang, jeton) in v.jetons[k..fin].iter().enumerate() {
            if rang > 0 {
                s.push_str(" +");
                let avant = &jeton.avant;
                if !avant.starts_with([' ', '\n']) {
                    s.push(' ');
                }
                s.push_str(avant);
            }
            s.push_str(&self.un_texte(jeton));
        }
        if !seul {
            s.push(')');
        }
        fin
    }

    fn un_texte(&mut self, jeton: &Jeton) -> String {
        let m = ouvrir(&jeton.texte);
        if m.octets {
            return self
                .bloquer("Feron n'a pas de suite d'octets b\"…\" : prenez un texte ou une liste");
        }
        let premier = m.guillemets.chars().next().unwrap_or('"');
        let mut guillemets = m.guillemets.clone();
        // Dans une insertion, le guillemet du texte qui l'entoure est pris.
        if self.interdits.contains(&premier) {
            let autre = if premier == '"' { '\'' } else { '"' };
            if self.interdits.contains(&autre) || m.contenu.contains(&autre) {
                return self.bloquer(
                    "trop de guillemets imbriqués dans ce texte : sortez la valeur dans une variable",
                );
            }
            guillemets = std::iter::repeat_n(autre, guillemets.len()).collect();
        }
        let mut s = String::new();
        if m.brut {
            s.push('r');
        }
        if m.format {
            s.push('f');
        }
        s.push_str(&guillemets);
        let mut k = 0;
        while k < m.contenu.len() {
            let c = m.contenu[k];
            let suivant = m.contenu.get(k + 1).copied();
            match c {
                '\\' if m.brut => {
                    s.push(c);
                    s.extend(suivant);
                    k += 2;
                }
                '\\' => k = self.echappement(&m.contenu, k, guillemets.len() == 3, &mut s),
                '{' | '}' if m.format && suivant == Some(c) => {
                    s.extend([c, c]);
                    k += 2;
                }
                '{' if m.format => {
                    let Some(fin) = fin_d_insertion(&m.contenu, k + 1) else {
                        return self.bloquer("une insertion de ce texte n'est pas refermée");
                    };
                    let insertion = decouper(&m.contenu[k + 1..fin - 1]);
                    self.interdits
                        .push(guillemets.chars().next().unwrap_or('"'));
                    let ecrite = self.insertion(&insertion, jeton.ligne);
                    self.interdits.pop();
                    s.push_str(&ecrite);
                    k = fin;
                }
                _ => {
                    s.push(c);
                    k += 1;
                }
            }
        }
        s.push_str(&guillemets);
        s
    }

    /// Une barre et ce qu'elle annonce. Rend la place qui suit.
    fn echappement(&mut self, car: &[char], k: usize, triple: bool, s: &mut String) -> usize {
        let chiffres = |debut: usize, max: usize, base: u32| -> (usize, Option<char>) {
            let n = car[debut.min(car.len())..]
                .iter()
                .take(max)
                .take_while(|c| c.is_digit(base))
                .count();
            let code: String = car[debut..debut + n].iter().collect();
            let lu = u32::from_str_radix(&code, base)
                .ok()
                .and_then(char::from_u32);
            (debut + n, lu)
        };
        let (fin, lu) = match car.get(k + 1) {
            Some(c @ ('n' | 't' | 'r' | '\\' | '"' | '\'')) => {
                s.extend(['\\', *c]);
                return k + 2;
            }
            Some('\n') => {
                if triple {
                    s.push_str("\\\n");
                }
                return k + 2;
            }
            Some('x') => chiffres(k + 2, 2, 16),
            Some('u') => chiffres(k + 2, 4, 16),
            Some('U') => chiffres(k + 2, 8, 16),
            Some('0'..='7') => chiffres(k + 1, 3, 8),
            Some('a') => (k + 2, Some('\u{7}')),
            Some('b') => (k + 2, Some('\u{8}')),
            Some('f') => (k + 2, Some('\u{c}')),
            Some('v') => (k + 2, Some('\u{b}')),
            Some('N') => {
                let _ = self.bloquer("\\N{…} n'existe pas en Feron : écrivez le signe lui-même");
                return car.len();
            }
            // Python garde la barre devant une lettre qui n'annonce rien.
            _ => {
                s.push_str("\\\\");
                return k + 1;
            }
        };
        match lu {
            Some(c) => {
                let _ = write!(s, "\\u{{{:x}}}", u32::from(c));
            }
            None => {
                let _ = self.bloquer("ce signe codé n'existe pas seul : écrivez-le directement");
            }
        }
        fin
    }

    fn insertion(&mut self, insertion: &Insertion, ligne: usize) -> String {
        let valeur = self.fragment(&insertion.valeur, ligne);
        let mut s = String::new();
        if insertion.egal {
            let _ = write!(s, "{}=", insertion.valeur);
        }
        // Un dictionnaire collé à l'accolade se lirait comme une accolade doublée.
        let ecart = if valeur.starts_with('{') { " " } else { "" };
        s.push('{');
        s.push_str(ecart);
        s.push_str(&valeur);
        s.push_str(ecart);
        if matches!(insertion.conversion, Some('r' | 'a')) {
            self.noter(SANS_GUILLEMETS);
        }
        if insertion.format.contains('{') {
            return self.bloquer(
                "un format qui contient lui-même une valeur : calculez d'abord la largeur voulue",
            );
        }
        if !insertion.format.is_empty() {
            let _ = write!(s, ":{}", insertion.format);
        }
        s.push('}');
        s
    }

    /// Traduit une expression écrite à part, comme dans un texte formaté.
    pub(super) fn fragment(&mut self, source: &str, ligne: usize) -> String {
        match lire(&format!("({})", source.trim()), ligne) {
            Ok(p) if p.jetons.len() > 2 && p.lignes.len() == 1 => {
                let v = Vue {
                    jetons: &p.jetons,
                    paires: &p.paires,
                    portee: Some(self.portee),
                };
                self.expr(&v, 1, p.jetons.len() - 1)
            }
            _ => self.bloquer("cette insertion ne se lit pas"),
        }
    }

    /// Un texte que la traduction ajoute, avec un guillemet libre.
    pub(super) fn cite(&self, texte: &str) -> String {
        let g = if self.interdits.contains(&'"') {
            '\''
        } else {
            '"'
        };
        format!("{g}{texte}{g}")
    }

    /// `"{} a {}".format(x, y)` devient `f"{x} a {y}"`. `None` si le modèle
    /// n'est pas un texte écrit sur place ou s'il est trop savant.
    pub(super) fn par_modele(&mut self, v: &Vue, k: usize, o: usize) -> Option<String> {
        let m = ouvrir(&v.jetons[k].texte);
        if m.format || m.octets || m.brut || !self.interdits.is_empty() {
            return None;
        }
        let mut places = Vec::new();
        let mut nommees = Vec::new();
        for (a, b) in v.morceaux(o + 1, v.paires[o], ",") {
            if v.est(a, "*") || v.est(a, "**") {
                return None;
            }
            if v.est_nom(a) && v.suit(a, b, "=") {
                nommees.push((v.texte(a).to_string(), (a + 2, b)));
            } else {
                places.push((a, b));
            }
        }
        let mut suivante = 0;
        self.modele(&m, v, |cle| {
            if cle.is_empty() {
                suivante += 1;
                return places.get(suivante - 1).copied();
            }
            match cle.parse::<usize>() {
                Ok(rang) => places.get(rang).copied(),
                Err(_) => nommees.iter().find(|(n, _)| n == cle).map(|(_, p)| *p),
            }
        })
    }

    fn modele(
        &mut self,
        m: &Morceau,
        v: &Vue,
        mut chercher: impl FnMut(&str) -> Option<(usize, usize)>,
    ) -> Option<String> {
        let mut s = format!("f{}", m.guillemets);
        let guillemet = m.guillemets.chars().next()?;
        let mut k = 0;
        while k < m.contenu.len() {
            let c = m.contenu[k];
            let suivant = m.contenu.get(k + 1);
            if c == '\\' {
                k = self.echappement(&m.contenu, k, m.guillemets.len() == 3, &mut s);
            } else if (c == '{' || c == '}') && suivant == Some(&c) {
                s.extend([c, c]);
                k += 2;
            } else if c == '{' {
                let fin = k + m.contenu[k..].iter().position(|c| *c == '}')?;
                let dedans: String = m.contenu[k + 1..fin].iter().collect();
                let (cle, format) = dedans.split_once(':').unwrap_or((&dedans, ""));
                if format.contains('{') {
                    return None;
                }
                // `{nom!s}` est la forme ordinaire.
                let (a, b) = chercher(cle.strip_suffix("!s").unwrap_or(cle))?;
                s.push_str(&self.inserer(v, a, b, guillemet, format));
                k = fin + 1;
            } else {
                s.push(c);
                k += 1;
            }
        }
        s.push_str(&m.guillemets);
        Some(s)
    }

    fn inserer(&mut self, v: &Vue, a: usize, b: usize, guillemet: char, format: &str) -> String {
        self.interdits.push(guillemet);
        let mut valeur = self.expr(v, a, b);
        self.interdits.pop();
        if valeur.contains('\n') {
            if valeur.contains(['#', '\'', '"']) {
                return self
                    .bloquer("une valeur sur plusieurs lignes dans un texte : calculez-la avant");
            }
            let lignes: Vec<&str> = valeur.lines().map(str::trim).collect();
            valeur = lignes.join(" ");
        }
        let ecart = if valeur.starts_with('{') { " " } else { "" };
        let points = if format.is_empty() { "" } else { ":" };
        format!("{{{ecart}{valeur}{ecart}{points}{format}}}")
    }

    /// `"%s : %.2f" % (x, y)` devient `f"{x} : {y:.2f}"`.
    pub(super) fn par_pourcent(
        &mut self,
        v: &Vue,
        k: usize,
        valeurs: (usize, usize),
    ) -> Option<String> {
        let m = ouvrir(&v.jetons[k].texte);
        if m.format || m.octets || m.brut || !self.interdits.is_empty() {
            return None;
        }
        let (a, b) = valeurs;
        let groupe = v.est(a, "(") && v.paires[a] + 1 == b;
        let places = match groupe {
            true => v.morceaux(a + 1, b - 1, ","),
            false => vec![(a, b)],
        };
        let guillemet = m.guillemets.chars().next()?;
        let mut s = format!("f{}", m.guillemets);
        let mut suivantes = places.iter();
        let mut k = 0;
        while k < m.contenu.len() {
            let c = m.contenu[k];
            match c {
                '\\' => {
                    k = self.echappement(&m.contenu, k, m.guillemets.len() == 3, &mut s);
                    continue;
                }
                '{' | '}' => s.extend([c, c]),
                '%' if m.contenu.get(k + 1) == Some(&'%') => {
                    s.push('%');
                    k += 1;
                }
                '%' => {
                    let fin = k
                        + 1
                        + m.contenu[k + 1..]
                            .iter()
                            .position(char::is_ascii_alphabetic)?;
                    let taille: String = m.contenu[k + 1..fin].iter().collect();
                    // « %5s » aligne à droite, « {x:5} » un texte à gauche.
                    let (bord, taille) = match taille.strip_prefix('-') {
                        Some(reste) => ("<", reste),
                        None => ("", taille.as_str()),
                    };
                    let chiffres = taille.strip_prefix('+').unwrap_or(taille);
                    if !chiffres.chars().all(|c| c.is_ascii_digit() || c == '.') {
                        return None;
                    }
                    let signe = m.contenu[fin];
                    if signe == 'r' {
                        self.noter(SANS_GUILLEMETS);
                    }
                    let format = match signe {
                        's' | 'r' if taille.is_empty() => String::new(),
                        's' | 'r' if taille.contains(['.', '+']) => return None,
                        's' | 'r' if bord.is_empty() => format!(">{taille}"),
                        's' | 'r' => format!("<{taille}"),
                        'd' | 'i' => format!("{bord}{taille}d"),
                        'f' | 'x' | 'X' | 'o' | 'e' => format!("{bord}{taille}{signe}"),
                        _ => return None,
                    };
                    let (a, b) = *suivantes.next()?;
                    s.push_str(&self.inserer(v, a, b, guillemet, &format));
                    k = fin;
                }
                _ => s.push(c),
            }
            k += 1;
        }
        s.push_str(&m.guillemets);
        suivantes.next().is_none().then_some(s)
    }

    pub(super) fn nombre(&mut self, ecrit: &str) -> String {
        let bas = ecrit.to_lowercase();
        let base = match bas.get(..2) {
            Some("0x") => 16,
            Some("0o") => 8,
            Some("0b") => 2,
            _ => 10,
        };
        if base != 10 {
            return match u128::from_str_radix(&bas[2..].replace('_', ""), base) {
                Ok(n) => n.to_string(),
                Err(_) => self.bloquer("ce nombre est trop grand : écrivez-le en base dix"),
            };
        }
        if bas.ends_with('j') {
            return self.bloquer("Feron n'a pas de nombres complexes");
        }
        let (tete, exposant) = match bas.find('e') {
            Some(p) => bas.split_at(p),
            None => (bas.as_str(), ""),
        };
        let mut s = String::new();
        if tete.starts_with('.') {
            s.push('0');
        }
        s.push_str(tete);
        if tete.ends_with('.') {
            s.push('0');
        }
        s.push_str(exposant);
        s
    }
}
