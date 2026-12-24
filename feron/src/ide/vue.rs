//! Ce que montre la fenêtre. Chaque élément porte le message que son geste
//! envoie ; `Ide::vue` les range dans l'ordre où le moteur les numérote.

use super::dessin::{Chemin, Piece};
use super::fichiers::contenu;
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
    .s(|s| (s.taille, s.hauteur) = (Some(13.0), Taille::Points(30.0)))
}

fn variante(mut v: V, nom: &str) -> V {
    v.n.variante = nom.into();
    v
}

fn discret(t: &str, msg: Msg) -> V {
    variante(bouton(t, msg), "discret")
}

fn commande(t: &str, c: Cmd) -> V {
    let (_, nom, raccourci) = COMMANDES
        .iter()
        .find(|(x, ..)| *x == c)
        .copied()
        .unwrap_or((c, t, ""));
    let nom = match raccourci {
        "" => nom.to_string(),
        r => format!("{nom} ({})", en_touches(r)),
    };
    discret(t, Msg::Faire(c)).nom(nom)
}

fn onglets(noms: Vec<(String, Msg, bool)>) -> V {
    let boutons = noms.into_iter().map(|(nom, msg, choisi)| {
        discret(&nom, msg)
            .cle(nom.split(' ').next().unwrap_or_default())
            .si(choisi, |v| {
                v.s(|s| (s.fond, s.gras) = (Some("surface".into()), true))
            })
    });
    ligne(boutons.collect()).s(|s| {
        (s.espace, s.interieur, s.fond, s.rayon) =
            (2.0, [3.0; 4], Some("relief".into()), Some(8.0));
    })
}

fn champ(nom: &str, valeur: &str, indication: &str, msg: Msg) -> V {
    let mut v = V::nouveau(Genre::Champ, Vec::new())
        .sur(msg, CHANGEMENT | VALIDATION)
        .nom(nom);
    v.n.valeur = Valeur::Texte(valeur.into());
    v.n.indication = indication.into();
    v.s(|s| (s.taille, s.hauteur) = (Some(13.0), Taille::Points(32.0)))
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
        .s(|s| (s.espace, s.interieur, s.rayon) = (6.0, [4.0, 8.0, 4.0, 8.0], Some(6.0)))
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
        "Titre" | "Texte" => &[
            ("écrit", "Texte"),
            ("taille", "Taille"),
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
    let place = [
        ("largeur", "Largeur"),
        ("hauteur", "Hauteur"),
        ("grandir", "Part de la place libre"),
    ];
    propres.iter().chain(cadre).chain(&place).copied().collect()
}

/// Reporte sur l'aperçu les options comprises.
fn habiller(p: &Piece, s: &mut Style) {
    let n = |o: &str| p.nombre(o);
    let points = |o: &str| n(o).map(Taille::Points);
    s.largeur = points("largeur").unwrap_or(s.largeur);
    s.hauteur = points("hauteur").unwrap_or(s.hauteur);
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
fn apercu(p: &Piece, chemin: Chemin, choisi: &Chemin) -> V {
    let vise = chemin == *choisi;
    if p.modele.cadre {
        let mut enfants: Vec<V> = p
            .enfants
            .iter()
            .enumerate()
            .map(|(i, e)| {
                let mut c = chemin.clone();
                c.push(i);
                apercu(e, c, choisi)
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
        let v = V::nouveau(genre, enfants).s(|s| {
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
                (s.hauteur_min, s.largeur_min) = (36.0, 36.0);
                if s.interieur == [0.0; 4] {
                    s.interieur = [9.0; 4];
                }
            }
            s.contour = vise.then(|| "accent".into());
        });
        return saisissable(v, p, &chemin);
    }
    let nom = p.nom();
    let dedans = match p.modele.genre {
        "Titre" => texte(&nom).s(|s| (s.taille, s.gras) = (Some(24.0), true)),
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
        _ => texte(&nom).s(|s| s.taille = None),
    };
    let dedans = dedans.s(|s| habiller(p, s)).s(|s| s.grandir = 0.0);
    let mut v = colonne(vec![dedans]).s(|s| {
        s.grandir = p.nombre("grandir").unwrap_or(0.0);
        s.contour = vise.then(|| "accent".into());
        s.rayon = Some(6.0);
        match p.modele.genre {
            // Trop fins pour la souris sans cette marge.
            "Séparateur" => s.interieur = [6.0, 0.0, 6.0, 0.0],
            "Ressort" => s.grandir = 1.0,
            _ => {}
        }
    });
    v.n.fige = true;
    saisissable(v, p, &chemin)
}

// ------------------------------------------------------------------ Fenêtre

impl Ide {
    pub fn vue(&mut self) -> Noeud {
        let mut corps = Vec::new();
        if let Some(c) = self.cote {
            corps.push(self.panneau(c));
        }
        corps.push(self.centre());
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
        tout.extend(self.explication());
        tout.extend(self.dialogue.as_ref().map(|d| self.vue_du_dialogue(d)));
        let mut messages = Vec::new();
        let racine = V::nouveau(Genre::Pile, tout).grandir().poser(&mut messages);
        self.messages = messages;
        racine
    }

    fn barre(&self) -> V {
        let mut b = vec![
            texte("Feron IDE").s(|s| {
                (s.gras, s.couleur, s.largeur) = (true, Some("accent".into()), Taille::Points(68.0))
            }),
            discret(&nom_de(&self.dossier), Msg::Faire(Cmd::OuvrirDossier))
                .nom("Ouvrir un autre dossier"),
            commande("Nouveau", Cmd::NouveauFichier),
            commande("Dessiner", Cmd::NouveauDessin),
            commande("Enregistrer", Cmd::Enregistrer),
        ];
        if let Some(o) = self.onglet().filter(|o| o.feron) {
            let modes = [
                ("Code", Mode::Code),
                ("Dessin", Mode::Dessin),
                ("Les deux", Mode::Deux),
            ];
            b.push(onglets(
                modes
                    .map(|(n, x)| (n.into(), Msg::Mode(x), o.mode == x))
                    .into(),
            ));
        }
        b.push(colonne(Vec::new()).grandir());
        match &self.seance {
            Some(s) if s.arrete => b.extend([
                variante(commande("Continuer", Cmd::Deboguer), "principal"),
                commande("Pas suivant", Cmd::PasSuivant),
                commande("Entrer", Cmd::Entrer),
                commande("Sortir", Cmd::Sortir),
            ]),
            Some(s) if s.deboguer => b.push(commande("Pause", Cmd::Pause)),
            Some(_) => {}
            None if self.commande.is_some() => {}
            None => b.extend([
                variante(commande("Exécuter", Cmd::Executer), "principal"),
                commande("Déboguer", Cmd::Deboguer),
                commande("Essais", Cmd::Tester),
            ]),
        }
        if self.seance.is_some() || self.commande.is_some() {
            b.push(variante(commande("Arrêter", Cmd::Arreter), "danger"));
        }
        b.push(commande("Commandes", Cmd::Palette));
        ligne(b).s(|s| {
            (s.espace, s.interieur, s.fond) = (6.0, [7.0, 12.0, 7.0, 12.0], Some("surface".into()))
        })
    }

    fn etat(&self) -> V {
        let mut b = vec![court(&self.message)
            .s(|s| (s.taille, s.grandir, s.largeur) = (Some(12.0), 1.0, Taille::Points(0.0)))];
        b[0].n.annoncer = true;
        if let Some(o) = self.onglet() {
            if self.code_visible() {
                b.push(petit(format!(
                    "Ligne {}, colonne {}",
                    self.place.0 + 1,
                    self.place.1 + 1
                )));
            }
            b.push(petit(if o.crlf {
                "Fins de ligne Windows"
            } else {
                "UTF-8"
            }));
            if o.feron {
                let t = match o.fautes.len() {
                    0 => "Aucune erreur".into(),
                    1 => "1 erreur".into(),
                    n => format!("{n} erreurs"),
                };
                let v = discret(&t, Msg::VoirBas(Bas::Problemes));
                b.push(v.si(!o.fautes.is_empty(), |v| {
                    v.s(|s| s.couleur = Some("danger".into()))
                }));
            }
        }
        b.push(discret(
            &format!("Thème {}", THEMES[self.theme].nom),
            Msg::Faire(Cmd::Theme),
        ));
        ligne(b).s(|s| {
            (s.espace, s.interieur, s.fond) = (14.0, [2.0, 12.0, 2.0, 12.0], Some("surface".into()))
        })
    }

    fn panneau(&self, c: Cote) -> V {
        let noms = [
            ("Fichiers", Cote::Fichiers),
            ("Chercher", Cote::Recherche),
            ("Plan", Cote::Plan),
        ];
        let mut b = vec![onglets(
            noms.map(|(n, x)| (n.into(), Msg::VoirCote(x), c == x))
                .into(),
        )];
        match c {
            Cote::Fichiers => self.fichiers(&mut b),
            Cote::Recherche => self.recherche_projet(&mut b),
            Cote::Plan => {
                let mut lignes: Vec<V> = Vec::new();
                if let Some(o) = self.onglet() {
                    lignes.extend(self.plan.iter().map(|(nom, profondeur, l, classe)| {
                        let marge = colonne(Vec::new())
                            .s(|s| s.largeur = Taille::Points(*profondeur as f32 * 12.0));
                        let sorte = petit(if *classe { "classe" } else { "fonction" });
                        let vers = Msg::Aller(o.chemin.clone(), (*l, 0), 0);
                        rang(vec![marge, court(nom).grandir(), sorte], vers, nom, false)
                    }));
                }
                if lignes.is_empty() {
                    lignes.push(vide(
                        "Les fonctions et les classes du fichier ouvert s'affichent ici.",
                    ));
                }
                b.push(defilant(lignes));
            }
        }
        colonne(b).cle("cote").s(|s| {
            (s.largeur, s.espace, s.interieur) = (Taille::Points(250.0), 8.0, [8.0; 4]);
            s.bordure = true;
            s.rayon = Some(0.0);
        })
    }

    fn fichiers(&self, b: &mut Vec<V>) {
        b.push(
            ligne(vec![
                discret("+ Fichier", Msg::Faire(Cmd::NouveauFichier)),
                discret("+ Dossier", Msg::Faire(Cmd::NouveauDossier)),
            ])
            .s(|s| s.espace = 2.0),
        );
        let mut lignes: Vec<V> = self
            .entrees
            .iter()
            .map(|e| {
                let marge = colonne(Vec::new())
                    .s(|s| s.largeur = Taille::Points(e.profondeur as f32 * 12.0));
                let signe = match (e.dossier, e.ouvert) {
                    (true, true) => "−",
                    (true, false) => "+",
                    _ => "",
                };
                let signe = petit(signe).s(|s| s.largeur = Taille::Points(10.0));
                let choisi = self.visee.as_ref() == Some(&e.chemin);
                let nom = court(&e.nom)
                    .grandir()
                    .si(e.dossier, |v| v.s(|s| s.gras = true));
                rang(
                    vec![marge, signe, nom],
                    Msg::Entree(e.chemin.clone(), e.dossier),
                    &e.nom,
                    choisi,
                )
                .cle(e.chemin.to_string_lossy())
            })
            .collect();
        if lignes.is_empty() {
            lignes.push(vide("Ce dossier est vide."));
        }
        b.push(defilant(lignes).cle("arbre"));
        if self
            .visee
            .as_ref()
            .is_some_and(|v| v.starts_with(&self.dossier) && *v != self.dossier)
        {
            let actions = vec![
                discret("Renommer", Msg::NommerEntree),
                discret("Supprimer", Msg::SupprimerEntree),
            ];
            b.push(ligne(actions).s(|s| s.espace = 2.0));
        }
    }

    fn recherche_projet(&self, b: &mut Vec<V>) {
        b.push(
            champ(
                "Chercher dans le projet",
                &self.projet.mot,
                "Chercher dans le projet",
                Msg::MotProjet,
            )
            .cle("mot-projet"),
        );
        let n = self.projet.trouves.len();
        if self.projet.mot.chars().count() > 1 {
            b.push(petit(match (n, self.projet.flux.is_some()) {
                (0, true) => "Recherche en cours".into(),
                (0, false) => "Aucun résultat".into(),
                (1, _) => "1 résultat".into(),
                (n, _) => format!("{n} résultats"),
            }));
        }
        let mut lignes = Vec::new();
        let mut dernier = None;
        for (i, t) in self.projet.trouves.iter().enumerate().take(300) {
            if dernier != Some(&t.chemin) {
                dernier = Some(&t.chemin);
                let nom = t.chemin.strip_prefix(&self.dossier).unwrap_or(&t.chemin);
                lignes.push(
                    court(nom.to_string_lossy())
                        .s(|s| (s.gras, s.interieur) = (true, [8.0, 8.0, 2.0, 8.0])),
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
        b.push(defilant(lignes).cle("trouves"));
    }

    fn centre(&self) -> V {
        let mut b = Vec::new();
        if !self.onglets.is_empty() {
            let noms = self.onglets.iter().enumerate().map(|(i, o)| {
                let choisi = i == self.actif;
                let nom = format!("{}{}", o.nom(), if o.modifie() { " •" } else { "" });
                let ouvrir = discret(&nom, Msg::Onglet(i)).si(choisi, |v| v.s(|s| s.gras = true));
                let fermer = discret("×", Msg::FermerOnglet(i)).nom(format!("Fermer {}", o.nom()));
                ligne(vec![ouvrir, fermer.s(|s| s.largeur = Taille::Points(28.0))])
                    .cle(&o.cle)
                    .s(|s| s.rayon = Some(6.0))
                    .si(choisi, |v| v.s(|s| s.fond = Some("surface".into())))
            });
            b.push(
                ligne(noms.collect())
                    .s(|s| (s.espace, s.interieur, s.retour) = (2.0, [4.0, 8.0, 4.0, 8.0], true)),
            );
        }
        match self.onglet() {
            Some(o) => {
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
            None => b.push(self.accueil()),
        }
        if let Some(bas) = self.bas {
            b.push(self.panneau_du_bas(bas));
        }
        colonne(b)
            .cle("centre")
            .s(|s| (s.grandir, s.largeur) = (1.0, Taille::Points(0.0)))
    }

    fn accueil(&self) -> V {
        let choix = [
            ("Ouvrir un dossier", Cmd::OuvrirDossier),
            ("Créer un projet", Cmd::NouveauProjet),
            ("Écrire un programme", Cmd::NouveauFichier),
            ("Dessiner une interface", Cmd::NouveauDessin),
        ];
        let boutons = choix.iter().enumerate().map(|(i, (nom, c))| {
            variante(
                bouton(nom, Msg::Faire(*c)),
                if i == 0 { "principal" } else { "" },
            )
        });
        let mut b = vec![
            texte("Que voulez-vous faire ?").s(|s| (s.taille, s.gras) = (Some(24.0), true)),
            ligne(boutons.collect()).s(|s| (s.espace, s.retour) = (10.0, true)),
            petit("Ou choisissez un fichier à gauche."),
        ];
        b.extend(
            [Cmd::OuvrirFichier, Cmd::Palette, Cmd::Raccourcis]
                .iter()
                .filter_map(|c| {
                    let (_, nom, r) = COMMANDES.iter().find(|(x, ..)| x == c)?;
                    Some(petit(format!("{nom} : {}", en_touches(r))))
                }),
        );
        colonne(b).cle("accueil").s(|s| {
            (s.grandir, s.espace, s.interieur) = (1.0, 16.0, [48.0; 4]);
            s.repartir = Repartir::Centre;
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
            discret("Précédent", Msg::Faire(Cmd::Precedent)),
            discret("Suivant", Msg::Faire(Cmd::Suivant)),
            champ("Remplacer par", &c.neuf, "Remplacer par", Msg::Neuf)
                .cle("neuf")
                .grandir(),
            discret("Remplacer", Msg::Remplacer),
            discret("Tout", Msg::RemplacerTout).nom("Tout remplacer"),
            discret("×", Msg::FinirRecherche).nom("Fermer la recherche"),
        ])
        .cle("recherche")
        .s(|s| {
            (s.espace, s.interieur, s.fond) = (6.0, [6.0, 10.0, 6.0, 10.0], Some("surface".into()))
        })
    }

    fn code(&self, o: &Onglet) -> V {
        let mut v = V::nouveau(Genre::Editeur, Vec::new())
            .cle(&o.cle)
            .nom(format!("Programme {}", o.nom()))
            .sur(Msg::Editeur, CHANGEMENT | CURSEUR | MARGE);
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
        }));
        v.s(|s| (s.grandir, s.largeur, s.taille) = (1.0, Taille::Points(0.0), Some(self.taille)))
    }

    // ------------------------------------------------------------- Panneau bas

    fn panneau_du_bas(&self, bas: Bas) -> V {
        let fautes: usize = self.onglets.iter().map(|o| o.fautes.len()).sum();
        let problemes = if fautes > 0 {
            format!("Problèmes ({fautes})")
        } else {
            "Problèmes".into()
        };
        let noms = vec![
            (
                "Sortie".into(),
                Msg::VoirBas(Bas::Sortie),
                bas == Bas::Sortie,
            ),
            (
                problemes,
                Msg::VoirBas(Bas::Problemes),
                bas == Bas::Problemes,
            ),
            (
                "Débogueur".into(),
                Msg::VoirBas(Bas::Debogueur),
                bas == Bas::Debogueur,
            ),
        ];
        let entete = ligne(vec![
            onglets(noms),
            colonne(Vec::new()).grandir(),
            discret("Vider", Msg::ViderSortie).nom("Vider la sortie"),
            discret("×", Msg::CacherBas).nom("Cacher ce panneau"),
        ])
        .s(|s| s.interieur = [4.0, 8.0, 4.0, 8.0]);
        let mut b = vec![separateur(), entete];
        match bas {
            Bas::Sortie => b.push(self.sortie_du_programme()),
            Bas::Problemes => {
                let mut lignes = Vec::new();
                for o in &self.onglets {
                    lignes.extend(o.fautes.iter().map(|f| {
                        let ou = petit(format!("{}, ligne {}", o.nom(), f.place.0 + 1));
                        let vers = Msg::Aller(o.chemin.clone(), f.place, f.longueur);
                        rang(
                            vec![texte(&f.message).grandir(), ou],
                            vers,
                            &f.message,
                            false,
                        )
                    }));
                }
                if lignes.is_empty() {
                    lignes.push(vide("Aucune erreur dans les fichiers ouverts."));
                }
                b.push(defilant(lignes));
            }
            Bas::Debogueur => b.push(self.debogueur()),
        }
        if let Some(s) = &self.seance {
            let (nom, aide) = match s.arrete {
                true => ("Calculer", "Écrivez une expression, puis Entrée"),
                false => ("Répondre au programme", "Écrivez une réponse, puis Entrée"),
            };
            b.push(
                colonne(vec![
                    champ(nom, &self.clavier, aide, Msg::Clavier).cle("clavier")
                ])
                .s(|s| s.interieur = [6.0, 8.0, 6.0, 8.0]),
            );
        }
        let hauteur = (self.fenetre.1 * 0.32).clamp(150.0, 420.0);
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

    fn debogueur(&self) -> V {
        let Some(s) = &self.seance else {
            return vide(
                "Cliquez sur un numéro de ligne pour poser un point d'arrêt, puis lancez avec F6.",
            );
        };
        if !s.arrete {
            return vide("Le programme s'exécute.");
        }
        let cadres = s.cadres.iter().enumerate().map(|(i, c)| {
            let ou = c.chemin.as_deref().map(nom_de).unwrap_or_default();
            let ou = petit(format!("{ou}, ligne {}", c.ligne + 1));
            rang(
                vec![court(&c.nom).grandir(), ou],
                Msg::Cadre(i),
                &c.nom,
                i == s.choisi,
            )
        });
        let mut pile =
            vec![texte(&s.raison).s(|s| (s.gras, s.interieur) = (true, [2.0, 8.0, 6.0, 8.0]))];
        pile.extend(cadres);
        let mut lignes = Vec::new();
        montrer_les_variables(&s.variables, &mut Vec::new(), &mut lignes);
        V::nouveau(
            Genre::Ligne,
            vec![
                defilant(pile).cle("pile").s(|s| {
                    (s.largeur, s.hauteur, s.grandir) = (Taille::Points(0.0), Taille::Auto, 2.0)
                }),
                defilant(lignes).cle("variables").s(|s| {
                    (s.largeur, s.hauteur, s.grandir) = (Taille::Points(0.0), Taille::Auto, 3.0)
                }),
            ],
        )
        .s(|s| {
            (s.grandir, s.hauteur, s.aligner) = (1.0, Taille::Points(0.0), Some(Aligner::Etirer));
            (s.espace, s.interieur) = (12.0, [0.0, 8.0, 0.0, 8.0]);
        })
    }

    // ------------------------------------------------------------------ Dessin

    fn dessin(&self, o: &Onglet) -> V {
        let d = match &o.dessin {
            Ok(d) => d,
            Err(refus) => return self.sans_dessin(o, refus),
        };
        let palette = dessin::MODELES.iter().map(|m| {
            let mut v = bouton(m.genre, Msg::Palette(m.genre)).cle(m.genre);
            v.n.deplacable = Some(format!("nouveau {}", m.genre));
            v.nom(format!("Ajouter {}", m.genre))
        });
        let palette = ligne(palette.collect()).cle("palette").s(|s| {
            (s.espace, s.retour, s.interieur) = (6.0, true, [8.0, 10.0, 8.0, 10.0]);
            s.fond = Some("surface".into());
        });
        let page = apercu(&d.racine, Vec::new(), &o.choisi).s(|s| {
            (s.grandir, s.hauteur_min) = (1.0, 200.0);
            s.fond = s.fond.take().or(Some("fond".into()));
        });
        let page = defilant(vec![page])
            .cle("page")
            .s(|s| s.interieur = [12.0; 4]);
        let reglages = self.reglages_de_la_piece(o, d);
        let ensemble = match o.mode {
            // À côté du code, la place manque : les réglages passent dessous.
            Mode::Deux => colonne(vec![
                palette,
                page,
                separateur(),
                reglages.s(|s| s.hauteur = Taille::Points((self.fenetre.1 * 0.3).max(170.0))),
            ])
            .grandir(),
            _ => V::nouveau(
                Genre::Ligne,
                vec![
                    colonne(vec![palette, page])
                        .s(|s| (s.grandir, s.largeur) = (1.0, Taille::Points(0.0))),
                    reglages.s(|s| {
                        (s.largeur, s.bordure, s.rayon) = (Taille::Points(270.0), true, Some(0.0))
                    }),
                ],
            )
            .s(|s| s.aligner = Some(Aligner::Etirer)),
        };
        ensemble
            .cle("dessin")
            .s(|s| (s.grandir, s.largeur) = (1.0, Taille::Points(0.0)))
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
            b.push(texte(p.modele.genre).s(|s| (s.taille, s.gras) = (Some(15.0), true)));
            if !o.choisi.is_empty() {
                b.push(
                    ligne(vec![
                        discret("Monter", Msg::MonterPiece(true)),
                        discret("Descendre", Msg::MonterPiece(false)),
                        discret("Dupliquer", Msg::Faire(Cmd::Dupliquer)),
                        variante(bouton("Retirer", Msg::RetirerPiece), "danger"),
                    ])
                    .s(|s| (s.espace, s.retour) = (2.0, true)),
                );
            }
            b.extend(
                reglages(p)
                    .into_iter()
                    .map(|(option, nom)| reglage(o, p, option, nom)),
            );
        }
        b.push(texte("Structure").s(|s| (s.gras, s.interieur) = (true, [10.0, 0.0, 0.0, 0.0])));
        b.extend(d.racine.parcourir().into_iter().map(|(chemin, p)| {
            let marge =
                colonne(Vec::new()).s(|s| s.largeur = Taille::Points(chemin.len() as f32 * 12.0));
            let v = ligne(vec![
                marge,
                court(p.modele.genre),
                petit(p.nom()).s(|s| (s.abreger, s.grandir) = (true, 1.0)),
            ])
            .cle(format!("s{}", chemin_ecrit(&chemin)))
            .s(|s| (s.espace, s.interieur, s.rayon) = (6.0, [3.0, 6.0, 3.0, 6.0], Some(6.0)))
            .si(chemin == o.choisi, |v| {
                v.s(|s| s.fond = Some("relief".into()))
            });
            saisissable(v, p, &chemin)
        }));
        defilant(b).cle("reglages").s(|s| {
            (s.espace, s.interieur) = (8.0, [10.0; 4]);
            (s.grandir, s.hauteur) = (0.0, Taille::Auto);
        })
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
                let sorte = match p.sorte {
                    2 | 3 => "fonction",
                    5 => "champ",
                    7 => "classe",
                    9 => "module",
                    14 => "mot-clé",
                    _ => "nom",
                };
                rang(
                    vec![court(&p.mot).grandir(), petit(sorte)],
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
                    Saisie::Symbole(_) => ("Renommer dans ce fichier", "Nouveau nom", "Renommer"),
                };
                let mut b = vec![titre(nom)];
                if let Saisie::Fichier(ou, _) | Saisie::Dossier(ou) | Saisie::Projet(ou) = quoi {
                    b.push(petit(format!("Dans {}", ou.display())));
                }
                b.push(champ(nom, ecrit, aide, Msg::Champ).cle("dialogue"));
                faute(&mut b, erreur);
                b.push(boutons(vec![renoncer(), oui(bouton)]));
                (nom, b)
            }
            Dialogue::Choix {
                fichiers,
                texte: ecrit,
                rang: choisi,
            } => {
                const VUES: usize = 12;
                largeur = 620.0;
                let nom = if fichiers.is_some() {
                    "Ouvrir un fichier du projet"
                } else {
                    "Toutes les commandes"
                };
                let mut c = champ(nom, ecrit, nom, Msg::Champ).cle("dialogue");
                c.n.editeur = Some(Rc::new(Editeur {
                    liste: true,
                    ..Editeur::default()
                }));
                let choix = self.choix();
                let premier = (choisi + 1).saturating_sub(VUES);
                let mut b = vec![c];
                b.extend(choix.iter().enumerate().skip(premier).take(VUES).map(
                    |(i, (nom, detail, _))| {
                        rang(
                            vec![court(nom).grandir(), petit(detail)],
                            Msg::Choix(i),
                            nom,
                            i == *choisi,
                        )
                    },
                ));
                if choix.is_empty() {
                    b.push(vide("Aucun résultat"));
                }
                (nom, b)
            }
            Dialogue::Dossier {
                ici,
                texte: ecrit,
                erreur,
            } => {
                largeur = 560.0;
                let mut b = vec![
                    titre("Ouvrir un dossier"),
                    champ("Dossier", ecrit, "Chemin du dossier", Msg::Champ).cle("dialogue"),
                ];
                faute(&mut b, erreur);
                let mut lignes = Vec::new();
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
                lignes.extend(contenu(ici).into_iter().filter(|e| e.2).take(500).map(
                    |(chemin, nom, _)| {
                        rang(
                            vec![court(&nom).grandir()],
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
                b.push(boutons(vec![renoncer(), oui("Ouvrir ce dossier")]));
                ("Ouvrir un dossier", b)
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
                        ligne(vec![texte(nom).grandir(), petit(en_touches(r))])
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
            .s(|s| (s.largeur, s.espace, s.interieur) = (Taille::Points(largeur), 12.0, [20.0; 4]))
    }
}

fn montrer_les_variables(variables: &[Variable], chemin: &mut Vec<usize>, lignes: &mut Vec<V>) {
    for (i, v) in variables.iter().enumerate() {
        chemin.push(i);
        let marge =
            colonne(Vec::new()).s(|s| s.largeur = Taille::Points((chemin.len() - 1) as f32 * 14.0));
        let signe = match (v.numero > 0, v.ouverte) {
            (true, true) => "−",
            (true, false) => "+",
            _ => "",
        };
        let signe = petit(signe).s(|s| s.largeur = Taille::Points(10.0));
        let nom = texte(&v.nom).s(|s| s.gras = true);
        let valeur = court(&v.valeur).grandir();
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
