//! Ce qui entoure un programme : écran, clavier, modules et bibliothèques
//! Python.

use crate::ast::{OpBinaire, OpComparaison, OpUnaire};
use crate::erreurs::{Erreur, Genre};
use crate::internes::Interne;
use crate::lexer::{decouper, MotCle, TypeJeton};
use crate::portee::Globales;
use crate::valeurs::{Classe, Forme, Objet, Resultat, Table, Valeur};
use std::cell::{Cell, OnceCell, RefCell};
use std::collections::{HashMap, HashSet};
use std::io::{self, BufRead, Read, Write};
use std::path::{Path, PathBuf};
use std::rc::{Rc, Weak};

/// Lit une ligne de réponse ; une réponse vide signale la fin.
pub type Clavier = Box<dyn FnMut() -> io::Result<Vec<u8>>>;

/// Ce que le programme peut utiliser du monde extérieur.
pub struct Contexte {
    pub sortie: Box<dyn Write>,
    /// Source des réponses à `demander` ; `None` s'il n'y a pas de clavier.
    pub entree: Option<Clavier>,
    /// Nombre de tours de boucle et d'appels avant un arrêt forcé.
    pub tours_max: u64,
    /// Dossier où chercher les modules écrits en Feron.
    pub racine: Option<PathBuf>,
    /// Accès aux bibliothèques Python.
    pub pont: Option<Rc<dyn Pont>>,
}

impl Contexte {
    /// Un contexte sans clavier, sans module ni limite de durée.
    pub fn nouveau(sortie: impl Write + 'static) -> Self {
        Self {
            sortie: Box::new(sortie),
            entree: None,
            tours_max: u64::MAX,
            racine: None,
            pont: None,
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

/// Fichier `.feron` et ses variables.
pub struct Module {
    pub nom: Rc<str>,
    pub globales: RefCell<Globales>,
    pub monde: Weak<Monde>,
}

pub struct Monde {
    pub(crate) sortie: RefCell<Box<dyn Write>>,
    pub(crate) entree: RefCell<Option<Clavier>>,
    pub(crate) tours: Cell<u64>,
    pub racine: Option<PathBuf>,
    pub pont: Option<Rc<dyn Pont>>,
    pub(crate) modules: RefCell<HashMap<String, Rc<Module>>>,
    /// Fichier du programme : il ne s'importe pas lui-même.
    pub(crate) programme: OnceCell<PathBuf>,
    fournies: Vec<Nommee>,
}

/// Classes d'erreurs fournies, à donner à `sauf` et à `échouer`.
const ERREURS: [(&str, Option<Genre>); 11] = [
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
];

impl Monde {
    pub fn nouveau(contexte: Contexte) -> Rc<Self> {
        let mut fournies: Vec<Nommee> = Interne::TOUTES
            .into_iter()
            .map(|i| (i.nom().into(), Valeur::Interne(i)))
            .collect();
        let mut base: Vec<Rc<Classe>> = Vec::new();
        for (nom, genre) in ERREURS {
            let classe = Rc::new(Classe {
                nom: nom.into(),
                bases: base.clone(),
                ancetres: base.clone(),
                membres: RefCell::default(),
                annotations: Vec::new(),
                genre: Some(genre.unwrap_or(Genre::Programme)),
                fournie: true,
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
            tours: Cell::new(contexte.tours_max),
            racine: contexte.racine,
            pont: contexte.pont,
            modules: RefCell::default(),
            programme: OnceCell::new(),
            fournies,
        })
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

/// Fichier d'un module écrit en Feron. Un dossier qui contient des fichiers
/// `.feron` est un module ; son `__init__.feron` est facultatif.
pub fn chercher(racine: &Path, chemin: &str) -> Option<Option<PathBuf>> {
    let base = chemin
        .split('.')
        .fold(racine.to_path_buf(), |p, m| p.join(m));
    let fichier = base.with_extension("feron");
    if fichier.is_file() {
        return Some(Some(fichier));
    }
    let debut = base.join("__init__.feron");
    if debut.is_file() {
        return Some(Some(debut));
    }
    let contient = std::fs::read_dir(&base)
        .ok()?
        .flatten()
        .any(|entree| entree.path().extension().is_some_and(|x| x == "feron"));
    contient.then_some(None)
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
    let mut modules: Vec<String> = Vec::new();
    let mut i = 0;
    while let Some(jeton) = jetons.get(i) {
        i += 1;
        // `porte.ouvrir()` est une méthode du programme.
        let apres_point = i > 1 && jetons[i - 2].genre == TypeJeton::Symbole(".");
        match &jeton.genre {
            TypeJeton::Nom(_) if apres_point => {}
            TypeJeton::Nom(nom) if matches!(nom.as_str(), "attendre" | "asynchrone" | "ouvrir") => {
                return true
            }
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
                modules.push(chemin);
                if *m == MotCle::Depuis {
                    // Ce qui suit « importer » n'est pas un module.
                    i += 1;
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
    modules.iter().any(|module| {
        let trouve = racine.and_then(|r| chercher(r, module));
        match trouve {
            None => true,
            Some(None) => false,
            // Le programme lui-même : le nom désigne donc un module Python.
            Some(Some(fichier)) if Some(fichier.as_path()) == programme => true,
            Some(Some(fichier)) => {
                vus.insert(fichier.clone())
                    && std::fs::read_to_string(&fichier)
                        .is_ok_and(|texte| besoin(&texte, racine, programme, vus))
            }
        }
    })
}
