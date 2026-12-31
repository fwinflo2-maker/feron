//! `feron verifier` : cherche les erreurs d'un projet sans l'exécuter.
//!
//! Seul ce qui est certain est signalé. Un nom qui peut recevoir sa valeur
//! ailleurs, une fonction définie deux fois ou un objet Python ne donnent
//! aucun message : une fausse alerte ferait perdre confiance dans les autres.

use crate::ast::{
    Action, Adresse, Argument, Arguments, Bloc, Choix, Cible, Contrat, Definition,
    DefinitionClasse, Expression, GenreMembre, Morceau, NatureClasse, Noeud, Place, Sorte, Source,
    Variable,
};
use crate::commande::{lire, signaler, ECHEC, SUCCES};
use crate::erreurs::{Erreur, Etendue, Genre};
use crate::eval::nom_inconnu;
use crate::fournis;
use crate::internes::{mauvais_nombre, proche, Interne};
use crate::langages::Langage;
use crate::monde::{
    chercher, dossier_des_paquets, est_un_programme, racine_des_tests, Contexte, Monde,
    LISTE_DES_PAQUETS, PAQUETS,
};
use crate::parser::nom_affiche;
use crate::portee::resoudre;
use crate::types::Types;
use crate::veille::{avertir, rend_des_objets, Veille};
use std::collections::{BTreeSet, HashMap, HashSet, VecDeque};
use std::io;
use std::path::{Path, PathBuf};
use std::rc::Rc;

/// Parmi ces modules, ceux que Python sait trouver ; `None` sans Python.
pub type ModulesPython<'a> = &'a dyn Fn(&BTreeSet<String>) -> Option<HashSet<String>>;

/// Ce qu'il faut vérifier, et comment.
#[derive(Default)]
pub struct Reglages {
    /// Compare aussi les types écrits et les valeurs connues d'avance.
    pub types: bool,
    /// Textes à lire à la place des fichiers : ceux qu'un éditeur n'a pas
    /// encore enregistrés.
    pub textes: HashMap<PathBuf, String>,
}

/// Ce que la vérification a trouvé.
#[derive(Default)]
pub struct Bilan {
    /// Les mêmes erreurs, par fichier, avant leur mise en forme.
    pub details: Vec<(PathBuf, Vec<Erreur>)>,
    /// Et les mêmes avertissements.
    pub conseils: Vec<(PathBuf, Vec<Erreur>)>,
    /// Erreurs mises en forme, dans l'ordre des fichiers et des lignes.
    pub erreurs: Vec<String>,
    /// Ce qui s'exécute, mais ne fait sans doute pas ce qui est voulu.
    pub avertissements: Vec<String>,
    pub fichiers: usize,
    pub fichiers_fautifs: usize,
    /// Modules Python non cherchés : Python manque, ou c'est celui du projet.
    pub ignores: Vec<String>,
}

/// Vérifie un fichier ou un dossier et écrit le résultat.
pub fn commander(chemin: &str, types: bool, python: ModulesPython) -> i32 {
    let reglages = Reglages {
        types,
        ..Reglages::default()
    };
    let bilan = match verifier_avec(Path::new(chemin), &reglages, python) {
        Ok(bilan) => bilan,
        Err(message) => return signaler(&message),
    };
    for texte in bilan.erreurs.iter().chain(&bilan.avertissements) {
        signaler(&format!("{texte}\n"));
    }
    if !bilan.ignores.is_empty() {
        signaler(&format!(
            "Ces modules n'ont pas été cherchés, faute d'un Python sûr à lancer : {}",
            bilan.ignores.join(", ")
        ));
    }
    let compter = |n: usize, nom: &str| format!("{n} {nom}{}", if n > 1 { "s" } else { "" });
    let verifies = match bilan.fichiers {
        1 => "1 fichier vérifié".to_string(),
        n => format!("{n} fichiers vérifiés"),
    };
    if !bilan.erreurs.is_empty() {
        return signaler(&format!(
            "{} dans {} ({verifies})",
            compter(bilan.erreurs.len(), "erreur"),
            compter(bilan.fichiers_fautifs, "fichier"),
        ));
    }
    // Un avertissement n'empêche rien : la vérification réussit.
    let resume = match bilan.avertissements.len() {
        0 => format!("{verifies}, aucune erreur trouvée"),
        n => format!("{verifies}, aucune erreur, {}", compter(n, "avertissement")),
    };
    match io::Write::write_all(&mut io::stdout(), format!("{resume}\n").as_bytes()) {
        Ok(()) => SUCCES,
        Err(_) => ECHEC,
    }
}

/// Cherche les erreurs de `chemin`, et des modules Feron qu'il importe.
pub fn verifier(chemin: &Path, python: ModulesPython) -> Result<Bilan, String> {
    verifier_avec(chemin, &Reglages::default(), python)
}

pub fn verifier_avec(
    chemin: &Path,
    reglages: &Reglages,
    python: ModulesPython,
) -> Result<Bilan, String> {
    let nom = chemin.display();
    let (racine, a_lire) = if chemin.is_dir() {
        let mut fichiers = Vec::new();
        lister(chemin, &mut fichiers).map_err(|cause| {
            format!("Erreur de fichier : impossible de lire « {nom} » ({cause})")
        })?;
        if fichiers.is_empty() {
            return Err(format!(
                "Erreur de fichier : aucun fichier .fe dans « {nom} »"
            ));
        }
        (chemin.to_path_buf(), fichiers)
    } else {
        // Un nom seul désigne un fichier du dossier en cours.
        let dossier = match chemin.parent() {
            Some(d) if !d.as_os_str().is_empty() => d.to_path_buf(),
            _ => PathBuf::from("."),
        };
        let fichier = match chemin.file_name() {
            Some(nom) => dossier.join(nom),
            None => chemin.to_path_buf(),
        };
        // Les tests importent les modules du projet, un dossier plus haut.
        let racine = match racine_des_tests(&fichier) {
            projet if projet != dossier && !projet.as_os_str().is_empty() => projet.to_path_buf(),
            _ => dossier,
        };
        (racine, vec![fichier])
    };
    let fichiers = charger(&racine, a_lire, &reglages.textes)?;
    let cartes: Vec<Option<Carte>> = fichiers.iter().map(Carte::nouvelle).collect();
    let rangs = fichiers
        .iter()
        .enumerate()
        .map(|(rang, f)| (f.chemin.clone(), rang))
        .collect();
    let mut projet = Projet {
        fichiers: &fichiers,
        cartes,
        rangs,
        types: reglages.types,
        ajouts: HashSet::new(),
    };
    projet.noter_les_ajouts();
    Ok(projet.bilan(python))
}

/// Fichiers `.fe` que désigne un chemin : lui-même, ou ceux du dossier.
pub fn fichiers_de(chemin: &Path) -> Result<Vec<PathBuf>, String> {
    let erreur = |cause: io::Error| {
        let nom = chemin.display();
        format!("Erreur de fichier : impossible de lire « {nom} » ({cause})")
    };
    if !std::fs::metadata(chemin).map_err(erreur)?.is_dir() {
        return Ok(vec![chemin.to_path_buf()]);
    }
    let mut fichiers = Vec::new();
    lister(chemin, &mut fichiers).map_err(erreur)?;
    Ok(fichiers)
}

/// Fichiers `.fe` d'un dossier, sans ceux des outils et des bibliothèques.
fn lister(dossier: &Path, fichiers: &mut Vec<PathBuf>) -> io::Result<()> {
    let mut entrees: Vec<_> = std::fs::read_dir(dossier)?.collect::<Result<_, _>>()?;
    entrees.sort_by_key(std::fs::DirEntry::file_name);
    for entree in entrees {
        let chemin = entree.path();
        let nom = entree.file_name();
        let nom = nom.to_string_lossy();
        if entree.file_type()?.is_dir() {
            let ignore = nom.starts_with('.')
                || matches!(&*nom, "node_modules" | "target" | "__pycache__")
                || (nom == PAQUETS && dossier.join(LISTE_DES_PAQUETS).is_file())
                || chemin.join("pyvenv.cfg").is_file();
            if !ignore {
                lister(&chemin, fichiers)?;
            }
        } else if est_un_programme(&chemin) {
            fichiers.push(chemin);
        }
    }
    Ok(())
}

struct Fichier {
    chemin: PathBuf,
    /// Dossiers où le programme peut chercher ses modules.
    racines: Vec<PathBuf>,
    source: Rc<Source>,
    /// L'arbre, ou l'erreur qui empêche de le lire.
    programme: Result<Bloc, Box<Erreur>>,
    /// Noms fournis à tout programme.
    fournis: HashSet<Rc<str>>,
}

/// Vrai si `apres` est `avant` où une seule variable a changé de nom : chaque
/// nom garde alors la même place en mémoire.
pub fn meme_programme(avant: &str, apres: &str, ancien: &str, nouveau: &str) -> bool {
    let places = |texte: &str| -> Option<Vec<(String, Adresse)>> {
        let textes = HashMap::from([(PathBuf::from("texte.fe"), texte.to_string())]);
        let fichier = Fichier::lire(Path::new(""), "texte.fe".into(), &textes).ok()?;
        let mut places = Vec::new();
        parcourir(fichier.programme.as_ref().ok()?, &mut |vu, _| match vu {
            Vu::Ecrite(v, _) | Vu::Lue(v, _) => places.push((v.nom.to_string(), v.adresse)),
            Vu::Definie(d) => {
                let noms = d.locales.iter().filter(|n| !n.starts_with('·'));
                places.extend(noms.map(|n| (n.to_string(), Adresse::Inconnue)));
            }
            _ => {}
        });
        Some(places)
    };
    let (Some(a), Some(b)) = (places(avant), places(apres)) else {
        return false;
    };
    let memes = |a: &str, b: &str| a == b || a == ancien && b == nouveau;
    // Un nom caché contient celui de l'auteur, et parfois sa colonne :
    // `·attribut·titre`.
    let nombre = |t: &str| t.parse::<usize>().is_ok();
    let caches = |a: &str, b: &str| {
        a.starts_with('·')
            && a.split('·').count() == b.split('·').count()
            && (a.split('·').zip(b.split('·'))).all(|(a, b)| memes(a, b) || nombre(a) && nombre(b))
    };
    a.len() == b.len()
        && a.iter()
            .zip(&b)
            .all(|((nom_a, x), (nom_b, y))| x == y && (memes(nom_a, nom_b) || caches(nom_a, nom_b)))
}

/// Où se trouve un module.
enum Lieu {
    /// Écrit en Feron ; un dossier peut ne pas avoir de fichier.
    Feron(Option<PathBuf>),
    /// Écrit en Python, à côté du programme.
    Local,
    Inconnu,
}

impl Fichier {
    fn lire(
        racine: &Path,
        chemin: PathBuf,
        textes: &HashMap<PathBuf, String>,
    ) -> Result<Self, String> {
        let nom = chemin.strip_prefix(".").unwrap_or(&chemin);
        let fourni = fournis::module(&chemin);
        let texte = match fourni.and_then(|_| fournis::lire(&chemin).ok()) {
            Some(octets) => String::from_utf8_lossy(&octets).into_owned(),
            None => match textes.get(&chemin) {
                Some(texte) => texte.clone(),
                None => lire(&nom.to_string_lossy())?,
            },
        };
        let source = Rc::new(Source {
            nom: nom.display().to_string(),
            texte,
        });
        let monde = Monde::nouveau(Contexte::nouveau(io::sink()));
        let module = monde.module("__main__");
        let mut globales = module.globales.borrow_mut();
        let mut fournis: HashSet<Rc<str>> = globales.noms().map(Into::into).collect();
        fournis.insert("__file__".into());
        let natives = fourni.into_iter().flat_map(fournis::natives);
        fournis.extend(natives.map(|(nom, _)| nom.into()));
        let programme = crate::analyser(&source.texte)
            .map(|mut programme| {
                resoudre(&mut programme, &source, &mut globales);
                programme
            })
            .map_err(Box::new);
        // Le programme principal d'un projet peut être dans un sous-dossier.
        let mut racines: Vec<PathBuf> = chemin
            .ancestors()
            .skip(1)
            .take_while(|d| d.starts_with(racine))
            .map(Path::to_path_buf)
            .collect();
        racines.reverse();
        Ok(Self {
            racines,
            chemin,
            source,
            programme,
            fournis,
        })
    }

    fn situer(&self, module: &str) -> Lieu {
        for racine in &self.racines {
            match chercher(racine, module) {
                // Un fichier ne s'importe pas lui-même.
                Some(Some(fichier)) if fichier == self.chemin => {}
                Some(fichier) => return Lieu::Feron(fichier),
                None => {}
            }
        }
        // Un paquet du projet cherche aussi ses modules dans ce dossier.
        let paquets = self.chemin.parent().and_then(dossier_des_paquets);
        if let Some(fichier) = paquets.and_then(|d| chercher(&d, module)) {
            return Lieu::Feron(fichier);
        }
        let python = self.racines.iter().any(|racine| {
            let base = module
                .split('.')
                .fold(racine.to_path_buf(), |p, m| p.join(m));
            // Un module compilé s'appelle nom.cp313-win_amd64.pyd, par exemple.
            let (Some(dossier), Some(nom)) = (base.parent(), base.file_name()) else {
                return false;
            };
            let debut = format!("{}.", nom.to_string_lossy());
            base.is_dir()
                || std::fs::read_dir(dossier).is_ok_and(|entrees| {
                    entrees.flatten().any(|e| {
                        let nom = e.file_name();
                        let nom = nom.to_string_lossy();
                        nom.starts_with(&debut)
                            && [".py", ".pyd", ".so"].iter().any(|x| nom.ends_with(x))
                    })
                })
        });
        match fournis::chemin(module) {
            _ if python => Lieu::Local,
            Some(fourni) => Lieu::Feron(Some(fourni)),
            None if Langage::de_module(module).is_some() => Lieu::Local,
            None => Lieu::Inconnu,
        }
    }

    /// Modules Feron du dossier où `module` est cherché, pour proposer une
    /// correction.
    fn voisins(&self, module: &str) -> Vec<String> {
        let parent = module.rsplit_once('.').map(|(parent, _)| parent);
        let mut noms = Vec::new();
        for racine in &self.racines {
            let dossier = parent
                .iter()
                .flat_map(|p| p.split('.'))
                .fold(racine.to_path_buf(), |p, m| p.join(m));
            for entree in std::fs::read_dir(dossier).into_iter().flatten().flatten() {
                let chemin = entree.path();
                let Some(nom) = chemin.file_stem().map(|n| n.to_string_lossy()) else {
                    continue;
                };
                let nom = match parent {
                    Some(parent) => format!("{parent}.{nom}"),
                    None => nom.into_owned(),
                };
                if chemin != self.chemin && matches!(self.situer(&nom), Lieu::Feron(_)) {
                    noms.push(nom);
                }
            }
        }
        noms
    }
}

/// Lit les fichiers, puis les modules Feron qu'ils importent.
fn charger(
    racine: &Path,
    a_lire: Vec<PathBuf>,
    textes: &HashMap<PathBuf, String>,
) -> Result<Vec<Fichier>, String> {
    let mut vus: HashSet<PathBuf> = a_lire.iter().cloned().collect();
    let mut a_lire = VecDeque::from(a_lire);
    let mut fichiers = Vec::new();
    while let Some(chemin) = a_lire.pop_front() {
        let fichier = Fichier::lire(racine, chemin, textes)?;
        let mut importes = Vec::new();
        if let Ok(programme) = &fichier.programme {
            parcourir(programme, &mut |vu, _| match vu {
                Vu::Importe(module, _) => importes.push(module.to_string()),
                Vu::ImporteNom(module, nom, _) => {
                    importes.extend([module.to_string(), format!("{module}.{nom}")]);
                }
                _ => {}
            });
        }
        for module in importes {
            // `a.b` exécute aussi `a`.
            let fins = module.match_indices('.').map(|(i, _)| i);
            for fin in fins.chain([module.len()]) {
                if let Lieu::Feron(Some(trouve)) = fichier.situer(&module[..fin]) {
                    if vus.insert(trouve.clone()) {
                        a_lire.push_back(trouve);
                    }
                }
            }
        }
        fichiers.push(fichier);
    }
    Ok(fichiers)
}

/// D'où vient la valeur d'une variable du programme.
#[derive(Clone, Copy)]
enum Origine<'a> {
    Fonction(&'a Definition),
    Classe(&'a DefinitionClasse),
    Module(&'a str),
    /// `depuis module importer nom`
    Depuis(&'a str, &'a str),
    Autre,
}

/// Variables d'un fichier, au niveau du programme.
struct Carte<'a> {
    /// Les valeurs successives, dans l'ordre du texte.
    origines: HashMap<&'a str, Vec<Origine<'a>>>,
    /// Noms qui reçoivent une valeur hors de toute fonction. Une fonction peut
    /// changer une variable avec `modifie`, pas la créer.
    crees: HashSet<&'a str>,
}

impl<'a> Carte<'a> {
    fn nouvelle(fichier: &'a Fichier) -> Option<Self> {
        let programme = fichier.programme.as_ref().ok()?;
        let mut origines: HashMap<&str, Vec<Origine>> = HashMap::new();
        let mut crees = HashSet::new();
        parcourir(programme, &mut |vu, garde| {
            if let Vu::Ecrite(variable, origine) = vu {
                if matches!(variable.adresse, Adresse::Globale(_)) {
                    origines.entry(&*variable.nom).or_default().push(origine);
                    if garde.fonction.is_none() {
                        crees.insert(&*variable.nom);
                    }
                }
            }
        });
        Some(Self { origines, crees })
    }

    /// Origine d'un nom qui n'a jamais qu'une seule valeur.
    fn unique(&self, nom: &str) -> Option<Origine<'a>> {
        match self.origines.get(nom)?.as_slice() {
            [Origine::Module(m), suite @ ..]
                if suite
                    .iter()
                    .all(|o| matches!(o, Origine::Module(autre) if autre == m)) =>
            {
                Some(Origine::Module(m))
            }
            [origine] => Some(*origine),
            _ => None,
        }
    }
}

struct Projet<'a> {
    fichiers: &'a [Fichier],
    /// `None` pour un fichier illisible.
    cartes: Vec<Option<Carte<'a>>>,
    rangs: HashMap<PathBuf, usize>,
    types: bool,
    /// Variables qu'un fichier donne à un autre : `reglages.mode = 1`.
    ajouts: HashSet<(usize, &'a str)>,
}

impl<'a> Projet<'a> {
    fn noter_les_ajouts(&mut self) {
        let mut ajouts = HashSet::new();
        for (rang, fichier) in self.fichiers.iter().enumerate() {
            let Ok(programme) = &fichier.programme else {
                continue;
            };
            parcourir(programme, &mut |vu, _| {
                if let Vu::AttributEcrit(objet, nom) = vu {
                    // Le module peut avoir été importé dans une fonction :
                    // toutes ses origines possibles comptent.
                    for module in self.modules(rang, objet) {
                        ajouts.insert((module, nom));
                    }
                }
            });
        }
        self.ajouts = ajouts;
    }

    /// Fichiers que la variable peut désigner.
    fn modules(&self, rang: usize, objet: &str) -> Vec<usize> {
        let fichier = &self.fichiers[rang];
        let mut trouves = Vec::new();
        let Ok(programme) = &fichier.programme else {
            return trouves;
        };
        parcourir(programme, &mut |vu, _| {
            let module = match vu {
                Vu::Ecrite(v, Origine::Module(m)) if &*v.nom == objet => m.to_string(),
                Vu::Ecrite(v, Origine::Depuis(m, nom)) if &*v.nom == objet => format!("{m}.{nom}"),
                _ => return,
            };
            if let Lieu::Feron(Some(chemin)) = fichier.situer(&module) {
                trouves.extend(self.rangs.get(&chemin));
            }
        });
        trouves
    }

    fn bilan(&self, python: ModulesPython) -> Bilan {
        let mut bilan = Bilan {
            fichiers: self
                .fichiers
                .iter()
                .filter(|f| fournis::module(&f.chemin).is_none())
                .count(),
            ..Bilan::default()
        };
        // Python n'est lancé qu'une fois, pour tous les modules à la fois.
        let mut inconnus = BTreeSet::new();
        for fichier in self.fichiers {
            self.imports(fichier, &mut |module, _, certain| {
                if !certain {
                    inconnus.insert(premier(module).to_string());
                }
            });
        }
        let trouves = if inconnus.is_empty() {
            Some(HashSet::new())
        } else {
            python(&inconnus)
        };
        if trouves.is_none() {
            bilan.ignores = inconnus.iter().cloned().collect();
        }
        for (rang, fichier) in self.fichiers.iter().enumerate() {
            let mut erreurs = Vec::new();
            if let Err(erreur) = &fichier.programme {
                erreurs.push((**erreur).clone());
            }
            self.imports(fichier, &mut |module, e, certain| {
                let absent = certain
                    || trouves
                        .as_ref()
                        .is_some_and(|t| !t.contains(premier(module)));
                if absent {
                    erreurs.push(introuvable(fichier, module, certain, e));
                }
            });
            self.noms(rang, &mut erreurs);
            self.classes(rang, &mut erreurs);
            if self.types {
                self.types(rang, &mut erreurs);
            }
            let mut conseils = self.veiller(rang, &mut erreurs);
            erreurs.sort_by_key(|e| (e.etendue.ligne, e.etendue.colonne));
            conseils.sort_by_key(|e| (e.etendue.ligne, e.etendue.colonne));
            bilan.fichiers_fautifs += usize::from(!erreurs.is_empty());
            let source = &fichier.source;
            let textes = erreurs
                .iter()
                .map(|e| e.afficher(&source.texte, &source.nom));
            bilan.erreurs.extend(textes);
            let textes = conseils
                .iter()
                .map(|e| e.afficher(&source.texte, &source.nom));
            bilan.avertissements.extend(textes);
            bilan.conseils.push((fichier.chemin.clone(), conseils));
            bilan.details.push((fichier.chemin.clone(), erreurs));
        }
        bilan
    }

    /// Signale les modules qui ne sont pas à côté du programme. Le dernier
    /// argument est vrai s'ils manquent à coup sûr, faux s'il reste à les
    /// demander à Python.
    fn imports(&self, fichier: &Fichier, signaler: &mut dyn FnMut(&str, Etendue, bool)) {
        let Ok(programme) = &fichier.programme else {
            return;
        };
        parcourir(programme, &mut |vu, garde| {
            let Vu::Importe(module, e) = vu else {
                return;
            };
            if garde.import || !matches!(fichier.situer(module), Lieu::Inconnu) {
                return;
            }
            match fichier.situer(premier(module)) {
                // `outils` est un module Feron : `outils.absent` ne peut pas
                // être une bibliothèque.
                Lieu::Feron(_) if module.contains('.') => signaler(module, e, true),
                Lieu::Inconnu => signaler(module, e, false),
                _ => {}
            }
        });
    }

    /// Cherche ce qui trompe `toujours` et `tout ou rien`. Renvoie les
    /// avertissements.
    fn veiller(&self, rang: usize, erreurs: &mut Vec<Erreur>) -> Vec<Erreur> {
        let fichier = &self.fichiers[rang];
        let Ok(programme) = &fichier.programme else {
            return Vec::new();
        };
        let python = |m: &str| {
            matches!(fichier.situer(m), Lieu::Inconnu | Lieu::Local) && rend_des_objets(m)
        };
        let definition = |module: &str, nom: &str| {
            let Lieu::Feron(Some(chemin)) = fichier.situer(module) else {
                return false;
            };
            let origine = self
                .rangs
                .get(&chemin)
                .and_then(|r| self.definition(*r, nom, 0));
            matches!(origine, Some(Origine::Fonction(_) | Origine::Classe(_)))
        };
        let mut veille = Veille::nouvelle(&python, &definition);
        parcourir(programme, &mut |vu, _| {
            if let Vu::Definie(d) = vu {
                if d.parametres.first().is_some_and(|p| &*p.nom == "soi") {
                    veille.methodes.insert(d.nom[..].into());
                }
                for i in &d.corps {
                    if let Action::Emprunter(variables) = &i.action {
                        let noms = variables.iter().map(|v| v.nom.clone());
                        veille.empruntees.extend(noms);
                    }
                }
            }
        });
        veille.programme(programme);
        erreurs.append(&mut veille.erreurs);
        let mut avertissements = veille.avertissements;
        parcourir(programme, &mut |vu, _| {
            if let Vu::Choix(choix, e) = vu {
                self.cas_a_revoir(rang, choix, e, &mut avertissements);
            }
        });
        avertissements
    }

    /// L'énumération que ce nom désigne, à travers les imports.
    fn enumeration(&self, rang: usize, v: &Variable) -> Option<&'a DefinitionClasse> {
        match self.definition(rang, &v.nom, 0)? {
            Origine::Classe(c)
                if c.nature == NatureClasse::Enumeration
                    && matches!(v.adresse, Adresse::Globale(_)) =>
            {
                Some(c)
            }
            _ => None,
        }
    }

    /// Erreur si l'énumération n'a pas ce membre.
    fn membre_inconnu(
        &self,
        rang: usize,
        v: &Variable,
        membre: &str,
        e: Etendue,
    ) -> Option<Erreur> {
        let c = self.enumeration(rang, v)?;
        let noms = || c.definition.locales.iter().map(|n| &**n);
        if membre.starts_with("__") || noms().any(|n| n == membre) {
            return None;
        }
        let message = format!("l'énumération {} n'a pas de membre « {membre} »", v.nom);
        let erreur = Erreur::nouvelle(Genre::Attribut, message, e);
        Some(avec_proche(
            erreur,
            membre,
            noms().filter(|n| !n.starts_with('_')),
        ))
    }

    /// Cas de `selon` écrits deux fois, et membres d'une énumération oubliés.
    fn cas_a_revoir(&self, rang: usize, choix: &Choix, e: Etendue, avis: &mut Vec<Erreur>) {
        let Some(valeurs) = choix.valeurs() else {
            return;
        };
        let mut vus: Vec<String> = Vec::new();
        let mut membres: Vec<(&Variable, &str)> = Vec::new();
        for x in &valeurs {
            let cle = match &x.noeud {
                Noeud::Entier(n) => n.to_string(),
                Noeud::Texte(t) => format!("\"{t}\""),
                Noeud::Rien => "rien".into(),
                Noeud::Attribut(objet, nom) => match &objet.noeud {
                    Noeud::Nom(v) if self.enumeration(rang, v).is_some() => {
                        membres.push((v, &**nom));
                        format!("{}.{nom}", v.nom)
                    }
                    _ => continue,
                },
                _ => continue,
            };
            if vus.contains(&cle) {
                let message = format!("le cas {cle} est déjà traité plus haut");
                avis.push(avertir(message, x.etendue).avec_aide("celui-ci ne sert jamais"));
            } else {
                vus.push(cle);
            }
        }
        let Some((v, _)) = membres.first() else {
            return;
        };
        let seule = membres.len() == valeurs.len() && membres.iter().all(|(a, _)| a.nom == v.nom);
        if choix.complet || !seule {
            return;
        }
        let Some(c) = self.enumeration(rang, v) else {
            return;
        };
        let oublies: Vec<String> = c
            .declarations
            .iter()
            .filter(|d| d.partage && d.genre == GenreMembre::Attribut)
            .filter(|d| membres.iter().all(|(_, m)| **m != *d.nom))
            .map(|d| format!("{}.{}", v.nom, d.nom))
            .collect();
        if !oublies.is_empty() {
            let message = format!("ce « selon » oublie {}", oublies.join(", "));
            avis.push(
                avertir(message, e).avec_aide("ajoutez un cas, ou « sinon: » pour les autres"),
            );
        }
    }

    fn noms(&self, rang: usize, erreurs: &mut Vec<Erreur>) {
        let fichier = &self.fichiers[rang];
        let (Ok(programme), Some(carte)) = (&fichier.programme, &self.cartes[rang]) else {
            return;
        };
        let connu = |nom: &str| {
            carte.crees.contains(nom)
                || fichier.fournis.contains(nom)
                || self.ajouts.contains(&(rang, nom))
        };
        parcourir(programme, &mut |vu, garde| match vu {
            Vu::Lue(v, e) => {
                let globale = matches!(v.adresse, Adresse::Globale(_));
                if globale && !garde.nom && !v.nom.starts_with('·') && !connu(&v.nom) {
                    let noms = carte.crees.iter().copied();
                    let noms = noms.chain(fichier.fournis.iter().map(|n| &**n));
                    let locaux = garde.fonction.into_iter().flat_map(|d| &d.locales);
                    let locaux = locaux.map(|n| &**n).filter(|n| !n.starts_with('·'));
                    // Chaque cas de `selon` relit le même nom.
                    let erreur = nom_inconnu(&v.nom, noms.chain(locaux), e);
                    if !erreurs.contains(&erreur) {
                        erreurs.push(erreur);
                    }
                }
            }
            Vu::ImporteNom(module, nom, e) if !garde.import => {
                erreurs.extend(self.membre_absent(fichier, module, nom, Genre::Import, e));
            }
            Vu::Membre(v, nom, e) if !garde.attribut => {
                erreurs.extend(self.membre_inconnu(rang, v, nom, e));
                if let Some(module) = module_de(carte, v) {
                    erreurs.extend(self.membre_absent(fichier, module, nom, Genre::Attribut, e));
                }
            }
            Vu::Appel(v, membre, arguments, e) if !garde.type_ => {
                if !matches!(v.adresse, Adresse::Globale(_)) {
                    return;
                }
                let (nom, appelee) = match membre {
                    None if !carte.origines.contains_key(&*v.nom) => {
                        erreurs.extend(appel_fourni(&v.nom, arguments, e));
                        return;
                    }
                    None => (&*v.nom, self.definition(rang, &v.nom, 0)),
                    Some(membre) => {
                        let module = module_de(carte, v).map(|m| fichier.situer(m));
                        let Some(Lieu::Feron(Some(chemin))) = module else {
                            return;
                        };
                        let Some(rang) = self.rangs.get(&chemin) else {
                            return;
                        };
                        (membre, self.definition(*rang, membre, 0))
                    }
                };
                erreurs.extend(match appelee {
                    Some(Origine::Fonction(d)) => appel(nom, d, 0, arguments, e),
                    Some(Origine::Classe(c)) => creation(nom, c, arguments, e),
                    _ => None,
                });
            }
            _ => {}
        });
    }

    /// Classe et ses ancêtres, si tous sont écrits dans le projet.
    fn lignee(
        &self,
        rang: usize,
        classe: &'a DefinitionClasse,
        lignee: &mut Vec<&'a DefinitionClasse>,
    ) -> Option<()> {
        if lignee.len() > 50 {
            return None;
        }
        lignee.push(classe);
        for base in &classe.bases.valeurs {
            let Argument::Simple(Expression {
                noeud: Noeud::Nom(v),
                ..
            }) = base
            else {
                return None;
            };
            if !matches!(v.adresse, Adresse::Globale(_)) {
                return None;
            }
            match self.definition_et_lieu(rang, &v.nom, 0)? {
                (ailleurs, Origine::Classe(base)) => self.lignee(ailleurs, base, lignee)?,
                _ => return None,
            }
        }
        Some(())
    }

    /// Vérifie les classes qui déclarent leurs membres.
    fn classes(&self, rang: usize, erreurs: &mut Vec<Erreur>) {
        let Some(carte) = &self.cartes[rang] else {
            return;
        };
        let classes = carte.origines.values().flatten().filter_map(|o| match o {
            Origine::Classe(c) => Some(*c),
            _ => None,
        });
        for classe in classes {
            let mut lignee = Vec::new();
            if self.lignee(rang, classe, &mut lignee).is_none() {
                continue;
            }
            let nom = &classe.definition.nom;
            let declares = || lignee.iter().flat_map(|c| &c.declarations);
            let defini = |membre: &str| {
                let membres = lignee.iter().flat_map(|c| &c.definition.locales);
                membres.into_iter().any(|n| &**n == membre)
            };
            if let Some(finale) = lignee[1..]
                .iter()
                .find(|c| matches!(c.nature, NatureClasse::Finale | NatureClasse::Enumeration))
            {
                let e = classe.place;
                let quoi = match finale.nature {
                    NatureClasse::Enumeration => "énumération",
                    _ => "classe finale",
                };
                let message = format!(
                    "{} est une {quoi} : {nom} ne peut pas en hériter",
                    finale.definition.nom
                );
                erreurs.push(Erreur::nouvelle(Genre::Type, message, e));
            }
            if matches!(
                classe.nature,
                NatureClasse::Ordinaire | NatureClasse::Finale
            ) {
                let mut manquants: Vec<String> = declares()
                    .filter(|d| d.abstrait && !defini(&d.nom))
                    .filter(|d| !declares().any(|a| a.nom == d.nom && !a.abstrait))
                    .map(|d| format!("{}()", nom_affiche(&d.nom)))
                    .collect();
                manquants.dedup();
                if !manquants.is_empty() {
                    let message = format!("la classe {nom} doit définir {}", manquants.join(", "));
                    erreurs.push(
                        Erreur::nouvelle(Genre::Type, message, classe.place)
                            .avec_aide(format!("ou écrivez : classe abstraite {nom}:")),
                    );
                }
            }
            let ferme = declares().any(|d| d.genre == GenreMembre::Attribut && !d.partage);
            let simple = classe.definition.decorateurs.is_empty()
                && !classe
                    .definition
                    .corps
                    .iter()
                    .any(|i| matches!(i.action, Action::Classe(..)));
            if !ferme || !simple {
                continue;
            }
            parcourir(&classe.definition.corps, &mut |vu, garde| {
                let (Vu::Membre(v, membre, e) | Vu::Appel(v, Some(membre), _, e)) = vu else {
                    return;
                };
                if &*v.nom != "soi"
                    || garde.attribut
                    || membre.starts_with("__")
                    || declares().any(|d| &*d.nom == membre)
                    || defini(membre)
                {
                    return;
                }
                let message = format!("la classe {nom} ne déclare pas « {membre} »");
                let noms = declares().map(|d| &*d.nom);
                let noms = noms.chain(
                    lignee
                        .iter()
                        .flat_map(|c| &c.definition.locales)
                        .map(|n| &**n),
                );
                let noms = noms.filter(|n| !n.starts_with('·'));
                erreurs.push(avec_proche(
                    Erreur::nouvelle(Genre::Attribut, message, e),
                    membre,
                    noms,
                ));
            });
        }
    }

    /// Compare les types écrits par l'auteur et les valeurs connues d'avance.
    fn types(&self, rang: usize, erreurs: &mut Vec<Erreur>) {
        let fichier = &self.fichiers[rang];
        let (Ok(programme), Some(carte)) = (&fichier.programme, &self.cartes[rang]) else {
            return;
        };
        // Un nom de type que le programme redéfinit ne veut plus rien dire.
        let fourni = |v: &Variable| {
            matches!(v.adresse, Adresse::Globale(_))
                && fichier.fournis.contains(&v.nom)
                && !carte.origines.contains_key(&*v.nom)
        };
        let retour = |v: &Variable| match self.definition(rang, &v.nom, 0)? {
            _ if !matches!(v.adresse, Adresse::Globale(_)) => None,
            Origine::Fonction(d) if d.sorte == Sorte::Fonction => d.retour.as_ref(),
            _ => None,
        };
        let types = Types {
            fourni: &fourni,
            retour: &retour,
        };
        types.ajouts(&[], programme, erreurs);
        parcourir(programme, &mut |vu, garde| match vu {
            Vu::Definie(d) => types.definition(d, erreurs),
            Vu::Annotee(v, t, x) => types.annotation(&v.nom, t, x, erreurs),
            Vu::Appel(v, None, arguments, _) if !garde.type_ => {
                if !matches!(v.adresse, Adresse::Globale(_)) {
                    return;
                }
                if let Some(Origine::Fonction(d)) = self.definition(rang, &v.nom, 0) {
                    types.appel(d, arguments, erreurs);
                }
            }
            _ => {}
        });
        erreurs.dedup();
    }

    /// Fonction ou classe que le nom désigne, à travers les imports.
    fn definition(&self, rang: usize, nom: &str, detours: usize) -> Option<Origine<'a>> {
        Some(self.definition_et_lieu(rang, nom, detours)?.1)
    }

    /// La même, avec le rang du fichier où elle est écrite.
    fn definition_et_lieu(
        &self,
        rang: usize,
        nom: &str,
        detours: usize,
    ) -> Option<(usize, Origine<'a>)> {
        // Deux modules peuvent s'importer l'un l'autre.
        if detours > 8 || self.ajouts.iter().any(|(r, n)| *r == rang && *n == nom) {
            return None;
        }
        match self.cartes[rang].as_ref()?.unique(nom)? {
            Origine::Depuis(module, nom) => match self.fichiers[rang].situer(module) {
                Lieu::Feron(Some(chemin)) => {
                    self.definition_et_lieu(*self.rangs.get(&chemin)?, nom, detours + 1)
                }
                _ => None,
            },
            origine => Some((rang, origine)),
        }
    }

    /// Erreur si le module Feron ne contient pas ce nom.
    fn membre_absent(
        &self,
        fichier: &Fichier,
        module: &str,
        nom: &str,
        genre: Genre,
        e: Etendue,
    ) -> Option<Erreur> {
        let Lieu::Feron(chemin) = fichier.situer(module) else {
            return None;
        };
        let sous_module = fichier.situer(&format!("{module}.{nom}"));
        if nom.starts_with("__") || !matches!(sous_module, Lieu::Inconnu) {
            return None;
        }
        let mut noms: Vec<&str> = Vec::new();
        if let Some(chemin) = chemin {
            let rang = *self.rangs.get(&chemin)?;
            let natives = fournis::module(&chemin).into_iter();
            noms.extend(natives.flat_map(fournis::natives).map(|(nom, _)| nom));
            noms.extend(self.cartes[rang].as_ref()?.origines.keys());
            noms.extend(self.ajouts.iter().filter(|a| a.0 == rang).map(|a| a.1));
        }
        if noms.contains(&nom) {
            return None;
        }
        let message = format!("le module « {module} » ne contient pas « {nom} »");
        let erreur = Erreur::nouvelle(genre, message, e);
        Some(avec_proche(erreur, nom, noms.into_iter()))
    }
}

fn premier(module: &str) -> &str {
    module.split('.').next().unwrap_or(module)
}

fn module_de<'a>(carte: &Carte<'a>, v: &Variable) -> Option<&'a str> {
    match (v.adresse, carte.unique(&v.nom)) {
        (Adresse::Globale(_), Some(Origine::Module(module))) => Some(module),
        _ => None,
    }
}

fn avec_proche<'a>(erreur: Erreur, nom: &str, noms: impl Iterator<Item = &'a str>) -> Erreur {
    match proche(nom, noms) {
        Some(proche) => erreur.avec_aide(format!("vouliez-vous écrire « {proche} » ?")),
        None => erreur,
    }
}

fn introuvable(fichier: &Fichier, module: &str, certain: bool, e: Etendue) -> Erreur {
    let message = format!("le module « {module} » est introuvable");
    let erreur = Erreur::nouvelle(Genre::Import, message, e);
    let voisins = fichier.voisins(module);
    let erreur = avec_proche(erreur, module, voisins.iter().map(String::as_str));
    if erreur.aide.is_some() {
        return erreur;
    }
    let chemin = module.replace('.', "/");
    erreur.avec_aide(if certain {
        format!("créez {chemin}.fe")
    } else {
        format!(
            "si c'est une bibliothèque : feron installer {} ; \
             si c'est un module Feron, créez {chemin}.fe",
            crate::bibliotheques::a_installer(module)
        )
    })
}

/// Vérifie l'appel d'une fonction fournie par Feron.
fn appel_fourni(nom: &str, arguments: &Arguments, e: Etendue) -> Option<Erreur> {
    let interne = Interne::TOUTES.into_iter().find(|i| i.nom() == nom)?;
    // Python complète ces fonctions quand il est là.
    if matches!(
        interne,
        Interne::Dictionnaire | Interne::Ouvrir | Interne::Attendre
    ) || !arguments
        .valeurs
        .iter()
        .all(|a| matches!(a, Argument::Simple(_)))
    {
        return None;
    }
    interne.verifier_nombre(arguments.valeurs.len(), e).err()
}

/// Vérifie la création d'un objet.
fn creation(nom: &str, c: &DefinitionClasse, arguments: &Arguments, e: Etendue) -> Option<Erreur> {
    let quoi = match c.nature {
        NatureClasse::Abstraite => Some("une classe abstraite"),
        NatureClasse::Interface => Some("une interface"),
        NatureClasse::Enumeration => Some("une énumération"),
        _ => None,
    };
    if let Some(quoi) = quoi {
        let message = format!("{nom} est {quoi} : elle ne crée pas d'objet");
        return Some(Erreur::nouvelle(Genre::Type, message, e));
    }
    // Une classe de base peut apporter son propre `__créer__`.
    if !c.bases.valeurs.is_empty() {
        return None;
    }
    let creer: Vec<&Definition> = c
        .definition
        .corps
        .iter()
        .filter_map(|i| match &i.action {
            Action::Fonction(v, d) if &*v.nom == "__init__" => Some(&**d),
            _ => None,
        })
        .collect();
    match creer.as_slice() {
        [d] if d.decorateurs.is_empty() => appel(nom, d, 1, arguments, e),
        [] if !c.definition.locales.iter().any(|n| &**n == "__init__")
            && arguments
                .valeurs
                .iter()
                .any(|a| matches!(a, Argument::Simple(_) | Argument::Nomme(..))) =>
        {
            let message = format!("{nom}() n'attend aucune valeur");
            Some(
                Erreur::nouvelle(Genre::Type, message, e)
                    .avec_aide("pour en recevoir, définissez : fonction __créer__(soi, ...):"),
            )
        }
        _ => None,
    }
}

/// Vérifie les valeurs données à une fonction du projet. `objet` vaut 1 si
/// Feron donne lui-même la première.
fn appel(
    nom: &str,
    d: &Definition,
    objet: usize,
    arguments: &Arguments,
    e: Etendue,
) -> Option<Erreur> {
    let nom = nom_affiche(nom);
    let mut positions = objet;
    let mut nommes: Vec<&str> = Vec::new();
    let (mut etoile, mut etoiles) = (false, false);
    for argument in &arguments.valeurs {
        match argument {
            Argument::Simple(_) => positions += 1,
            Argument::Nomme(n, _) => nommes.push(n),
            Argument::Etoile(_) => etoile = true,
            Argument::Etoiles(_) => etoiles = true,
        }
    }
    let a_place = |place| d.parametres.iter().any(|p| p.place == place);
    let normaux: Vec<_> = d
        .parametres
        .iter()
        .filter(|p| p.place == Place::Normale)
        .collect();
    if normaux.len() < objet {
        return None;
    }
    let mauvais = || {
        let requis = normaux.iter().filter(|p| p.defaut.is_none()).count();
        let (requis, nombre) = (requis.saturating_sub(objet), normaux.len() - objet);
        let attendu = if requis == nombre {
            nombre.to_string()
        } else {
            format!("de {requis} à {nombre}")
        };
        mauvais_nombre(nom, &attendu, nombre, positions - objet, e)
    };
    if positions > normaux.len() && !a_place(Place::Reste) {
        return Some(mauvais());
    }
    let erreur = |message: String| Erreur::nouvelle(Genre::Type, message, e);
    for n in &nommes {
        if normaux.iter().take(positions).any(|p| &*p.nom == *n) {
            return Some(erreur(format!("{nom}() reçoit deux fois « {n} »")));
        }
        let existe = d
            .parametres
            .iter()
            .any(|p| &*p.nom == *n && matches!(p.place, Place::Normale | Place::Nommee));
        if !existe && !a_place(Place::Options) {
            let erreur = erreur(format!("{nom}() n'a pas de paramètre « {n} »"));
            let noms = d.parametres.iter().map(|p| &*p.nom);
            return Some(avec_proche(erreur, n, noms));
        }
    }
    if etoile || etoiles {
        return None;
    }
    let nommees = d.parametres.iter().filter(|p| p.place == Place::Nommee);
    let manquants: Vec<String> = normaux
        .iter()
        .skip(positions)
        .copied()
        .chain(nommees)
        .filter(|p| p.defaut.is_none() && !nommes.contains(&&*p.nom))
        .map(|p| format!("« {} »", p.nom))
        .collect();
    if manquants.is_empty() {
        None
    } else if d.simple && nommes.is_empty() {
        Some(mauvais())
    } else {
        Some(erreur(format!(
            "{nom}() attend une valeur pour {}",
            manquants.join(" et ")
        )))
    }
}

/// Ce que le parcours rencontre.
enum Vu<'a> {
    Ecrite(&'a Variable, Origine<'a>),
    Lue(&'a Variable, Etendue),
    /// `nom(...)` ou `nom.membre(...)`
    Appel(&'a Variable, Option<&'a str>, &'a Arguments, Etendue),
    /// `nom.membre`
    Membre(&'a Variable, &'a str, Etendue),
    /// `nom.membre = ...`
    AttributEcrit(&'a str, &'a str),
    /// `nom: type = valeur`
    Annotee(&'a Variable, &'a Expression, &'a Expression),
    Definie(&'a Definition),
    /// Toute expression, avant ce qu'elle contient.
    Lit(&'a Expression),
    Importe(&'a str, Etendue),
    Choix(&'a Choix, Etendue),
    ImporteNom(&'a str, &'a str, Etendue),
}

/// Erreurs que le programme attend à cet endroit, et qu'il ne faut donc pas
/// signaler : `essayer` avec `sauf ErreurNom`, par exemple.
#[derive(Clone, Copy, Default)]
struct Garde<'a> {
    /// Fonction en cours, pour proposer les noms qu'elle connaît.
    fonction: Option<&'a Definition>,
    nom: bool,
    type_: bool,
    attribut: bool,
    import: bool,
}

impl Garde<'_> {
    /// Ajoute les classes d'erreurs nommées dans `e`.
    fn avec(mut self, e: &Expression) -> Self {
        match &e.noeud {
            Noeud::Tuple(types) => types.iter().fold(self, |g, e| g.avec(e)),
            Noeud::Nom(v) => {
                match &*v.nom {
                    "ErreurNom" | "NameError" => self.nom = true,
                    "ErreurType" | "TypeError" => self.type_ = true,
                    "ErreurAttribut" | "AttributeError" => self.attribut = true,
                    "ErreurImport"
                    | "ImportError"
                    | "ModuleNotFoundError"
                    | "Erreur"
                    | "Exception" => self.import = true,
                    _ => {}
                }
                self
            }
            Noeud::Attribut(_, nom) if matches!(&**nom, "ImportError" | "ModuleNotFoundError") => {
                self.import = true;
                self
            }
            _ => self,
        }
    }
}

type Voir<'v, 'a> = &'v mut dyn FnMut(Vu<'a>, Garde<'a>);

fn parcourir<'a>(programme: &'a Bloc, voir: Voir<'_, 'a>) {
    Parcours {
        voir,
        garde: Garde::default(),
    }
    .bloc(programme);
}

/// Montre une expression et toutes celles qu'elle contient.
pub(crate) fn expressions<'a>(x: &'a Expression, voir: &mut dyn FnMut(&'a Expression)) {
    let mut trier = |vu: Vu<'a>, _: Garde<'a>| {
        if let Vu::Lit(x) = vu {
            voir(x);
        }
    };
    Parcours {
        voir: &mut trier,
        garde: Garde::default(),
    }
    .expression(x);
}

struct Parcours<'v, 'a> {
    voir: Voir<'v, 'a>,
    garde: Garde<'a>,
}

impl<'a> Parcours<'_, 'a> {
    fn montrer(&mut self, vu: Vu<'a>) {
        (self.voir)(vu, self.garde);
    }

    fn bloc(&mut self, instructions: &'a Bloc) {
        for instruction in instructions {
            self.action(&instruction.action, instruction.etendue);
        }
    }

    fn action(&mut self, action: &'a Action, e: Etendue) {
        match action {
            Action::Expression(x) | Action::Retourner(Some(x)) => self.expression(x),
            Action::Justifier(corps, x) => {
                self.expression(x);
                self.bloc(corps);
            }
            Action::Pourquoi(x, _, v) => {
                self.expression(x);
                if let Some(v) = v {
                    self.montrer(Vu::Ecrite(v, Origine::Autre));
                }
            }
            Action::Toujours(v, d) => {
                self.definition(d);
                self.montrer(Vu::Ecrite(v, Origine::Autre));
            }
            Action::Affectation(c, x) => {
                self.expression(x);
                self.cible(c);
            }
            Action::Modifier(c, _, x) => {
                if let Cible::Nom(v) = c {
                    self.montrer(Vu::Lue(v, e));
                }
                self.expression(x);
                // `total += 1` ne crée pas `total` au niveau du programme.
                if !matches!(c, Cible::Nom(_)) {
                    self.cible(c);
                }
            }
            Action::Annotation(v, t, x) => {
                self.expression(t);
                if let Some(x) = x {
                    self.expression(x);
                    self.montrer(Vu::Annotee(v, t, x));
                }
                self.montrer(Vu::Ecrite(v, Origine::Autre));
            }
            Action::Supprimer(cibles) => cibles.iter().for_each(|c| self.cible(c)),
            Action::Si(branches, sinon) => {
                for (condition, corps) in branches {
                    self.expression(condition);
                    self.bloc(corps);
                }
                if let Some(corps) = sinon {
                    self.bloc(corps);
                }
            }
            Action::Choix(c) => {
                self.montrer(Vu::Choix(c, e));
                self.bloc(&c.corps);
            }
            Action::SansCas(_) => {}
            Action::TantQue(condition, corps) => {
                self.expression(condition);
                self.bloc(corps);
            }
            Action::Pour(c, x, corps) => {
                self.expression(x);
                self.cible(c);
                self.bloc(corps);
            }
            Action::Arreter | Action::Continuer | Action::Retourner(None) => {}
            Action::Fonction(v, d) => {
                self.definition(d);
                let simple = d.decorateurs.is_empty();
                self.montrer(Vu::Ecrite(
                    v,
                    if simple {
                        Origine::Fonction(d)
                    } else {
                        Origine::Autre
                    },
                ));
            }
            Action::Classe(v, d) => {
                self.arguments(&d.bases);
                self.definition(&d.definition);
                let simple = d.definition.decorateurs.is_empty();
                self.montrer(Vu::Ecrite(
                    v,
                    if simple {
                        Origine::Classe(d)
                    } else {
                        Origine::Autre
                    },
                ));
            }
            Action::Essayer(essai) => {
                let avant = self.garde;
                for sauf in &essai.saufs {
                    match &sauf.types {
                        Some(types) => self.garde = self.garde.avec(types),
                        None => self.garde.import = true,
                    }
                }
                self.bloc(&essai.corps);
                self.garde = avant;
                for sauf in &essai.saufs {
                    if let Some(types) = &sauf.types {
                        self.expression(types);
                    }
                    if let Some(v) = &sauf.nom {
                        self.montrer(Vu::Ecrite(v, Origine::Autre));
                    }
                    self.bloc(&sauf.corps);
                }
                if let Some(corps) = &essai.finalement {
                    self.bloc(corps);
                }
            }
            Action::Avec(ressources, corps) => {
                let avant = self.garde;
                for (x, c) in ressources {
                    self.expression(x);
                    if let Some(c) = c {
                        self.cible(c);
                    }
                }
                // `avec soi.assertRaises(ErreurType):` attend aussi l'erreur.
                for (x, _) in ressources {
                    if let Noeud::Appel(_, a) | Noeud::Methode(_, _, _, a) = &x.noeud {
                        for argument in &a.valeurs {
                            if let Argument::Simple(x) = argument {
                                self.garde = self.garde.avec(x);
                            }
                        }
                    }
                }
                self.bloc(corps);
                self.garde = avant;
            }
            Action::Importer(modules) => {
                for m in modules {
                    self.montrer(Vu::Importe(&m.module, m.etendue));
                    let module = if m.renomme {
                        &m.module
                    } else {
                        premier(&m.module)
                    };
                    self.montrer(Vu::Ecrite(&m.variable, Origine::Module(module)));
                }
            }
            Action::Depuis(module, noms) => {
                // Une ligne qui importe trois noms ne signale son module
                // introuvable qu'une fois.
                self.montrer(Vu::Importe(module, e));
                for (nom, v) in noms {
                    self.montrer(Vu::ImporteNom(module, nom, e));
                    self.montrer(Vu::Ecrite(v, Origine::Depuis(module, nom)));
                }
            }
            Action::Exiger(c) => self.contrat(c),
            Action::Emprunter(variables) => {
                variables.iter().for_each(|v| self.montrer(Vu::Lue(v, e)));
            }
            Action::Garantir(g) => {
                self.bloc(&g.corps);
                self.montrer(Vu::Ecrite(&g.resultat, Origine::Autre));
                g.contrats.iter().for_each(|c| self.contrat(c));
            }
            Action::Recolter(a, b) => {
                self.expression(a);
                if let Some(b) = b {
                    self.expression(b);
                }
            }
        }
    }

    fn contrat(&mut self, c: &'a Contrat) {
        self.expression(&c.condition);
        if let Some(message) = &c.message {
            self.expression(message);
        }
    }

    fn definition(&mut self, d: &'a Definition) {
        self.montrer(Vu::Definie(d));
        let autour = d.decorateurs.iter().chain(&d.retour);
        for e in autour.chain(&d.justification) {
            self.expression(e);
        }
        for parametre in &d.parametres {
            for e in [&parametre.defaut, &parametre.annotation]
                .into_iter()
                .flatten()
            {
                self.expression(e);
            }
        }
        let avant = self.garde;
        // Une compréhension appartient à la fonction qui l'entoure.
        if matches!(d.sorte, Sorte::Fonction | Sorte::Asynchrone) {
            self.garde.fonction = Some(d);
        }
        self.bloc(&d.corps);
        self.garde = avant;
    }

    fn arguments(&mut self, a: &'a Arguments) {
        for argument in &a.valeurs {
            match argument {
                Argument::Simple(e)
                | Argument::Nomme(_, e)
                | Argument::Etoile(e)
                | Argument::Etoiles(e) => self.expression(e),
            }
        }
    }

    fn cible(&mut self, c: &'a Cible) {
        match c {
            Cible::Nom(v) => self.montrer(Vu::Ecrite(v, Origine::Autre)),
            Cible::Element(objet, rang) => {
                self.expression(objet);
                self.expression(rang);
            }
            Cible::Attribut(objet, nom, _) => {
                if let Noeud::Nom(v) = &objet.noeud {
                    self.montrer(Vu::AttributEcrit(&v.nom, nom));
                }
                self.expression(objet);
            }
            Cible::Plusieurs(cibles, _) => cibles.iter().for_each(|c| self.cible(c)),
            Cible::Reste(c) => self.cible(c),
        }
    }

    fn expression(&mut self, x: &'a Expression) {
        let e = x.etendue;
        self.montrer(Vu::Lit(x));
        match &x.noeud {
            Noeud::Entier(_)
            | Noeud::Grand(_)
            | Noeud::Decimal(_)
            | Noeud::Texte(_)
            | Noeud::Booleen(_)
            | Noeud::Rien
            | Noeud::Points
            | Noeud::Parent(..) => {}
            Noeud::Format(morceaux) => {
                for morceau in morceaux {
                    if let Morceau::Valeur(x, _) = morceau {
                        self.expression(x);
                    }
                }
            }
            Noeud::Nom(v) => self.montrer(Vu::Lue(v, e)),
            Noeud::Unaire(_, a) => self.expression(a),
            Noeud::Attribut(a, nom) => {
                if let Noeud::Nom(v) = &a.noeud {
                    self.montrer(Vu::Membre(v, nom, e));
                }
                self.expression(a);
            }
            Noeud::Selon(s) => {
                self.expression(&s.0);
                self.expression(&s.1);
                self.expression(&s.2);
            }
            Noeud::Binaire(_, a, b) | Noeud::Element(a, b) => {
                self.expression(a);
                self.expression(b);
            }
            Noeud::Comparaison(a, suites) => {
                self.expression(a);
                suites.iter().for_each(|(_, _, x)| self.expression(x));
            }
            Noeud::Appel(a, valeurs) => {
                if let Noeud::Nom(v) = &a.noeud {
                    self.montrer(Vu::Appel(v, None, valeurs, e));
                }
                self.expression(a);
                self.arguments(valeurs);
            }
            Noeud::Methode(a, nom, _, valeurs) => {
                if let Noeud::Nom(v) = &a.noeud {
                    self.montrer(Vu::Membre(v, nom, e));
                    self.montrer(Vu::Appel(v, Some(nom), valeurs, e));
                }
                self.expression(a);
                self.arguments(valeurs);
            }
            Noeud::Tranche(bornes) => bornes.iter().flatten().for_each(|x| self.expression(x)),
            Noeud::Comprehension(source, d) => {
                self.expression(source);
                self.definition(d);
            }
            Noeud::Anonyme(d) => self.definition(d),
            Noeud::Liste(xs) | Noeud::Tuple(xs) => xs.iter().for_each(|x| self.expression(x)),
            Noeud::Dictionnaire(paires) => {
                for (cle, valeur) in paires {
                    self.expression(cle);
                    self.expression(valeur);
                }
            }
        }
    }
}
