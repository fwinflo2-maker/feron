//! Ce que montre la fenêtre. Chaque élément porte le message que son geste
//! envoie ; `Ide::vue` les range dans l'ordre où le moteur les numérote.

use super::actions::{en_phrase, propositions, Effet};
use super::conversation::{morceaux, Morceau, Propos};
use super::dessin::{Chemin, Piece};
use super::fichiers::contenu;
use super::git::{Change, Depot as DepotGit, Difference};
use super::relecture::Retouche;
use super::seance::Variable;
use super::*;
use ecran::arbre::{
    Aligner, Depot, Repartir, CHANGEMENT, CLIC, CURSEUR, DEPOT, FERMETURE, MARGE, VALIDATION,
};
use ecran::editeur::Editeur;
use ecran::{Noeud, Style, Taille};
use std::rc::Rc;

pub struct V {
    n: Noeud,
    msg: Option<Msg>,
    enfants: Vec<V>,
}

impl V {
    fn nouveau(genre: Genre, enfants: Vec<V>) -> Self {
        Self {
            n: Noeud::nouveau(genre),
            msg: None,
            enfants,
        }
    }

    fn s(mut self, regler: impl FnOnce(&mut Style)) -> Self {
        self.n = self.n.style(regler);
        self
    }

    fn sur(mut self, msg: Msg, actions: u8) -> Self {
        self.msg = Some(msg);
        self.n.actions |= actions;
        self
    }

    fn cle(mut self, cle: impl Into<String>) -> Self {
        self.n.cle = Some(cle.into());
        self
    }

    fn nom(mut self, nom: impl Into<String>) -> Self {
        self.n.nom = nom.into();
        self
    }

    fn si(self, oui: bool, faire: impl FnOnce(Self) -> Self) -> Self {
        if oui {
            faire(self)
        } else {
            self
        }
    }

    fn icone(mut self, nom: &'static str) -> Self {
        self.n.icone = Some(nom);
        self
    }

    fn grandir(self) -> Self {
        self.s(|s| s.grandir = 1.0)
    }

    fn poser(self, messages: &mut Vec<Option<Msg>>) -> Noeud {
        messages.push(self.msg);
        let enfants = self
            .enfants
            .into_iter()
            .map(|e| e.poser(messages))
            .collect();
        self.n.avec(enfants)
    }
}

fn colonne(enfants: Vec<V>) -> V {
    V::nouveau(Genre::Colonne, enfants)
}

fn ligne(enfants: Vec<V>) -> V {
    V::nouveau(Genre::Ligne, enfants).s(|s| s.aligner = Some(Aligner::Centre))
}

fn texte(t: impl AsRef<str>) -> V {
    V {
        n: Noeud::texte(t.as_ref()),
        msg: None,
        enfants: Vec::new(),
    }
    .s(|s| s.taille = Some(13.0))
}

fn petit(t: impl AsRef<str>) -> V {
    texte(t).s(|s| (s.taille, s.couleur) = (Some(12.0), Some("discret".into())))
}

fn court(t: impl AsRef<str>) -> V {
    texte(t).s(|s| s.abreger = true)
}

fn bouton(t: &str, msg: Msg) -> V {
    V {
        n: Noeud::bouton(t),
        msg: None,
        enfants: Vec::new(),
    }
    .sur(msg, CLIC)
    .s(|s| (s.taille, s.hauteur, s.rayon) = (Some(13.0), Taille::Points(30.0), Some(6.0)))
}

fn variante(mut v: V, nom: &str) -> V {
    v.n.variante = nom.into();
    v
}

/// Largeur d'un nom de menu, la même pour tous : le menu s'ouvre dessous.
const LARGEUR_MENU: f32 = 68.0;

fn discret(t: &str, msg: Msg) -> V {
    variante(bouton(t, msg), "discret")
}

/// Le nom d'une commande et son raccourci.
fn nom_de_commande(c: Cmd) -> String {
    let (_, nom, raccourci) = COMMANDES
        .iter()
        .find(|(x, ..)| *x == c)
        .copied()
        .unwrap_or((c, "", ""));
    match raccourci {
        "" => nom.to_string(),
        r => format!("{nom} ({})", en_touches(r)),
    }
}

/// Une icône seule, de ce côté ; ce qu'elle dit est toujours écrit ailleurs.
fn icone(nom: &'static str, cote: f32, couleur: &str) -> V {
    let mut v = texte("").icone(nom).s(|s| {
        s.taille = Some(cote / 1.24);
        s.couleur = Some(couleur.into());
    });
    v.n.muet = true;
    v
}

/// Un bouton réduit à son icône. Le moteur montre son nom sous la souris.
fn outil(dessin: &'static str, nom: impl Into<String>, msg: Msg) -> V {
    discret("", msg).icone(dessin).nom(nom).s(|s| {
        (s.largeur, s.hauteur) = (Taille::Points(28.0), Taille::Points(26.0));
        (s.rayon, s.couleur) = (Some(5.0), Some("discret".into()));
    })
}

/// Un outil qui porte aussi son nom ; son message reste à donner.
fn outil_nomme(dessin: &'static str, nom: &str) -> V {
    let mut v = V::nouveau(Genre::Bouton, Vec::new());
    v.n.texte = nom.into();
    variante(v, "discret").icone(dessin).s(|s| {
        (s.hauteur, s.taille) = (Taille::Points(26.0), Some(12.0));
        (s.rayon, s.couleur) = (Some(5.0), Some("discret".into()));
    })
}

fn outil_de(dessin: &'static str, c: Cmd) -> V {
    outil(dessin, nom_de_commande(c), Msg::Faire(c))
}

/// Un outil dont l'effet est visible en ce moment.
fn allume(v: V, oui: bool) -> V {
    v.si(oui, |v| {
        v.s(|s| (s.fond, s.couleur) = (Some("relief".into()), Some("texte".into())))
    })
}

fn ressort() -> V {
    colonne(Vec::new()).grandir()
}

/// Un trait debout, entre deux groupes ou deux zones.
fn filet(hauteur: Option<f32>) -> V {
    separateur().s(|s| {
        s.largeur = Taille::Points(1.0);
        s.hauteur = hauteur.map_or(Taille::Auto, Taille::Points);
    })
}

/// Une touche du clavier, dessinée comme telle.
fn touche(t: &str) -> V {
    petit(t).s(|s| {
        (s.taille, s.bordure, s.rayon) = (Some(11.0), true, Some(4.0));
        s.interieur = [1.0, 6.0, 1.0, 6.0];
    })
}

/// Le titre d'une partie de panneau.
fn titre_de_partie(t: &str) -> V {
    court(t).s(|s| {
        (s.taille, s.gras, s.couleur) = (Some(12.0), true, Some("discret".into()));
        s.interieur = [10.0, 10.0, 4.0, 10.0];
    })
}

/// Un trait de couleur sous ou sur ce qui est choisi ; sinon, sa place vide.
fn repere(choisi: bool) -> V {
    colonne(Vec::new()).s(|s| {
        s.hauteur = Taille::Points(2.0);
        s.rayon = Some(0.0);
        s.fond = choisi.then(|| "accent".into());
    })
}

/// Un trait que l'on tire pour régler la taille d'un panneau.
fn poignee(nom: &str, msg: Msg, valeur: f32, bornes: (f32, f32)) -> V {
    let mut v = separateur().sur(msg, CHANGEMENT).nom(nom).cle(nom);
    (v.n.valeur, v.n.bornes) = (Valeur::Nombre(valeur), bornes);
    v
}

fn signe_de_fichier(nom: &str) -> V {
    if est_un_programme(Path::new(nom)) {
        return icone("feron", 15.0, "texte");
    }
    let (dessin, _, couleur) = sorte_de_fichier(nom);
    icone(dessin, 15.0, couleur)
}

/// L'icône d'un fichier, ce qu'il contient et sa couleur.
fn sorte_de_fichier(nom: &str) -> (&'static str, &'static str, &'static str) {
    let fin = nom.rsplit('.').next().unwrap_or("").to_lowercase();
    match fin.as_str() {
        "json" => ("données", "JSON", "alerte"),
        "toml" => ("données", "TOML", "alerte"),
        "yaml" | "yml" => ("données", "YAML", "alerte"),
        "csv" | "tsv" => ("tableau", "Tableau", "succès"),
        "xlsx" | "xls" | "ods" => ("tableau", "Classeur", "succès"),
        "db" | "sqlite" => ("tableau", "Base de données", "succès"),
        "png" | "jpg" | "jpeg" | "gif" | "webp" | "ico" | "bmp" | "svg" => {
            ("image", "Image", "info")
        }
        "py" => ("code", "Python", "info"),
        "js" | "ts" => ("code", "JavaScript", "alerte"),
        "rs" => ("code", "Rust", "danger"),
        "html" | "css" | "xml" => ("code", "Page web", "accent"),
        "sql" => ("code", "SQL", "succès"),
        "ps1" | "bat" | "cmd" | "sh" => ("commandes", "Commandes", "discret"),
        "md" => ("document", "Markdown", "info"),
        _ => ("document", "Texte", "discret"),
    }
}

fn marge(l: f32) -> V {
    colonne(Vec::new()).s(|s| s.largeur = Taille::Points(l))
}

/// Le signe d'une ligne qui s'ouvre, ou sa place.
fn signe_d_ouverture(oui: bool, ouvert: bool) -> V {
    match (oui, ouvert) {
        (false, _) => marge(12.0),
        (_, true) => icone("déplié", 12.0, "discret"),
        (_, false) => icone("plié", 12.0, "discret"),
    }
}

fn champ(nom: &str, valeur: &str, indication: &str, msg: Msg) -> V {
    let mut v = V::nouveau(Genre::Champ, Vec::new())
        .sur(msg, CHANGEMENT | VALIDATION)
        .nom(nom);
    v.n.valeur = Valeur::Texte(valeur.into());
    v.n.indication = indication.into();
    v.s(|s| (s.taille, s.hauteur, s.rayon) = (Some(13.0), Taille::Points(30.0), Some(6.0)))
}

fn separateur() -> V {
    V::nouveau(Genre::Separateur, Vec::new())
}

/// Prend la place restante et défile.
fn defilant(enfants: Vec<V>) -> V {
    colonne(enfants).s(|s| (s.defiler, s.grandir, s.hauteur) = (true, 1.0, Taille::Points(0.0)))
}

/// Une ligne de liste que l'on peut cliquer.
fn rang(enfants: Vec<V>, msg: Msg, nom: &str, choisi: bool) -> V {
    ligne(enfants)
        .sur(msg, CLIC)
        .nom(nom)
        .s(|s| (s.espace, s.interieur, s.rayon) = (6.0, [4.0, 8.0, 4.0, 8.0], Some(4.0)))
        .si(choisi, |v| v.s(|s| s.fond = Some("relief".into())))
}

fn vide(t: &str) -> V {
    petit(t).s(|s| s.interieur = [10.0; 4])
}

/// Un panneau posé au-dessus du reste, à une place de la fenêtre.
fn pose(enfants: Vec<V>, x: f32, y: f32, l: f32) -> V {
    colonne(enfants).s(|s| {
        s.absolu = Some([Some(y), None, None, Some(x)]);
        s.largeur = Taille::Points(l);
        s.fond = Some("surface".into());
        (s.bordure, s.ombre) = (true, true);
        (s.rayon, s.interieur) = (Some(8.0), [4.0; 4]);
    })
}

// ----------------------------------------------------------------- Réglages

pub enum Nature {
    Texte,
    Nombre(f32, f32),
    Parmi(&'static [&'static str]),
    Oui,
}

const COULEURS: &[&str] = &[
    "fond", "surface", "relief", "texte", "discret", "accent", "succès", "alerte", "danger",
];

pub fn nature(option: &str) -> Nature {
    match option {
        "espace" | "intérieur" | "rayon" => Nature::Nombre(0.0, 200.0),
        "largeur" | "hauteur" => Nature::Nombre(0.0, 4000.0),
        "haut" | "droite" | "bas" | "gauche" => Nature::Nombre(-4000.0, 4000.0),
        "grandir" => Nature::Nombre(0.0, 100.0),
        "colonnes" => Nature::Nombre(1.0, 24.0),
        "taille" => Nature::Nombre(4.0, 300.0),
        "minimum" | "maximum" => Nature::Nombre(-1e9, 1e9),
        "aligner" => Nature::Parmi(&["début", "centre", "fin", "étirer"]),
        "répartir" => Nature::Parmi(&["début", "centre", "fin", "entre"]),
        "variante" => Nature::Parmi(&["principal", "discret", "danger"]),
        "fond" | "couleur" => Nature::Parmi(COULEURS),
        "gras" | "bordure" => Nature::Oui,
        _ => Nature::Texte,
    }
}

/// Les réglages proposés pour un élément, avec leur nom à l'écran.
fn reglages(p: &Piece) -> Vec<(&'static str, &'static str)> {
    let propres: &[(&str, &str)] = match p.modele.genre {
        "Titre" | "Texte" if p.vivant.is_some() => &[
            ("départ", "Texte au départ"),
            ("écrit", "Nom"),
            ("taille", "Taille du texte"),
            ("gras", "Gras"),
            ("couleur", "Couleur"),
        ],
        "Titre" | "Texte" => &[
            ("écrit", "Texte"),
            ("taille", "Taille du texte"),
            ("gras", "Gras"),
            ("couleur", "Couleur"),
        ],
        "Bouton" => &[("écrit", "Texte et nom"), ("variante", "Apparence")],
        "Champ" => &[
            ("écrit", "Étiquette et nom"),
            ("indication", "Exemple montré"),
        ],
        "Case" => &[("écrit", "Texte et nom")],
        "Curseur" => &[
            ("nom", "Nom"),
            ("minimum", "Minimum"),
            ("maximum", "Maximum"),
        ],
        "Progression" => &[("nom", "Nom"), ("maximum", "Maximum")],
        // Un ressort ne se règle pas.
        "Ressort" => return Vec::new(),
        "Séparateur" => &[],
        "Grille" => &[("colonnes", "Colonnes")],
        _ => &[],
    };
    let cadre: &[(&str, &str)] = match p.modele.cadre {
        true => &[
            ("espace", "Espace entre les éléments"),
            ("intérieur", "Marge intérieure"),
            ("aligner", "Aligner"),
            ("répartir", "Répartir"),
            ("fond", "Fond"),
            ("bordure", "Bordure"),
            ("rayon", "Coins arrondis"),
        ],
        false => &[],
    };
    propres.iter().chain(cadre).copied().collect()
}

/// La partie des réglages où se range une option.
fn famille(option: &str) -> &'static str {
    match option {
        "colonnes" | "espace" | "intérieur" | "aligner" | "répartir" => "Disposition",
        "taille" | "gras" | "couleur" | "variante" | "fond" | "bordure" | "rayon" => "Apparence",
        _ => "Contenu",
    }
}

/// Une partie des réglages, sous son titre.
fn groupe(nom: &str, reglages: Vec<V>) -> V {
    let mut b = vec![
        separateur(),
        texte(nom).s(|s| (s.gras, s.interieur) = (true, [6.0, 0.0, 0.0, 0.0])),
    ];
    b.extend(reglages);
    colonne(b)
        .cle(format!("partie {nom}"))
        .s(|s| s.espace = 8.0)
}

/// Une taille du programme : des points, ou une part de la place.
fn taille_de(p: &Piece, option: &str) -> Option<Taille> {
    if let Some(n) = p.nombre(option) {
        return Some(Taille::Points(n));
    }
    let part = p.texte(option)?;
    let part: f32 = part.strip_suffix('%')?.trim().parse().ok()?;
    Some(Taille::Part(part / 100.0))
}

/// Les côtés de l'élément choisi que la souris peut régler.
fn axes_reglables(p: &Piece, chemin: &Chemin) -> (bool, bool) {
    match p.modele.genre {
        // La page suit la fenêtre, et un ressort la place libre.
        _ if chemin.is_empty() => (false, false),
        "Ressort" => (false, false),
        "Séparateur" => (true, false),
        _ => (true, true),
    }
}

/// Reporte sur l'aperçu les options comprises.
fn habiller(p: &Piece, s: &mut Style) {
    let n = |o: &str| p.nombre(o);
    s.largeur = taille_de(p, "largeur").unwrap_or(s.largeur);
    s.hauteur = taille_de(p, "hauteur").unwrap_or(s.hauteur);
    s.grandir = n("grandir").unwrap_or(s.grandir);
    s.espace = n("espace").unwrap_or(s.espace);
    s.interieur = n("intérieur").map_or(s.interieur, |v| [v; 4]);
    s.rayon = n("rayon").or(s.rayon);
    s.taille = n("taille")
        .filter(|t| (4.0..=300.0).contains(t))
        .or(s.taille);
    s.fond = p.texte("fond").or(s.fond.take());
    s.couleur = p.texte("couleur").or(s.couleur.take());
    let oui = |o: &str, avant: bool| p.brute(o).map_or(avant, |v| v == "vrai");
    s.gras = oui("gras", s.gras);
    s.bordure = oui("bordure", s.bordure);
    s.aligner = match p.texte("aligner").as_deref() {
        Some("début") => Some(Aligner::Debut),
        Some("centre") => Some(Aligner::Centre),
        Some("fin") => Some(Aligner::Fin),
        Some("étirer") => Some(Aligner::Etirer),
        _ => s.aligner,
    };
    s.repartir = match p.texte("répartir").as_deref() {
        Some("centre") => Repartir::Centre,
        Some("fin") => Repartir::Fin,
        Some("entre") => Repartir::Entre,
        _ => s.repartir,
    };
}

fn chemin_ecrit(c: &Chemin) -> String {
    c.iter().map(usize::to_string).collect::<Vec<_>>().join("/")
}

/// Pose l'aperçu d'une pièce où le programme la pose.
fn situer(p: &Piece, s: &mut Style) {
    if !p.libre() {
        return;
    }
    let marge = match p.modele.genre {
        "Séparateur" => dessin::MARGE_DU_TRAIT,
        _ => 0.0,
    };
    s.absolu = Some([
        p.nombre("haut").map(|v| v - marge),
        p.nombre("droite"),
        p.nombre("bas").map(|v| v - marge),
        p.nombre("gauche"),
    ]);
}

/// Dans la page. `libre` : on y pose les éléments où l'on veut ; `file` : ceux
/// du cadre qui contient celui-ci restent rangés.
fn dans_la_page(v: V, p: &Piece, chemin: &Chemin, libre: bool, file: bool) -> V {
    let mut v = saisissable(v, p, chemin);
    if !libre {
        return v;
    }
    match p.modele.cadre {
        true if dessin::se_pose_librement(p.modele.genre) => v.n.depot = Depot::Libre,
        true => v.n.depot = Depot::Dans,
        // Ce qu'on lâche au-dessus de lui va dans son cadre.
        false if !file => v.n.actions &= !DEPOT,
        false => {}
    }
    v
}

/// Rend une pièce saisissable, et prête à en recevoir une autre.
fn saisissable(mut v: V, p: &Piece, chemin: &Chemin) -> V {
    v.n.depot = match (chemin.is_empty(), p.modele.cadre) {
        (true, _) => Depot::Dans,
        (_, true) => Depot::Partout,
        _ => Depot::Autour,
    };
    if !chemin.is_empty() {
        v.n.deplacable = Some(format!("pièce {}", chemin_ecrit(chemin)));
    }
    let nom = format!("{} {}", p.modele.genre, p.nom());
    v.sur(Msg::Piece(chemin.clone()), CLIC | DEPOT)
        .nom(nom.trim())
}

/// L'élément comme il sera dans la fenêtre du programme.
fn apercu(p: &Piece, chemin: Chemin, choisi: &Chemin, libre: bool, file: bool) -> V {
    let vise = chemin == *choisi;
    let axes = match vise {
        true => axes_reglables(p, &chemin),
        false => (false, false),
    };
    // Le moteur dessine le tour de ce qui se règle, avec ses poignées.
    let contour = (vise && axes == (false, false)).then(|| "accent".to_string());
    if p.modele.cadre {
        let mut enfants: Vec<V> = p
            .enfants
            .iter()
            .enumerate()
            .map(|(i, e)| {
                let mut c = chemin.clone();
                c.push(i);
                let file = !dessin::se_pose_librement(p.modele.genre);
                apercu(e, c, choisi, libre, file)
            })
            .collect();
        let vide = enfants.is_empty();
        if vide {
            enfants.push(petit("Déposez un élément ici"));
        }
        let genre = match p.modele.genre {
            "Ligne" => Genre::Ligne,
            "Grille" => Genre::Grille,
            _ => Genre::Colonne,
        };
        let mut v = V::nouveau(genre, enfants).s(|s| {
            match p.modele.genre {
                "Carte" => {
                    s.fond = Some("surface".into());
                    (s.interieur, s.espace) = ([20.0; 4], 12.0);
                }
                "Défilant" => (s.defiler, s.grandir) = (true, 1.0),
                "Grille" => {
                    let colonnes = p.nombre("colonnes").unwrap_or(2.0).clamp(1.0, 24.0);
                    s.colonnes = vec![1.0; colonnes as usize];
                }
                _ => {}
            }
            habiller(p, s);
            // Un cadre sans fond ni contenu resterait invisible.
            s.bordure |= vide || chemin.is_empty() || p.modele.genre == "Carte";
            if vide {
                let mini = |t| if t == Taille::Auto { 36.0 } else { 0.0 };
                (s.hauteur_min, s.largeur_min) = (mini(s.hauteur), mini(s.largeur));
                if s.interieur == [0.0; 4] {
                    s.interieur = [9.0; 4];
                }
            }
            s.contour = contour;
            if !chemin.is_empty() {
                situer(p, s);
            }
        });
        v.n.redimensionnable = axes;
        return dans_la_page(v, p, &chemin, libre, file);
    }
    let nom = p.nom();
    let dedans = match p.modele.genre {
        "Titre" => texte(p.montre()).s(|s| (s.taille, s.gras) = (Some(24.0), true)),
        "Bouton" => {
            let v = V::nouveau(Genre::Bouton, Vec::new());
            let mut v = variante(v, &p.texte("variante").unwrap_or_default());
            v.n.texte = nom;
            v
        }
        "Champ" => {
            let mut c = V::nouveau(Genre::Champ, Vec::new());
            c.n.valeur = Valeur::Texte(String::new());
            c.n.indication = p.texte("indication").unwrap_or_default();
            // La taille est celle de la zone où l'on écrit, sans l'étiquette.
            let mut c = c.s(|s| habiller(p, s)).s(|s| s.grandir = 0.0);
            c.n.redimensionnable = axes;
            c.msg = Some(Msg::Piece(chemin.clone()));
            colonne(vec![petit(&nom).s(|s| s.taille = Some(13.0)), c]).s(|s| s.espace = 5.0)
        }
        "Case" => {
            let mut v = V::nouveau(Genre::Case, Vec::new());
            (v.n.texte, v.n.valeur) = (nom, Valeur::Oui(false));
            v
        }
        "Curseur" | "Progression" => {
            let curseur = p.modele.genre == "Curseur";
            let mut v = V::nouveau(
                if curseur {
                    Genre::Curseur
                } else {
                    Genre::Progression
                },
                Vec::new(),
            );
            let bornes = (
                p.nombre("minimum").unwrap_or(0.0),
                p.nombre("maximum").unwrap_or(100.0),
            );
            // Une valeur au milieu montre à quoi l'élément ressemble.
            v.n.valeur = Valeur::Nombre((bornes.0 + bornes.1) / 2.0);
            v.n.bornes = bornes;
            v
        }
        "Séparateur" => separateur(),
        "Ressort" => petit("↔ Ressort"),
        _ => texte(p.montre()).s(|s| s.taille = None),
    };
    let champ = p.modele.genre == "Champ";
    // L'enveloppe porte la taille, et l'élément la remplit.
    let dedans = match champ {
        true => dedans,
        false => dedans.s(|s| habiller(p, s)).s(|s| {
            (s.largeur, s.hauteur, s.grandir) = (Taille::Auto, Taille::Auto, 1.0);
        }),
    };
    let mut v = colonne(vec![dedans]).s(|s| {
        if !champ {
            s.largeur = taille_de(p, "largeur").unwrap_or_default();
            s.hauteur = taille_de(p, "hauteur").unwrap_or_default();
        }
        s.grandir = p.nombre("grandir").unwrap_or(0.0);
        s.contour = contour;
        s.rayon = Some(6.0);
        match p.modele.genre {
            // Trop fins pour la souris sans cette marge.
            "Séparateur" => s.interieur = [6.0, 0.0, 6.0, 0.0],
            "Ressort" => s.grandir = 1.0,
            _ => {}
        }
        situer(p, s);
    });
    v.n.fige = true;
    if !champ {
        v.n.redimensionnable = axes;
    }
    dans_la_page(v, p, &chemin, libre, file)
}

// ------------------------------------------------------------------ Fenêtre

impl Ide {
    pub fn vue(&mut self) -> Noeud {
        let mut corps = vec![self.activites(), filet(None)];
        if let Some(c) = self.cote {
            let bornes = (
                LARGEUR.0,
                (self.fenetre.0 - 420.0).clamp(LARGEUR.0, LARGEUR.1),
            );
            let l = self.largeur.clamp(bornes.0, bornes.1);
            corps.push(self.panneau(c, l));
            corps.push(
                poignee("Largeur du panneau", Msg::Largeur, l, bornes)
                    .s(|s| s.largeur = Taille::Points(1.0)),
            );
        }
        corps.push(self.centre());
        if self.causerie_visible {
            let pris = self.cote.map_or(48.0, |_| 48.0 + self.largeur);
            let reste = (self.fenetre.0 - pris - 320.0).max(LARGEUR_CAUSERIE.0);
            let bornes = (LARGEUR_CAUSERIE.0, reste.min(LARGEUR_CAUSERIE.1));
            let l = self.largeur_causerie.clamp(bornes.0, bornes.1);
            corps.push(
                variante(
                    poignee(
                        "Largeur de la conversation",
                        Msg::LargeurCauserie,
                        l,
                        bornes,
                    ),
                    "inverse",
                )
                .s(|s| s.largeur = Taille::Points(1.0)),
            );
            corps.push(self.conversation(l));
        }
        let corps = V::nouveau(Genre::Ligne, corps).cle("corps").s(|s| {
            (s.grandir, s.hauteur, s.aligner) = (1.0, Taille::Points(0.0), Some(Aligner::Etirer));
        });
        let fenetre = colonne(vec![
            self.barre(),
            separateur(),
            corps,
            separateur(),
            self.etat(),
        ])
        .cle("fenetre")
        .grandir();
        let mut tout = vec![fenetre];
        tout.extend(self.propositions());
        tout.extend(self.menu_ouvert());
        tout.extend(self.explication());
        tout.extend(self.dialogue.as_ref().map(|d| self.vue_du_dialogue(d)));
        let mut messages = Vec::new();
        let racine = V::nouveau(Genre::Pile, tout).grandir().poser(&mut messages);
        self.messages = messages;
        racine
    }

    /// En haut : le projet, la recherche, puis ce qui lance un programme.
    /// Le menu ouvert, et derrière lui de quoi le fermer d'un clic ailleurs.
    fn menu_ouvert(&self) -> Vec<V> {
        let Some(i) = self.menu.filter(|i| *i < MENUS.len()) else {
            return Vec::new();
        };
        let ailleurs = colonne(Vec::new())
            .sur(Msg::Menu(None), CLIC)
            .nom("Fermer le menu")
            .cle("ailleurs")
            .s(|s| s.absolu = Some([Some(42.0), Some(0.0), Some(0.0), Some(0.0)]));
        let mut lignes = Vec::new();
        for groupe in MENUS[i].1 {
            if !lignes.is_empty() {
                lignes.push(separateur());
            }
            for c in *groupe {
                let (_, nom, touches) = COMMANDES.iter().find(|(x, ..)| x == c).expect("connue");
                lignes.push(rang(
                    vec![court(nom).grandir(), petit(en_touches(touches))],
                    Msg::Faire(*c),
                    nom,
                    false,
                ));
            }
        }
        let x = 38.0 + i as f32 * (LARGEUR_MENU + 4.0);
        vec![ailleurs, pose(lignes, x, 40.0, 370.0).cle("menu")]
    }

    fn barre(&self) -> V {
        let cote = |b: Vec<V>, place| {
            ligne(b).s(|s| {
                (s.grandir, s.largeur) = (1.0, Taille::Points(0.0));
                (s.espace, s.repartir) = (4.0, place);
            })
        };
        let (nom, aide) = match self.ouvert {
            true => (nom_de(&self.dossier), "Ouvrir un autre dossier"),
            false => ("Ouvrir un dossier".into(), "Choisir le dossier du projet"),
        };
        let projet = discret(&nom, Msg::Faire(Cmd::OuvrirDossier))
            .icone("déplié")
            .nom(aide)
            .s(|s| (s.gras, s.hauteur) = (true, Taille::Points(28.0)));
        let mut gauche = vec![icone("feron", 20.0, "texte")];
        let large = self.fenetre.0 >= 1000.0;
        if large {
            gauche.extend(MENUS.iter().enumerate().map(|(i, (nom, _))| {
                allume(discret(nom, Msg::Menu(Some(i))), self.menu == Some(i))
                    .cle(format!("menu-{i}"))
                    .s(|s| {
                        (s.largeur, s.hauteur) =
                            (Taille::Points(LARGEUR_MENU), Taille::Points(28.0));
                        s.interieur = [0.0; 4];
                    })
            }));
        }
        // Étroite, la fenêtre garde le projet ; très large, elle a les deux.
        if !large || self.fenetre.0 >= 1500.0 {
            gauche.push(projet);
        }
        // Un champ en apparence : la vraie saisie s'ouvre par-dessus.
        let l = (self.fenetre.0 * 0.32).clamp(200.0, 460.0);
        let chercher = ligne(vec![
            icone("recherche", 14.0, "discret"),
            petit("Rechercher un fichier ou une commande")
                .s(|s| (s.abreger, s.largeur, s.grandir) = (true, Taille::Points(0.0), 1.0)),
            petit("Ctrl+P"),
        ])
        .sur(Msg::Faire(Cmd::OuvrirFichier), CLIC)
        .nom("Rechercher un fichier ou une commande")
        .cle("chercher")
        .s(|s| {
            (s.largeur, s.hauteur) = (Taille::Points(l), Taille::Points(28.0));
            (s.espace, s.interieur) = (8.0, [0.0, 10.0, 0.0, 10.0]);
            (s.fond, s.bordure, s.rayon) = (Some("surface".into()), true, Some(6.0));
        });
        let mut droite = self.lancements();
        droite.push(filet(Some(18.0)));
        if self.peut_causer() {
            droite.push(allume(
                outil_de("conversation", Cmd::Conversation),
                self.causerie_visible,
            ));
        }
        droite.push(allume(
            outil_de("panneau_gauche", Cmd::Cote),
            self.cote.is_some(),
        ));
        droite.push(allume(
            outil_de("panneau_bas", Cmd::Bas),
            self.bas.is_some(),
        ));
        ligne(vec![
            cote(gauche, Repartir::Debut),
            chercher,
            cote(droite, Repartir::Fin),
        ])
        .cle("barre")
        .s(|s| {
            (s.hauteur, s.espace) = (Taille::Points(42.0), 12.0);
            s.interieur = [0.0, 10.0, 0.0, 14.0];
        })
    }

    fn lancements(&self) -> Vec<V> {
        let mut b = Vec::new();
        match &self.seance {
            Some(s) if s.arrete => {
                let continuer = outil_de("continuer", Cmd::Deboguer);
                b.extend([
                    continuer.s(|s| s.couleur = Some("succès".into())),
                    outil_de("pas", Cmd::PasSuivant),
                    outil_de("entrer", Cmd::Entrer),
                    outil_de("sortir", Cmd::Sortir),
                ]);
            }
            Some(s) if s.deboguer => b.push(outil_de("pause", Cmd::Pause)),
            Some(_) => {}
            None if self.commande.is_some() => {}
            None => b.extend([
                variante(discret("Exécuter", Msg::Faire(Cmd::Executer)), "principal")
                    .icone("exécuter")
                    .nom(nom_de_commande(Cmd::Executer))
                    .s(|s| (s.gras, s.hauteur) = (true, Taille::Points(28.0))),
                outil_de("débogueur", Cmd::Deboguer),
                outil_de("essais", Cmd::Tester),
            ]),
        }
        if self.seance.is_some() || self.commande.is_some() {
            let arreter = outil_de("arrêter", Cmd::Arreter);
            b.push(arreter.s(|s| s.couleur = Some("danger".into())));
        }
        b
    }

    /// La colonne d'icônes du bord gauche.
    fn activites(&self) -> V {
        let grand = |v: V| {
            v.s(|s| {
                (s.largeur, s.hauteur) = (Taille::Points(44.0), Taille::Points(42.0));
                s.taille = Some(17.0);
            })
        };
        let vers = [
            (Cote::Fichiers, "fichiers", "Fichiers".to_string()),
            (Cote::Elements, "éléments", nom_de_commande(Cmd::Elements)),
            (
                Cote::Recherche,
                "recherche",
                nom_de_commande(Cmd::ChercherProjet),
            ),
            (Cote::Git, "branche", nom_de_commande(Cmd::Git)),
            (Cote::Plan, "plan", nom_de_commande(Cmd::Plan)),
            (Cote::Debogueur, "débogueur", "Débogueur".to_string()),
            (
                Cote::Extensions,
                "extensions",
                nom_de_commande(Cmd::Extensions),
            ),
        ];
        let mut b: Vec<V> = vers
            .into_iter()
            .map(|(c, dessin, nom)| {
                let choisi = self.cote == Some(c);
                let trait_ = colonne(Vec::new()).s(|s| {
                    (s.largeur, s.hauteur) = (Taille::Points(2.0), Taille::Points(24.0));
                    s.rayon = Some(1.0);
                    s.fond = choisi.then(|| "accent".into());
                });
                let bouton = grand(outil(dessin, nom, Msg::VoirCote(c)))
                    .si(choisi, |v| v.s(|s| s.couleur = Some("texte".into())));
                ligne(vec![trait_, bouton])
            })
            .collect();
        b.push(ressort());
        for (dessin, c) in [
            ("commandes", Cmd::Palette),
            ("clavier", Cmd::Raccourcis),
            ("thème", Cmd::Theme),
        ] {
            b.push(ligne(vec![marge(2.0), grand(outil_de(dessin, c))]));
        }
        colonne(b)
            .cle("activites")
            .s(|s| (s.largeur, s.interieur) = (Taille::Points(48.0), [6.0, 0.0, 6.0, 0.0]))
    }

    fn etat(&self) -> V {
        let bouton = |t: &str, dessin, msg| {
            discret(t, msg).icone(dessin).s(|s| {
                (s.taille, s.hauteur, s.rayon) = (Some(12.0), Taille::Points(22.0), Some(4.0));
                s.couleur = Some("discret".into());
            })
        };
        // Un mot pour ce que fait l'IDE en ce moment.
        let (dessin, mot) = match (&self.seance, &self.commande) {
            (Some(s), _) if s.arrete => ("pause", "En pause"),
            (Some(_), _) | (_, Some(_)) => ("exécuter", "En cours"),
            _ => ("valide", "Prêt"),
        };
        let occupe = self.occupe();
        let encre = if occupe { "sur_accent" } else { "texte" };
        let etat = ligne(vec![
            icone(dessin, 13.0, encre),
            petit(mot).s(|s| (s.couleur, s.gras) = (Some(encre.into()), true)),
        ])
        .s(|s| {
            (s.espace, s.hauteur) = (6.0, Taille::Points(24.0));
            (s.interieur, s.rayon) = ([0.0, 12.0, 0.0, 12.0], Some(0.0));
            s.fond = Some(if occupe { "accent" } else { "relief" }.into());
        });
        let mut b = vec![etat];
        if let Some(nom) = &self.branche {
            b.push(
                ligne(vec![
                    icone("branche", 14.0, "discret"),
                    petit(match self.nombre_de_changes() {
                        0 => nom.clone(),
                        n => format!("{nom} · {n}"),
                    })
                    .s(|s| (s.abreger, s.largeur_max) = (true, Some(180.0))),
                ])
                .sur(Msg::Faire(Cmd::Branches), CLIC)
                .nom(format!("Branche {nom} : en changer"))
                .s(|s| (s.espace, s.interieur) = (4.0, [0.0, 0.0, 0.0, 8.0])),
            );
        }
        let fautes: usize = self.onglets.iter().map(|o| o.fautes.len()).sum();
        let (mot, dessin) = match fautes {
            0 => ("Aucune erreur".to_string(), "valide"),
            1 => ("1 erreur".into(), "erreur"),
            n => (format!("{n} erreurs"), "erreur"),
        };
        b.push(
            bouton(&mot, dessin, Msg::VoirBas(Bas::Problemes))
                .si(fautes > 0, |v| v.s(|s| s.couleur = Some("danger".into()))),
        );
        let dit = match self.suite_soufflee() {
            Some(_) => "Tab accepte la suite proposée, Échap la refuse",
            None => self.message.as_str(),
        };
        let mut message = court(dit)
            .s(|s| (s.taille, s.grandir, s.largeur) = (Some(12.0), 1.0, Taille::Points(0.0)));
        message.n.annoncer = true;
        b.push(message);
        if let Some(o) = self.onglet() {
            if self.code_visible() {
                b.push(petit(format!(
                    "Ligne {}, colonne {}",
                    self.place.0 + 1,
                    self.place.1 + 1
                )));
            }
            b.push(petit(match o.crlf {
                true => "UTF-8, CRLF",
                false => "UTF-8, LF",
            }));
            if o.feron {
                b.push(petit("Retrait : 4 espaces"));
            }
            b.push(petit(match o.feron {
                true => "Feron",
                false => sorte_de_fichier(&o.nom()).1,
            }));
        }
        if self.souffleur.actif {
            let mot = match self.souffleur.cherche() {
                true => "Cherche la suite…",
                false => "Complétion",
            };
            b.push(
                bouton(mot, "souffler", Msg::Faire(Cmd::Souffler))
                    .nom("Arrêter la complétion pendant la frappe"),
            );
        }
        let theme = self.habit().nom.as_ref();
        b.push(
            bouton(theme, "thème", Msg::Faire(Cmd::Themes))
                .nom(format!("Changer le thème {theme}")),
        );
        ligne(b).cle("etat").s(|s| {
            (s.espace, s.hauteur) = (12.0, Taille::Points(24.0));
            s.interieur = [0.0, 6.0, 0.0, 0.0];
        })
    }

    // -------------------------------------------------------- Panneau de gauche

    fn panneau(&self, c: Cote, l: f32) -> V {
        let nom = nom_de(&self.dossier);
        let (titre, outils) = match c {
            Cote::Fichiers if self.ouvert => (nom.as_str(), self.outils_des_fichiers()),
            Cote::Fichiers => ("Fichiers", Vec::new()),
            Cote::Elements => ("Éléments", Vec::new()),
            Cote::Recherche => ("Recherche", Vec::new()),
            Cote::Git => (
                "Versions",
                match &self.depot {
                    DepotGit::Pret(_) => vec![
                        outil(
                            "descendre",
                            "Recevoir les versions du dépôt distant (git pull)",
                            Msg::GitAuTerminal("git pull"),
                        ),
                        outil(
                            "monter",
                            "Envoyer les versions au dépôt distant (git push)",
                            Msg::GitAuTerminal("git push"),
                        ),
                    ],
                    _ => Vec::new(),
                },
            ),
            Cote::Plan => ("Plan", Vec::new()),
            Cote::Debogueur => ("Débogueur", Vec::new()),
            Cote::Extensions => (
                "Extensions",
                vec![outil(
                    "dossier",
                    "Installer une extension depuis un dossier",
                    Msg::ChercherExtension,
                )],
            ),
        };
        let mut entete = vec![court(titre).s(|s| {
            (s.gras, s.grandir, s.largeur) = (true, 1.0, Taille::Points(0.0));
        })];
        entete.extend(outils);
        let mut b = vec![ligne(entete).s(|s| {
            (s.hauteur, s.espace) = (Taille::Points(36.0), 0.0);
            s.interieur = [0.0, 6.0, 0.0, 12.0];
        })];
        match c {
            Cote::Fichiers | Cote::Git if !self.ouvert => b.push(self.sans_dossier_ouvert()),
            Cote::Fichiers => b.push(self.fichiers()),
            Cote::Elements => b.extend(self.elements_du_dessin()),
            Cote::Recherche => self.recherche_projet(&mut b),
            Cote::Git => b.push(self.versions()),
            Cote::Plan => b.push(self.plan_du_fichier()),
            Cote::Debogueur => b.push(self.debogueur()),
            Cote::Extensions => b.push(self.panneau_des_extensions()),
        }
        colonne(b).cle("cote").s(|s| s.largeur = Taille::Points(l))
    }

    fn panneau_des_extensions(&self) -> V {
        let carte = |e: &Extension, outil: Option<V>, suite: Vec<V>| {
            let mut tete = vec![
                icone("extensions", 15.0, "info"),
                court(&e.nom).s(|s| {
                    (s.gras, s.grandir, s.largeur) = (true, 1.0, Taille::Points(0.0));
                }),
            ];
            tete.extend(outil);
            let mut b = vec![
                ligne(tete).s(|s| (s.espace, s.hauteur) = (8.0, Taille::Points(26.0))),
                petit(&e.description),
                petit(format!("{} · {}", e.auteur, e.version)),
            ];
            b.extend(suite);
            colonne(b).cle(format!("extension-{}", e.id)).s(|s| {
                (s.espace, s.interieur) = (4.0, [6.0, 6.0, 10.0, 10.0]);
            })
        };
        let mut b = Vec::new();
        if !self.extensions.is_empty() {
            b.push(titre_de_partie("Installées"));
        }
        for e in &self.extensions {
            let retirer = outil(
                "corbeille",
                format!("Retirer « {} »", e.nom),
                Msg::RetirerExtension(e.id.clone()),
            );
            let mut suite = Vec::new();
            let logiciel = e.logiciel.as_ref().filter(|_| self.absents.contains(&e.id));
            match logiciel {
                Some(l) => {
                    suite.push(petit(format!("Il manque le logiciel {}.", l.nom)));
                    suite.push(variante(
                        bouton(
                            &format!("Installer {}", l.nom),
                            Msg::InstallerLogiciel(e.id.clone()),
                        ),
                        "principal",
                    ));
                }
                None if e.conversation.is_some() => {
                    suite.push(rang(
                        vec![
                            icone("conversation", 13.0, "accent"),
                            court("Ouvrir la conversation").s(|s| {
                                (s.grandir, s.largeur) = (1.0, Taille::Points(0.0));
                            }),
                        ],
                        Msg::Causer(e.id.clone()),
                        &format!("Parler avec {}", e.nom),
                        false,
                    ));
                }
                None => {}
            }
            if e.a_mettre_a_jour() {
                let nom = format!("Mettre à jour l'extension {}", e.nom);
                let actualiser = Msg::ActualiserExtension(e.id.clone());
                suite.insert(0, bouton("Mettre à jour", actualiser).nom(nom));
            }
            if logiciel.is_none() && e.completion.is_some() {
                let mot = match self.souffleur.actif {
                    true => "Ne plus compléter pendant la frappe",
                    false => "Compléter pendant la frappe",
                };
                suite.push(rang(
                    vec![
                        icone("souffler", 13.0, "accent"),
                        court(mot).s(|s| {
                            (s.grandir, s.largeur) = (1.0, Taille::Points(0.0));
                        }),
                    ],
                    Msg::Faire(Cmd::Souffler),
                    mot,
                    false,
                ));
            }
            if logiciel.is_none() {
                suite.extend(e.ordres.iter().enumerate().map(|(n, o)| {
                    rang(
                        vec![
                            icone("exécuter", 13.0, "accent"),
                            court(&o.nom).s(|s| {
                                (s.grandir, s.largeur) = (1.0, Taille::Points(0.0));
                            }),
                        ],
                        Msg::Ordre(e.id.clone(), n),
                        &o.nom,
                        false,
                    )
                }));
            }
            b.push(carte(e, Some(retirer), suite));
        }
        for r in &self.refusees {
            b.push(vide(r).s(|s| s.couleur = Some("danger".into())));
        }
        let libres: Vec<Extension> = extensions::catalogue()
            .into_iter()
            .filter(|e| self.extensions.iter().all(|i| i.id != e.id))
            .collect();
        if !libres.is_empty() {
            b.push(titre_de_partie("À installer"));
        }
        for e in &libres {
            let installer = bouton("Installer", Msg::InstallerExtension(e.id.clone()))
                .nom(format!("Installer l'extension {}", e.nom))
                .s(|s| s.hauteur = Taille::Points(26.0));
            b.push(carte(e, Some(installer), Vec::new()));
        }
        b.push(titre_de_partie("Open VSX"));
        let saisie = champ(
            "Chercher un thème ou des extraits",
            &self.magasin.mot,
            "dracula, html…",
            Msg::MotMagasin,
        );
        let chercher = bouton("Chercher", Msg::ChercherAuMagasin);
        b.push(
            ligne(vec![saisie.cle("mot-magasin").grandir(), chercher])
                .s(|s| (s.espace, s.interieur) = (6.0, [2.0, 10.0, 4.0, 10.0])),
        );
        if !self.magasin.message.is_empty() {
            b.push(vide(&self.magasin.message));
        }
        let absente = |f: &&magasin::Fiche| self.extensions.iter().all(|i| i.id != f.extension.id);
        for f in self.magasin.fiches.iter().filter(absente) {
            let e = &f.extension;
            let outil = match self.magasin.prise.as_deref() {
                Some(id) if id == e.id => petit("En cours…"),
                _ => bouton("Installer", Msg::PrendreAuMagasin(e.id.clone()))
                    .nom(format!("Installer {} depuis Open VSX", e.nom))
                    .s(|s| s.hauteur = Taille::Points(26.0)),
            };
            b.push(carte(e, Some(outil), Vec::new()));
        }
        defilant(b).cle("extensions")
    }

    /// Le panneau des versions : ce qui a changé, et de quoi le garder.
    fn versions(&self) -> V {
        let etat = match &self.depot {
            DepotGit::Pret(e) => e,
            DepotGit::Inconnu => return vide("Lecture du projet…"),
            DepotGit::SansGit => {
                return vide("Le programme Git n'est pas installé. Il garde les versions d'un projet : installez-le, puis rouvrez l'IDE.")
            }
            DepotGit::Aucun(raison) => {
                let mut b = vec![vide(
                    "Ce projet ne garde pas encore ses versions. Git permet de revenir en arrière et de voir ce qui a changé.",
                )];
                // Un refus de Git n'est pas une absence : il faut le lire.
                if !raison.contains("not a git repository") {
                    b.push(vide(raison));
                }
                b.push(
                    colonne(vec![variante(
                        bouton("Garder les versions de ce projet", Msg::CreerDepot),
                        "principal",
                    )])
                    .s(|s| s.interieur = [0.0, 10.0, 6.0, 10.0]),
                );
                return colonne(b).grandir();
            }
        };
        let (prets, autres): (Vec<&Change>, Vec<&Change>) =
            etat.changes.iter().partition(|c| c.prepare);
        let garder = match (prets.len(), autres.len()) {
            (0, 0) => "Rien à garder".to_string(),
            (0, _) => "Tout garder dans une version".into(),
            (1, _) => "Garder le changement préparé".into(),
            (n, _) => format!("Garder les {n} changements préparés"),
        };
        let mut b = Vec::new();
        if let Some(nom) = &self.branche {
            b.push(
                ligne(vec![
                    icone("branche", 15.0, "info"),
                    court(nom).grandir(),
                    outil_de("plus", Cmd::NouvelleBranche),
                    discret("Changer", Msg::Faire(Cmd::Branches)).nom("Changer de branche"),
                ])
                .s(|s| (s.espace, s.interieur) = (6.0, [0.0, 10.0, 4.0, 12.0])),
            );
        }
        b.push(
            colonne(vec![
                champ(
                    "Ce qui a changé",
                    &self.message_de_version,
                    "Ce qui a changé, en une ligne",
                    Msg::MessageDeVersion,
                )
                .cle("message-de-version"),
                variante(
                    bouton(&garder, Msg::Faire(Cmd::GarderVersion)).cle("garder"),
                    "principal",
                ),
            ])
            .s(|s| (s.espace, s.interieur) = (8.0, [2.0, 10.0, 6.0, 10.0])),
        );
        if let Some((avance, retard)) = etat.ecart.filter(|e| *e != (0, 0)) {
            b.push(vide(&format!(
                "{avance} version(s) à envoyer, {retard} à recevoir."
            )));
        }
        let mut lignes = Vec::new();
        for (titre, groupe, prets) in [
            ("Préparés pour la prochaine version", &prets, true),
            ("Changements", &autres, false),
        ] {
            if groupe.is_empty() {
                continue;
            }
            let tous = groupe.iter().map(|c| c.chemin.clone()).collect();
            let (signe, dit) = match prets {
                true => ("fermer", "Tout retirer de la prochaine version"),
                false => ("plus", "Tout préparer pour la prochaine version"),
            };
            lignes.push(ligne(vec![
                titre_de_partie(&format!("{titre} ({})", groupe.len()))
                    .s(|s| (s.grandir, s.largeur) = (1.0, Taille::Points(0.0))),
                outil(signe, dit, Msg::Preparer(tous, !prets)),
            ]));
            lignes.extend(groupe.iter().map(|c| self.change(c)));
        }
        if lignes.is_empty() {
            lignes.push(vide("Rien n'a changé depuis la dernière version."));
        }
        b.push(
            defilant(lignes)
                .cle("changes")
                .s(|s| s.interieur = [0.0, 6.0, 6.0, 6.0]),
        );
        colonne(b).grandir()
    }

    fn change(&self, c: &Change) -> V {
        let nom = c.chemin.rsplit('/').next().unwrap_or(&c.chemin);
        let dossier = c
            .chemin
            .strip_suffix(nom)
            .unwrap_or("")
            .trim_end_matches('/');
        let couleur = match c.sorte {
            'A' | '?' => "succès",
            'D' | 'U' => "danger",
            _ => "alerte",
        };
        let mut dedans = vec![
            signe_de_fichier(nom),
            court(nom),
            petit(dossier).s(|s| {
                (s.grandir, s.largeur, s.abreger) = (1.0, Taille::Points(0.0), true);
            }),
        ];
        let cote =
            |v: V| v.s(|s| (s.largeur, s.hauteur) = (Taille::Points(22.0), Taille::Points(20.0)));
        if c.prepare {
            dedans.push(cote(outil(
                "fermer",
                format!("Retirer « {nom} » de la prochaine version"),
                Msg::Preparer(vec![c.chemin.clone()], false),
            )));
        } else {
            if c.sorte != 'U' {
                dedans.push(cote(outil(
                    "corbeille",
                    format!("Abandonner les changements de « {nom} »"),
                    Msg::Abandonner(c.clone()),
                )));
            }
            dedans.push(cote(outil(
                "plus",
                format!("Préparer « {nom} »"),
                Msg::Preparer(vec![c.chemin.clone()], true),
            )));
        }
        // Même largeur partout : les boutons restent alignés d'une ligne à l'autre.
        dedans.push(petit(c.mot()).s(|s| {
            (s.couleur, s.largeur) = (Some(couleur.into()), Taille::Points(58.0));
        }));
        rang(
            dedans,
            Msg::Differer(c.clone()),
            &format!("Voir ce qui a changé dans {}, {}", c.chemin, c.mot()),
            false,
        )
        .cle(format!("change-{}-{}", c.prepare, c.chemin))
    }

    fn vue_de_la_difference(&self, d: &Difference) -> V {
        let ajoutees = d.lignes.iter().filter(|l| l.1).count();
        let compte = |t: String, couleur: &str| {
            petit(t).s(|s| (s.gras, s.couleur) = (true, Some(couleur.into())))
        };
        let tete = ligne(vec![
            court(&d.titre).s(|s| (s.grandir, s.largeur) = (1.0, Taille::Points(0.0))),
            compte(format!("+{ajoutees}"), "succès"),
            compte(format!("−{}", d.lignes.len() - ajoutees), "danger"),
            outil(
                "fermer",
                "Fermer la comparaison (Échap)",
                Msg::FermerDifference,
            ),
        ])
        .s(|s| (s.espace, s.interieur) = (10.0, [4.0, 8.0, 4.0, 14.0]));
        let mut v = V::nouveau(Genre::Editeur, Vec::new())
            .cle("difference")
            .nom(&d.titre);
        v.n.valeur = Valeur::Texte(d.texte.clone());
        v.n.editeur = Some(Rc::new(Editeur {
            colorer: d
                .feron
                .then_some(couleurs::programme as fn(&str) -> ecran::editeur::Couleurs),
            lecture: true,
            miniature: true,
            teintes: d.lignes.clone(),
            ..Editeur::default()
        }));
        let v = v.s(|s| {
            (s.grandir, s.hauteur, s.taille) = (1.0, Taille::Points(0.0), Some(self.taille))
        });
        colonne(vec![tete, separateur(), v])
            .cle("comparaison")
            .s(|s| (s.grandir, s.hauteur) = (1.0, Taille::Points(0.0)))
    }

    fn plan_du_fichier(&self) -> V {
        let mut lignes: Vec<V> = Vec::new();
        if let Some(o) = self.onglet() {
            lignes.extend(self.plan.iter().map(|(nom, profondeur, l, classe)| {
                let signe = match classe {
                    true => icone("classe", 15.0, "alerte"),
                    false => icone("fonction", 15.0, "info"),
                };
                let numero = petit((l + 1).to_string());
                let vers = Msg::Aller(o.chemin.clone(), (*l, 0), 0);
                let creux = marge(*profondeur as f32 * 14.0);
                rang(
                    vec![creux, signe, court(nom).grandir(), numero],
                    vers,
                    nom,
                    false,
                )
            }));
        }
        if lignes.is_empty() {
            lignes.push(vide(
                "Les fonctions et les classes du fichier ouvert s'affichent ici.",
            ));
        }
        defilant(lignes).s(|s| s.interieur = [0.0, 6.0, 6.0, 6.0])
    }

    fn outils_des_fichiers(&self) -> Vec<V> {
        let mut b = Vec::new();
        let visee = self.visee.as_ref();
        if visee.is_some_and(|v| v.starts_with(&self.dossier) && *v != self.dossier) {
            let nom = visee.map(|v| nom_de(v)).unwrap_or_default();
            b.push(outil(
                "renommer",
                format!("Renommer « {nom} »"),
                Msg::NommerEntree,
            ));
            b.push(outil(
                "corbeille",
                format!("Mettre « {nom} » à la corbeille"),
                Msg::SupprimerEntree,
            ));
        }
        b.push(outil_de("fichier_neuf", Cmd::NouveauFichier));
        b.push(outil_de("dossier_neuf", Cmd::NouveauDossier));
        b
    }

    fn sans_dossier_ouvert(&self) -> V {
        let principal = variante(
            bouton("Ouvrir un dossier", Msg::Faire(Cmd::OuvrirDossier)),
            "principal",
        );
        let boutons = colonne(vec![
            principal,
            bouton("Créer un projet", Msg::Faire(Cmd::NouveauProjet)),
        ]);
        colonne(vec![
            vide("Aucun dossier n'est ouvert. Un projet Feron est un dossier : ouvrez le vôtre, ou créez-en un."),
            boutons.s(|s| (s.espace, s.interieur) = (8.0, [0.0, 10.0, 0.0, 10.0])),
        ])
        .grandir()
    }

    /// La boîte à outils du dessin, puis tout ce qu'il contient.
    fn elements_du_dessin(&self) -> Vec<V> {
        const FAMILLES: [(&str, &[&str]); 3] = [
            (
                "Disposition",
                &["Colonne", "Ligne", "Grille", "Carte", "Défilant", "Ressort"],
            ),
            ("Contenu", &["Titre", "Texte", "Progression", "Séparateur"]),
            ("Saisie et action", &["Bouton", "Champ", "Case", "Curseur"]),
        ];
        let dessine = self.onglet().filter(|o| o.mode != Mode::Code);
        let Some((o, d)) = dessine.and_then(|o| Some((o, o.dessin.as_ref().ok()?))) else {
            return vec![
                vide("Ouvrez un dessin, ou passez en mode Dessin : ce qui peut s'y poser s'affichera ici."),
                colonne(vec![bouton(
                    "Dessiner une interface",
                    Msg::Faire(Cmd::NouveauDessin),
                )])
                .s(|s| s.interieur = [0.0, 10.0, 0.0, 10.0]),
            ];
        };
        let outil = |genre: &&'static str| {
            let mut v = discret(genre, Msg::Palette(genre))
                .icone(genre)
                .cle(*genre)
                .s(|s| {
                    (s.taille, s.hauteur) = (Some(12.0), Taille::Points(28.0));
                    s.aligner = Some(Aligner::Debut);
                });
            v.n.deplacable = Some(format!("nouveau {genre}"));
            v.nom(format!("Ajouter {genre}"))
        };
        let mut boite = Vec::new();
        for (nom, genres) in FAMILLES {
            boite.push(titre_de_partie(nom));
            boite.push(
                V::nouveau(Genre::Grille, genres.iter().map(outil).collect()).s(|s| {
                    (s.colonnes, s.espace) = (vec![1.0; 2], 2.0);
                    (s.interieur, s.aligner) = ([0.0, 6.0, 0.0, 6.0], Some(Aligner::Etirer));
                }),
            );
        }
        let structure = d.racine.parcourir().into_iter().map(|(chemin, p)| {
            let choisi = chemin == o.choisi;
            let v = ligne(vec![
                marge(chemin.len() as f32 * 12.0),
                icone(
                    p.modele.genre,
                    14.0,
                    if choisi { "accent" } else { "discret" },
                ),
                court(p.modele.genre),
                petit(p.nom()).s(|s| {
                    (s.abreger, s.grandir, s.largeur) = (true, 1.0, Taille::Points(0.0));
                }),
            ])
            .cle(format!("s{}", chemin_ecrit(&chemin)))
            .s(|s| (s.espace, s.interieur, s.rayon) = (6.0, [4.0, 8.0, 4.0, 8.0], Some(4.0)))
            .si(choisi, |v| v.s(|s| s.fond = Some("relief".into())));
            let v = saisissable(v, p, &chemin);
            // Le même élément est aussi dans la page : son nom dit lequel c'est.
            let nom = format!("{} dans la structure", v.n.nom);
            v.nom(nom)
        });
        vec![colonne(vec![
            // Dans une petite fenêtre, la boîte défile et la structure reste.
            defilant(boite).s(|s| (s.grandir, s.hauteur) = (0.0, Taille::Auto)),
            separateur(),
            titre_de_partie("Structure"),
            defilant(structure.collect())
                .cle("structure")
                .s(|s| s.interieur = [0.0, 6.0, 6.0, 6.0]),
        ])
        .cle("elements")
        .grandir()]
    }

    fn fichiers(&self) -> V {
        let mut lignes: Vec<V> = self
            .entrees
            .iter()
            .map(|e| {
                let choisi = self.visee.as_ref() == Some(&e.chemin);
                let ouvert = self.onglets.iter().find(|o| o.chemin == e.chemin);
                let signe = match e.dossier {
                    true => icone("dossier", 15.0, "info"),
                    false => signe_de_fichier(&e.nom),
                };
                // La couleur dit ce qui reste à corriger ou à enregistrer, puis
                // ce qui a changé depuis la dernière version.
                let git = self.signe(&e.chemin).map(|s| match s {
                    'A' | '?' => ("N", "succès"),
                    'U' => ("C", "danger"),
                    'R' | 'C' => ("R", "info"),
                    _ => ("M", "info"),
                });
                let couleur = match ouvert {
                    Some(o) if !o.fautes.is_empty() => Some("danger"),
                    Some(o) if o.modifie() => Some("alerte"),
                    _ => git.map(|g| g.1),
                };
                let mut dedans = vec![
                    marge(e.profondeur as f32 * 14.0),
                    signe_d_ouverture(e.dossier, e.ouvert),
                    signe,
                    court(&e.nom).s(|s| {
                        (s.grandir, s.largeur) = (1.0, Taille::Points(0.0));
                        s.couleur = couleur.map(Into::into);
                    }),
                ];
                if let Some(o) = ouvert.filter(|o| !o.fautes.is_empty()) {
                    dedans.push(
                        petit(o.fautes.len().to_string()).s(|s| s.couleur = Some("danger".into())),
                    );
                }
                if let Some((lettre, couleur)) = git {
                    let signe = if e.dossier { "•" } else { lettre };
                    dedans.push(petit(signe).s(|s| s.couleur = Some(couleur.into())));
                }
                rang(
                    dedans,
                    Msg::Entree(e.chemin.clone(), e.dossier),
                    &e.nom,
                    choisi,
                )
                .cle(e.chemin.to_string_lossy())
                .s(|s| s.interieur = [4.0, 8.0, 4.0, 6.0])
            })
            .collect();
        if lignes.is_empty() {
            lignes.push(vide("Ce dossier est vide."));
        }
        defilant(lignes)
            .cle("arbre")
            .s(|s| s.interieur = [0.0, 6.0, 6.0, 6.0])
    }

    fn recherche_projet(&self, b: &mut Vec<V>) {
        let saisie = champ(
            "Chercher dans le projet",
            &self.projet.mot,
            "Chercher dans le projet",
            Msg::MotProjet,
        );
        b.push(colonne(vec![saisie.cle("mot-projet")]).s(|s| s.interieur = [2.0, 10.0, 6.0, 10.0]));
        let n = self.projet.trouves.len();
        if self.projet.mot.chars().count() > 1 {
            b.push(
                petit(match (n, self.projet.flux.is_some()) {
                    (0, true) => "Recherche en cours".into(),
                    (0, false) => "Aucun résultat".into(),
                    (1, _) => "1 résultat".into(),
                    (n, _) => format!("{n} résultats"),
                })
                .s(|s| s.interieur = [0.0, 10.0, 4.0, 12.0]),
            );
        }
        let mut lignes = Vec::new();
        let mut dernier = None;
        for (i, t) in self.projet.trouves.iter().enumerate().take(300) {
            if dernier != Some(&t.chemin) {
                dernier = Some(&t.chemin);
                let nom = t.chemin.strip_prefix(&self.dossier).unwrap_or(&t.chemin);
                let nom = nom.to_string_lossy();
                lignes.push(
                    ligne(vec![
                        signe_de_fichier(&nom),
                        court(&nom).grandir().s(|s| s.gras = true),
                    ])
                    .s(|s| (s.espace, s.interieur) = (6.0, [8.0, 8.0, 2.0, 6.0])),
                );
            }
            let numero = petit((t.place.0 + 1).to_string()).s(|s| s.largeur = Taille::Points(28.0));
            lignes.push(rang(
                vec![numero, court(&t.extrait).grandir()],
                Msg::Trouve(i),
                &t.extrait,
                false,
            ));
        }
        b.push(
            defilant(lignes)
                .cle("trouves")
                .s(|s| s.interieur = [0.0, 6.0, 6.0, 6.0]),
        );
    }

    fn centre(&self) -> V {
        let mut b = Vec::new();
        if !self.onglets.is_empty() {
            b.push(self.rangee_d_onglets());
        }
        match (&self.difference, self.onglet()) {
            (Some(d), _) => b.push(self.vue_de_la_difference(d)),
            (None, Some(o)) => {
                b.push(self.fil_d_ariane(o));
                if o.conflit {
                    let i = self.actif;
                    b.push(
                        ligne(vec![
                            texte("Un autre programme a changé ce fichier.").grandir(),
                            bouton("Reprendre la version du disque", Msg::Recharger(i)),
                            bouton("Garder la mienne", Msg::Garder(i)),
                        ])
                        .s(|s| {
                            (s.espace, s.interieur, s.fond) =
                                (8.0, [8.0, 12.0, 8.0, 12.0], Some("relief".into()))
                        }),
                    );
                }
                if self.cherche.is_some() && self.code_visible() {
                    b.push(self.barre_de_recherche());
                }
                let mut zones = Vec::new();
                if o.mode != Mode::Dessin {
                    zones.push(self.code(o));
                }
                if o.mode != Mode::Code {
                    zones.push(self.dessin(o));
                }
                b.push(V::nouveau(Genre::Ligne, zones).cle("zones").s(|s| {
                    (s.grandir, s.hauteur, s.aligner) =
                        (1.0, Taille::Points(0.0), Some(Aligner::Etirer));
                }));
            }
            (None, None) => b.push(self.accueil()),
        }
        if let Some(bas) = self.bas {
            let bornes = (HAUTEUR_MIN, (self.fenetre.1 - 260.0).max(HAUTEUR_MIN));
            let h = self.hauteur.unwrap_or(self.fenetre.1 * 0.3);
            let h = h.clamp(bornes.0, bornes.1);
            b.push(variante(
                poignee("Hauteur du panneau", Msg::Hauteur, h, bornes),
                "inverse",
            ));
            b.push(self.panneau_du_bas(bas, h));
        }
        colonne(b)
            .cle("centre")
            .s(|s| (s.grandir, s.largeur) = (1.0, Taille::Points(0.0)))
    }

    fn rangee_d_onglets(&self) -> V {
        let mut b = Vec::new();
        for (i, o) in self.onglets.iter().enumerate() {
            let choisi = i == self.actif;
            let fermer = if o.modifie() { "point" } else { "fermer" };
            let fermer =
                outil(fermer, format!("Fermer {}", o.nom()), Msg::FermerOnglet(i)).s(|s| {
                    (s.largeur, s.hauteur) = (Taille::Points(22.0), Taille::Points(22.0));
                    (s.taille, s.rayon) = (Some(11.0), Some(4.0));
                });
            let couleur = match (o.fautes.is_empty(), choisi) {
                (false, _) => "danger",
                (_, true) => "texte",
                _ => "discret",
            };
            let dedans = ligne(vec![
                signe_de_fichier(&o.nom()),
                court(o.nom()).s(|s| s.couleur = Some(couleur.into())),
                fermer,
            ])
            .s(|s| {
                (s.espace, s.hauteur) = (7.0, Taille::Points(33.0));
                s.interieur = [0.0, 6.0, 0.0, 12.0];
            });
            b.push(
                colonne(vec![repere(choisi), dedans])
                    .cle(&o.cle)
                    .nom(o.nom())
                    .sur(Msg::Onglet(i), CLIC)
                    .s(|s| {
                        (s.rayon, s.largeur_max) = (Some(0.0), Some(240.0));
                        s.fond = choisi.then(|| "surface".into());
                    }),
            );
            b.push(filet(Some(35.0)));
        }
        // Sans largeur imposée : la hauteur se mesure sur la place reçue.
        let onglets = ligne(b).s(|s| (s.retour, s.grandir) = (true, 1.0));
        let mut rangee = vec![onglets];
        if let Some(o) = self.onglet().filter(|o| o.feron) {
            let modes = [
                ("code", "Code", Mode::Code),
                ("dessin", "Dessin", Mode::Dessin),
                ("deux", "Code et dessin côte à côte", Mode::Deux),
            ];
            // Leur nom se lit, sauf si la place manque.
            let large = self.place_du_centre() >= 760.0;
            let modes = modes.map(|(dessin, nom, x)| {
                let v = match large {
                    true => outil_nomme(dessin, if x == Mode::Deux { "Les deux" } else { nom }),
                    false => outil(dessin, nom, Msg::Mode(x)),
                };
                allume(v.nom(nom).sur(Msg::Mode(x), CLIC), o.mode == x)
            });
            rangee.push(ligne(modes.into()).cle("modes").s(|s| {
                (s.espace, s.hauteur) = (2.0, Taille::Points(35.0));
                s.interieur = [0.0, 8.0, 0.0, 8.0];
            }));
        }
        ligne(rangee)
            .cle("onglets")
            .s(|s| s.aligner = Some(Aligner::Debut))
    }

    /// Où se trouve le fichier ouvert, depuis le dossier du projet.
    fn fil_d_ariane(&self, o: &Onglet) -> V {
        let mut noms = vec![nom_de(&self.dossier)];
        match o.chemin.strip_prefix(&self.dossier) {
            Ok(c) if self.ouvert => noms.extend(
                c.components()
                    .map(|c| c.as_os_str().to_string_lossy().into_owned()),
            ),
            _ => noms = vec![o.chemin.display().to_string()],
        }
        let mut b = Vec::new();
        for nom in noms {
            if !b.is_empty() {
                b.push(icone("plié", 10.0, "discret"));
            }
            b.push(petit(nom).s(|s| s.abreger = true));
        }
        ligne(b).cle("ou").s(|s| {
            (s.espace, s.hauteur) = (5.0, Taille::Points(24.0));
            (s.interieur, s.fond) = ([0.0, 14.0, 0.0, 14.0], Some("surface".into()));
            s.rayon = Some(0.0);
        })
    }

    fn accueil(&self) -> V {
        let choix = [
            ("Ouvrir un dossier", "dossier", Cmd::OuvrirDossier),
            ("Créer un projet", "projet", Cmd::NouveauProjet),
            ("Écrire un programme", "fichier_neuf", Cmd::NouveauFichier),
            ("Dessiner une interface", "dessin", Cmd::NouveauDessin),
        ];
        let ligne_de = |dessin, nom: &str, c: Cmd| {
            let r = COMMANDES.iter().find(|(x, ..)| *x == c).map_or("", |x| x.2);
            let mut b = vec![icone(dessin, 17.0, "accent"), texte(nom).grandir()];
            if !r.is_empty() {
                b.push(touche(&en_touches(r)));
            }
            rang(b, Msg::Faire(c), nom, false)
                .s(|s| (s.espace, s.interieur) = (12.0, [7.0, 10.0, 7.0, 10.0]))
        };
        let partie = |nom: &str, lignes: Vec<V>| {
            let mut b = vec![titre_de_partie(nom)];
            b.extend(lignes);
            colonne(b).s(|s| (s.largeur, s.espace) = (Taille::Points(330.0), 2.0))
        };
        let commencer = choix.map(|(nom, dessin, c)| ligne_de(dessin, nom, c));
        let aller = [
            (Cmd::OuvrirFichier, "recherche"),
            (Cmd::Palette, "commandes"),
            (Cmd::ChercherProjet, "fichiers"),
            (Cmd::Raccourcis, "clavier"),
        ]
        .map(|(c, dessin)| {
            let nom = COMMANDES.iter().find(|(x, ..)| *x == c).map_or("", |x| x.1);
            ligne_de(dessin, nom, c)
        });
        let entete = ligne(vec![
            icone("feron", 64.0, "texte"),
            colonne(vec![
                texte("Feron IDE").s(|s| (s.taille, s.gras) = (Some(30.0), true)),
                texte("Écrire, dessiner, exécuter et déboguer en français.")
                    .s(|s| s.couleur = Some("discret".into())),
            ])
            .s(|s| s.espace = 2.0),
        ])
        .s(|s| s.espace = 18.0);
        let recents: Vec<V> = (self.recents.iter())
            .filter(|r| !self.ouvert || **r != self.dossier)
            .map(|r| {
                let ou = r.parent().map(|p| p.display().to_string());
                let noms = colonne(vec![
                    court(nom_de(r)),
                    petit(ou.unwrap_or_default()).s(|s| s.abreger = true),
                ])
                .s(|s| (s.grandir, s.largeur) = (1.0, Taille::Points(0.0)));
                rang(
                    vec![icone("dossier", 17.0, "info"), noms],
                    Msg::Rouvrir(r.clone()),
                    &format!("Rouvrir {}", r.display()),
                    false,
                )
                .cle(r.to_string_lossy())
                .s(|s| (s.espace, s.interieur) = (12.0, [5.0, 10.0, 5.0, 10.0]))
            })
            .collect();
        let commencer = partie("Commencer", commencer.into());
        let aller = partie("Retrouver", aller.into());
        let parties = ligne(match recents.is_empty() {
            true => vec![commencer, aller],
            false => vec![
                colonne(vec![commencer, aller]).s(|s| s.espace = 14.0),
                partie("Projets récents", recents),
            ],
        })
        .s(|s| {
            (s.espace, s.retour, s.aligner) = (28.0, true, Some(Aligner::Debut));
        });
        let ensemble = colonne(vec![entete, parties]).s(|s| {
            (s.espace, s.largeur_max) = (26.0, Some(690.0));
        });
        colonne(vec![ensemble]).cle("accueil").s(|s| {
            s.defiler = true;
            (s.grandir, s.interieur, s.fond) = (1.0, [32.0; 4], Some("surface".into()));
            (s.repartir, s.aligner, s.rayon) = (Repartir::Centre, Some(Aligner::Centre), Some(0.0));
        })
    }

    fn barre_de_recherche(&self) -> V {
        let Some(c) = &self.cherche else {
            return colonne(Vec::new());
        };
        let trouves = match (c.mot.is_empty(), c.nombre) {
            (true, _) => String::new(),
            (_, 0) => "Aucun".into(),
            (_, n) => format!("{n} trouvé{}", if n > 1 { "s" } else { "" }),
        };
        ligne(vec![
            champ("Chercher", &c.mot, "Chercher", Msg::Mot)
                .cle("mot")
                .grandir(),
            petit(trouves).s(|s| s.largeur = Taille::Points(70.0)),
            outil_de("monter", Cmd::Precedent),
            outil_de("descendre", Cmd::Suivant),
            champ("Remplacer par", &c.neuf, "Remplacer par", Msg::Neuf)
                .cle("neuf")
                .grandir(),
            outil("remplacer", "Remplacer", Msg::Remplacer),
            discret("Tout", Msg::RemplacerTout).nom("Tout remplacer"),
            outil("fermer", "Fermer la recherche", Msg::FinirRecherche),
        ])
        .cle("recherche")
        .s(|s| {
            (s.espace, s.interieur, s.fond) = (6.0, [6.0, 10.0, 6.0, 10.0], Some("relief".into()));
            s.rayon = Some(0.0);
        })
    }

    fn code(&self, o: &Onglet) -> V {
        let mut v = V::nouveau(Genre::Editeur, Vec::new())
            .cle(&o.cle)
            .nom(format!("Programme {}", o.nom()))
            .sur(Msg::Editeur(o.cle.clone()), CHANGEMENT | CURSEUR | MARGE);
        v.n.valeur = Valeur::Texte(o.texte.clone());
        v.n.editeur = Some(Rc::new(Editeur {
            colorer: o
                .feron
                .then_some(couleurs::programme as fn(&str) -> ecran::editeur::Couleurs),
            fautes: o.fautes.iter().map(|f| (f.place, f.longueur)).collect(),
            points: self
                .points
                .get(&o.chemin)
                .into_iter()
                .flatten()
                .copied()
                .collect(),
            arret: self.arret_dans(&o.chemin),
            lecture: false,
            liste: self.completion.is_some(),
            fantome: self.suite_soufflee(),
            miniature: true,
            marques: o.touchees.clone(),
            ..Editeur::default()
        }));
        v.s(|s| (s.grandir, s.largeur, s.taille) = (1.0, Taille::Points(0.0), Some(self.taille)))
    }

    // ------------------------------------------------------------ Conversation

    fn conversation(&self, l: f32) -> V {
        let Some((c, (e, echange))) = self.causerie.as_ref().zip(self.interlocuteur()) else {
            return colonne(vec![vide("Cette extension n'est plus installée.")])
                .s(|s| s.largeur = Taille::Points(l));
        };
        let mut entete = vec![
            icone("conversation", 15.0, "accent"),
            court(&e.nom).s(|s| {
                (s.gras, s.grandir, s.largeur) = (true, 1.0, Taille::Points(0.0));
            }),
            outil(
                "plus",
                "Commencer une autre conversation",
                Msg::NouvelleConversation,
            ),
        ];
        let absent = self.absents.contains(&e.id);
        let terminal = self.terminal_de_l_assistant().filter(|_| !absent);
        if let Some((id, n)) = &terminal {
            entete.push(outil(
                "commandes",
                "Ouvrir dans un terminal",
                Msg::Ordre(id.clone(), *n),
            ));
        }
        entete.push(outil(
            "fermer",
            "Fermer la conversation",
            Msg::FermerCauserie,
        ));
        let mut b = vec![ligne(entete).s(|s| {
            (s.hauteur, s.espace) = (Taille::Points(36.0), 4.0);
            s.interieur = [0.0, 6.0, 0.0, 12.0];
        })];
        let mut fil = Vec::new();
        if c.fil.is_empty() {
            fil.push(self.debut_de_conversation(e));
        }
        for (i, p) in c.fil.iter().enumerate() {
            fil.push(self.propos(i, p, terminal.as_ref()));
        }
        if c.attend() {
            match c.en_cours.trim().is_empty() {
                true => fil.push(petit("Réfléchit…").cle("attente")),
                false => fil.push(self.reponse("en-cours", &c.en_cours)),
            }
        }
        b.push(defilant(fil).cle("fil").s(|s| {
            (s.espace, s.interieur) = (12.0, [8.0, 14.0, 12.0, 14.0]);
        }));
        if !c.retouches.is_empty() && !c.attend() {
            b.push(self.relecture(&c.retouches));
        }
        if let Some(logiciel) = e.logiciel.as_ref().filter(|_| absent) {
            b.push(
                colonne(vec![
                    texte(format!("Il manque le logiciel {}.", logiciel.nom)),
                    variante(
                        bouton(
                            &format!("Installer {}", logiciel.nom),
                            Msg::InstallerLogiciel(e.id.clone()),
                        ),
                        "principal",
                    ),
                ])
                .s(|s| (s.espace, s.interieur) = (8.0, [10.0, 14.0, 14.0, 14.0])),
            );
        } else {
            b.push(self.redaction(c, echange, &e.nom));
        }
        colonne(b)
            .cle("conversation")
            .s(|s| s.largeur = Taille::Points(l))
    }

    /// Ce que l'assistant a changé, à garder ou à annuler.
    fn relecture(&self, retouches: &[Retouche]) -> V {
        let titre = match retouches.len() {
            1 => "1 fichier changé".to_string(),
            n => format!("{n} fichiers changés"),
        };
        let mini = |t: &str, msg| {
            bouton(t, msg).s(|s| (s.taille, s.hauteur) = (Some(12.0), Taille::Points(26.0)))
        };
        let mut b = vec![ligne(vec![
            court(&titre).s(|s| (s.gras, s.grandir, s.largeur) = (true, 1.0, Taille::Points(0.0))),
            mini("Tout annuler", Msg::Juger(None, false)),
            variante(mini("Tout garder", Msg::Juger(None, true)), "principal"),
        ])
        .s(|s| (s.espace, s.interieur) = (6.0, [0.0, 0.0, 4.0, 8.0]))];
        let compte = |t: String, couleur: &str| petit(t).s(|s| s.couleur = Some(couleur.into()));
        let lignes = retouches.iter().enumerate().map(|(i, r)| {
            let nom = nom_de(&r.chemin);
            rang(
                vec![
                    signe_de_fichier(&nom),
                    court(&nom).s(|s| (s.grandir, s.largeur) = (1.0, Taille::Points(0.0))),
                    petit(r.mot()),
                    compte(format!("+{}", r.ajoutees), "succès"),
                    compte(format!("−{}", r.retirees), "danger"),
                    outil(
                        "fermer",
                        format!("Annuler les changements de « {nom} »"),
                        Msg::Juger(Some(i), false),
                    ),
                    outil(
                        "valide",
                        format!("Garder les changements de « {nom} »"),
                        Msg::Juger(Some(i), true),
                    ),
                ],
                Msg::Relire(i),
                &format!("Relire {nom}"),
                false,
            )
            .cle(format!("retouche-{}", r.chemin.display()))
            .s(|s| s.interieur = [1.0, 0.0, 1.0, 8.0])
        });
        // Une longue liste défile, et laisse voir la conversation.
        let liste = colonne(lignes.collect()).cle("retouches").s(|s| {
            s.defiler = true;
            s.hauteur = Taille::Points(28.0 * retouches.len().min(5) as f32);
        });
        b.push(liste);
        colonne(b).cle("relecture").s(|s| {
            s.interieur = [8.0, 10.0, 8.0, 6.0];
            (s.fond, s.rayon) = (Some("surface".into()), Some(0.0));
        })
    }

    /// Ce qu'on voit avant le premier message.
    fn debut_de_conversation(&self, e: &Extension) -> V {
        let mut b = vec![
            texte("Parlez de votre projet").s(|s| (s.taille, s.gras) = (Some(17.0), true)),
            petit("Posez une question, ou demandez un changement. Le fichier ouvert et les lignes choisies sont indiqués à l'assistant."),
        ];
        let amorces = [
            "Explique-moi ce programme.",
            "Cherche les erreurs dans ce programme.",
            "Écris les essais de ce programme.",
        ];
        b.extend(amorces.map(|t| {
            rang(
                vec![icone("envoyer", 13.0, "accent"), texte(t).grandir()],
                Msg::Amorce(t),
                t,
                false,
            )
            .s(|s| (s.bordure, s.espace) = (true, 8.0))
        }));
        if let Some(l) = &e.logiciel {
            b.push(petit(&l.avertissement));
        }
        colonne(b)
            .cle("debut")
            .s(|s| (s.espace, s.interieur) = (10.0, [14.0, 0.0, 0.0, 0.0]))
    }

    fn propos(&self, i: usize, p: &Propos, terminal: Option<&(String, usize)>) -> V {
        let cle = format!("propos-{i}");
        match p {
            Propos::Moi(t) => colonne(vec![texte(t)]).cle(cle).s(|s| {
                (s.fond, s.rayon) = (Some("relief".into()), Some(8.0));
                s.interieur = [9.0, 12.0, 9.0, 12.0];
            }),
            Propos::Lui(t) => self.reponse(&cle, t),
            Propos::Geste(t, chemin) => {
                let suite = vec![
                    icone("valide", 13.0, "discret"),
                    petit(t).s(|s| {
                        (s.abreger, s.grandir, s.largeur) = (true, 1.0, Taille::Points(0.0));
                    }),
                ];
                let v = match chemin {
                    Some(c) => rang(suite, Msg::Ouvrir(c.clone()), t, false),
                    None => ligne(suite).s(|s| s.espace = 6.0),
                };
                v.cle(cle).s(|s| s.interieur = [2.0, 4.0, 2.0, 0.0])
            }
            Propos::Note(t) => petit(t).cle(cle),
            Propos::Faute(t) => {
                let mut b = vec![texte(t).s(|s| s.couleur = Some("danger".into()))];
                // Un compte à relier, un accord à donner : cela se fait là-bas.
                if let Some((id, n)) = terminal {
                    b.push(ligne(vec![bouton(
                        "Ouvrir dans un terminal",
                        Msg::Ordre(id.clone(), *n),
                    )]));
                }
                colonne(b).cle(cle).s(|s| s.espace = 8.0)
            }
        }
    }

    /// Une réponse mise en page : titres, listes et programmes.
    fn reponse(&self, cle: &str, t: &str) -> V {
        let mut b = Vec::new();
        for (k, m) in morceaux(t).into_iter().enumerate() {
            b.push(match m {
                Morceau::Texte(t) => texte(t),
                Morceau::Titre(t) => texte(t).s(|s| (s.taille, s.gras) = (Some(14.0), true)),
                Morceau::Puce(retrait, signe, t) => {
                    let signe = texte(signe).s(|s| {
                        s.largeur = Taille::Points(20.0);
                        s.couleur = Some("accent".into());
                    });
                    let mot = texte(t).grandir();
                    ligne(vec![signe, mot]).s(|s| {
                        s.aligner = Some(Aligner::Debut);
                        s.interieur = [0.0, 0.0, 0.0, 4.0 + 16.0 * retrait.min(4) as f32];
                    })
                }
                Morceau::Code(langue, code) => self.extrait(format!("{cle}-{k}"), &langue, code),
            });
        }
        if cle != "en-cours" {
            b.push(ligne(vec![outil(
                "copier",
                "Copier la réponse",
                Msg::Copier(t.trim().into()),
            )]));
        }
        colonne(b).cle(cle).s(|s| s.espace = 8.0)
    }

    fn extrait(&self, cle: String, langue: &str, code: String) -> V {
        let taille = 12.0_f32;
        // L'éditeur garde une demi-ligne sous la dernière.
        let hauteur = (code.lines().count().max(1) as f32 + 0.5) * (taille * 1.55).round();
        let mut v = V::nouveau(Genre::Editeur, Vec::new())
            .cle(&cle)
            .nom("Programme proposé");
        v.n.valeur = Valeur::Texte(code.clone());
        v.n.editeur = Some(Rc::new(Editeur {
            colorer: matches!(langue, "feron" | "fe")
                .then_some(couleurs::programme as fn(&str) -> ecran::editeur::Couleurs),
            lecture: true,
            ..Editeur::default()
        }));
        let v = v.s(|s| (s.hauteur, s.taille) = (Taille::Points(hauteur), Some(taille)));
        let titre = match langue {
            "" | "|" => String::new(),
            "fe" => "feron".into(),
            l => l.into(),
        };
        let mut tete = vec![petit(titre).grandir()];
        tete.push(outil(
            "copier",
            "Copier ce texte",
            Msg::Copier(code.clone()),
        ));
        if langue != "|" && self.code_visible() {
            let dans = "Écrire à la place du curseur";
            tete.push(outil("entrer", dans, Msg::Inserer(code)));
        }
        colonne(vec![
            ligne(tete)
                .s(|s| (s.hauteur, s.interieur) = (Taille::Points(28.0), [0.0, 4.0, 0.0, 12.0])),
            separateur(),
            colonne(vec![v]).s(|s| s.interieur = [8.0, 4.0, 0.0, 0.0]),
        ])
        .s(|s| (s.bordure, s.rayon) = (true, Some(8.0)))
    }

    /// Le champ où l'on écrit, et ce que l'assistant recevra avec.
    fn redaction(&self, c: &Conversation, echange: &extensions::Echange, nom: &str) -> V {
        let mut saisie = champ(
            &format!("Message à {nom}"),
            &c.saisie,
            "Écrivez à l'assistant",
            Msg::Demande,
        )
        .cle("demande")
        .s(|s| (s.hauteur, s.rayon) = (Taille::Auto, Some(8.0)));
        saisie.n.plusieurs = true;
        let mut bas: Vec<V> = Vec::new();
        for (n, p) in echange.modes.iter().enumerate() {
            let nom = match p.aide.is_empty() {
                true => p.nom.clone(),
                false => format!("{} : {}", p.nom, p.aide),
            };
            bas.push(
                allume(discret(&p.nom, Msg::Permis(n)), n == c.mode)
                    .nom(nom)
                    .s(|s| (s.taille, s.hauteur) = (Some(12.0), Taille::Points(26.0))),
            );
        }
        bas.push(ressort());
        bas.push(match c.attend() {
            true => outil("arrêter", "Arrêter la réponse", Msg::SeTaire)
                .s(|s| s.couleur = Some("danger".into())),
            false => variante(
                outil("envoyer", "Envoyer (Entrée)", Msg::Envoyer)
                    .s(|s| s.couleur = Some("sur_accent".into())),
                "principal",
            ),
        });
        let mut b = Vec::new();
        if let Some((chemin, lignes)) = self.piece_jointe() {
            let fichier = nom_de(&chemin);
            let quoi = match lignes {
                Some((a, b)) if a != b => format!("{fichier}, lignes {a} à {b}"),
                Some((a, _)) => format!("{fichier}, ligne {a}"),
                None => fichier,
            };
            let mut v = V::nouveau(Genre::Case, Vec::new())
                .sur(Msg::Joindre, CHANGEMENT)
                .cle("joindre")
                .nom(format!("Indiquer {quoi}"));
            v.n.texte = quoi;
            v.n.valeur = Valeur::Oui(c.joindre);
            b.push(v.s(|s| (s.taille, s.couleur) = (Some(12.0), Some("discret".into()))));
        }
        b.push(saisie);
        // Ce que le mode permet se lit sans survoler le bouton.
        if let Some(p) = echange.modes.get(c.mode).filter(|p| !p.aide.is_empty()) {
            b.push(petit(&p.aide));
        }
        b.push(ligne(bas).s(|s| s.espace = 4.0));
        colonne(vec![
            separateur(),
            colonne(b).s(|s| (s.espace, s.interieur) = (7.0, [8.0, 12.0, 10.0, 12.0])),
        ])
    }

    // ------------------------------------------------------------- Panneau bas

    fn panneau_du_bas(&self, bas: Bas, hauteur: f32) -> V {
        let fautes: usize = self.onglets.iter().map(|o| o.fautes.len()).sum();
        let problemes = match fautes {
            0 => "Problèmes".into(),
            n => format!("Problèmes ({n})"),
        };
        let onglet = |nom: &str, b: Bas, cle: &str| {
            let choisi = b == bas;
            let mot = discret(nom, Msg::VoirBas(b)).s(|s| {
                (s.gras, s.hauteur) = (choisi, Taille::Points(32.0));
                s.couleur = Some(if choisi { "texte" } else { "discret" }.into());
            });
            colonne(vec![mot, repere(choisi)]).cle(cle)
        };
        let mut entete = vec![
            onglet("Sortie", Bas::Sortie, "sortie"),
            onglet(&problemes, Bas::Problemes, "problemes"),
            onglet("Terminal", Bas::Terminal, "terminal"),
            ressort(),
        ];
        match bas {
            Bas::Sortie => entete.push(outil("corbeille", "Vider la sortie", Msg::ViderSortie)),
            Bas::Problemes => {}
            Bas::Terminal => {
                if self.terminaux.len() > 1 {
                    entete.extend(self.terminaux.iter().enumerate().map(|(i, t)| {
                        let choisi = i == self.terminal;
                        discret(&t.nom, Msg::VoirTerminal(i)).cle(&t.cle).s(|s| {
                            (s.taille, s.hauteur) = (Some(12.0), Taille::Points(26.0));
                            s.couleur = Some(if choisi { "texte" } else { "discret" }.into());
                            s.fond = choisi.then(|| "relief".into());
                        })
                    }));
                }
                entete.push(outil(
                    "plus",
                    "Nouveau terminal",
                    Msg::Faire(Cmd::NouveauTerminal),
                ));
                entete.push(outil(
                    "corbeille",
                    "Fermer ce terminal et ce qu'il exécute",
                    Msg::FermerTerminal(self.terminal),
                ));
            }
        }
        entete.push(outil("fermer", "Cacher ce panneau", Msg::CacherBas));
        let entete = ligne(entete).s(|s| s.interieur = [0.0, 8.0, 0.0, 6.0]);
        let mut b = vec![entete];
        match bas {
            Bas::Sortie => b.push(self.sortie_du_programme()),
            Bas::Terminal => b.extend(self.terminal_montre().map(|t| self.terminal(t))),
            Bas::Problemes => {
                let mut lignes = Vec::new();
                for o in &self.onglets {
                    lignes.extend(o.fautes.iter().map(|f| {
                        let ou = petit(format!("{}, ligne {}", o.nom(), f.place.0 + 1));
                        let signe = icone("erreur", 15.0, "danger");
                        let vers = Msg::Aller(o.chemin.clone(), f.place, f.longueur);
                        rang(
                            vec![signe, texte(&f.message).grandir(), ou],
                            vers,
                            &f.message,
                            false,
                        )
                    }));
                }
                if lignes.is_empty() {
                    lignes.push(vide("Aucune erreur dans les fichiers ouverts."));
                }
                b.push(defilant(lignes).s(|s| s.interieur = [4.0, 8.0, 4.0, 8.0]));
            }
        }
        if let Some(s) = self.seance.as_ref().filter(|_| bas != Bas::Terminal) {
            let (nom, aide) = match s.arrete {
                true => ("Calculer", "Écrivez une expression, puis Entrée"),
                false => ("Répondre au programme", "Écrivez une réponse, puis Entrée"),
            };
            b.push(
                ligne(vec![
                    icone("commandes", 15.0, "accent"),
                    champ(nom, &self.clavier, aide, Msg::Clavier)
                        .cle("clavier")
                        .grandir(),
                ])
                .s(|s| (s.espace, s.interieur) = (8.0, [6.0, 10.0, 6.0, 12.0])),
            );
        }
        colonne(b)
            .cle("bas")
            .s(|s| s.hauteur = Taille::Points(hauteur))
    }

    fn sortie_du_programme(&self) -> V {
        let mut v = V::nouveau(Genre::Editeur, Vec::new())
            .cle("sortie")
            .nom("Sortie")
            .sur(Msg::Sortie, CURSEUR);
        v.n.valeur = Valeur::Texte(self.sortie.clone());
        v.n.editeur = Some(Rc::new(Editeur {
            colorer: Some(couleurs::sortie),
            lecture: true,
            ..Editeur::default()
        }));
        v.s(|s| {
            (s.grandir, s.hauteur, s.taille) = (1.0, Taille::Points(0.0), Some(self.taille - 1.0))
        })
    }

    fn terminal(&self, t: &super::terminal::Fenetre) -> V {
        let mut v = V::nouveau(Genre::Editeur, Vec::new())
            .cle(&t.cle)
            .nom("Terminal")
            .sur(Msg::Terminal(t.cle.clone()), CHANGEMENT | CURSEUR);
        v.n.valeur = Valeur::Texte(t.texte.clone());
        v.n.editeur = Some(Rc::new(Editeur {
            lecture: true,
            terminal: true,
            couleurs: Some(t.couleurs.clone()),
            curseur: t.ecran.curseur_visible.then(|| t.ecran.place()),
            ..Editeur::default()
        }));
        v.s(|s| {
            (s.grandir, s.hauteur, s.taille) = (1.0, Taille::Points(0.0), Some(self.taille - 1.0))
        })
    }

    fn debogueur(&self) -> V {
        let mut b = Vec::new();
        match &self.seance {
            Some(s) if s.arrete => {
                b.push(
                    ligne(vec![
                        icone("pause", 15.0, "accent"),
                        texte(&s.raison).grandir().s(|s| s.gras = true),
                    ])
                    .s(|s| (s.espace, s.interieur) = (8.0, [2.0, 8.0, 2.0, 8.0])),
                );
                b.push(titre_de_partie("Variables"));
                montrer_les_variables(&s.variables, &mut Vec::new(), &mut b);
                b.push(titre_de_partie("Appels"));
                b.extend(s.cadres.iter().enumerate().map(|(i, c)| {
                    let ou = c.chemin.as_deref().map(nom_de).unwrap_or_default();
                    let ou = petit(format!("{ou}, ligne {}", c.ligne + 1));
                    rang(
                        vec![court(&c.nom).grandir(), ou],
                        Msg::Cadre(i),
                        &c.nom,
                        i == s.choisi,
                    )
                }));
            }
            Some(_) => b.push(vide("Le programme s'exécute.")),
            None => {
                b.push(vide(
                    "Cliquez sur un numéro de ligne pour poser un point d'arrêt : le programme s'y arrêtera, et ses variables s'afficheront ici.",
                ));
                let lancer = bouton("Déboguer ce programme", Msg::Faire(Cmd::Deboguer))
                    .icone("débogueur")
                    .nom(nom_de_commande(Cmd::Deboguer));
                b.push(
                    colonne(vec![variante(lancer, "principal")])
                        .s(|s| s.interieur = [0.0, 10.0, 6.0, 10.0]),
                );
            }
        }
        let points: Vec<V> = self
            .points
            .iter()
            .flat_map(|(chemin, lignes)| lignes.iter().map(move |l| (chemin, *l)))
            .map(|(chemin, l)| {
                let nom = format!("{}, ligne {}", nom_de(chemin), l + 1);
                rang(
                    vec![icone("point", 14.0, "danger"), court(&nom).grandir()],
                    Msg::Aller(chemin.clone(), (l, 0), 0),
                    &nom,
                    false,
                )
            })
            .collect();
        if !points.is_empty() {
            b.push(titre_de_partie("Points d'arrêt"));
            b.extend(points);
        }
        defilant(b)
            .cle("debogueur")
            .s(|s| s.interieur = [0.0, 6.0, 6.0, 6.0])
    }

    // ------------------------------------------------------------------ Dessin

    fn dessin(&self, o: &Onglet) -> V {
        let d = match &o.dessin {
            Ok(d) => d,
            Err(refus) => return self.sans_dessin(o, refus),
        };
        let place = self.place_du_centre();
        // À côté du code, la place se partage.
        let place = if o.mode == Mode::Deux {
            place / 2.0
        } else {
            place
        };
        // À la taille de la fenêtre du programme : une place choisie ici est
        // la même une fois le programme lancé.
        let (large, haut) = o.cadre.as_ref().map_or((960.0, 640.0), |c| c.taille);
        let page = apercu(
            &d.racine,
            Vec::new(),
            &o.choisi,
            self.placement_libre,
            false,
        )
        .s(|s| {
            (s.grandir, s.hauteur, s.hauteur_min) = (0.0, Taille::Auto, haut);
            s.largeur = Taille::Auto;
            s.fond = s.fond.take().or(Some("fond".into()));
            s.rayon = Some(s.rayon.unwrap_or(4.0));
        });
        // La fenêtre du programme, avec sa barre, posée sur un plan de travail.
        let page = colonne(vec![barre_de_la_fenetre(o), separateur(), page]).s(|s| {
            (s.largeur, s.bordure, s.rayon) = (Taille::Points(large), true, Some(6.0));
            s.fond = Some("surface".into());
        });
        let bord = if place < 420.0 { 12.0 } else { 28.0 };
        let page = defilant(vec![page]).cle("page").s(|s| {
            (s.interieur, s.fond) = ([bord; 4], Some("relief".into()));
            (s.rayon, s.defiler_large) = (Some(0.0), true);
        });
        let atelier = colonne(vec![self.barre_du_dessin(o, d, place), separateur(), page]);
        let reglages = self.reglages_de_la_piece(o, d);
        let ensemble = match place >= 540.0 {
            // Étroit : les réglages passent sous la page.
            false => colonne(vec![
                atelier.s(|s| (s.grandir, s.hauteur) = (1.0, Taille::Points(0.0))),
                separateur(),
                reglages.s(|s| (s.grandir, s.hauteur) = (0.7, Taille::Points(0.0))),
            ]),
            true => {
                let (min, max) = LARGEUR_REGLAGES;
                let bornes = (min, (place - 280.0).clamp(min, max));
                let l = self.largeur_reglages.clamp(bornes.0, bornes.1);
                let trait_ = poignee("Largeur des réglages", Msg::LargeurReglages, l, bornes);
                V::nouveau(
                    Genre::Ligne,
                    vec![
                        atelier.s(|s| (s.grandir, s.largeur) = (1.0, Taille::Points(0.0))),
                        variante(trait_, "inverse").s(|s| s.largeur = Taille::Points(1.0)),
                        reglages.s(|s| s.largeur = Taille::Points(l)),
                    ],
                )
                .s(|s| s.aligner = Some(Aligner::Etirer))
            }
        };
        ensemble
            .cle("dessin")
            .s(|s| (s.grandir, s.largeur) = (1.0, Taille::Points(0.0)))
    }

    /// Largeur laissée au milieu de la fenêtre par les panneaux.
    fn place_du_centre(&self) -> f32 {
        let cote = self.cote.map_or(0.0, |_| self.largeur);
        let causerie = match self.causerie_visible {
            true => self.largeur_causerie,
            false => 0.0,
        };
        self.fenetre.0 - 48.0 - cote - causerie
    }

    /// Au-dessus de la page : ce qui se défait, où l'on est, et ce qui
    /// s'applique à l'élément choisi.
    fn barre_du_dessin(&self, o: &Onglet, d: &Dessin, place: f32) -> V {
        let large = place >= 420.0;
        let mut b = Vec::new();
        if self.cote != Some(Cote::Elements) {
            b.push(outil_de("éléments", Cmd::Elements));
        }
        if large {
            b.extend([
                outil_de("annuler", Cmd::Annuler),
                outil_de("rétablir", Cmd::Retablir),
                filet(Some(18.0)),
            ]);
        }
        // Un clic sur un cadre du chemin le choisit : la souris l'atteint mal
        // quand il est plein.
        let montres = if large { 5 } else { 2 };
        let debut = (o.choisi.len() + 1).saturating_sub(montres);
        let mut chemin = Vec::new();
        for n in debut..=o.choisi.len() {
            let ici: Chemin = o.choisi[..n].to_vec();
            let Some(p) = d.racine.sous(&ici) else { break };
            if !chemin.is_empty() {
                chemin.push(icone("plié", 10.0, "discret"));
            }
            let dernier = n == o.choisi.len();
            let genre = p.modele.genre;
            let pas = discret(genre, Msg::Piece(ici)).nom(format!("Choisir {genre}"));
            chemin.push(pas.s(|s| {
                (s.taille, s.hauteur) = (Some(12.0), Taille::Points(24.0));
                s.interieur = [0.0, 6.0, 0.0, 6.0];
                s.couleur = Some(if dernier { "texte" } else { "discret" }.into());
            }));
        }
        b.push(ligne(chemin).s(|s| {
            (s.grandir, s.largeur) = (1.0, Taille::Points(0.0));
        }));
        let nomme = place >= 900.0;
        let commande = |dessin, court: &str, nom: &str, msg: Msg, oui: bool| {
            let v = match nomme {
                true => outil_nomme(dessin, court).sur(msg, CLIC).nom(nom),
                false => outil(dessin, nom, msg),
            };
            allume(v, oui)
        };
        let libre = self.placement_libre;
        b.push(commande(
            "libre",
            "Placement libre",
            match libre {
                true => "Placement libre : cliquez pour ranger les éléments à la suite",
                false => "Placer librement les éléments à la souris",
            },
            Msg::Placement(!libre),
            libre,
        ));
        let deux = o.mode == Mode::Deux;
        b.push(commande(
            "code",
            if deux {
                "Masquer le code"
            } else {
                "Voir le code"
            },
            match deux {
                true => "Masquer le code du dessin",
                false => "Voir le code du dessin",
            },
            Msg::Mode(if deux { Mode::Dessin } else { Mode::Deux }),
            deux,
        ));
        if !o.choisi.is_empty() {
            b.push(filet(Some(18.0)));
            if large {
                b.push(outil("monter", "Monter", Msg::MonterPiece(true)));
                b.push(outil("descendre", "Descendre", Msg::MonterPiece(false)));
            }
            b.push(outil("copier", "Dupliquer", Msg::Faire(Cmd::Dupliquer)));
            let retirer = outil("corbeille", "Retirer", Msg::RetirerPiece);
            b.push(retirer.s(|s| s.couleur = Some("danger".into())));
        }
        ligne(b).cle("outils du dessin").s(|s| {
            (s.espace, s.hauteur) = (4.0, Taille::Points(34.0));
            (s.interieur, s.fond) = ([0.0, 8.0, 0.0, 8.0], Some("surface".into()));
            s.rayon = Some(0.0);
        })
    }

    fn sans_dessin(&self, o: &Onglet, refus: &Refus) -> V {
        let sans_vue = !o.texte.contains("fonction vue(");
        let mut b = vec![texte(if sans_vue {
            "Ce programme n'a pas encore d'interface"
        } else {
            "Cette interface ne peut pas être dessinée"
        })
        .s(|s| (s.taille, s.gras) = (Some(18.0), true))];
        if !sans_vue {
            b.push(texte(&refus.raison));
        }
        let mut actions = Vec::new();
        if sans_vue {
            actions.push(variante(
                bouton("Ajouter une interface", Msg::AjouterVue),
                "principal",
            ));
        }
        if let Some(l) = refus.ligne.filter(|_| !sans_vue) {
            let l = l.saturating_sub(1);
            actions.push(bouton(
                &format!("Voir la ligne {}", l + 1),
                Msg::Aller(o.chemin.clone(), (l, 0), 0),
            ));
        }
        b.push(ligne(actions).s(|s| s.espace = 8.0));
        colonne(b).cle("dessin").s(|s| {
            (s.grandir, s.largeur, s.espace) = (1.0, Taille::Points(0.0), 14.0);
            (s.interieur, s.repartir) = ([32.0; 4], Repartir::Centre);
        })
    }

    fn reglages_de_la_piece(&self, o: &Onglet, d: &Dessin) -> V {
        let mut b = Vec::new();
        if let Some(p) = o.piece() {
            b.push(
                ligne(vec![
                    icone(p.modele.genre, 18.0, "accent"),
                    texte(p.modele.genre).s(|s| (s.taille, s.gras) = (Some(15.0), true)),
                ])
                .s(|s| s.espace = 8.0),
            );
            b.extend(self.actions_de_la_piece(o, d, p));
            if o.choisi.is_empty() {
                b.push(groupe("Fenêtre", reglages_de_la_fenetre(o)));
            }
            let options = reglages(p);
            let partie = |nom: &str| {
                let siennes = options.iter().filter(|(option, _)| famille(option) == nom);
                siennes
                    .map(|(option, etiquette)| reglage(o, p, option, etiquette))
                    .collect::<Vec<_>>()
            };
            let ajouter = |b: &mut Vec<V>, nom: &str, lignes: Vec<V>| {
                if !lignes.is_empty() {
                    b.push(groupe(nom, lignes));
                }
            };
            ajouter(&mut b, "Contenu", partie("Contenu"));
            ajouter(&mut b, "Position", place_de_la_piece(o, p));
            ajouter(&mut b, "Taille", taille_de_la_piece(o, d, p));
            ajouter(&mut b, "Disposition", partie("Disposition"));
            ajouter(&mut b, "Apparence", partie("Apparence"));
        }
        defilant(b).cle("reglages").s(|s| {
            (s.espace, s.interieur) = (10.0, [12.0; 4]);
            (s.grandir, s.hauteur) = (0.0, Taille::Auto);
        })
    }

    /// Ce que l'élément choisi fait aux autres, et ce qu'il pourrait faire.
    fn actions_de_la_piece(&self, o: &Onglet, d: &Dessin, p: &Piece) -> Vec<V> {
        if !p.agit() {
            return Vec::new();
        }
        let bouton_choisi = p.modele.genre == "Bouton";
        let titre = match bouton_choisi {
            true => "Quand on clique",
            false => "Quand sa valeur change",
        };
        let mut b = vec![texte(titre).s(|s| (s.gras, s.interieur) = (true, [6.0, 0.0, 0.0, 0.0]))];
        let nom = p.nom();
        let voir = |l: usize| {
            ligne(vec![discret(
                "Voir le code",
                Msg::Aller(o.chemin.clone(), (l, 0), 0),
            )])
        };
        let ecrites = match &d.actions {
            Ok(a) => a,
            Err(refus) => {
                b.push(petit(&refus.raison));
                b.extend(refus.ligne.map(|l| voir(l.saturating_sub(1))));
                return b;
            }
        };
        if ecrites.autres.iter().any(|(n, _)| *n == nom) {
            b.push(petit("Son geste est écrit à la main dans le code."));
            return b;
        }
        let effets = ecrites.de(&nom).map_or(&[][..], |a| &a.effets);
        for (n, e) in effets.iter().enumerate() {
            b.push(self.effet(o, d, n, e));
        }
        let ouverte = self.proposer.as_ref() == Some(&o.choisi);
        if !ouverte && !(bouton_choisi && effets.is_empty()) {
            b.push(
                ligne(vec![
                    bouton("Ajouter une action", Msg::Proposer).icone("plus"),
                    ressort(),
                ])
                .s(|s| s.espace = 4.0),
            );
            b.extend(ecrites.ligne(&o.texte, &nom).map(voir));
            return b;
        }
        let choix = propositions(&d.racine, p);
        b.push(petit(match choix.is_empty() {
            true => "Ajoutez un champ, une case ou un texte au dessin : ce que le bouton peut en faire s'affichera ici.",
            false => "Choisissez une action, elle s'écrit dans le code :",
        }));
        let lignes = choix.iter().enumerate().map(|(n, c)| {
            rang(
                vec![icone(c.icone, 14.0, "accent"), texte(&c.phrase).grandir()],
                Msg::Agir(n),
                &c.phrase,
                false,
            )
        });
        if !choix.is_empty() {
            b.push(
                colonne(lignes.collect())
                    .cle("propositions d'actions")
                    .s(|s| {
                        (s.bordure, s.rayon, s.interieur) = (true, Some(6.0), [3.0; 4]);
                    }),
            );
        }
        b
    }

    fn effet(&self, o: &Onglet, d: &Dessin, n: usize, e: &Effet) -> V {
        let cle = format!("effet {n}");
        let frappe = o.frappe.as_ref().filter(|(vise, _)| *vise == cle);
        let mut aide = String::new();
        let (phrase, valeur) = match e {
            Effet::Ecrire(v, bouts) if bouts.is_empty() && frappe.is_none() => {
                (format!("Vider « {v} »"), None)
            }
            Effet::Ecrire(v, bouts) => {
                let mut toutes = d.racine.parcourir().into_iter();
                let source = toutes.find(|(_, p)| p.modele.genre == "Champ");
                if let Some((_, p)) = source {
                    aide = format!("{{{}}} est remplacé par sa valeur", p.nom());
                }
                (format!("Écrire dans « {v} »"), Some(en_phrase(bouts)))
            }
            Effet::Mettre(v, t) if t == "vrai" => (format!("Cocher « {v} »"), None),
            Effet::Mettre(v, t) if t == "faux" => (format!("Décocher « {v} »"), None),
            Effet::Mettre(v, t) => (format!("Mettre « {v} » à"), Some(t.clone())),
            Effet::Augmenter(v, t, _) => (format!("Augmenter « {v} » de"), Some(t.clone())),
            Effet::Diminuer(v, t, _) => (format!("Diminuer « {v} » de"), Some(t.clone())),
            Effet::Inverser(v) => (format!("Cocher ou décocher « {v} »"), None),
            Effet::Copier(v, de, _) => (format!("Donner à « {v} » la valeur de « {de} »"), None),
            Effet::Libre(t) => {
                aide = t.lines().map(str::trim).collect::<Vec<_>>().join("\n");
                ("Écrit à la main".into(), None)
            }
        };
        let tete = ligne(vec![
            icone("valide", 14.0, "accent"),
            texte(&phrase).grandir(),
            outil("fermer", format!("Retirer : {phrase}"), Msg::OterEffet(n)),
        ]);
        let mut b = vec![tete.s(|s| s.espace = 6.0)];
        if let Some(v) = valeur {
            let ecrit = frappe.map_or(v, |(_, t)| t.clone());
            b.push(champ(&phrase, &ecrit, "", Msg::Effet(n)).cle("valeur"));
        }
        if !aide.is_empty() {
            b.push(petit(&aide));
        }
        colonne(b)
            .cle(format!("{cle} {}", chemin_ecrit(&o.choisi)))
            .s(|s| s.espace = 4.0)
    }

    // -------------------------------------------------------- Au-dessus du reste

    fn propositions(&self) -> Option<V> {
        const VUES: usize = 8;
        let c = self.completion.as_ref()?;
        if !self.code_visible() {
            return None;
        }
        let premier = (c.rang + 1).saturating_sub(VUES);
        let mut lignes: Vec<V> = c
            .choix
            .iter()
            .enumerate()
            .skip(premier)
            .take(VUES)
            .map(|(i, p)| {
                let (sorte, signe) = match p.sorte {
                    2 | 3 => ("fonction", icone("fonction", 15.0, "info")),
                    5 => ("champ", icone("point", 15.0, "succès")),
                    7 => ("classe", icone("classe", 15.0, "alerte")),
                    9 => ("module", icone("projet", 15.0, "succès")),
                    14 => ("mot-clé", icone("commandes", 15.0, "accent")),
                    _ => ("nom", icone("point", 15.0, "discret")),
                };
                rang(
                    vec![signe, court(&p.mot).grandir(), petit(sorte)],
                    Msg::Proposition(i),
                    &p.mot,
                    i == c.rang,
                )
            })
            .collect();
        let mut hauteur = lignes.len() as f32 * 27.0 + 10.0;
        if let Some(p) = c.choix.get(c.rang) {
            let aide = [p.detail.as_str(), p.aide.as_str()]
                .into_iter()
                .filter(|t| !t.is_empty());
            let aide = aide.collect::<Vec<_>>().join("\n");
            if !aide.is_empty() {
                hauteur += 30.0 + aide.len() as f32 / 50.0 * 17.0;
                lignes.push(separateur());
                lignes.push(vide(&aide));
            }
        }
        let (x, y) = self.place_libre(380.0, hauteur);
        Some(pose(lignes, x, y, 380.0).cle("propositions"))
    }

    fn explication(&self) -> Option<V> {
        let b = self.bulle.as_ref()?;
        let lignes = b.texte.chars().filter(|c| *c == '\n').count() as f32
            + b.texte.chars().count() as f32 / 70.0;
        let (x, y) = self.place_libre(500.0, 60.0 + lignes * 19.0);
        let contenu = vec![
            texte(&b.texte).s(|s| s.interieur = [8.0, 10.0, 4.0, 10.0]),
            ligne(vec![discret("Fermer", Msg::FermerAide)]),
        ];
        let mut v = pose(contenu, x, y, 500.0).cle("explication");
        v.enfants[0].n.annoncer = true;
        Some(v)
    }

    /// Sous le curseur, ou au-dessus si le bas de la fenêtre est trop près.
    fn place_libre(&self, l: f32, h: f32) -> (f32, f32) {
        let (x, y, ligne) = self.curseur;
        let dessous = y + ligne + 4.0;
        let y = match dessous + h > self.fenetre.1 && y > h {
            true => y - h - 4.0,
            false => dessous,
        };
        (x.min(self.fenetre.0 - l - 8.0).max(0.0), y.max(0.0))
    }

    fn vue_du_dialogue(&self, d: &Dialogue) -> V {
        let titre = |t: &str| texte(t).s(|s| (s.taille, s.gras) = (Some(17.0), true));
        let boutons = |b: Vec<V>| ligne(b).s(|s| (s.espace, s.repartir) = (8.0, Repartir::Fin));
        let renoncer = || bouton("Annuler", Msg::Renoncer);
        let oui = |t: &str| variante(bouton(t, Msg::Accepter), "principal");
        let faute = |b: &mut Vec<V>, e: &str| {
            if !e.is_empty() {
                let mut v = texte(e).s(|s| s.couleur = Some("danger".into()));
                v.n.annoncer = true;
                b.push(v);
            }
        };
        let mut largeur = 440.0;
        let (nom, b) = match d {
            Dialogue::Saisie {
                quoi,
                texte: ecrit,
                erreur,
            } => {
                let (nom, aide, bouton) = match quoi {
                    Saisie::Fichier(_, false) => ("Nouveau fichier", "essai.fe", "Créer"),
                    Saisie::Fichier(_, true) => {
                        ("Nouveau dessin d'interface", "fenêtre.fe", "Créer")
                    }
                    Saisie::Dossier(_) => ("Nouveau dossier", "Nom du dossier", "Créer"),
                    Saisie::Projet(_) => ("Nouveau projet", "Nom du projet", "Créer"),
                    Saisie::Nom(_) => ("Renommer", "Nouveau nom", "Renommer"),
                    Saisie::Ligne => ("Aller à une ligne", "Numéro", "Aller"),
                    Saisie::Bibliotheque => ("Installer une bibliothèque", "pandas", "Installer"),
                    Saisie::Branche => ("Nouvelle branche", "calcul-de-la-tva", "Créer"),
                    Saisie::Symbole(_) => {
                        ("Renommer dans tout le projet", "Nouveau nom", "Renommer")
                    }
                    Saisie::Question(id, n) => {
                        largeur = 560.0;
                        let e = self.extensions.iter().find(|e| e.id == *id);
                        let o = e.and_then(|e| e.ordres.get(*n));
                        match o {
                            Some(o) => (
                                o.nom.as_str(),
                                o.demande.as_deref().unwrap_or_default(),
                                "Lancer",
                            ),
                            None => ("Extension", "", "Lancer"),
                        }
                    }
                };
                let mut b = vec![titre(nom)];
                if let Saisie::Fichier(ou, _) | Saisie::Dossier(ou) | Saisie::Projet(ou) = quoi {
                    b.push(petit(format!("Dans {}", ou.display())));
                }
                if *quoi == Saisie::Branche {
                    let ici = self.branche.as_deref().unwrap_or("la version actuelle");
                    b.push(petit(format!(
                        "À partir de {ici}. Vos fichiers ne changent pas."
                    )));
                }
                b.push(champ(nom, ecrit, aide, Msg::Champ).cle("dialogue"));
                faute(&mut b, erreur);
                b.push(boutons(vec![renoncer(), oui(bouton)]));
                (nom, b)
            }
            Dialogue::Choix {
                liste,
                texte: ecrit,
                rang: choisi,
            } => {
                const VUES: usize = 12;
                largeur = 620.0;
                let (nom, aide) = match liste {
                    Liste::Branches(_) => {
                        ("Changer de branche", "Nom d'une branche, ou d'une nouvelle")
                    }
                    Liste::Fichiers(_) => (
                        "Ouvrir un fichier du projet",
                        "Nom d'un fichier, ou > pour une commande",
                    ),
                    Liste::Commandes => ("Toutes les commandes", "Nom d'une commande"),
                    Liste::Themes(_) => ("Choisir un thème", "Nom d'un thème"),
                    Liste::Extraits(_) => ("Insérer un extrait", "Nom d'un extrait"),
                };
                let mut c = champ(nom, ecrit, aide, Msg::Champ).cle("dialogue");
                c.n.editeur = Some(Rc::new(Editeur {
                    liste: true,
                    ..Editeur::default()
                }));
                let choix = self.choix();
                let premier = (choisi + 1).saturating_sub(VUES);
                let mut b = vec![c];
                b.extend(choix.iter().enumerate().skip(premier).take(VUES).map(
                    |(i, (nom, detail, n))| {
                        let mut dedans = Vec::new();
                        match liste {
                            Liste::Fichiers(_) => dedans.push(signe_de_fichier(nom)),
                            Liste::Branches(b) => dedans.push(match b.get(*n) {
                                Some(b) if b.ici => icone("valide", 15.0, "succès"),
                                Some(_) => icone("branche", 15.0, "info"),
                                None => icone("plus", 15.0, "accent"),
                            }),
                            Liste::Themes(_) => dedans.push(match *n == self.theme {
                                true => icone("valide", 15.0, "succès"),
                                false => icone("thème", 15.0, "discret"),
                            }),
                            Liste::Commandes | Liste::Extraits(_) => {}
                        }
                        dedans.push(court(nom).grandir());
                        match *liste == Liste::Commandes && !detail.is_empty() {
                            true => dedans.push(touche(detail)),
                            false => dedans.push(petit(detail)),
                        }
                        rang(dedans, Msg::Choix(i), nom, i == *choisi)
                    },
                ));
                if choix.is_empty() {
                    b.push(vide("Aucun résultat"));
                }
                (nom, b)
            }
            Dialogue::Promettre {
                titre: question,
                detail,
                commande,
                oui: mot,
                quoi,
            } => {
                largeur = 480.0;
                let mut b = vec![titre(question), texte(detail)];
                if !commande.is_empty() {
                    b.push(texte(commande).s(|s| {
                        (s.fond, s.rayon) = (Some("relief".into()), Some(6.0));
                        s.interieur = [8.0, 10.0, 8.0, 10.0];
                    }));
                }
                let faire = match quoi {
                    Promesse::Retirer(_) => variante(bouton(mot, Msg::Accepter), "danger"),
                    _ => oui(mot),
                };
                b.push(boutons(vec![renoncer(), faire]));
                (question.as_str(), b)
            }
            Dialogue::Dossier {
                ici,
                texte: ecrit,
                erreur,
                pour,
            } => {
                largeur = 560.0;
                let logo = *pour == Pour::Logo;
                let (nom, mot) = match pour {
                    Pour::Extension => ("Installer depuis un dossier", "Choisir ce dossier"),
                    Pour::Projet => ("Ouvrir un dossier", "Ouvrir ce dossier"),
                    Pour::Logo => ("Choisir le logo de la fenêtre", "Choisir cette image"),
                };
                let mut b = vec![
                    titre(nom),
                    champ(
                        if logo { "Image" } else { "Dossier" },
                        ecrit,
                        "Chemin complet",
                        Msg::Champ,
                    )
                    .cle("dialogue"),
                ];
                faute(&mut b, erreur);
                let entrees = contenu(ici);
                let mut lignes = Vec::new();
                if logo {
                    // Les images d'abord : souvent, le logo est déjà là.
                    let images = entrees.iter().filter(|(_, nom, dossier)| {
                        !dossier && nom.to_lowercase().ends_with(".png")
                    });
                    lignes.extend(images.take(200).map(|(chemin, nom, _)| {
                        rang(
                            vec![icone("image", 15.0, "accent"), court(nom).grandir()],
                            Msg::Logo(chemin.clone()),
                            nom,
                            false,
                        )
                        .cle(format!("image {nom}"))
                    }));
                    if lignes.is_empty() {
                        lignes.push(vide("Pas d'image PNG dans ce dossier."));
                    }
                }
                match ici.parent() {
                    Some(p) => lignes.push(rang(
                        vec![texte("Dossier parent")],
                        Msg::Descendre(p.into()),
                        "Dossier parent",
                        false,
                    )),
                    // À la racine d'un disque : proposer les autres.
                    None => lignes.extend(
                        ('C'..='Z')
                            .map(|l| format!("{l}:\\"))
                            .filter(|d| Path::new(d).is_dir())
                            .map(|d| {
                                rang(
                                    vec![texte(format!("Disque {d}"))],
                                    Msg::Descendre(d.clone().into()),
                                    &d,
                                    false,
                                )
                            }),
                    ),
                }
                lignes.extend(entrees.into_iter().filter(|e| e.2).take(500).map(
                    |(chemin, nom, _)| {
                        rang(
                            vec![icone("dossier", 15.0, "info"), court(&nom).grandir()],
                            Msg::Descendre(chemin),
                            &nom,
                            false,
                        )
                        .cle(&nom)
                    },
                ));
                b.push(
                    defilant(lignes)
                        .cle("dossiers")
                        .s(|s| (s.grandir, s.hauteur) = (0.0, Taille::Points(300.0))),
                );
                let pose = self.onglet().is_some_and(|o| o.logo.is_some());
                let mut choix = vec![renoncer(), oui(mot)];
                if logo && pose {
                    choix.insert(1, bouton("Retirer le logo", Msg::RetirerLogo));
                }
                b.push(boutons(choix));
                (nom, b)
            }
            Dialogue::Supprimer(c) => {
                let question = format!("Mettre « {} » à la corbeille ?", nom_de(c));
                let mut b = vec![titre(&question)];
                if self
                    .onglets
                    .iter()
                    .any(|o| o.modifie() && o.chemin.starts_with(c))
                {
                    b.push(texte("Des changements non enregistrés seront perdus."));
                }
                b.push(boutons(vec![
                    renoncer(),
                    variante(bouton("Mettre à la corbeille", Msg::Accepter), "danger"),
                ]));
                ("Supprimer", b)
            }
            Dialogue::Abandonner(c) => {
                let quoi = match c.sorte {
                    '?' => "Ce fichier neuf ira à la corbeille.",
                    _ => "Le fichier reviendra à son état précédent. Celui d'aujourd'hui ira à la corbeille.",
                };
                let question = format!("Abandonner les changements de « {} » ?", c.chemin);
                let b = vec![
                    titre(&question),
                    texte(quoi),
                    boutons(vec![
                        renoncer(),
                        variante(
                            bouton("Abandonner ces changements", Msg::Accepter),
                            "danger",
                        ),
                    ]),
                ];
                ("Abandonner", b)
            }
            Dialogue::ChangerDeBranche(vers) => {
                let modifies = self.onglets.iter().filter(|o| o.modifie()).map(Onglet::nom);
                let b = vec![
                    titre("Enregistrer avant de changer de branche ?"),
                    texte(format!(
                        "Pas encore enregistré : {}.",
                        modifies.collect::<Vec<_>>().join(", ")
                    )),
                    petit(format!("Vous allez sur « {} ».", vers.nom)),
                    boutons(vec![renoncer(), oui("Enregistrer et changer")]),
                ];
                ("Enregistrer avant de changer de branche ?", b)
            }
            Dialogue::Fermer(_) | Dialogue::Quitter => {
                let quoi = match d {
                    Dialogue::Fermer(i) => {
                        self.onglets.get(*i).map(Onglet::nom).unwrap_or_default()
                    }
                    _ => {
                        let modifies = self.onglets.iter().filter(|o| o.modifie()).map(Onglet::nom);
                        modifies.collect::<Vec<_>>().join(", ")
                    }
                };
                let b = vec![
                    titre("Enregistrer avant de fermer ?"),
                    texte(quoi),
                    boutons(vec![
                        renoncer(),
                        variante(bouton("Ne pas enregistrer", Msg::Refuser), "danger"),
                        oui("Enregistrer"),
                    ]),
                ];
                ("Enregistrer avant de fermer ?", b)
            }
            Dialogue::Raccourcis => {
                largeur = 560.0;
                let lignes = COMMANDES
                    .iter()
                    .filter(|c| !c.2.is_empty())
                    .map(|(_, nom, r)| {
                        ligne(vec![texte(nom).grandir(), touche(&en_touches(r))])
                            .s(|s| s.interieur = [3.0, 8.0, 3.0, 8.0])
                    });
                let b = vec![
                    titre("Raccourcis du clavier"),
                    defilant(lignes.collect())
                        .s(|s| (s.grandir, s.hauteur) = (0.0, Taille::Points(420.0))),
                    boutons(vec![bouton("Fermer", Msg::Renoncer)]),
                ];
                ("Raccourcis du clavier", b)
            }
        };
        let sorte = match d {
            Dialogue::Saisie { .. } => "saisie",
            Dialogue::Choix { .. } => "choix",
            Dialogue::Dossier { .. } => "dossier",
            _ => "question",
        };
        V::nouveau(Genre::Dialogue, b)
            .cle(sorte)
            .nom(nom)
            .sur(Msg::Renoncer, FERMETURE)
            .s(|s| {
                (s.largeur, s.largeur_max) = (Taille::Points(largeur), Some(largeur));
                // Une liste se lit serrée ; une question respire.
                (s.espace, s.interieur) = match d {
                    Dialogue::Choix { .. } => (3.0, [10.0; 4]),
                    _ => (12.0, [20.0; 4]),
                };
            })
    }
}

/// Le haut de la fenêtre dessinée : son logo au coin gauche, puis son titre.
fn barre_de_la_fenetre(o: &Onglet) -> V {
    let image = o.logo.as_ref().and_then(|(_, i)| i.clone());
    let logo = match image {
        Some(i) => {
            let mut v = discret("", Msg::ChoisirLogo).nom("Changer le logo de la fenêtre");
            v.n.image = Some(i);
            v.s(|s| (s.largeur, s.taille) = (Taille::Points(30.0), Some(16.0)))
        }
        None => bouton("Logo", Msg::ChoisirLogo)
            .icone("image")
            .nom("Choisir le logo de la fenêtre")
            .s(|s| s.taille = Some(12.0)),
    };
    let ecrit = o.cadre.as_ref().and_then(|c| c.titre.clone());
    let sans = o
        .chemin
        .file_stem()
        .map(|n| n.to_string_lossy().into_owned());
    let titre = court(ecrit.or(sans).unwrap_or_default()).s(|s| s.taille = Some(12.0));
    // Un clic sur le titre montre les réglages de la fenêtre.
    let titre = rang(
        vec![titre],
        Msg::Piece(Vec::new()),
        "Titre de la fenêtre",
        false,
    );
    let signe = |nom| icone(nom, 12.0, "discret");
    ligne(vec![
        logo.s(|s| s.hauteur = Taille::Points(24.0)),
        titre.s(|s| (s.grandir, s.largeur) = (1.0, Taille::Points(0.0))),
        signe("réduire"),
        signe("agrandir"),
        signe("fermer"),
    ])
    .cle("barre de la fenêtre")
    .s(|s| {
        (s.espace, s.hauteur) = (10.0, Taille::Points(34.0));
        s.interieur = [0.0, 12.0, 0.0, 6.0];
    })
}

fn reglages_de_la_fenetre(o: &Onglet) -> Vec<V> {
    let Some(c) = &o.cadre else {
        return vec![petit(
            "Ce programme n'ouvre pas de fenêtre : « lancer(vue) » lui en donne une.",
        )];
    };
    let mut b = Vec::new();
    let mut etiquette = petit("Titre");
    etiquette.n.muet = true;
    if c.titre_calcule {
        b.push(petit("Son titre est calculé par le programme."));
    } else {
        let ecrit = c.titre.clone().unwrap_or_default();
        b.push(
            colonne(vec![
                etiquette,
                champ("Titre de la fenêtre", &ecrit, "Feron", Msg::TitreDeFenetre).cle("valeur"),
            ])
            .s(|s| s.espace = 3.0),
        );
    }
    for (en_largeur, option, nom, v) in [
        (true, "fenêtre largeur", "Largeur de la fenêtre", c.taille.0),
        (
            false,
            "fenêtre hauteur",
            "Hauteur de la fenêtre",
            c.taille.1,
        ),
    ] {
        let frappe = o.frappe.as_ref().filter(|(vise, _)| vise == option);
        let ecrit = frappe.map_or(v.to_string(), |(_, t)| t.clone());
        let mut etiquette = petit(nom);
        etiquette.n.muet = true;
        let zone = champ(nom, &ecrit, "", Msg::TailleDeFenetre(en_largeur));
        b.push(
            colonne(vec![etiquette, zone.cle("valeur")])
                .cle(option)
                .s(|s| s.espace = 3.0),
        );
    }
    match &o.logo {
        None => {
            b.push(ligne(vec![
                bouton("Choisir un logo", Msg::ChoisirLogo).icone("image"),
                ressort(),
            ]));
            b.push(petit(
                "Une image PNG. Elle paraît aussi dans la barre des tâches.",
            ));
        }
        Some((nom, image)) => {
            b.push(
                ligne(vec![
                    bouton("Changer le logo", Msg::ChoisirLogo).icone("image"),
                    discret("Retirer le logo", Msg::RetirerLogo),
                ])
                .s(|s| (s.espace, s.retour) = (4.0, true)),
            );
            b.push(petit(match image {
                Some(_) => nom.clone(),
                None => format!("« {nom} » est introuvable ou n'est pas une image PNG."),
            }));
        }
    }
    b
}

fn montrer_les_variables(variables: &[Variable], chemin: &mut Vec<usize>, lignes: &mut Vec<V>) {
    for (i, v) in variables.iter().enumerate() {
        chemin.push(i);
        let marge = marge((chemin.len() - 1) as f32 * 14.0);
        let signe = signe_d_ouverture(v.numero > 0, v.ouverte);
        let nom = court(&v.nom).s(|s| s.couleur = Some("info".into()));
        let valeur = court(&v.valeur).s(|s| {
            (s.grandir, s.largeur) = (1.0, Taille::Points(0.0));
        });
        let ecrit = format!("{} {}", v.nom, v.valeur);
        lignes.push(rang(
            vec![marge, signe, nom, valeur],
            Msg::Variable(chemin.clone()),
            &ecrit,
            false,
        ));
        if v.ouverte {
            montrer_les_variables(&v.enfants, chemin, lignes);
        }
        chemin.pop();
    }
}

/// Où l'élément choisi est posé, et de quoi remettre à la suite ceux d'un cadre.
fn place_de_la_piece(o: &Onglet, p: &Piece) -> Vec<V> {
    let noms = [
        ("gauche", "Depuis la gauche"),
        ("haut", "Depuis le haut"),
        ("droite", "Depuis la droite"),
        ("bas", "Depuis le bas"),
    ];
    let ecrites = noms.iter().filter(|(option, _)| p.brute(option).is_some());
    let mut b: Vec<V> = match o.choisi.is_empty() {
        true => Vec::new(),
        false => ecrites
            .map(|(option, nom)| reglage(o, p, option, nom))
            .collect(),
    };
    if !b.is_empty() {
        b.push(petit(
            "Les flèches du clavier déplacent aussi l'élément d'un point, et de dix avec Maj.",
        ));
    }
    if p.enfants.iter().any(Piece::libre) {
        b.push(ligne(vec![
            bouton("Ranger les éléments à la suite", Msg::Ranger)
                .icone("Colonne")
                .s(|s| s.taille = Some(12.0)),
            ressort(),
        ]));
    }
    b
}

/// La largeur et la hauteur de l'élément choisi : selon son contenu, toute la
/// place, ou une mesure.
fn taille_de_la_piece(o: &Onglet, d: &Dessin, p: &Piece) -> Vec<V> {
    let (large, haut) = axes_reglables(p, &o.choisi);
    let parent = o.choisi.split_last().and_then(|(_, c)| d.racine.sous(c));
    let parent = parent.map_or("", |p| p.modele.genre);
    let mut b = Vec::new();
    for (en_largeur, option, nom) in [(true, "largeur", "Largeur"), (false, "hauteur", "Hauteur")] {
        if !(if en_largeur { large } else { haut }) {
            continue;
        }
        let ecrite = taille_de(p, option);
        let libre = p.libre();
        let grandit = !libre
            && match p.nombre("grandir") {
                Some(n) => n > 0.0,
                None => p.modele.genre == "Défilant",
            };
        let remplit =
            ecrite == Some(Taille::Part(1.0)) || grandit && dessin::dans_l_axe(parent, en_largeur);
        let frappe = o.frappe.as_ref().filter(|(vise, _)| vise == option);
        let fixe = !remplit && p.brute(option).is_some() || frappe.is_some();
        let choix = [
            (
                "Auto",
                !remplit && !fixe,
                Msg::Tailler(en_largeur, Taille::Auto),
            ),
            (
                "Remplir",
                remplit && !fixe,
                Msg::Tailler(en_largeur, Taille::Part(1.0)),
            ),
            ("Fixe", fixe, Msg::Fixer(en_largeur)),
        ]
        .into_iter()
        // Posé librement, il n'a pas de hauteur à remplir.
        .filter(|(t, ..)| *t != "Remplir" || en_largeur || !libre)
        .map(|(t, choisi, msg)| {
            variante(bouton(t, msg), if choisi { "principal" } else { "" })
                .nom(format!("{nom} : {t}"))
                .s(|s| (s.taille, s.hauteur) = (Some(12.0), Taille::Points(28.0)))
        });
        let mut lignes = vec![
            petit(nom),
            ligne(choix.collect()).s(|s| (s.espace, s.retour) = (4.0, true)),
        ];
        if fixe {
            let actuelle = p.texte(option).or(p.brute(option).map(Into::into));
            let ecrit = frappe.map(|(_, t)| t.clone()).or(actuelle);
            lignes.push(
                champ(
                    nom,
                    &ecrit.unwrap_or_default(),
                    "120 ou 50%",
                    Msg::Reglage(option),
                )
                .cle("valeur"),
            );
        }
        b.push(
            colonne(lignes)
                .cle(format!("{option} {}", chemin_ecrit(&o.choisi)))
                .s(|s| s.espace = 3.0),
        );
    }
    // Une part précise, écrite dans le code, reste réglable.
    if p.brute("grandir").is_some_and(|g| !matches!(g, "0" | "1")) {
        b.push(reglage(o, p, "grandir", "Part de la place libre"));
    }
    if !b.is_empty() {
        b.push(petit(
            "Tirez aussi les poignées autour de l'élément. Deux clics sur un bord : taille automatique.",
        ));
    }
    b
}

fn reglage(o: &Onglet, p: &Piece, option: &'static str, nom: &str) -> V {
    let brute = p.brute(option).unwrap_or_default();
    // La clé suit l'élément : le champ ne garde pas le texte d'un autre.
    let cle = format!("{option} {}", chemin_ecrit(&o.choisi));
    let choix = |noms: Vec<(&str, &str)>, choisi: &str| {
        let boutons = noms.into_iter().map(|(t, valeur)| {
            variante(
                bouton(t, Msg::Regler(option, valeur.into())),
                if valeur == choisi { "principal" } else { "" },
            )
            .nom(format!("{nom} : {t}"))
            .s(|s| (s.taille, s.hauteur) = (Some(12.0), Taille::Points(28.0)))
        });
        ligne(boutons.collect()).s(|s| (s.espace, s.retour) = (4.0, true))
    };
    let dedans = match nature(option) {
        Nature::Parmi(noms) => {
            let mut tous = vec![("auto", "")];
            tous.extend(noms.iter().map(|n| (*n, *n)));
            choix(tous, &p.texte(option).unwrap_or_default())
        }
        Nature::Oui => choix(
            vec![("non", ""), ("oui", "vrai")],
            if brute == "vrai" { "vrai" } else { "" },
        ),
        n => {
            let texte = matches!(n, Nature::Texte);
            let actuelle = if texte {
                p.texte(option).unwrap_or_default()
            } else {
                brute.to_string()
            };
            let ecrit = match &o.frappe {
                Some((vise, ecrit)) if *vise == option => ecrit.clone(),
                _ => actuelle,
            };
            champ(
                nom,
                &ecrit,
                if texte { "" } else { "auto" },
                Msg::Reglage(option),
            )
            .cle("valeur")
        }
    };
    let mut etiquette = petit(nom);
    etiquette.n.muet = true;
    colonne(vec![etiquette, dedans])
        .cle(cle)
        .s(|s| s.espace = 3.0)
}
