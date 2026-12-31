//! Moteur graphique du module `écran` : traduit les descriptions d'un
//! programme pour la caisse `ecran`, et ses événements dans l'autre sens.

use ecran::arbre::{
    Aligner, Depot, Repartir, CHANGEMENT, CLIC, DEFILEMENT, DEPOT, FERMETURE, VALIDATION,
};
use ecran::depot::Place;
use ecran::moteur::Action;
use ecran::{theme::THEMES, Entree, Genre, Image, Moteur, Noeud, Sortie, Taille, Theme, Touche};
use feron::monde::Bureau;
use feron::valeurs::Valeur;
use std::cell::RefCell;
use std::collections::HashMap;
use std::path::{Path, PathBuf};
use std::rc::Rc;

/// Au-delà, une description se contient sans doute elle-même.
const PROFONDEUR_MAX: usize = 120;
const COTE_MAX: f32 = 8000.0;

/// Fonctions d'un élément : clic, changement, validation, fermeture,
/// défilement, dépôt.
type Fonctions = [Option<Valeur>; 6];

const ACTIONS: [(&str, &str, u8); 6] = [
    ("au_clic", "clic", CLIC),
    ("au_changement", "changement", CHANGEMENT),
    ("à_la_validation", "validation", VALIDATION),
    ("à_la_fermeture", "fermeture", FERMETURE),
    ("au_défilement", "défilement", DEFILEMENT),
    ("au_dépôt", "dépôt", DEPOT),
];

#[derive(Default)]
pub struct Ecran {
    /// Interfaces sans fenêtre, pour les essais et les images. Leur numéro est
    /// négatif.
    essais: RefCell<HashMap<i64, Moteur>>,
    fonctions: RefCell<HashMap<i64, Vec<Fonctions>>>,
    /// Dossier du programme.
    racine: Option<PathBuf>,
}

impl Ecran {
    pub fn nouveau(racine: Option<&Path>) -> Self {
        Self {
            racine: racine.map(Path::to_path_buf),
            ..Self::default()
        }
    }

    /// Une image, cherchée d'ici puis à côté du programme : un logo suit son
    /// programme, d'où qu'on le lance.
    fn lire_logo(&self, v: &Valeur) -> Result<Option<Image>, String> {
        if matches!(v, Valeur::Rien) {
            return Ok(None);
        }
        let ecrit = texte(v, "le logo")?;
        let autre = self.racine.as_ref().map(|r| r.join(&ecrit));
        let chemin = match autre {
            Some(a) if !Path::new(&ecrit).is_file() => a,
            _ => PathBuf::from(&ecrit),
        };
        let octets = std::fs::read(chemin)
            .map_err(|c| format!("impossible de lire le logo « {ecrit} » : {c}"))?;
        Image::lire(&octets)
            .map(Some)
            .map_err(|raison| format!("le logo « {ecrit} » ne convient pas : {raison}"))
    }
}

fn texte(v: &Valeur, quoi: &str) -> Result<String, String> {
    match v {
        Valeur::Texte(t) => Ok(t.to_string()),
        _ => Err(format!("{quoi} doit être un texte, pas {}", v.nom_type())),
    }
}

/// Texte ou nombre court : une clé, une étiquette.
fn mot(v: &Valeur, quoi: &str) -> Result<String, String> {
    match v {
        Valeur::Entier(n) => Ok(n.to_string()),
        Valeur::Grand(n) => Ok(n.to_string()),
        Valeur::Decimal(d) => Ok(d.to_string().replace('.', ",")),
        v => texte(v, quoi),
    }
}

fn nombre(v: &Valeur, quoi: &str) -> Result<f32, String> {
    let n = match v {
        Valeur::Entier(n) => *n as f64,
        Valeur::Grand(n) => n.decimal().unwrap_or(f64::INFINITY),
        Valeur::Decimal(d) => *d,
        _ => return Err(format!("{quoi} doit être un nombre, pas {}", v.nom_type())),
    };
    match n.is_finite() && n.abs() <= 1e15 {
        true => Ok(n as f32),
        false => Err(format!("{quoi} est un nombre hors limites")),
    }
}

fn mesure(v: &Valeur, quoi: &str) -> Result<f32, String> {
    match nombre(v, quoi)? {
        // Au-delà, les places perdraient leur précision au point près.
        n if (0.0..=8e6).contains(&n) => Ok(n),
        _ => Err(format!("{quoi} doit être compris entre 0 et 8 000 000")),
    }
}

fn oui(v: &Valeur, quoi: &str) -> Result<bool, String> {
    match v {
        Valeur::Booleen(b) => Ok(*b),
        _ => Err(format!(
            "{quoi} doit être vrai ou faux, pas {}",
            v.nom_type()
        )),
    }
}

fn suite(v: &Valeur, quoi: &str) -> Result<Vec<Valeur>, String> {
    match v {
        Valeur::Liste(l) if !v.est_ailleurs() => Ok(l.0.borrow().clone()),
        Valeur::Tuple(t) => Ok(t.0.clone()),
        _ => Err(format!("{quoi} doit être une liste, pas {}", v.nom_type())),
    }
}

fn taille(v: &Valeur, quoi: &str) -> Result<Taille, String> {
    let Valeur::Texte(t) = v else {
        return Ok(Taille::Points(mesure(v, quoi)?));
    };
    let part = t
        .strip_suffix('%')
        .and_then(|p| p.trim().replace(',', ".").parse::<f32>().ok());
    match part {
        Some(p) if (0.0..=1000.0).contains(&p) => Ok(Taille::Part(p / 100.0)),
        _ => Err(format!(
            "{quoi} doit être un nombre ou une part comme « 50% », pas « {t} »"
        )),
    }
}

fn parmi<T: Copy>(v: &Valeur, quoi: &str, choix: &[(&str, T)]) -> Result<T, String> {
    let lu = texte(v, quoi)?;
    choix
        .iter()
        .find(|(nom, _)| *nom == lu)
        .map(|(_, c)| *c)
        .ok_or_else(|| {
            let noms: Vec<&str> = choix.iter().map(|(nom, _)| *nom).collect();
            format!(
                "{quoi} vaut « {lu} » ; les choix sont : {}",
                noms.join(", ")
            )
        })
}

fn cotes(v: &Valeur) -> Result<[f32; 4], String> {
    let quoi = "« intérieur »";
    if !matches!(v, Valeur::Liste(_) | Valeur::Tuple(_)) {
        return Ok([mesure(v, quoi)?; 4]);
    }
    let n = suite(v, quoi)?;
    let n = n
        .iter()
        .map(|v| mesure(v, quoi))
        .collect::<Result<Vec<f32>, _>>()?;
    match n[..] {
        [vertical, horizontal] => Ok([vertical, horizontal, vertical, horizontal]),
        [haut, droite, bas, gauche] => Ok([haut, droite, bas, gauche]),
        _ => Err("« intérieur » prend un nombre, deux (vertical, horizontal) ou quatre (haut, droite, bas, gauche)".into()),
    }
}

/// Nombre rendu au programme : un entier quand il en a la valeur.
fn rendre(v: ecran::Valeur) -> Valeur {
    match v {
        ecran::Valeur::Rien => Valeur::Rien,
        ecran::Valeur::Oui(b) => Valeur::Booleen(b),
        ecran::Valeur::Texte(t) => Valeur::texte(t),
        ecran::Valeur::Nombre(n) if n.fract() == 0.0 => Valeur::Entier(n as i64),
        // Par l'écriture : 0,3 reste 0,3 et non 0,30000001192.
        ecran::Valeur::Nombre(n) => Valeur::Decimal(n.to_string().parse().unwrap_or(f64::from(n))),
    }
}

/// Début et hauteur de la partie visible d'une liste.
fn positions(v: &ecran::Valeur) -> Valeur {
    let ecran::Valeur::Texte(t) = v else {
        return Valeur::Rien;
    };
    let nombres = t.split(' ').filter_map(|n| n.parse().ok());
    Valeur::tuple(nombres.map(|n: f64| Valeur::Entier(n as i64)).collect())
}

fn verifier_couleur(v: &Valeur, quoi: &str) -> Result<Option<String>, String> {
    if matches!(v, Valeur::Rien) {
        return Ok(None);
    }
    let nom = texte(v, quoi)?;
    match THEMES[0].couleur(&nom) {
        Some(_) => Ok(Some(nom)),
        None => Err(format!(
            "{quoi} vaut « {nom} » ; écrivez une couleur du thème (fond, surface, relief, bordure, texte, discret, accent, sur_accent, succès, alerte, danger, aucun) ou « #rrggbb »"
        )),
    }
}

fn lire_theme(v: &Valeur) -> Result<Theme, String> {
    let nom = texte(v, "le thème")?;
    Theme::trouver(&nom).cloned().ok_or_else(|| {
        let noms: Vec<&str> = THEMES.iter().map(|t| t.nom.as_ref()).collect();
        format!(
            "le thème « {nom} » n'existe pas ; les thèmes sont : {}",
            noms.join(", ")
        )
    })
}

fn regler(
    n: &mut Noeud,
    option: &str,
    v: &Valeur,
    fonctions: &mut Fonctions,
) -> Result<(), String> {
    let q = &format!("« {option} »");
    let s = Rc::make_mut(&mut n.style);
    let bord = |s: &mut ecran::Style, rang: usize| -> Result<(), String> {
        s.absolu.get_or_insert_default()[rang] = Some(nombre(v, q)?);
        Ok(())
    };
    if let Some(rang) = ACTIONS.iter().position(|(nom, ..)| *nom == option) {
        if !matches!(v, Valeur::Rien) {
            n.actions |= ACTIONS[rang].2;
            fonctions[rang] = Some(v.clone());
        }
        return Ok(());
    }
    match option {
        "clé" => {
            n.cle = match v {
                Valeur::Rien => None,
                v => Some(mot(v, q)?),
            }
        }
        "texte" => n.texte = texte(v, q)?,
        "indication" => n.indication = texte(v, q)?,
        "nom" => n.nom = texte(v, q)?,
        "variante" => {
            let choix = ["", "principal", "discret", "danger"].map(|c| (c, c));
            n.variante = parmi(v, q, &choix)?.into();
        }
        "valeur" => {
            n.valeur = match v {
                Valeur::Booleen(b) => ecran::Valeur::Oui(*b),
                Valeur::Texte(t) => ecran::Valeur::Texte(t.to_string()),
                v => ecran::Valeur::Nombre(nombre(v, q)?),
            }
        }
        "minimum" => n.bornes.0 = nombre(v, q)?,
        "maximum" => n.bornes.1 = nombre(v, q)?,
        "pas" => n.pas = mesure(v, q)?,
        "points" => {
            n.points = suite(v, q)?
                .iter()
                .map(|v| nombre(v, q))
                .collect::<Result<_, _>>()?;
        }
        "étiquettes" => {
            n.etiquettes = suite(v, q)?
                .iter()
                .map(|v| mot(v, q))
                .collect::<Result<_, _>>()?
        }
        "désactivé" => n.desactive = oui(v, q)?,
        "figé" => n.fige = oui(v, q)?,
        "déplaçable" => {
            n.deplacable = match v {
                Valeur::Rien => None,
                v => Some(mot(v, q)?),
            }
        }
        "dépôt" => {
            let choix = [
                ("dans", Depot::Dans),
                ("autour", Depot::Autour),
                ("partout", Depot::Partout),
            ];
            n.depot = parmi(v, q, &choix)?;
        }
        "muet" => n.muet = oui(v, q)?,
        "annoncer" => n.annoncer = oui(v, q)?,
        "secret" => n.secret = oui(v, q)?,
        "largeur" => s.largeur = taille(v, q)?,
        "hauteur" => s.hauteur = taille(v, q)?,
        "largeur_min" => s.largeur_min = mesure(v, q)?,
        "largeur_max" => s.largeur_max = Some(mesure(v, q)?),
        "hauteur_min" => s.hauteur_min = mesure(v, q)?,
        "hauteur_max" => s.hauteur_max = Some(mesure(v, q)?),
        "grandir" => s.grandir = mesure(v, q)?,
        "espace" => s.espace = mesure(v, q)?,
        "intérieur" => s.interieur = cotes(v)?,
        "aligner" => {
            let choix = [
                ("début", Aligner::Debut),
                ("centre", Aligner::Centre),
                ("fin", Aligner::Fin),
                ("étirer", Aligner::Etirer),
            ];
            s.aligner = Some(parmi(v, q, &choix)?);
        }
        "répartir" => {
            let choix = [
                ("début", Repartir::Debut),
                ("centre", Repartir::Centre),
                ("fin", Repartir::Fin),
                ("entre", Repartir::Entre),
            ];
            s.repartir = parmi(v, q, &choix)?;
        }
        "fond" => s.fond = verifier_couleur(v, q)?,
        "couleur" => s.couleur = verifier_couleur(v, q)?,
        "bordure" => s.bordure = oui(v, q)?,
        "ombre" => s.ombre = oui(v, q)?,
        "rayon" => s.rayon = Some(mesure(v, q)?),
        "taille" => match mesure(v, q)? {
            t if (4.0..=300.0).contains(&t) => s.taille = Some(t),
            _ => return Err(format!("{q} doit être compris entre 4 et 300")),
        },
        "gras" => s.gras = oui(v, q)?,
        "opacité" => s.opacite = Some(nombre(v, q)?.clamp(0.0, 1.0)),
        "haut" => bord(s, 0)?,
        "droite" => bord(s, 1)?,
        "bas" => bord(s, 2)?,
        "gauche" => bord(s, 3)?,
        "défiler" => s.defiler = oui(v, q)?,
        "retour" => s.retour = oui(v, q)?,
        "abréger" => s.abreger = oui(v, q)?,
        "animer" => s.animer = mesure(v, q)?,
        "colonnes" => {
            s.colonnes = match v {
                Valeur::Entier(k @ 1..=100) => vec![1.0; *k as usize],
                v => suite(v, q)?
                    .iter()
                    .map(|v| mesure(v, q))
                    .collect::<Result<_, _>>()?,
            }
        }
        "largeur_case" => s.colonne_min = mesure(v, q)?,
        _ => {
            return Err(format!(
                "l'option {q} n'existe pas pour « {} »",
                n.genre.nom()
            ))
        }
    }
    Ok(())
}

/// Traduit une description. Les fonctions sont rangées dans l'ordre où le
/// moteur numérote les éléments : les parents d'abord.
fn traduire(v: &Valeur, sortie: &mut Vec<Fonctions>, profondeur: usize) -> Result<Noeud, String> {
    if profondeur > PROFONDEUR_MAX {
        return Err(format!("l'interface a plus de {PROFONDEUR_MAX} niveaux"));
    }
    let Valeur::Dictionnaire(d) = v else {
        return Err(format!(
            "un élément d'interface est attendu, pas {}",
            v.nom_type()
        ));
    };
    let d = d.0.borrow();
    let mut n = Noeud::nouveau(Genre::Colonne);
    let mut enfants = None;
    let mut fonctions = Fonctions::default();
    // Le genre d'abord : les messages d'erreur le citent.
    let paires = || d.paires().filter_map(|(c, v)| Some((extraire(c)?, v)));
    match paires().find(|(c, _)| *c == "genre") {
        Some((_, v)) => n.genre = parmi(v, "« genre »", &Genre::TOUS)?,
        None => return Err("un élément d'interface est attendu, pas un dictionnaire".into()),
    }
    for (option, v) in paires() {
        match option {
            "genre" => {}
            "enfants" => enfants = Some(suite(v, "« enfants »")?),
            _ => regler(&mut n, option, v, &mut fonctions)?,
        }
    }
    sortie.push(fonctions);
    for enfant in enfants.unwrap_or_default() {
        n.enfants.push(traduire(&enfant, sortie, profondeur + 1)?);
    }
    Ok(n)
}

fn extraire(v: &Valeur) -> Option<&str> {
    match v {
        Valeur::Texte(t) => Some(t),
        _ => None,
    }
}

fn lire_touche(nom: &str) -> Result<Entree, String> {
    let (mut maj, mut ctrl) = (false, false);
    let mut reste = nom;
    loop {
        if let Some(r) = reste.strip_prefix("ctrl+") {
            (ctrl, reste) = (true, r);
        } else if let Some(r) = reste.strip_prefix("maj+") {
            (maj, reste) = (true, r);
        } else {
            break;
        }
    }
    let mut lettres = reste.chars();
    let touche = match (reste, lettres.next(), lettres.next()) {
        ("tab", ..) => Touche::Tab,
        ("entrée", ..) => Touche::Entree,
        ("échap", ..) => Touche::Echap,
        ("espace", ..) => Touche::Espace,
        ("gauche", ..) => Touche::Gauche,
        ("droite", ..) => Touche::Droite,
        ("haut", ..) => Touche::Haut,
        ("bas", ..) => Touche::Bas,
        ("début", ..) => Touche::Debut,
        ("fin", ..) => Touche::Fin,
        ("retour", ..) => Touche::Retour,
        ("suppr", ..) => Touche::Suppr,
        (_, Some(c), None) => Touche::Lettre(c),
        (f, Some('f'), _) if matches!(f[1..].parse(), Ok(1..=12_u8)) => {
            Touche::Fonction(f[1..].parse().unwrap_or(1))
        }
        _ => return Err(format!("la touche « {nom} » n'est pas connue ; par exemple : tab, maj+tab, entrée, échap, ctrl+a, f5")),
    };
    Ok(Entree::Touche { touche, maj, ctrl })
}

/// Centre de l'élément qui porte ce texte, amené à l'écran s'il défile.
fn trouver(m: &mut Moteur, voulu: &str) -> Result<(f32, f32), String> {
    let porte = |m: &Moteur, i: usize| {
        let n = &m.elements[i].noeud;
        n.texte == voulu || n.nom == voulu || n.cle.as_deref() == Some(voulu)
    };
    let actif = m.focusables().into_iter().find(|i| porte(m, *i));
    let trouve = actif.or_else(|| m.ordre().into_iter().rev().find(|i| porte(m, *i)));
    let Some(i) = trouve else {
        let mut noms: Vec<String> = Vec::new();
        for i in m.focusables() {
            let n = &m.elements[i].noeud;
            noms.push(format!(
                "« {} »",
                if n.nom.is_empty() { &n.texte } else { &n.nom }
            ));
        }
        noms.truncate(12);
        return Err(format!(
            "rien ne porte « {voulu} » à l'écran ; on peut agir sur : {}",
            noms.join(", ")
        ));
    };
    m.amener(i);
    let e = &m.elements[i];
    let r = e.rect.commun(&e.coupe);
    if r.vide() {
        return Err(format!("« {voulu} » n'est pas visible"));
    }
    Ok((r.x + r.l / 2.0, r.y + r.h / 2.0))
}

/// Point où lâcher ce qui est tenu pour qu'il arrive à cette place.
fn arriver(m: &mut Moteur, vers: &str, place: Place) -> Result<(f32, f32), String> {
    let porte = |n: &Noeud| {
        n.actions & DEPOT != 0
            && (n.nom == vers || n.texte == vers || n.cle.as_deref() == Some(vers))
    };
    let cible = m.elements.iter().position(|e| porte(&e.noeud));
    let i = cible.ok_or_else(|| format!("rien ne se dépose sur « {vers} »"))?;
    m.amener(i);
    m.point_de_depot(i, place)
        .ok_or_else(|| format!("rien ne se dépose {} « {vers} »", place.nom()))
}

impl Ecran {
    fn avec<R>(&self, id: i64, agir: impl FnOnce(&mut Moteur) -> R) -> Result<R, String> {
        if id < 0 {
            let mut essais = self.essais.borrow_mut();
            return essais
                .get_mut(&id)
                .map(agir)
                .ok_or_else(|| "cet essai est fermé".into());
        }
        fenetres::avec(id, agir)
    }

    fn rendre_sorties(&self, sorties: Vec<(i64, Sortie)>) -> Valeur {
        let fonctions = self.fonctions.borrow();
        let ligne = |(id, s): (i64, Sortie)| {
            let (nom, rang, valeur) = match s.action {
                Action::Fermer => ("fermer", 0, Valeur::Rien),
                Action::Raccourci(r) => ("raccourci", 0, Valeur::texte(r)),
                // Rien, ici, ne se règle par des poignées : c'est l'IDE qui s'en sert.
                Action::Clic
                | Action::Curseur
                | Action::Marge
                | Action::Taille(..)
                | Action::Pose(..) => ("clic", 0, Valeur::Rien),
                Action::Changement => ("changement", 1, rendre(s.valeur)),
                Action::Validation => ("validation", 2, rendre(s.valeur)),
                Action::Fermeture => ("fermeture", 3, Valeur::Rien),
                Action::Defilement => ("défilement", 4, positions(&s.valeur)),
                Action::Depot(place) => {
                    let quoi = rendre(s.valeur);
                    let place = Valeur::texte(place.nom());
                    ("dépôt", 5, Valeur::tuple(vec![quoi, place]))
                }
            };
            let f = s
                .noeud
                .and_then(|n| fonctions.get(&id)?.get(n)?[rang].clone());
            Valeur::tuple(vec![
                Valeur::Entier(id),
                Valeur::texte(nom),
                f.unwrap_or(Valeur::Rien),
                valeur,
            ])
        };
        Valeur::liste(sorties.into_iter().map(ligne).collect())
    }

    fn recevoir(&self, id: i64, entrees: Vec<Entree>) -> Result<Valeur, String> {
        let sorties = self.avec(id, |m| {
            let sorties = entrees
                .into_iter()
                .flat_map(|e| m.recevoir(e))
                .collect::<Vec<_>>();
            m.avancer(m.heure());
            sorties
        })?;
        Ok(self.rendre_sorties(sorties.into_iter().map(|s| (id, s)).collect()))
    }
}

impl Bureau for Ecran {
    fn agir(&self, action: &str, a: &[Valeur]) -> Result<Valeur, String> {
        let un = |k: usize| a.get(k).unwrap_or(&Valeur::Rien);
        let id = match un(0) {
            Valeur::Entier(n) => *n,
            _ => 0,
        };
        let cote = |k: usize| match mesure(un(k), "le côté d'une fenêtre")? {
            c if (1.0..=COTE_MAX).contains(&c) => Ok::<f32, String>(c),
            _ => Err(format!("le côté d'une fenêtre va de 1 à {COTE_MAX} points")),
        };
        match action {
            "thèmes" => {
                return Ok(Valeur::liste(
                    THEMES
                        .iter()
                        .map(|t| Valeur::texte(t.nom.as_ref()))
                        .collect(),
                ))
            }
            "ouvrir" => {
                let titre = texte(un(0), "le titre")?;
                let logo = self.lire_logo(un(4))?;
                let id = fenetres::ouvrir(&titre, cote(1)?, cote(2)?, lire_theme(un(3))?)?;
                if let Some(logo) = logo {
                    fenetres::logo(id, &logo);
                }
                return Ok(Valeur::Entier(id));
            }
            "essai" => {
                let echelle = nombre(un(3), "l'échelle")?;
                if !(0.5..=4.0).contains(&echelle) {
                    return Err("l'échelle va de 0,5 à 4".into());
                }
                let (l, h) = ((cote(0)? * echelle) as usize, (cote(1)? * echelle) as usize);
                if l * h > 40_000_000 {
                    return Err("cette image serait trop grande".into());
                }
                let mut moteur = Moteur::nouveau(l.max(1), h.max(1), echelle, lire_theme(un(2))?)?;
                moteur.calme = true;
                let mut essais = self.essais.borrow_mut();
                let id = essais.keys().min().copied().unwrap_or(0) - 1;
                essais.insert(id, moteur);
                return Ok(Valeur::Entier(id));
            }
            "montrer" => {
                let mut fonctions = Vec::new();
                let racine = traduire(un(1), &mut fonctions, 0)?;
                let mut sorties = Vec::new();
                match id < 0 {
                    true => self.avec(id, |m| {
                        m.montrer(racine);
                        m.dire_les_defilements(&mut sorties);
                        if sorties.is_empty() {
                            m.peindre();
                        }
                    })?,
                    false => fenetres::montrer(id, racine, &mut sorties)?,
                }
                self.fonctions.borrow_mut().insert(id, fonctions);
                let sorties = sorties.into_iter().map(|s| (id, s)).collect();
                return Ok(self.rendre_sorties(sorties));
            }
            "attendre" => {
                let ms = match un(0) {
                    Valeur::Rien => None,
                    v => Some(f64::from(mesure(v, "l'attente")?)),
                };
                return Ok(self.rendre_sorties(fenetres::attendre(ms)?));
            }
            "fermer" => {
                self.fonctions.borrow_mut().remove(&id);
                match id < 0 {
                    true => drop(self.essais.borrow_mut().remove(&id)),
                    false => fenetres::fermer(id),
                }
            }
            "titre" => fenetres::titre(id, &texte(un(1), "le titre")?),
            "logo" => {
                if let Some(logo) = self.lire_logo(un(1))? {
                    fenetres::logo(id, &logo);
                }
            }
            "thème" => {
                let theme = lire_theme(un(1))?;
                match id < 0 {
                    true => self.avec(id, |m| m.changer_theme(theme))?,
                    false => fenetres::theme(id, theme)?,
                }
            }
            "molette" => {
                let (voulu, crans) = match un(1) {
                    Valeur::Tuple(t) if t.0.len() == 2 => (&t.0[0], &t.0[1]),
                    _ => return Err("un texte et un nombre de crans sont attendus".into()),
                };
                let voulu = texte(voulu, "le texte à trouver")?;
                let crans = nombre(crans, "le nombre de crans")?;
                let (x, y) = self.avec(id, |m| trouver(m, &voulu))??;
                return self.recevoir(id, vec![Entree::Molette(x, y, crans)]);
            }
            "glisser" => {
                let a = suite(un(1), "le geste")?;
                let [quoi, vers, place] = &a[..] else {
                    return Err("un départ, une arrivée et une place sont attendus".into());
                };
                let quoi = texte(quoi, "ce qui se déplace")?;
                let vers = texte(vers, "l'arrivée")?;
                let place = parmi(place, "la place", &Place::TOUTES)?;
                let depart = self.avec(id, |m| {
                    let (x, y) = trouver(m, &quoi)?;
                    // Assez de chemin pour que ce ne soit plus un clic.
                    m.recevoir(Entree::Bas(x, y));
                    m.recevoir(Entree::Souris(x + 9.0, y));
                    match m.prise {
                        Some(_) => Ok(()),
                        None => Err(format!("« {quoi} » ne se déplace pas")),
                    }
                })?;
                depart?;
                let arrivee = self.avec(id, |m| arriver(m, &vers, place))?;
                let fin = match arrivee {
                    Ok((x, y)) => vec![Entree::Souris(x, y), Entree::Haut(x, y)],
                    Err(cause) => {
                        self.avec(id, |m| m.prise = None)?;
                        return Err(cause);
                    }
                };
                return self.recevoir(id, fin);
            }
            "clic" | "viser" => {
                let voulu = texte(un(1), "le texte à trouver")?;
                let (x, y) = self.avec(id, |m| trouver(m, &voulu))??;
                let mut entrees = vec![Entree::Souris(x, y)];
                if action == "clic" {
                    entrees.extend([Entree::Bas(x, y), Entree::Haut(x, y)]);
                }
                return self.recevoir(id, entrees);
            }
            "touche" => return self.recevoir(id, vec![lire_touche(&texte(un(1), "la touche")?)?]),
            "écrire" => {
                let t = texte(un(1), "le texte à écrire")?;
                return self.recevoir(id, vec![Entree::Coller(t)]);
            }
            "dimension" => {
                let (l, h) = (cote(1)?, cote(2)?);
                self.avec(id, |m| {
                    let e = m.toile.echelle;
                    m.recevoir(Entree::Redimension((l * e) as usize, (h * e) as usize, e));
                })?;
            }
            "inspecter" => {
                let montrer = oui(un(1), "l'inspecteur")?;
                self.avec(id, |m| m.inspecter_ou_non(montrer))?;
            }
            "lire" => {
                let lignes = self.avec(id, |m| m.accessibilite())?;
                let ligne = |(p, role, nom, etat): (usize, &str, String, String)| {
                    Valeur::tuple(vec![
                        Valeur::Entier(p as i64),
                        Valeur::texte(role),
                        Valeur::texte(nom),
                        Valeur::texte(etat),
                    ])
                };
                return Ok(Valeur::liste(lignes.into_iter().map(ligne).collect()));
            }
            "capturer" => {
                let chemin = texte(un(1), "le chemin")?;
                let image = self.avec(id, |m| {
                    m.peindre();
                    ecran::png::encoder(&m.toile)
                })?;
                std::fs::write(&chemin, image)
                    .map_err(|c| format!("impossible d'écrire « {chemin} » : {c}"))?;
            }
            "mesures" => {
                let m = self.avec(id, |m| m.mesures)?;
                let nombres = [
                    m.elements as u64,
                    m.disposition_us,
                    m.peinture_us,
                    m.pixels as u64,
                    m.images,
                ];
                return Ok(Valeur::tuple(
                    nombres.map(|n| Valeur::Entier(n as i64)).to_vec(),
                ));
            }
            _ => {
                return Err(format!(
                    "le moteur graphique ne connaît pas l'action « {action} »"
                ))
            }
        }
        Ok(Valeur::Rien)
    }
}

/// Fenêtres du système. Seul Windows en a pour l'instant.
#[cfg(windows)]
mod fenetres {
    use ecran::{windows, Image, Moteur, Noeud, Sortie, Theme};

    pub fn avec<R>(id: i64, agir: impl FnOnce(&mut Moteur) -> R) -> Result<R, String> {
        windows::avec(id as isize, agir)
    }

    pub fn ouvrir(titre: &str, l: f32, h: f32, theme: Theme) -> Result<i64, String> {
        windows::ouvrir(titre, l, h, theme).map(|id| id as i64)
    }

    pub fn montrer(id: i64, racine: Noeud, sorties: &mut Vec<Sortie>) -> Result<(), String> {
        windows::montrer(id as isize, racine, sorties)
    }

    pub fn attendre(ms: Option<f64>) -> Result<Vec<(i64, Sortie)>, String> {
        Ok(windows::attendre(ms)
            .into_iter()
            .map(|(id, s)| (id as i64, s))
            .collect())
    }

    pub fn fermer(id: i64) {
        windows::fermer(id as isize);
    }

    pub fn titre(id: i64, titre: &str) {
        windows::changer_titre(id as isize, titre);
    }

    pub fn logo(id: i64, logo: &Image) {
        windows::changer_logo(id as isize, logo);
    }

    pub fn theme(id: i64, theme: Theme) -> Result<(), String> {
        windows::changer_theme(id as isize, theme)
    }
}

#[cfg(not(windows))]
mod fenetres {
    use ecran::{Image, Moteur, Noeud, Sortie, Theme};

    fn refus<T>() -> Result<T, String> {
        Err("les fenêtres ne s'ouvrent pour l'instant que sous Windows ; « Essai » montre une interface sans fenêtre".into())
    }

    pub fn avec<R>(_: i64, _: impl FnOnce(&mut Moteur) -> R) -> Result<R, String> {
        refus()
    }

    pub fn ouvrir(_: &str, _: f32, _: f32, _: Theme) -> Result<i64, String> {
        refus()
    }

    pub fn montrer(_: i64, _: Noeud, _: &mut Vec<Sortie>) -> Result<(), String> {
        refus()
    }

    pub fn attendre(_: Option<f64>) -> Result<Vec<(i64, Sortie)>, String> {
        refus()
    }

    pub fn fermer(_: i64) {}

    pub fn titre(_: i64, _: &str) {}

    pub fn logo(_: i64, _: &Image) {}

    pub fn theme(_: i64, _: Theme) -> Result<(), String> {
        refus()
    }
}
