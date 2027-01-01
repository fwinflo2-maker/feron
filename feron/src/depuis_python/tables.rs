//! Ce que Feron appelle autrement que Python. Seuls les mots dont le sens est
//! le même y sont ; les autres sont signalés par la traduction.

/// Fonctions et types que l'on écrit tels quels, sous leur nom français.
pub const VALEURS: [(&str, &str); 50] = [
    ("None", "rien"),
    ("True", "vrai"),
    ("False", "faux"),
    ("print", "afficher"),
    ("input", "demander"),
    ("len", "longueur"),
    ("range", "intervalle"),
    ("int", "entier"),
    ("float", "décimal"),
    ("str", "texte"),
    ("bool", "booléen"),
    ("list", "liste"),
    ("dict", "dictionnaire"),
    ("tuple", "tuple"),
    ("type", "type"),
    ("sorted", "trier"),
    ("enumerate", "énumérer"),
    ("zip", "associer"),
    ("isinstance", "est_un"),
    ("open", "ouvrir"),
    ("exit", "quitter"),
    ("quit", "quitter"),
    ("min", "minimum"),
    ("max", "maximum"),
    ("sum", "somme"),
    ("round", "arrondir"),
    ("abs", "absolu"),
    ("Exception", "Erreur"),
    ("BaseException", "Erreur"),
    ("ValueError", "ErreurValeur"),
    ("UnicodeDecodeError", "ErreurValeur"),
    ("TypeError", "ErreurType"),
    ("KeyError", "ErreurAccès"),
    ("IndexError", "ErreurAccès"),
    ("LookupError", "ErreurAccès"),
    ("ZeroDivisionError", "ErreurCalcul"),
    ("ArithmeticError", "ErreurCalcul"),
    ("OverflowError", "ErreurCalcul"),
    ("NameError", "ErreurNom"),
    ("AttributeError", "ErreurAttribut"),
    ("ImportError", "ErreurImport"),
    ("ModuleNotFoundError", "ErreurImport"),
    ("OSError", "ErreurFichier"),
    ("IOError", "ErreurFichier"),
    ("FileNotFoundError", "ErreurFichier"),
    ("FileExistsError", "ErreurFichier"),
    ("PermissionError", "ErreurFichier"),
    ("RecursionError", "ErreurLimite"),
    ("MemoryError", "ErreurLimite"),
    ("AssertionError", "ErreurContrat"),
];

/// Erreurs que Feron ne distingue pas des autres.
pub const ERREURS_VAGUES: [&str; 4] = [
    "RuntimeError",
    "NotImplementedError",
    "TimeoutError",
    "ConnectionError",
];

/// Fonctions que Feron n'a pas, et que Python ne lui prête pas non plus.
pub const SANS_EQUIVALENT: [&str; 23] = [
    "repr",
    "hex",
    "oct",
    "bin",
    "ascii",
    "format",
    "id",
    "vars",
    "globals",
    "locals",
    "eval",
    "exec",
    "compile",
    "slice",
    "issubclass",
    "help",
    "memoryview",
    "breakpoint",
    "aiter",
    "anext",
    "KeyboardInterrupt",
    "StopIteration",
    "NotImplemented",
];

pub fn valeur(nom: &str) -> Option<&'static str> {
    let trouve = VALEURS.iter().find(|(python, _)| *python == nom);
    trouve.map(|(_, feron)| *feron)
}

/// Une méthode de Python : son nom en Feron, et le nombre de valeurs avec
/// lequel le sens est le même.
pub struct Methode {
    pub nom: &'static str,
    pub min: usize,
    pub max: usize,
}

pub fn methode(nom: &str) -> Option<Methode> {
    let (nom, min, max) = match nom {
        "append" | "add" => ("ajouter", 1, 1),
        "insert" => ("insérer", 2, 2),
        "pop" => ("retirer", 0, 1),
        "remove" | "discard" => ("retirer", 1, 1),
        "index" | "find" => ("position", 1, 1),
        "count" => ("compter", 1, 1),
        "copy" => ("copier", 0, 0),
        "reverse" => ("inverser", 0, 0),
        "sort" => ("trier", 0, 2),
        "keys" => ("clés", 0, 0),
        "values" => ("valeurs", 0, 0),
        "items" => ("éléments", 0, 0),
        "get" => ("obtenir", 1, 2),
        "upper" => ("majuscules", 0, 0),
        "lower" => ("minuscules", 0, 0),
        "split" => ("séparer", 0, 1),
        "join" => ("joindre", 1, 1),
        "replace" => ("remplacer", 2, 2),
        "strip" => ("nettoyer", 0, 0),
        "startswith" => ("commence_par", 1, 1),
        "endswith" => ("finit_par", 1, 1),
        "union" => ("union", 1, 1),
        "intersection" => ("commun", 1, 1),
        "difference" => ("sans", 1, 1),
        "issubset" => ("est_inclus", 1, 1),
        _ => return None,
    };
    Some(Methode { nom, min, max })
}

/// Méthodes que seul un texte possède : ce qu'une bibliothèque Python rend est
/// alors devenu un texte de Feron.
pub const DE_TEXTE: [&str; 8] = [
    "upper",
    "lower",
    "split",
    "join",
    "replace",
    "strip",
    "startswith",
    "endswith",
];

/// Méthodes des textes, des listes et des dictionnaires de Python que Feron
/// n'a pas.
pub const METHODES_ABSENTES: [&str; 36] = [
    "title",
    "capitalize",
    "casefold",
    "swapcase",
    "center",
    "ljust",
    "rjust",
    "zfill",
    "lstrip",
    "rstrip",
    "removeprefix",
    "removesuffix",
    "rsplit",
    "splitlines",
    "partition",
    "rpartition",
    "rfind",
    "rindex",
    "expandtabs",
    "isalpha",
    "isalnum",
    "isdigit",
    "isdecimal",
    "isnumeric",
    "isspace",
    "isupper",
    "islower",
    "format",
    "format_map",
    "encode",
    "translate",
    "setdefault",
    "popitem",
    "update",
    "extend",
    "clear",
];

type Membres = &'static [(&'static str, &'static str)];

/// Module de Feron qui remplace un module de Python, et ses membres.
pub fn module(nom: &str) -> Option<(&'static str, Membres)> {
    Some(match nom {
        "math" => (
            "maths",
            &[
                ("pi", "pi"),
                ("e", "e"),
                ("sqrt", "racine"),
                ("sin", "sinus"),
                ("cos", "cosinus"),
                ("tan", "tangente"),
                ("exp", "exponentielle"),
                ("log", "logarithme"),
                ("floor", "plancher"),
                ("ceil", "plafond"),
                ("gcd", "pgcd"),
                ("factorial", "factorielle"),
            ],
        ),
        "random" => (
            "hasard",
            &[
                ("random", "fraction"),
                ("randint", "nombre"),
                ("choice", "choisir"),
                ("sample", "tirer"),
                ("seed", "graine"),
            ],
        ),
        "json" => (
            "données",
            &[("loads", "lire_json"), ("dumps", "écrire_json")],
        ),
        _ => return None,
    })
}

pub fn membre(membres: Membres, nom: &str) -> Option<&'static str> {
    let trouve = membres.iter().find(|(python, _)| *python == nom);
    trouve.map(|(_, feron)| *feron)
}

/// Noms de `typing` qui ne servent qu'aux annotations.
pub const ANNOTATIONS: [&str; 20] = [
    "Any",
    "List",
    "Dict",
    "Tuple",
    "Set",
    "FrozenSet",
    "Optional",
    "Union",
    "Iterable",
    "Iterator",
    "Generator",
    "Callable",
    "Sequence",
    "Mapping",
    "MutableMapping",
    "Literal",
    "Final",
    "ClassVar",
    "Self",
    "TypeAlias",
];

/// Mots que Feron réserve ou auxquels il donne un sens en tête de ligne.
pub const PRIS: [&str; 29] = [
    "si",
    "sinon",
    "pour",
    "dans",
    "arrêter",
    "continuer",
    "fonction",
    "retourner",
    "importer",
    "comme",
    "depuis",
    "essayer",
    "sauf",
    "vrai",
    "faux",
    "rien",
    "et",
    "ou",
    "non",
    "renvoyer",
    "rattraper",
    "enfin",
    "finalement",
    "modifie",
    "parent",
    "échouer",
    "supprimer",
    "un",
    "une",
];

/// Ceux d'entre eux qui ne peuvent nommer ni une fonction ni une méthode.
pub fn est_reserve(nom: &str) -> bool {
    PRIS[..19].contains(&nom)
}

const MOTS_PYTHON: [&str; 35] = [
    "False", "None", "True", "and", "as", "assert", "async", "await", "break", "class", "continue",
    "def", "del", "elif", "else", "except", "finally", "for", "from", "global", "if", "import",
    "in", "is", "lambda", "nonlocal", "not", "or", "pass", "raise", "return", "try", "while",
    "with", "yield",
];

pub fn est_mot_python(nom: &str) -> bool {
    MOTS_PYTHON.contains(&nom)
}
