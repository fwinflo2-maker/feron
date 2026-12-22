//! Fonctions et méthodes fournies par Feron, et corrections proposées quand
//! un nom n'existe pas.

use crate::erreurs::{Erreur, Etendue, Genre};
use crate::eval::{
    cle, comparables, trop_d_elements, trop_grand, trop_profond, Evaluateur, Resultat,
};
use crate::valeurs::{egal, ordre, Cle, Dictionnaire, Intervalle, Liste, Valeur};
use crate::valeurs::{ELEMENTS_MAX, TEXTE_MAX};
use std::cmp::Ordering;
use std::io::BufRead;
use Valeur::{Booleen, Decimal, Entier, Rien, Texte};

/// Déclare une énumération dont chaque cas porte un nom écrit en Feron.
macro_rules! noms {
    ($(#[$doc:meta])* $type:ident { $($cas:ident = $nom:literal,)* }) => {
        $(#[$doc])*
        #[derive(Debug, Clone, Copy, PartialEq, Eq)]
        pub enum $type { $($cas,)* }

        impl $type {
            pub const TOUTES: [Self; [$($nom),*].len()] = [$(Self::$cas),*];

            pub fn nom(self) -> &'static str {
                match self { $(Self::$cas => $nom,)* }
            }
        }
    };
}

noms! {
    /// Fonctions disponibles sans rien importer.
    Interne {
        Afficher = "afficher",
        Demander = "demander",
        Longueur = "longueur",
        Type = "type",
        Entier = "entier",
        Decimal = "décimal",
        Texte = "texte",
        Booleen = "booléen",
        Liste = "liste",
        Tuple = "tuple",
        Intervalle = "intervalle",
        Minimum = "minimum",
        Maximum = "maximum",
        Somme = "somme",
        Arrondir = "arrondir",
        Absolu = "absolu",
        Echouer = "échouer",
    }
}

noms! {
    /// Méthodes des listes, des tuples, des dictionnaires et des textes.
    Methode {
        Ajouter = "ajouter",
        Inserer = "insérer",
        Retirer = "retirer",
        Position = "position",
        Compter = "compter",
        Copier = "copier",
        Inverser = "inverser",
        Trier = "trier",
        Cles = "clés",
        Valeurs = "valeurs",
        Elements = "éléments",
        Obtenir = "obtenir",
        Majuscules = "majuscules",
        Minuscules = "minuscules",
        Separer = "séparer",
        Joindre = "joindre",
        Remplacer = "remplacer",
        Nettoyer = "nettoyer",
        CommencePar = "commence_par",
        FinitPar = "finit_par",
    }
}

impl Interne {
    /// Nombre minimal et maximal de valeurs acceptées.
    fn arite(self) -> (usize, usize) {
        match self {
            Self::Afficher => (0, usize::MAX),
            Self::Minimum | Self::Maximum => (1, usize::MAX),
            Self::Demander | Self::Liste | Self::Tuple => (0, 1),
            Self::Intervalle => (1, 3),
            Self::Arrondir => (1, 2),
            _ => (1, 1),
        }
    }
}

impl Methode {
    pub fn depuis_nom(nom: &str) -> Option<Self> {
        Self::TOUTES.into_iter().find(|m| m.nom() == nom)
    }

    /// Nom à proposer à la place d'une méthode inconnue.
    pub fn suggestion(nom: &str) -> Option<&'static str> {
        let methode = match nom {
            "append" | "add" | "push" => Self::Ajouter,
            "insert" => Self::Inserer,
            "pop" | "remove" => Self::Retirer,
            "index" | "find" => Self::Position,
            "count" => Self::Compter,
            "copy" => Self::Copier,
            "reverse" => Self::Inverser,
            "sort" => Self::Trier,
            "keys" => Self::Cles,
            "values" => Self::Valeurs,
            "items" => Self::Elements,
            "get" => Self::Obtenir,
            "upper" => Self::Majuscules,
            "lower" => Self::Minuscules,
            "split" => Self::Separer,
            "join" => Self::Joindre,
            "replace" => Self::Remplacer,
            "strip" => Self::Nettoyer,
            "startswith" => Self::CommencePar,
            "endswith" => Self::FinitPar,
            _ => {
                let proche = proche(nom, Self::TOUTES.into_iter().map(Self::nom))?;
                return Self::depuis_nom(&proche).map(Self::nom);
            }
        };
        Some(methode.nom())
    }

    fn arite(self) -> (usize, usize) {
        match self {
            Self::Inserer | Self::Remplacer => (2, 2),
            Self::Obtenir => (1, 2),
            Self::Retirer | Self::Separer => (0, 1),
            Self::Ajouter
            | Self::Position
            | Self::Compter
            | Self::Joindre
            | Self::CommencePar
            | Self::FinitPar => (1, 1),
            _ => (0, 0),
        }
    }
}

/// Écriture Feron d'un mot de Python, ou d'un mot-clé sans son accent.
pub fn equivalent(nom: &str) -> Option<&'static str> {
    Some(match nom {
        "True" | "true" => "vrai",
        "False" | "false" => "faux",
        "None" | "null" | "pass" => "rien",
        "and" => "et",
        "or" => "ou",
        "not" => "non",
        "in" => "dans",
        "if" => "si condition:",
        "elif" => "sinon si condition:",
        "else" => "sinon:",
        "for" => "pour x dans liste:",
        "while" => "tant que condition:",
        "def" => "fonction nom():",
        "return" => "retourner",
        "break" | "arreter" => "arrêter",
        "continue" => "continuer",
        "try" => "essayer:",
        "except" => "sauf:",
        "raise" => "échouer(\"message\")",
        "print" => "afficher(...)",
        "input" => "demander(...)",
        "len" => "longueur(...)",
        "range" => "intervalle(...)",
        "int" => "entier(...)",
        "float" => "décimal(...)",
        "str" => "texte(...)",
        "bool" => "booléen(...)",
        "list" => "liste(...)",
        "dict" => "{} pour un dictionnaire vide",
        "min" => "minimum(...)",
        "max" => "maximum(...)",
        "sum" => "somme(...)",
        "round" => "arrondir(...)",
        "abs" => "absolu(...)",
        _ => return None,
    })
}

fn sans_accent(nom: &str) -> Vec<char> {
    nom.chars()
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

/// Nombre de lettres à changer, ajouter ou retirer pour passer de `a` à `b`.
fn distance(a: &[char], b: &[char]) -> usize {
    let mut ligne: Vec<usize> = (0..=b.len()).collect();
    for (i, x) in a.iter().enumerate() {
        let mut diagonale = ligne[0];
        ligne[0] = i + 1;
        for (j, y) in b.iter().enumerate() {
            let remplacer = diagonale + usize::from(x != y);
            diagonale = ligne[j + 1];
            ligne[j + 1] = remplacer.min(diagonale + 1).min(ligne[j] + 1);
        }
    }
    ligne[b.len()]
}

/// Le nom le plus ressemblant, s'il ne diffère que par une faute de frappe.
pub fn proche<'a>(nom: &str, candidats: impl Iterator<Item = &'a str>) -> Option<String> {
    let cherche = sans_accent(nom);
    // Sur un nom très court, une seule lettre change tout.
    let tolerance = match cherche.len() {
        0..=3 => 0,
        4..=6 => 1,
        7..=40 => 2,
        _ => return None,
    };
    candidats
        .map(|c| (distance(&cherche, &sans_accent(c)), c))
        .filter(|(d, c)| *d <= tolerance && *c != nom)
        .min()
        .map(|(_, c)| c.to_string())
}

fn verifier_nombre(
    nom: &str,
    (min, max): (usize, usize),
    recu: usize,
    e: Etendue,
) -> Result<(), Erreur> {
    if (min..=max).contains(&recu) {
        return Ok(());
    }
    let attendu = if max == usize::MAX {
        format!("au moins {min}")
    } else if min == max {
        min.to_string()
    } else {
        format!("de {min} à {max}")
    };
    Err(mauvais_nombre(nom, &attendu, max.min(min.max(1)), recu, e))
}

/// Erreur commune aux fonctions fournies et à celles du programme.
pub(crate) fn mauvais_nombre(
    nom: &str,
    attendu: &str,
    nombre: usize,
    recu: usize,
    e: Etendue,
) -> Erreur {
    let s = if nombre > 1 || attendu.starts_with("de") {
        "s"
    } else {
        ""
    };
    let r = if recu > 1 { "s" } else { "" };
    let attendu = if attendu == "0" { "aucune" } else { attendu };
    let recu = if recu == 0 {
        "aucune".to_string()
    } else {
        recu.to_string()
    };
    Erreur::nouvelle(
        Genre::Type,
        format!("{nom}() attend {attendu} valeur{s}, {recu} reçue{r}"),
        e,
    )
}

fn attendu(nom: &str, quoi: &str, recu: &Valeur, e: Etendue) -> Erreur {
    Erreur::nouvelle(
        Genre::Type,
        format!("{nom}() attend {quoi}, pas {}", recu.article()),
        e,
    )
}

fn erreur_de_valeur(message: impl Into<String>, e: Etendue) -> Erreur {
    Erreur::nouvelle(Genre::Valeur, message, e)
}

fn texte_produit(t: String, e: Etendue) -> Resultat<Valeur> {
    if t.len() > TEXTE_MAX {
        return Err(crate::eval::texte_trop_long(e).into());
    }
    Ok(Valeur::texte(t))
}

/// Raccourcit un texte cité dans un message d'erreur.
fn extrait(t: &str) -> String {
    let debut: String = t.chars().take(30).collect();
    if debut.len() < t.len() {
        format!("{debut}...")
    } else {
        debut
    }
}

fn en_entier(v: &Valeur, e: Etendue) -> Resultat<Valeur> {
    Ok(Entier(match v {
        Entier(n) => *n,
        Booleen(b) => i64::from(*b),
        Decimal(d) => tronquer(d.trunc(), e)?,
        Texte(t) => t.trim().parse().map_err(|_| {
            let erreur =
                erreur_de_valeur(format!("« {} » n'est pas un nombre entier", extrait(t)), e);
            if t.trim().replace(',', ".").parse::<f64>().is_ok() {
                erreur.avec_aide("convertissez d'abord en décimal : entier(décimal(t))")
            } else {
                erreur
            }
        })?,
        _ => return Err(attendu("entier", "un nombre ou un texte", v, e).into()),
    }))
}

fn tronquer(d: f64, e: Etendue) -> Result<i64, Erreur> {
    // 2^63 est exact en décimal ; au-delà, la conversion perdrait la valeur.
    if (-9_223_372_036_854_775_808.0..9_223_372_036_854_775_808.0).contains(&d) {
        Ok(d as i64)
    } else {
        Err(trop_grand(e))
    }
}

fn en_decimal(v: &Valeur, e: Etendue) -> Resultat<Valeur> {
    Ok(Decimal(match v {
        Entier(n) => *n as f64,
        Decimal(d) => *d,
        Booleen(b) => f64::from(u8::from(*b)),
        Texte(t) => match t.trim().parse::<f64>() {
            Ok(d) if d.is_finite() => d,
            _ => {
                let erreur = erreur_de_valeur(format!("« {} » n'est pas un nombre", extrait(t)), e);
                return Err(if t.contains(',') {
                    erreur.avec_aide("la partie décimale s'écrit après un point : 3.14")
                } else {
                    erreur
                }
                .into());
            }
        },
        _ => return Err(attendu("décimal", "un nombre ou un texte", v, e).into()),
    }))
}

fn arrondir(v: &Valeur, chiffres: Option<&Valeur>, e: Etendue) -> Resultat<Valeur> {
    let chiffres = match chiffres {
        None => None,
        Some(Entier(n @ 0..=15)) => Some(*n as i32),
        Some(Entier(_)) => {
            return Err(erreur_de_valeur("arrondir() garde de 0 à 15 décimales", e).into())
        }
        Some(autre) => return Err(attendu("arrondir", "un nombre de décimales", autre, e).into()),
    };
    match (v, chiffres) {
        (Entier(n), _) => Ok(Entier(*n)),
        (Decimal(d), None) => Ok(Entier(tronquer(d.round(), e)?)),
        (Decimal(d), Some(n)) => {
            let echelle = 10_f64.powi(n);
            let arrondi = (d * echelle).round() / echelle;
            // Un nombre énorme n'a déjà plus de décimales.
            Ok(Decimal(if arrondi.is_finite() { arrondi } else { *d }))
        }
        _ => Err(attendu("arrondir", "un nombre", v, e).into()),
    }
}

/// Tri par fusion : stable, et il s'arrête à la première paire de valeurs
/// qui ne se comparent pas.
fn trier(valeurs: &[Valeur], e: Etendue) -> Resultat<Vec<Valeur>> {
    let mut rangs: Vec<usize> = (0..valeurs.len()).collect();
    let mut largeur = 1;
    while largeur < rangs.len() {
        let mut suivants = Vec::with_capacity(rangs.len());
        for paire in rangs.chunks(2 * largeur) {
            let (mut gauche, mut droite) = paire.split_at(largeur.min(paire.len()));
            while let ([a, reste_a @ ..], [b, reste_b @ ..]) = (gauche, droite) {
                if comparables(&valeurs[*b], &valeurs[*a], "trier", e)? == Ordering::Less {
                    suivants.push(*b);
                    droite = reste_b;
                } else {
                    suivants.push(*a);
                    gauche = reste_a;
                }
            }
            suivants.extend_from_slice(gauche);
            suivants.extend_from_slice(droite);
        }
        rangs = suivants;
        largeur *= 2;
    }
    Ok(rangs.into_iter().map(|r| valeurs[r].clone()).collect())
}

impl Evaluateur<'_, '_> {
    pub(crate) fn interne(
        &mut self,
        f: Interne,
        arguments: &[Valeur],
        e: Etendue,
    ) -> Resultat<Valeur> {
        verifier_nombre(f.nom(), f.arite(), arguments.len(), e)?;
        let premier = arguments.first().unwrap_or(&Rien);
        match f {
            Interne::Afficher => {
                let mut ligne = String::new();
                for (i, v) in arguments.iter().enumerate() {
                    if i > 0 {
                        ligne.push(' ');
                    }
                    ligne.push_str(&en_texte(v, e)?);
                }
                ligne.push('\n');
                self.ecrire(&ligne, e)?;
                Ok(Rien)
            }
            Interne::Demander => {
                if !arguments.is_empty() {
                    let question = en_texte(premier, e)?;
                    self.ecrire(&question, e)?;
                }
                self.lire_ligne(e)
            }
            Interne::Longueur => {
                let n = match premier {
                    Texte(t) => t.chars().count(),
                    Valeur::Liste(l) => l.0.borrow().len(),
                    Valeur::Tuple(t) => t.0.len(),
                    Valeur::Dictionnaire(d) => d.0.borrow().longueur(),
                    Valeur::Intervalle(i) => i.longueur(),
                    _ => {
                        return Err(
                            attendu("longueur", "un texte ou une collection", premier, e).into(),
                        )
                    }
                };
                Ok(Entier(i64::try_from(n).map_err(|_| trop_grand(e))?))
            }
            Interne::Type => Ok(Valeur::texte(premier.nom_type())),
            Interne::Entier => en_entier(premier, e),
            Interne::Decimal => en_decimal(premier, e),
            Interne::Texte => Ok(Valeur::texte(en_texte(premier, e)?)),
            Interne::Booleen => Ok(Booleen(premier.est_vrai())),
            Interne::Liste | Interne::Tuple => {
                let mut elements = Vec::new();
                if !arguments.is_empty() {
                    for v in self.parcours(premier.clone(), f.nom(), e)? {
                        self.tour(e)?;
                        if elements.len() >= ELEMENTS_MAX {
                            return Err(trop_d_elements(e).into());
                        }
                        elements.push(v);
                    }
                }
                Ok(if f == Interne::Liste {
                    Valeur::liste(elements)
                } else {
                    Valeur::tuple(elements)
                })
            }
            Interne::Intervalle => {
                let mut bornes = [0, 0, 1];
                for (i, v) in arguments.iter().enumerate() {
                    let Entier(n) = v else {
                        return Err(attendu("intervalle", "des entiers", v, e).into());
                    };
                    bornes[i] = *n;
                }
                let [debut, fin, pas] = match (arguments.len(), bornes) {
                    (1, [fin, ..]) => [0, fin, 1],
                    (_, bornes) => bornes,
                };
                if pas == 0 {
                    return Err(
                        erreur_de_valeur("le pas d'un intervalle ne peut pas être 0", e).into(),
                    );
                }
                Ok(Valeur::Intervalle(Intervalle { debut, fin, pas }.into()))
            }
            Interne::Minimum | Interne::Maximum => {
                let voulu = if f == Interne::Minimum {
                    Ordering::Less
                } else {
                    Ordering::Greater
                };
                let mut meilleur: Option<Valeur> = None;
                let valeurs = match arguments {
                    [seul] => self.parcours(seul.clone(), f.nom(), e)?,
                    plusieurs => self.parcours(Valeur::tuple(plusieurs.to_vec()), f.nom(), e)?,
                };
                for v in valeurs {
                    self.tour(e)?;
                    let remplace = match &meilleur {
                        None => true,
                        Some(m) => comparables(&v, m, f.nom(), e)? == voulu,
                    };
                    if remplace {
                        meilleur = Some(v);
                    }
                }
                meilleur.ok_or_else(|| {
                    erreur_de_valeur(format!("{}() d'une collection vide", f.nom()), e).into()
                })
            }
            Interne::Somme => {
                let mut total = Entier(0);
                for v in self.parcours(premier.clone(), "somme", e)? {
                    self.tour(e)?;
                    if !matches!(v, Entier(_) | Decimal(_)) {
                        return Err(attendu("somme", "des nombres", &v, e).into());
                    }
                    total = crate::eval::binaire(crate::ast::OpBinaire::Plus, total, v, e)?;
                }
                Ok(total)
            }
            Interne::Arrondir => arrondir(premier, arguments.get(1), e),
            Interne::Absolu => match premier {
                Entier(n) => Ok(Entier(n.checked_abs().ok_or_else(|| trop_grand(e))?)),
                Decimal(d) => Ok(Decimal(d.abs())),
                v => Err(attendu("absolu", "un nombre", v, e).into()),
            },
            Interne::Echouer => {
                Err(Erreur::nouvelle(Genre::Programme, en_texte(premier, e)?, e).into())
            }
        }
    }

    fn ecrire(&mut self, texte: &str, e: Etendue) -> Resultat<()> {
        self.sortie.write_all(texte.as_bytes()).map_err(|cause| {
            Erreur::nouvelle(
                Genre::Sortie,
                format!("impossible d'écrire le résultat ({cause})"),
                e,
            )
            .into()
        })
    }

    fn lire_ligne(&mut self, e: Etendue) -> Resultat<Valeur> {
        // Une ligne sans fin ne doit pas remplir la mémoire.
        const LIGNE_MAX: u64 = 1024 * 1024;
        let _ = self.sortie.flush();
        let Some(entree) = self.entree.as_mut() else {
            return Err(erreur_de_valeur("demander() a besoin d'un clavier", e)
                .avec_aide("ici, donnez plutôt une valeur : nom = \"Awa\"")
                .into());
        };
        let mut octets = Vec::new();
        let lus = std::io::Read::take(&mut **entree, LIGNE_MAX)
            .read_until(b'\n', &mut octets)
            .map_err(|cause| {
                erreur_de_valeur(format!("impossible de lire la réponse ({cause})"), e)
            })?;
        if lus == 0 {
            return Err(erreur_de_valeur("demander() n'a plus rien à lire", e).into());
        }
        let ligne = String::from_utf8_lossy(&octets);
        Ok(Valeur::texte(ligne.trim_end_matches(['\n', '\r'])))
    }

    pub(crate) fn methode(
        &mut self,
        objet: &Valeur,
        m: Methode,
        arguments: &[Valeur],
        e: Etendue,
    ) -> Resultat<Valeur> {
        let resultat = match objet {
            Valeur::Liste(l) => methode_liste(l, m, arguments, e)?,
            Valeur::Tuple(t) => methode_suite(&t.0, m, arguments, e)?,
            Valeur::Dictionnaire(d) => methode_dictionnaire(d, m, arguments, e)?,
            Texte(t) if m == Methode::Joindre => {
                verifier_nombre(m.nom(), m.arite(), arguments.len(), e)?;
                let mut sortie = String::new();
                for (i, v) in self
                    .parcours(arguments[0].clone(), "joindre", e)?
                    .enumerate()
                {
                    self.tour(e)?;
                    if i > 0 {
                        sortie.push_str(t);
                    }
                    let Texte(morceau) = &v else {
                        return Err(attendu("joindre", "des textes", &v, e)
                            .avec_aide("convertissez chaque valeur avec texte(...)")
                            .into());
                    };
                    sortie.push_str(morceau);
                    if sortie.len() > TEXTE_MAX {
                        return Err(crate::eval::texte_trop_long(e).into());
                    }
                }
                Some(Valeur::texte(sortie))
            }
            Texte(t) => methode_texte(t, m, arguments, e)?,
            _ => None,
        };
        resultat.ok_or_else(|| {
            Erreur::nouvelle(
                Genre::Type,
                format!("{} n'a pas de méthode « {} »", objet.article(), m.nom()),
                e,
            )
            .into()
        })
    }
}

pub(crate) fn en_texte(v: &Valeur, e: Etendue) -> Result<String, Erreur> {
    v.en_texte().ok_or_else(|| crate::eval::texte_trop_long(e))
}

/// Position d'un élément à insérer ou à retirer. Un rang négatif part de la
/// fin.
fn rang(v: &Valeur, longueur: usize, nom: &str, e: Etendue) -> Resultat<usize> {
    let Entier(n) = v else {
        return Err(attendu(nom, "une position entière", v, e).into());
    };
    crate::eval::rang(*n, longueur).ok_or_else(|| crate::eval::hors_limites(*n, longueur, e).into())
}

/// Méthodes communes aux listes et aux tuples, qui ne modifient rien.
fn methode_suite(
    valeurs: &[Valeur],
    m: Methode,
    arguments: &[Valeur],
    e: Etendue,
) -> Resultat<Option<Valeur>> {
    if !matches!(m, Methode::Position | Methode::Compter) {
        return Ok(None);
    }
    verifier_nombre(m.nom(), m.arite(), arguments.len(), e)?;
    let mut nombre = 0;
    for (i, v) in valeurs.iter().enumerate() {
        if egal(v, &arguments[0]).map_err(|_| trop_profond(e))? {
            if m == Methode::Position {
                return Ok(Some(Entier(i as i64)));
            }
            nombre += 1;
        }
    }
    Ok(Some(if m == Methode::Position {
        Rien
    } else {
        Entier(nombre)
    }))
}

fn methode_liste(
    l: &Liste,
    m: Methode,
    arguments: &[Valeur],
    e: Etendue,
) -> Resultat<Option<Valeur>> {
    match m {
        Methode::Position | Methode::Compter => {
            return methode_suite(&l.0.borrow(), m, arguments, e)
        }
        Methode::Ajouter
        | Methode::Inserer
        | Methode::Retirer
        | Methode::Copier
        | Methode::Inverser
        | Methode::Trier => verifier_nombre(m.nom(), m.arite(), arguments.len(), e)?,
        _ => return Ok(None),
    }
    let longueur = l.0.borrow().len();
    if matches!(m, Methode::Ajouter | Methode::Inserer) && longueur >= ELEMENTS_MAX {
        return Err(trop_d_elements(e).into());
    }
    match m {
        Methode::Ajouter => l.0.borrow_mut().push(arguments[0].clone()),
        Methode::Inserer => {
            // Insérer juste après le dernier élément est permis.
            let place = match &arguments[0] {
                Entier(n) if usize::try_from(*n) == Ok(longueur) => longueur,
                autre => rang(autre, longueur, "insérer", e)?,
            };
            l.0.borrow_mut().insert(place, arguments[1].clone());
        }
        Methode::Retirer => {
            if longueur == 0 {
                return Err(Erreur::nouvelle(
                    Genre::Acces,
                    "la liste est vide : il n'y a rien à retirer",
                    e,
                )
                .into());
            }
            let place = match arguments.first() {
                Some(v) => rang(v, longueur, "retirer", e)?,
                None => longueur - 1,
            };
            return Ok(Some(l.0.borrow_mut().remove(place)));
        }
        Methode::Copier => return Ok(Some(Valeur::liste(l.0.borrow().clone()))),
        Methode::Inverser => l.0.borrow_mut().reverse(),
        _ => {
            let triee = trier(&l.0.borrow(), e)?;
            *l.0.borrow_mut() = triee;
        }
    }
    Ok(Some(Rien))
}

fn methode_dictionnaire(
    d: &Dictionnaire,
    m: Methode,
    arguments: &[Valeur],
    e: Etendue,
) -> Resultat<Option<Valeur>> {
    match m {
        Methode::Retirer => verifier_nombre(m.nom(), (1, 1), arguments.len(), e)?,
        Methode::Cles
        | Methode::Valeurs
        | Methode::Elements
        | Methode::Obtenir
        | Methode::Copier => verifier_nombre(m.nom(), m.arite(), arguments.len(), e)?,
        _ => return Ok(None),
    }
    let dico = d.0.borrow();
    Ok(Some(match m {
        Methode::Cles => Valeur::liste(dico.paires().map(|(c, _)| c.clone()).collect()),
        Methode::Valeurs => Valeur::liste(dico.paires().map(|(_, v)| v.clone()).collect()),
        Methode::Elements => Valeur::liste(
            dico.paires()
                .map(|(c, v)| Valeur::tuple(vec![c.clone(), v.clone()]))
                .collect(),
        ),
        Methode::Copier => Valeur::dictionnaire(dico.copier()),
        Methode::Obtenir => dico
            .obtenir(&cle(&arguments[0], e)?)
            .or(arguments.get(1))
            .cloned()
            .unwrap_or(Rien),
        _ => {
            drop(dico);
            let cherchee: Cle = cle(&arguments[0], e)?;
            let retiree = d.0.borrow_mut().retirer(&cherchee);
            retiree.ok_or_else(|| crate::eval::cle_absente(&arguments[0], e))?
        }
    }))
}

fn methode_texte(
    t: &str,
    m: Methode,
    arguments: &[Valeur],
    e: Etendue,
) -> Resultat<Option<Valeur>> {
    let compatible = matches!(
        m,
        Methode::Majuscules
            | Methode::Minuscules
            | Methode::Nettoyer
            | Methode::Separer
            | Methode::Remplacer
            | Methode::Position
            | Methode::Compter
            | Methode::CommencePar
            | Methode::FinitPar
    );
    if !compatible {
        return Ok(None);
    }
    verifier_nombre(m.nom(), m.arite(), arguments.len(), e)?;
    let mut textes = [""; 2];
    for (place, v) in textes.iter_mut().zip(arguments) {
        let Texte(argument) = v else {
            return Err(attendu(m.nom(), "un texte", v, e).into());
        };
        *place = argument;
    }
    let [a, b] = textes;
    if a.is_empty()
        && !arguments.is_empty()
        && matches!(m, Methode::Separer | Methode::Remplacer | Methode::Compter)
    {
        return Err(erreur_de_valeur(
            format!("{}() ne peut pas chercher un texte vide", m.nom()),
            e,
        )
        .into());
    }
    Ok(Some(match m {
        Methode::Majuscules => texte_produit(t.to_uppercase(), e)?,
        Methode::Minuscules => texte_produit(t.to_lowercase(), e)?,
        Methode::Nettoyer => Valeur::texte(t.trim()),
        Methode::Separer => {
            let morceaux: Vec<Valeur> = if arguments.is_empty() {
                t.split_whitespace().map(Valeur::texte).collect()
            } else {
                t.split(a).map(Valeur::texte).collect()
            };
            if morceaux.len() > ELEMENTS_MAX {
                return Err(trop_d_elements(e).into());
            }
            Valeur::liste(morceaux)
        }
        Methode::Remplacer => {
            // La taille est vérifiée avant de construire le résultat.
            let taille = t
                .matches(a)
                .count()
                .checked_mul(b.len())
                .filter(|ajout| *ajout <= TEXTE_MAX);
            if taille.is_none() {
                return Err(crate::eval::texte_trop_long(e).into());
            }
            texte_produit(t.replace(a, b), e)?
        }
        // Le rang compte des caractères, pas des octets.
        Methode::Position => t
            .find(a)
            .map_or(Rien, |i| Entier(t[..i].chars().count() as i64)),
        Methode::Compter => Entier(t.matches(a).count() as i64),
        Methode::CommencePar => Booleen(t.starts_with(a)),
        _ => Booleen(t.ends_with(a)),
    }))
}

/// Ordre de deux valeurs, sans message : utilisé par les comparaisons.
pub(crate) fn ordre_ou_erreur(
    a: &Valeur,
    b: &Valeur,
    e: Etendue,
) -> Result<Option<Ordering>, Erreur> {
    ordre(a, b).map_err(|_| trop_profond(e))
}
