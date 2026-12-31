//! Couleurs d'un programme en cours d'écriture. Le lexer refuse un texte
//! inachevé ; ici chaque ligne garde ses couleurs pendant la frappe.

use ecran::editeur::{Couleurs, Encre};
use feron::vocabulaire::{self, Nature};

const MEMBRES: [&str; 6] = [
    "attribut",
    "fonction",
    "classe",
    "propriété",
    "fiche",
    "interface",
];
const ADJECTIFS: [&str; 18] = [
    "public",
    "publique",
    "privé",
    "privée",
    "protégé",
    "protégée",
    "interne",
    "constant",
    "constante",
    "partagé",
    "partagée",
    "statique",
    "abstrait",
    "abstraite",
    "final",
    "finale",
    "modifiée",
    "asynchrone",
];
/// Mots liés à ceux qui les entourent.
const SUITES: [&[&str]; 9] = [
    &["tout", "ou", "rien"],
    &["tant", "que"],
    &["sinon", "si"],
    &["pas", "dans"],
    &["à", "défaut"],
    &["est", "un"],
    &["est", "une"],
    &["hérite", "de"],
    &["pour", "chaque"],
];

fn lettre(c: char) -> bool {
    c.is_alphanumeric() || c == '_'
}

/// Fin d'un texte entre guillemets, à partir de la lettre qui suit le premier.
/// Dans `f"{a["b"]}"`, les guillemets d'une valeur ne ferment pas le texte.
fn fin_de_texte(
    l: &[char],
    mut i: usize,
    guillemet: char,
    triple: bool,
    format: bool,
) -> (usize, bool) {
    let mut accolades = 0usize;
    while i < l.len() {
        match l[i] {
            '\\' => i += 1,
            '{' if format => accolades += 1,
            '}' if format => accolades = accolades.saturating_sub(1),
            c if c == guillemet && triple => {
                if l.get(i + 1) == Some(&c) && l.get(i + 2) == Some(&c) {
                    return (i + 3, true);
                }
            }
            c if (c == '"' || c == '\'') && accolades > 0 && !triple => {
                let (fin, ferme) = fin_de_texte(l, i + 1, c, false, false);
                if !ferme {
                    return (i + 1, true);
                }
                i = fin;
                continue;
            }
            c if c == guillemet => return (i + 1, true),
            _ => {}
        }
        i += 1;
    }
    (l.len(), false)
}

pub fn programme(source: &str) -> Couleurs {
    // Guillemet d'un long texte encore ouvert.
    let mut ouvert: Option<char> = None;
    let lignes = source.split('\n').map(|ligne| {
        let l: Vec<char> = ligne.chars().collect();
        let mut morceaux = Vec::new();
        let mut i = 0;
        if let Some(g) = ouvert {
            let (fin, ferme) = fin_de_texte(&l, 0, g, true, false);
            if fin > 0 {
                morceaux.push((0, fin, Encre::Texte));
            }
            i = fin;
            if !ferme {
                return morceaux;
            }
            ouvert = None;
        }
        let mots: Vec<(usize, usize, String)> = mots_de(&l);
        let mut rang = 0;
        while i < l.len() {
            let c = l[i];
            if c == '#' {
                morceaux.push((i, l.len(), Encre::Commentaire));
                break;
            }
            if c == '"' || c == '\'' {
                let triple = l.get(i + 1) == Some(&c) && l.get(i + 2) == Some(&c);
                let (fin, ferme) =
                    fin_de_texte(&l, i + if triple { 3 } else { 1 }, c, triple, false);
                morceaux.push((i, fin, Encre::Texte));
                if triple && !ferme {
                    ouvert = Some(c);
                }
                i = fin;
                continue;
            }
            if c.is_ascii_digit() {
                let mut fin = i;
                while l.get(fin).is_some_and(|c| c.is_alphanumeric() || *c == '_')
                    || (l.get(fin) == Some(&'.')
                        && l.get(fin + 1).is_some_and(char::is_ascii_digit))
                {
                    fin += 1;
                }
                morceaux.push((i, fin, Encre::Nombre));
                i = fin;
                continue;
            }
            if !lettre(c) {
                i += 1;
                continue;
            }
            while mots.get(rang).is_some_and(|m| m.0 < i) {
                rang += 1;
            }
            let Some((debut, fin, mot)) = mots.get(rang).cloned() else {
                break;
            };
            // Le préfixe d'un texte : f"…", r'…'.
            if matches!(l.get(fin), Some('"' | '\''))
                && matches!(mot.as_str(), "f" | "r" | "fr" | "rf" | "b")
            {
                let g = l[fin];
                let triple = l.get(fin + 1) == Some(&g) && l.get(fin + 2) == Some(&g);
                let depart = fin + if triple { 3 } else { 1 };
                let (bout, ferme) = fin_de_texte(&l, depart, g, triple, mot.contains('f'));
                morceaux.push((debut, bout, Encre::Texte));
                if triple && !ferme {
                    ouvert = Some(g);
                }
                i = bout;
                continue;
            }
            let suite: String = l[fin..].iter().take(8).collect();
            if mot == "n" && suite.starts_with("'est pas") {
                morceaux.push((debut, fin + 8, Encre::Mot));
                i = fin + 8;
                continue;
            }
            let ensemble = SUITES.iter().find(|s| {
                s.iter().enumerate().all(|(k, m)| {
                    mots.get(rang + k).is_some_and(|x| {
                        x.2 == *m && (k == 0 || l[mots[rang + k - 1].1..x.0] == [' '])
                    })
                })
            });
            let membre = debut > 0 && l[debut - 1] == '.';
            if let (Some(s), false) = (ensemble, membre) {
                let bout = mots[rang + s.len() - 1].1;
                morceaux.push((debut, bout, Encre::Mot));
                i = bout;
                continue;
            }
            if !membre && est_du_langage(&l, &mots, rang) {
                morceaux.push((debut, fin, Encre::Mot));
            } else if l.get(fin) == Some(&'(') {
                morceaux.push((debut, fin, Encre::Appel));
            }
            i = fin;
        }
        morceaux
    });
    lignes.collect()
}

fn mots_de(l: &[char]) -> Vec<(usize, usize, String)> {
    let mut mots = Vec::new();
    let mut i = 0;
    while i < l.len() {
        if !lettre(l[i]) {
            i += 1;
            continue;
        }
        let debut = i;
        while i < l.len() && lettre(l[i]) {
            i += 1;
        }
        mots.push((debut, i, l[debut..i].iter().collect()));
    }
    mots
}

/// Un mot souple n'appartient au langage qu'à certaines places : ailleurs,
/// c'est un nom comme un autre.
fn est_du_langage(l: &[char], mots: &[(usize, usize, String)], rang: usize) -> bool {
    let (_, fin, mot) = &mots[rang];
    let premier = rang == 0;
    let suivante = l[*fin..].iter().find(|c| **c != ' ').copied();
    let suivi = suivante.is_none_or(|c| lettre(c) || matches!(c, '"' | '\'' | '[' | '{' | '-'));
    if ADJECTIFS.contains(&mot.as_str()) {
        let debut = mots[0].2.as_str();
        return suivi
            && (premier && mot == "constante"
                || premier && mot == "asynchrone"
                || !premier && (MEMBRES.contains(&debut) || debut == "asynchrone"));
    }
    match mot.as_str() {
        "soi" => return true,
        "constructeur" => return premier,
        "respecte" => return !premier && matches!(mots[0].2.as_str(), "classe" | "fiche"),
        "est" => return !premier && suivi,
        "attendre" => return suivi && suivante.is_some(),
        "parent" | "échouer" => return false,
        _ => {}
    }
    match vocabulaire::chercher(mot) {
        Some(t) if t.nature == Nature::Reserve => true,
        Some(_) => {
            premier
                && (suivi
                    || suivante == Some(':')
                    || suivante == Some('(')
                        && !matches!(mot.as_str(), "fiche" | "énumération" | "selon" | "cas"))
        }
        None => false,
    }
}

/// Ce qu'un programme a écrit : ses erreurs se distinguent.
pub fn sortie(texte: &str) -> Couleurs {
    let mut dans_erreur = false;
    let lignes = texte.split('\n').map(|l| {
        let marque = [
            "Erreur",
            "Limite atteinte",
            "Contrat rompu",
            "Programme interrompu",
        ];
        if marque.iter().any(|m| l.starts_with(m)) && l.contains(" : ") {
            dans_erreur = true;
            return vec![(0, l.chars().count(), Encre::Faute)];
        }
        let debut = l.trim_start();
        let suite = debut.starts_with("--> ")
            || debut.starts_with("| ")
            || debut == "|"
            || debut.starts_with("= ")
            || debut
                .split_once(" | ")
                .is_some_and(|(n, _)| n.parse::<u32>().is_ok());
        dans_erreur &= suite;
        match dans_erreur {
            true => vec![(0, l.chars().count(), Encre::Commentaire)],
            false => Vec::new(),
        }
    });
    lignes.collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn mots(source: &str) -> Vec<String> {
        let couleurs = programme(source);
        let l: Vec<char> = source.chars().collect();
        let de = |encre| couleurs[0].iter().filter(move |m| m.2 == encre);
        de(Encre::Mot)
            .map(|m| l[m.0..m.1].iter().collect())
            .collect()
    }

    #[test]
    fn un_mot_souple_reste_un_nom_hors_de_sa_place() {
        assert_eq!(mots("si x n'est pas rien:"), ["si", "n'est pas", "rien"]);
        assert_eq!(mots("pour chaque x dans liste:"), ["pour chaque", "dans"]);
        assert_eq!(
            mots("classe abstraite Forme hérite de Base:"),
            ["classe", "abstraite", "hérite de"]
        );
        assert_eq!(mots("public = classe + avec"), Vec::<String>::new());
        assert_eq!(mots("renvoyer soi.fonction"), ["renvoyer", "soi"]);
        assert_eq!(mots("tant que vrai:"), ["tant que", "vrai"]);
        assert_eq!(mots("constante TVA = 2"), ["constante"]);
    }

    #[test]
    fn un_texte_inacheve_garde_ses_couleurs() {
        let c =
            programme("a = \"sans fin\nb = f\"{x[\"y\"]}\" # fin\n\"\"\"long\nsuite\"\"\" + 12");
        assert_eq!(c[0], [(4, 13, Encre::Texte)]);
        assert_eq!(c[1], [(4, 15, Encre::Texte), (16, 21, Encre::Commentaire)]);
        assert_eq!(c[2], [(0, 7, Encre::Texte)]);
        assert_eq!(c[3], [(0, 8, Encre::Texte), (11, 13, Encre::Nombre)]);
    }

    #[test]
    fn rien_ne_fait_tomber_les_couleurs() {
        let lettres: Vec<char> = "f\"'{}\\# ané12.\n si".chars().collect();
        let mut g: u64 = 3;
        for _ in 0..20_000 {
            let mut t = String::new();
            for _ in 0..12 {
                g = g.wrapping_mul(6364136223846793005).wrapping_add(1);
                t.push(lettres[(g >> 33) as usize % lettres.len()]);
            }
            for (ligne, morceaux) in t.split('\n').zip(programme(&t)) {
                let mut place = 0;
                for (a, b, _) in morceaux {
                    assert!(place <= a && a < b && b <= ligne.chars().count(), "{t:?}");
                    place = b;
                }
            }
        }
    }
}
