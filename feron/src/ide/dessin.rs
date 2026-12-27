//! Un dessin : la description d'une vue de Feron UI, lue dans le programme et
//! récrite à sa place. Le reste du fichier n'est jamais touché.
//!
//! Le format est celui de `feron concevoir` : `fonction vue(valeurs, gestes):`
//! renvoie un cadre. Une option que le dessin ne comprend pas est gardée telle
//! quelle ; un élément qu'il ne comprend pas fait refuser le dessin.

use super::actions::{obtenir, Actions, Proposition};
use ecran::toile::Rect;
use std::collections::BTreeMap;

/// Chemin d'une pièce : le rang à suivre dans chaque cadre.
pub type Chemin = Vec<usize>;

/// Où se trouve chaque pièce de la page, à l'écran.
pub type Places = BTreeMap<Chemin, Rect>;

/// Les options qui posent un élément à un endroit précis de son cadre.
const COTES: [&str; 4] = ["haut", "droite", "bas", "gauche"];

/// Marge ajoutée dans la page au-dessus d'un séparateur, trop fin pour la
/// souris. Le programme ne l'a pas.
pub const MARGE_DU_TRAIT: f32 = 6.0;

/// Vrai si l'on pose ses éléments où l'on veut. Une grille et une zone qui
/// défile rangent les leurs : c'est leur raison d'être.
pub fn se_pose_librement(genre: &str) -> bool {
    matches!(genre, "Colonne" | "Ligne" | "Carte")
}

/// Une mesure en points entiers, comme on l'écrit dans le programme.
fn mesure(v: f32) -> String {
    (v.round() + 0.0).to_string()
}

pub struct Modele {
    pub genre: &'static str,
    pub cadre: bool,
    /// Son texte est sa première valeur.
    pub ecrit: bool,
    pub lien: Lien,
    pub depart: &'static [(&'static str, &'static str)],
}

#[derive(Clone, Copy, PartialEq)]
pub enum Lien {
    Aucun,
    Geste,
    /// Contenu, avec sa valeur de départ.
    Valeur(&'static str),
}

const fn cadre(genre: &'static str, depart: &'static [(&'static str, &'static str)]) -> Modele {
    Modele {
        genre,
        cadre: true,
        ecrit: false,
        lien: Lien::Aucun,
        depart,
    }
}

const fn piece(
    genre: &'static str,
    ecrit: bool,
    lien: Lien,
    depart: &'static [(&'static str, &'static str)],
) -> Modele {
    Modele {
        genre,
        cadre: false,
        ecrit,
        lien,
        depart,
    }
}

pub const MODELES: [Modele; 14] = [
    cadre("Colonne", &[("espace", "12")]),
    cadre("Ligne", &[("espace", "12")]),
    cadre("Grille", &[("espace", "12"), ("colonnes", "2")]),
    cadre("Carte", &[]),
    cadre("Défilant", &[("espace", "12")]),
    piece("Titre", true, Lien::Aucun, &[("écrit", "\"Titre\"")]),
    piece("Texte", true, Lien::Aucun, &[("écrit", "\"Texte\"")]),
    piece("Bouton", true, Lien::Geste, &[("écrit", "\"Bouton\"")]),
    piece(
        "Champ",
        true,
        Lien::Valeur("\"\""),
        &[("écrit", "\"Champ\"")],
    ),
    piece("Case", true, Lien::Valeur("faux"), &[("écrit", "\"Case\"")]),
    piece(
        "Curseur",
        false,
        Lien::Valeur("0"),
        &[("nom", "\"Curseur\"")],
    ),
    piece(
        "Progression",
        false,
        Lien::Valeur("0"),
        &[("nom", "\"Progression\"")],
    ),
    piece("Séparateur", false, Lien::Aucun, &[]),
    piece("Ressort", false, Lien::Aucun, &[]),
];

/// Vrai si un cadre de ce genre range ses éléments dans ce sens.
pub fn dans_l_axe(parent: &str, en_largeur: bool) -> bool {
    match parent {
        "Ligne" => en_largeur,
        "Grille" => false,
        _ => !en_largeur,
    }
}

fn modele(genre: &str) -> Option<&'static Modele> {
    MODELES.iter().find(|m| m.genre == genre)
}

#[derive(Clone)]
pub struct Piece {
    pub modele: &'static Modele,
    /// Options dans l'ordre, chacune écrite comme dans le programme.
    pub options: Vec<(String, String)>,
    /// Pour un texte qu'une action change : ce qu'il montre au départ, écrit
    /// comme dans le programme. « écrit » est alors son nom.
    pub vivant: Option<String>,
    pub enfants: Vec<Piece>,
    /// Où elle commence dans le programme lu, en octets.
    pub debut: usize,
}

impl PartialEq for Piece {
    fn eq(&self, a: &Self) -> bool {
        self.modele.genre == a.modele.genre
            && self.options == a.options
            && self.vivant == a.vivant
            && self.enfants == a.enfants
    }
}

/// Un texte simple entre guillemets, sans ses guillemets.
pub fn en_clair(ecrit: &str) -> Option<String> {
    let dedans = ecrit.strip_prefix('"')?.strip_suffix('"')?;
    let mut lu = String::new();
    let mut lettres = dedans.chars();
    while let Some(c) = lettres.next() {
        match c {
            '"' => return None,
            '\\' => lu.push(match lettres.next()? {
                'n' => '\n',
                't' => '\t',
                c @ ('"' | '\\' | '\'') => c,
                _ => return None,
            }),
            c => lu.push(c),
        }
    }
    Some(lu)
}

pub fn en_litteral(t: &str) -> String {
    let protege = t.replace('\\', "\\\\").replace('"', "\\\"");
    format!("\"{}\"", protege.replace('\n', "\\n").replace('\t', "\\t"))
}

impl Piece {
    pub fn creer(genre: &str) -> Option<Self> {
        let modele = modele(genre)?;
        let depart = modele.depart.iter();
        Some(Self {
            modele,
            options: depart
                .map(|(n, v)| (n.to_string(), v.to_string()))
                .collect(),
            vivant: None,
            enfants: Vec::new(),
            debut: 0,
        })
    }

    pub fn brute(&self, option: &str) -> Option<&str> {
        if option == "départ" {
            return self.vivant.as_deref();
        }
        self.options
            .iter()
            .find(|(n, _)| n == option)
            .map(|(_, v)| v.as_str())
    }

    pub fn texte(&self, option: &str) -> Option<String> {
        en_clair(self.brute(option)?)
    }

    pub fn nombre(&self, option: &str) -> Option<f32> {
        self.brute(option)?.parse().ok()
    }

    /// Nom qui relie la pièce au programme.
    pub fn nom(&self) -> String {
        let option = if self.modele.ecrit { "écrit" } else { "nom" };
        self.texte(option).unwrap_or_default()
    }

    /// Vrai si l'élément peut déclencher une action.
    pub fn agit(&self) -> bool {
        self.modele.lien != Lien::Aucun && self.modele.genre != "Progression"
    }

    /// Vrai si le programme retrouve l'élément par son nom.
    pub fn compte(&self) -> bool {
        self.modele.lien != Lien::Aucun || self.vivant.is_some()
    }

    /// Sa valeur de départ, écrite comme dans le programme.
    pub fn depart(&self) -> Option<String> {
        match self.modele.lien {
            Lien::Valeur(d) => Some(d.into()),
            _ => self.vivant.clone(),
        }
    }

    /// Ce qu'on lit à l'écran avant toute action.
    pub fn montre(&self) -> String {
        let depart = self.vivant.as_deref().and_then(en_clair);
        depart
            .filter(|d| !d.trim().is_empty())
            .unwrap_or_else(|| self.nom())
    }

    /// L'élément de ce nom dont on peut lire la valeur.
    pub fn nommee(&self, nom: &str) -> Option<&Piece> {
        let mut toutes = self.parcourir().into_iter().map(|(_, p)| p);
        toutes.find(|p| p.depart().is_some() && p.nom() == nom)
    }

    /// Écrit une option ; `None` la retire.
    pub fn regler(&mut self, option: &str, valeur: Option<String>) {
        if option == "départ" {
            self.vivant = Some(valeur.unwrap_or_else(|| "\"\"".into()));
            return;
        }
        let place = self.options.iter().position(|(n, _)| n == option);
        match (place, valeur) {
            (Some(i), Some(v)) => self.options[i].1 = v,
            (Some(i), None) => drop(self.options.remove(i)),
            (None, Some(v)) => self.options.push((option.into(), v)),
            (None, None) => {}
        }
    }

    /// Donne une taille dans un sens. `parent` est le genre du cadre : dans son
    /// axe, remplir la place se dit `grandir`, qui l'emporterait sur une taille.
    pub fn tailler(&mut self, en_largeur: bool, t: ecran::Taille, parent: Option<&str>) {
        use ecran::Taille;
        let option = if en_largeur { "largeur" } else { "hauteur" };
        let axe = parent.is_some_and(|p| dans_l_axe(p, en_largeur));
        let remplir = axe && t == Taille::Part(1.0);
        // Une zone qui défile grandit d'elle-même : il faut le lui refuser.
        let grandit = self.modele.genre == "Défilant";
        self.regler(
            option,
            match t {
                Taille::Points(n) => Some(n.to_string()),
                Taille::Part(p) if !remplir => {
                    Some(format!("\"{}%\"", (p * 10_000.0).round() / 100.0))
                }
                _ => None,
            },
        );
        if axe {
            self.regler(
                "grandir",
                match (remplir, grandit) {
                    (true, false) => Some("1".into()),
                    (false, true) => Some("0".into()),
                    _ => None,
                },
            );
        }
    }

    /// Vrai si la pièce est posée à un endroit précis, hors de la file.
    pub fn libre(&self) -> bool {
        COTES.iter().any(|c| self.brute(c).is_some())
    }

    /// Pose la pièce à cette distance du bord gauche et du haut de son cadre,
    /// mesurée dans la page.
    pub fn situer(&mut self, gauche: f32, haut: f32) {
        let marge = match self.modele.genre {
            "Séparateur" => MARGE_DU_TRAIT,
            _ => 0.0,
        };
        self.regler("droite", None);
        self.regler("bas", None);
        self.regler("gauche", Some(mesure(gauche)));
        self.regler("haut", Some(mesure(haut + marge)));
    }

    /// Remet la pièce à la suite des autres.
    pub fn ranger(&mut self) {
        for c in COTES {
            self.regler(c, None);
        }
    }

    /// Décale une pièce posée librement, sans la sortir par la gauche ni par le
    /// haut. Faux si elle est rangée à la suite.
    pub fn pousser(&mut self, dx: f32, dy: f32) -> bool {
        let mut bouge = false;
        for (cote, de) in [("gauche", dx), ("droite", -dx), ("haut", dy), ("bas", -dy)] {
            if let Some(v) = self.nombre(cote) {
                self.regler(cote, Some(mesure((v + de).max(0.0))));
                bouge = true;
            }
        }
        bouge
    }

    /// Écrit la taille que la pièce doit à son cadre, `parent` : hors de la
    /// file, elle la perdrait. `soulevee` : elle a déjà repris sa largeur.
    fn detacher(&mut self, r: Rect, parent: &str, soulevee: bool) {
        let genre = self.modele.genre;
        let grandit = match self.nombre("grandir") {
            Some(n) => n > 0.0,
            None => genre == "Défilant",
        };
        let part = |p: &Self, o: &str| p.texte(o).is_some_and(|t| t.ends_with('%'));
        let ecrit = matches!(genre, "Titre" | "Texte" | "Case");
        let naturel = match genre {
            "Titre" | "Texte" | "Case" => {
                // Un texte sur plusieurs lignes garde ses fins de ligne.
                let corps = if genre == "Titre" { 24.0 } else { 14.0 };
                let corps = self.nombre("taille").unwrap_or(corps);
                genre == "Case" || r.h < corps * 2.4
            }
            "Bouton" => soulevee || parent == "Ligne" && !grandit,
            "Champ" | "Curseur" | "Progression" => soulevee,
            _ => false,
        };
        let libre = self.brute("largeur").is_none();
        if part(self, "largeur") || libre && !naturel {
            self.regler("largeur", Some(mesure(r.l)));
        }
        // La hauteur d'un champ est celle de sa zone, sans l'étiquette.
        let monte = grandit && dans_l_axe(parent, false) && parent != "Grille";
        let remplit = parent == "Grille" && !ecrit;
        let vide = self.modele.cadre && self.enfants.is_empty();
        let sans = self.brute("hauteur").is_none();
        if genre == "Champ" {
            if part(self, "hauteur") {
                self.regler("hauteur", None);
            }
        } else if genre != "Séparateur"
            && (part(self, "hauteur") || sans && (monte || remplit || vide))
        {
            self.regler("hauteur", Some(mesure(r.h)));
        }
        self.regler("grandir", None);
    }

    pub fn regler_texte(&mut self, option: &str, t: &str) {
        self.regler(option, Some(en_litteral(t)));
    }

    pub fn sous(&self, chemin: &[usize]) -> Option<&Piece> {
        chemin.iter().try_fold(self, |p, i| p.enfants.get(*i))
    }

    pub fn sous_mut(&mut self, chemin: &[usize]) -> Option<&mut Piece> {
        chemin.iter().try_fold(self, |p, i| p.enfants.get_mut(*i))
    }

    /// Toutes les pièces, dans l'ordre de l'écran.
    pub fn parcourir(&self) -> Vec<(Chemin, &Piece)> {
        fn suivre<'a>(p: &'a Piece, ici: Chemin, tous: &mut Vec<(Chemin, &'a Piece)>) {
            tous.push((ici.clone(), p));
            for (i, e) in p.enfants.iter().enumerate() {
                suivre(e, [&ici[..], &[i]].concat(), tous);
            }
        }
        let mut tous = Vec::new();
        suivre(self, Vec::new(), &mut tous);
        tous
    }

    pub fn retirer(&mut self, chemin: &[usize]) -> Option<Piece> {
        let (rang, parent) = chemin.split_last()?;
        let parent = self.sous_mut(parent)?;
        (*rang < parent.enfants.len()).then(|| parent.enfants.remove(*rang))
    }

    pub fn inserer(&mut self, chemin: &[usize], p: Piece) -> bool {
        let Some((rang, parent)) = chemin.split_last() else {
            return false;
        };
        match self.sous_mut(parent) {
            Some(cadre) if cadre.modele.cadre && *rang <= cadre.enfants.len() => {
                cadre.enfants.insert(*rang, p);
                true
            }
            _ => false,
        }
    }

    /// Où arrive ce qu'on lâche près d'une pièce.
    pub fn arrivee(&self, cible: &[usize], place: ecran::depot::Place) -> Option<Chemin> {
        use ecran::depot::Place;
        let mut vers = cible.to_vec();
        match place {
            Place::Dans => {
                let p = self.sous(cible).filter(|p| p.modele.cadre)?;
                vers.push(p.enfants.len());
            }
            Place::Avant => drop(vers.last()?),
            Place::Apres => *vers.last_mut()? += 1,
        }
        Some(vers)
    }

    /// Déplace une pièce. Renvoie son nouveau chemin.
    pub fn deplacer(&mut self, de: &[usize], vers: &[usize]) -> Option<Chemin> {
        // Rien ne se range dans soi-même.
        if de.is_empty() || vers.starts_with(de) && vers.len() > de.len() {
            return None;
        }
        let mut vers = vers.to_vec();
        let (rang, parent) = de.split_last()?;
        // Le départ décale ceux qui le suivent dans le même cadre.
        if vers.len() > parent.len() && vers.starts_with(parent) && vers[parent.len()] > *rang {
            vers[parent.len()] -= 1;
        }
        if vers == de {
            return None;
        }
        let avant = self.clone();
        let p = self.retirer(de)?;
        if !self.inserer(&vers, p) {
            *self = avant;
            return None;
        }
        Some(vers)
    }

    fn ecrire(&self, retrait: usize, sortie: &mut String) {
        let marge = " ".repeat(retrait);
        let mut morceaux = Vec::new();
        if self.modele.ecrit {
            let ecrit = self.brute("écrit").unwrap_or("\"\"");
            morceaux.push(match &self.vivant {
                Some(depart) => format!("valeurs.obtenir({ecrit}, {depart})"),
                None => ecrit.into(),
            });
        }
        let nom = en_litteral(&self.nom());
        match self.modele.lien {
            Lien::Aucun => {}
            Lien::Geste => morceaux.push(format!("gestes.obtenir({nom})")),
            Lien::Valeur(depart) => {
                morceaux.push(format!("valeurs.obtenir({nom}, {depart})"));
                match self.modele.genre {
                    "Progression" => {}
                    "Curseur" => morceaux.push(format!("au_changement=gestes.obtenir({nom})")),
                    _ => morceaux.push(format!("gestes.obtenir({nom})")),
                }
            }
        }
        let options = self.options.iter().filter(|(n, _)| n != "écrit");
        let options: Vec<String> = options.map(|(n, v)| format!("{n}={v}")).collect();
        sortie.push_str(&marge);
        sortie.push_str(self.modele.genre);
        if self.enfants.is_empty() {
            morceaux.extend(options);
            sortie.push_str(&format!("({})", morceaux.join(", ")));
            return;
        }
        sortie.push_str("(\n");
        for e in &self.enfants {
            e.ecrire(retrait + 4, sortie);
            sortie.push_str(",\n");
        }
        for o in options {
            sortie.push_str(&format!("{marge}    {o},\n"));
        }
        sortie.push_str(&format!("{marge})"));
    }
}

/// Pourquoi un programme n'a pas de dessin, et à quelle ligne.
#[derive(Debug, Clone, PartialEq)]
pub struct Refus {
    pub ligne: Option<usize>,
    pub raison: String,
}

#[derive(Clone)]
pub struct Dessin {
    pub racine: Piece,
    /// Place de la description dans le programme, en octets.
    zone: (usize, usize),
    /// Ce que font les éléments, ou pourquoi l'IDE ne peut pas le relire.
    pub actions: Result<Actions, Refus>,
}

const SIGNATURE: &str = "fonction vue(valeurs, gestes):";

/// Un dessin neuf, prêt à lancer.
pub fn modele_de_fichier() -> String {
    let mut racine = Piece::creer("Colonne").expect("un cadre connu");
    racine.regler("intérieur", Some("24".into()));
    let mut corps = String::new();
    racine.ecrire(4, &mut corps);
    format!(
        "# Dessiné avec « feron concevoir » : ce fichier peut être relu et réécrit.
#
# `valeurs` donne le contenu des champs et `gestes` les fonctions à appeler,
# rangés par le nom de chaque élément.

depuis écran importer Colonne, lancer


{SIGNATURE}
    renvoyer {}


si __name__ == \"__main__\":
    lancer(fonction(): vue({{}}, {{}}), titre=\"Aperçu\")
",
        corps.trim_start()
    )
}

impl Dessin {
    pub fn lire(source: &str) -> Result<Self, Refus> {
        let sans = |raison: &str| Refus {
            ligne: None,
            raison: raison.into(),
        };
        let mut place = 0;
        let mut debut = None;
        for ligne in source.split_inclusive('\n') {
            if ligne.trim_end() == SIGNATURE {
                debut = Some(place + ligne.len());
            } else if let (Some(d), true) = (debut, place >= debut.unwrap_or(0)) {
                let t = ligne.trim_start();
                let mot = ["renvoyer ", "retourner "]
                    .into_iter()
                    .find(|m| t.starts_with(m));
                if let Some(mot) = mot {
                    let depart = place + ligne.len() - t.len() + mot.len();
                    return Self::lire_a(source, depart);
                }
                if !t.trim().is_empty() && !t.starts_with('#') {
                    let ligne = source[..place.max(d)].matches('\n').count();
                    return Err(Refus {
                        ligne: Some(ligne),
                        raison:
                            "le dessin ne sait lire qu'une vue qui renvoie directement ses éléments"
                                .into(),
                    });
                }
            }
            place += ligne.len();
        }
        Err(sans(
            "ce programme n'a pas de « fonction vue(valeurs, gestes): »",
        ))
    }

    fn lire_a(source: &str, depart: usize) -> Result<Self, Refus> {
        let mut l = Lecteur {
            source,
            place: depart,
        };
        l.avancer();
        let debut = l.place;
        let racine = l.piece()?;
        if !racine.modele.cadre {
            l.place = debut;
            return Err(l.refus("la vue doit commencer par un cadre, comme Colonne"));
        }
        let fin = l.place;
        let reste = source[fin..].split('\n').next().unwrap_or("").trim();
        if !reste.is_empty() && !reste.starts_with('#') {
            return Err(l.refus("la vue contient un calcul après ses éléments"));
        }
        let mut actions = Actions::lire(source);
        if let Ok(a) = &mut actions {
            a.hors_du_dessin(source, (debut, fin));
        }
        Ok(Self {
            racine,
            zone: (debut, fin),
            actions,
        })
    }

    /// Le programme avec ce dessin à la place de l'ancien.
    pub fn poser(&self, source: &str) -> String {
        let (debut, fin) = self.zone;
        let mut corps = String::new();
        self.racine.ecrire(4, &mut corps);
        let (avant, apres) = (&source[..debut], &source[fin..]);
        let sans = format!("{avant}\0{apres}");
        let neuf = importer(&sans, &self.racine).replacen('\0', corps.trim_start(), 1);
        match &self.actions {
            Ok(a) => a.poser(&neuf, &self.racine),
            Err(_) => neuf,
        }
    }

    /// Un nom que personne ne porte : « Champ », puis « Champ 2 ».
    fn nom_libre(&self, voulu: &str) -> String {
        let pris: Vec<String> = self
            .racine
            .parcourir()
            .iter()
            .map(|(_, p)| p.nom())
            .collect();
        if !pris.iter().any(|n| n == voulu) {
            return voulu.into();
        }
        let base = voulu.trim_end_matches(|c: char| c.is_ascii_digit());
        let base = match base.ends_with(' ') && base.len() < voulu.len() {
            true => base.trim_end(),
            false => voulu,
        };
        let mut n = 2;
        while pris.contains(&format!("{base} {n}")) {
            n += 1;
        }
        format!("{base} {n}")
    }

    /// Pose un nouvel élément. Deux éléments de même nom se confondraient dans
    /// le programme : le second en reçoit un autre.
    pub fn poser_un_neuf(&mut self, vers: &[usize], neuf: Piece, copie: bool) -> Option<Chemin> {
        let mut neuf = neuf;
        let chemins: Vec<Chemin> = neuf.parcourir().into_iter().map(|(c, _)| c).collect();
        for c in chemins {
            let p = neuf.sous_mut(&c)?;
            if p.compte() || p.modele.ecrit && !copie {
                let option = if p.modele.ecrit { "écrit" } else { "nom" };
                let nom = self.nom_libre(&p.nom());
                p.regler_texte(option, &nom);
            }
        }
        self.racine.inserer(vers, neuf).then(|| vers.to_vec())
    }

    /// Fixe à leur place les éléments d'un cadre, sauf `pris` : celui qu'on
    /// déplace ne dérange pas les autres. `besoin` est la hauteur que le cadre
    /// doit offrir si son contenu la donnait.
    pub fn figer(&mut self, cadre: &[usize], places: &Places, pris: Option<&[usize]>, besoin: f32) {
        let Some(c) = places.get(cadre).copied() else {
            return;
        };
        let parent = cadre.split_last().and_then(|(_, p)| self.racine.sous(p));
        let parent = parent.map(|p| (p.modele.genre, p.texte("aligner")));
        let Some(p) = self.racine.sous_mut(cadre) else {
            return;
        };
        let genre = p.modele.genre;
        if !se_pose_librement(genre) {
            return;
        }
        for (i, e) in p.enfants.iter_mut().enumerate() {
            let ici = [cadre, &[i]].concat();
            if e.libre() || e.modele.genre == "Ressort" || pris == Some(&ici[..]) {
                continue;
            }
            if let Some(r) = places.get(&ici) {
                e.detacher(*r, genre, false);
                e.situer(r.x - c.x, r.y - c.y);
            }
        }
        // Ses éléments ne lui donnent plus sa taille. La page, elle, a celle de
        // la fenêtre.
        let Some((parent, aligner)) = parent else {
            return;
        };
        let grandit = p.nombre("grandir").is_some_and(|n| n > 0.0) && !p.libre();
        let etire = !p.libre()
            && match parent {
                "Ligne" => grandit,
                "Grille" => true,
                _ => aligner.is_none_or(|a| a == "étirer"),
            };
        if p.brute("largeur").is_none() && !etire {
            p.regler("largeur", Some(mesure(c.l)));
        }
        let monte = grandit && !matches!(parent, "Ligne" | "Grille");
        if p.brute("hauteur").is_none() && !monte {
            p.regler("hauteur", Some(mesure(c.h.max(besoin))));
        }
    }

    /// Un ressort ne sert plus à rien dans un cadre où tout est posé. Renvoie
    /// le chemin de `choisi` après leur départ.
    fn oter_les_ressorts(&mut self, mut choisi: Chemin) -> Chemin {
        let toutes = self.racine.parcourir().into_iter();
        let cadres: Vec<Chemin> = toutes
            .filter(|(_, p)| p.modele.cadre)
            .map(|(c, _)| c)
            .collect();
        // Du dernier au premier : les chemins qui restent à suivre ne changent pas.
        for c in cadres.into_iter().rev() {
            let Some(p) = self.racine.sous_mut(&c) else {
                continue;
            };
            let ressort = |e: &Piece| e.modele.genre == "Ressort";
            let pose = p.enfants.iter().any(Piece::libre);
            if !pose || !p.enfants.iter().all(|e| ressort(e) || e.libre()) {
                continue;
            }
            for i in (0..p.enfants.len()).rev() {
                if ressort(&p.enfants[i]) {
                    p.enfants.remove(i);
                    if choisi.len() > c.len() && choisi.starts_with(&c) && choisi[c.len()] > i {
                        choisi[c.len()] -= 1;
                    }
                }
            }
        }
        choisi
    }

    /// Pose un nouvel élément à cet endroit précis d'un cadre.
    pub fn poser_ici(
        &mut self,
        cadre: &[usize],
        genre: &str,
        (gauche, haut): (f32, f32),
        places: &Places,
    ) -> Option<Chemin> {
        let mut p = Piece::creer(genre)?;
        if genre == "Séparateur" || p.modele.cadre {
            p.regler("largeur", Some("240".into()));
        }
        if p.modele.cadre {
            p.regler("hauteur", Some("160".into()));
        }
        p.situer(gauche, haut);
        let besoin = haut + if p.modele.cadre { 172.0 } else { 72.0 };
        self.figer(cadre, places, None, besoin);
        let vers = self.racine.arrivee(cadre, ecran::depot::Place::Dans)?;
        let neuf = self.poser_un_neuf(&vers, p, false)?;
        Some(self.oter_les_ressorts(neuf))
    }

    /// Déplace un élément jusqu'à cet endroit précis d'un cadre. Les autres
    /// restent où ils sont, dans le cadre qu'il quitte comme dans l'autre.
    pub fn deplacer_ici(
        &mut self,
        de: &[usize],
        cadre: &[usize],
        (gauche, haut): (f32, f32),
        places: &Places,
    ) -> Option<Chemin> {
        let (_, parent) = de.split_last()?;
        if cadre.starts_with(de) {
            return None;
        }
        let r = places.get(de).copied();
        let besoin = haut + r.map_or(60.0, |r| r.h) + 12.0;
        self.figer(cadre, places, Some(de), besoin);
        if parent != cadre {
            self.figer(parent, places, Some(de), 0.0);
        }
        let genre = self.racine.sous(parent)?.modele.genre;
        let p = self.racine.sous_mut(de)?;
        if let Some(r) = r.filter(|_| !p.libre()) {
            p.detacher(r, genre, true);
        }
        p.situer(gauche, haut);
        let arrive = match parent == cadre {
            true => de.to_vec(),
            false => {
                let vers = self.racine.arrivee(cadre, ecran::depot::Place::Dans)?;
                self.racine.deplacer(de, &vers)?
            }
        };
        Some(self.oter_les_ressorts(arrive))
    }

    /// Une place sous les éléments posés librement dans un cadre ; rien s'ils
    /// se rangent à la suite.
    pub fn place_libre(&self, cadre: &[usize], places: &Places) -> Option<(f32, f32)> {
        let (p, c) = (self.racine.sous(cadre)?, places.get(cadre)?);
        if !p.enfants.iter().any(Piece::libre) {
            return None;
        }
        let siennes = (0..p.enfants.len()).filter_map(|i| places.get(&[cadre, &[i]].concat()));
        let (gauche, bas) = siennes.fold((c.l, 0.0_f32), |(g, b), r| {
            (g.min(r.x - c.x), b.max(r.y + r.h - c.y))
        });
        Some((gauche, (bas + 12.0).min((c.h - 48.0).max(0.0))))
    }

    /// Remet les éléments d'un cadre à la suite, dans l'ordre où on les lit.
    pub fn ranger(&mut self, cadre: &[usize], places: &Places) -> Option<()> {
        let p = self.racine.sous_mut(cadre).filter(|p| p.modele.cadre)?;
        let mut tous: Vec<(f32, f32, Piece)> = std::mem::take(&mut p.enfants)
            .into_iter()
            .enumerate()
            .map(|(i, e)| {
                let r = places.get(&[cadre, &[i]].concat()).copied();
                let r = r.unwrap_or_default();
                (r.y, r.x, e)
            })
            .collect();
        let ligne = p.modele.genre == "Ligne";
        tous.sort_by(|a, b| {
            match ligne {
                true => (a.1, a.0).partial_cmp(&(b.1, b.0)),
                false => (a.0, a.1).partial_cmp(&(b.0, b.1)),
            }
            .unwrap_or(std::cmp::Ordering::Equal)
        });
        p.enfants = tous.into_iter().map(|t| t.2).collect();
        p.enfants.iter_mut().for_each(Piece::ranger);
        Some(())
    }

    /// Change le nom d'un élément. Faux si un autre le porte déjà.
    pub fn nommer(&mut self, chemin: &[usize], option: &str, nom: &str) -> bool {
        let Some(p) = self.racine.sous(chemin) else {
            return false;
        };
        let (avant, compte) = (p.nom(), p.compte());
        let porte = |n: &str| {
            let toutes = self.racine.parcourir();
            toutes
                .iter()
                .any(|(c, p)| c != chemin && p.compte() && p.nom() == n)
        };
        if compte && (nom.trim().is_empty() || porte(nom)) {
            return false;
        }
        if let (true, false, Ok(a)) = (compte, porte(&avant), &mut self.actions) {
            a.renommer(&avant, nom);
        }
        if let Some(p) = self.racine.sous_mut(chemin) {
            p.regler_texte(option, nom);
        }
        true
    }

    pub fn retirer(&mut self, chemin: &[usize]) -> Option<Piece> {
        let retiree = self.racine.retirer(chemin)?;
        let restent = |n: &String| {
            let toutes = self.racine.parcourir();
            toutes.iter().any(|(_, p)| p.compte() && p.nom() == *n)
        };
        let partis = retiree.parcourir().into_iter().filter(|(_, p)| p.compte());
        let partis: Vec<String> = partis.map(|(_, p)| p.nom()).collect();
        let partis: Vec<String> = partis.into_iter().filter(|n| !restent(n)).collect();
        if let Ok(a) = &mut self.actions {
            a.oublier(&partis);
        }
        self.accorder();
        Some(retiree)
    }

    /// Donne une action à un élément.
    pub fn agir(&mut self, chemin: &[usize], choix: Proposition) -> Option<()> {
        let mut effet = choix.effet;
        let cible = self.racine.sous(&choix.cible)?;
        if !cible.compte() {
            // Un texte devient un élément que le programme retrouve. Il garde ce
            // qu'il montre ; son nom est court, et à lui seul.
            let ecrit = cible.nom();
            let mut nom = String::new();
            for mot in ecrit.split_whitespace() {
                if !nom.is_empty() && nom.chars().count() + mot.chars().count() > 24 {
                    break;
                }
                nom = format!("{nom} {mot}").trim().into();
            }
            let toutes = self.racine.parcourir();
            let seul = !toutes
                .iter()
                .any(|(c, p)| *c != choix.cible && p.nom() == nom);
            let nom = match (nom.is_empty(), seul) {
                (true, _) => self.nom_libre("Texte"),
                (_, true) => nom,
                _ => self.nom_libre(&nom),
            };
            effet.viser(&nom);
            let p = self.racine.sous_mut(&choix.cible)?;
            p.regler_texte("écrit", &nom);
            p.vivant = Some(en_litteral(&ecrit));
        }
        let depuis = self.racine.sous(chemin)?;
        self.actions.as_mut().ok()?.ajouter(depuis, effet);
        Some(())
    }

    /// Un texte qu'aucune action ne change redevient un simple texte.
    pub fn accorder(&mut self) {
        let Ok(a) = &self.actions else { return };
        let toutes = self.racine.parcourir().into_iter();
        let libres = toutes.filter(|(_, p)| p.vivant.is_some() && !a.emploie(&p.nom()));
        let libres: Vec<Chemin> = libres.map(|(c, _)| c).collect();
        for c in libres {
            if let Some(p) = self.racine.sous_mut(&c) {
                let depart = p.vivant.take();
                p.regler("écrit", depart);
            }
        }
    }
}

/// Met à jour la ligne `depuis écran importer`.
fn importer(source: &str, racine: &Piece) -> String {
    const DEBUT: &str = "depuis écran importer ";
    let mut noms: Vec<&str> = racine
        .parcourir()
        .iter()
        .map(|(_, p)| p.modele.genre)
        .collect();
    let ancienne = source.lines().find(|l| {
        l.strip_prefix(DEBUT)
            .is_some_and(|s| !s.contains(['(', '\\', '#']) && !s.contains(" comme "))
    });
    let reste = ancienne.map_or(source.to_string(), |a| source.replacen(a, "", 1));
    let employe = |nom: &str| {
        reste.match_indices(nom).any(|(i, _)| {
            let lettre = |c: Option<char>| c.is_some_and(|c| c.is_alphanumeric() || c == '_');
            !lettre(reste[..i].chars().next_back())
                && !lettre(reste[i + nom.len()..].chars().next())
        })
    };
    let anciens: Vec<&str> = ancienne
        .and_then(|l| l.strip_prefix(DEBUT))
        .map(|s| {
            s.split(',')
                .map(str::trim)
                .filter(|n| !n.is_empty())
                .collect()
        })
        .unwrap_or_default();
    noms.extend(anciens.iter().filter(|n| modele(n).is_some() && employe(n)));
    noms.sort_unstable();
    noms.dedup();
    noms.extend(anciens.iter().filter(|n| modele(n).is_none()));
    let neuve = format!("{DEBUT}{}", noms.join(", "));
    match ancienne {
        Some(a) => source.replacen(a, &neuve, 1),
        None => {
            // Après les commentaires du début.
            let tete: usize = source
                .split_inclusive('\n')
                .take_while(|l| l.starts_with('#') || l.trim().is_empty())
                .map(str::len)
                .sum();
            format!("{}{neuve}\n{}", &source[..tete], &source[tete..])
        }
    }
}

struct Lecteur<'a> {
    source: &'a str,
    place: usize,
}

impl Lecteur<'_> {
    fn refus(&self, raison: impl Into<String>) -> Refus {
        Refus {
            ligne: Some(self.source[..self.place].matches('\n').count()),
            raison: raison.into(),
        }
    }

    fn reste(&self) -> &str {
        &self.source[self.place..]
    }

    fn avancer(&mut self) {
        self.place += self.reste().len() - self.reste().trim_start().len();
    }

    fn passer(&mut self, signe: &str) -> bool {
        self.avancer();
        let oui = self.reste().starts_with(signe);
        if oui {
            self.place += signe.len();
        }
        oui
    }

    fn exiger(&mut self, signe: &str) -> Result<(), Refus> {
        match self.passer(signe) {
            true => Ok(()),
            false if self.reste().starts_with('#') => {
                Err(self.refus("un commentaire placé dans la vue serait perdu"))
            }
            false => Err(self.refus(format!("« {signe} » attendu"))),
        }
    }

    fn mot(&mut self) -> String {
        self.avancer();
        let mot: String = self
            .reste()
            .chars()
            .take_while(|c| c.is_alphanumeric() || *c == '_')
            .collect();
        self.place += mot.len();
        mot
    }

    /// Une valeur, telle qu'elle est écrite, jusqu'à la virgule ou la
    /// parenthèse qui la suit.
    fn valeur(&mut self) -> Result<String, Refus> {
        self.avancer();
        let debut = self.place;
        let mut ouvrants = 0usize;
        let mut guillemet: Option<char> = None;
        let mut echappe = false;
        for (i, c) in self.source[debut..].char_indices() {
            if let Some(g) = guillemet {
                match c {
                    '\n' => break,
                    _ if echappe => echappe = false,
                    '\\' => echappe = true,
                    c if c == g => guillemet = None,
                    _ => {}
                }
                continue;
            }
            match c {
                '"' | '\'' => guillemet = Some(c),
                '(' | '[' | '{' => ouvrants += 1,
                '#' => {
                    self.place = debut + i;
                    return Err(self.refus("un commentaire placé dans la vue serait perdu"));
                }
                ',' | ')' | ']' | '}' if ouvrants == 0 => {
                    self.place = debut + i;
                    let lue = self.source[debut..debut + i].trim_end();
                    return match lue.is_empty() {
                        true => Err(self.refus("une valeur manque")),
                        false => Ok(lue.to_string()),
                    };
                }
                ')' | ']' | '}' => ouvrants -= 1,
                _ => {}
            }
        }
        Err(self.refus("la vue n'est pas terminée"))
    }

    fn piece(&mut self) -> Result<Piece, Refus> {
        let depart = self.place;
        let genre = self.mot();
        let Some(modele) = modele(&genre) else {
            self.place = depart;
            return Err(match self.reste().starts_with('#') {
                true => self.refus("un commentaire placé dans la vue serait perdu"),
                false => self.refus(format!("l'élément « {genre} » est inconnu du dessin")),
            });
        };
        let mut p = Piece {
            modele,
            options: Vec::new(),
            vivant: None,
            enfants: Vec::new(),
            debut: depart,
        };
        let mut liens = Vec::new();
        self.exiger("(")?;
        while !self.passer(")") {
            self.argument(&mut p, &mut liens)?;
            if !self.passer(",") {
                self.exiger(")")?;
                break;
            }
        }
        // Le dessin refait les liens à partir du nom : ils doivent s'y accorder.
        let nom = en_litteral(&p.nom());
        let attendus = match modele.lien {
            Lien::Aucun => vec![],
            Lien::Geste => vec![format!("gestes.obtenir({nom})")],
            Lien::Valeur(d) if modele.genre == "Progression" => {
                vec![format!("valeurs.obtenir({nom}, {d})")]
            }
            Lien::Valeur(d) => vec![
                format!("valeurs.obtenir({nom}, {d})"),
                format!("gestes.obtenir({nom})"),
            ],
        };
        if liens != attendus {
            self.place = depart;
            self.avancer();
            return Err(self.refus(format!(
                "les liens de {} avec le programme ont été changés à la main",
                p.modele.genre
            )));
        }
        Ok(p)
    }

    fn argument(&mut self, p: &mut Piece, liens: &mut Vec<String>) -> Result<(), Refus> {
        self.avancer();
        let depart = self.place;
        let mot = self.mot();
        if !mot.is_empty() && self.passer("=") && !self.reste().starts_with('=') {
            let valeur = self.valeur()?;
            if mot == "au_changement" && valeur.starts_with("gestes.obtenir(") {
                liens.push(valeur);
            } else {
                p.options.push((mot, valeur));
            }
            return Ok(());
        }
        self.place = depart;
        if modele(&mot).is_some() {
            if !p.modele.cadre {
                return Err(self.refus(format!(
                    "{} ne contient pas d'autre élément",
                    p.modele.genre
                )));
            }
            p.enfants.push(self.piece()?);
            return Ok(());
        }
        let valeur = self.valeur()?;
        if p.modele.ecrit && p.modele.lien == Lien::Aucun && p.brute("écrit").is_none() {
            // Un texte qu'une action change.
            if let Some((nom, d, "")) = obtenir(&valeur).filter(|(_, d, _)| en_clair(d).is_some()) {
                p.options.insert(0, ("écrit".into(), en_litteral(&nom)));
                p.vivant = Some(d);
                return Ok(());
            }
        }
        if valeur.starts_with("gestes.obtenir(") || valeur.starts_with("valeurs.obtenir(") {
            liens.push(valeur);
            return Ok(());
        }
        self.place = depart;
        if p.modele.ecrit && p.brute("écrit").is_none() && en_clair(&valeur).is_some() {
            self.valeur()?;
            p.options.insert(0, ("écrit".into(), valeur));
            return Ok(());
        }
        Err(self.refus(format!(
            "« {} » n'est pas un élément du dessin",
            valeur.lines().next().unwrap_or("")
        )))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use ecran::depot::Place;

    #[test]
    fn le_dessin_se_relit_et_ne_touche_que_la_vue() {
        let source = modele_de_fichier() + "\n# À moi\nx = \"Colonne\"  # reste\n";
        let mut d = Dessin::lire(&source).unwrap();
        assert_eq!(d.poser(&source), source);
        for (i, m) in MODELES.iter().enumerate() {
            assert!(d.racine.inserer(&[i], Piece::creer(m.genre).unwrap()));
        }
        d.racine
            .sous_mut(&[5])
            .unwrap()
            .regler_texte("écrit", "Dis \"oui\"\\\n");
        let neuf = d.poser(&source);
        assert!(
            neuf.ends_with("\n# À moi\nx = \"Colonne\"  # reste\n"),
            "{neuf}"
        );
        assert!(neuf.contains("depuis écran importer Bouton, Carte, Case, Champ, Colonne, Curseur, Défilant, Grille, Ligne, Progression, Ressort, Séparateur, Texte, Titre, lancer\n"), "{neuf}");
        let relu = Dessin::lire(&neuf).unwrap();
        assert!(relu.racine == d.racine);
        assert_eq!(relu.poser(&neuf), neuf);
        feron::analyser(&neuf).unwrap();
    }

    #[test]
    fn une_option_inconnue_est_gardee_et_un_calcul_refuse() {
        let source = "fonction vue(valeurs, gestes):\n    renvoyer Colonne(Texte(\"a\", fond=choisir(1, [2, 3])), intérieur=(8, 12))\n";
        let mut d = Dessin::lire(source).unwrap();
        d.racine.inserer(&[1], Piece::creer("Ressort").unwrap());
        let neuf = d.poser(source);
        assert!(neuf.starts_with("depuis écran importer Colonne, Ressort, Texte\n"));
        assert!(
            neuf.contains("Texte(\"a\", fond=choisir(1, [2, 3])),"),
            "{neuf}"
        );
        assert!(neuf.contains("intérieur=(8, 12),"));
        let refuse = |vue: &str| {
            let source = format!("fonction vue(valeurs, gestes):\n    renvoyer {vue}\n");
            Dessin::lire(&source).err().unwrap()
        };
        assert_eq!(
            refuse("Colonne(\n        Texte(\"a\"),  # note\n    )").ligne,
            Some(2)
        );
        assert!(refuse("Colonne(*lignes)").raison.contains("*lignes"));
        assert!(refuse("Colonne(Tableau([]))").raison.contains("Tableau"));
        assert!(refuse("Texte(\"a\")").raison.contains("cadre"));
        assert!(refuse("Colonne(Bouton(\"a\", gestes.obtenir(\"b\")))")
            .raison
            .contains("liens"));
        assert!(
            refuse("Colonne(").raison.contains("inconnu")
                || refuse("Colonne(").raison.contains("terminée")
        );
        assert!(Dessin::lire("x = 1\n").is_err());
        assert!(Dessin::lire(
            "fonction vue(valeurs, gestes):\n    x = 1\n    renvoyer Colonne()\n"
        )
        .is_err());
    }

    #[test]
    fn une_piece_deplacee_garde_les_autres_en_ordre() {
        let mut r = Piece::creer("Colonne").unwrap();
        for g in ["Titre", "Ligne", "Bouton"] {
            r.inserer(&[r.enfants.len()], Piece::creer(g).unwrap());
        }
        let noms = |r: &Piece| -> Vec<String> {
            r.parcourir()
                .iter()
                .map(|(c, p)| format!("{}{}", c.len(), p.modele.genre))
                .collect()
        };
        let vers = r.arrivee(&[1], Place::Dans).unwrap();
        assert_eq!(r.deplacer(&[0], &vers), Some(vec![0, 0]));
        assert_eq!(noms(&r), ["0Colonne", "1Ligne", "2Titre", "1Bouton"]);
        let vers = r.arrivee(&[1], Place::Apres).unwrap();
        assert_eq!(r.deplacer(&[0, 0], &vers), Some(vec![2]));
        assert_eq!(noms(&r), ["0Colonne", "1Ligne", "1Bouton", "1Titre"]);
        // Ni dans soi-même, ni à la même place, ni la racine.
        assert_eq!(r.deplacer(&[0], &[0, 0]), None);
        assert_eq!(r.deplacer(&[0], &[1]), None);
        assert_eq!(r.deplacer(&[], &[0]), None);
        assert_eq!(noms(&r).len(), 4);
    }
}
