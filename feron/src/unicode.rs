//! Normalisation : « é » s'écrit en un caractère, ou en deux, « e » puis
//! l'accent. Les deux se lisent pareil et ne sont pourtant pas égaux.

mod tables;

use tables::{CLASSES, COMPOSITIONS, DECOMPOSITIONS};

/// Les syllabes du coréen se calculent, il n'y a pas de table pour elles.
mod hangul {
    pub const SYLLABE: u32 = 0xAC00;
    pub const DEBUT: u32 = 0x1100;
    pub const MILIEU: u32 = 0x1161;
    pub const FIN: u32 = 0x11A7;
    pub const DEBUTS: u32 = 19;
    pub const MILIEUX: u32 = 21;
    pub const FINS: u32 = 28;
}

/// Ordre d'un accent parmi ceux d'une même lettre ; 0 pour une lettre.
fn classe(c: char) -> u8 {
    let code = c as u32;
    if code < 0x300 {
        return 0;
    }
    let rang = CLASSES.partition_point(|(_, fin, _)| *fin < code);
    match CLASSES.get(rang) {
        Some((debut, _, classe)) if *debut <= code => *classe,
        _ => 0,
    }
}

fn separer(c: char, sortie: &mut Vec<(char, u8)>) {
    use hangul::*;
    let code = c as u32;
    let mut poser = |code: u32| {
        if let Some(c) = char::from_u32(code) {
            sortie.push((c, classe(c)));
        }
    };
    if code < 0xC0 {
        return poser(code);
    }
    let syllabe = code.wrapping_sub(SYLLABE);
    if syllabe < DEBUTS * MILIEUX * FINS {
        poser(DEBUT + syllabe / (MILIEUX * FINS));
        poser(MILIEU + syllabe / FINS % MILIEUX);
        if !syllabe.is_multiple_of(FINS) {
            poser(FIN + syllabe % FINS);
        }
        return;
    }
    match DECOMPOSITIONS.binary_search_by_key(&code, |d| d.0) {
        Ok(rang) => {
            let (_, a, b) = DECOMPOSITIONS[rang];
            // Seule la première partie se décompose encore, sur peu de niveaux.
            if let Some(a) = char::from_u32(a) {
                separer(a, sortie);
            }
            if let Some(b) = char::from_u32(b).filter(|b| *b != '\0') {
                separer(b, sortie);
            }
        }
        Err(_) => poser(code),
    }
}

fn unir(a: char, b: char) -> Option<char> {
    use hangul::*;
    let (a, b) = (a as u32, b as u32);
    let (debut, milieu) = (a.wrapping_sub(DEBUT), b.wrapping_sub(MILIEU));
    if debut < DEBUTS && milieu < MILIEUX {
        return char::from_u32(SYLLABE + (debut * MILIEUX + milieu) * FINS);
    }
    let (syllabe, fin) = (a.wrapping_sub(SYLLABE), b.wrapping_sub(FIN));
    if syllabe < DEBUTS * MILIEUX * FINS && syllabe % FINS == 0 && (1..FINS).contains(&fin) {
        return char::from_u32(a + fin);
    }
    let rang = COMPOSITIONS.binary_search_by_key(&(a, b), |c| (c.0, c.1));
    char::from_u32(COMPOSITIONS[rang.ok()?].2)
}

/// Lettres et accents à part, les accents d'une lettre toujours dans le même
/// ordre.
fn etaler(texte: &str) -> Vec<(char, u8)> {
    let mut etale = Vec::with_capacity(texte.len());
    texte.chars().for_each(|c| separer(c, &mut etale));
    // Le tri est stable : deux accents de même classe gardent leur ordre.
    for groupe in etale.chunk_by_mut(|_, suivant| suivant.1 != 0) {
        if groupe.len() > 1 {
            groupe.sort_by_key(|(_, classe)| *classe);
        }
    }
    etale
}

fn assembler(etale: &[(char, u8)]) -> String {
    let mut sortie: Vec<char> = Vec::with_capacity(etale.len());
    // Place de la dernière lettre, et classe du dernier accent gardé après elle.
    let mut lettre: Option<usize> = None;
    let mut derniere = 0;
    for (c, classe) in etale {
        if let Some(place) = lettre {
            let libre = sortie.len() == place + 1 || (derniere < *classe && derniere != 0);
            if let (true, Some(unie)) = (libre, unir(sortie[place], *c)) {
                sortie[place] = unie;
                continue;
            }
        }
        if *classe == 0 {
            lettre = Some(sortie.len());
        }
        derniere = *classe;
        sortie.push(*c);
    }
    sortie.into_iter().collect()
}

/// Forme composée (NFC) : le moins de caractères possible.
pub fn composer(texte: &str) -> String {
    if texte.chars().all(|c| (c as u32) < 0x300) {
        return texte.into();
    }
    assembler(&etaler(texte))
}

/// Forme décomposée (NFD) : chaque accent à part.
pub fn decomposer(texte: &str) -> String {
    etaler(texte).into_iter().map(|(c, _)| c).collect()
}

/// Le texte sans ses accents ; « œ » et « æ » deviennent deux lettres.
pub fn sans_accents(texte: &str) -> String {
    let mut etale = Vec::with_capacity(texte.len());
    for (c, classe) in etaler(texte) {
        match c {
            _ if classe != 0 => {}
            'œ' => etale.extend([('o', 0), ('e', 0)]),
            'Œ' => etale.extend([('O', 0), ('E', 0)]),
            'æ' => etale.extend([('a', 0), ('e', 0)]),
            'Æ' => etale.extend([('A', 0), ('E', 0)]),
            c => etale.push((c, 0)),
        }
    }
    assembler(&etale)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn les_deux_formes() {
        for (ecrit, compose, decompose) in [
            ("été", "été", "e\u{301}te\u{301}"),
            ("e\u{301}te\u{301}", "été", "e\u{301}te\u{301}"),
            // L'ordre des accents ne compte pas.
            ("e\u{302}\u{323}", "ệ", "e\u{323}\u{302}"),
            ("e\u{323}\u{302}", "ệ", "e\u{323}\u{302}"),
            // Un accent bloqué par un autre de même classe reste à part.
            ("a\u{305}\u{301}", "a\u{305}\u{301}", "a\u{305}\u{301}"),
            ("각", "각", "\u{1100}\u{1161}\u{11a8}"),
            ("\u{1100}\u{1161}\u{11a8}", "각", "\u{1100}\u{1161}\u{11a8}"),
            // Le ångström devient la lettre ordinaire.
            ("\u{212b}", "Å", "A\u{30a}"),
            ("\u{301}", "\u{301}", "\u{301}"),
            // Deux accents sans lettre se rangent aussi.
            ("\u{300}\u{323}", "\u{323}\u{300}", "\u{323}\u{300}"),
            ("", "", ""),
        ] {
            assert_eq!(composer(ecrit), compose, "{ecrit}");
            assert_eq!(decomposer(ecrit), decompose, "{ecrit}");
        }
        assert_eq!(
            sans_accents("Çà et là, cœur d'ŒUF ñ 각"),
            "Ca et la, coeur d'OEUF n 각"
        );
    }

    /// Chaque caractère revient à la même forme par les deux chemins.
    #[test]
    fn chaque_caractere_est_stable() {
        for c in ('\0'..=char::MAX).map(String::from) {
            let (compose, decompose) = (composer(&c), decomposer(&c));
            assert_eq!(composer(&compose), compose, "{c:?}");
            assert_eq!(decomposer(&decompose), decompose, "{c:?}");
            assert_eq!(composer(&decompose), compose, "{c:?}");
            assert_eq!(decomposer(&compose), decompose, "{c:?}");
        }
    }
}
