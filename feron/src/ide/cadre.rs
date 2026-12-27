//! La fenêtre qu'ouvre un programme : son titre et son logo, lus dans l'appel
//! à `lancer` et récrits à leur place.

use super::dessin::{en_clair, en_litteral};
use std::path::{Path, PathBuf};

/// Rang de chaque option de `lancer`, quand elle est donnée sans son nom.
const RANGS: [(&str, usize); 4] = [("titre", 1), ("largeur", 2), ("hauteur", 3), ("logo", 8)];

/// Taille d'une fenêtre qui ne dit pas la sienne.
const TAILLE: (f32, f32) = (960.0, 640.0);

#[derive(Clone, Debug, PartialEq)]
struct Argument {
    nom: Option<String>,
    /// Place de l'argument entier, puis de sa valeur, en octets.
    tout: (usize, usize),
    valeur: (usize, usize),
}

#[derive(Clone, Debug, PartialEq)]
pub struct Cadre {
    arguments: Vec<Argument>,
    /// Texte de chaque option ; rien si elle est absente ou calculée.
    pub titre: Option<String>,
    pub logo: Option<String>,
    /// Largeur et hauteur de la page ; celles de `lancer` si elles manquent.
    pub taille: (f32, f32),
    /// Le programme calcule son titre : il ne se règle pas ici.
    pub titre_calcule: bool,
}

/// Le code sans ses textes ni ses commentaires : chaque signe et sa place.
fn signes(source: &str) -> Vec<(usize, char, bool)> {
    let mut tous = Vec::new();
    let mut lettres = source.char_indices().peekable();
    while let Some((i, c)) = lettres.next() {
        match c {
            '#' => while lettres.next_if(|(_, c)| *c != '\n').is_some() {},
            '"' | '\'' => {
                let triple = [c; 3].iter().collect::<String>();
                let borne = match source[i..].starts_with(&triple) {
                    true => triple,
                    false => c.to_string(),
                };
                let debut = i + borne.len();
                let mut fin = debut;
                while fin < source.len() && !source[fin..].starts_with(&borne) {
                    let mut suite = source[fin..].chars();
                    let c = suite.next().unwrap_or(' ');
                    fin += c.len_utf8();
                    if c == '\\' {
                        fin += suite.next().map_or(0, char::len_utf8);
                    }
                }
                let fin = (fin + borne.len()).min(source.len());
                // Un texte compte comme un seul signe, du début à la fin.
                tous.push((i, '"', true));
                if fin > i + 1 {
                    tous.push((fin - 1, '"', true));
                }
                while lettres.next_if(|(k, _)| *k < fin).is_some() {}
            }
            c => tous.push((i, c, false)),
        }
    }
    tous
}

fn lettre(c: char) -> bool {
    c.is_alphanumeric() || c == '_'
}

impl Cadre {
    /// Le dernier appel à `lancer` du programme.
    pub fn lire(source: &str) -> Option<Self> {
        let signes = signes(source);
        let ouvre = |k: usize| {
            let (i, c, texte) = signes[k];
            let avant = &source[..i];
            !texte
                && c == '('
                && avant.strip_suffix("lancer").is_some_and(|a| {
                    !a.ends_with(lettre)
                        && !a.ends_with("fonction ")
                        && (!a.ends_with('.') || a.ends_with("écran."))
                })
        };
        let depart = (0..signes.len()).rev().find(|k| ouvre(*k))? + 1;
        let mut arguments = Vec::new();
        let (mut profondeur, mut debut, mut fin, mut egal) = (0, None, 0, None);
        let mut ferme = false;
        for (k, &(i, c, texte)) in signes.iter().enumerate().skip(depart) {
            let code = !texte;
            let borne = code && profondeur == 0 && matches!(c, ',' | ')');
            if borne {
                if let Some(d) = debut.take() {
                    arguments.push(argument(source, (d, fin), egal.take()));
                }
                if c == ')' {
                    ferme = true;
                    break;
                }
                continue;
            }
            if c.is_whitespace() {
                continue;
            }
            debut = debut.or(Some(i));
            fin = i + if texte { 1 } else { c.len_utf8() };
            match c {
                '(' | '[' | '{' if code => profondeur += 1,
                ')' | ']' | '}' if code => profondeur -= 1,
                '=' if code && profondeur == 0 && egal.is_none() => {
                    let voisin = |k: Option<usize>| k.and_then(|k| signes.get(k)).map(|s| s.1);
                    let compare = voisin(Some(k + 1)) == Some('=')
                        || matches!(voisin(k.checked_sub(1)), Some('=' | '<' | '>' | '!'));
                    egal = (!compare).then_some(i);
                }
                _ => {}
            }
        }
        if !ferme {
            return None;
        }
        let mut cadre = Self {
            arguments,
            titre: None,
            logo: None,
            titre_calcule: false,
            taille: TAILLE,
        };
        let ecrite = |option: &str| {
            let a = &cadre.arguments[cadre.rang(option)?];
            Some(source[a.valeur.0..a.valeur.1].to_string())
        };
        let (titre, logo) = (ecrite("titre"), ecrite("logo"));
        let nombre = |option: &str, sans: f32| {
            let lu = ecrite(option).and_then(|v| v.parse::<f32>().ok());
            lu.filter(|v| taille_permise(*v)).unwrap_or(sans)
        };
        let taille = (nombre("largeur", TAILLE.0), nombre("hauteur", TAILLE.1));
        cadre.taille = taille;
        cadre.titre = titre.as_deref().and_then(en_clair);
        cadre.titre_calcule = titre.is_some() && cadre.titre.is_none();
        cadre.logo = logo.as_deref().and_then(en_clair);
        Some(cadre)
    }

    fn rang(&self, option: &str) -> Option<usize> {
        let nomme = |a: &Argument| a.nom.as_deref() == Some(option);
        if let Some(k) = self.arguments.iter().position(nomme) {
            return Some(k);
        }
        let (_, k) = RANGS.iter().find(|(nom, _)| *nom == option)?;
        let sans_nom = self.arguments.get(..=*k)?.iter().all(|a| a.nom.is_none());
        sans_nom.then_some(*k)
    }

    /// Le programme avec cette option ; sans texte, elle est retirée.
    pub fn regler(&self, source: &str, option: &str, texte: Option<&str>) -> String {
        self.ecrire(source, option, texte.map(en_litteral))
    }

    /// Le programme avec cette valeur, écrite telle quelle.
    pub fn ecrire(&self, source: &str, option: &str, valeur: Option<String>) -> String {
        let (debut, fin, neuf) = match (self.rang(option), valeur) {
            (Some(k), Some(t)) => {
                let (a, b) = self.arguments[k].valeur;
                (a, b, t)
            }
            // Avec la virgule qui la précède.
            (Some(k), None) if k > 0 && self.arguments[k].nom.is_some() => (
                self.arguments[k - 1].tout.1,
                self.arguments[k].tout.1,
                String::new(),
            ),
            (Some(k), None) => {
                let (a, b) = self.arguments[k].valeur;
                (a, b, "rien".into())
            }
            (None, Some(t)) => {
                let Some(dernier) = self.arguments.last() else {
                    return source.into();
                };
                let place = dernier.tout.1;
                (place, place, format!(", {option}={t}"))
            }
            (None, None) => return source.into(),
        };
        format!("{}{neuf}{}", &source[..debut], &source[fin..])
    }
}

/// Une fenêtre plus petite ou plus grande ne se dessinerait pas.
pub fn taille_permise(v: f32) -> bool {
    (200.0..=4000.0).contains(&v)
}

fn argument(source: &str, tout: (usize, usize), egal: Option<usize>) -> Argument {
    if let Some(e) = egal {
        let nom = source[tout.0..e].trim();
        if !nom.is_empty() && nom.chars().all(lettre) {
            let valeur = &source[e + 1..tout.1];
            let debut = tout.1 - valeur.trim_start().len();
            return Argument {
                nom: Some(nom.into()),
                tout,
                valeur: (debut, tout.1),
            };
        }
    }
    Argument {
        nom: None,
        tout,
        valeur: tout,
    }
}

/// Le chemin d'une image, vu du dossier du programme. Une image rangée ailleurs
/// y est copiée : le programme se déplace alors avec son logo.
pub fn a_cote(dossier: &Path, image: &Path, octets: &[u8]) -> Result<String, String> {
    let ecrit = |p: &Path| {
        let bouts = p.components().map(|c| c.as_os_str().to_string_lossy());
        bouts.collect::<Vec<_>>().join("/")
    };
    if let Ok(dedans) = image.strip_prefix(dossier) {
        return Ok(ecrit(dedans));
    }
    let base = image.file_stem().unwrap_or_default().to_string_lossy();
    for n in 1..1000 {
        let nom = match n {
            1 => format!("{base}.png"),
            n => format!("{base} {n}.png"),
        };
        let vers: PathBuf = dossier.join(&nom);
        match std::fs::read(&vers) {
            // La même image est déjà là.
            Ok(o) if o == octets => return Ok(nom),
            Ok(_) => continue,
            Err(_) if vers.exists() => continue,
            Err(_) => {}
        }
        return std::fs::write(&vers, octets)
            .map(|()| nom)
            .map_err(|e| format!("Impossible de copier l'image à côté du programme ({e})"));
    }
    Err("Trop d'images portent déjà ce nom à côté du programme".into())
}

#[cfg(test)]
mod essais {
    use super::*;

    #[test]
    fn le_titre_et_le_logo_se_lisent_et_se_reglent() {
        let source = "# lancer(\"non\")\nsi vrai:\n    lancer(fonction(): vue({}, {\"a\": 1}), titre=\"L'été, (déjà)\")\n";
        let c = Cadre::lire(source).unwrap();
        assert_eq!(c.titre.as_deref(), Some("L'été, (déjà)"));
        assert_eq!(c.logo, None);
        let avec = c.regler(source, "logo", Some("images/logo.png"));
        assert!(
            avec.ends_with("(déjà)\", logo=\"images/logo.png\")\n"),
            "{avec}"
        );
        let c = Cadre::lire(&avec).unwrap();
        assert_eq!(c.logo.as_deref(), Some("images/logo.png"));
        assert!(c
            .regler(&avec, "logo", Some("b.png"))
            .contains("logo=\"b.png\")"));
        assert_eq!(c.regler(&avec, "logo", None), source);
        assert!(c
            .regler(&avec, "titre", Some("Caisse"))
            .contains("titre=\"Caisse\", logo="));
    }

    #[test]
    fn les_autres_ecritures_de_lancer_sont_comprises() {
        // Le titre sans son nom, une virgule de fin et un commentaire.
        let source = "lancer(\n    vue,\n    \"Caisse\",  # le nom\n    largeur=a == b,\n)\n";
        let c = Cadre::lire(source).unwrap();
        assert_eq!(c.titre.as_deref(), Some("Caisse"));
        // Une largeur calculée laisse celle d'une fenêtre ordinaire.
        assert_eq!(c.taille, (960.0, 640.0));
        let autre = c.ecrire(source, "hauteur", Some("720".into()));
        assert_eq!(Cadre::lire(&autre).unwrap().taille, (960.0, 720.0));
        let avec = c.regler(source, "logo", Some("l.png"));
        assert!(
            avec.contains("largeur=a == b, logo=\"l.png\",\n)"),
            "{avec}"
        );
        assert_eq!(Cadre::lire(&avec).unwrap().logo.as_deref(), Some("l.png"));
        // Un titre calculé reste au programme.
        let c = Cadre::lire("écran.lancer(vue, titre=nom())").unwrap();
        assert!(c.titre_calcule && c.titre.is_none());
        for sans in [
            "fonction lancer(vue):\n    passer\n",
            "jeu.lancer(1)",
            "relancer(1)",
            "lancer(vue",
        ] {
            assert_eq!(Cadre::lire(sans), None, "{sans}");
        }
    }
}
