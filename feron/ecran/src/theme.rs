//! Couleurs et mesures communes à toute une interface.

use crate::toile::Couleur;
use std::borrow::Cow;

#[derive(Debug, Clone, PartialEq)]
pub struct Theme {
    pub nom: Cow<'static, str>,
    pub fond: Couleur,
    /// Cartes et champs, posés sur le fond.
    pub surface: Couleur,
    /// Survol, lignes d'un tableau.
    pub relief: Couleur,
    pub bordure: Couleur,
    pub texte: Couleur,
    /// Texte secondaire ; garde un contraste d'au moins 4,5.
    pub discret: Couleur,
    pub accent: Couleur,
    /// Texte posé sur l'accent.
    pub sur_accent: Couleur,
    pub succes: Couleur,
    pub alerte: Couleur,
    pub danger: Couleur,
    /// Seconde couleur, pour distinguer sans alerter.
    pub info: Couleur,
    pub rayon: f32,
    /// Mots, chaînes, nombres, commentaires et appels d'un programme, quand le
    /// thème leur donne d'autres couleurs que celles de l'interface.
    pub syntaxe: Option<[Couleur; 5]>,
}

const fn c(n: u32) -> Couleur {
    Couleur::rvb(n)
}

pub static THEMES: [Theme; 4] = [
    Theme {
        nom: Cow::Borrowed("clair"),
        fond: c(0xf3f5f8),
        surface: c(0xffffff),
        relief: c(0xe8edf3),
        bordure: c(0xcdd6e0),
        texte: c(0x0d1b30),
        discret: c(0x52627a),
        accent: c(0x146cb1),
        sur_accent: c(0xffffff),
        succes: c(0x1c7a4a),
        alerte: c(0x9a5b00),
        danger: c(0xb8321a),
        info: c(0x6d3fa8),
        rayon: 8.0,
        syntaxe: None,
    },
    Theme {
        nom: Cow::Borrowed("sombre"),
        fond: c(0x071126),
        surface: c(0x101d36),
        relief: c(0x1b2b4a),
        bordure: c(0x2f4367),
        texte: c(0xe6eef8),
        discret: c(0xa9bdd8),
        accent: c(0xff9a4d),
        sur_accent: c(0x1f0e02),
        succes: c(0x62d29a),
        alerte: c(0xffd08a),
        danger: c(0xff9382),
        info: c(0x7cc7f7),
        rayon: 8.0,
        syntaxe: None,
    },
    Theme {
        nom: Cow::Borrowed("papier"),
        fond: c(0xf4efe4),
        surface: c(0xfdfaf3),
        relief: c(0xebe3d2),
        bordure: c(0xd3c7ae),
        texte: c(0x2a2418),
        discret: c(0x675c46),
        accent: c(0x8a3b1e),
        sur_accent: c(0xffffff),
        succes: c(0x47682a),
        alerte: c(0x85590a),
        danger: c(0xa3231f),
        info: c(0x2d5a78),
        rayon: 3.0,
        syntaxe: None,
    },
    Theme {
        nom: Cow::Borrowed("contraste"),
        fond: c(0x000000),
        surface: c(0x000000),
        relief: c(0x262626),
        bordure: c(0xffffff),
        texte: c(0xffffff),
        discret: c(0xe4e4e4),
        accent: c(0xffe14d),
        sur_accent: c(0x000000),
        succes: c(0x7dff9b),
        alerte: c(0xffe14d),
        danger: c(0xffa3a3),
        info: c(0x9fdcff),
        rayon: 2.0,
        syntaxe: None,
    },
];

impl Theme {
    pub fn trouver(nom: &str) -> Option<&'static Theme> {
        THEMES.iter().find(|t| t.nom == nom)
    }

    /// Couleur du thème, par son nom, ou couleur écrite `#rrggbb`.
    pub fn couleur(&self, nom: &str) -> Option<Couleur> {
        Some(match nom {
            "fond" => self.fond,
            "surface" => self.surface,
            "relief" => self.relief,
            "bordure" => self.bordure,
            "texte" => self.texte,
            "discret" => self.discret,
            "accent" => self.accent,
            "sur_accent" => self.sur_accent,
            "succès" => self.succes,
            "alerte" => self.alerte,
            "danger" => self.danger,
            "info" => self.info,
            "aucun" => Couleur(0, 0, 0, 0),
            autre => return Couleur::lire(autre),
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn chaque_theme_reste_lisible() {
        for t in &THEMES {
            for fond in [t.fond, t.surface, t.relief] {
                for texte in [t.texte, t.discret] {
                    let k = texte.contraste(fond);
                    assert!(k >= 4.5, "{} : {texte:?} sur {fond:?} : {k:.2}", t.nom);
                }
            }
            for (nom, texte) in [
                ("accent", t.accent),
                ("succès", t.succes),
                ("alerte", t.alerte),
                ("danger", t.danger),
                ("info", t.info),
            ] {
                let k = texte.contraste(t.surface);
                assert!(k >= 4.5, "{} : {nom} sur la surface : {k:.2}", t.nom);
            }
            let k = t.sur_accent.contraste(t.accent);
            assert!(k >= 4.5, "{} : texte sur l'accent : {k:.2}", t.nom);
        }
    }
}
