//! Moteur de Feron UI — prototype expérimental.
//!
//! Le programme décrit ce qu'il veut voir par un arbre de [`Noeud`]. Le moteur
//! garde l'état qui survit d'une description à l'autre (défilement, curseur,
//! animations), calcule la disposition, ne repeint que ce qui a changé, et
//! rend des [`Sortie`] quand quelqu'un agit.
//!
//! Le moteur ne connaît ni Feron ni le système : il peint dans une [`Toile`],
//! qu'une fenêtre montre ou qu'un test enregistre. Remplacer le tracé ou la
//! fenêtre ne change donc rien pour les programmes.
#![deny(unsafe_code)]

#[cfg(windows)]
#[allow(unsafe_code)]
mod acces;
pub mod arbre;
mod champ;
#[cfg(windows)]
#[allow(unsafe_code)]
pub mod console;
pub mod depot;
mod disposition;
pub mod editeur;
pub mod etirer;
pub mod icones;
pub mod image;
pub mod moteur;
mod peinture;
pub mod png;
pub mod police;
pub mod terminal;
pub mod theme;
pub mod toile;
#[cfg(windows)]
#[allow(unsafe_code)]
pub mod windows;

pub use arbre::{Genre, Noeud, Style, Taille};
pub use image::Image;
pub use moteur::{Entree, Moteur, Sortie, Touche, Valeur};
pub use theme::Theme;
pub use toile::{Couleur, Toile};
