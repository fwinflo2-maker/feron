//! Catalogue des mots du langage : une seule liste, que le lexer, le parser,
//! la mise en page, le serveur d'éditeur et la documentation partagent.
//!
//! `feron vocabulaire` l'affiche ; `docs/VOCABULAIRE.md` et la coloration de
//! VS Code sont comparés à cette liste par les tests.

use crate::commande::{lire, signaler, ECHEC, SUCCES, USAGE};
use crate::lexer::{decouper, decouper_en_place, Jeton, MotCle, TypeJeton};
use crate::verification::fichiers_de;
use std::io::{self, Write};
use std::path::{Path, PathBuf};

/// Comment un mot se reconnaît.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Nature {
    /// Toujours un mot-clé : aucun nom ne peut l'employer.
    Reserve,
    /// Mot-clé à sa place seulement ; ailleurs, un nom ordinaire.
    Souple,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Famille {
    Condition,
    Boucle,
    Fonction,
    Erreur,
    Module,
    Objet,
    Valeur,
    Logique,
    Garantie,
    Ressource,
    Attente,
}

impl Famille {
    pub fn nom(self) -> &'static str {
        match self {
            Self::Condition => "conditions",
            Self::Boucle => "boucles",
            Self::Fonction => "fonctions",
            Self::Erreur => "erreurs",
            Self::Module => "modules",
            Self::Objet => "objets",
            Self::Valeur => "valeurs",
            Self::Logique => "logique",
            Self::Garantie => "garanties",
            Self::Ressource => "ressources",
            Self::Attente => "attente",
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Statut {
    Stable,
    /// Peut encore changer sans délai.
    Experimental,
    /// Accepté sans limite de durée ; un autre mot est conseillé.
    Ancien,
}

impl Statut {
    pub fn nom(self) -> &'static str {
        match self {
            Self::Stable => "stable",
            Self::Experimental => "expérimental",
            Self::Ancien => "ancien, toujours accepté",
        }
    }
}

/// Un mot du langage.
#[derive(Debug, Clone, Copy)]
pub struct Terme {
    pub mot: &'static str,
    pub nature: Nature,
    pub famille: Famille,
    pub sens: &'static str,
    /// Forme à écrire.
    pub syntaxe: &'static str,
    /// Notion que d'autres langages appellent ainsi.
    pub notion: &'static str,
    pub statut: Statut,
    /// Mot conseillé à la place de celui-ci.
    pub prefere: Option<&'static str>,
}

const fn terme(
    mot: &'static str,
    nature: Nature,
    famille: Famille,
    statut: Statut,
    syntaxe: &'static str,
    sens: &'static str,
    notion: &'static str,
) -> Terme {
    Terme {
        mot,
        nature,
        famille,
        sens,
        syntaxe,
        notion,
        statut,
        prefere: None,
    }
}

const fn ancien(mut t: Terme, prefere: &'static str) -> Terme {
    t.statut = Statut::Ancien;
    t.prefere = Some(prefere);
    t
}

use Famille::{
    Attente, Boucle, Condition, Erreur, Fonction, Garantie, Logique, Module, Objet, Ressource,
    Valeur,
};
use Nature::{Reserve, Souple};
use Statut::{Experimental, Stable};

#[rustfmt::skip]
pub const TERMES: [Terme; 70] = [
    terme("si", Reserve, Condition, Stable, "si condition:", "Exécute le bloc si la condition est vraie.", "if"),
    terme("sinon si", Reserve, Condition, Stable, "sinon si condition:", "Essaie une autre condition.", "else if"),
    terme("sinon", Reserve, Condition, Stable, "sinon:", "Exécute le bloc dans les autres cas.", "else"),
    terme("selon", Souple, Condition, Experimental, "selon valeur:", "Choisit un bloc d'après une valeur ; sans cas qui convienne, c'est une erreur.", "switch, match"),
    terme("cas", Souple, Condition, Experimental, "cas A, B:", "Un choix de « selon » : une ou plusieurs valeurs, ou un type avec « un ».", "case"),
    terme("pour", Reserve, Boucle, Stable, "pour x dans liste:", "Répète le bloc pour chaque élément.", "for"),
    terme("chaque", Souple, Boucle, Experimental, "pour chaque x dans liste:", "Facultatif après « pour » : la phrase se lit entière.", "for each"),
    terme("dans", Reserve, Boucle, Stable, "x dans liste", "Vrai si l'élément s'y trouve ; introduit la collection d'une boucle.", "in"),
    terme("pas dans", Souple, Logique, Experimental, "x pas dans liste", "Vrai si l'élément ne s'y trouve pas.", "not in"),
    terme("tant que", Reserve, Boucle, Stable, "tant que condition:", "Répète le bloc tant que la condition est vraie.", "while"),
    terme("arrêter", Reserve, Boucle, Stable, "arrêter", "Quitte la boucle.", "break"),
    terme("continuer", Reserve, Boucle, Stable, "continuer", "Passe à l'élément suivant de la boucle.", "continue"),
    terme("fonction", Reserve, Fonction, Stable, "fonction nom(paramètres):", "Définit une fonction.", "function"),
    ancien(terme("retourner", Reserve, Fonction, Stable, "retourner valeur", "Donne le résultat de la fonction.", "return"), "renvoyer"),
    terme("renvoyer", Souple, Fonction, Stable, "renvoyer valeur", "Donne le résultat de la fonction.", "return"),
    terme("importer", Reserve, Module, Stable, "importer module", "Donne accès à un module.", "import"),
    terme("depuis", Reserve, Module, Stable, "depuis module importer nom", "Prend des noms dans un module. Aussi : importer nom depuis module.", "from"),
    terme("comme", Reserve, Module, Stable, "importer module comme nom", "Donne un autre nom.", "as"),
    terme("essayer", Reserve, Erreur, Stable, "essayer:", "Exécute un bloc qui peut échouer.", "try"),
    ancien(terme("sauf", Reserve, Erreur, Stable, "sauf ErreurValeur comme e:", "Traite une erreur du bloc « essayer ».", "catch"), "rattraper"),
    terme("rattraper", Souple, Erreur, Stable, "rattraper ErreurValeur comme e:", "Traite une erreur du bloc « essayer ».", "catch"),
    ancien(terme("finalement", Souple, Erreur, Stable, "finalement:", "S'exécute toujours, avec ou sans erreur.", "finally"), "enfin"),
    terme("enfin", Souple, Erreur, Stable, "enfin:", "S'exécute toujours, avec ou sans erreur.", "finally"),
    terme("tout ou rien", Souple, Erreur, Stable, "tout ou rien:", "Défait tous les changements du bloc s'il échoue.", "transaction"),
    terme("vrai", Reserve, Valeur, Stable, "vrai", "La valeur logique vraie.", "true"),
    terme("faux", Reserve, Valeur, Stable, "faux", "La valeur logique fausse.", "false"),
    terme("rien", Reserve, Valeur, Stable, "rien", "L'absence de valeur ; seul dans un bloc, il ne fait rien.", "null"),
    terme("à défaut", Souple, Valeur, Experimental, "x à défaut 0", "La valeur de gauche, ou celle de droite si la gauche vaut rien.", "??, coalesce"),
    terme("et", Reserve, Logique, Stable, "a et b", "Vrai si les deux le sont.", "and"),
    terme("ou", Reserve, Logique, Stable, "a ou b", "Vrai si l'un des deux l'est.", "or"),
    terme("non", Reserve, Logique, Stable, "non a", "Vrai si la suite est fausse.", "not"),
    terme("n'est pas", Souple, Logique, Experimental, "a n'est pas b", "Le contraire de « est » ; s'écrit aussi : x n'est pas un T.", "is not"),
    terme("est", Souple, Logique, Experimental, "a est b", "Vrai si les deux noms désignent le même objet, ou la même valeur simple.", "is"),
    terme("est un", Souple, Objet, Experimental, "x est un Livre", "Vrai si la valeur est de cette classe ou de ce type.", "instanceof"),
    terme("est une", Souple, Objet, Experimental, "x est une Facture", "Comme « est un », devant un nom féminin.", "instanceof"),
    terme("supprimer", Souple, Valeur, Stable, "supprimer nom", "Retire un nom, un élément ou un attribut.", "delete"),
    terme("constante", Souple, Valeur, Experimental, "constante TVA = 0.2", "Nom qui ne reçoit qu'une seule valeur.", "const"),
    terme("modifie", Souple, Valeur, Experimental, "modifie compteur", "Au début d'une fonction : change la variable du dehors.", "global, nonlocal"),
    terme("toujours", Souple, Valeur, Stable, "toujours total = prix * quantité", "Formule relue à chaque usage : la valeur reste à jour.", "calcul réactif"),
    terme("pourquoi", Souple, Garantie, Stable, "pourquoi total", "Montre d'où vient une valeur.", "propre à Feron"),
    terme("parce que", Souple, Garantie, Experimental, "prime = 50 parce que \"rendement\"", "Justifie une valeur ou une formule ; « pourquoi » répète la justification.", "propre à Feron"),
    terme("en clair", Souple, Garantie, Experimental, "pourquoi net en clair", "La composition d'un résultat et ses justifications.", "propre à Feron"),
    terme("en données", Souple, Garantie, Experimental, "pourquoi net en données comme trace", "La même histoire, dans un dictionnaire.", "propre à Feron"),
    terme("exige", Souple, Garantie, Stable, "exige montant > 0, \"message\"", "Condition à remplir pour continuer.", "précondition"),
    terme("garantit", Souple, Garantie, Stable, "garantit résultat >= 0", "Condition que le résultat d'une fonction remplit.", "postcondition"),
    terme("avec", Souple, Ressource, Stable, "avec ressource comme nom:", "Ouvre une ressource et la referme à la fin du bloc.", "with, using"),
    terme("asynchrone", Souple, Attente, Stable, "asynchrone fonction nom():", "Fonction qui peut attendre sans bloquer (avec Python).", "async"),
    terme("attendre", Souple, Attente, Stable, "attendre tâche", "Attend le résultat d'une tâche.", "await"),
    terme("classe", Souple, Objet, Stable, "classe Livre:", "Définit une classe d'objets.", "class"),
    terme("fiche", Souple, Objet, Experimental, "fiche Client:", "Des champs avec leur type, leurs règles et leurs valeurs calculées (prototype).", "record, dataclass"),
    terme("énumération", Souple, Objet, Experimental, "énumération Statut:", "Une liste fermée de valeurs, une par ligne.", "enum"),
    terme("interface", Souple, Objet, Experimental, "interface Empruntable:", "Liste ce qu'une classe doit savoir faire.", "interface, protocole"),
    terme("hérite de", Souple, Objet, Experimental, "classe Roman hérite de Livre:", "Reprend les membres d'une autre classe.", "extends"),
    terme("respecte", Souple, Objet, Experimental, "classe Livre respecte Empruntable:", "Promet les méthodes d'une ou plusieurs interfaces.", "implements"),
    terme("attribut", Souple, Objet, Experimental, "attribut titre: texte", "Déclare une donnée de chaque objet.", "field"),
    terme("constructeur", Souple, Objet, Experimental, "constructeur(soi, titre):", "Prépare un nouvel objet.", "constructor"),
    terme("propriété", Souple, Objet, Experimental, "propriété âge(soi):", "Se lit comme un attribut, se calcule comme une fonction.", "property, getter"),
    terme("modifiée", Souple, Objet, Experimental, "propriété modifiée âge(soi, valeur):", "Ce qui se passe quand la propriété reçoit une valeur.", "setter"),
    terme("public", Souple, Objet, Experimental, "attribut public titre", "Accessible partout ; c'est le cas ordinaire. Féminin : publique.", "public"),
    terme("privé", Souple, Objet, Experimental, "attribut privé solde = 0", "Accessible dans sa seule classe. Féminin : privée.", "private"),
    terme("protégé", Souple, Objet, Experimental, "attribut protégé état", "Accessible dans sa classe et celles qui en héritent. Féminin : protégée.", "protected"),
    terme("interne", Souple, Objet, Experimental, "attribut interne cache", "Accessible dans son module.", "internal"),
    terme("constant", Souple, Objet, Experimental, "attribut constant numéro", "Ne reçoit qu'une seule valeur.", "readonly, final"),
    terme("partagé", Souple, Objet, Experimental, "attribut partagé total = 0", "Un seul exemplaire, tenu par la classe.", "static"),
    terme("statique", Souple, Objet, Experimental, "fonction statique convertir(n):", "Fonction rangée dans la classe, sans objet.", "static"),
    terme("abstraite", Souple, Objet, Experimental, "classe abstraite Forme:", "Classe ou fonction à compléter par une classe héritière.", "abstract"),
    terme("finale", Souple, Objet, Experimental, "classe finale Jeton:", "Classe sans héritière, ou fonction qui ne se redéfinit pas.", "final, sealed"),
    terme("parent", Souple, Objet, Stable, "parent().méthode()", "Appelle la méthode de la classe dont on hérite.", "super"),
    terme("soi", Souple, Objet, Stable, "soi.titre", "L'objet en cours ; un nom de paramètre, pas un mot réservé.", "this, self"),
    terme("échouer", Souple, Erreur, Stable, "échouer(\"message\")", "Signale une erreur ; c'est une fonction fournie.", "throw, raise"),
];

pub fn chercher(mot: &str) -> Option<&'static Terme> {
    TERMES.iter().find(|t| t.mot == mot)
}

/// Mots proposés par un éditeur : tous, sauf les anciens.
pub fn mots() -> impl Iterator<Item = &'static Terme> {
    TERMES.iter()
}

/// Vrai pour un mot souple qui ouvre une instruction ou une valeur : suivi
/// d'une parenthèse, il peut aussi être une fonction du programme.
pub fn est_souple(mot: &str) -> bool {
    chercher(mot).is_some_and(|t| {
        t.nature == Souple && !matches!(mot, "soi" | "parent" | "échouer" | "constructeur")
    })
}

/// Mots souples qui ouvrent une instruction devant un nom ou une condition.
pub const DEBUTS: [&str; 9] = [
    "avec",
    "toujours",
    "pourquoi",
    "supprimer",
    "asynchrone",
    "exige",
    "garantit",
    "constante",
    "modifie",
];

/// Place d'un membre ou d'une classe : l'adjectif s'accorde avec le nom qu'il
/// suit, comme en français.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Adjectif {
    Public,
    Prive,
    Protege,
    Interne,
    Constant,
    Partage,
    Statique,
    Abstrait,
    Final,
    /// `propriété modifiée`
    Modifiee,
}

/// L'adjectif, puis ses formes masculine et féminine.
const ADJECTIFS: [(Adjectif, &str, &str); 10] = [
    (Adjectif::Public, "public", "publique"),
    (Adjectif::Prive, "privé", "privée"),
    (Adjectif::Protege, "protégé", "protégée"),
    (Adjectif::Interne, "interne", "interne"),
    (Adjectif::Constant, "constant", "constante"),
    (Adjectif::Partage, "partagé", "partagée"),
    (Adjectif::Statique, "statique", "statique"),
    (Adjectif::Abstrait, "abstrait", "abstraite"),
    (Adjectif::Final, "final", "finale"),
    (Adjectif::Modifiee, "modifié", "modifiée"),
];

impl Adjectif {
    /// L'adjectif et, s'il est mal accordé, la forme attendue.
    pub fn lire(mot: &str, feminin: bool) -> Option<(Self, Option<&'static str>)> {
        let (adjectif, masculin, au_feminin) = ADJECTIFS
            .into_iter()
            .find(|(_, m, f)| *m == mot || *f == mot)?;
        let attendu = if feminin { au_feminin } else { masculin };
        Some((adjectif, (attendu != mot).then_some(attendu)))
    }
}

// --- Mots nouveaux dans un texte ancien --------------------------------------

fn est_nom(j: Option<&Jeton>, mot: &str) -> bool {
    matches!(j.map(|j| &j.genre), Some(TypeJeton::Nom(n)) if n == mot)
}

fn est_symbole(j: Option<&Jeton>, signe: &str) -> bool {
    matches!(j.map(|j| &j.genre), Some(TypeJeton::Symbole(s)) if *s == signe)
}

fn ouvre_une_ligne(jetons: &[Jeton], i: usize) -> bool {
    i == 0
        || matches!(
            jetons[i - 1].genre,
            TypeJeton::NouvelleLigne | TypeJeton::Indentation | TypeJeton::Desindentation
        )
}

/// Vrai si le programme donne lui-même un sens à ce nom : il l'emploie
/// ailleurs qu'au début d'une ligne, ou il lui donne une valeur.
fn est_pris(jetons: &[Jeton], mot: &str) -> bool {
    (0..jetons.len()).any(|i| {
        est_nom(jetons.get(i), mot)
            && !est_symbole(i.checked_sub(1).and_then(|a| jetons.get(a)), ".")
            && (!ouvre_une_ligne(jetons, i)
                || matches!(&jetons.get(i + 1).map(|j| &j.genre),
                    Some(TypeJeton::Symbole(s)) if s.ends_with('=') || matches!(*s, "." | "," | ":")))
    })
}

/// Vrai si la ligne se termine par deux-points.
fn ouvre_un_bloc(jetons: &[Jeton], i: usize) -> bool {
    let fin = jetons[i..]
        .iter()
        .position(|j| matches!(j.genre, TypeJeton::NouvelleLigne | TypeJeton::Fin));
    fin.is_some_and(|fin| fin > 0 && est_symbole(jetons.get(i + fin - 1), ":"))
}

/// Donne leur sens aux mots récents : `renvoyer` devient le mot-clé que
/// `retourner` désigne, `rattraper` celui de `sauf`, et `pour chaque` celui
/// de `pour`. Un programme qui emploie ces mots comme noms garde son sens.
pub(crate) fn traduire(jetons: &mut Vec<Jeton>, bornes: &mut Vec<(usize, usize)>, programme: bool) {
    let present = |mot: &str, jetons: &[Jeton]| jetons.iter().any(|j| est_nom(Some(j), mot));
    if programme && present("renvoyer", jetons) {
        let pris = est_pris(jetons, "renvoyer");
        for i in 0..jetons.len() {
            if !est_nom(jetons.get(i), "renvoyer") || !ouvre_une_ligne(jetons, i) {
                continue;
            }
            let mot_cle = match &jetons.get(i + 1).map(|j| &j.genre) {
                // Un nom n'est jamais suivi d'une autre valeur.
                Some(
                    TypeJeton::Nom(_)
                    | TypeJeton::Entier(_)
                    | TypeJeton::Grand(_)
                    | TypeJeton::Decimal(_)
                    | TypeJeton::Texte(_)
                    | TypeJeton::Format(_)
                    | TypeJeton::Mot(_)
                    | TypeJeton::Symbole("{" | "~" | "..."),
                ) => true,
                // `renvoyer - x` seul sur sa ligne ne servirait à rien : même si
                // le programme a une variable « renvoyer », c'est un retour.
                Some(TypeJeton::Symbole("-" | "+")) => true,
                Some(TypeJeton::Symbole("(" | "[")) => !pris,
                Some(TypeJeton::NouvelleLigne | TypeJeton::Fin) | None => !pris,
                _ => false,
            };
            if mot_cle {
                jetons[i].genre = TypeJeton::Mot(MotCle::Retourner);
            }
        }
    }
    if programme && present("rattraper", jetons) {
        for i in 0..jetons.len() {
            if est_nom(jetons.get(i), "rattraper")
                && ouvre_une_ligne(jetons, i)
                && ouvre_un_bloc(jetons, i)
            {
                jetons[i].genre = TypeJeton::Mot(MotCle::Sauf);
            }
        }
    }
    if present("chaque", jetons) {
        let mut i = 1;
        while i < jetons.len() {
            let suite = jetons.get(i + 1).map(|j| &j.genre);
            if est_nom(jetons.get(i), "chaque")
                && jetons[i - 1].genre == TypeJeton::Mot(MotCle::Pour)
                && matches!(suite, Some(TypeJeton::Nom(_) | TypeJeton::Symbole("(")))
            {
                // Les deux mots n'en font plus qu'un, comme « tant que ».
                jetons.remove(i);
                if bornes.len() > i {
                    let (_, fin) = bornes.remove(i);
                    bornes[i - 1].1 = fin;
                }
            }
            i += 1;
        }
    }
}

// --- Commandes ---------------------------------------------------------------

/// Tableau de `docs/VOCABULAIRE.md`.
pub fn tableau() -> String {
    let mut sortie = String::from(
        "| Mot | Famille | Place | Forme | Sens | Notion voisine | Statut |\n\
         | --- | --- | --- | --- | --- | --- | --- |\n",
    );
    for t in &TERMES {
        let place = match t.nature {
            Reserve => "réservé",
            Souple => "selon la place",
        };
        let statut = match t.prefere {
            Some(p) => format!("{} ; conseillé : `{p}`", t.statut.nom()),
            None => t.statut.nom().into(),
        };
        sortie.push_str(&format!(
            "| `{}` | {} | {place} | `{}` | {} | {} | {statut} |\n",
            t.mot,
            t.famille.nom(),
            t.syntaxe,
            t.sens,
            t.notion,
        ));
    }
    sortie
}

/// `feron vocabulaire [mot]`
pub fn commander(arguments: &[&str]) -> i32 {
    let texte = match arguments {
        [] => {
            let largeur = TERMES
                .iter()
                .map(|t| t.mot.chars().count())
                .max()
                .unwrap_or(0);
            let mut familles: Vec<Famille> = Vec::new();
            for t in &TERMES {
                if !familles.contains(&t.famille) {
                    familles.push(t.famille);
                }
            }
            let mut texte = String::new();
            for famille in familles {
                texte.push_str(&format!("{}\n", famille.nom()));
                for t in TERMES.iter().filter(|t| t.famille == famille) {
                    let marge = largeur - t.mot.chars().count();
                    let suite = match (t.prefere, t.statut) {
                        (Some(p), _) => format!(" (conseillé : {p})"),
                        (None, Experimental) => " (expérimental)".into(),
                        _ => String::new(),
                    };
                    texte.push_str(&format!(
                        "  {}{}  {}{suite}\n",
                        t.mot,
                        " ".repeat(marge),
                        t.sens
                    ));
                }
            }
            texte
        }
        ["--markdown"] => tableau(),
        mots => {
            let mot = mots.join(" ");
            let Some(t) = chercher(&mot) else {
                let proche = crate::internes::proche(&mot, TERMES.iter().map(|t| t.mot));
                let aide = match proche {
                    Some(p) => format!("vouliez-vous écrire « {p} » ?"),
                    None => "feron vocabulaire montre tous les mots".into(),
                };
                return signaler(&format!(
                    "« {mot} » n'est pas un mot du langage\n   = aide : {aide}"
                ));
            };
            let conseil = t
                .prefere
                .map_or(String::new(), |p| format!("\nconseillé : {p}"));
            format!(
                "{}\n  {}\n  {}\nfamille : {}\nstatut : {}{conseil}\n",
                t.mot,
                t.syntaxe,
                t.sens,
                t.famille.nom(),
                t.statut.nom()
            )
        }
    };
    match io::stdout().write_all(texte.as_bytes()) {
        Ok(()) => SUCCES,
        Err(_) => ECHEC,
    }
}

/// Remplace les anciens mots par ceux que Feron conseille. Le programme garde
/// exactement les mêmes jetons ; `None` s'il n'y a rien à changer.
pub fn moderniser(source: &str) -> Result<Option<String>, crate::erreurs::Erreur> {
    let decoupe = decouper_en_place(source)?;
    let avant = &decoupe.jetons;
    // Un programme qui emploie déjà le nouveau mot comme nom n'est pas touché.
    let libre = |mot: &str| !avant.iter().any(|j| est_nom(Some(j), mot));
    let (renvoyer, rattraper, enfin) = (libre("renvoyer"), libre("rattraper"), libre("enfin"));
    let mut sortie = String::with_capacity(source.len());
    let mut pos = 0;
    let mut change = false;
    for (i, (debut, fin)) in decoupe.bornes.iter().enumerate() {
        let ecrit: String = decoupe.car[*debut..*fin].iter().collect();
        let nouveau = match &avant[i].genre {
            TypeJeton::Mot(MotCle::Retourner) if renvoyer && ecrit == "retourner" => "renvoyer",
            TypeJeton::Mot(MotCle::Sauf) if rattraper && ecrit == "sauf" => "rattraper",
            TypeJeton::Nom(n)
                if enfin
                    && n == "finalement"
                    && ouvre_une_ligne(avant, i)
                    && est_symbole(avant.get(i + 1), ":")
                    && ouvre_un_bloc(avant, i) =>
            {
                "enfin"
            }
            _ => continue,
        };
        // Après un point, le mot est le nom d'un membre.
        if i > 0 && est_symbole(avant.get(i - 1), ".") {
            continue;
        }
        sortie.extend(&decoupe.car[pos..*debut]);
        sortie.push_str(nouveau);
        pos = *fin;
        change = true;
    }
    if !change {
        return Ok(None);
    }
    sortie.extend(&decoupe.car[pos..]);
    // Même contrôle que la mise en page : le sens ne doit pas bouger.
    let apres = decouper(&sortie)?;
    let sens = |jetons: &[Jeton]| -> Vec<TypeJeton> {
        jetons
            .iter()
            .map(|j| match &j.genre {
                TypeJeton::Nom(n) if n == "finalement" => TypeJeton::Nom("enfin".into()),
                // Les places à l'intérieur d'un texte formaté se décalent.
                TypeJeton::Format(f) => TypeJeton::Entier(f.len() as i64),
                autre => autre.clone(),
            })
            .collect()
    };
    Ok((sens(avant) == sens(&apres)).then_some(sortie))
}

/// `feron moderniser [--vérifier] [fichiers et dossiers]`
pub fn commander_moderniser(arguments: &[&str]) -> i32 {
    let verifier = arguments
        .iter()
        .any(|a| matches!(*a, "--vérifier" | "--verifier"));
    let mut chemins: Vec<&str> = arguments
        .iter()
        .copied()
        .filter(|a| !matches!(*a, "--vérifier" | "--verifier"))
        .collect();
    if let Some(option) = chemins.iter().find(|c| c.starts_with("--")) {
        signaler(&format!(
            "« {option} » est inconnue de feron moderniser\n   = aide : la seule option est --vérifier"
        ));
        return USAGE;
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
        let nom = fichier
            .strip_prefix(".")
            .unwrap_or(fichier)
            .display()
            .to_string();
        let issue = lire(&nom).and_then(|avant| {
            let Some(apres) = moderniser(&avant).map_err(|e| e.afficher(&avant, &nom))? else {
                return Ok(false);
            };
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
                    "à moderniser"
                } else {
                    "modernisé"
                };
                let _ = writeln!(io::stdout(), "{nom} : {action}");
            }
            Err(message) => {
                refuses += 1;
                signaler(&message);
            }
        }
    }
    let _ = writeln!(
        io::stdout(),
        "{} lu{}, {changes} {}",
        fichiers.len(),
        if fichiers.len() > 1 { "s" } else { "" },
        if verifier {
            "à moderniser"
        } else {
            "modernisé(s)"
        }
    );
    if refuses > 0 || verifier && changes > 0 {
        ECHEC
    } else {
        SUCCES
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// La coloration de l'éditeur connaît chaque mot du catalogue.
    #[test]
    fn l_editeur_connait_le_catalogue() {
        let racine = std::path::Path::new(env!("CARGO_MANIFEST_DIR"));
        let chemin = racine.join("../editeurs/vscode/syntaxes/feron.tmLanguage.json");
        // Une archive du noyau seul n'a pas l'extension.
        let Ok(grammaire) = std::fs::read_to_string(chemin) else {
            return;
        };
        for terme in mots() {
            for mot in terme.mot.split([' ', '\'']) {
                let present = grammaire
                    .split(|c: char| !c.is_alphanumeric() && c != '_')
                    .any(|m| m == mot || m.strip_prefix('s').is_some_and(|m| m == mot));
                assert!(present || mot == "un", "« {mot} » manque à la coloration");
            }
        }
    }

    #[test]
    fn chaque_mot_reserve_du_lexer_est_au_catalogue() {
        for t in &TERMES {
            let reserve = matches!(
                decouper(t.mot).unwrap().as_slice(),
                [Jeton { genre: TypeJeton::Mot(m), .. }, ..] if m.texte() == t.mot
            );
            assert_eq!(reserve, t.nature == Reserve, "{}", t.mot);
        }
        for m in MotCle::TOUS {
            assert!(chercher(m.texte()).is_some(), "{}", m.texte());
        }
    }

    #[test]
    fn le_catalogue_n_a_pas_de_doublon_et_conseille_des_mots_connus() {
        for (i, t) in TERMES.iter().enumerate() {
            assert!(TERMES[..i].iter().all(|a| a.mot != t.mot), "{}", t.mot);
            if let Some(p) = t.prefere {
                assert!(chercher(p).is_some_and(|p| p.prefere.is_none()));
            }
        }
        for mot in DEBUTS {
            assert!(chercher(mot).is_some(), "{mot}");
        }
    }

    #[test]
    fn la_modernisation_garde_le_sens() {
        let avant = "fonction f(x):\n    essayer:\n        retourner x  # retourner\n    sauf ErreurType comme e:\n        retourner \"sauf\"\n    finalement:\n        rien\n";
        let apres = moderniser(avant).unwrap().unwrap();
        assert_eq!(apres, "fonction f(x):\n    essayer:\n        renvoyer x  # retourner\n    rattraper ErreurType comme e:\n        renvoyer \"sauf\"\n    enfin:\n        rien\n");
        assert_eq!(moderniser(&apres).unwrap(), None);
        // Le nom est déjà pris : le fichier garde l'ancien mot.
        let pris = "renvoyer = 3\nfonction f():\n    retourner renvoyer\n";
        assert_eq!(moderniser(pris).unwrap(), None);
    }
}
