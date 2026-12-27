//! Ce qu'un programme demande à voir.

use crate::moteur::Valeur;
use std::rc::Rc;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub enum Genre {
    #[default]
    Colonne,
    Ligne,
    Grille,
    /// Enfants posés les uns sur les autres.
    Pile,
    Texte,
    Bouton,
    Champ,
    /// Texte de plusieurs lignes, pour écrire un programme.
    Editeur,
    Case,
    Curseur,
    Progression,
    Courbe,
    Barres,
    /// Un trait. S'il accepte un changement, il se tire pour régler une taille ;
    /// « inverse » la fait grandir vers le haut ou la gauche.
    Separateur,
    /// Panneau centré qui suspend le reste de la fenêtre.
    Dialogue,
}

impl Genre {
    pub const TOUS: [(&'static str, Self); 15] = [
        ("colonne", Self::Colonne),
        ("ligne", Self::Ligne),
        ("grille", Self::Grille),
        ("pile", Self::Pile),
        ("texte", Self::Texte),
        ("bouton", Self::Bouton),
        ("champ", Self::Champ),
        ("éditeur", Self::Editeur),
        ("case", Self::Case),
        ("curseur", Self::Curseur),
        ("progression", Self::Progression),
        ("courbe", Self::Courbe),
        ("barres", Self::Barres),
        ("séparateur", Self::Separateur),
        ("dialogue", Self::Dialogue),
    ];

    pub fn nom(self) -> &'static str {
        Self::TOUS
            .iter()
            .find(|(_, g)| *g == self)
            .map_or("", |(nom, _)| nom)
    }

    pub fn lire(nom: &str) -> Option<Self> {
        Self::TOUS.iter().find(|(n, _)| *n == nom).map(|(_, g)| *g)
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub enum Taille {
    /// Selon le contenu.
    #[default]
    Auto,
    Points(f32),
    /// Part de la place offerte, de 0 à 1.
    Part(f32),
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Aligner {
    Debut,
    Centre,
    Fin,
    Etirer,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub enum Repartir {
    #[default]
    Debut,
    Centre,
    Fin,
    /// L'espace libre va entre les enfants.
    Entre,
}

#[derive(Debug, Clone, PartialEq, Default)]
pub struct Style {
    pub largeur: Taille,
    pub hauteur: Taille,
    pub largeur_min: f32,
    pub largeur_max: Option<f32>,
    pub hauteur_min: f32,
    pub hauteur_max: Option<f32>,
    /// Part de l'espace libre que prend cet élément.
    pub grandir: f32,
    /// Distance entre les enfants.
    pub espace: f32,
    /// Haut, droite, bas, gauche.
    pub interieur: [f32; 4],
    pub aligner: Option<Aligner>,
    pub repartir: Repartir,
    pub fond: Option<String>,
    pub couleur: Option<String>,
    pub bordure: bool,
    /// Couleur d'un trait plus épais, qui montre un élément choisi.
    pub contour: Option<String>,
    pub rayon: Option<f32>,
    pub ombre: bool,
    pub taille: Option<f32>,
    pub gras: bool,
    pub opacite: Option<f32>,
    /// Haut, droite, bas, gauche, depuis le conteneur.
    pub absolu: Option<[Option<f32>; 4]>,
    pub defiler: bool,
    /// Défile aussi de gauche à droite.
    pub defiler_large: bool,
    /// Une ligne passe à la suivante quand la place manque.
    pub retour: bool,
    /// Largeurs relatives des colonnes d'une grille.
    pub colonnes: Vec<f32>,
    /// Une grille met autant de colonnes que cette largeur le permet.
    pub colonne_min: f32,
    /// Durée des changements de place, en millisecondes.
    pub animer: f32,
    /// Texte sur une seule ligne, abrégé par « … ».
    pub abreger: bool,
}

pub const CLIC: u8 = 1;
pub const CHANGEMENT: u8 = 2;
pub const VALIDATION: u8 = 4;
pub const FERMETURE: u8 = 8;
pub const DEFILEMENT: u8 = 16;
pub const DEPOT: u8 = 32;
pub const CURSEUR: u8 = 64;
pub const MARGE: u8 = 128;

/// Où un élément accepte ce qu'on lâche sur lui.
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub enum Depot {
    #[default]
    Dans,
    /// Avant ou après lui, parmi ses voisins.
    Autour,
    Partout,
    /// Dans lui, à l'endroit exact où la souris le lâche.
    Libre,
}

#[derive(Debug, Clone, PartialEq, Default)]
pub struct Noeud {
    pub genre: Genre,
    /// Identité stable parmi les enfants du même parent.
    pub cle: Option<String>,
    pub texte: String,
    pub valeur: Valeur,
    /// Montrée dans un champ vide.
    pub indication: String,
    /// Nom lu par une aide technique, si le texte ne suffit pas.
    pub nom: String,
    /// Un changement de ce texte s'annonce à voix haute.
    pub annoncer: bool,
    /// Une aide technique ne le lit pas : un autre élément dit la même chose.
    pub muet: bool,
    pub style: Rc<Style>,
    pub desactive: bool,
    /// Se déplace à la souris ; le texte est remis à qui le reçoit.
    pub deplacable: Option<String>,
    pub depot: Depot,
    /// Largeur et hauteur se règlent à la souris, par des poignées. Un seul
    /// élément à la fois : celui qui est choisi.
    pub redimensionnable: (bool, bool),
    /// Son contenu se voit, mais ne réagit ni à la souris ni au clavier.
    pub fige: bool,
    /// Un de ses parents est figé.
    pub(crate) inerte: bool,
    /// Le champ cache ce qu'on y écrit.
    pub secret: bool,
    /// Le champ va à la ligne, et sa hauteur suit son texte.
    pub plusieurs: bool,
    /// Nom d'une icône, seule ou devant le texte d'un bouton. Un bouton sans
    /// texte montre son nom quand la souris s'y arrête.
    pub icone: Option<&'static str>,
    /// Une image, à la même place et de la même taille qu'une icône.
    pub image: Option<Rc<crate::Image>>,
    /// « principal », « discret » ou « danger ».
    pub variante: String,
    pub bornes: (f32, f32),
    pub pas: f32,
    pub points: Vec<f32>,
    pub etiquettes: Vec<String>,
    /// Couleurs et fautes d'un éditeur.
    pub editeur: Option<Rc<crate::editeur::Editeur>>,
    /// Actions que le programme veut connaître.
    pub actions: u8,
    pub enfants: Vec<Noeud>,
}

impl Noeud {
    pub fn nouveau(genre: Genre) -> Self {
        Self {
            genre,
            bornes: (0.0, 100.0),
            pas: 1.0,
            ..Self::default()
        }
    }

    pub fn avec(mut self, enfants: Vec<Noeud>) -> Self {
        self.enfants = enfants;
        self
    }

    pub fn texte(texte: &str) -> Self {
        Self {
            texte: texte.into(),
            ..Self::nouveau(Genre::Texte)
        }
    }

    pub fn bouton(texte: &str) -> Self {
        Self {
            texte: texte.into(),
            actions: CLIC,
            ..Self::nouveau(Genre::Bouton)
        }
    }

    pub fn style(mut self, regler: impl FnOnce(&mut Style)) -> Self {
        regler(Rc::make_mut(&mut self.style));
        self
    }
}
