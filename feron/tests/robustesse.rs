//! Tests génératifs : des programmes abîmés au hasard ne doivent jamais faire
//! paniquer Feron, ni dépasser le budget qu'on lui donne.
//!
//! Le tirage part d'une graine fixe, affichée en cas d'échec :
//! `FERON_GRAINE=12 FERON_ESSAIS=100000 cargo test --test robustesse`.

use feron::formatage::formater;
use feron::symboles::Symboles;
use feron::{analyser, lexer, Contexte, Session};
use std::fs;
use std::panic::{catch_unwind, AssertUnwindSafe};
use std::path::Path;
use std::time::{Duration, Instant};

struct Hasard(u64);

impl Hasard {
    fn sous(&mut self, n: usize) -> usize {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 7;
        self.0 ^= self.0 << 17;
        (self.0 % n.max(1) as u64) as usize
    }

    fn choisir<'a, T>(&mut self, choix: &'a [T]) -> &'a T {
        &choix[self.sous(choix.len())]
    }
}

fn reglage(nom: &str, defaut: u64) -> u64 {
    let lu = std::env::var(nom).ok().and_then(|v| v.parse().ok());
    lu.unwrap_or(defaut)
}

fn programmes() -> Vec<String> {
    let racine = Path::new(env!("CARGO_MANIFEST_DIR"));
    let mut trouves = Vec::new();
    for dossier in ["exemples", "src/fournis"] {
        for entree in fs::read_dir(racine.join(dossier)).unwrap().flatten() {
            if entree.path().extension().is_some_and(|x| x == "fe") {
                trouves.push(fs::read_to_string(entree.path()).unwrap());
            }
        }
    }
    // Les exemples n'emploient pas encore ces formes.
    trouves.push(FICHE.to_string());
    trouves.sort();
    trouves
}

const FICHE: &str = "\
fiche Ligne:
    \"Une ligne de facture\"
    produit: texte
    prix: exact
    quantité: entier = 1
    exige quantité > 0, \"la quantité est positive\"
    toujours total = prix * quantité

    fonction décrire(soi):
        retourner f\"{soi.produit} : {soi.total}\"


l = Ligne(\"riz\", exact(\"9.50\"), 2)
afficher(l.avec(quantité=3), l.décrire(), arrondir(l.total / 4, 1, \"bancaire\"))
";

const MORCEAUX: [&str; 60] = [
    "fiche ",
    "exact(",
    "si ",
    "sinon",
    "sinon si ",
    "pour ",
    " dans ",
    "tant que ",
    "fonction",
    "classe ",
    "retourner ",
    "essayer:",
    "sauf ",
    "finalement:",
    "tout ou rien:",
    "toujours ",
    "pourquoi ",
    "exige ",
    "garantit ",
    "résultat",
    "importer ",
    "depuis ",
    " comme ",
    "supprimer ",
    "asynchrone ",
    "attendre ",
    "avec ",
    "parent()",
    "vrai",
    "rien",
    "(",
    ")",
    "[",
    "]",
    "{",
    "}",
    ":",
    ",",
    ".",
    "=",
    "==",
    "**",
    "//",
    "->",
    "@",
    "\"",
    "'''",
    "f\"{",
    "}\"",
    "\\",
    "\n",
    "\n    ",
    "\n\t",
    "#",
    "9223372036854775807",
    "-1",
    "1e308",
    "0.1",
    "é",
    "🙂",
];

fn abimer(source: &str, autres: &[String], h: &mut Hasard) -> String {
    let mut lettres: Vec<char> = source.chars().collect();
    for _ in 0..=h.sous(6) {
        let debut = h.sous(lettres.len() + 1);
        let fin = (debut + h.sous(30)).min(lettres.len());
        match h.sous(5) {
            0 => drop(lettres.drain(debut..fin)),
            1 | 2 => drop(lettres.splice(debut..debut, h.choisir(&MORCEAUX).chars())),
            3 => {
                let copie = lettres[debut..fin].to_vec();
                let ou = h.sous(lettres.len() + 1);
                lettres.splice(ou..ou, copie);
            }
            _ => {
                let autre: Vec<char> = h.choisir(autres).chars().collect();
                let d = h.sous(autre.len());
                let f = (d + h.sous(200)).min(autre.len());
                lettres.splice(debut..fin, autre[d..f].iter().copied());
            }
        }
    }
    lettres.into_iter().collect()
}

/// Passe un texte par tous les outils ; seul un échec ordinaire est permis.
fn traverser(source: &str) {
    let jetons = lexer::decouper(source);
    let programme = analyser(source);
    if let Err(e) = &programme {
        assert!(!e.afficher(source, "essai").is_empty());
    }
    let symboles = Symboles::lire(source);
    assert_eq!(jetons.is_ok(), symboles.is_ok());
    if let Ok(s) = &symboles {
        for o in s.occurrences.iter().take(40) {
            assert!(s.memes(o).iter().any(|x| x.etendue == o.etendue));
            s.definition(o);
        }
        s.visibles(s.portee_a(3));
    }
    if let Ok(page) = formater(source) {
        assert_eq!(formater(&page).as_ref(), Ok(&page), "mise en page instable");
        assert_eq!(programme.is_ok(), analyser(&page).is_ok());
    }
    if programme.is_ok() {
        let contexte = Contexte {
            isole: true,
            tours_max: 3_000,
            graine: Some(1),
            ..Contexte::nouveau(std::io::sink())
        };
        let _ = Session::nouvelle(contexte).executer(source);
    }
}

#[test]
fn aucun_texte_ne_fait_paniquer_feron() {
    let essais = reglage("FERON_ESSAIS", 4_000);
    let graine = reglage("FERON_GRAINE", 20_261_222);
    // La même pile que la commande `feron`.
    let fil = std::thread::Builder::new().stack_size(512 * 1024 * 1024);
    let verdict = fil.spawn(move || {
        let programmes = programmes();
        let mut h = Hasard(graine.wrapping_mul(0x9E37_79B9_7F4A_7C15) | 1);
        // Une machine lente fait moins d'essais plutôt que d'attendre.
        let (debut, limite) = (Instant::now(), Duration::from_secs(40));
        let mut faits = 0;
        for rang in 0..essais {
            if essais <= 4_000 && debut.elapsed() > limite {
                break;
            }
            let source = abimer(h.choisir(&programmes).as_str(), &programmes, &mut h);
            if catch_unwind(AssertUnwindSafe(|| traverser(&source))).is_err() {
                panic!("essai {rang}, graine {graine} :\n{source}\n--- fin");
            }
            faits += 1;
        }
        faits
    });
    let faits = verdict
        .unwrap()
        .join()
        .expect("voir le programme ci-dessus");
    println!("{faits} programmes abîmés, sans panique");
    assert!(faits > 200, "{faits}");
}

#[test]
fn textes_extremes() {
    let profond = |ouvre: &str, ferme: &str| ouvre.repeat(50_000) + "1" + &ferme.repeat(50_000);
    let blocs: String = (0..300).map(|n| " ".repeat(n) + "si vrai:\n").collect();
    for source in [
        profond("(", ")"),
        profond("[", "]"),
        profond("f\"{", "}\""),
        profond("-", ""),
        profond("non ", ""),
        "fonction(): ".repeat(20_000) + "1",
        "1 + ".repeat(200_000) + "1",
        "a.".repeat(100_000) + "a",
        "x = ".to_string() + &"9".repeat(100_000),
        blocs + &" ".repeat(300) + "rien",
        "\u{feff}x = 1\r\nafficher(x)\r\n".into(),
        "\0\u{1}\u{7f}\u{200b}\u{2028}".into(),
        "x = \"".to_string() + &"é".repeat(300_000) + "\"",
        "#".to_string() + &"x".repeat(1_000_000),
        "fonction f():\n    f()\nf()\n".into(),
        "l = []\nl.ajouter(l)\nafficher(l, l == l)\n".into(),
        "x = \"a\"\ntant que vrai:\n    x = x + x\n".into(),
        "x = 9223372036854775807 + 1\n".into(),
        "x = -9223372036854775807 - 1\ny = x // -1\n".into(),
        "x = 1 << 9223372036854775807\n".into(),
        "x = 2 ** 9223372036854775807\n".into(),
        "x = [0] * 9223372036854775807\n".into(),
        "afficher(f\"{1:999999999999999999999}\")\n".into(),
    ] {
        let debut: String = source.chars().take(40).collect();
        let fil = std::thread::Builder::new().stack_size(512 * 1024 * 1024);
        let fini = fil.spawn(move || traverser(&source)).unwrap().join();
        assert!(fini.is_ok(), "{debut}");
    }
}
