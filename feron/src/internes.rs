//! Fonctions et méthodes fournies par Feron, et corrections proposées quand
//! un nom n'existe pas.

use crate::erreurs::{Erreur, Etendue, Genre};
use crate::eval::{situe, Donnees, Evaluateur, Resultat};
use crate::exact::{Arrondi, Exact, Faute};
use crate::grand::Grand;
use crate::modele::membres_d_enumeration;
use crate::monde::Nommee;
use crate::operations::faute_exacte;
use crate::operations::{
    approcher, cle, cle_absente, hors_limites, texte_trop_long, trop_d_elements, trop_grand,
};
use crate::valeurs::{Cle, Dico, Dictionnaire, Intervalle, Liste, Valeur};
use crate::valeurs::{ELEMENTS_MAX, TEXTE_MAX};
use std::cmp::Ordering;
use Valeur::{Booleen, Decimal, Entier, Rien, Texte};

/// Déclare une énumération dont chaque cas porte un nom écrit en Feron.
macro_rules! noms {
    ($(#[$doc:meta])* $type:ident { $($cas:ident = $nom:literal,)* }) => {
        $(#[$doc])*
        #[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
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
        Exact = "exact",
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
        Dictionnaire = "dictionnaire",
        Trier = "trier",
        Enumerer = "énumérer",
        Associer = "associer",
        EstUn = "est_un",
        MemeObjet = "même_objet",
        CopierValeur = "copier",
        Propriete = "propriété",
        Statique = "statique",
        DeClasse = "de_classe",
        Attendre = "attendre",
        Ouvrir = "ouvrir",
        Quitter = "quitter",
        // Fonctions des modules fournis, voir fournis.rs. Le point les tient à
        // l'écart des noms qu'un programme peut écrire sans rien importer.
        LireFichier = "fichiers.lire",
        Lignes = "fichiers.lignes",
        EcrireFichier = "fichiers.écrire",
        AjouterFichier = "fichiers.ajouter",
        RemplacerFichier = "fichiers.remplacer",
        Existe = "fichiers.existe",
        EstDossier = "fichiers.est_dossier",
        Taille = "fichiers.taille",
        Lister = "fichiers.lister",
        CreerDossier = "fichiers.créer_dossier",
        Effacer = "fichiers.effacer",
        CopierFichier = "fichiers.copier",
        Renommer = "fichiers.renommer",
        LireJson = "données.lire_json",
        EcrireJson = "données.écrire_json",
        LireCsv = "données.lire_csv",
        EcrireCsv = "données.écrire_csv",
        Horloge = "dates.horloge",
        Secondes = "dates.secondes",
        EcartFuseau = "dates.écart_du_fuseau",
        Nombre = "hasard.nombre",
        Fraction = "hasard.fraction",
        Graine = "hasard.graine",
        Racine = "maths.racine",
        Sinus = "maths.sinus",
        Cosinus = "maths.cosinus",
        Tangente = "maths.tangente",
        Exponentielle = "maths.exponentielle",
        Logarithme = "maths.logarithme",
        Plancher = "maths.plancher",
        Plafond = "maths.plafond",
        Pgcd = "maths.pgcd",
        Arguments = "programme.arguments",
        Variable = "programme.variable",
        Signaler = "programme.signaler",
        Liberer = "programme.libérer",
        Systeme = "programme.système",
        EstRaccourci = "fichiers.est_raccourci",
        Modifie = "fichiers.modifié",
        DossierCourant = "fichiers.dossier_courant",
        Normaliser = "textes.normaliser",
        Decomposer = "textes.décomposer",
        SansAccents = "textes.sans_accents",
        Reperer = "motifs.repérer",
        Moteur = "écran.moteur",
        EnTransaction = "transactions.en_cours",
        Participer = "transactions.participer",
        ApresValidation = "transactions.après_validation",
        Compenser = "transactions.compenser",
        LireLot = "fichiers.lire_lot",
        LireOctets = "fichiers.lire_octets",
        EcrireOctets = "fichiers.écrire_octets",
        AjouterOctets = "fichiers.ajouter_octets",
        DiviserExact = "métier.diviser",
        Mesurer = "métier.mesurer",
        VerifierZone = "cobol.largeur_de_zone",
        LireEnregistrements = "cobol.lire_enregistrements",
        EcrireZone = "cobol.écrire_zone",
        AppliquerATous = "parallèle.appliquer",
        Coeurs = "parallèle.nombre_de_cœurs",
        Echanger = "réseau.échanger",
        Coder = "réseau.coder",
        OuvrirPort = "réseau.ouvrir_port",
        Recevoir = "réseau.recevoir",
        Repondre = "réseau.répondre",
        FermerPort = "réseau.fermer_port",
        EchapperHtml = "atlas.échapper",
        Sceller = "atlas.sceller",
        SceauJuste = "atlas.sceau_juste",
        Jeton = "atlas.jeton",
        Parcourir = "atlas.parcourir",
        ChargerPage = "atlas.charger_page",
        MembreDe = "atlas.membre",
        EtatDe = "atlas.état_de",
        OrigineDe = "atlas.origine_de",
        Refaire = "atlas.refaire",
        LireCommun = "atlas.lire_commun",
        EcrireCommun = "atlas.écrire_commun",
        DecoderAdresse = "atlas.décoder",
        EnAtelier = "atlas.en_atelier",
        VersionPublique = "atlas.version_publique",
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
            Self::Afficher | Self::Associer => (0, usize::MAX),
            Self::Minimum | Self::Maximum | Self::Moteur => (1, usize::MAX),
            Self::Demander
            | Self::Liste
            | Self::Tuple
            | Self::Dictionnaire
            | Self::Echouer
            | Self::Quitter => (0, 1),
            Self::Enumerer | Self::Ouvrir => (1, 2),
            Self::EstUn
            | Self::MemeObjet
            | Self::EcrireFichier
            | Self::AjouterFichier
            | Self::RemplacerFichier
            | Self::EcrireOctets
            | Self::EcartFuseau
            | Self::EcrireZone
            | Self::AjouterOctets
            | Self::CopierFichier
            | Self::Renommer
            | Self::Nombre
            | Self::AppliquerATous
            | Self::SceauJuste
            | Self::MembreDe
            | Self::Refaire
            | Self::DecoderAdresse
            | Self::Pgcd => (2, 2),
            Self::Horloge
            | Self::Secondes
            | Self::Fraction
            | Self::Arguments
            | Self::Liberer
            | Self::EnTransaction
            | Self::Systeme
            | Self::Coeurs
            | Self::Jeton
            | Self::EnAtelier
            | Self::DossierCourant => (0, 0),
            Self::Variable => (1, 2),
            Self::Reperer => (5, 5),
            Self::Logarithme => (1, 2),
            Self::Intervalle | Self::LireOctets => (1, 3),
            Self::Arrondir => (1, 3),
            Self::DiviserExact => (3, 4),
            Self::LireLot | Self::LireEnregistrements => (3, 3),
            Self::Recevoir | Self::EcrireCommun => (3, 3),
            Self::Repondre => (4, 4),
            Self::OuvrirPort => (2, 2),
            Self::Echanger => (8, 8),
            _ => (1, 1),
        }
    }

    /// Erreur si `recu` valeurs ne peuvent pas convenir, avec ou sans Python.
    pub(crate) fn verifier_nombre(self, recu: usize, e: Etendue) -> Result<(), Erreur> {
        let (min, max) = self.arite();
        // Pour un objet Python, Python accepte parfois plus de valeurs.
        if self.pour_python() && recu > max {
            return Ok(());
        }
        verifier_nombre(self.nom(), (min, max), recu, e)
    }

    /// Vrai si le nom désigne aussi un type, à écrire dans une annotation.
    pub fn est_type(self) -> bool {
        matches!(
            self,
            Self::Entier
                | Self::Decimal
                | Self::Exact
                | Self::Texte
                | Self::Booleen
                | Self::Liste
                | Self::Tuple
                | Self::Dictionnaire
        )
    }

    /// Noms des valeurs facultatives.
    fn options(self) -> &'static [&'static str] {
        match self {
            Self::Afficher => &["séparateur", "fin"],
            Self::Trier => &["clé", "inverse"],
            Self::Minimum | Self::Maximum => &["clé"],
            Self::EcrireJson => &["retrait"],
            Self::AppliquerATous => &["cœurs"],
            Self::LireCsv | Self::EcrireCsv => &["séparateur"],
            _ => &[],
        }
    }

    /// Fonctions que Python calcule pour ses propres objets.
    fn pour_python(self) -> bool {
        matches!(
            self,
            Self::Longueur
                | Self::Entier
                | Self::Decimal
                | Self::Minimum
                | Self::Maximum
                | Self::Somme
                | Self::Arrondir
                | Self::Absolu
        )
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

    /// Vrai si la méthode change la liste ou le dictionnaire.
    pub(crate) fn modifie(self) -> bool {
        matches!(
            self,
            Self::Ajouter | Self::Inserer | Self::Retirer | Self::Inverser | Self::Trier
        )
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

/// Fonctions que Python connaît sans import et que Feron ne traduit pas.
pub const FONCTIONS_PYTHON: [&str; 22] = [
    "all",
    "any",
    "bytearray",
    "bytes",
    "callable",
    "chr",
    "complex",
    "delattr",
    "dir",
    "filter",
    "frozenset",
    "getattr",
    "hasattr",
    "hash",
    "iter",
    "map",
    "next",
    "object",
    "ord",
    "reversed",
    "set",
    "setattr",
];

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
        "dict" => "dictionnaire(...)",
        "class" => "classe Nom:",
        "import" => "importer module",
        "from" => "depuis module importer nom",
        "with" => "avec ... comme nom:",
        "as" => "comme",
        "lambda" => "fonction(x): x + 1",
        "async" => "asynchrone fonction nom():",
        "await" => "attendre ...",
        "finally" => "finalement:",
        "del" => "supprimer nom",
        "self" => "soi",
        "super" => "parent()",
        "sorted" => "trier(...)",
        "enumerate" => "énumérer(...)",
        "zip" => "associer(...)",
        "isinstance" => "est_un(valeur, type)",
        "open" => "ouvrir(...)",
        "exit" | "quit" => "quitter()",
        "property" => "propriété",
        "staticmethod" => "statique",
        "classmethod" => "de_classe",
        "Exception" => "Erreur",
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

/// La somme d'une liste qui n'a que des entiers, et leur nombre, tant que tout
/// tient sur 64 bits.
fn somme_d_entiers(v: &Valeur) -> Option<(i64, usize)> {
    let Valeur::Liste(l) = v else {
        return None;
    };
    if l.1.get().is_some() {
        return None;
    }
    let elements = l.0.borrow();
    let somme = elements.iter().try_fold(0_i64, |somme, v| match v {
        Entier(n) => somme.checked_add(*n),
        _ => None,
    })?;
    Some((somme, elements.len()))
}

#[inline]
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
    let attendu = match attendu {
        "0" => "n'attend aucune".to_string(),
        n => format!("attend {n}"),
    };
    let recu = if recu == 0 {
        "aucune".to_string()
    } else {
        recu.to_string()
    };
    Erreur::nouvelle(
        Genre::Type,
        format!("{nom}() {attendu} valeur{s}, {recu} reçue{r}"),
        e,
    )
}

pub(crate) fn attendu(nom: &str, quoi: &str, recu: &Valeur, e: Etendue) -> Erreur {
    if matches!(recu, Valeur::Grand(_)) && quoi.contains("entier") {
        // « attend un entier, pas un entier » n'aiderait personne.
        let message = format!("{nom}() n'accepte pas un entier de plus de 64 bits");
        return erreur_de_valeur(message, e).avec_aide(format!(
            "ici, un entier va de {} à {}",
            i64::MIN,
            i64::MAX
        ));
    }
    Erreur::nouvelle(
        Genre::Type,
        format!("{nom}() attend {quoi}, pas {}", recu.article()),
        e,
    )
}

pub(crate) fn erreur_de_valeur(message: impl Into<String>, e: Etendue) -> Erreur {
    Erreur::nouvelle(Genre::Valeur, message, e)
}

pub(crate) fn texte_produit(t: String, e: Etendue) -> Resultat<Valeur> {
    if t.len() > TEXTE_MAX {
        return Err(texte_trop_long(e).into());
    }
    Ok(Valeur::texte(t))
}

/// Raccourcit un texte cité dans un message d'erreur.
pub(crate) fn extrait(t: &str) -> String {
    let debut: String = t.chars().take(30).collect();
    if debut.len() < t.len() {
        format!("{debut}...")
    } else {
        debut
    }
}

pub(crate) fn en_entier(v: &Valeur, e: Etendue) -> Resultat<Valeur> {
    Ok(match v {
        Entier(_) | Valeur::Grand(_) => v.clone(),
        Booleen(b) => Entier(i64::from(*b)),
        Decimal(d) => tronquer(*d, e)?,
        Valeur::Exact(x) => Grand::from(x.tronque()).en_valeur(),
        Texte(t) => lire_entier(t.trim(), e)?.ok_or_else(|| {
            let erreur =
                erreur_de_valeur(format!("« {} » n'est pas un nombre entier", extrait(t)), e);
            if t.trim().replace(',', ".").parse::<f64>().is_ok() {
                erreur.avec_aide("convertissez d'abord en décimal : entier(décimal(t))")
            } else {
                erreur
            }
        })?,
        _ => return Err(attendu("entier", "un nombre ou un texte", v, e).into()),
    })
}

/// L'entier que ce texte écrit, ou `None` si ce n'en est pas un.
fn lire_entier(t: &str, e: Etendue) -> Result<Option<Valeur>, Erreur> {
    if let Ok(n) = t.parse() {
        return Ok(Some(Entier(n)));
    }
    let lu = Grand::lire(t).transpose().map_err(|_| trop_grand(e))?;
    Ok(lu.map(Grand::en_valeur))
}

fn est_nombre(v: &Valeur) -> bool {
    matches!(
        v,
        Entier(_) | Valeur::Grand(_) | Decimal(_) | Valeur::Exact(_)
    )
}

/// La partie entière d'un décimal. Seule une bibliothèque Python en donne
/// d'infinis.
pub(crate) fn tronquer(d: f64, e: Etendue) -> Result<Valeur, Erreur> {
    if d.abs() < 9_223_372_036_854_775_808.0 {
        return Ok(Entier(d as i64));
    }
    let entier = Grand::depuis_decimal(d).map(Grand::en_valeur);
    entier.ok_or_else(|| erreur_de_valeur("ce décimal n'a pas de partie entière", e))
}

pub(crate) fn en_decimal(v: &Valeur, e: Etendue) -> Resultat<Valeur> {
    Ok(Decimal(match v {
        Entier(n) => *n as f64,
        Valeur::Grand(n) => approcher(n, e)?,
        Decimal(d) => *d,
        Valeur::Exact(x) => x.approche(),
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

/// `exact("12.50")` : le texte est lu tel quel, sans arrondi.
fn en_exact(v: &Valeur, e: Etendue) -> Resultat<Valeur> {
    let aide = "la partie décimale s'écrit après un point, sans espace : exact(\"1250.50\")";
    match v {
        Valeur::Exact(_) => Ok(v.clone()),
        Entier(n) => Ok(Valeur::exact(Exact::from(*n))),
        Valeur::Grand(n) => match n.exact() {
            Some(x) => Ok(Valeur::exact(x)),
            None => Err(faute_exacte(Faute::TropGrand, e).into()),
        },
        Texte(t) => match Exact::lire(t.trim()) {
            Some(lu) => Ok(Valeur::exact(lu.map_err(|f| faute_exacte(f, e))?)),
            None => {
                let message = format!("« {} » n'est pas un nombre exact", extrait(t));
                Err(erreur_de_valeur(message, e).avec_aide(aide).into())
            }
        },
        Decimal(d) => {
            let message = format!("{d:?} est déjà approché : il ne peut pas devenir exact");
            let aide = format!("écrivez le nombre entre guillemets : exact(\"{d:?}\")");
            Err(erreur_de_valeur(message, e).avec_aide(aide).into())
        }
        _ => Err(attendu("exact", "un entier ou un texte", v, e).into()),
    }
}

/// Sens d'un arrondi donné par son nom ; « commercial » s'il n'est pas dit.
pub(crate) fn mode_d_arrondi(v: Option<&Valeur>, e: Etendue) -> Resultat<Arrondi> {
    let Some(v) = v else {
        return Ok(Arrondi::Commercial);
    };
    let lu = match v {
        Texte(t) => Arrondi::lire(t),
        _ => None,
    };
    lu.ok_or_else(|| {
        let noms: Vec<&str> = Arrondi::NOMS.iter().map(|(nom, _)| *nom).collect();
        erreur_de_valeur(format!("arrondi inconnu : {}", v.representation()), e)
            .avec_aide(format!("choisissez parmi {}", noms.join(", ")))
            .into()
    })
}

/// Nombre de décimales d'un résultat exact.
pub(crate) fn decimales(f: &str, v: &Valeur, e: Etendue) -> Resultat<u8> {
    match v {
        Entier(n @ 0..=28) => Ok(*n as u8),
        Entier(_) | Valeur::Grand(_) => {
            Err(erreur_de_valeur(format!("{f}() garde de 0 à 28 décimales"), e).into())
        }
        _ => Err(attendu(f, "un nombre de décimales", v, e).into()),
    }
}

fn arrondir(
    v: &Valeur,
    chiffres: Option<&Valeur>,
    mode: Option<&Valeur>,
    e: Etendue,
) -> Resultat<Valeur> {
    if let Valeur::Exact(x) = v {
        let n = chiffres.map_or(Ok(0), |c| decimales("arrondir", c, e))?;
        let arrondi = x.arrondi(n, mode_d_arrondi(mode, e)?);
        return Ok(Valeur::exact(arrondi.map_err(|f| faute_exacte(f, e))?));
    }
    if mode.is_some() {
        return Err(attendu("arrondir", "un nombre exact pour choisir l'arrondi", v, e).into());
    }
    let chiffres = match chiffres {
        None => None,
        Some(Entier(n @ 0..=15)) => Some(*n as i32),
        Some(Entier(_) | Valeur::Grand(_)) => {
            return Err(erreur_de_valeur("arrondir() garde de 0 à 15 décimales", e).into())
        }
        Some(autre) => return Err(attendu("arrondir", "un nombre de décimales", autre, e).into()),
    };
    match (v, chiffres) {
        (Entier(_) | Valeur::Grand(_), _) => Ok(v.clone()),
        (Decimal(d), None) => Ok(tronquer(d.round(), e)?),
        (Decimal(d), Some(n)) => {
            let echelle = 10_f64.powi(n);
            let arrondi = (d * echelle).round() / echelle;
            // Un nombre énorme n'a déjà plus de décimales.
            Ok(Decimal(if arrondi.is_finite() { arrondi } else { *d }))
        }
        _ => Err(attendu("arrondir", "un nombre", v, e).into()),
    }
}

/// Retire une valeur facultative de la liste.
pub(crate) fn option(nommes: &mut Vec<Nommee>, nom: &str) -> Option<Valeur> {
    let rang = nommes.iter().position(|(n, _)| &**n == nom)?;
    Some(nommes.remove(rang).1)
}

/// Les valeurs dans cet ordre ; chaque rang ne sert qu'une fois.
fn extraire(valeurs: &mut [Valeur], rangs: Vec<usize>) -> Vec<Valeur> {
    let prendre = |r: usize| std::mem::replace(&mut valeurs[r], Rien);
    rangs.into_iter().map(prendre).collect()
}

/// L'ordre des clés, si elles sont toutes des entiers, toutes des textes ou
/// toutes des décimaux : comparer deux d'entre elles ne peut ni échouer ni
/// exécuter du code. Des clés égales gardent leur ordre de départ.
fn trier_simples(cles: &[Valeur], inverse: bool) -> Option<Vec<usize>> {
    fn ranger<'a, K>(
        cles: &'a [Valeur],
        inverse: bool,
        lire: impl Fn(&'a Valeur) -> Option<K>,
        ordre: impl Fn(&K, &K) -> Ordering,
    ) -> Option<Vec<usize>> {
        let mut paires = Vec::with_capacity(cles.len());
        for (rang, cle) in cles.iter().enumerate() {
            paires.push((lire(cle)?, rang));
        }
        if inverse {
            paires.sort_by(|a, b| ordre(&b.0, &a.0));
        } else {
            paires.sort_by(|a, b| ordre(&a.0, &b.0));
        }
        Some(paires.into_iter().map(|(_, rang)| rang).collect())
    }
    match cles.first()? {
        Entier(_) => {
            let lire = |v: &Valeur| match v {
                Entier(n) => Some(*n),
                _ => None,
            };
            ranger(cles, inverse, lire, i64::cmp)
        }
        Texte(_) => ranger(
            cles,
            inverse,
            |v| match v {
                Texte(t) => Some(t.as_str()),
                _ => None,
            },
            |a, b| a.cmp(b),
        ),
        Decimal(_) => {
            let lire = |v: &Valeur| match v {
                Decimal(d) if !d.is_nan() => Some(*d),
                _ => None,
            };
            let ordre = |a: &f64, b: &f64| a.partial_cmp(b).unwrap_or(Ordering::Equal);
            ranger(cles, inverse, lire, ordre)
        }
        _ => None,
    }
}

impl Evaluateur {
    /// Tri par fusion : stable, et il s'arrête à la première paire de valeurs
    /// qui ne se comparent pas.
    fn trier(
        &mut self,
        mut valeurs: Vec<Valeur>,
        cle: Option<Valeur>,
        inverse: bool,
        e: Etendue,
    ) -> Resultat<Vec<Valeur>> {
        let cles = match cle {
            Some(f) if !f.est_rien() => {
                let mut cles = Vec::with_capacity(valeurs.len());
                for v in &valeurs {
                    cles.push(self.appeler(&f, Donnees::simples(vec![v.clone()]), e)?);
                }
                Some(cles)
            }
            _ => None,
        };
        let cles = cles.as_deref().unwrap_or(&valeurs);
        if let Some(rangs) = trier_simples(cles, inverse) {
            return Ok(extraire(&mut valeurs, rangs));
        }
        let mut rangs: Vec<usize> = (0..valeurs.len()).collect();
        let mut largeur = 1;
        while largeur < rangs.len() {
            let mut suivants = Vec::with_capacity(rangs.len());
            for paire in rangs.chunks(2 * largeur) {
                let (mut gauche, mut droite) = paire.split_at(largeur.min(paire.len()));
                while let ([a, reste_a @ ..], [b, reste_b @ ..]) = (gauche, droite) {
                    let (premiere, seconde) = if inverse { (a, b) } else { (b, a) };
                    let ordre = self.comparables(&cles[*premiere], &cles[*seconde], "trier", e)?;
                    if ordre == Ordering::Less {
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
        Ok(extraire(&mut valeurs, rangs))
    }

    /// Tous les éléments d'une collection.
    pub(crate) fn elements(&mut self, v: &Valeur, qui: &str, e: Etendue) -> Resultat<Vec<Valeur>> {
        // Une collection ordinaire se copie d'un coup ; les tours se comptent
        // comme un à un.
        let copie = match v {
            Valeur::Liste(l) if l.1.get().is_none() => Some(l.0.borrow().clone()),
            Valeur::Tuple(t) if !v.est_ailleurs() => Some(t.0.clone()),
            _ => None,
        };
        if let Some(elements) = copie.filter(|c| c.len() <= ELEMENTS_MAX) {
            self.tours(elements.len(), e)?;
            return Ok(elements);
        }
        let mut elements = Vec::new();
        let mut parcours = self.parcours(v.clone(), qui, e)?;
        while let Some(v) = parcours.suivant(e)? {
            self.tour(e)?;
            if elements.len() >= ELEMENTS_MAX {
                return Err(trop_d_elements(e).into());
            }
            elements.push(v);
        }
        Ok(elements)
    }

    pub(crate) fn interne(&mut self, f: Interne, d: Donnees, e: Etendue) -> Resultat<Valeur> {
        let Donnees {
            positions,
            mut nommes,
        } = d;
        let arguments = &positions[..];
        self.oublier_arguments();
        if f == Interne::Attendre && self.monde.niveau.get() > 0 {
            // Une autre tâche pourrait modifier les mêmes données pendant
            // l'attente : les remettre effacerait aussi son travail.
            return Err(Erreur::nouvelle(
                Genre::Type,
                "« attendre » ne s'emploie pas dans un bloc « tout ou rien »",
                e,
            )
            .avec_aide("attendez le résultat avant le bloc, puis modifiez vos données dedans")
            .into());
        }
        let etrangeres: Vec<&Valeur> = arguments.iter().filter(|v| v.est_ailleurs()).collect();
        let tenant = match etrangeres.is_empty() {
            true => None,
            false => self.pont_de(&etrangeres),
        };
        let langage = tenant.as_ref().is_some_and(|pont| !pont.est_python());
        if let Some(pont) = tenant.filter(|pont| langage && pont.accepte(f)) {
            return situe(pont.interne(f, arguments, &nommes), e);
        }
        if let Some(pont) = self.pont() {
            // `ouvrir` et `dictionnaire` acceptent ce que Python accepte.
            let python = match f {
                Interne::Ouvrir | Interne::Attendre => true,
                Interne::Dictionnaire => true,
                _ => f.pour_python() && !langage && !etrangeres.is_empty(),
            };
            if python {
                return situe(pont.interne(f, arguments, &nommes), e);
            }
        }
        let inconnue = nommes.iter().find(|(n, _)| !f.options().contains(&&**n));
        if let (Some((nom, _)), true) = (inconnue, f != Interne::Dictionnaire) {
            let erreur = Erreur::nouvelle(
                Genre::Type,
                format!("{}() n'a pas de paramètre « {nom} »", f.nom()),
                e,
            );
            return Err(match f.options() {
                [] => erreur,
                options => erreur.avec_aide(format!("elle accepte : {}", options.join(", "))),
            }
            .into());
        }
        verifier_nombre(f.nom(), f.arite(), arguments.len(), e)?;
        let premier = arguments.first().unwrap_or(&Rien);
        match f {
            Interne::Afficher => {
                let mut texte = |nom, defaut: &str| match option(&mut nommes, nom) {
                    Some(v) if !v.est_rien() => self.en_texte(&v, e),
                    _ => Ok(defaut.to_string()),
                };
                let (separateur, fin) = (texte("séparateur", " ")?, texte("fin", "\n")?);
                let mut ligne = String::new();
                for (i, v) in arguments.iter().enumerate() {
                    if i > 0 {
                        ligne.push_str(&separateur);
                    }
                    self.ajouter_texte(&mut ligne, v, e)?;
                }
                ligne.push_str(&fin);
                self.ecrire(&ligne, e)?;
                Ok(Rien)
            }
            Interne::Demander => {
                let question = match arguments {
                    [] => String::new(),
                    _ => self.en_texte(premier, e)?,
                };
                if let Some(pont) = self.pont() {
                    return situe(pont.demander(&question), e).map(Valeur::texte);
                }
                self.ecrire(&question, e)?;
                self.lire_ligne(e)
            }
            Interne::Longueur => {
                let n = match premier {
                    Texte(t) => t.chars().count(),
                    Valeur::Liste(l) => l.0.borrow().len(),
                    Valeur::Tuple(t) => t.0.len(),
                    Valeur::Dictionnaire(d) => d.0.borrow().longueur(),
                    Valeur::Intervalle(i) => i.longueur(),
                    Valeur::Classe(_) if membres_d_enumeration(premier).is_some() => {
                        membres_d_enumeration(premier).map_or(0, |l| l.0.borrow().len())
                    }
                    objet @ Valeur::Objet(o) if o.classe.membre("__len__").is_some() => {
                        return self.methode_de(objet, "__len__", Donnees::default(), e)
                    }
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
            Interne::Exact => en_exact(premier, e),
            Interne::Texte => Ok(Valeur::texte(self.en_texte(premier, e)?)),
            Interne::Booleen => Ok(Booleen(self.vrai(premier, e)?)),
            Interne::Liste | Interne::Tuple => {
                let elements = match arguments {
                    [] => Vec::new(),
                    _ => self.elements(premier, f.nom(), e)?,
                };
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
                let valeurs = match arguments {
                    [seul] => self.elements(seul, f.nom(), e)?,
                    plusieurs => plusieurs.to_vec(),
                };
                let cle = option(&mut nommes, "clé").filter(|c| !c.est_rien());
                let mut meilleur: Option<(Valeur, Valeur)> = None;
                for v in valeurs {
                    let c = match &cle {
                        Some(f) => self.appeler(f, Donnees::simples(vec![v.clone()]), e)?,
                        None => v.clone(),
                    };
                    let remplace = match &meilleur {
                        None => true,
                        Some((_, m)) => self.comparables(&c, m, f.nom(), e)? == voulu,
                    };
                    if remplace {
                        meilleur = Some((v, c));
                    }
                }
                meilleur.map(|(v, _)| v).ok_or_else(|| {
                    erreur_de_valeur(format!("{}() d'une collection vide", f.nom()), e).into()
                })
            }
            Interne::Somme => {
                if let Some((somme, nombre)) = somme_d_entiers(premier) {
                    self.tours(nombre, e)?;
                    return Ok(Entier(somme));
                }
                let mut total = Entier(0);
                let mut parcours = self.parcours(premier.clone(), "somme", e)?;
                while let Some(v) = parcours.suivant(e)? {
                    self.tour(e)?;
                    let objet = matches!(v, Valeur::Objet(_)) || v.est_ailleurs();
                    if !objet && !est_nombre(&v) {
                        return Err(attendu("somme", "des nombres", &v, e).into());
                    }
                    total = self.binaire(crate::ast::OpBinaire::Plus, total, v, e)?;
                }
                Ok(total)
            }
            Interne::Arrondir => arrondir(premier, arguments.get(1), arguments.get(2), e),
            Interne::Absolu => match premier {
                Entier(n) => Ok(match n.checked_abs() {
                    Some(n) => Entier(n),
                    None => Grand::from(*n).absolu().en_valeur(),
                }),
                Valeur::Grand(n) => Ok(n.absolu().en_valeur()),
                Decimal(d) => Ok(Decimal(d.abs())),
                Valeur::Exact(x) => Ok(Valeur::exact(x.absolu())),
                v => Err(attendu("absolu", "un nombre", v, e).into()),
            },
            Interne::Echouer => Err(self.echouer(arguments.first(), e)),
            Interne::Dictionnaire => {
                let mut dico = match arguments {
                    [] => Dico::default(),
                    [Valeur::Dictionnaire(d)] => d.0.borrow().copier(),
                    _ => {
                        let mut dico = Dico::default();
                        for paire in self.elements(premier, f.nom(), e)? {
                            let paire = self.elements(&paire, f.nom(), e)?;
                            let [c, v] = &paire[..] else {
                                return Err(erreur_de_valeur(
                                    "dictionnaire() attend des paires (clé, valeur)",
                                    e,
                                )
                                .into());
                            };
                            dico.inserer(cle(c, e)?, c.clone(), v.clone());
                        }
                        dico
                    }
                };
                for (nom, valeur) in nommes {
                    let originale = Valeur::texte(&*nom);
                    dico.inserer(cle(&originale, e)?, originale, valeur);
                }
                Ok(Valeur::dictionnaire(dico))
            }
            Interne::Trier => {
                let valeurs = self.elements(premier, "trier", e)?;
                self.trier_avec(valeurs, nommes, e).map(Valeur::liste)
            }
            Interne::Enumerer => {
                let depart = match arguments.get(1) {
                    None => 0,
                    Some(Entier(n)) => *n,
                    Some(autre) => return Err(attendu("énumérer", "un entier", autre, e).into()),
                };
                let valeurs = self.elements(premier, "énumérer", e)?;
                let mut paires = Vec::with_capacity(valeurs.len());
                for (i, v) in (0_i64..).zip(valeurs) {
                    let rang = match depart.checked_add(i) {
                        Some(rang) => Entier(rang),
                        None => Grand::from(i128::from(depart) + i128::from(i)).en_valeur(),
                    };
                    paires.push(Valeur::tuple(vec![rang, v]));
                }
                Ok(Valeur::liste(paires))
            }
            Interne::Associer => {
                let mut colonnes = Vec::with_capacity(arguments.len());
                for collection in arguments {
                    colonnes.push(self.elements(collection, "associer", e)?.into_iter());
                }
                let mut lignes = Vec::new();
                while !colonnes.is_empty() {
                    let ligne: Option<Vec<Valeur>> =
                        colonnes.iter_mut().map(|c| c.next()).collect();
                    match ligne {
                        Some(ligne) => lignes.push(Valeur::tuple(ligne)),
                        None => break,
                    }
                }
                Ok(Valeur::liste(lignes))
            }
            Interne::MemeObjet => Ok(Booleen(premier.est_le_meme(&arguments[1]))),
            Interne::CopierValeur => self.copier(premier, e),
            Interne::EstUn => self.est_un(premier, &arguments[1], e).map(Booleen),
            Interne::Propriete | Interne::Statique | Interne::DeClasse => {
                Ok(Valeur::Descripteur((f, premier.clone()).into()))
            }
            Interne::Attendre | Interne::Ouvrir => {
                self.pont_requis(&format!("{}()", f.nom()), e).map(|_| Rien)
            }
            Interne::Quitter => {
                if let Texte(message) = premier {
                    let message = format!("{message}\n");
                    self.ecrire(&message, e)?;
                }
                Err(self.quitter(premier, e))
            }
            _ => self.native(f, arguments, nommes, e),
        }
    }

    /// Trie selon les options `clé` et `inverse`.
    fn trier_avec(
        &mut self,
        valeurs: Vec<Valeur>,
        mut nommes: Vec<Nommee>,
        e: Etendue,
    ) -> Resultat<Vec<Valeur>> {
        let cle = option(&mut nommes, "clé");
        let inverse = match option(&mut nommes, "inverse") {
            Some(v) => self.vrai(&v, e)?,
            None => false,
        };
        if let Some((nom, _)) = nommes.first() {
            return Err(Erreur::nouvelle(
                Genre::Type,
                format!("trier() n'a pas de paramètre « {nom} »"),
                e,
            )
            .avec_aide("elle accepte : clé, inverse")
            .into());
        }
        self.trier(valeurs, cle, inverse, e)
    }

    pub(crate) fn ecrire(&mut self, texte: &str, e: Etendue) -> Resultat<()> {
        if let Some(pont) = self.pont() {
            return situe(pont.ecrire(texte), e);
        }
        let resultat = self.monde.sortie.borrow_mut().write_all(texte.as_bytes());
        resultat.map_err(|cause| {
            Erreur::nouvelle(
                Genre::Sortie,
                format!("impossible d'écrire le résultat ({cause})"),
                e,
            )
            .into()
        })
    }

    fn lire_ligne(&mut self, e: Etendue) -> Resultat<Valeur> {
        let _ = self.monde.sortie.borrow_mut().flush();
        let mut entree = self.monde.entree.borrow_mut();
        let Some(entree) = entree.as_mut() else {
            return Err(erreur_de_valeur("demander() a besoin d'un clavier", e)
                .avec_aide("ici, donnez plutôt une valeur : nom = \"Awa\"")
                .into());
        };
        let octets = entree().map_err(|cause| {
            erreur_de_valeur(format!("impossible de lire la réponse ({cause})"), e)
        })?;
        if octets.is_empty() {
            return Err(erreur_de_valeur("demander() n'a plus rien à lire", e).into());
        }
        let ligne = String::from_utf8_lossy(&octets);
        Ok(Valeur::texte(ligne.trim_end_matches(['\n', '\r'])))
    }

    /// Méthode que Feron fournit pour ses propres valeurs, ou `None` si ce
    /// type ne l'a pas.
    pub(crate) fn methode_connue(
        &mut self,
        objet: &Valeur,
        m: Methode,
        d: &Donnees,
        e: Etendue,
    ) -> Resultat<Option<Valeur>> {
        let arguments = &d.positions[..];
        self.oublier_arguments();
        match m {
            Methode::Ajouter if matches!(objet, Valeur::Liste(_)) => {
                self.garder_un_peu(objet, None, e)?;
            }
            _ if m.modifie() => self.garder(objet, e)?,
            _ => {}
        }
        if m == Methode::Trier {
            let Valeur::Liste(l) = objet else {
                return Ok(None);
            };
            verifier_nombre(m.nom(), m.arite(), arguments.len(), e)?;
            let valeurs = l.0.borrow().clone();
            let triees = self.trier_avec(valeurs, d.nommes.clone(), e)?;
            let anciennes = l.0.replace(triees);
            drop(anciennes);
            return Ok(Some(Rien));
        }
        if let Some((nom, _)) = d.nommes.first() {
            if self.monde.pont.is_some() {
                return Ok(None);
            }
            let message = format!("{}() n'a pas de paramètre « {nom} »", m.nom());
            return Err(Erreur::nouvelle(Genre::Type, message, e).into());
        }
        match objet {
            // Python seul sait comparer cette clé ou ce texte.
            Valeur::Dictionnaire(_) | Texte(_) if arguments.iter().any(Valeur::est_ailleurs) => {
                Ok(None)
            }
            Valeur::Liste(_) | Valeur::Tuple(_)
                if matches!(m, Methode::Position | Methode::Compter) =>
            {
                self.chercher(objet, m, arguments, e).map(Some)
            }
            Valeur::Liste(l) => {
                if matches!(m, Methode::Ajouter | Methode::Inserer) {
                    self.relier(objet, arguments);
                }
                methode_liste(l, m, arguments, e)
            }
            Valeur::Dictionnaire(d) => methode_dictionnaire(d, m, arguments, e),
            Texte(t) if m == Methode::Joindre => {
                verifier_nombre(m.nom(), m.arite(), arguments.len(), e)?;
                let mut sortie = String::new();
                let mut parcours = self.parcours(arguments[0].clone(), "joindre", e)?;
                let mut premier = true;
                while let Some(v) = parcours.suivant(e)? {
                    self.tour(e)?;
                    if !premier {
                        sortie.push_str(t);
                    }
                    premier = false;
                    let Texte(morceau) = &v else {
                        return Err(attendu("joindre", "des textes", &v, e)
                            .avec_aide("convertissez chaque valeur avec texte(...)")
                            .into());
                    };
                    sortie.push_str(morceau);
                    if sortie.len() > TEXTE_MAX {
                        return Err(texte_trop_long(e).into());
                    }
                }
                Ok(Some(Valeur::texte(sortie)))
            }
            Texte(t) => methode_texte(t, m, arguments, e),
            _ => Ok(None),
        }
    }

    /// `position` et `compter`, communes aux listes et aux tuples.
    fn chercher(
        &mut self,
        collection: &Valeur,
        m: Methode,
        arguments: &[Valeur],
        e: Etendue,
    ) -> Resultat<Valeur> {
        verifier_nombre(m.nom(), m.arite(), arguments.len(), e)?;
        let (mut rang, mut nombre) = (0, 0);
        let mut parcours = self.parcours(collection.clone(), "pour", e)?;
        while let Some(v) = parcours.suivant(e)? {
            if self.egaux(&v, &arguments[0], e)? {
                if m == Methode::Position {
                    return Ok(Entier(rang));
                }
                nombre += 1;
            }
            rang += 1;
        }
        Ok(if m == Methode::Position {
            Rien
        } else {
            Entier(nombre)
        })
    }
}

/// Position d'un élément à insérer ou à retirer. Un rang négatif part de la
/// fin.
fn rang(v: &Valeur, longueur: usize, nom: &str, e: Etendue) -> Resultat<usize> {
    if let Valeur::Grand(n) = v {
        return Err(hors_limites(extrait(&n.to_string()), longueur, e).into());
    }
    let Entier(n) = v else {
        return Err(attendu(nom, "une position entière", v, e).into());
    };
    crate::operations::rang(*n, longueur).ok_or_else(|| hors_limites(*n, longueur, e).into())
}

fn methode_liste(
    l: &Liste,
    m: Methode,
    arguments: &[Valeur],
    e: Etendue,
) -> Resultat<Option<Valeur>> {
    match m {
        Methode::Ajouter
        | Methode::Inserer
        | Methode::Retirer
        | Methode::Copier
        | Methode::Inverser => verifier_nombre(m.nom(), m.arite(), arguments.len(), e)?,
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
        _ => l.0.borrow_mut().reverse(),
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
        Methode::Obtenir => match dico.lire(&arguments[0]) {
            Some(trouvee) => trouvee,
            None => dico.obtenir(&cle(&arguments[0], e)?),
        }
        .or(arguments.get(1))
        .cloned()
        .unwrap_or(Rien),
        _ => {
            drop(dico);
            let cherchee: Cle = cle(&arguments[0], e)?;
            let retiree = d.0.borrow_mut().retirer(&cherchee);
            retiree.ok_or_else(|| cle_absente(&arguments[0], e))?
        }
    }))
}

/// Une méthode de texte. Aucun argument ne vient de Python.
pub(crate) fn methode_texte(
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
            } else if let [seul] = a.as_bytes() {
                // Un texte d'un octet est un caractère simple, que Rust
                // cherche plus vite qu'un texte.
                t.split(char::from(*seul)).map(Valeur::texte).collect()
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
                return Err(texte_trop_long(e).into());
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
