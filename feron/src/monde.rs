//! Ce qui entoure un programme : écran, clavier, modules et bibliothèques
//! Python.

use crate::ast::{OpBinaire, OpComparaison, OpUnaire};
use crate::debogueur::Debogueur;
use crate::erreurs::{Erreur, Genre};
use crate::formules::Surveillance;
use crate::fournis;
use crate::internes::Interne;
use crate::langages::{Hote, Langage};
use crate::lexer::{decouper, MotCle, TypeJeton};
use crate::parallele::Tache;
use crate::portee::Globales;
use crate::profil::Profil;
use crate::raisons::Histoires;
use crate::ramasseur::Suspects;
use crate::rechargement::Version;
use crate::reseau::{Connexion, Ecoute, Protection};
use crate::retour::Sauvegarde;
use crate::transactions::Ouvert;
use crate::valeurs::{Classe, Forme, Objet, Resultat, Table, Valeur};
use std::cell::{Cell, OnceCell, RefCell};
use std::collections::{HashMap, HashSet};
use std::io::{self, BufRead, Read, Write};
use std::path::{Path, PathBuf};
use std::rc::{Rc, Weak};

/// Lit une ligne de réponse ; une réponse vide signale la fin.
pub type Clavier = Box<dyn FnMut() -> io::Result<Vec<u8>>>;

/// Millisecondes depuis 1970, et minutes à ajouter pour obtenir l'heure locale.
pub type Horloge = Box<dyn Fn() -> (i64, i64)>;

/// Secondes entre l'heure d'un fuseau et l'heure universelle, à un instant
/// compté depuis 1970. `None` si le système ne connaît pas ce fuseau.
pub type Fuseaux = fn(&str, i64) -> Option<i64>;

/// Horloge de l'ordinateur ; `decalage` donne les minutes de l'heure locale.
pub fn horloge(decalage: impl Fn() -> i64 + 'static) -> Horloge {
    Box::new(move || {
        let ecoule = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH);
        let ms = ecoule.map_or(0, |d| i64::try_from(d.as_millis()).unwrap_or(0));
        (ms, decalage())
    })
}

/// Moteur graphique derrière le module `écran`. Le cœur n'en connaît que cette
/// porte : un autre moteur peut prendre sa place sans toucher au langage.
pub trait Bureau {
    /// Exécute une action ; l'erreur est une phrase à montrer au programme.
    fn agir(&self, action: &str, arguments: &[Valeur]) -> Result<Valeur, String>;
}

/// Limite de mémoire. Seul l'exécutable sait ce qu'il a pris au système.
#[derive(Clone, Copy)]
pub struct Borne {
    /// En octets.
    pub limite: usize,
    pub prise: fn() -> usize,
}

/// Ce que le programme peut utiliser du monde extérieur.
pub struct Contexte {
    pub sortie: Box<dyn Write>,
    /// Source des réponses à `demander` ; `None` s'il n'y a pas de clavier.
    pub entree: Option<Clavier>,
    /// Nombre de tours de boucle et d'appels avant un arrêt forcé.
    pub tours_max: u64,
    /// Mémoire à ne pas dépasser.
    pub memoire: Option<Borne>,
    /// Dossier où chercher les modules écrits en Feron.
    pub racine: Option<PathBuf>,
    /// Accès aux bibliothèques Python.
    pub pont: Option<Rc<dyn Pont>>,
    pub horloge: Horloge,
    pub fuseaux: Fuseaux,
    /// Refuse les fichiers et Python. Le langage s'y tient ; ce n'est pas une
    /// protection du système d'exploitation.
    pub isole: bool,
    /// Début du tirage au hasard ; `None` en choisit un différent chaque fois.
    pub graine: Option<u64>,
    /// Ce qui suit le nom du programme sur la ligne de commande.
    pub arguments: Vec<String>,
    /// Fenêtres du module `écran` ; `None` si cet exécutable n'en ouvre pas.
    pub bureau: Option<Rc<dyn Bureau>>,
    /// Vrai si les tâches de `parallèle` doivent passer l'une après l'autre,
    /// sur un seul cœur : un journal garde l'ordre dans lequel l'heure est lue.
    pub seul: bool,
    /// Faux si les bibliothèques d'un autre langage sont refusées : un journal
    /// ne garde pas ce qu'elles répondent.
    pub langages: bool,
    /// Ce qui protège les connexions HTTPS. Sans lui, HTTP seul est possible.
    pub protection: Option<&'static dyn Protection>,
}

impl Contexte {
    /// Un contexte sans clavier, sans module ni limite de durée.
    pub fn nouveau(sortie: impl Write + 'static) -> Self {
        Self {
            sortie: Box::new(sortie),
            entree: None,
            tours_max: u64::MAX,
            memoire: None,
            racine: None,
            pont: None,
            horloge: horloge(|| 0),
            fuseaux: |_, _| None,
            isole: false,
            graine: None,
            arguments: Vec::new(),
            bureau: None,
            seul: false,
            langages: true,
            protection: None,
        }
    }
}

/// Lit une ligne de `entree`. Une ligne sans fin ne remplit pas la mémoire.
pub fn lire_ligne(entree: &mut dyn BufRead) -> io::Result<Vec<u8>> {
    const LIGNE_MAX: u64 = 1024 * 1024;
    let mut octets = Vec::new();
    entree.take(LIGNE_MAX).read_until(b'\n', &mut octets)?;
    Ok(octets)
}

/// Sortie gardée en mémoire, que l'appelant peut relire.
#[derive(Clone, Default)]
pub struct Memoire(Rc<RefCell<Vec<u8>>>);

impl Memoire {
    pub fn octets(&self) -> Vec<u8> {
        self.0.borrow().clone()
    }

    /// Rend ce qui est écrit et repart de rien.
    pub fn prendre(&self) -> Vec<u8> {
        self.0.take()
    }
}

impl Write for Memoire {
    fn write(&mut self, octets: &[u8]) -> io::Result<usize> {
        self.0.borrow_mut().extend_from_slice(octets);
        Ok(octets.len())
    }

    fn flush(&mut self) -> io::Result<()> {
        Ok(())
    }
}

/// Valeur donnée par son nom.
pub type Nommee = (Rc<str>, Valeur);

/// Accès à Python. Le cœur ne connaît que cette interface : il se compile et
/// fonctionne sans Python.
///
/// Chaque opération accepte n'importe quelle valeur de Feron et la convertit
/// au besoin. Les erreurs renvoyées n'ont pas d'endroit : l'évaluateur leur
/// donne celui de l'instruction en cours.
pub trait Pont {
    fn est_python(&self) -> bool {
        true
    }
    /// Vrai si ce langage exécute lui-même cette fonction sur ses objets.
    fn accepte(&self, _: Interne) -> bool {
        true
    }
    /// Présente le programme à Python avant de l'exécuter.
    fn preparer(&self, principal: &Rc<Module>, fichier: Option<&Path>) -> Resultat<()>;
    /// Montre tout de suite ce qui a été écrit.
    fn vider(&self) -> Resultat<()>;
    /// Montre l'erreur telle que Python la verrait, pour chercher sa cause.
    fn montrer_trace(&self, erreur: &Erreur);
    fn ecrire(&self, texte: &str) -> Resultat<()>;
    fn demander(&self, question: &str) -> Resultat<String>;
    fn importer(&self, module: &str) -> Resultat<Valeur>;
    fn depuis(&self, module: &str, nom: &str) -> Resultat<Valeur>;
    fn appeler(&self, f: &Valeur, positions: &[Valeur], nommes: &[Nommee]) -> Resultat<Valeur>;
    fn methode(
        &self,
        objet: &Valeur,
        nom: &str,
        positions: &[Valeur],
        nommes: &[Nommee],
    ) -> Resultat<Valeur>;
    fn attribut(&self, objet: &Valeur, nom: &str) -> Resultat<Valeur>;
    /// `None` supprime l'attribut.
    fn changer_attribut(&self, objet: &Valeur, nom: &str, valeur: Option<&Valeur>) -> Resultat<()>;
    fn element(&self, objet: &Valeur, rang: &Valeur) -> Resultat<Valeur>;
    /// `None` retire l'élément.
    fn changer_element(
        &self,
        objet: &Valeur,
        rang: &Valeur,
        valeur: Option<&Valeur>,
    ) -> Resultat<()>;
    fn binaire(&self, op: OpBinaire, a: &Valeur, b: &Valeur, en_place: bool) -> Resultat<Valeur>;
    fn unaire(&self, op: OpUnaire, a: &Valeur) -> Resultat<Valeur>;
    fn comparer(&self, op: OpComparaison, a: &Valeur, b: &Valeur) -> Resultat<Valeur>;
    /// Vrai pour un objet d'une classe écrite en Feron : copier ses attributs
    /// suffit pour pouvoir le remettre comme avant.
    fn copiable(&self, v: &Valeur) -> Resultat<bool>;
    fn vrai(&self, v: &Valeur) -> Resultat<bool>;
    /// Comment écrire l'objet. `texte` demande la forme destinée au lecteur
    /// plutôt que celle d'un élément de liste.
    fn forme(&self, v: &Valeur, texte: bool) -> Resultat<Forme>;
    fn format(&self, v: &Valeur, format: &str) -> Resultat<String>;
    /// Version Python d'une fonction fournie par Feron.
    fn interne(&self, f: Interne, positions: &[Valeur], nommes: &[Nommee]) -> Resultat<Valeur>;
    fn iterer(&self, v: &Valeur) -> Resultat<Valeur>;
    fn suivant(&self, iterateur: &Valeur) -> Resultat<Option<Valeur>>;
    fn parent(&self, classe: &Valeur, objet: &Valeur) -> Resultat<Valeur>;
    fn creer_classe(
        &self,
        nom: &str,
        bases: &[Valeur],
        nommes: &[Nommee],
        membres: &Table,
        annotations: &[Nommee],
    ) -> Resultat<Valeur>;
    /// Erreur correspondant à une exception Python donnée à `échouer`.
    fn lever(&self, v: &Valeur) -> Box<Erreur>;
    fn correspond(&self, erreur: &Erreur, types: &Valeur) -> Resultat<bool>;
    fn entrer(&self, v: &Valeur) -> Resultat<Valeur>;
    /// Vrai si l'objet absorbe l'erreur.
    fn sortir(&self, v: &Valeur, erreur: Option<&Erreur>) -> Resultat<bool>;
    /// Laisse passer les autres fils et vérifie Ctrl+C.
    fn respirer(&self) -> Resultat<()>;
    /// Adresse sous laquelle la pile du fil en cours est presque épuisée.
    fn plancher(&self) -> usize;
    /// Exécute `travail` avec une nouvelle pile.
    fn relayer(&self, travail: &mut dyn FnMut());
}

/// Fichier `.fe` et ses variables.
pub struct Module {
    pub nom: Rc<str>,
    pub globales: RefCell<Globales>,
    pub monde: Weak<Monde>,
}

pub struct Monde {
    pub(crate) sortie: RefCell<Box<dyn Write>>,
    pub(crate) entree: RefCell<Option<Clavier>>,
    pub(crate) tours: Cell<u64>,
    /// Remplace `tours` si la mémoire est limitée : `tours` reste alors à zéro,
    /// ce qui fait consulter le monde à chaque tour au lieu d'un sur 1024.
    pub(crate) reserve: Cell<u64>,
    pub(crate) memoire: Option<Borne>,
    pub racine: Option<PathBuf>,
    pub pont: Option<Rc<dyn Pont>>,
    pub(crate) arguments: Vec<String>,
    pub(crate) bureau: Option<Rc<dyn Bureau>>,
    pub(crate) horloge: Horloge,
    pub(crate) fuseaux: Fuseaux,
    pub(crate) isole: bool,
    pub(crate) seul: bool,
    pub(crate) langages_permis: bool,
    /// Langages déjà lancés par ce programme.
    pub(crate) langages: RefCell<HashMap<Langage, Rc<Hote>>>,
    pub(crate) protection: Option<&'static dyn Protection>,
    /// Connexions gardées ouvertes d'une demande à l'autre.
    pub(crate) connexions: RefCell<Vec<Connexion>>,
    /// Ports ouverts par le programme.
    pub(crate) ecoutes: RefCell<HashMap<u16, Ecoute>>,
    /// Présent si ce monde est celui d'une tâche de `parallèle`.
    pub(crate) tache: Option<Tache>,
    /// Variables que cette tâche n'a pas reçues, par module et par nom, et
    /// pourquoi.
    pub(crate) absentes: RefCell<HashMap<(String, String), String>>,
    /// Faux si `FERON_CONTRATS=0` : `exige` et `garantit` sont ignorés.
    pub(crate) contrats: bool,
    /// Vrai si `FERON_TYPES=1`, ce que fait `feron --types` : les types des
    /// fonctions et des variables sont vérifiés pendant l'exécution.
    pub(crate) types: bool,
    /// Vrai si `feron suivre` a lancé ce programme.
    pub(crate) suivre: bool,
    /// Vrai pendant qu'un fichier modifié est relu.
    pub(crate) recharge: Cell<bool>,
    pub(crate) versions: RefCell<HashMap<PathBuf, Version>>,
    pub(crate) principal: RefCell<Weak<Module>>,
    /// Présent avec `feron profiler`.
    pub(crate) profil: Option<RefCell<Profil>>,
    /// Présent si `feron deboguer` a lancé ce programme.
    pub(crate) debogueur: Option<Rc<Debogueur>>,
    /// État du tirage au hasard, choisi au premier tirage.
    pub(crate) hasard: Cell<Option<u64>>,
    /// Vrai pendant une question posée par `pourquoi`.
    pub(crate) question: Cell<bool>,
    /// Contenus à remettre si un bloc `tout ou rien` en cours échoue.
    pub(crate) sauvegardes: RefCell<Vec<Sauvegarde>>,
    /// Les mêmes blocs, et ce qu'ils engagent hors de la mémoire.
    pub(crate) blocs: RefCell<Vec<Ouvert>>,
    /// Nombre de ces blocs.
    pub(crate) niveau: Cell<usize>,
    /// Vrai si un bloc est ouvert ou si une formule est gardée : modifier une
    /// collection demande alors plus qu'une écriture.
    pub(crate) attention: Cell<bool>,
    surveille: Cell<bool>,
    /// Faux si `FERON_FORMULES=0` : chaque lecture refait la formule, ce qui
    /// sert à mesurer ce que la mémoire apporte.
    pub(crate) formules_gardees: Cell<bool>,
    pub(crate) surveillance: Surveillance,
    /// Vrai dès qu'une fonction a employé `modifie` : les variables d'un module
    /// peuvent changer hors de son propre code.
    pub(crate) emprunts: Cell<bool>,
    /// Vrai si un programme emploie `pourquoi`.
    pub(crate) observer: Cell<bool>,
    pub(crate) histoires: RefCell<Histoires>,
    /// Valeurs par où un cercle peut passer.
    pub(crate) suspects: RefCell<Suspects>,
    pub(crate) modules: RefCell<HashMap<String, Rc<Module>>>,
    /// Fichier du programme : il ne s'importe pas lui-même.
    pub(crate) programme: OnceCell<PathBuf>,
    fournies: Vec<Nommee>,
}

/// Classes d'erreurs fournies, à donner à `sauf` et à `échouer`.
const ERREURS: [(&str, Option<Genre>); 13] = [
    ("Erreur", None),
    ("ErreurType", Some(Genre::Type)),
    ("ErreurNom", Some(Genre::Nom)),
    ("ErreurCalcul", Some(Genre::Calcul)),
    ("ErreurAccès", Some(Genre::Acces)),
    ("ErreurAttribut", Some(Genre::Attribut)),
    ("ErreurImport", Some(Genre::Import)),
    ("ErreurFichier", Some(Genre::Fichier)),
    ("ErreurValeur", Some(Genre::Valeur)),
    ("ErreurLimite", Some(Genre::Limite)),
    ("ErreurPython", Some(Genre::Python)),
    ("ErreurLangage", Some(Genre::Langage)),
    ("ErreurContrat", Some(Genre::Contrat)),
];

impl Monde {
    pub fn nouveau(contexte: Contexte) -> Rc<Self> {
        let profil = actif("FERON_PROFIL").then(|| RefCell::new(Profil::nouveau()));
        Self::creer(contexte, None, Debogueur::ouvrir(), profil)
    }

    /// Monde d'une tâche. Le pas à pas et le profil suivent le programme
    /// principal seulement.
    pub(crate) fn de_tache(contexte: Contexte, tache: Tache) -> Rc<Self> {
        Self::creer(contexte, Some(tache), None, None)
    }

    fn creer(
        contexte: Contexte,
        tache: Option<Tache>,
        debogueur: Option<Rc<Debogueur>>,
        profil: Option<RefCell<Profil>>,
    ) -> Rc<Self> {
        let mut fournies: Vec<Nommee> = Interne::TOUTES
            .into_iter()
            .filter(|i| !i.nom().contains('.'))
            .map(|i| (i.nom().into(), Valeur::Interne(i)))
            .collect();
        // La division des nombres exacts sert partout, comme `arrondir`.
        let diviser = Valeur::Interne(Interne::DiviserExact);
        fournies.push(("diviser".into(), diviser));
        let mut base: Vec<Rc<Classe>> = Vec::new();
        for (nom, genre) in ERREURS {
            let classe = Rc::new(Classe {
                taille: Default::default(),
                nom: nom.into(),
                bases: base.clone(),
                ancetres: base.clone(),
                membres: RefCell::default(),
                annotations: Vec::new(),
                genre: Some(genre.unwrap_or(Genre::Programme)),
                fournie: true,
                modele: None,
                ailleurs: OnceCell::new(),
            });
            if base.is_empty() {
                base.push(classe.clone());
            }
            fournies.push((nom.into(), Valeur::Classe(classe)));
        }
        Rc::new(Self {
            sortie: RefCell::new(contexte.sortie),
            entree: RefCell::new(contexte.entree),
            tours: Cell::new(match contexte.memoire {
                Some(_) => 0,
                None => contexte.tours_max,
            }),
            reserve: Cell::new(contexte.tours_max),
            memoire: contexte.memoire,
            racine: contexte.racine,
            pont: contexte.pont,
            horloge: contexte.horloge,
            arguments: contexte.arguments,
            bureau: contexte.bureau,
            isole: contexte.isole,
            seul: contexte.seul,
            langages_permis: contexte.langages,
            langages: RefCell::default(),
            protection: contexte.protection,
            fuseaux: contexte.fuseaux,
            connexions: RefCell::default(),
            ecoutes: RefCell::default(),
            tache,
            absentes: RefCell::default(),
            suivre: actif("FERON_SUIVRE"),
            recharge: Cell::new(false),
            versions: RefCell::default(),
            principal: RefCell::default(),
            profil,
            types: actif("FERON_TYPES"),
            contrats: std::env::var_os("FERON_CONTRATS").is_none_or(|v| v != "0"),
            hasard: Cell::new(contexte.graine),
            question: Cell::new(false),
            sauvegardes: RefCell::default(),
            blocs: RefCell::default(),
            niveau: Cell::new(0),
            attention: Cell::new(false),
            surveille: Cell::new(false),
            formules_gardees: Cell::new(
                std::env::var_os("FERON_FORMULES").is_none_or(|v| v != "0"),
            ),
            surveillance: Surveillance::default(),
            emprunts: Cell::new(false),
            // Le pas à pas emploie les crochets de `pourquoi`.
            observer: Cell::new(debogueur.is_some()),
            debogueur,
            histoires: RefCell::default(),
            suspects: RefCell::default(),
            modules: RefCell::default(),
            programme: OnceCell::new(),
            fournies,
        })
    }

    /// Une formule est gardée : les collections préviennent désormais.
    pub(crate) fn surveiller(&self) {
        self.surveille.set(true);
        self.attention.set(true);
    }

    /// Commence à compter les modifications des collections. Rend de quoi
    /// revenir à l'état d'avant.
    pub(crate) fn ecouter(&self) -> (bool, u64) {
        let avant = self.attention.replace(true);
        (avant, self.surveillance.epoque())
    }

    /// Vrai si aucune collection n'a changé depuis.
    pub(crate) fn fin_d_ecoute(&self, (avant, epoque): (bool, u64)) -> bool {
        self.attention.set(avant || self.surveille.get());
        epoque == self.surveillance.epoque()
    }

    /// Ouvre ou ferme un bloc `tout ou rien`.
    pub(crate) fn changer_niveau(&self, niveau: usize) {
        self.niveau.set(niveau);
        self.attention.set(niveau > 0 || self.surveille.get());
    }

    fn compteur(&self) -> &Cell<u64> {
        match self.memoire {
            Some(_) => &self.reserve,
            None => &self.tours,
        }
    }

    /// Tours de boucle et appels encore permis.
    pub(crate) fn tours_restants(&self) -> u64 {
        self.compteur().get()
    }

    pub(crate) fn permettre_tours(&self, tours: u64) {
        self.compteur().set(tours);
    }

    /// Classe d'erreur que Feron fournit sous ce nom.
    pub(crate) fn fournie(&self, nom: &str) -> Option<Valeur> {
        let trouvee = self.fournies.iter().find(|(n, _)| &**n == nom);
        trouvee.map(|(_, v)| v.clone())
    }

    /// Objet que reçoit `sauf ... comme e` pour une erreur de Feron.
    pub(crate) fn erreur_en_objet(&self, erreur: &Erreur) -> Valeur {
        let classes = self.fournies.iter().filter_map(|(_, v)| match v {
            Valeur::Classe(c) => Some(c),
            _ => None,
        });
        // « Erreur » vient en premier et sert à tout ce qui n'a pas de classe.
        let mut choisie = None;
        for classe in classes {
            if choisie.is_none() || classe.genre == Some(erreur.genre) {
                choisie = Some(classe.clone());
            }
        }
        let message = Valeur::texte(erreur.message.as_str());
        let Some(classe) = choisie else {
            return message;
        };
        Valeur::Objet(Rc::new(Objet {
            classe,
            attributs: RefCell::new(Table(vec![("args".into(), Valeur::tuple(vec![message]))])),
            ailleurs: OnceCell::new(),
        }))
    }

    /// Crée un objet, que le ramasseur de cycles suivra.
    pub(crate) fn objet(&self, classe: &Rc<Classe>, attributs: Table) -> Valeur {
        let objet = Rc::new(Objet {
            classe: classe.clone(),
            attributs: RefCell::new(attributs),
            ailleurs: OnceCell::new(),
        });
        self.suspects.borrow_mut().objet(&objet);
        Valeur::Objet(objet)
    }

    pub fn module(self: &Rc<Self>, nom: &str) -> Rc<Module> {
        let mut globales = Globales::nouvelles(&self.fournies);
        // Des bibliothèques attendent ce nom, comme Flask(__name__).
        globales.ranger(&"__name__".into(), Some(Valeur::texte(nom)));
        Rc::new(Module {
            nom: nom.into(),
            globales: RefCell::new(globales),
            monde: Rc::downgrade(self),
        })
    }
}

/// Vrai si l'option d'environnement vaut 1.
fn actif(option: &str) -> bool {
    std::env::var_os(option).is_some_and(|v| v == "1")
}

/// Extension des fichiers Feron, puis celle d'avant la version 0.5, toujours
/// lue. Si les deux fichiers existent, le premier l'emporte.
pub const EXTENSIONS: [&str; 2] = ["fe", "feron"];

pub fn est_un_programme(chemin: &Path) -> bool {
    let extension = chemin.extension().and_then(|x| x.to_str());
    extension.is_some_and(|x| EXTENSIONS.contains(&x))
}

/// Fichier d'un module écrit en Feron. Un dossier qui contient des fichiers
/// Feron est un module ; son `__init__.fe` est facultatif.
pub fn chercher(racine: &Path, chemin: &str) -> Option<Option<PathBuf>> {
    let base = chemin
        .split('.')
        .fold(racine.to_path_buf(), |p, m| p.join(m));
    let debut = base.join("__init__");
    for nom in [&base, &debut] {
        for extension in EXTENSIONS {
            let fichier = nom.with_extension(extension);
            if fichier.is_file() {
                return Some(Some(fichier));
            }
        }
    }
    let contient = std::fs::read_dir(&base)
        .ok()?
        .flatten()
        .any(|entree| est_un_programme(&entree.path()));
    contient.then_some(None)
}

/// Liste des paquets d'un projet, et dossier où ils sont installés.
pub const LISTE_DES_PAQUETS: &str = "paquets.txt";
pub const PAQUETS: &str = "paquets";

/// Dossier des paquets du projet qui contient `racine`.
pub fn dossier_des_paquets(racine: &Path) -> Option<PathBuf> {
    let racine = match racine.as_os_str().is_empty() {
        true => Path::new("."),
        false => racine,
    };
    let absolue = std::path::absolute(racine).ok()?;
    let projet = absolue
        .ancestors()
        .find(|d| d.join(LISTE_DES_PAQUETS).is_file())?;
    Some(projet.join(PAQUETS))
}

/// Cherche un module à côté du programme, puis dans les paquets du projet,
/// puis parmi ceux que Feron fournit.
pub fn trouver(
    racine: Option<&Path>,
    programme: Option<&Path>,
    chemin: &str,
) -> Option<Option<PathBuf>> {
    if let Some(racine) = racine {
        // Le programme ne s'importe pas lui-même.
        let local = chercher(racine, chemin);
        if let Some(fichier) = local.filter(|f| f.is_none() || f.as_deref() != programme) {
            return Some(fichier);
        }
        if let Some(fichier) = dossier_des_paquets(racine).and_then(|d| chercher(&d, chemin)) {
            return Some(fichier);
        }
        // Un fichier Python du projet garde son nom.
        if racine.join(chemin).with_extension("py").is_file() {
            return None;
        }
    }
    fournis::chemin(chemin).map(Some)
}

/// Dossier où un fichier de tests cherche ses modules : celui du projet s'il
/// est rangé dans `tests`, sinon le sien.
pub fn racine_des_tests(fichier: &Path) -> &Path {
    let dossier = fichier.parent().unwrap_or(Path::new(""));
    match dossier.parent() {
        Some(projet) if dossier.file_name().is_some_and(|n| n == "tests") => projet,
        _ => dossier,
    }
}

/// Vrai si le programme, ou un module Feron qu'il importe, se sert de Python.
pub fn a_besoin_de_python(source: &str, racine: Option<&Path>, programme: Option<&Path>) -> bool {
    besoin(source, racine, programme, &mut HashSet::new())
}

fn besoin(
    source: &str,
    racine: Option<&Path>,
    programme: Option<&Path>,
    vus: &mut HashSet<PathBuf>,
) -> bool {
    let Ok(jetons) = decouper(source) else {
        return false;
    };
    // Avec une bibliothèque JavaScript, c'est elle que « attendre » attend.
    let mut attend = false;
    let mut modules: Vec<String> = Vec::new();
    let mut probables: Vec<String> = Vec::new();
    let mut i = 0;
    while let Some(jeton) = jetons.get(i) {
        i += 1;
        // `porte.ouvrir()` est une méthode du programme.
        let apres_point = i > 1 && jetons[i - 2].genre == TypeJeton::Symbole(".");
        match &jeton.genre {
            TypeJeton::Nom(_) if apres_point => {}
            TypeJeton::Nom(nom) if matches!(nom.as_str(), "asynchrone" | "ouvrir") => return true,
            TypeJeton::Nom(nom) if nom == "attendre" => attend = true,
            TypeJeton::Mot(m @ (MotCle::Importer | MotCle::Depuis)) => loop {
                let mut chemin = String::new();
                while let Some(jeton) = jetons.get(i) {
                    match &jeton.genre {
                        TypeJeton::Nom(nom) => chemin.push_str(nom),
                        TypeJeton::Symbole(".") if !chemin.is_empty() => chemin.push('.'),
                        TypeJeton::Symbole(".") => {}
                        _ => break,
                    }
                    i += 1;
                }
                // `a.b.c` exécute d'abord `a`, puis `a.b`.
                let points = chemin.match_indices('.').map(|(rang, _)| rang);
                probables.extend(points.map(|rang| chemin[..rang].to_string()));
                modules.push(chemin.clone());
                // `importer nom depuis module` : les noms viennent d'abord.
                if *m == MotCle::Importer {
                    let ligne = jetons[i..].iter().take_while(|j| {
                        !matches!(j.genre, TypeJeton::NouvelleLigne | TypeJeton::Fin)
                    });
                    let place = ligne
                        .enumerate()
                        .find(|(_, j)| j.genre == TypeJeton::Mot(MotCle::Depuis));
                    if let Some((rang, _)) = place {
                        modules.pop();
                        let noms: Vec<&str> = std::iter::once(chemin.as_str())
                            .chain(jetons[i..i + rang].iter().filter_map(|j| match &j.genre {
                                TypeJeton::Nom(nom) => Some(nom.as_str()),
                                _ => None,
                            }))
                            .collect();
                        let module: String = jetons[i + rang + 1..]
                            .iter()
                            .map_while(|j| match &j.genre {
                                TypeJeton::Nom(nom) => Some(nom.as_str()),
                                TypeJeton::Symbole(".") => Some("."),
                                _ => None,
                            })
                            .collect();
                        let points = module.match_indices('.').map(|(rang, _)| rang);
                        probables.extend(points.map(|rang| module[..rang].to_string()));
                        probables.extend(noms.iter().map(|nom| format!("{module}.{nom}")));
                        modules.push(module);
                        i += rang + 1;
                        break;
                    }
                }
                if *m == MotCle::Depuis {
                    // Ce qui suit « importer » est un module du dossier, ou un
                    // nom de ce module.
                    i += 1;
                    if matches!(jetons.get(i), Some(j) if j.genre == TypeJeton::Symbole("(")) {
                        i += 1;
                    }
                    while let Some(TypeJeton::Nom(nom)) = jetons.get(i).map(|j| &j.genre) {
                        probables.push(format!("{chemin}.{nom}"));
                        i += 1;
                        if matches!(jetons.get(i), Some(j) if j.genre == TypeJeton::Mot(MotCle::Comme))
                        {
                            i += 2;
                        }
                        if matches!(jetons.get(i), Some(j) if j.genre == TypeJeton::Symbole(",")) {
                            i += 1;
                        }
                    }
                    break;
                }
                if matches!(jetons.get(i), Some(j) if j.genre == TypeJeton::Mot(MotCle::Comme)) {
                    i += 2;
                }
                if !matches!(jetons.get(i), Some(j) if j.genre == TypeJeton::Symbole(",")) {
                    break;
                }
                i += 1;
            },
            _ => {}
        }
    }
    probables.retain(|module| trouver(racine, programme, module).is_some());
    let etranger = |module: &String| {
        trouver(racine, programme, module).is_none() && Langage::du_module(module, racine).is_some()
    };
    if attend && !modules.iter().any(etranger) {
        return true;
    }
    modules
        .iter()
        .chain(&probables)
        .any(|module| match trouver(racine, programme, module) {
            None => Langage::du_module(module, racine).is_none(),
            Some(None) => false,
            Some(Some(fichier)) if fournis::module(&fichier).is_some() => false,
            Some(Some(fichier)) => {
                vus.insert(fichier.clone())
                    && std::fs::read_to_string(&fichier)
                        .is_ok_and(|texte| besoin(&texte, racine, programme, vus))
            }
        })
}

#[cfg(test)]
mod tests {
    use super::a_besoin_de_python;

    #[test]
    fn python_se_devine_a_travers_les_modules() {
        let ici = std::env::temp_dir().join(format!("feron-besoin-{}", std::process::id()));
        std::fs::create_dir_all(ici.join("avec")).unwrap();
        std::fs::create_dir_all(ici.join("sans")).unwrap();
        for (nom, texte) in [
            ("avec/__init__.fe", "importer sqlite3\n"),
            ("avec/calme.fe", "x = 1\n"),
            ("sans/calme.fe", "x = 1\n"),
            ("sans/bas.fe", "importer sqlite3\n"),
        ] {
            std::fs::write(ici.join(nom), texte).unwrap();
        }
        for (source, attendu) in [
            ("depuis sans importer calme", false),
            ("importer calme depuis sans", false),
            ("importer calme, bas comme b depuis sans\nx = 1", true),
            ("importer pi depuis maths", false),
            ("depuis sans importer calme, bas", true),
            ("depuis sans importer (calme comme c,\n    bas)", true),
            ("depuis sans.calme importer x", false),
            ("depuis sans.calme importer x\nimporter sans.bas", true),
            // Le début du dossier s'exécute avant le module.
            ("importer avec.calme", true),
            ("importer maths\ndepuis maths importer pi", false),
        ] {
            assert_eq!(
                a_besoin_de_python(source, Some(&ici), None),
                attendu,
                "{source}"
            );
        }
        std::fs::remove_dir_all(ici).unwrap();
    }
}
