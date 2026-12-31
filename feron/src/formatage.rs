//! `feron formater` : met en page un programme sans changer ce qu'il fait.
//!
//! Le texte est redécoupé par le lexer du langage, et non par une seconde
//! grammaire qui pourrait diverger. Seuls les blancs changent : quatre espaces
//! par niveau, une espace autour des opérateurs, deux avant un commentaire.
//! Les retours à la ligne choisis par l'auteur, ses commentaires et le contenu
//! de ses textes sont gardés.
//!
//! Avant de rendre un résultat, [`formater`] le relit : si un seul jeton ou un
//! seul commentaire diffère, le texte d'origine est laissé tel quel.

use crate::commande::{lire, signaler, ECHEC, SUCCES, USAGE};
use crate::erreurs::{Erreur, Etendue, Genre};
use crate::lexer::{decouper_en_place, Decoupe, Fragment, MotCle, TypeJeton};
use crate::verification::fichiers_de;
use crate::vocabulaire::est_souple;
use std::io::{self, Write};
use std::path::{Path, PathBuf};

const PAS: usize = 4;
/// Lignes vides gardées à la suite.
const VIDES: usize = 2;

/// Met en page `source`, ou explique pourquoi il est illisible.
pub fn formater(source: &str) -> Result<String, Erreur> {
    let avant = decouper_en_place(source)?;
    let resultat = Page::nouvelle(&avant).ecrire();
    let apres = decouper_en_place(&resultat)?;
    if !memes(&avant, &apres) {
        // Une erreur de cet outil ne doit jamais abîmer un programme.
        return Err(Erreur::nouvelle(
            Genre::Limite,
            "la mise en page changerait ce programme : il est laissé tel quel",
            Etendue::nouvelle(0, 0, 0),
        ));
    }
    Ok(resultat)
}

/// Vrai si les deux textes ont les mêmes jetons et les mêmes commentaires.
fn memes(a: &Decoupe, b: &Decoupe) -> bool {
    let jetons =
        |d: &Decoupe| -> Vec<String> { d.jetons.iter().map(|j| empreinte(&j.genre)).collect() };
    let commentaires = |d: &Decoupe| -> Vec<String> {
        d.commentaires.iter().map(|c| commentaire(d, *c)).collect()
    };
    jetons(a) == jetons(b) && commentaires(a) == commentaires(b)
}

/// Un jeton sans sa place. Les expressions des textes formatés comptent aussi.
fn empreinte(genre: &TypeJeton) -> String {
    match genre {
        TypeJeton::Format(fragments) => fragments
            .iter()
            .map(|f| match f {
                Fragment::Texte(t) => format!("{t:?}"),
                Fragment::Valeur(jetons, format) => {
                    let jetons: Vec<String> = jetons.iter().map(|j| empreinte(&j.genre)).collect();
                    format!("{{{}:{format:?}}}", jetons.join(" "))
                }
            })
            .collect(),
        autre => format!("{autre:?}"),
    }
}

/// Texte d'un commentaire, avec une espace après « # ».
fn commentaire(d: &Decoupe, (debut, fin): (usize, usize)) -> String {
    let texte: String = d.car[debut..fin].iter().collect();
    let texte = texte.trim_end();
    let croisillons = texte.len() - texte.trim_start_matches('#').len();
    let (signes, suite) = texte.split_at(croisillons);
    // `#!` en tête de fichier choisit le programme qui le lance.
    if suite.is_empty() || suite.starts_with([' ', '\t', '!']) {
        return format!("{signes}{suite}");
    }
    format!("{signes} {suite}")
}

/// Ce qui s'écrit : un jeton visible ou un commentaire.
#[derive(Clone, Copy)]
enum Piece {
    Jeton(usize),
    Commentaire(usize),
}

/// Une parenthèse, un crochet ou une accolade encore ouverts.
struct Ouvert {
    signe: &'static str,
    /// Colonne de ce qui suit le signe, avant et après la mise en page.
    avant: usize,
    apres: usize,
    /// `fonction(x): ...` dont le « : » n'est pas encore passé.
    anonymes: usize,
    /// Un type a été écrit pour le paramètre en cours.
    annote: bool,
}

struct Page<'a> {
    d: &'a Decoupe,
    sortie: String,
    /// Colonne où s'écrira la suite.
    colonne: usize,
    ouverts: Vec<Ouvert>,
}

impl<'a> Page<'a> {
    fn nouvelle(d: &'a Decoupe) -> Self {
        Self {
            d,
            sortie: String::new(),
            colonne: 0,
            ouverts: Vec::new(),
        }
    }

    fn ecrire(mut self) -> String {
        let lignes = self.lignes();
        // Largeurs d'origine des blocs ouverts : leur nombre donne le niveau.
        let mut niveaux = vec![0];
        let mut decalage = 0_isize;
        let mut derniere: Option<usize> = None;
        for (i, (debut, pieces)) in lignes.iter().enumerate() {
            let premiere = self.bornes(pieces[0]);
            let largeur = self.largeur(*debut, premiere.0);
            if let Some(fin) = derniere {
                let sauts = self.d.car[fin..premiere.0].iter().filter(|c| **c == '\n');
                let vides = sauts.count().saturating_sub(1).min(VIDES);
                self.sortie.extend(std::iter::repeat_n('\n', vides + 1));
            }
            let marge = if !self.ouverts.is_empty() {
                self.suite(pieces[0], largeur, decalage)
            } else {
                // Un commentaire suit le code qui vient, s'il n'est pas plus à
                // droite que lui ; sinon il termine le bloc qui précède.
                let code = self.code_suivant(&lignes[i..]);
                let repere = code.max(largeur);
                while niveaux.last().is_some_and(|n| *n > repere) {
                    niveaux.pop();
                }
                // Le code qui vient ouvre un bloc : le commentaire en fait partie.
                if niveaux.last().is_none_or(|n| *n < code) {
                    niveaux.push(code);
                }
                let marge = PAS * niveaux.len().saturating_sub(1);
                decalage = marge as isize - largeur as isize;
                marge
            };
            self.sortie.extend(std::iter::repeat_n(' ', marge));
            self.colonne = marge;
            self.ligne(pieces, *debut);
            derniere = pieces.last().map(|p| self.bornes(*p).1);
        }
        if !self.sortie.is_empty() {
            self.sortie.push('\n');
        }
        self.sortie
    }

    /// Lignes du texte qui portent quelque chose, et la position où chacune
    /// commence.
    fn lignes(&self) -> Vec<(usize, Vec<Piece>)> {
        let mut pieces: Vec<Piece> = (0..self.d.jetons.len())
            .filter(|i| {
                !matches!(
                    self.d.jetons[*i].genre,
                    TypeJeton::NouvelleLigne
                        | TypeJeton::Indentation
                        | TypeJeton::Desindentation
                        | TypeJeton::Fin
                )
            })
            .map(Piece::Jeton)
            .chain((0..self.d.commentaires.len()).map(Piece::Commentaire))
            .collect();
        pieces.sort_by_key(|p| self.bornes(*p).0);
        let mut lignes: Vec<(usize, Vec<Piece>)> = Vec::new();
        let mut fin = 0;
        for piece in pieces {
            let (debut, suite) = self.bornes(piece);
            let saut = self.d.car[fin..debut].iter().rposition(|c| *c == '\n');
            match (lignes.last_mut(), saut) {
                (Some((_, ligne)), None) => ligne.push(piece),
                (_, saut) => lignes.push((saut.map_or(0, |s| fin + s + 1), vec![piece])),
            }
            fin = suite;
        }
        lignes
    }

    fn bornes(&self, piece: Piece) -> (usize, usize) {
        match piece {
            Piece::Jeton(i) => self.d.bornes[i],
            Piece::Commentaire(i) => self.d.commentaires[i],
        }
    }

    /// Nombre de colonnes entre deux positions d'une ligne.
    fn largeur(&self, debut: usize, fin: usize) -> usize {
        let mut largeur = 0;
        for c in &self.d.car[debut..fin] {
            largeur += if *c == '\t' { PAS - largeur % PAS } else { 1 };
        }
        largeur
    }

    /// Largeur de la marge de la première de ces lignes qui contient du code.
    fn code_suivant(&self, lignes: &[(usize, Vec<Piece>)]) -> usize {
        lignes
            .iter()
            .find(|(_, p)| matches!(p[0], Piece::Jeton(_)))
            .map_or(0, |(debut, p)| self.largeur(*debut, self.bornes(p[0]).0))
    }

    /// Marge d'une ligne qui continue une parenthèse ouverte plus haut.
    fn suite(&self, premiere: Piece, largeur: usize, decalage: isize) -> usize {
        match self.ouverts.last() {
            // Alignée sous le premier élément, elle le reste.
            Some(o) if o.avant == largeur && !self.ferme(premiere) => o.apres,
            _ => largeur.saturating_add_signed(decalage),
        }
    }

    fn ferme(&self, piece: Piece) -> bool {
        matches!(piece, Piece::Jeton(i) if est_fermant(&self.d.jetons[i].genre))
    }

    fn ligne(&mut self, pieces: &[Piece], debut: usize) {
        let mut avant: Option<usize> = None;
        for (rang, piece) in pieces.iter().enumerate() {
            match piece {
                Piece::Commentaire(c) => {
                    if rang > 0 {
                        self.ajouter("  ");
                    }
                    let texte = commentaire(self.d, self.d.commentaires[*c]);
                    self.ajouter(&texte);
                }
                Piece::Jeton(i) => {
                    if let Some(avant) = avant {
                        if self.espace(avant, *i) {
                            self.ajouter(" ");
                        }
                    }
                    let texte = self.texte(*i);
                    self.ajouter(&texte);
                    self.suivre(*i, debut);
                    avant = Some(*i);
                }
            }
        }
    }

    fn ajouter(&mut self, texte: &str) {
        self.sortie.push_str(texte);
        match texte.rfind('\n') {
            Some(saut) => self.colonne = texte[saut + 1..].chars().count(),
            None => self.colonne += texte.chars().count(),
        }
    }

    /// Le jeton tel qu'il est écrit, sauf les mots composés comme « tant que ».
    fn texte(&self, i: usize) -> String {
        match &self.d.jetons[i].genre {
            TypeJeton::Mot(_) => {
                let (debut, fin) = self.d.bornes[i];
                let texte: String = self.d.car[debut..fin].iter().collect();
                texte.split_whitespace().collect::<Vec<_>>().join(" ")
            }
            _ => {
                let (debut, fin) = self.d.bornes[i];
                let texte: String = self.d.car[debut..fin].iter().collect();
                texte.replace("\r\n", "\n")
            }
        }
    }

    /// Tient à jour les parenthèses ouvertes.
    fn suivre(&mut self, i: usize, debut: usize) {
        match &self.d.jetons[i].genre {
            TypeJeton::Symbole(signe @ ("(" | "[" | "{")) => {
                let fin = self.d.bornes[i].1;
                self.ouverts.push(Ouvert {
                    signe,
                    avant: self.largeur(self.debut_de_ligne(fin, debut), fin),
                    apres: self.colonne,
                    anonymes: 0,
                    annote: false,
                });
            }
            TypeJeton::Symbole(")" | "]" | "}") => {
                self.ouverts.pop();
            }
            TypeJeton::Symbole(",") => {
                if let Some(o) = self.ouverts.last_mut() {
                    o.annote = false;
                }
            }
            TypeJeton::Symbole(":") => {
                if let Some(o) = self.ouverts.last_mut() {
                    if o.anonymes > 0 {
                        o.anonymes -= 1;
                    } else {
                        o.annote = true;
                    }
                }
            }
            TypeJeton::Mot(MotCle::Fonction) => {
                if let Some(o) = self.ouverts.last_mut() {
                    o.anonymes += 1;
                }
            }
            _ => {}
        }
    }

    /// Début de la ligne d'origine qui contient `fin`. Un texte sur plusieurs
    /// lignes a pu en ouvrir une autre depuis `debut`.
    fn debut_de_ligne(&self, fin: usize, debut: usize) -> usize {
        let saut = self.d.car[debut..fin].iter().rposition(|c| *c == '\n');
        saut.map_or(debut, |s| debut + s + 1)
    }

    /// Vrai s'il faut une espace entre deux jetons voisins d'une ligne.
    fn espace(&self, avant: usize, apres: usize) -> bool {
        use TypeJeton::{Mot, Nom, Symbole};
        let genre = |i: usize| &self.d.jetons[i].genre;
        let (a, b) = (genre(avant), genre(apres));
        let ecrite = self.d.bornes[avant].1 < self.d.bornes[apres].0;
        let dans = self.ouverts.last().map(|o| o.signe);
        match (a, b) {
            (Symbole("(" | "[" | "{"), _) | (_, Symbole(")" | "]" | "}" | "," | ";")) => false,
            (Symbole("," | ";"), _) => true,
            // Le « : » d'une tranche se serre des deux côtés.
            (_, Symbole(":")) => false,
            (Symbole(":"), _) => {
                // Son propre passage a déjà refermé la fonction anonyme.
                let anonyme = self.anonyme_finie(avant);
                dans != Some("[") || anonyme
            }
            // `depuis .a` n'existe pas en Feron : un point colle toujours.
            (Symbole("."), _) | (_, Symbole(".")) => false,
            (Symbole("="), _) | (_, Symbole("=")) => match self.ouverts.last() {
                Some(o) if o.signe == "(" => o.annote,
                _ => true,
            },
            (Symbole("@"), _) if !self.a_gauche_une_valeur(avant) => false,
            (Symbole("~"), _) => false,
            (Symbole("+" | "-" | "*" | "**"), _) if !self.a_gauche_une_valeur(avant) => false,
            (Nom(n), Symbole("(" | "[")) if est_souple(n) => ecrite,
            (Mot(MotCle::Fonction), Symbole("(")) => false,
            (_, Symbole("(" | "[")) if self.est_valeur(avant) => false,
            (Symbole("..."), Symbole("...")) => true,
            _ => true,
        }
    }

    /// Vrai si le « : » placé là termine l'en-tête d'une fonction anonyme.
    fn anonyme_finie(&self, i: usize) -> bool {
        // Le jeton d'avant ferme les paramètres ; on remonte jusqu'au mot.
        if i == 0 || self.d.jetons[i - 1].genre != TypeJeton::Symbole(")") {
            return false;
        }
        let mut profondeur = 0;
        for j in (0..i).rev() {
            match &self.d.jetons[j].genre {
                TypeJeton::Symbole(")" | "]" | "}") => profondeur += 1,
                TypeJeton::Symbole("(" | "[" | "{") => {
                    profondeur -= 1;
                    if profondeur == 0 {
                        return j > 0
                            && self.d.jetons[j - 1].genre == TypeJeton::Mot(MotCle::Fonction);
                    }
                }
                _ => {}
            }
        }
        false
    }

    /// Vrai si le signe placé là a une valeur à sa gauche : il est alors un
    /// calcul entre deux valeurs, et non le signe d'une seule.
    fn a_gauche_une_valeur(&self, i: usize) -> bool {
        i > 0 && self.est_valeur(i - 1)
    }

    /// Vrai si ce jeton termine une valeur.
    fn est_valeur(&self, i: usize) -> bool {
        match &self.d.jetons[i].genre {
            TypeJeton::Entier(_)
            | TypeJeton::Grand(_)
            | TypeJeton::Decimal(_)
            | TypeJeton::Texte(_)
            | TypeJeton::Format(_)
            | TypeJeton::Symbole(")" | "]" | "}" | "...") => true,
            // `x à défaut -1` : le second mot attend une valeur.
            TypeJeton::Nom(n) if n == "défaut" => {
                i == 0 || !matches!(&self.d.jetons[i - 1].genre, TypeJeton::Nom(a) if a == "à")
            }
            TypeJeton::Nom(n) => !(est_souple(n) && self.ouvre_une_ligne(i)),
            TypeJeton::Mot(m) => {
                matches!(m, MotCle::Vrai | MotCle::Faux | MotCle::Rien)
                    // Après un point, un mot-clé est un simple nom.
                    || i > 0 && self.d.jetons[i - 1].genre == TypeJeton::Symbole(".")
            }
            _ => false,
        }
    }

    fn ouvre_une_ligne(&self, i: usize) -> bool {
        i == 0
            || matches!(
                self.d.jetons[i - 1].genre,
                TypeJeton::NouvelleLigne | TypeJeton::Indentation | TypeJeton::Desindentation
            )
    }
}

fn est_fermant(genre: &TypeJeton) -> bool {
    matches!(genre, TypeJeton::Symbole(")" | "]" | "}"))
}

/// `feron formater [--vérifier] [fichiers et dossiers]`
pub fn commander(arguments: &[&str]) -> i32 {
    let mut verifier = false;
    let mut chemins = Vec::new();
    for argument in arguments {
        match *argument {
            "--verifier" | "--vérifier" => verifier = true,
            option if option.starts_with("--") => {
                signaler(&format!(
                    "« {option} » est inconnue de feron formater\n   = aide : la seule option est --vérifier"
                ));
                return USAGE;
            }
            chemin => chemins.push(chemin),
        }
    }
    // « - » met en page le texte reçu, pour les éditeurs.
    if chemins == ["-"] {
        return depuis_l_entree();
    }
    if chemins.is_empty() {
        chemins.push(".");
    }
    let mut fichiers: Vec<PathBuf> = Vec::new();
    for chemin in chemins {
        match fichiers_de(Path::new(chemin)) {
            Ok(trouves) => fichiers.extend(trouves),
            Err(message) => return signaler(&message),
        }
    }
    let (mut changes, mut refuses) = (0, 0);
    for fichier in &fichiers {
        let nom = fichier.strip_prefix(".").unwrap_or(fichier);
        let nom = nom.display().to_string();
        let issue = lire(&nom).and_then(|avant| {
            let apres = formater(&avant).map_err(|e| e.afficher(&avant, &nom))?;
            if apres == avant {
                return Ok(false);
            }
            if !verifier {
                crate::fournis::remplacer(fichier, &apres).map_err(|cause| {
                    format!("Erreur de fichier : impossible d'écrire « {nom} » ({cause})")
                })?;
            }
            Ok(true)
        });
        match issue {
            Ok(false) => {}
            Ok(true) => {
                changes += 1;
                let action = if verifier {
                    "à mettre en page"
                } else {
                    "mis en page"
                };
                let _ = writeln!(io::stdout(), "{nom} : {action}");
            }
            Err(message) => {
                refuses += 1;
                signaler(&message);
            }
        }
    }
    let s = |n: usize| if n > 1 { "s" } else { "" };
    let n = fichiers.len();
    let lus = format!("{n} fichier{} lu{}", s(n), s(n));
    let bilan = match (changes, verifier) {
        (0, _) => format!("{lus}, rien à changer"),
        (n, true) => format!("{lus}, {n} à mettre en page"),
        (n, false) => format!("{lus}, {n} mis en page"),
    };
    let _ = writeln!(io::stdout(), "{bilan}");
    if refuses > 0 || verifier && changes > 0 {
        ECHEC
    } else {
        SUCCES
    }
}

fn depuis_l_entree() -> i32 {
    let mut source = String::new();
    if let Err(cause) = io::Read::read_to_string(&mut io::stdin(), &mut source) {
        return signaler(&format!("Erreur de lecture : {cause}"));
    }
    match formater(&source) {
        Ok(texte) => match io::stdout().write_all(texte.as_bytes()) {
            Ok(()) => SUCCES,
            Err(_) => ECHEC,
        },
        Err(erreur) => signaler(&erreur.afficher(&source, "entrée")),
    }
}
