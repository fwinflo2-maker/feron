//! `feron ide` : écrire, dessiner, exécuter et déboguer un programme Feron.
//!
//! L'IDE ne comprend pas le langage lui-même. Il interroge `feron serveur`,
//! comme tout autre éditeur, et exécute les programmes par `feron deboguer` :
//! ce qu'il montre est ce que répond la ligne de commande.
//!
//! `Ide` ne connaît ni la fenêtre ni l'écran : il reçoit des gestes, donne une
//! description, et se laisse essayer sans souris.

mod actions;
mod branches;
mod cadre;
mod conversation;
mod couleurs;
mod dessin;
mod differences;
#[cfg(test)]
mod essais;
mod extensions;
mod fichiers;
mod git;
mod langage;
mod magasin;
mod relecture;
mod seance;
mod service;
mod souffleur;
mod terminal;
mod vue;

use actions::Effet;
use cadre::Cadre;
use conversation::Conversation;
use dessin::{Chemin, Dessin, Piece, Places, Refus};
use ecran::editeur::{Document, Encre, Place};
use ecran::moteur::Action;
use ecran::theme::THEMES;
use ecran::{windows, Genre, Image, Moteur, Sortie, Taille, Valeur};
use extensions::{Extension, Promesse, Remplacement};
use feron::monde::est_un_programme;
use fichiers::{Entree, Trouve};
use langage::Langage;
use seance::Seance;
use service::Commande;
use souffleur::Souffleur;
use std::collections::{BTreeMap, BTreeSet};
use std::path::{Path, PathBuf};
use std::rc::Rc;
use std::sync::mpsc::{Receiver, TryRecvError};
use std::time::{Duration, Instant, SystemTime};

const SORTIE_MAX: usize = 300_000;
/// Rang du thème sombre, celui d'une première ouverture.
const SOMBRE: usize = 1;
/// Bornes des panneaux qui se règlent à la souris.
const LARGEUR: (f32, f32) = (180.0, 640.0);
const HAUTEUR_MIN: f32 = 110.0;
const LARGEUR_CAUSERIE: (f32, f32) = (300.0, 900.0);
const LARGEUR_REGLAGES: (f32, f32) = (250.0, 520.0);
/// Projets retenus pour la page d'accueil.
const RECENTS: usize = 8;

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Cmd {
    NouveauFichier,
    NouveauDessin,
    NouveauDossier,
    NouveauProjet,
    OuvrirFichier,
    OuvrirDossier,
    FermerDossier,
    Enregistrer,
    EnregistrerTout,
    FermerOnglet,
    OngletSuivant,
    OngletPrecedent,
    Annuler,
    Retablir,
    Chercher,
    ChercherProjet,
    Suivant,
    Precedent,
    AllerLigne,
    Commenter,
    Dupliquer,
    Formater,
    Completer,
    Aide,
    Definition,
    References,
    Renommer,
    ErreurSuivante,
    Executer,
    Deboguer,
    Arreter,
    PointArret,
    PasSuivant,
    Entrer,
    Sortir,
    Pause,
    Tester,
    Verifier,
    ModeSuivant,
    Cote,
    Bas,
    Terminal,
    NouveauTerminal,
    Git,
    GarderVersion,
    Branches,
    NouvelleBranche,
    Bibliotheque,
    MotSuivant,
    MotsPareils,
    Replier,
    ToutReplier,
    ToutDeplier,
    Revenir,
    Repartir,
    Plan,
    Elements,
    Extensions,
    Conversation,
    Souffler,
    Agrandir,
    Reduire,
    Theme,
    Themes,
    Extraits,
    Palette,
    Raccourcis,
    Quitter,
}

pub const COMMANDES: [(Cmd, &str, &str); 68] = [
    (Cmd::NouveauFichier, "Nouveau fichier", "ctrl+n"),
    (
        Cmd::NouveauDessin,
        "Nouveau dessin d'interface",
        "ctrl+maj+n",
    ),
    (Cmd::NouveauDossier, "Nouveau dossier", ""),
    (Cmd::NouveauProjet, "Nouveau projet", ""),
    (Cmd::OuvrirFichier, "Ouvrir un fichier du projet", "ctrl+p"),
    (Cmd::OuvrirDossier, "Ouvrir un dossier", "ctrl+o"),
    (Cmd::FermerDossier, "Fermer le dossier", ""),
    (Cmd::Enregistrer, "Enregistrer", "ctrl+s"),
    (Cmd::EnregistrerTout, "Tout enregistrer", "ctrl+maj+s"),
    (Cmd::FermerOnglet, "Fermer l'onglet", "ctrl+w"),
    (Cmd::OngletSuivant, "Onglet suivant", "ctrl+e"),
    (Cmd::OngletPrecedent, "Onglet précédent", "ctrl+maj+e"),
    (Cmd::Annuler, "Annuler", "ctrl+z"),
    (Cmd::Retablir, "Rétablir", "ctrl+y"),
    (Cmd::Chercher, "Chercher et remplacer", "ctrl+f"),
    (Cmd::ChercherProjet, "Chercher dans le projet", "ctrl+maj+f"),
    (Cmd::Suivant, "Résultat suivant", "f3"),
    (Cmd::Precedent, "Résultat précédent", "maj+f3"),
    (Cmd::AllerLigne, "Aller à une ligne", "ctrl+g"),
    (
        Cmd::Commenter,
        "Mettre en commentaire, ou l'enlever",
        "ctrl+k",
    ),
    (Cmd::Dupliquer, "Dupliquer la ligne ou l'élément", "ctrl+d"),
    (
        Cmd::MotSuivant,
        "Choisir aussi le même mot plus loin",
        "ctrl+maj+d",
    ),
    (
        Cmd::MotsPareils,
        "Choisir partout le même mot",
        "ctrl+maj+m",
    ),
    (Cmd::Replier, "Replier le bloc, ou le déplier", "ctrl+maj+k"),
    (Cmd::ToutReplier, "Replier tous les blocs", "ctrl+maj+u"),
    (Cmd::ToutDeplier, "Déplier tous les blocs", "ctrl+maj+a"),
    (Cmd::Formater, "Mettre en page le fichier", "ctrl+maj+i"),
    (Cmd::Completer, "Proposer une suite", "ctrl+espace"),
    (Cmd::Aide, "Expliquer le mot", "f1"),
    (Cmd::Definition, "Aller à la définition", "f12"),
    (Cmd::Revenir, "Revenir à l'endroit précédent", "ctrl+maj+b"),
    (Cmd::Repartir, "Repartir à l'endroit suivant", "ctrl+maj+h"),
    (Cmd::References, "Trouver les emplois", "maj+f12"),
    (Cmd::Renommer, "Renommer partout dans le projet", "f2"),
    (Cmd::ErreurSuivante, "Erreur suivante", "f8"),
    (Cmd::Executer, "Exécuter", "f5"),
    (Cmd::Deboguer, "Déboguer, ou continuer", "f6"),
    (Cmd::Arreter, "Arrêter le programme", "maj+f5"),
    (Cmd::PointArret, "Poser ou retirer un point d'arrêt", "f9"),
    (Cmd::PasSuivant, "Pas suivant", "f10"),
    (Cmd::Entrer, "Entrer dans l'appel", "f11"),
    (Cmd::Sortir, "Sortir de l'appel", "maj+f11"),
    (Cmd::Pause, "Mettre en pause", ""),
    (Cmd::Bibliotheque, "Installer une bibliothèque", ""),
    (Cmd::Tester, "Lancer les essais du projet", "f7"),
    (Cmd::Verifier, "Vérifier tout le projet", "maj+f7"),
    (
        Cmd::ModeSuivant,
        "Passer du code au dessin, puis aux deux",
        "f4",
    ),
    (
        Cmd::Cote,
        "Montrer ou cacher le panneau de gauche",
        "ctrl+b",
    ),
    (Cmd::Bas, "Montrer ou cacher le panneau du bas", "ctrl+j"),
    (Cmd::Terminal, "Montrer ou cacher le terminal", "ctrl+maj+j"),
    (Cmd::NouveauTerminal, "Nouveau terminal", ""),
    (Cmd::Git, "Versions du projet", "ctrl+maj+v"),
    (Cmd::GarderVersion, "Garder une version du projet", ""),
    (Cmd::Branches, "Changer de branche", ""),
    (Cmd::NouvelleBranche, "Nouvelle branche", ""),
    (Cmd::Plan, "Plan du fichier", "ctrl+maj+o"),
    (Cmd::Elements, "Éléments du dessin", ""),
    (Cmd::Extensions, "Extensions", "ctrl+maj+x"),
    (Cmd::Conversation, "Parler avec l'assistant", "ctrl+maj+l"),
    (
        Cmd::Souffler,
        "Compléter pendant la frappe, ou arrêter",
        "ctrl+maj+espace",
    ),
    (Cmd::Agrandir, "Agrandir le texte", "ctrl+maj+g"),
    (Cmd::Reduire, "Réduire le texte", "ctrl+maj+r"),
    (Cmd::Theme, "Thème suivant", "ctrl+maj+t"),
    (Cmd::Themes, "Choisir un thème", ""),
    (Cmd::Extraits, "Insérer un extrait", ""),
    (Cmd::Palette, "Toutes les commandes", "ctrl+maj+p"),
    (Cmd::Raccourcis, "Raccourcis du clavier", "maj+f1"),
    (Cmd::Quitter, "Quitter", "ctrl+q"),
];

/// Les menus du haut. Un trait sépare deux groupes.
pub const MENUS: [(&str, &[&[Cmd]]); 5] = [
    (
        "Fichier",
        &[
            &[
                Cmd::NouveauFichier,
                Cmd::NouveauDessin,
                Cmd::NouveauDossier,
                Cmd::NouveauProjet,
            ],
            &[Cmd::OuvrirFichier, Cmd::OuvrirDossier],
            &[Cmd::Enregistrer, Cmd::EnregistrerTout, Cmd::GarderVersion],
            &[Cmd::Branches, Cmd::NouvelleBranche],
            &[Cmd::FermerOnglet, Cmd::FermerDossier, Cmd::Quitter],
        ],
    ),
    (
        "Modifier",
        &[
            &[Cmd::Annuler, Cmd::Retablir],
            &[Cmd::Chercher, Cmd::ChercherProjet],
            &[Cmd::MotSuivant, Cmd::MotsPareils],
            &[Cmd::Dupliquer, Cmd::Commenter, Cmd::Formater, Cmd::Renommer],
            &[Cmd::Completer, Cmd::Extraits, Cmd::Souffler],
        ],
    ),
    (
        "Affichage",
        &[
            &[Cmd::Cote, Cmd::Bas, Cmd::ModeSuivant],
            &[
                Cmd::Elements,
                Cmd::Git,
                Cmd::Plan,
                Cmd::Extensions,
                Cmd::Conversation,
            ],
            &[Cmd::Replier, Cmd::ToutReplier, Cmd::ToutDeplier],
            &[Cmd::Agrandir, Cmd::Reduire, Cmd::Themes],
        ],
    ),
    (
        "Aller",
        &[
            &[Cmd::Revenir, Cmd::Repartir],
            &[Cmd::Definition, Cmd::References],
            &[Cmd::AllerLigne, Cmd::ErreurSuivante],
            &[Cmd::OngletSuivant, Cmd::OngletPrecedent],
        ],
    ),
    (
        "Lancer",
        &[
            &[Cmd::Executer, Cmd::Deboguer, Cmd::Arreter],
            &[Cmd::PointArret, Cmd::PasSuivant, Cmd::Entrer, Cmd::Sortir],
            &[Cmd::Tester, Cmd::Verifier, Cmd::Bibliotheque],
            &[Cmd::Terminal, Cmd::NouveauTerminal],
            &[Cmd::Palette, Cmd::Raccourcis],
        ],
    ),
];

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Cote {
    Fichiers,
    /// Ce qui se pose sur un dessin, et sa structure.
    Elements,
    Recherche,
    Git,
    Plan,
    Debogueur,
    Extensions,
}

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Bas {
    Sortie,
    Problemes,
    Terminal,
}

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Mode {
    Code,
    Dessin,
    Deux,
}

/// Ce que veut dire un geste sur un élément de la fenêtre.
#[derive(Clone, PartialEq, Debug)]
pub enum Msg {
    Faire(Cmd),
    /// Ouvre un menu du haut, ou ferme celui qui l'est.
    Menu(Option<usize>),
    Entree(PathBuf, bool),
    NommerEntree,
    SupprimerEntree,
    Onglet(usize),
    FermerOnglet(usize),
    /// Ce qui arrive au texte d'un fichier, désigné par sa clé.
    Editeur(String),
    VoirCote(Cote),
    VoirBas(Bas),
    CacherBas,
    /// Taille d'un panneau, réglée à la souris.
    Largeur,
    Hauteur,
    Mode(Mode),
    Recharger(usize),
    Garder(usize),
    // Recherche dans le fichier.
    Mot,
    Neuf,
    Remplacer,
    RemplacerTout,
    FinirRecherche,
    MotProjet,
    MotMagasin,
    ChercherAuMagasin,
    PrendreAuMagasin(String),
    Trouve(usize),
    Aller(PathBuf, Place, usize),
    // Versions, avec Git.
    MessageDeVersion,
    Preparer(Vec<String>, bool),
    Differer(git::Change),
    Abandonner(git::Change),
    FermerDifference,
    CreerDepot,
    /// Une commande de Git, tapée dans un terminal : il sait demander un mot
    /// de passe.
    GitAuTerminal(&'static str),
    // Exécution.
    Sortie,
    /// Ce qui est tapé dans un terminal, désigné par sa clé.
    Terminal(String),
    VoirTerminal(usize),
    FermerTerminal(usize),
    ViderSortie,
    Clavier,
    Cadre(usize),
    Variable(Vec<usize>),
    // Ce qui est ouvert par-dessus.
    Champ,
    Choix(usize),
    Descendre(PathBuf),
    Accepter,
    Refuser,
    Renoncer,
    Proposition(usize),
    FermerAide,
    // Extensions, par le nom de leur dossier.
    InstallerExtension(String),
    ActualiserExtension(String),
    InstallerLogiciel(String),
    RetirerExtension(String),
    ChercherExtension,
    Ordre(String, usize),
    // Conversation avec l'assistant d'une extension.
    Causer(String),
    LargeurCauserie,
    Demande,
    Envoyer,
    SeTaire,
    NouvelleConversation,
    FermerCauserie,
    Permis(usize),
    /// Un fichier changé par l'assistant, à relire.
    Relire(usize),
    /// Le garder ou l'annuler ; tous, sans rang.
    Juger(Option<usize>, bool),
    Joindre,
    /// Un début de demande, à compléter.
    Amorce(&'static str),
    Copier(String),
    Inserer(String),
    Ouvrir(PathBuf),
    /// Un projet récent, à rouvrir.
    Rouvrir(PathBuf),
    // Dessin.
    LargeurReglages,
    Piece(Chemin),
    Palette(&'static str),
    Reglage(&'static str),
    Regler(&'static str, String),
    /// Largeur (vrai) ou hauteur de l'élément choisi : une taille, ou celle
    /// qu'il a en ce moment.
    Tailler(bool, Taille),
    Fixer(bool),
    MonterPiece(bool),
    RetirerPiece,
    /// Poser les éléments où l'on veut (vrai), ou à la suite.
    Placement(bool),
    /// Remettre à la suite les éléments du cadre choisi.
    Ranger,
    /// Montrer les actions que l'élément choisi peut recevoir.
    Proposer,
    Agir(usize),
    Effet(usize),
    OterEffet(usize),
    AjouterVue,
    // La fenêtre autour de la page.
    TitreDeFenetre,
    /// Sa largeur (vrai) ou sa hauteur.
    TailleDeFenetre(bool),
    ChoisirLogo,
    Logo(PathBuf),
    RetirerLogo,
}

#[derive(Clone, PartialEq, Debug)]
pub enum Saisie {
    Fichier(PathBuf, bool),
    Dossier(PathBuf),
    Projet(PathBuf),
    Nom(PathBuf),
    Ligne,
    Bibliotheque,
    Branche,
    Symbole(String),
    /// Ce que demande une commande d'extension.
    Question(String, usize),
}

/// Ce que propose une liste où l'on choisit en tapant.
#[derive(Clone, PartialEq, Debug)]
pub enum Liste {
    Commandes,
    Fichiers(Vec<PathBuf>),
    Branches(Vec<branches::Branche>),
    Themes(Vec<String>),
    Extraits(Vec<magasin::Extrait>),
}

#[derive(Clone, PartialEq, Debug)]
pub enum Dialogue {
    Saisie {
        quoi: Saisie,
        texte: String,
        erreur: String,
    },
    Choix {
        liste: Liste,
        texte: String,
        rang: usize,
    },
    Dossier {
        ici: PathBuf,
        texte: String,
        erreur: String,
        pour: Pour,
    },
    /// Une action à confirmer, avec la commande exacte qu'elle lancera.
    Promettre {
        titre: String,
        detail: String,
        commande: String,
        oui: String,
        quoi: Promesse,
    },
    Supprimer(PathBuf),
    Abandonner(git::Change),
    /// Des onglets ne sont pas enregistrés.
    ChangerDeBranche(branches::Branche),
    /// Fermer cet onglet perdrait ses changements.
    Fermer(usize),
    Quitter,
    Raccourcis,
}

/// Ce que l'on cherche en parcourant les dossiers.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Pour {
    Projet,
    Extension,
    /// L'image d'une fenêtre dessinée.
    Logo,
}

#[derive(Clone, Debug, PartialEq)]
pub struct Faute {
    pub place: Place,
    pub longueur: usize,
    pub message: String,
}

pub struct Onglet {
    /// Nom de son document dans le moteur.
    pub cle: String,
    pub chemin: PathBuf,
    pub texte: String,
    enregistre: String,
    crlf: bool,
    bom: bool,
    date: Option<SystemTime>,
    /// Le fichier a changé sur le disque, et ici aussi.
    pub conflit: bool,
    pub feron: bool,
    pub fautes: Vec<Faute>,
    /// Compte les changements : une réponse trop ancienne se reconnaît.
    version: usize,
    /// Le serveur de langage n'a pas encore ce texte.
    a_dire: bool,
    pub mode: Mode,
    pub dessin: Result<Dessin, Refus>,
    /// La fenêtre que le programme ouvre, et l'image de son logo.
    pub cadre: Option<Cadre>,
    pub logo: Option<(String, Option<Rc<Image>>)>,
    pub choisi: Chemin,
    /// Le texte que garde la dernière version, et les lignes qui en diffèrent.
    pub base: Option<String>,
    pub touchees: Vec<usize>,
    /// Réglage en cours de frappe, peut-être pas encore valable.
    pub frappe: Option<(String, String)>,
    /// Premières lignes des blocs repliés, pour la séance suivante.
    replies: Vec<usize>,
}

impl Onglet {
    pub fn modifie(&self) -> bool {
        self.texte != self.enregistre
    }

    pub fn nom(&self) -> String {
        nom_de(&self.chemin)
    }

    fn comparer_a_la_base(&mut self) {
        self.touchees = match &self.base {
            Some(b) => differences::touchees(b, &self.texte),
            None => Vec::new(),
        };
    }

    pub fn piece(&self) -> Option<&Piece> {
        self.dessin.as_ref().ok()?.racine.sous(&self.choisi)
    }
}

/// Windows ne distingue pas les majuscules d'un chemin.
fn meme(a: &Path, b: &Path) -> bool {
    a == b
        || cfg!(windows) && a.to_string_lossy().to_lowercase() == b.to_string_lossy().to_lowercase()
}

/// Vrai si le clavier va au dessin, ou à rien : ailleurs, « Suppr » n'a pas à
/// retirer l'élément choisi.
/// Le chemin d'une pièce tenue par la souris : « pièce 0/2 ».
fn chemin_lu(quoi: &str) -> Option<Chemin> {
    let suite = quoi.strip_prefix("pièce ")?.split('/');
    suite.map(|n| n.parse().ok()).collect()
}

fn dans_la_structure(m: &Moteur, e: &ecran::moteur::Element) -> bool {
    let mut ici = e.parent;
    while let Some(p) = ici.map(|i| &m.elements[i]) {
        if p.noeud.cle.as_deref() == Some("structure") {
            return true;
        }
        ici = p.parent;
    }
    false
}

fn dans_le_dessin(m: &Moteur) -> bool {
    let Some(vise) = m.focus else { return true };
    let mut ici = m.elements.iter().position(|e| e.id == vise);
    while let Some(e) = ici.map(|i| &m.elements[i]) {
        if matches!(e.noeud.cle.as_deref(), Some("dessin" | "elements")) {
            return true;
        }
        ici = e.parent;
    }
    false
}

pub fn nom_de(chemin: &Path) -> String {
    let nom = chemin.file_name().unwrap_or(chemin.as_os_str());
    nom.to_string_lossy().into_owned()
}

#[derive(Clone, Debug)]
pub struct Proposition {
    pub mot: String,
    pub sorte: usize,
    pub detail: String,
    pub aide: String,
}

/// Les suites possibles du mot sous le curseur.
pub struct Completion {
    /// Début du mot.
    debut: Place,
    tous: Vec<Proposition>,
    pub choix: Vec<Proposition>,
    pub rang: usize,
}

/// Recherche dans le fichier ouvert.
#[derive(Default)]
pub struct Cherche {
    pub mot: String,
    pub neuf: String,
    pub nombre: usize,
}

#[derive(Default)]
pub struct ChercheProjet {
    pub mot: String,
    pub trouves: Vec<Trouve>,
    flux: Option<Receiver<Vec<Trouve>>>,
}

/// Ce qui attend que la nouvelle description soit en place.
#[derive(PartialEq, Debug)]
enum Apres {
    Aller(String, Place, usize),
    /// Le même passage, sans prendre le clavier.
    Montrer(String, Place, usize),
    Viser(String),
    Champ(&'static str),
    Fin,
    FinDe(String),
    FinDuFil,
}

/// Une explication posée près du curseur.
pub struct Bulle {
    pub texte: String,
}

pub struct Ide {
    feron: PathBuf,
    /// Où retenir le dossier et les onglets d'une fois à l'autre.
    memoire: Option<PathBuf>,
    /// Le dossier ouvert ; sans dossier, celui où travaillent les commandes.
    pub dossier: PathBuf,
    pub ouvert: bool,
    /// Derniers projets ouverts, le plus récent d'abord.
    pub recents: Vec<PathBuf>,
    /// Ce qui attendait qu'un dossier soit choisi.
    pub apres_dossier: Option<Cmd>,
    pub entrees: Vec<Entree>,
    pub deplies: BTreeSet<PathBuf>,
    pub visee: Option<PathBuf>,
    pub onglets: Vec<Onglet>,
    pub actif: usize,
    numero: usize,
    pub cote: Option<Cote>,
    pub bas: Option<Bas>,
    /// Panneau de gauche à remontrer après un arrêt du débogueur.
    cote_avant: Option<Option<Cote>>,
    /// Tailles choisies à la souris.
    pub largeur: f32,
    pub hauteur: Option<f32>,
    pub largeur_reglages: f32,
    /// Dans le dessin, un élément reste où la souris le lâche.
    pub placement_libre: bool,
    /// Branche Git du dossier.
    pub branche: Option<String>,
    pub depot: git::Depot,
    pub difference: Option<git::Difference>,
    pub message_de_version: String,
    questions: Vec<Receiver<git::Reponse>>,
    git_regarde: bool,
    version_en_cours: bool,
    branche_en_cours: bool,
    tour: usize,
    pub theme: usize,
    pub taille: f32,
    pub fenetre: (f32, f32),
    /// Curseur de l'éditeur : sa place dans le texte, puis dans la fenêtre.
    pub place: Place,
    pub curseur: (f32, f32, f32),
    pub cherche: Option<Cherche>,
    pub projet: ChercheProjet,
    pub plan: Vec<(String, usize, usize, bool)>,
    pub completion: Option<Completion>,
    /// Menu du haut qui est ouvert.
    pub menu: Option<usize>,
    /// Endroits quittés, puis ceux dont on est revenu.
    quittes: Vec<(PathBuf, Place)>,
    revenus: Vec<(PathBuf, Place)>,
    pub bulle: Option<Bulle>,
    pub dialogue: Option<Dialogue>,
    pub message: String,
    pub sortie: String,
    pub terminaux: Vec<terminal::Fenetre>,
    /// Rang du terminal montré.
    pub terminal: usize,
    numero_de_terminal: usize,
    pub clavier: String,
    pub points: BTreeMap<PathBuf, BTreeSet<usize>>,
    pub seance: Option<Seance>,
    pub commande: Option<(Commande, String)>,
    /// Dossier à ouvrir quand la commande en cours aura réussi.
    ensuite: Option<PathBuf>,
    /// Dossier des extensions installées.
    greffes: Option<PathBuf>,
    pub magasin: magasin::Magasin,
    pub extensions: Vec<Extension>,
    /// Dossiers qui ne sont pas des extensions, et pourquoi.
    pub refusees: Vec<String>,
    /// Extensions dont le logiciel n'est pas installé.
    pub absents: Vec<String>,
    remplacement: Option<Remplacement>,
    /// Textes prêtés aux extensions ; vrai s'ils servent jusqu'à la fermeture.
    deposes: Vec<(extensions::Depose, bool)>,
    /// Élément du dessin dont la liste d'actions est ouverte.
    pub proposer: Option<Chemin>,
    pub causerie: Option<Conversation>,
    /// La suite du programme, proposée pendant la frappe.
    pub souffleur: Souffleur,
    pub causerie_visible: bool,
    pub largeur_causerie: f32,
    /// Première et dernière lignes choisies dans le code, à partir de 1.
    pub choisies: Option<(usize, usize)>,
    langage: Langage,
    apres: Vec<Apres>,
    messages: Vec<Option<Msg>>,
    controle: Instant,
    pub fini: bool,
}

impl Ide {
    /// Un IDE sur un dossier, ou sans dossier : `ici` est alors l'endroit où
    /// travaillent les commandes.
    pub fn nouveau(feron: PathBuf, dossier: PathBuf, memoire: Option<PathBuf>) -> Self {
        let mut ide = Self::sans_dossier(feron, PathBuf::new(), memoire);
        ide.changer_dossier(dossier);
        ide
    }

    pub fn sans_dossier(feron: PathBuf, ici: PathBuf, memoire: Option<PathBuf>) -> Self {
        let greffes = memoire.as_ref().map(|m| m.with_file_name("extensions"));
        let mut ide = Self {
            feron,
            memoire,
            dossier: ici,
            ouvert: false,
            recents: Vec::new(),
            apres_dossier: None,
            entrees: Vec::new(),
            deplies: BTreeSet::new(),
            visee: None,
            onglets: Vec::new(),
            actif: 0,
            numero: 0,
            cote: Some(Cote::Fichiers),
            bas: None,
            cote_avant: None,
            largeur: 260.0,
            hauteur: None,
            largeur_reglages: 300.0,
            placement_libre: true,
            branche: None,
            depot: git::Depot::Inconnu,
            difference: None,
            message_de_version: String::new(),
            questions: Vec::new(),
            git_regarde: false,
            version_en_cours: false,
            branche_en_cours: false,
            tour: 0,
            theme: SOMBRE,
            taille: 14.0,
            fenetre: (1280.0, 800.0),
            place: (0, 0),
            curseur: (0.0, 0.0, 20.0),
            cherche: None,
            projet: ChercheProjet::default(),
            plan: Vec::new(),
            completion: None,
            menu: None,
            quittes: Vec::new(),
            revenus: Vec::new(),
            bulle: None,
            dialogue: None,
            message: String::new(),
            terminaux: Vec::new(),
            terminal: 0,
            numero_de_terminal: 0,
            sortie: String::new(),
            clavier: String::new(),
            points: BTreeMap::new(),
            seance: None,
            commande: None,
            ensuite: None,
            greffes,
            magasin: Default::default(),
            extensions: Vec::new(),
            refusees: Vec::new(),
            absents: Vec::new(),
            remplacement: None,
            deposes: Vec::new(),
            proposer: None,
            causerie: None,
            souffleur: Souffleur::default(),
            causerie_visible: false,
            largeur_causerie: 380.0,
            choisies: None,
            langage: Langage::default(),
            apres: Vec::new(),
            messages: Vec::new(),
            controle: Instant::now(),
            fini: false,
        };
        ide.relire_les_extensions();
        ide
    }

    fn changer_dossier(&mut self, dossier: PathBuf) {
        let dossier = std::path::absolute(&dossier).unwrap_or(dossier);
        self.recents.retain(|r| !meme(r, &dossier));
        self.recents.insert(0, dossier.clone());
        self.recents.truncate(RECENTS);
        self.poser_le_dossier(dossier, true);
    }

    /// Revient à la page d'accueil, sans rien d'ouvert.
    fn fermer_le_dossier(&mut self, m: &mut Moteur) {
        if self.onglets.iter().any(Onglet::modifie) {
            return self.dire("Enregistrez d'abord les fichiers modifiés");
        }
        while !self.onglets.is_empty() {
            self.fermer(m, 0);
        }
        self.poser_le_dossier(lieu_par_defaut(), false);
        self.cote = Some(Cote::Fichiers);
        self.retenir();
    }

    fn poser_le_dossier(&mut self, dossier: PathBuf, ouvert: bool) {
        (self.dossier, self.ouvert) = (dossier, ouvert);
        self.deplies.clear();
        self.visee = None;
        self.depot = git::Depot::Inconnu;
        self.difference = None;
        self.questions.clear();
        (self.git_regarde, self.version_en_cours) = (false, false);
        self.branche_en_cours = false;
        self.projet = ChercheProjet::default();
        // Une conversation porte sur un projet : la suivante repart de rien.
        self.nouvelle_conversation();
        // Le serveur travaille depuis le dossier du projet.
        self.langage = Langage::default();
        for o in &mut self.onglets {
            o.a_dire = o.feron;
        }
        self.relire_le_dossier();
    }

    fn relire_le_dossier(&mut self) -> bool {
        let (neuves, branche) = match self.ouvert {
            true => (
                fichiers::arbre(&self.dossier, &self.deplies),
                fichiers::branche(&self.dossier),
            ),
            false => (Vec::new(), None),
        };
        let change = neuves != self.entrees || branche != self.branche;
        self.entrees = neuves;
        self.branche = branche;
        change
    }

    pub fn onglet(&self) -> Option<&Onglet> {
        self.onglets.get(self.actif)
    }

    /// Le code est visible, et pas seulement le dessin.
    pub fn code_visible(&self) -> bool {
        self.onglet().is_some_and(|o| o.mode != Mode::Dessin)
    }

    pub fn travaille(&self) -> bool {
        self.seance.is_some()
            || self.commande.is_some()
            || self.causerie.as_ref().is_some_and(Conversation::attend)
            || self.souffleur.travaille()
            || self.projet.flux.is_some()
            || self.magasin.attend()
            || !self.questions.is_empty()
            || self.langage.attend()
    }

    pub fn titre(&self) -> String {
        match self.onglet() {
            Some(o) => format!(
                "{}{} – Feron IDE",
                if o.modifie() { "● " } else { "" },
                o.nom()
            ),
            None if self.ouvert => format!("{} – Feron IDE", nom_de(&self.dossier)),
            None => "Feron IDE".into(),
        }
    }

    fn dire(&mut self, message: impl Into<String>) {
        self.message = message.into();
    }

    // ---------------------------------------------------------------- Onglets

    fn position(&self, chemin: &Path) -> Option<usize> {
        self.onglets.iter().position(|o| meme(&o.chemin, chemin))
    }

    /// Ouvre un fichier, ou montre son onglet. Vrai s'il est à l'écran.
    pub fn ouvrir(&mut self, m: &mut Moteur, chemin: &Path) -> bool {
        let chemin = std::path::absolute(chemin).unwrap_or(chemin.into());
        if let Some(i) = self.position(&chemin) {
            self.montrer_onglet(i);
            return true;
        }
        let lu = match fichiers::lire(&chemin) {
            Ok(lu) => lu,
            Err(raison) => {
                self.dire(raison);
                return false;
            }
        };
        self.numero += 1;
        let cle = format!("doc{}", self.numero);
        m.documents
            .insert(cle.clone(), Document::nouveau(&lu.texte));
        let feron = est_un_programme(&chemin);
        let dessine = lu.texte.starts_with("# Dessiné avec");
        self.onglets.push(Onglet {
            cle,
            feron,
            enregistre: lu.texte.clone(),
            dessin: Dessin::lire(&lu.texte),
            cadre: None,
            logo: None,
            texte: lu.texte,
            crlf: lu.crlf,
            bom: lu.bom,
            date: lu.date,
            conflit: false,
            fautes: Vec::new(),
            version: 0,
            a_dire: feron,
            mode: if feron && dessine {
                Mode::Dessin
            } else {
                Mode::Code
            },
            choisi: Vec::new(),
            frappe: None,
            base: None,
            touchees: Vec::new(),
            replies: Vec::new(),
            chemin,
        });
        self.relire_le_dessin(self.onglets.len() - 1);
        self.montrer_onglet(self.onglets.len() - 1);
        true
    }

    fn montrer_onglet(&mut self, i: usize) {
        self.actif = i.min(self.onglets.len().saturating_sub(1));
        self.completion = None;
        self.bulle = None;
        self.message.clear();
        self.plan.clear();
        self.difference = None;
        self.regarder_git();
        self.accorder_le_cote();
        if let Some(o) = self.onglets.get(self.actif) {
            self.visee = Some(o.chemin.clone());
            if o.mode != Mode::Dessin {
                self.apres.push(Apres::Viser(o.cle.clone()));
            }
        }
        self.demander_le_plan();
    }

    /// À côté d'un dessin, le panneau de gauche montre ce qui s'y pose ; à côté
    /// du code, les fichiers. Un autre panneau choisi exprès reste.
    fn accorder_le_cote(&mut self) {
        let dessine = self.onglet().is_some_and(|o| o.mode != Mode::Code);
        self.cote = match (self.cote, dessine) {
            (Some(Cote::Fichiers), true) => Some(Cote::Elements),
            (Some(Cote::Elements), false) => Some(Cote::Fichiers),
            (c, _) => c,
        };
    }

    /// Montre une place dans un fichier.
    pub fn aller(&mut self, m: &mut Moteur, chemin: &Path, place: Place, longueur: usize) {
        self.noter_l_endroit();
        self.viser(m, chemin, place, longueur);
    }

    fn endroit(&self) -> Option<(PathBuf, Place)> {
        Some((self.onglet()?.chemin.clone(), self.place))
    }

    /// Retient l'endroit que l'on quitte, pour pouvoir y revenir.
    fn noter_l_endroit(&mut self) {
        let Some(ici) = self.endroit() else { return };
        let meme = |p: &(PathBuf, Place)| p.0 == ici.0 && p.1 .0 == ici.1 .0;
        if !self.quittes.last().is_some_and(meme) {
            self.quittes.push(ici);
        }
        if self.quittes.len() > 100 {
            self.quittes.remove(0);
        }
        self.revenus.clear();
    }

    fn voyager(&mut self, m: &mut Moteur, arriere: bool) {
        let ici = self.endroit();
        loop {
            let pile = match arriere {
                true => &mut self.quittes,
                false => &mut self.revenus,
            };
            let Some((chemin, place)) = pile.pop() else {
                return self.dire("Il n'y a pas d'autre endroit où aller");
            };
            // Un fichier supprimé depuis, ou l'endroit où l'on est déjà.
            if !chemin.is_file()
                || ici
                    .as_ref()
                    .is_some_and(|i| i.0 == chemin && i.1 .0 == place.0)
            {
                continue;
            }
            match arriere {
                true => self.revenus.extend(ici),
                false => self.quittes.extend(ici),
            }
            return self.viser(m, &chemin, place, 0);
        }
    }

    fn viser(&mut self, m: &mut Moteur, chemin: &Path, place: Place, longueur: usize) {
        if !self.ouvrir(m, chemin) {
            return;
        }
        let o = &mut self.onglets[self.actif];
        if o.mode == Mode::Dessin {
            o.mode = Mode::Deux;
        }
        self.apres
            .push(Apres::Aller(o.cle.clone(), place, longueur));
    }

    fn fermer(&mut self, m: &mut Moteur, i: usize) {
        if i >= self.onglets.len() {
            return;
        }
        let o = self.onglets.remove(i);
        m.documents.remove(&o.cle);
        if o.feron {
            self.langage.fermer(&o.chemin);
        }
        if self.actif > i || self.actif >= self.onglets.len() {
            self.actif = self.actif.saturating_sub(1);
        }
        self.montrer_onglet(self.actif);
    }

    fn enregistrer(&mut self, i: usize) -> bool {
        let Some(o) = self.onglets.get_mut(i) else {
            return true;
        };
        // Un autre programme a pu écrire entre-temps.
        if fichiers::date(&o.chemin) != o.date && o.date.is_some() && !o.conflit {
            if let Ok(lu) = fichiers::lire(&o.chemin) {
                if lu.texte != o.enregistre && lu.texte != o.texte {
                    o.conflit = true;
                    self.dire("Ce fichier a changé sur le disque : choisissez la version à garder");
                    return false;
                }
            }
        }
        if o.conflit {
            self.dire("Choisissez d'abord la version à garder");
            return false;
        }
        match fichiers::ecrire(&o.chemin, &o.texte, o.crlf, o.bom) {
            Ok(date) => {
                o.date = date;
                o.enregistre.clone_from(&o.texte);
                if o.feron {
                    self.langage.enregistre(&o.chemin);
                }
                let nom = o.nom();
                self.dire(format!("« {nom} » est enregistré"));
                self.relire_le_dossier();
                self.regarder_git();
                true
            }
            Err(raison) => {
                self.dire(raison);
                false
            }
        }
    }

    fn enregistrer_tout(&mut self) -> bool {
        let modifies: Vec<usize> = (0..self.onglets.len())
            .filter(|i| self.onglets[*i].modifie())
            .collect();
        modifies.into_iter().all(|i| self.enregistrer(i))
    }

    /// Change un texte depuis l'IDE : le geste s'annule comme une frappe.
    fn ecrire(&mut self, m: &mut Moteur, i: usize, geste: impl FnOnce(&mut Document)) {
        let Some(o) = self.onglets.get(i) else { return };
        if let Some(texte) = m.modifier(&o.cle, geste) {
            self.texte_change(i, texte);
        }
    }

    fn texte_change(&mut self, i: usize, texte: String) {
        let o = &mut self.onglets[i];
        if let Some(points) = self.points.get_mut(&o.chemin) {
            suivre_les_points(points, &o.texte, &texte);
        }
        o.texte = texte;
        o.version += 1;
        o.a_dire = o.feron;
        o.frappe = None;
        o.comparer_a_la_base();
        if o.mode != Mode::Code {
            self.relire_le_dessin(i);
        }
        if let Some(c) = &mut self.cherche {
            c.nombre = Document::nouveau(&self.onglets[i].texte)
                .places(&c.mot)
                .len();
        }
    }

    fn relire_le_dessin(&mut self, i: usize) {
        let o = &mut self.onglets[i];
        o.dessin = Dessin::lire(&o.texte);
        o.cadre = Cadre::lire(&o.texte);
        let voulu = o.cadre.as_ref().and_then(|c| c.logo.clone());
        if o.logo.as_ref().map(|(nom, _)| nom) != voulu.as_ref() {
            // La même taille pour toutes : la barre du dessin est petite.
            let chez = o.chemin.parent().map(Path::to_path_buf).unwrap_or_default();
            let image = |nom: &str| {
                let lue = lire_une_image(&chez.join(nom)).ok()?.1;
                Some(Rc::new(lue.carree(64)))
            };
            o.logo = voulu.map(|nom| (nom.clone(), image(&nom)));
        }
        // L'élément choisi a pu disparaître.
        if let Ok(d) = &o.dessin {
            while d.racine.sous(&o.choisi).is_none() {
                o.choisi.pop();
            }
        }
    }

    // ----------------------------------------------------------------- Gestes

    /// Traite ce que la fenêtre transmet.
    pub fn recevoir(&mut self, m: &mut Moteur, s: Sortie) {
        let message = s
            .noeud
            .and_then(|i| self.messages.get(i).cloned().flatten());
        match (s.action, message) {
            (Action::Fermer, _) => self.demander_a_quitter(),
            (Action::Raccourci(nom), _) => self.raccourci(m, &nom),
            (action, Some(message)) => self.traiter(m, message, action, s.valeur),
            _ => {}
        }
        self.relever_le_curseur(m);
    }

    fn relever_le_curseur(&mut self, m: &Moteur) {
        self.choisies = None;
        let Some(o) = self.onglets.get(self.actif) else {
            return;
        };
        if let Some(d) = m.documents.get(&o.cle) {
            self.place = d.curseur;
            let (a, b) = d.choix();
            self.choisies = (a != b).then_some((a.0 + 1, b.0 + 1));
        }
        if let Some(p) = m.place_du_curseur(&o.cle) {
            self.curseur = p;
        }
    }

    fn demander_a_quitter(&mut self) {
        match self.onglets.iter().any(Onglet::modifie) {
            true => self.dialogue = Some(Dialogue::Quitter),
            false => self.quitter(),
        }
    }

    fn quitter(&mut self) {
        self.retenir();
        self.fini = true;
    }

    fn raccourci(&mut self, m: &mut Moteur, nom: &str) {
        if self.menu.take().is_some() && nom == "échap" {
            return;
        }
        if let Some(d) = &mut self.dialogue {
            if let Dialogue::Choix { rang, .. } = d {
                match nom {
                    "haut" => *rang = rang.saturating_sub(1),
                    "bas" => *rang += 1,
                    _ => {}
                }
                let nombre = self.choix().len();
                if let Some(Dialogue::Choix { rang, .. }) = &mut self.dialogue {
                    *rang = (*rang).min(nombre.saturating_sub(1));
                }
            }
            return;
        }
        if let Some(c) = &mut self.completion {
            let nombre = c.choix.len().max(1);
            match nom {
                "haut" => c.rang = (c.rang + nombre - 1) % nombre,
                "bas" => c.rang = (c.rang + 1) % nombre,
                "entrée" | "tab" => {
                    let rang = c.rang;
                    self.accepter(m, rang);
                }
                _ => self.completion = None,
            }
            if matches!(nom, "haut" | "bas" | "entrée" | "tab" | "échap") {
                return;
            }
        }
        if nom == "tab" {
            if self.accepter_la_suite(m) {
                self.revenir_au_code();
            }
            return;
        }
        if nom == "échap" {
            if self.suite_soufflee().is_some() {
                return self.souffleur.oublier();
            }
            if self.difference.take().is_some()
                || (self.bulle.take().is_none() && self.cherche.take().is_some())
            {
                self.revenir_au_code();
            }
            return;
        }
        if let Some(sens) = nom.strip_prefix("pousser ") {
            return self.pousser_piece(m, sens);
        }
        if nom == "suppr" {
            if self.onglet().is_some_and(|o| o.mode != Mode::Code) && dans_le_dessin(m) {
                self.retirer_piece(m);
            }
            return;
        }
        let commande = COMMANDES.iter().find(|(_, _, r)| *r == nom);
        if let Some((commande, ..)) = commande {
            self.faire(m, *commande);
        }
    }

    fn revenir_au_code(&mut self) {
        if let (Some(o), true) = (self.onglet(), self.code_visible()) {
            self.apres.push(Apres::Viser(o.cle.clone()));
        }
    }

    fn traiter(&mut self, m: &mut Moteur, message: Msg, action: Action, valeur: Valeur) {
        let ecrit = match &valeur {
            Valeur::Texte(t) => t.clone(),
            _ => String::new(),
        };
        self.menu = match message {
            Msg::Menu(i) if i != self.menu => i,
            _ => None,
        };
        if matches!(
            message,
            Msg::Onglet(_) | Msg::Ouvrir(_) | Msg::Entree(_, false)
        ) {
            self.noter_l_endroit();
        }
        match (message, action) {
            (Msg::Menu(_), _) => {}
            // Le message dit de quel fichier il vient : l'onglet montré a pu
            // changer entre la frappe et maintenant.
            (Msg::Editeur(cle), Action::Changement) => {
                self.bulle = None;
                let Some(i) = self.onglets.iter().position(|o| o.cle == cle) else {
                    return;
                };
                let texte = m.documents.get(&cle).map_or(ecrit, |d| d.texte());
                self.texte_change(i, texte);
                if i == self.actif {
                    self.apres_la_frappe(m);
                    self.souffler_apres_la_frappe(m);
                }
            }
            (Msg::Editeur(_), Action::Curseur) => {
                if let (Some(c), Some(o)) = (&self.completion, self.onglets.get(self.actif)) {
                    let ici = m.documents.get(&o.cle).map(|d| d.curseur);
                    if ici.is_none_or(|p| p.0 != c.debut.0 || p.1 < c.debut.1) {
                        self.completion = None;
                    }
                }
                self.bulle = None;
            }
            (Msg::Editeur(cle), Action::Marge) => {
                let montre = self.onglet().is_some_and(|o| o.cle == cle);
                if let (Valeur::Nombre(l), true) = (valeur, montre) {
                    self.changer_point(l as usize);
                }
            }
            (Msg::Mot, Action::Changement) => {
                if let Some(c) = &mut self.cherche {
                    c.mot = ecrit;
                }
                self.chercher(m, false, true);
            }
            (Msg::Mot, Action::Validation) => self.chercher(m, false, false),
            (Msg::Neuf, Action::Changement) => {
                if let Some(c) = &mut self.cherche {
                    c.neuf = ecrit;
                }
            }
            (Msg::Neuf, Action::Validation) => self.remplacer(m),
            (Msg::MotMagasin, Action::Changement) => self.magasin.mot = ecrit,
            (Msg::MotMagasin, Action::Validation) => self.chercher_au_magasin(),
            (Msg::MotProjet, Action::Changement) => {
                self.projet.mot = ecrit;
                self.projet.trouves.clear();
                self.projet.flux = match self.projet.mot.chars().count() {
                    0 | 1 => None,
                    _ if !self.ouvert => None,
                    _ => Some(fichiers::chercher(
                        self.dossier.clone(),
                        self.projet.mot.clone(),
                    )),
                };
            }
            (Msg::Largeur, Action::Changement) => {
                if let Valeur::Nombre(v) = valeur {
                    self.largeur = v;
                }
            }
            (Msg::LargeurCauserie, Action::Changement) => {
                if let Valeur::Nombre(v) = valeur {
                    self.largeur_causerie = v;
                }
            }
            (Msg::LargeurReglages, Action::Changement) => {
                if let Valeur::Nombre(v) = valeur {
                    self.largeur_reglages = v;
                }
            }
            (Msg::Demande, Action::Changement) => {
                if let Some(c) = &mut self.causerie {
                    c.saisie = ecrit;
                }
            }
            (Msg::Demande, Action::Validation) => self.envoyer(),
            (Msg::Hauteur, Action::Changement) => {
                if let Valeur::Nombre(v) = valeur {
                    self.hauteur = Some(v);
                }
            }
            (Msg::MessageDeVersion, Action::Changement) => self.message_de_version = ecrit,
            (Msg::MessageDeVersion, Action::Validation) => self.garder_une_version(),
            (Msg::Clavier, Action::Changement) => self.clavier = ecrit,
            (Msg::Clavier, Action::Validation) => self.repondre_au_programme(),
            (Msg::Sortie, Action::Curseur) => self.suivre_la_sortie(m, "sortie"),
            (Msg::Terminal(cle), Action::Curseur) => self.suivre_la_sortie(m, &cle),
            (Msg::Terminal(cle), Action::Changement) => {
                if let Some(t) = self.terminaux.iter().find(|t| t.cle == cle) {
                    t.taper(&ecrit);
                    self.apres.push(Apres::FinDe(cle));
                }
            }
            (Msg::Champ, Action::Changement) => self.ecrire_dans_le_dialogue(ecrit),
            (Msg::Champ, Action::Validation) => self.valider(m),
            (Msg::Reglage(option), Action::Changement) => self.regler_en_tapant(m, option, ecrit),
            (Msg::TitreDeFenetre, Action::Changement) => {
                self.regler_la_fenetre(m, "titre", Some(&ecrit));
            }
            (Msg::Effet(n), Action::Changement) => self.regler_l_effet(m, n, &ecrit),
            (Msg::Piece(chemin), Action::Depot(place)) => self.deposer(m, &chemin, &ecrit, place),
            (Msg::Piece(chemin), Action::Pose(x, y)) => {
                self.poser_librement(m, &chemin, &ecrit, (x, y));
            }
            (Msg::Piece(chemin), Action::Taille(l, h)) => {
                self.oublier_la_frappe();
                // Tiré par la gauche ou par le haut, l'élément change de place.
                let place = ecrit.split_once(' ');
                let place = place.and_then(|(x, y)| Some((x.parse().ok()?, y.parse().ok()?)));
                self.tailler(m, &chemin, (l, h), place);
            }
            (Msg::TailleDeFenetre(en_largeur), Action::Changement) => {
                self.tailler_la_fenetre(m, en_largeur, ecrit);
            }
            (Msg::Renoncer, _) => self.dialogue = None,
            (message, Action::Clic) => self.cliquer(m, message),
            _ => {}
        }
    }

    fn cliquer(&mut self, m: &mut Moteur, message: Msg) {
        match message {
            Msg::Faire(c) => self.faire(m, c),
            Msg::Entree(chemin, dossier) => {
                self.visee = Some(chemin.clone());
                match dossier {
                    true => {
                        if !self.deplies.remove(&chemin) {
                            self.deplies.insert(chemin);
                        }
                        self.relire_le_dossier();
                    }
                    false => drop(self.ouvrir(m, &chemin)),
                }
            }
            Msg::NommerEntree => {
                if let Some(c) = self.visee.clone() {
                    self.demander(Saisie::Nom(c.clone()), nom_de(&c));
                }
            }
            Msg::SupprimerEntree => self.dialogue = self.visee.clone().map(Dialogue::Supprimer),
            Msg::Onglet(i) => self.montrer_onglet(i),
            Msg::FermerOnglet(i) => self.demander_a_fermer(m, i),
            // Un second clic referme le panneau.
            Msg::VoirCote(c) if self.cote == Some(c) => self.cote = None,
            Msg::VoirCote(c) => self.voir_cote(c),
            Msg::VoirBas(Bas::Terminal) => self.voir_le_terminal(m),
            Msg::VoirTerminal(i) => {
                self.terminal = i;
                self.viser_le_terminal();
            }
            Msg::FermerTerminal(i) => self.fermer_le_terminal(i),
            Msg::VoirBas(b) => self.bas = Some(b),
            Msg::CacherBas => self.bas = None,
            Msg::Mode(mode) => self.changer_mode(mode),
            Msg::Recharger(i) => self.recharger(m, i),
            Msg::Garder(i) => {
                if let Some(o) = self.onglets.get_mut(i) {
                    o.conflit = false;
                    o.date = fichiers::date(&o.chemin);
                    // Le fichier n'a plus ce contenu : il reste à enregistrer.
                    if let Ok(lu) = fichiers::lire(&o.chemin) {
                        o.enregistre = lu.texte;
                    }
                }
            }
            Msg::Remplacer => self.remplacer(m),
            Msg::RemplacerTout => self.remplacer_tout(m),
            Msg::FinirRecherche => {
                self.cherche = None;
                self.revenir_au_code();
            }
            Msg::Trouve(i) => {
                if let Some(t) = self.projet.trouves.get(i).cloned() {
                    self.aller(m, &t.chemin, t.place, t.longueur);
                }
            }
            Msg::Aller(chemin, place, longueur) => self.aller(m, &chemin, place, longueur),
            Msg::ViderSortie => self.sortie.clear(),
            Msg::Preparer(chemins, oui) => self.preparer(chemins, oui),
            Msg::Differer(c) => self.voir_la_difference(c),
            Msg::Abandonner(c) => self.demander_a_abandonner(c),
            Msg::FermerDifference => {
                self.difference = None;
                self.revenir_au_code();
            }
            Msg::CreerDepot => self.creer_un_depot(),
            Msg::GitAuTerminal(ordre) => {
                self.nouveau_terminal(m);
                if let Some(t) = self.terminaux.last() {
                    t.taper(&format!("{ordre}\n"));
                }
            }
            Msg::Relire(i) => self.relire_une_retouche(i),
            Msg::Juger(i, garder) => self.juger(i, garder),
            Msg::Cadre(i) => self.voir_cadre(m, i),
            Msg::Variable(chemin) => {
                if let Some(s) = &mut self.seance {
                    s.deplier(&chemin);
                }
            }
            Msg::Choix(i) => {
                if let Some(Dialogue::Choix { rang, .. }) = &mut self.dialogue {
                    *rang = i;
                }
                self.valider(m);
            }
            Msg::Descendre(vers) => {
                let pour = match self.dialogue {
                    Some(Dialogue::Dossier { pour, .. }) => pour,
                    _ => Pour::Projet,
                };
                self.dialogue = Some(dialogue_de_dossier(vers, pour));
            }
            Msg::ChercherExtension => {
                self.dialogue = Some(dialogue_de_dossier(self.dossier.clone(), Pour::Extension))
            }
            Msg::ChercherAuMagasin => self.chercher_au_magasin(),
            Msg::PrendreAuMagasin(id) => self.prendre_au_magasin(&id),
            Msg::InstallerExtension(id) => self.installer_l_extension(&id),
            Msg::ActualiserExtension(id) => self.actualiser_l_extension(&id),
            Msg::InstallerLogiciel(id) => self.proposer_le_logiciel(&id),
            Msg::RetirerExtension(id) => self.proposer_de_retirer(&id),
            Msg::Ordre(id, n) => self.choisir_l_ordre(m, &id, n),
            Msg::Causer(id) => self.causer(Some(&id)),
            Msg::Envoyer => self.envoyer(),
            Msg::SeTaire => self.se_taire(),
            Msg::NouvelleConversation => self.nouvelle_conversation(),
            Msg::FermerCauserie => self.causerie_visible = false,
            Msg::Permis(n) => {
                if let Some(c) = &mut self.causerie {
                    c.mode = n;
                }
            }
            Msg::Joindre => {
                if let Some(c) = &mut self.causerie {
                    c.joindre = !c.joindre;
                }
            }
            Msg::Amorce(t) => {
                if let Some(c) = &mut self.causerie {
                    c.saisie = t.into();
                    self.apres.push(Apres::Champ("demande"));
                }
            }
            Msg::Copier(t) => {
                m.copie = Some(t);
                self.dire("Copié");
            }
            Msg::Inserer(t) => {
                self.ecrire(m, self.actif, |d| d.ecrire(&t));
                self.revenir_au_code();
            }
            Msg::Ouvrir(c) => drop(self.ouvrir(m, &c)),
            Msg::Accepter => self.valider(m),
            Msg::Refuser => self.refuser(m),
            Msg::Proposition(i) => self.accepter(m, i),
            Msg::FermerAide => self.bulle = None,
            Msg::Piece(chemin) => {
                if let Some(o) = self.onglets.get_mut(self.actif) {
                    o.choisi = chemin;
                    o.frappe = None;
                }
                self.montrer_le_code_du_choisi();
            }
            Msg::Placement(libre) => {
                self.placement_libre = libre;
                self.retenir();
            }
            Msg::Ranger => self.ranger_a_la_suite(m),
            Msg::Palette(genre) => self.ajouter_piece(m, genre),
            Msg::Regler(option, valeur) => self.regler(m, option, valeur),
            Msg::Tailler(en_largeur, t) => self.tailler_le_choisi(m, en_largeur, t),
            Msg::Fixer(en_largeur) => {
                let regle = |e: &&ecran::moteur::Element| e.noeud.redimensionnable.0;
                if let Some(r) = m.elements.iter().find(regle).map(|e| e.rect) {
                    let n = if en_largeur { r.l } else { r.h };
                    self.tailler_le_choisi(m, en_largeur, Taille::Points(n.round()));
                }
            }
            Msg::Rouvrir(dossier) => match dossier.is_dir() {
                true => {
                    self.changer_dossier(dossier);
                    self.cote = Some(Cote::Fichiers);
                    self.retenir();
                }
                false => {
                    self.recents.retain(|r| *r != dossier);
                    self.dire(format!("« {} » n'existe plus", dossier.display()));
                }
            },
            Msg::MonterPiece(haut) => self.monter_piece(m, haut),
            Msg::RetirerPiece => self.retirer_piece(m),
            Msg::Proposer => self.proposer = self.onglet().map(|o| o.choisi.clone()),
            Msg::Agir(n) => self.agir(m, n),
            Msg::OterEffet(n) => self.oter_l_effet(m, n),
            Msg::AjouterVue => self.ajouter_vue(m),
            Msg::ChoisirLogo => self.choisir_un_logo(),
            Msg::Logo(image) => self.mettre_le_logo(m, &image),
            Msg::RetirerLogo => {
                self.dialogue = None;
                self.regler_la_fenetre(m, "logo", None);
            }
            _ => {}
        }
    }

    fn voir_cote(&mut self, c: Cote) {
        self.cote = Some(c);
        match c {
            Cote::Recherche => self.apres.push(Apres::Champ("mot-projet")),
            Cote::Plan => self.demander_le_plan(),
            Cote::Git => self.regarder_git(),
            Cote::Extensions => drop(self.relire_les_extensions()),
            Cote::Fichiers | Cote::Elements | Cote::Debogueur => {}
        }
    }

    pub fn faire(&mut self, m: &mut Moteur, commande: Cmd) {
        self.completion = None;
        self.bulle = None;
        let range = matches!(
            commande,
            Cmd::NouveauFichier
                | Cmd::NouveauDessin
                | Cmd::NouveauDossier
                | Cmd::Tester
                | Cmd::Verifier
                | Cmd::Branches
                | Cmd::NouvelleBranche
        );
        // Sans dossier, demander d'abord lequel, puis reprendre.
        if range && !self.ouvert {
            self.apres_dossier = Some(commande);
            self.dialogue = Some(dialogue_de_dossier(self.dossier.clone(), Pour::Projet));
            return;
        }
        match commande {
            Cmd::NouveauFichier => self.demander(Saisie::Fichier(self.dossier_vise(), false), ""),
            Cmd::NouveauDessin => self.demander(Saisie::Fichier(self.dossier_vise(), true), ""),
            Cmd::Bibliotheque => self.demander(Saisie::Bibliotheque, ""),
            Cmd::NouveauDossier => self.demander(Saisie::Dossier(self.dossier_vise()), ""),
            Cmd::NouveauProjet => self.demander(Saisie::Projet(self.dossier.clone()), ""),
            Cmd::OuvrirFichier => {
                let fichiers = match self.ouvert {
                    true => fichiers::tous(&self.dossier, 20_000),
                    false => self.onglets.iter().map(|o| o.chemin.clone()).collect(),
                };
                self.dialogue = Some(Dialogue::Choix {
                    liste: Liste::Fichiers(fichiers),
                    texte: String::new(),
                    rang: 0,
                });
            }
            Cmd::Palette => {
                self.dialogue = Some(Dialogue::Choix {
                    liste: Liste::Commandes,
                    texte: String::new(),
                    rang: 0,
                })
            }
            Cmd::FermerDossier => self.fermer_le_dossier(m),
            Cmd::OuvrirDossier => {
                self.apres_dossier = None;
                self.dialogue = Some(dialogue_de_dossier(self.dossier.clone(), Pour::Projet));
            }
            Cmd::Raccourcis => self.dialogue = Some(Dialogue::Raccourcis),
            Cmd::Enregistrer => drop(self.enregistrer(self.actif)),
            Cmd::EnregistrerTout => drop(self.enregistrer_tout()),
            Cmd::FermerOnglet => self.demander_a_fermer(m, self.actif),
            Cmd::OngletSuivant | Cmd::OngletPrecedent if !self.onglets.is_empty() => {
                let n = self.onglets.len();
                let pas = if commande == Cmd::OngletSuivant {
                    1
                } else {
                    n - 1
                };
                self.montrer_onglet((self.actif + pas) % n);
            }
            Cmd::Annuler => self.ecrire(m, self.actif, |d| {
                d.annuler();
            }),
            Cmd::Retablir => self.ecrire(m, self.actif, |d| {
                d.retablir();
            }),
            Cmd::Chercher => self.ouvrir_la_recherche(m),
            Cmd::ChercherProjet => {
                if let Some(mot) = self.choix_du_code(m) {
                    self.traiter(m, Msg::MotProjet, Action::Changement, Valeur::Texte(mot));
                }
                self.voir_cote(Cote::Recherche);
            }
            Cmd::Suivant => self.chercher(m, false, false),
            Cmd::Precedent => self.chercher(m, true, false),
            Cmd::AllerLigne if self.code_visible() => self.demander(Saisie::Ligne, ""),
            Cmd::Commenter if self.code_visible() => {
                if self.onglets[self.actif].feron {
                    self.ecrire(m, self.actif, Document::commenter);
                }
            }
            Cmd::Dupliquer if self.code_visible() => {
                self.ecrire(m, self.actif, Document::dupliquer)
            }
            Cmd::Dupliquer => self.dupliquer_piece(m),
            Cmd::Revenir => self.voyager(m, true),
            Cmd::Repartir => self.voyager(m, false),
            Cmd::MotSuivant
            | Cmd::MotsPareils
            | Cmd::Replier
            | Cmd::ToutReplier
            | Cmd::ToutDeplier
                if self.code_visible() =>
            {
                let geste = match commande {
                    Cmd::MotSuivant => Document::choisir_le_suivant,
                    Cmd::Replier => Document::replier,
                    Cmd::ToutReplier => Document::tout_replier,
                    Cmd::ToutDeplier => Document::tout_deplier,
                    _ => Document::choisir_les_pareils,
                };
                if let Some(o) = self.onglets.get(self.actif) {
                    m.modifier(&o.cle, geste);
                }
            }
            Cmd::Formater | Cmd::Completer | Cmd::Aide | Cmd::Definition | Cmd::References => {
                if commande == Cmd::Completer {
                    self.souffleur.oublier();
                }
                self.interroger(commande);
            }
            Cmd::Renommer => {
                let mot = self.mot_sous_le_curseur(m);
                match mot.is_empty() || !self.onglet().is_some_and(|o| o.feron) {
                    true => self.dire("Placez d'abord le curseur sur un nom"),
                    false => self.demander(Saisie::Symbole(mot.clone()), mot),
                }
            }
            Cmd::ErreurSuivante => self.erreur_suivante(m),
            Cmd::Executer => self.executer(false),
            Cmd::Deboguer => match &mut self.seance {
                Some(s) if s.arrete => s.avancer("continue"),
                Some(_) => {}
                None => self.executer(true),
            },
            Cmd::PasSuivant | Cmd::Entrer | Cmd::Sortir => {
                let nom = match commande {
                    Cmd::PasSuivant => "next",
                    Cmd::Entrer => "stepIn",
                    _ => "stepOut",
                };
                match &mut self.seance {
                    Some(s) if s.arrete => s.avancer(nom),
                    Some(_) => {}
                    // Hors d'une séance, le premier pas la commence.
                    None => self.lancer_au_debut(),
                }
            }
            Cmd::Pause => {
                if let Some(s) = &mut self.seance {
                    s.pause();
                }
            }
            Cmd::Arreter => self.arreter(),
            Cmd::PointArret => self.changer_point(self.place.0),
            Cmd::Tester => self.commander(&["tester"], "Essais du projet"),
            Cmd::Verifier => self.commander(&["verifier"], "Vérification du projet"),
            Cmd::ModeSuivant => {
                let mode = self.onglet().map(|o| o.mode);
                self.changer_mode(match mode {
                    Some(Mode::Code) => Mode::Dessin,
                    Some(Mode::Dessin) => Mode::Deux,
                    _ => Mode::Code,
                });
            }
            Cmd::Cote => {
                self.cote = match self.cote {
                    Some(_) => None,
                    None => Some(Cote::Fichiers),
                }
            }
            Cmd::Bas => {
                self.bas = match self.bas {
                    Some(_) => None,
                    None => Some(Bas::Sortie),
                }
            }
            Cmd::Terminal if self.bas == Some(Bas::Terminal) => {
                self.bas = None;
                self.revenir_au_code();
            }
            Cmd::Terminal => self.voir_le_terminal(m),
            Cmd::NouveauTerminal => self.nouveau_terminal(m),
            Cmd::Git => self.voir_cote(Cote::Git),
            Cmd::GarderVersion if self.git_montre() => self.garder_une_version(),
            Cmd::GarderVersion => self.voir_cote(Cote::Git),
            Cmd::Branches => self.choisir_une_branche(),
            Cmd::NouvelleBranche => self.demander_une_branche(String::new(), String::new()),
            Cmd::Plan => self.voir_cote(Cote::Plan),
            Cmd::Elements => self.voir_cote(Cote::Elements),
            Cmd::Extensions => self.voir_cote(Cote::Extensions),
            Cmd::Conversation if self.causerie_visible => self.causerie_visible = false,
            Cmd::Conversation => self.causer(None),
            Cmd::Souffler => self.basculer_le_souffleur(),
            Cmd::Agrandir => self.taille = (self.taille + 1.0).min(28.0),
            Cmd::Reduire => self.taille = (self.taille - 1.0).max(10.0),
            Cmd::Theme => self.theme = (self.theme + 1) % self.habits().count(),
            Cmd::Themes => {
                let noms = self.habits().map(|t| t.nom.to_string()).collect();
                self.dialogue = Some(Dialogue::Choix {
                    liste: Liste::Themes(noms),
                    texte: String::new(),
                    rang: 0,
                });
            }
            Cmd::Extraits => match self.extraits_du_fichier() {
                x if x.is_empty() => self
                    .dire("Aucun extrait pour ce fichier. Le panneau des extensions en propose."),
                x => {
                    self.dialogue = Some(Dialogue::Choix {
                        liste: Liste::Extraits(x),
                        texte: String::new(),
                        rang: 0,
                    })
                }
            },
            Cmd::Quitter => self.demander_a_quitter(),
            _ => {}
        }
    }

    fn changer_mode(&mut self, mode: Mode) {
        let Some(o) = self.onglets.get_mut(self.actif).filter(|o| o.feron) else {
            return self.dire("Seul un programme Feron se dessine");
        };
        o.mode = mode;
        self.completion = None;
        self.accorder_le_cote();
        if mode != Mode::Code {
            self.relire_le_dessin(self.actif);
        }
        if mode != Mode::Dessin {
            self.revenir_au_code();
        }
        self.montrer_le_code_du_choisi();
    }

    /// À côté du dessin, le code montre l'élément choisi.
    fn montrer_le_code_du_choisi(&mut self) {
        let Some(o) = self.onglet().filter(|o| o.mode == Mode::Deux) else {
            return;
        };
        let Some(p) = o.piece() else { return };
        let avant = &o.texte[..p.debut];
        let ligne = avant.matches('\n').count();
        let colonne = avant.rsplit('\n').next().unwrap_or_default();
        let place = (ligne, colonne.chars().count());
        let longueur = p.modele.genre.chars().count();
        let geste = Apres::Montrer(o.cle.clone(), place, longueur);
        self.apres.push(geste);
    }

    // ------------------------------------------------------------- Recherche

    fn choix_du_code(&self, m: &Moteur) -> Option<String> {
        let d = m.documents.get(&self.onglet()?.cle)?;
        let (a, b) = d.choix();
        let mot = (a.0 == b.0).then(|| d.extrait(a, b))?;
        (!mot.is_empty()).then_some(mot)
    }

    fn mot_sous_le_curseur(&self, m: &Moteur) -> String {
        let d = self.onglet().and_then(|o| m.documents.get(&o.cle));
        let mot = d.map(|d| {
            let (a, b) = d.mot();
            d.extrait(a, b)
        });
        let nom = |c: char| c.is_alphanumeric() || c == '_';
        mot.filter(|t| t.chars().all(nom)).unwrap_or_default()
    }

    fn ouvrir_la_recherche(&mut self, m: &mut Moteur) {
        if !self.code_visible() {
            return;
        }
        let mot = self.choix_du_code(m);
        let c = self.cherche.get_or_insert_with(Cherche::default);
        if let Some(mot) = mot {
            c.mot = mot;
        }
        c.nombre = Document::nouveau(&self.onglets[self.actif].texte)
            .places(&c.mot)
            .len();
        self.apres.push(Apres::Champ("mot"));
    }

    /// `ici` : le mot change encore, le résultat reste au même endroit.
    fn chercher(&mut self, m: &mut Moteur, arriere: bool, ici: bool) {
        if self.cherche.is_none() {
            return self.ouvrir_la_recherche(m);
        }
        let (Some(c), Some(o)) = (&mut self.cherche, self.onglets.get(self.actif)) else {
            return;
        };
        let mot = c.mot.clone();
        c.nombre = m.documents.get(&o.cle).map_or(0, |d| d.places(&mot).len());
        m.modifier(&o.cle, |d| {
            if ici {
                let debut = d.choix().0;
                d.choisir(debut, debut);
            }
            d.chercher(&mot, arriere);
        });
    }

    fn remplacer(&mut self, m: &mut Moteur) {
        let Some(c) = &self.cherche else { return };
        let (mot, neuf) = (c.mot.clone(), c.neuf.clone());
        let choisi = self.choix_du_code(m);
        if choisi.is_some_and(|t| t.to_lowercase() == mot.to_lowercase()) {
            self.ecrire(m, self.actif, |d| d.ecrire(&neuf));
        }
        self.chercher(m, false, false);
    }

    fn remplacer_tout(&mut self, m: &mut Moteur) {
        let Some(c) = &self.cherche else { return };
        let (mot, neuf) = (c.mot.clone(), c.neuf.clone());
        let mut faits = 0;
        self.ecrire(m, self.actif, |d| faits = d.remplacer_tout(&mot, &neuf));
        self.dire(match faits {
            0 => "Rien à remplacer".into(),
            1 => "1 remplacement".into(),
            n => format!("{n} remplacements ; Ctrl+Z les annule tous"),
        });
    }

    fn erreur_suivante(&mut self, m: &mut Moteur) {
        let Some(o) = self.onglet() else { return };
        let suivante = o
            .fautes
            .iter()
            .find(|f| f.place > self.place)
            .or(o.fautes.first());
        match suivante.cloned() {
            Some(f) => {
                let chemin = o.chemin.clone();
                self.aller(m, &chemin, f.place, f.longueur);
                self.message = f.message;
            }
            None => self.dire("Aucune erreur dans ce fichier"),
        }
    }

    // ------------------------------------------------------------- Dialogues

    fn dossier_vise(&self) -> PathBuf {
        match &self.visee {
            Some(c) if c.is_dir() => c.clone(),
            Some(c) => c
                .parent()
                .filter(|p| p.starts_with(&self.dossier))
                .unwrap_or(&self.dossier)
                .into(),
            None => self.dossier.clone(),
        }
    }

    fn demander(&mut self, quoi: Saisie, texte: impl Into<String>) {
        self.dialogue = Some(Dialogue::Saisie {
            quoi,
            texte: texte.into(),
            erreur: String::new(),
        });
    }

    fn demander_a_fermer(&mut self, m: &mut Moteur, i: usize) {
        match self.onglets.get(i).is_some_and(Onglet::modifie) {
            true => self.dialogue = Some(Dialogue::Fermer(i)),
            false => self.fermer(m, i),
        }
    }

    fn ecrire_dans_le_dialogue(&mut self, ecrit: String) {
        match &mut self.dialogue {
            Some(Dialogue::Saisie { texte, erreur, .. }) => {
                *texte = ecrit;
                erreur.clear();
            }
            Some(Dialogue::Choix { liste, texte, rang }) => {
                *rang = 0;
                // Le signe > passe des fichiers aux commandes.
                match (ecrit.strip_prefix('>'), &liste) {
                    (Some(suite), Liste::Fichiers(_)) => {
                        *texte = suite.trim_start().into();
                        *liste = Liste::Commandes;
                    }
                    _ => *texte = ecrit,
                }
            }
            Some(Dialogue::Dossier {
                ici, texte, erreur, ..
            }) => {
                let vise = PathBuf::from(&ecrit);
                if vise.is_absolute() && vise.is_dir() {
                    *ici = vise;
                }
                *texte = ecrit;
                erreur.clear();
            }
            _ => {}
        }
    }

    /// Ce que montre la palette : le texte, puis son raccourci ou son dossier.
    pub fn choix(&self) -> Vec<(String, String, usize)> {
        let Some(Dialogue::Choix { liste, texte, .. }) = &self.dialogue else {
            return Vec::new();
        };
        let mots: Vec<String> = texte.split_whitespace().map(plat).collect();
        let convient = |t: &str| {
            let t = plat(t);
            mots.iter().all(|m| t.contains(m.as_str()))
        };
        let lignes: Vec<(String, String, usize)> = match liste {
            // Celles des extensions suivent celles de l'IDE.
            Liste::Commandes => COMMANDES
                .iter()
                .map(|(_, nom, raccourci)| (nom.to_string(), en_touches(raccourci)))
                .chain(self.ordres().map(|(_, _, nom)| (nom, String::new())))
                .enumerate()
                .map(|(i, (nom, raccourci))| (nom, raccourci, i))
                .filter(|l| convient(&l.0))
                .collect(),
            // Le rang qui suit la dernière branche en crée une.
            Liste::Branches(b) => {
                let rangees = b.iter().enumerate();
                let mut toutes: Vec<_> = rangees
                    .map(|(i, b)| (b.nom.clone(), b.detail(), i))
                    .filter(|l| convient(&l.0))
                    .collect();
                match branches::nom_de_branche(texte) {
                    _ if texte.trim().is_empty() => {
                        toutes.insert(0, ("Nouvelle branche…".into(), String::new(), b.len()))
                    }
                    Ok(nom) if b.iter().all(|b| b.nom != nom) => toutes.push((
                        format!("Créer la branche « {nom} »"),
                        String::new(),
                        b.len(),
                    )),
                    _ => {}
                }
                toutes
            }
            Liste::Themes(noms) => {
                let rangees = noms.iter().enumerate();
                rangees
                    .map(|(i, n)| (n.clone(), String::new(), i))
                    .filter(|l| convient(&l.0))
                    .collect()
            }
            Liste::Extraits(x) => {
                let rangees = x.iter().enumerate();
                let debut =
                    |x: &magasin::Extrait| x.texte.lines().next().unwrap_or("").trim().into();
                rangees
                    .map(|(i, x)| (x.nom.clone(), debut(x), i))
                    .filter(|l| convient(&l.0))
                    .collect()
            }
            Liste::Fichiers(f) => {
                let court = |c: &Path| {
                    c.strip_prefix(&self.dossier)
                        .unwrap_or(c)
                        .display()
                        .to_string()
                };
                let noms = f.iter().enumerate().map(|(i, c)| (nom_de(c), court(c), i));
                let mut tous: Vec<_> = noms.filter(|l| convient(&l.1)).collect();
                // Un nom qui commence par ce qui est écrit passe devant.
                tous.sort_by_cached_key(|l| {
                    let debut = mots
                        .first()
                        .is_some_and(|m| plat(&l.0).starts_with(m.as_str()));
                    (!debut, l.1.len())
                });
                tous
            }
        };
        lignes.into_iter().take(200).collect()
    }

    /// Les commandes des extensions : leur dossier, leur rang et leur nom.
    fn ordres(&self) -> impl Iterator<Item = (&str, usize, String)> {
        self.extensions.iter().flat_map(|e| {
            let noms = e.ordres.iter().enumerate();
            noms.map(|(n, o)| (e.id.as_str(), n, o.nom.clone()))
        })
    }

    fn valider(&mut self, m: &mut Moteur) {
        let choix = self.choix();
        match self.dialogue.take() {
            Some(Dialogue::Choix { liste, rang, texte }) => {
                let Some((_, _, i)) = choix.get(rang) else {
                    return;
                };
                match liste {
                    Liste::Fichiers(f) => drop(self.ouvrir(m, &f[*i])),
                    Liste::Themes(_) => self.theme = *i,
                    Liste::Extraits(x) => self.poser_un_extrait(m, &x[*i]),
                    Liste::Branches(b) => match b.get(*i) {
                        Some(b) => self.changer_de_branche(b.clone()),
                        None if texte.trim().is_empty() => self.faire(m, Cmd::NouvelleBranche),
                        None => {
                            if let Err(e) = self.nouvelle_branche(&texte) {
                                self.demander_une_branche(texte, e);
                            }
                        }
                    },
                    Liste::Commandes => match COMMANDES.get(*i) {
                        Some(c) => self.faire(m, c.0),
                        None => {
                            let ordre = self.ordres().nth(i - COMMANDES.len());
                            if let Some((id, n, _)) = ordre {
                                let id = id.to_string();
                                self.choisir_l_ordre(m, &id, n);
                            }
                        }
                    },
                }
            }
            Some(Dialogue::Saisie { quoi, texte, .. }) => {
                if let Err(erreur) = self.saisir(m, &quoi, texte.trim()) {
                    self.dialogue = Some(Dialogue::Saisie {
                        quoi,
                        texte,
                        erreur,
                    });
                }
            }
            Some(Dialogue::Promettre { quoi, .. }) => self.tenir(quoi),
            Some(Dialogue::Dossier {
                ici,
                texte,
                pour: Pour::Logo,
                ..
            }) => {
                let image = ici.join(texte.trim());
                self.dialogue = Some(dialogue_de_dossier(ici, Pour::Logo));
                self.mettre_le_logo(m, &image);
            }
            Some(Dialogue::Dossier {
                ici, texte, pour, ..
            }) => {
                let vise = PathBuf::from(texte.trim());
                match vise.is_absolute() && vise.is_dir() {
                    true if pour == Pour::Extension => {
                        if let Err(erreur) = self.proposer_le_dossier(&vise) {
                            self.dialogue = Some(Dialogue::Dossier {
                                ici,
                                texte,
                                erreur,
                                pour,
                            });
                        }
                    }
                    true => {
                        self.changer_dossier(vise);
                        self.cote = Some(Cote::Fichiers);
                        self.retenir();
                        if let Some(c) = self.apres_dossier.take() {
                            self.faire(m, c);
                        }
                    }
                    false => {
                        let erreur = "Ce dossier n'existe pas".into();
                        self.dialogue = Some(Dialogue::Dossier {
                            ici,
                            texte,
                            erreur,
                            pour,
                        });
                    }
                }
            }
            Some(Dialogue::Supprimer(chemin)) => self.supprimer(m, &chemin),
            Some(Dialogue::Abandonner(c)) => self.abandonner(m, &c),
            Some(Dialogue::ChangerDeBranche(b)) => {
                if self.enregistrer_tout() {
                    self.aller_sur(&b);
                }
            }
            Some(Dialogue::Fermer(i)) => {
                if self.enregistrer(i) {
                    self.fermer(m, i);
                }
            }
            Some(Dialogue::Quitter) => {
                let tout_est_garde = self.enregistrer_tout();
                if tout_est_garde {
                    self.quitter();
                }
            }
            _ => {}
        }
    }

    /// Le second choix d'une question : continuer sans enregistrer.
    fn refuser(&mut self, m: &mut Moteur) {
        match self.dialogue.take() {
            Some(Dialogue::Fermer(i)) => self.fermer(m, i),
            Some(Dialogue::Quitter) => self.quitter(),
            _ => {}
        }
    }

    fn supprimer(&mut self, m: &mut Moteur, chemin: &Path) {
        match windows::corbeille(chemin) {
            Ok(()) => {
                while let Some(i) = self
                    .onglets
                    .iter()
                    .position(|o| o.chemin.starts_with(chemin))
                {
                    self.fermer(m, i);
                }
                self.visee = None;
                self.dire(format!("« {} » est à la corbeille", nom_de(chemin)));
            }
            Err(raison) => self.dire(raison),
        }
        self.relire_le_dossier();
    }

    fn saisir(&mut self, m: &mut Moteur, quoi: &Saisie, texte: &str) -> Result<(), String> {
        match quoi {
            Saisie::Fichier(parent, dessin) => {
                fichiers::nom_valable(texte)?;
                let mut nom = texte.to_string();
                if *dessin && !est_un_programme(Path::new(&nom)) || !nom.contains('.') {
                    nom.push_str(".fe");
                }
                let chemin = parent.join(nom);
                let depart = if *dessin {
                    dessin::modele_de_fichier()
                } else {
                    String::new()
                };
                creer(&chemin, |c| {
                    use std::io::Write;
                    std::fs::File::create_new(c)?.write_all(depart.as_bytes())
                })?;
                self.deplies.insert(parent.clone());
                self.relire_le_dossier();
                self.ouvrir(m, &chemin);
            }
            Saisie::Dossier(parent) => {
                fichiers::nom_valable(texte)?;
                let chemin = parent.join(texte);
                creer(&chemin, |c| std::fs::create_dir(c))?;
                self.deplies.extend([parent.clone(), chemin.clone()]);
                self.visee = Some(chemin);
                self.relire_le_dossier();
            }
            Saisie::Projet(parent) => {
                fichiers::nom_valable(texte)?;
                let chemin = parent.join(texte);
                if chemin.exists() {
                    return Err(format!("« {texte} » existe déjà"));
                }
                if self.occupe() {
                    return Err("Arrêtez d'abord ce qui est en cours".into());
                }
                self.commander(&["nouveau", texte], "Nouveau projet");
                self.ensuite = Some(chemin);
            }
            Saisie::Nom(ancien) => {
                fichiers::nom_valable(texte)?;
                let neuf = ancien.with_file_name(texte);
                // Changer seulement les majuscules vise le même fichier.
                let meme = plat(&nom_de(ancien)) == plat(texte);
                if neuf.exists() && !meme {
                    return Err(format!("« {texte} » existe déjà"));
                }
                std::fs::rename(ancien, &neuf)
                    .map_err(|e| format!("impossible de renommer ({e})"))?;
                self.suivre_le_nom(ancien, &neuf);
            }
            Saisie::Ligne => {
                let ligne = texte.parse::<usize>().ok().filter(|l| *l > 0);
                let ligne = ligne.ok_or("écrivez un numéro de ligne")?;
                if let Some(o) = self.onglet() {
                    self.apres
                        .push(Apres::Aller(o.cle.clone(), (ligne - 1, 0), 0));
                }
            }
            Saisie::Bibliotheque => {
                // Le nom part dans un terminal : rien d'autre qu'un nom n'y passe.
                let permis = |c: char| c.is_ascii_alphanumeric() || " ._-[]=".contains(c);
                if texte.is_empty() || !texte.chars().all(permis) || texte.starts_with('-') {
                    return Err("écrivez un nom de bibliothèque, comme pandas".into());
                }
                self.nouveau_terminal(m);
                if let Some(t) = self.terminaux.last() {
                    let noms: Vec<String> =
                        texte.split_whitespace().map(|n| format!("'{n}'")).collect();
                    t.taper(&format!("feron installer {}\n", noms.join(" ")));
                }
            }
            Saisie::Branche => self.nouvelle_branche(texte)?,
            Saisie::Symbole(_) => self.demander_le_renommage(texte),
            Saisie::Question(id, n) => self.lancer_l_ordre(m, id, *n, texte)?,
        }
        Ok(())
    }

    /// Les onglets et les points d'arrêt suivent un fichier renommé.
    fn suivre_le_nom(&mut self, ancien: &Path, neuf: &Path) {
        let suivre = |c: &Path| {
            c.strip_prefix(ancien)
                .ok()
                .map(|reste| match reste.as_os_str().is_empty() {
                    true => neuf.to_path_buf(),
                    false => neuf.join(reste),
                })
        };
        for o in &mut self.onglets {
            if let Some(c) = suivre(&o.chemin) {
                if o.feron {
                    self.langage.fermer(&o.chemin);
                }
                o.feron = est_un_programme(&c);
                o.a_dire = o.feron;
                if !o.feron {
                    o.mode = Mode::Code;
                    o.fautes.clear();
                }
                o.chemin = c;
            }
        }
        let points = std::mem::take(&mut self.points);
        self.points = points
            .into_iter()
            .map(|(c, p)| (suivre(&c).unwrap_or(c), p))
            .collect();
        let deplies = std::mem::take(&mut self.deplies);
        self.deplies = deplies
            .into_iter()
            .map(|c| suivre(&c).unwrap_or(c))
            .collect();
        self.visee = Some(neuf.into());
        self.relire_le_dossier();
    }

    fn recharger(&mut self, m: &mut Moteur, i: usize) {
        let Some(o) = self.onglets.get_mut(i) else {
            return;
        };
        match fichiers::lire(&o.chemin) {
            Ok(lu) => {
                (o.crlf, o.bom, o.date, o.conflit) = (lu.crlf, lu.bom, lu.date, false);
                o.enregistre.clone_from(&lu.texte);
                self.ecrire(m, i, |d| d.recevoir(&lu.texte));
            }
            Err(raison) => self.dire(raison),
        }
    }

    // ---------------------------------------------------------------- Dessin

    /// Change le dessin, puis récrit la vue dans le programme.
    fn dessiner(
        &mut self,
        m: &mut Moteur,
        geste: impl FnOnce(&mut Dessin, &Chemin) -> Option<Chemin>,
    ) {
        let i = self.actif;
        let Some(o) = self.onglets.get(i) else { return };
        let Ok(d) = &o.dessin else { return };
        let mut d = d.clone();
        let Some(choisi) = geste(&mut d, &o.choisi) else {
            return;
        };
        let texte = d.poser(&o.texte);
        let frappe = o.frappe.clone();
        self.ecrire(m, i, |doc| doc.recevoir(&texte));
        let o = &mut self.onglets[i];
        o.choisi = choisi;
        o.frappe = frappe;
        self.relire_le_dessin(i);
        self.montrer_le_code_du_choisi();
    }

    /// Change le titre ou le logo de la fenêtre que le programme ouvre.
    fn regler_la_fenetre(&mut self, m: &mut Moteur, option: &str, valeur: Option<&str>) {
        let i = self.actif;
        let Some(o) = self.onglets.get(i) else { return };
        let Some(c) = Cadre::lire(&o.texte) else {
            return;
        };
        let texte = c.regler(&o.texte, option, valeur);
        self.ecrire(m, i, |doc| doc.recevoir(&texte));
        self.relire_le_dessin(i);
    }

    /// Change la largeur ou la hauteur de la fenêtre, pendant la frappe.
    fn tailler_la_fenetre(&mut self, m: &mut Moteur, en_largeur: bool, ecrit: String) {
        let option = if en_largeur { "largeur" } else { "hauteur" };
        let i = self.actif;
        let Some(o) = self.onglets.get(i) else { return };
        let lue = ecrit.trim().parse::<u32>().ok();
        let lue = lue.filter(|v| cadre::taille_permise(*v as f32));
        // Pas encore une taille possible : le programme garde l'ancienne.
        if let (Some(v), Some(c)) = (lue, Cadre::lire(&o.texte)) {
            let texte = c.ecrire(&o.texte, option, Some(v.to_string()));
            self.ecrire(m, i, |doc| doc.recevoir(&texte));
            self.relire_le_dessin(i);
        }
        self.onglets[i].frappe = Some((format!("fenêtre {option}"), ecrit));
    }

    fn choisir_un_logo(&mut self) {
        let Some(o) = self.onglet() else { return };
        if o.cadre.is_none() {
            return self.dire("Ce programme n'ouvre pas de fenêtre : il lui faut « lancer(vue) »");
        }
        let ici = o.chemin.parent().map(Path::to_path_buf);
        let ici = ici.unwrap_or_else(|| self.dossier.clone());
        self.dialogue = Some(dialogue_de_dossier(ici, Pour::Logo));
    }

    fn mettre_le_logo(&mut self, m: &mut Moteur, image: &Path) {
        let Some(chez) = self.onglet().and_then(|o| o.chemin.parent()) else {
            return;
        };
        let chez = chez.to_path_buf();
        let nom = match image.is_dir() {
            true => Err("Choisissez une image PNG".into()),
            false => lire_une_image(image).and_then(|(o, _)| cadre::a_cote(&chez, image, &o)),
        };
        match nom {
            Ok(nom) => {
                self.dialogue = None;
                // Le même fichier a pu changer depuis.
                self.onglets[self.actif].logo = None;
                self.regler_la_fenetre(m, "logo", Some(&nom));
                self.relire_le_dossier();
            }
            Err(raison) => {
                if let Some(Dialogue::Dossier { erreur, .. }) = &mut self.dialogue {
                    *erreur = raison;
                }
            }
        }
    }

    /// Un réglage tapé à moitié ne vaut plus quand un autre geste le change.
    fn oublier_la_frappe(&mut self) {
        if let Some(o) = self.onglets.get_mut(self.actif) {
            o.frappe = None;
        }
    }

    /// Donne sa largeur, sa hauteur ou les deux à un élément du dessin.
    /// `place` est celle qu'il prend, s'il est posé librement et en change.
    fn tailler(
        &mut self,
        m: &mut Moteur,
        chemin: &Chemin,
        (l, h): (Option<Taille>, Option<Taille>),
        place: Option<(f32, f32)>,
    ) {
        self.dessiner(m, |d, _| {
            let parent = chemin.split_last().and_then(|(_, p)| d.racine.sous(p));
            let parent = parent.map(|p| p.modele.genre);
            let p = d.racine.sous_mut(chemin)?;
            // Posé librement, il n'a plus de file à remplir.
            let parent = parent.filter(|_| !p.libre());
            if let Some((x, y)) = place.filter(|_| p.libre()) {
                p.situer(x, y);
            }
            if let Some(l) = l {
                p.tailler(true, l, parent);
            }
            if let Some(h) = h {
                p.tailler(false, h, parent);
            }
            Some(chemin.clone())
        });
    }

    fn tailler_le_choisi(&mut self, m: &mut Moteur, en_largeur: bool, t: Taille) {
        self.oublier_la_frappe();
        self.donner_une_taille(m, en_largeur, t);
    }

    fn donner_une_taille(&mut self, m: &mut Moteur, en_largeur: bool, t: Taille) {
        let Some(choisi) = self.onglet().map(|o| o.choisi.clone()) else {
            return;
        };
        match en_largeur {
            true => self.tailler(m, &choisi, (Some(t), None), None),
            false => self.tailler(m, &choisi, (None, Some(t)), None),
        }
    }

    /// Dans le cadre choisi, ou juste après l'élément choisi.
    fn ajouter_piece(&mut self, m: &mut Moteur, genre: &str) {
        let places = self.places(m);
        self.dessiner(m, |d, choisi| {
            let cadre = d.racine.sous(choisi)?.modele.cadre;
            let chez = match cadre {
                true => choisi.clone(),
                false => choisi.split_last()?.1.to_vec(),
            };
            // Là où tout est posé librement, il prend une place vide.
            if let Some(place) = d.place_libre(&chez, &places).filter(|_| genre != "Ressort") {
                return d.poser_ici(&chez, genre, place, &places);
            }
            let place = if cadre {
                ecran::depot::Place::Dans
            } else {
                ecran::depot::Place::Apres
            };
            let vers = d.racine.arrivee(choisi, place)?;
            d.poser_un_neuf(&vers, Piece::creer(genre)?, false)
        });
    }

    /// Ce qui est lâché vient de la palette (« nouveau Titre ») ou de la page
    /// (« pièce 0/2 »).
    fn deposer(&mut self, m: &mut Moteur, cible: &Chemin, quoi: &str, place: ecran::depot::Place) {
        let places = self.places(m);
        let libre = self.placement_libre;
        self.dessiner(m, |d, _| {
            let vers = d.racine.arrivee(cible, place)?;
            let chez = &vers[..vers.len() - 1];
            let place = d.place_libre(chez, &places).filter(|_| libre);
            if let Some(genre) = quoi.strip_prefix("nouveau ") {
                return match place.filter(|_| genre != "Ressort") {
                    Some(place) => d.poser_ici(chez, genre, place, &places),
                    None => d.poser_un_neuf(&vers, Piece::creer(genre)?, false),
                };
            }
            let de = chemin_lu(quoi)?;
            // Dans le même cadre, seul l'ordre change ; ailleurs, sa place
            // d'avant ne veut plus rien dire.
            let reste = libre && de[..de.len() - 1] == *chez;
            if libre && !reste {
                d.figer(&de[..de.len() - 1], &places, Some(&de), 0.0);
            }
            let mut p = d.racine.clone();
            let arrive = p.deplacer(&de, &vers);
            let pris = p.sous_mut(arrive.as_ref().unwrap_or(&de))?;
            match place {
                _ if reste => {}
                Some((x, y)) => pris.situer(x, y),
                None => pris.ranger(),
            }
            // Au même rang, il a pu seulement rentrer dans la file.
            if arrive.is_none() && p == d.racine {
                return None;
            }
            d.racine = p;
            Some(arrive.unwrap_or(de))
        });
    }

    /// Où sont les éléments de la page en ce moment.
    fn places(&self, m: &Moteur) -> Places {
        let mut places = Places::new();
        for (e, message) in m.elements.iter().zip(&self.messages) {
            let recoit = e.noeud.actions & ecran::arbre::DEPOT != 0;
            // La structure nomme les mêmes éléments, mais n'est pas la page.
            let page = recoit || e.noeud.deplacable.is_some();
            if let (Some(Msg::Piece(c)), true) = (message, page && !dans_la_structure(m, e)) {
                places.entry(c.clone()).or_insert(e.rect);
            }
        }
        places
    }

    /// Pose à cet endroit précis d'un cadre ce que la souris vient de lâcher.
    fn poser_librement(&mut self, m: &mut Moteur, cadre: &Chemin, quoi: &str, ici: (f32, f32)) {
        // Un ressort écarte ses voisins : il n'a de sens que parmi eux.
        let ressort = |d: &Dessin, c: &Chemin| {
            d.racine
                .sous(c)
                .is_some_and(|p| p.modele.genre == "Ressort")
        };
        let dessin = self.onglet().and_then(|o| o.dessin.as_ref().ok());
        let tenu = chemin_lu(quoi);
        if quoi == "nouveau Ressort"
            || dessin
                .zip(tenu.as_ref())
                .is_some_and(|(d, c)| ressort(d, c))
        {
            return self.deposer(m, cadre, quoi, ecran::depot::Place::Dans);
        }
        let places = self.places(m);
        self.oublier_la_frappe();
        self.dessiner(m, |d, _| match quoi.strip_prefix("nouveau ") {
            Some(genre) => d.poser_ici(cadre, genre, ici, &places),
            None => d.deplacer_ici(&tenu?, cadre, ici, &places),
        });
    }

    /// Les flèches poussent d'un point l'élément qui a le clavier, et de dix
    /// avec Maj.
    fn pousser_piece(&mut self, m: &mut Moteur, sens: &str) {
        let pas = if sens.starts_with("maj+") { 10.0 } else { 1.0 };
        let (dx, dy) = match sens.trim_start_matches("maj+") {
            "gauche" => (-pas, 0.0),
            "droite" => (pas, 0.0),
            "haut" => (0.0, -pas),
            _ => (0.0, pas),
        };
        let rang = m.elements.iter().position(|e| Some(e.id) == m.focus);
        let message = rang.and_then(|i| self.messages.get(i).cloned().flatten());
        let Some(Msg::Piece(chemin)) = message else {
            return;
        };
        self.oublier_la_frappe();
        self.dessiner(m, |d, _| {
            let p = d.racine.sous_mut(&chemin)?;
            p.pousser(dx, dy).then(|| chemin.clone())
        });
    }

    fn ranger_a_la_suite(&mut self, m: &mut Moteur) {
        let places = self.places(m);
        self.dessiner(m, |d, choisi| {
            d.ranger(choisi, &places)?;
            Some(choisi.clone())
        });
    }

    fn retirer_piece(&mut self, m: &mut Moteur) {
        self.dessiner(m, |d, choisi| {
            d.retirer(choisi)?;
            Some(choisi[..choisi.len() - 1].to_vec())
        });
    }

    fn dupliquer_piece(&mut self, m: &mut Moteur) {
        self.dessiner(m, |d, choisi| {
            let mut copie = d.racine.sous(choisi)?.clone();
            // Posée au même endroit, elle cacherait l'autre.
            copie.pousser(16.0, 16.0);
            let vers = d.racine.arrivee(choisi, ecran::depot::Place::Apres)?;
            d.poser_un_neuf(&vers, copie, true)
        });
    }

    fn monter_piece(&mut self, m: &mut Moteur, haut: bool) {
        self.dessiner(m, |d, choisi| {
            let mut vers = choisi.clone();
            let rang = vers.last_mut()?;
            *rang = if haut {
                rang.checked_sub(1)?
            } else {
                *rang + 2
            };
            d.racine.deplacer(choisi, &vers)
        });
    }

    /// Donne à l'élément choisi une des actions proposées.
    fn agir(&mut self, m: &mut Moteur, n: usize) {
        if let Some(o) = self.onglets.get_mut(self.actif) {
            o.frappe = None;
        }
        self.dessiner(m, |d, choisi| {
            let depuis = d.racine.sous(choisi)?;
            let choix = actions::propositions(&d.racine, depuis)
                .into_iter()
                .nth(n)?;
            d.agir(choisi, choix)?;
            Some(choisi.clone())
        });
        self.proposer = None;
        // À côté du dessin, le code montre ce qui vient de s'écrire.
        let Some(o) = self.onglet().filter(|o| o.mode == Mode::Deux) else {
            return;
        };
        let ligne = o.dessin.as_ref().ok().and_then(|d| {
            let nom = d.racine.sous(&o.choisi)?.nom();
            d.actions.as_ref().ok()?.ligne(&o.texte, &nom)
        });
        if let Some(l) = ligne {
            let cle = o.cle.clone();
            self.apres.push(Apres::Aller(cle, (l, 0), 0));
        }
    }

    fn oter_l_effet(&mut self, m: &mut Moteur, n: usize) {
        if let Some(o) = self.onglets.get_mut(self.actif) {
            o.frappe = None;
        }
        self.dessiner(m, |d, choisi| {
            let nom = d.racine.sous(choisi)?.nom();
            d.actions.as_mut().ok()?.oter(&nom, n);
            d.accorder();
            Some(choisi.clone())
        });
    }

    /// Change ce qu'une action écrit, ou de combien elle change une valeur.
    fn regler_l_effet(&mut self, m: &mut Moteur, n: usize, ecrit: &str) {
        if let Some(o) = self.onglets.get_mut(self.actif) {
            o.frappe = Some((format!("effet {n}"), ecrit.into()));
        }
        self.dessiner(m, |d, choisi| {
            let nom = d.racine.sous(choisi)?.nom();
            let nombre = ecrit.trim().replace(',', ".");
            match d.actions.as_mut().ok()?.effet_mut(&nom, n)? {
                Effet::Ecrire(_, bouts) => *bouts = actions::depuis_une_phrase(ecrit, &d.racine),
                Effet::Augmenter(_, v, _) | Effet::Diminuer(_, v, _) | Effet::Mettre(_, v)
                    if actions::est_un_nombre(&nombre) =>
                {
                    *v = nombre;
                }
                // Pas encore un nombre : le programme garde l'ancien.
                _ => return None,
            }
            Some(choisi.clone())
        });
    }

    fn regler_en_tapant(&mut self, m: &mut Moteur, option: &'static str, ecrit: String) {
        if let Some(o) = self.onglets.get_mut(self.actif) {
            o.frappe = Some((option.into(), ecrit.clone()));
        }
        self.regler(m, option, ecrit);
    }

    fn regler(&mut self, m: &mut Moteur, option: &'static str, ecrit: String) {
        if matches!(option, "largeur" | "hauteur") {
            // Pas encore une taille : le programme garde l'ancienne.
            if let Some(t) = taille_ecrite(&ecrit) {
                self.donner_une_taille(m, option == "largeur", t);
            }
            return;
        }
        let ecrite = match vue::nature(option) {
            vue::Nature::Texte => {
                let mut pris = false;
                self.dessiner(m, |d, choisi| {
                    if matches!(option, "écrit" | "nom") {
                        pris = !d.nommer(choisi, option, &ecrit);
                        return (!pris).then(|| choisi.clone());
                    }
                    let p = d.racine.sous_mut(choisi)?;
                    match ecrit.is_empty() {
                        true => p.regler(option, None),
                        false => p.regler_texte(option, &ecrit),
                    }
                    Some(choisi.clone())
                });
                if pris && !ecrit.trim().is_empty() {
                    self.dire(format!("Un autre élément s'appelle déjà « {ecrit} »"));
                }
                return;
            }
            vue::Nature::Nombre(min, max) => match ecrit.trim().replace(',', ".") {
                t if t.is_empty() => None,
                t => match t.parse::<f32>() {
                    Ok(n)
                        if (min..=max).contains(&n)
                            && !t.ends_with('.')
                            && !t.starts_with(['.', '+']) =>
                    {
                        Some(t)
                    }
                    // Pas encore un nombre : le programme garde l'ancien.
                    _ => return,
                },
            },
            vue::Nature::Parmi(_) if ecrit.is_empty() => None,
            vue::Nature::Parmi(_) => Some(format!("\"{ecrit}\"")),
            vue::Nature::Oui => (ecrit == "vrai").then_some(ecrit),
        };
        self.dessiner(m, |d, choisi| {
            d.racine.sous_mut(choisi)?.regler(option, ecrite);
            Some(choisi.clone())
        });
    }

    /// Donne une vue à un programme qui n'en a pas.
    fn ajouter_vue(&mut self, m: &mut Moteur) {
        let Some(o) = self.onglet() else { return };
        let neuf = match o.texte.trim() {
            "" => dessin::modele_de_fichier(),
            ecrit => {
                let vue = "fonction vue(valeurs, gestes):\n    renvoyer Colonne(espace=12, intérieur=24)\n";
                // Un programme qui n'ouvre pas encore de fenêtre ouvrira celle-ci.
                let sans_fenetre = !ecrit.contains("lancer");
                let fin = match sans_fenetre {
                    true => "\n\nsi __name__ == \"__main__\":\n    lancer(fonction(): vue({}, {}), titre=\"Aperçu\")\n",
                    false => "",
                };
                let entier = format!("{ecrit}\n\n\n{vue}{fin}");
                let poser = |t: &str| Some(Dessin::lire(t).ok()?.poser(t));
                let importe = "depuis écran importer ";
                let neuf = poser(&entier).and_then(|t| match sans_fenetre {
                    true => poser(&t.replacen(importe, &format!("{importe}lancer, "), 1)),
                    false => Some(t),
                });
                let Some(neuf) = neuf else { return };
                neuf
            }
        };
        self.ecrire(m, self.actif, |d| d.recevoir(&neuf));
        self.relire_le_dessin(self.actif);
    }

    // -------------------------------------------------------------- Exécution

    fn occupe(&self) -> bool {
        self.seance.is_some() || self.commande.is_some()
    }

    fn noter(&mut self, ecrit: &str) {
        self.sortie.push_str(&ecrit.replace("\r\n", "\n"));
        if self.sortie.len() > SORTIE_MAX {
            let trop = self.sortie.len() - SORTIE_MAX;
            let coupe = (trop..self.sortie.len()).find(|i| self.sortie.as_bytes()[*i] == b'\n');
            self.sortie.drain(..coupe.map_or(0, |i| i + 1));
        }
        self.apres.push(Apres::Fin);
    }

    fn preparer_la_sortie(&mut self, titre: &str) {
        self.sortie.clear();
        self.noter(&format!("› {titre}\n"));
        self.bas = Some(Bas::Sortie);
    }

    fn commander(&mut self, arguments: &[&str], titre: &str) {
        if self.occupe() {
            return self.dire("Arrêtez d'abord ce qui est en cours");
        }
        if !self.enregistrer_tout() {
            return;
        }
        self.preparer_la_sortie(titre);
        match Commande::lancer(&self.feron, arguments, &self.dossier) {
            Ok(c) => self.commande = Some((c, titre.into())),
            Err(e) => self.noter(&format!("Impossible de lancer Feron ({e})\n")),
        }
    }

    fn lancer_au_debut(&mut self) {
        self.executer(true);
        if let Some(s) = &mut self.seance {
            s.au_debut = true;
        }
    }

    fn executer(&mut self, deboguer: bool) {
        if self.occupe() {
            return self.dire("Un programme est en cours : Maj+F5 l'arrête");
        }
        let Some(programme) = self.onglet().filter(|o| o.feron).map(|o| o.chemin.clone()) else {
            return self.dire("Ouvrez d'abord un programme Feron");
        };
        // Le programme lit les fichiers sur le disque.
        if !self.enregistrer_tout() {
            return;
        }
        self.preparer_la_sortie(&format!(
            "{}{}",
            if deboguer { "débogage de " } else { "" },
            nom_de(&programme)
        ));
        match Seance::ouvrir(&self.feron, &programme, deboguer) {
            Ok(s) => self.seance = Some(s),
            Err(e) => self.noter(&format!("Impossible de lancer Feron ({e})\n")),
        }
    }

    fn arreter(&mut self) {
        if let Some((c, _)) = &mut self.commande {
            // Finie, mais un programme qu'elle a laissé retient sa sortie : on
            // ne l'attend plus.
            if !c.arreter() {
                self.commande = None;
                self.remplacement = None;
                self.noter("\n[Arrêté]\n");
            }
        }
        if let Some(s) = &mut self.seance {
            // Une seconde demande n'attend plus rien.
            if !s.terminer() {
                self.seance = None;
                self.noter("\n[Arrêté]\n");
            }
        }
    }

    fn repondre_au_programme(&mut self) {
        let ecrit = std::mem::take(&mut self.clavier);
        if let Some(s) = &mut self.seance {
            if s.arrete && ecrit.trim().is_empty() {
                return;
            }
            s.calculer(&ecrit);
            let marque = if s.arrete { "» " } else { "" };
            self.noter(&format!("{marque}{ecrit}\n"));
        }
    }

    fn changer_point(&mut self, ligne: usize) {
        let Some(o) = self.onglet().filter(|o| o.feron) else {
            return;
        };
        let chemin = o.chemin.clone();
        let points = self.points.entry(chemin.clone()).or_default();
        if !points.remove(&ligne) {
            points.insert(ligne);
        }
        if let Some(s) = &mut self.seance {
            s.placer(&chemin, points);
        }
    }

    /// Ligne où le programme est arrêté, dans ce fichier.
    pub fn arret_dans(&self, chemin: &Path) -> Option<usize> {
        let cadre = self.seance.as_ref()?.cadre_choisi()?;
        meme(cadre.chemin.as_deref()?, chemin).then_some(cadre.ligne)
    }

    fn voir_cadre(&mut self, m: &mut Moteur, i: usize) {
        let Some(s) = &mut self.seance else { return };
        s.choisir_cadre(i);
        if let Some((chemin, ligne)) = s
            .cadre_choisi()
            .and_then(|c| Some((c.chemin.clone()?, c.ligne)))
        {
            self.aller(m, &chemin, (ligne, 0), 0);
        }
    }

    /// Une erreur montrée dans la sortie mène à sa ligne.
    fn suivre_la_sortie(&mut self, m: &mut Moteur, cle: &str) {
        let Some(d) = m.documents.get(cle) else {
            return;
        };
        let (a, b) = d.choix();
        if a != b {
            return;
        }
        let Some((nom, place)) = lire_un_lien(&d.ligne(a.0)) else {
            return;
        };
        let voisin = self
            .onglet()
            .and_then(|o| o.chemin.parent())
            .map(|p| p.join(&nom));
        let chemin = [Some(self.dossier.join(&nom)), voisin]
            .into_iter()
            .flatten()
            .find(|c| c.is_file());
        if let Some(c) = chemin {
            self.aller(m, &c, place, 0);
        }
    }

    // ----------------------------------------------------------- Vie de l'IDE

    /// Relève ce que les autres programmes ont dit. Vrai s'il faut redécrire.
    pub fn vivre(&mut self, m: &mut Moteur) -> bool {
        let f = m.fenetre();
        let mut change = self.fenetre != (f.l, f.h);
        self.fenetre = (f.l, f.h);
        for o in &mut self.onglets {
            if let Some(d) = m.documents.get(&o.cle) {
                o.replies = d.lignes_repliees();
            }
        }
        change |= self.vivre_avec_le_langage(m);
        change |= self.vivre_avec_le_programme(m);
        change |= self.vivre_avec_l_assistant(m);
        change |= self.vivre_avec_le_souffleur(m);
        change |= self.vivre_avec_les_terminaux(m);
        change |= self.vivre_avec_git(m);
        change |= self.vivre_avec_le_magasin();
        if self.commande.is_none() {
            self.deposes.retain(|(_, dure)| *dure);
        }
        if let Some((c, titre)) = &mut self.commande {
            let (ecrit, code) = c.recevoir();
            if !ecrit.is_empty() || code.is_some() {
                change = true;
                let titre = titre.clone();
                if self.recevoir_le_remplacement(m, &ecrit, code) {
                    return true;
                }
                self.noter(&ecrit);
                if let Some(code) = code {
                    self.commande = None;
                    self.noter(&match code {
                        0 => format!("\n[{titre} : terminé]\n"),
                        c => format!("\n[{titre} : terminé, code {c}]\n"),
                    });
                    self.relire_le_dossier();
                    if let Some(vers) = self.ensuite.take().filter(|_| code == 0) {
                        let principal = vers.join("principal.fe");
                        self.changer_dossier(vers);
                        self.ouvrir(m, &principal);
                    }
                }
            }
        }
        while let Some(flux) = &self.projet.flux {
            match flux.try_recv() {
                Ok(t) => {
                    change |= !t.is_empty();
                    self.projet.trouves.extend(t);
                }
                Err(TryRecvError::Empty) => break,
                Err(TryRecvError::Disconnected) => {
                    self.projet.flux = None;
                    change = true;
                }
            }
        }
        if self.controle.elapsed() > Duration::from_millis(1500) {
            self.controle = Instant::now();
            change |= self.relire_le_dossier();
            change |= self.regarder_le_disque(m);
            // Sans panneau ouvert, un coup d'œil de temps en temps suffit.
            self.tour += 1;
            if self.git_montre() || self.tour % 5 == 1 {
                self.regarder_git();
            }
            // Un logiciel vient peut-être d'être installé.
            if self.cote == Some(Cote::Extensions) || self.causerie_visible {
                change |= self.relire_les_extensions();
            }
        }
        change
    }

    /// Un autre programme a pu changer un fichier ouvert.
    fn regarder_le_disque(&mut self, m: &mut Moteur) -> bool {
        let mut change = false;
        for i in 0..self.onglets.len() {
            let o = &mut self.onglets[i];
            let date = fichiers::date(&o.chemin);
            if o.conflit || date == o.date || date.is_none() {
                continue;
            }
            let Ok(lu) = fichiers::lire(&o.chemin) else {
                continue;
            };
            change = true;
            if lu.texte == o.enregistre {
                o.date = date;
            } else if o.modifie() && lu.texte != o.texte {
                o.conflit = true;
            } else {
                self.recharger(m, i);
            }
        }
        change
    }

    /// À appeler quand la nouvelle description est en place.
    pub fn appliquer(&mut self, m: &mut Moteur) {
        m.changer_theme(self.habit().clone());
        for geste in std::mem::take(&mut self.apres) {
            match geste {
                Apres::Aller(cle, place, longueur) => m.aller_a(&cle, place, longueur),
                Apres::Montrer(cle, place, l) => m.montrer_le_passage(&cle, place, l),
                Apres::Viser(cle) => m.viser_editeur(&cle),
                Apres::Fin => m.montrer_la_fin("sortie"),
                Apres::FinDe(cle) => m.montrer_la_fin(&cle),
                Apres::FinDuFil => m.defiler_a_la_fin("fil"),
                Apres::Champ(cle) => {
                    let vise = |e: &ecran::moteur::Element| {
                        e.noeud.genre == Genre::Champ && e.noeud.cle.as_deref() == Some(cle)
                    };
                    if let Some(i) = m.elements.iter().position(vise) {
                        m.donner_focus(i);
                    }
                }
            }
        }
        self.relever_le_curseur(m);
    }

    // --------------------------------------------------------------- Mémoire

    fn retenir(&self) {
        let Some(memoire) = &self.memoire else { return };
        let mut lignes = Vec::new();
        if self.ouvert {
            lignes.push(format!("dossier={}", self.dossier.display()));
        }
        let recents = self.recents.iter();
        lignes.extend(recents.map(|r| format!("recent={}", r.display())));
        lignes.extend([
            format!("theme={}", self.habit().nom),
            format!("taille={}", self.taille),
            format!("largeur={}", self.largeur),
            format!("largeur_conversation={}", self.largeur_causerie),
            format!("largeur_reglages={}", self.largeur_reglages),
        ]);
        if !self.placement_libre {
            lignes.push("placement=suite".into());
        }
        if self.causerie_visible {
            lignes.push("conversation=ouverte".into());
        }
        if self.souffleur.actif {
            lignes.push("complétion=oui".into());
        }
        lignes.extend(self.hauteur.map(|h| format!("hauteur={h}")));
        for o in &self.onglets {
            lignes.push(format!("fichier={}", o.chemin.display()));
            if !o.replies.is_empty() {
                let replies: Vec<String> = o.replies.iter().map(usize::to_string).collect();
                lignes.push(format!("plis={}", replies.join(",")));
            }
        }
        if let Some(o) = self.onglet() {
            lignes.push(format!("actif={}", o.chemin.display()));
        }
        // Perdre ce souvenir ne vaut pas d'empêcher de quitter.
        if let Some(parent) = memoire.parent() {
            let _ = std::fs::create_dir_all(parent);
        }
        let _ = std::fs::write(memoire, lignes.join("\n"));
    }

    /// Retrouve les réglages, et les onglets si le dossier est le même.
    fn retrouver(&mut self, m: &mut Moteur, souvenir: &str) {
        let lignes: Vec<(&str, &str)> =
            souvenir.lines().filter_map(|l| l.split_once('=')).collect();
        let lire = |nom: &str| lignes.iter().find(|(n, _)| *n == nom).map(|(_, v)| *v);
        if let Some(nom) = lire("theme") {
            self.porter(nom);
        }
        if let Some(t) = lire("taille").and_then(|t| t.parse::<f32>().ok()) {
            self.taille = t.clamp(10.0, 28.0);
        }
        let mesure = |nom: &str| lire(nom).and_then(|t| t.parse::<f32>().ok());
        if let Some(l) = mesure("largeur") {
            self.largeur = l.clamp(LARGEUR.0, LARGEUR.1);
        }
        if let Some(l) = mesure("largeur_conversation") {
            self.largeur_causerie = l.clamp(LARGEUR_CAUSERIE.0, LARGEUR_CAUSERIE.1);
        }
        if let Some(l) = mesure("largeur_reglages") {
            self.largeur_reglages = l.clamp(LARGEUR_REGLAGES.0, LARGEUR_REGLAGES.1);
        }
        self.placement_libre = lire("placement") != Some("suite");
        for (_, r) in lignes.iter().filter(|(n, _)| *n == "recent") {
            let r = PathBuf::from(r);
            if self.recents.len() < RECENTS && !self.recents.iter().any(|v| meme(v, &r)) {
                self.recents.push(r);
            }
        }
        if lire("conversation") == Some("ouverte") && self.peut_causer() {
            self.causer(None);
        }
        if lire("complétion") == Some("oui") {
            self.reprendre_le_souffleur();
        }
        self.hauteur = mesure("hauteur").filter(|h| *h >= HAUTEUR_MIN);
        if !self.ouvert || lire("dossier").map(Path::new) != Some(self.dossier.as_path()) {
            return;
        }
        let mut dernier = None;
        for (nom, valeur) in &lignes {
            match *nom {
                "fichier" => {
                    let chemin = Path::new(valeur);
                    let ouvert = chemin.is_file() && self.ouvrir(m, chemin);
                    dernier = ouvert.then_some(chemin);
                }
                // Les blocs repliés suivent le fichier auquel ils appartiennent.
                "plis" => {
                    let onglet = dernier.and_then(|c| self.position(c));
                    let cle = onglet.map(|i| &self.onglets[i].cle);
                    if let Some(d) = cle.and_then(|c| m.documents.get_mut(c)) {
                        d.replier_les_lignes(valeur.split(',').filter_map(|l| l.parse().ok()));
                    }
                }
                _ => {}
            }
        }
        if let Some(i) = lire("actif").and_then(|c| self.position(Path::new(c))) {
            self.montrer_onglet(i);
        }
        self.message.clear();
    }

    /// Après une frappe : proposer la suite d'un mot, ou se taire.
    fn apres_la_frappe(&mut self, m: &Moteur) {
        let Some(o) = self.onglets.get(self.actif).filter(|o| o.feron) else {
            return;
        };
        let Some(d) = m.documents.get(&o.cle) else {
            return;
        };
        let (l, c) = d.curseur;
        let avant: Vec<char> = d.ligne(l).chars().take(c).collect();
        let nom = |c: &char| c.is_alphanumeric() || *c == '_';
        let debut = c - avant.iter().rev().take_while(|c| nom(c)).count();
        let point = debut > 0
            && avant[debut - 1] == '.'
            && avant
                .get(debut.wrapping_sub(2))
                .is_some_and(|c| nom(c) || matches!(c, ')' | ']' | '"'));
        let ecrit = matches!(d.encre(), Some(Encre::Texte | Encre::Commentaire));
        let commence = avant.get(debut).is_some_and(|c| !c.is_ascii_digit());
        // Avec plusieurs curseurs, une suite choisie ne s'écrirait qu'à un seul.
        if ecrit || d.plusieurs() || !(commence || point && debut == c) {
            self.completion = None;
            // Une liste demandée pour un mot effacé depuis n'a plus d'objet.
            self.langage.ne_plus_completer();
            return;
        }
        let mot: String = avant[debut..].iter().collect();
        match &mut self.completion {
            Some(c) if c.debut == (l, debut) => {
                c.filtrer(&mot);
                if c.choix.is_empty() {
                    self.completion = None;
                }
            }
            _ => {
                self.completion = None;
                self.interroger(Cmd::Completer);
            }
        }
    }

    fn accepter(&mut self, m: &mut Moteur, rang: usize) {
        let Some(c) = self.completion.take() else {
            return;
        };
        let Some(p) = c.choix.get(rang) else { return };
        let debut = c.debut;
        let mot = p.mot.clone();
        self.ecrire(m, self.actif, |d| {
            let fin = d.curseur;
            d.choisir(debut, fin);
            d.ecrire(&mot);
        });
        self.revenir_au_code();
    }
}

impl Completion {
    fn filtrer(&mut self, mot: &str) {
        let cherche = plat(mot);
        let mut choix: Vec<(bool, bool, &Proposition)> = self
            .tous
            .iter()
            .filter_map(|p| {
                let nom = plat(&p.mot);
                nom.contains(&cherche)
                    .then(|| (!p.mot.starts_with(mot), !nom.starts_with(&cherche), p))
            })
            .collect();
        choix.sort_by(|a, b| {
            (a.1, a.0, a.2.mot.len(), &a.2.mot).cmp(&(b.1, b.0, b.2.mot.len(), &b.2.mot))
        });
        // Le mot est complet : Entrée doit passer à la ligne.
        let complet = choix.first().is_some_and(|c| c.2.mot == mot);
        self.choix = match complet {
            true => Vec::new(),
            false => choix.into_iter().map(|c| c.2.clone()).take(100).collect(),
        };
        self.rang = 0;
    }
}

/// Les lettres sans accent ni majuscule, pour comparer ce qui est tapé vite.
pub fn plat(t: &str) -> String {
    t.chars()
        .flat_map(char::to_lowercase)
        .map(|c| match c {
            'à' | 'â' | 'ä' => 'a',
            'é' | 'è' | 'ê' | 'ë' => 'e',
            'î' | 'ï' => 'i',
            'ô' | 'ö' => 'o',
            'ù' | 'û' | 'ü' => 'u',
            'ç' => 'c',
            c => c,
        })
        .collect()
}

/// « ctrl+maj+p » devient « Ctrl+Maj+P ».
pub fn en_touches(raccourci: &str) -> String {
    let mots = raccourci.split('+').map(|m| {
        let mut lettres = m.chars();
        lettres
            .next()
            .map_or(String::new(), |c| c.to_uppercase().chain(lettres).collect())
    });
    mots.collect::<Vec<_>>().join("+")
}

fn creer(chemin: &Path, faire: impl FnOnce(&Path) -> std::io::Result<()>) -> Result<(), String> {
    faire(chemin).map_err(|e| match e.kind() {
        std::io::ErrorKind::AlreadyExists => format!("« {} » existe déjà", nom_de(chemin)),
        _ => format!("impossible de créer « {} » ({e})", nom_de(chemin)),
    })
}

/// Une image PNG et ses octets.
fn lire_une_image(chemin: &Path) -> Result<(Vec<u8>, Image), String> {
    let octets = std::fs::read(chemin).map_err(|e| format!("Impossible de lire l'image ({e})"))?;
    let image = Image::lire(&octets).map_err(|e| format!("« {} » : {e}", nom_de(chemin)))?;
    Ok((octets, image))
}

fn dialogue_de_dossier(ici: PathBuf, pour: Pour) -> Dialogue {
    Dialogue::Dossier {
        texte: ici.display().to_string(),
        ici,
        erreur: String::new(),
        pour,
    }
}

/// Fichier et place d'une ligne comme « --> essai.fe, ligne 3, colonne 5 ».
fn lire_un_lien(ligne: &str) -> Option<(String, Place)> {
    let (_, suite) = ligne.split_once("--> ")?;
    let (nom, places) = suite.rsplit_once(", ligne ")?;
    let (l, c) = places.split_once(", colonne ").unwrap_or((places, "1"));
    let l: usize = l.trim().parse().ok()?;
    let c: usize = c.trim().parse().ok()?;
    Some((nom.into(), (l.checked_sub(1)?, c.saturating_sub(1))))
}

/// Les points d'arrêt restent devant la même instruction quand des lignes
/// arrivent ou partent plus haut.
fn suivre_les_points(points: &mut BTreeSet<usize>, avant: &str, apres: &str) {
    if points.is_empty() {
        return;
    }
    let (a, b): (Vec<&str>, Vec<&str>) = (avant.split('\n').collect(), apres.split('\n').collect());
    if a.len() == b.len() {
        return;
    }
    let debut = a.iter().zip(&b).take_while(|(x, y)| x == y).count();
    let reste = a.len().min(b.len()) - debut;
    let fin = a
        .iter()
        .rev()
        .zip(b.iter().rev())
        .take(reste)
        .take_while(|(x, y)| x == y)
        .count();
    *points = points
        .iter()
        .filter_map(|p| match *p {
            p if p < debut => Some(p),
            p if p >= a.len() - fin => Some(p + b.len() - a.len()),
            p if p < b.len() - fin => Some(p),
            // Sa ligne a disparu.
            _ => None,
        })
        .collect();
}

fn souvenir() -> Option<PathBuf> {
    Some(
        PathBuf::from(std::env::var_os("APPDATA")?)
            .join("Feron")
            .join("ide.txt"),
    )
}

/// Le dossier de la personne, du nom que lui donne chaque système.
fn chez_soi() -> Option<PathBuf> {
    let nom = if cfg!(windows) { "USERPROFILE" } else { "HOME" };
    std::env::var_os(nom).map(PathBuf::from)
}

/// Où travaillent les commandes, et où commence le choix d'un dossier, quand
/// aucun n'est ouvert.
fn lieu_par_defaut() -> PathBuf {
    let maison = chez_soi().unwrap_or_else(std::env::temp_dir);
    let documents = maison.join("Documents");
    if documents.is_dir() {
        documents
    } else {
        maison
    }
}

/// Un dossier qui n'est pas un projet : celui de la personne, son bureau, ses
/// téléchargements, un disque entier ou le système. L'IDE ne l'ouvre pas de
/// lui-même.
fn est_personnel(dossier: &Path, maison: Option<&Path>) -> bool {
    const LIEUX: [&str; 7] = [
        "",
        "Desktop",
        "Documents",
        "Downloads",
        "OneDrive",
        "OneDrive/Desktop",
        "OneDrive/Documents",
    ];
    let systeme = std::env::var_os("SystemRoot").map(PathBuf::from);
    dossier.parent().is_none()
        || systeme.is_some_and(|s| dossier.starts_with(s))
        || maison.is_some_and(|m| {
            LIEUX
                .iter()
                .map(|l| if l.is_empty() { m.into() } else { m.join(l) })
                .any(|l| meme(&l, dossier))
        })
}

/// Une taille comme on l'écrit dans un réglage : rien, « 120 » ou « 50% ».
fn taille_ecrite(t: &str) -> Option<Taille> {
    let t = t.trim().replace(',', ".");
    if t.is_empty() {
        return Some(Taille::Auto);
    }
    if t.ends_with('.') || t.starts_with(['.', '+']) {
        return None;
    }
    if let Some(p) = t.strip_suffix('%') {
        let p = p.trim().parse::<f32>().ok()?;
        return (1.0..=1000.0)
            .contains(&p)
            .then_some(Taille::Part(p / 100.0));
    }
    let n = t.parse::<f32>().ok()?;
    (0.0..=4000.0).contains(&n).then_some(Taille::Points(n))
}

/// Ouvre l'IDE sur un dossier, un fichier ou le dernier projet ; sinon sur la
/// page d'accueil, sans dossier.
pub fn commander(vise: Option<&str>) -> Result<(), String> {
    let feron = std::env::current_exe().map_err(|e| format!("Feron est introuvable ({e})"))?;
    let memoire = souvenir();
    let retenu = memoire
        .as_ref()
        .and_then(|c| std::fs::read_to_string(c).ok())
        .unwrap_or_default();
    let dernier = retenu
        .lines()
        .find_map(|l| l.strip_prefix("dossier="))
        .map(PathBuf::from);
    let ici = std::env::current_dir().map_err(|e| e.to_string())?;
    let vise = vise.map(|v| ici.join(v));
    if let Some(v) = vise.as_ref().filter(|v| !v.exists()) {
        return Err(format!("« {} » est introuvable", v.display()));
    }
    let maison = chez_soi();
    let projet = |d: &PathBuf| d.is_dir() && !est_personnel(d, maison.as_deref());
    let mut ide = match &vise {
        // Un fichier seul, sur le bureau par exemple, n'ouvre pas tout le bureau.
        Some(v) if v.is_file() => {
            let parent = v.parent().map_or(ici, Path::to_path_buf);
            match projet(&parent) {
                true => Ide::nouveau(feron, parent, memoire),
                false => Ide::sans_dossier(feron, parent, memoire),
            }
        }
        Some(v) => Ide::nouveau(feron, v.clone(), memoire),
        None => match dernier.filter(projet) {
            Some(d) => Ide::nouveau(feron, d, memoire),
            None => Ide::sans_dossier(feron, lieu_par_defaut(), memoire),
        },
    };
    let h = windows::ouvrir("Feron IDE", 1280.0, 800.0, THEMES[SOMBRE].clone())?;
    windows::changer_icone(
        h,
        include_bytes!("icone-32.png"),
        include_bytes!("icone-64.png"),
    );
    windows::avec(h, |m| {
        m.f12_libre = true;
        ide.retrouver(m, &retenu);
        if let Some(v) = vise.filter(|v| v.is_file()) {
            ide.ouvrir(m, &v);
        }
        ide.vivre(m);
    })?;
    let mut theme = None;
    let mut titre = String::new();
    let mut change = true;
    while !ide.fini {
        if change {
            let vue = ide.vue();
            windows::montrer(h, vue, &mut Vec::new())?;
            windows::avec(h, |m| ide.appliquer(m))?;
            if theme.as_ref() != Some(ide.habit()) {
                windows::changer_theme(h, ide.habit().clone())?;
                theme = Some(ide.habit().clone());
            }
            if ide.titre() != titre {
                titre = ide.titre();
                windows::changer_titre(h, &titre);
            }
        }
        let pause = match ide.terminal_montre() {
            // Chaque lettre tapée revient du programme : l'attente se verrait.
            Some(_) => 12.0,
            None if ide.travaille() => 30.0,
            None => 250.0,
        };
        let sorties = windows::attendre(Some(pause));
        change = !sorties.is_empty();
        windows::avec(h, |m| {
            for (_, s) in sorties {
                ide.recevoir(m, s);
            }
            change |= ide.vivre(m);
        })?;
    }
    windows::fermer(h);
    Ok(())
}
