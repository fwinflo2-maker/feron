//! La forme intermédiaire ne doit rien changer à un programme. Chaque essai
//! exécute deux fois le même : normalement, puis avec le suivi de `pourquoi`,
//! qui passe tout par l'arbre. Les affichages, les erreurs, leur endroit et le
//! nombre de tours comptés doivent être les mêmes.
//!
//! Le tirage part d'une graine fixe, affichée en cas d'échec :
//! `FERON_GRAINE=12 FERON_ESSAIS=100000 cargo test --test machine`.

use feron::monde::Memoire;
use feron::{Contexte, Session};
use std::fmt::Write;
use std::path::Path;
use std::time::{Duration, Instant};

fn issue(source: &str, arbre: bool, tours_max: u64) -> String {
    let memoire = Memoire::default();
    let contexte = Contexte {
        isole: true,
        tours_max,
        graine: Some(1),
        ..Contexte::nouveau(memoire.clone())
    };
    let mut session = Session::nouvelle(contexte);
    if arbre {
        session.observer();
    }
    let fin = match session.executer(source) {
        Ok(None) => String::new(),
        Ok(Some(v)) => format!("= {}", v.representation()),
        Err(e) => e.afficher(source, "essai"),
    };
    format!("{}{fin}", String::from_utf8_lossy(&memoire.octets()))
}

/// Exécute les deux et rend leur différence, s'il y en a une.
fn difference(source: &str, tours_max: u64) -> Option<String> {
    let (machine, arbre) = (
        issue(source, false, tours_max),
        issue(source, true, tours_max),
    );
    (machine != arbre).then(|| {
        format!("{source}\n--- machine, {tours_max} tours\n{machine}\n--- arbre\n{arbre}\n--- fin")
    })
}

fn au_large(travail: impl FnOnce() + Send + 'static) {
    let fil = std::thread::Builder::new().stack_size(feron::PILE);
    let fait = fil.spawn(travail).unwrap().join();
    assert!(fait.is_ok(), "voir ci-dessus");
}

#[test]
fn les_programmes_connus() {
    au_large(|| {
        let racine = Path::new(env!("CARGO_MANIFEST_DIR"));
        let mut programmes = Vec::new();
        for entree in std::fs::read_dir(racine.join("exemples")).unwrap() {
            let chemin = entree.unwrap().path();
            if chemin.extension().is_some_and(|e| e == "fe") {
                programmes.push(std::fs::read_to_string(chemin).unwrap());
            }
        }
        let regles = include_str!("conformite.txt").replace("\r\n", "\n");
        for bloc in regles.split("\n§ ").skip(1) {
            let programme = bloc.split_once('\n').unwrap().1;
            let fin = ["\n-- ", "\n!! ", "\n>> "]
                .iter()
                .filter_map(|s| programme.find(s))
                .min();
            programmes.push(format!("{}\n", &programme[..fin.unwrap_or(0)]));
        }
        assert!(programmes.len() > 150);
        for programme in &programmes {
            // Un programme qui demande « pourquoi » passe déjà par l'arbre.
            if programme.contains("pourquoi") {
                continue;
            }
            for tours in [u64::MAX, 40, 7] {
                if let Some(texte) = difference(programme, tours) {
                    panic!("{texte}");
                }
            }
        }
    });
}

/// Ce que l'entrée dans une fonction et le retour ont de particulier.
const APPELS: [&str; 5] = [
    // Sans fin : la même limite, le même message, la même trace.
    "fonction f(n):\n    retourner f(n + 1) + 1\nf(0)\n",
    // Une variable sans valeur ne montre pas celle d'un appel précédent.
    "fonction pose(a):\n    b = a\n    c = b\n    retourner c\n\
     fonction lit(a):\n    si a:\n        b = 1\n    retourner b\n\
     afficher(pose(7), lit(vrai), pose(8))\nafficher(lit(faux))\n",
    // Une erreur traverse des fonctions, une méthode et une boucle, puis le
    // programme continue avec les bonnes variables.
    "classe C:\n    fonction __créer__(soi, n):\n        soi.n = n\n    fonction agir(soi, x):\n\
     \x20       pour i dans [3, 2, 1, 0]:\n            soi.n = casser(x, i)\n        retourner soi.n\n\
     fonction casser(x, i):\n    retourner x // i\n\
     fonction garder(c, x):\n    y = x * 2\n    essayer:\n        c.agir(x)\n    sauf comme e:\n\
     \x20       afficher(type(e), e)\n    retourner (x, y, c.n)\n\
     c = C(5)\nafficher([garder(c, k) pour k dans [10, 20]])\nc.agir(30)\n",
    // Des objets créés puis oubliés à chaque appel.
    "classe Fin:\n    fonction __créer__(soi, nom):\n        soi.nom = nom\n\
     fonction creer(n):\n    objet = Fin(n)\n    liste = [objet, objet]\n    retourner longueur(liste)\n\
     afficher([creer(i) pour i dans intervalle(3)])\n",
    // La boucle qu'on quitte par `retourner` ne gêne pas celle de l'appelant.
    "fonction premier(l, n):\n    pour x dans l:\n        pour y dans l:\n            si x * y > n:\n\
     \x20               retourner (x, y)\n\
     pour n dans intervalle(6):\n    pour m dans [1, 2]:\n        afficher(n, m, premier([1, 2, 3], n))\n",
];

#[test]
fn les_appels() {
    au_large(|| {
        for programme in APPELS {
            for tours in [u64::MAX, 60, 9] {
                if let Some(texte) = difference(programme, tours) {
                    panic!("{texte}");
                }
            }
        }
    });
}

struct Hasard(u64);

impl Hasard {
    fn sous(&mut self, n: usize) -> usize {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 7;
        self.0 ^= self.0 << 17;
        (self.0 % n.max(1) as u64) as usize
    }

    fn choisir<'a>(&mut self, choix: &[&'a str]) -> &'a str {
        choix[self.sous(choix.len())]
    }
}

const NOMS: [&str; 7] = ["a", "b", "c", "l", "t", "g", "vide"];

/// Écrit des programmes qui s'analysent toujours, et qui échouent parfois.
struct Auteur {
    h: Hasard,
    page: String,
    boucles: usize,
    dans_fonction: bool,
    sage: bool,
}

impl Auteur {
    fn expression(&mut self, fond: usize) -> String {
        // La plupart des programmes calculent surtout sur des entiers : une
        // erreur trop tôt n'éprouverait rien.
        if self.sage && self.h.sous(25) > 0 {
            return self.entier(fond);
        }
        if fond == 0 {
            return match self.h.sous(8) {
                0..=3 => self.h.choisir(&NOMS).to_string(),
                4 | 5 => self.h.sous(6).to_string(),
                6 => self
                    .h
                    .choisir(&[
                        "9223372036854775807",
                        "2.5",
                        "0.0",
                        "1e308",
                        "9007199254740993",
                    ])
                    .to_string(),
                _ => self
                    .h
                    .choisir(&[
                        "vrai",
                        "faux",
                        "rien",
                        "\"été\"",
                        "\"\"",
                        "[]",
                        "p",
                        "double",
                    ])
                    .to_string(),
            };
        }
        let autre = |auteur: &mut Self| {
            let moins = auteur.h.sous(fond);
            auteur.expression(moins)
        };
        let (x, y, z) = (autre(self), autre(self), autre(self));
        match self.h.sous(22) {
            0..=5 => {
                let op = self
                    .h
                    .choisir(&["+", "-", "*", "%", "//", "/", "+", "-", "&", "<<"]);
                format!("({x} {op} {y})")
            }
            6..=8 => {
                let op = self.h.choisir(&["<", "<=", ">", ">=", "==", "!=", "dans"]);
                format!("({x} {op} {y})")
            }
            9 => format!("({x} < {y} <= {z})"),
            10 | 11 => format!("({x} {} {y})", self.h.choisir(&["et", "ou"])),
            12 => format!("({} {x})", self.h.choisir(&["non", "-"])),
            13 => format!("({x} si {y} sinon {z})"),
            14 => format!("l[{x}]"),
            15 => format!(
                "{}({x})",
                self.h
                    .choisir(&["double", "somme", "noter", "longueur", "compter", "fabrique"])
            ),
            16 => format!("melange({x}, {y})"),
            17 => format!(
                "p.{}({x})",
                self.h.choisir(&["avancer", "suivre", "absente"])
            ),
            18 => format!("p.{}", self.h.choisir(&["pas", "double", "manque"])),
            19 => format!("[k + {x} pour k dans {y} si k != {z}]"),
            20 => format!("[{x}, {y}]"),
            _ => format!("(fonction(n): n + {x})({y})"),
        }
    }

    fn entier(&mut self, fond: usize) -> String {
        if fond == 0 {
            return match self.h.sous(3) {
                0 => self.h.sous(6).to_string(),
                _ => self.h.choisir(&["a", "b", "c", "g"]).to_string(),
            };
        }
        let (x, y) = (self.expression(fond - 1), self.expression(fond - 1));
        match self.h.sous(12) {
            0..=4 => format!("({x} {} {y})", self.h.choisir(&["+", "-", "+", "*"])),
            5 => format!("({x} {} 7)", self.h.choisir(&["%", "//"])),
            6 => format!("({x} si {y} < 3 sinon {y})"),
            7 => format!("l[{x} % 4]"),
            8 => format!(
                "{}({x})",
                self.h.choisir(&["double", "somme", "noter", "compter"])
            ),
            9 => format!("melange({x}, {y})"),
            10 => format!("p.{}({x})", self.h.choisir(&["avancer", "suivre"])),
            _ => format!("longueur([k + {x} pour k dans l si k != {y}])"),
        }
    }

    fn condition(&mut self) -> String {
        let (x, y) = (self.expression(1), self.expression(1));
        match self.h.sous(5) {
            0 => x,
            1 => format!("non {x} < {y}"),
            2 => format!("{x} < {y} et a != b ou non c == {y}"),
            3 => format!("a < 4 et ({x} == {y} ou b > 1)"),
            _ => format!("{x} <= {y}"),
        }
    }

    fn ligne(&mut self, marge: usize, texte: &str) {
        let _ = writeln!(self.page, "{:marge$}{texte}", "");
    }

    fn bloc(&mut self, marge: usize, fond: usize) {
        for _ in 0..=self.h.sous(3) {
            self.instruction(marge, fond);
        }
    }

    fn instruction(&mut self, marge: usize, fond: usize) {
        let folie = if self.sage { 5 } else { 8 };
        let cible = ["a", "b", "c", "a", "b", "t", "x", "l"][self.h.sous(folie)];
        let e = self.expression(2);
        let genre = self.h.sous(if fond == 0 { 10 } else { 20 });
        match genre {
            0..=2 => self.ligne(marge, &format!("{cible} = {e}")),
            3 | 4 => {
                let op = self.h.choisir(&["+", "-", "*", "//", "%"]);
                self.ligne(marge, &format!("{cible} {op}= {e}"));
            }
            5 => {
                let rang = self.expression(1);
                self.ligne(marge, &format!("l[{rang}] = {e}"));
            }
            6 => self.ligne(marge, &format!("afficher({cible}, {e})")),
            7 => {
                let autre = self.expression(1);
                let texte = match self.h.sous(9) {
                    0 => format!("a, b = {e}, {autre}"),
                    1 => format!("l.ajouter({e})"),
                    2 => format!("p.pas = {e}"),
                    3 => format!("l[0] += {e}"),
                    4 => format!("d[{autre}] = {e}"),
                    5 => format!("supprimer {}", self.h.choisir(&["l[0]", "d[\"a\"]", "t"])),
                    6 => format!("p.pas += {e}"),
                    7 => format!("compter({e})"),
                    _ => format!("toujours g = {e}"),
                };
                self.ligne(marge, &texte);
            }
            8 if self.boucles > 0 => {
                let mot = self.h.choisir(&["arrêter", "continuer"]);
                self.ligne(marge, mot);
            }
            9 if self.dans_fonction => self.ligne(marge, &format!("retourner {e}")),
            8 | 9 => self.ligne(marge, &e),
            10..=12 => {
                let condition = self.condition();
                self.ligne(marge, &format!("si {condition}:"));
                self.bloc(marge + 4, fond - 1);
                if self.h.sous(3) == 0 {
                    let condition = self.condition();
                    self.ligne(marge, &format!("sinon si {condition}:"));
                    self.bloc(marge + 4, fond - 1);
                }
                if self.h.sous(2) == 0 {
                    self.ligne(marge, "sinon:");
                    self.bloc(marge + 4, fond - 1);
                }
            }
            13 | 14 => {
                self.boucles += 1;
                if genre == 13 {
                    let condition = self.condition();
                    self.ligne(marge, &format!("tant que {condition}:"));
                } else {
                    let suite = match self.h.sous(4).max(usize::from(self.sage)) {
                        0 => e,
                        1 => format!("intervalle({e})"),
                        2 => "intervalle(5, 0, -2)".into(),
                        _ => "l".into(),
                    };
                    let cible = self.h.choisir(&["x", "a", "n", "x, y", "l[0]"]);
                    self.ligne(marge, &format!("pour {cible} dans {suite}:"));
                }
                self.bloc(marge + 4, fond - 1);
                self.boucles -= 1;
            }
            _ => {
                let debut = self.h.choisir(&["essayer:", "tout ou rien:"]);
                self.ligne(marge, debut);
                self.bloc(marge + 4, fond - 1);
                let sauf = self.h.choisir(&[
                    "sauf comme x:",
                    "sauf ErreurCalcul:",
                    "sauf ErreurType comme x:",
                ]);
                self.ligne(marge, sauf);
                self.bloc(marge + 4, fond - 1);
                if self.h.sous(3) == 0 {
                    self.ligne(marge, "finalement:");
                    self.ligne(marge + 4, "afficher(\"fin\", a)");
                }
            }
        }
    }

    fn programme(h: Hasard) -> (String, Hasard) {
        let mut h = h;
        let mut auteur = Self {
            sage: h.sous(5) > 0,
            h,
            page: DEBUT.to_string(),
            boucles: 0,
            dans_fonction: true,
        };
        for tete in ["somme(n)", "melange(a, n)"] {
            auteur.ligne(0, &format!("fonction {tete}:"));
            if tete == "somme(n)" {
                auteur.ligne(4, "a = n");
            }
            auteur.ligne(4, "b = 1\n    c = 0\n    x = 2\n    t = \"t\"");
            auteur.bloc(4, 3);
            auteur.ligne(4, "retourner a");
        }
        auteur.dans_fonction = false;
        for _ in 0..5 {
            auteur.ligne(0, "essayer:");
            auteur.bloc(4, 3);
            auteur.ligne(0, "sauf comme e:\n    afficher(type(e), e)");
        }
        auteur.ligne(0, "afficher(\"fini\", a, b, c, l, d, p.pas, compter(0))");
        (auteur.page, auteur.h)
    }
}

const DEBUT: &str = "\
classe Marcheur:
    fonction __créer__(soi, pas):
        soi.pas = pas
        soi.suivre = fonction(n): n - 1
    fonction avancer(soi, n):
        soi.pas = soi.pas + n
        retourner soi.pas
    @propriété
    fonction double(soi):
        retourner soi.pas * 2
a = 3
b = 1
c = 0
l = [1, 2, 3, 4]
t = \"abc\"
toujours g = a + b
p = Marcheur(1)
d = {\"a\": 1, 2: [3]}
fonction fabrique(depart, pas = 2):
    vus = [depart]
    fonction compter(n):
        vus.ajouter(n)
        retourner longueur(vus) * pas + depart
    retourner compter
compter = fabrique(3)
fonction double(n):
    retourner n * 2
fonction noter(n):
    l.ajouter(n)
    afficher(\"noté\", n)
    retourner n
";

#[test]
fn les_programmes_au_hasard() {
    let reglage = |nom: &str, defaut: u64| {
        let lu = std::env::var(nom).ok().and_then(|v| v.parse().ok());
        lu.unwrap_or(defaut)
    };
    let essais = reglage("FERON_ESSAIS", 6_000);
    let graine = reglage("FERON_GRAINE", 20_261_224);
    au_large(move || {
        let mut h = Hasard(graine.wrapping_mul(0x9E37_79B9_7F4A_7C15) | 1);
        // Une machine lente fait moins d'essais plutôt que d'attendre.
        let (debut, limite) = (Instant::now(), Duration::from_secs(30));
        let (mut faits, mut finis) = (0, 0);
        for rang in 0..essais {
            if essais <= 6_000 && debut.elapsed() > limite {
                break;
            }
            let (source, suite) = Auteur::programme(h);
            h = suite;
            let tours = [300, 900, 41][h.sous(3)];
            if let Some(texte) = difference(&source, tours) {
                panic!("essai {rang}, graine {graine} :\n{texte}");
            }
            faits += 1;
            let sortie = issue(&source, false, tours);
            finis += usize::from(sortie.lines().any(|l| l.starts_with("fini ")));
        }
        println!("{faits} programmes identiques, dont {finis} exécutés jusqu'au bout");
        assert!(faits > 100 && finis > faits / 5, "{faits} {finis}");
    });
}
