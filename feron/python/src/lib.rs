//! `_feron` : l'interpréteur Feron chargé dans Python.
//!
//! La commande `feron` lance le Python du projet et lui fait charger ce
//! module. Feron s'exécute alors dans le même processus que NumPy ou Flask et
//! se sert directement de leurs objets.
//!
//! Le bloc `unsafe` n'est permis que dans ce crate, à la frontière de Python.

mod conversion;
mod outils;
mod pile;
mod pont;

/// Le même que celui de la commande : un programme peut employer Python et
/// ouvrir une fenêtre.
#[cfg(feature = "bureau")]
#[path = "../../src/bureau.rs"]
mod bureau;
#[path = "../../src/fuseau.rs"]
mod fuseau;
#[cfg(feature = "https")]
#[path = "../../src/https.rs"]
mod https;

use conversion::{appeler as appeler_valeur, vers_python, Opaque};
use feron::commande;
use feron::valeurs::Valeur;
use feron::Contexte;
use pyo3::exceptions::PyKeyError;
use pyo3::prelude::*;
use pyo3::types::{PyDict, PyTuple};
use std::path::Path;
use std::rc::Rc;

/// Appelle une fonction Feron ; employée par `prelude.py`.
#[pyfunction]
fn appeler<'py>(
    py: Python<'py>,
    f: &Bound<'py, Opaque>,
    positions: &Bound<'py, PyTuple>,
    nommes: &Bound<'py, PyDict>,
) -> PyResult<Bound<'py, PyAny>> {
    appeler_valeur(py, &f.get().valeur(), positions, Some(nommes))
}

/// Lit une variable d'un module Feron.
#[pyfunction]
fn lire<'py>(
    py: Python<'py>,
    module: &Bound<'py, Opaque>,
    nom: &str,
) -> PyResult<Bound<'py, PyAny>> {
    let trouvee = match module.get().valeur() {
        Valeur::Module(m) => m.globales.borrow().obtenir(nom).cloned(),
        _ => None,
    };
    match trouvee {
        // Python lit le résultat d'une variable `toujours`, pas sa formule.
        Some(v @ Valeur::Formule(_)) => appeler_valeur(py, &v, &PyTuple::empty(py), None),
        Some(v) => vers_python(py, &v),
        None => Err(PyKeyError::new_err(nom.to_string())),
    }
}

#[pyfunction]
fn noms(module: &Bound<'_, Opaque>) -> Vec<String> {
    match module.get().valeur() {
        Valeur::Module(m) => {
            let globales = m.globales.borrow();
            // « · » marque les noms que l'interpréteur se réserve.
            let propres = globales.propres().filter(|n| !n.contains('·'));
            propres.map(String::from).collect()
        }
        _ => Vec::new(),
    }
}

/// Nom sur pypi.org de la bibliothèque qui contient ce module.
#[pyfunction]
fn a_installer(module: &str) -> &str {
    feron::bibliotheques::a_installer(module)
}

/// Exécute la commande `feron` et renvoie son code de sortie.
#[pyfunction]
fn lancer(py: Python<'_>, arguments: Vec<String>) -> PyResult<i32> {
    outils::charger(py)?;
    let _ = feron::langages::PYTHON.set(|_| {
        Python::attach(|py| {
            let executable = py.import("sys")?.getattr("executable")?;
            executable.extract::<std::path::PathBuf>()
        })
        .ok()
    });
    let contexte = |arguments: &[String], racine: Option<&Path>| Contexte {
        racine: racine.map(Path::to_path_buf),
        pont: Some(Rc::new(pont::AccesPython {
            arguments: arguments.to_vec(),
        })),
        horloge: feron::monde::horloge(|| {
            Python::attach(|py| {
                let lire = || -> PyResult<i64> {
                    let locale = py.import("time")?.call_method0("localtime")?;
                    locale.getattr("tm_gmtoff")?.extract()
                };
                lire().unwrap_or(0) / 60
            })
        }),
        fuseaux: fuseau::decalage,
        arguments: arguments.get(1..).unwrap_or_default().to_vec(),
        #[cfg(feature = "bureau")]
        bureau: Some(Rc::new(bureau::Ecran::nouveau(racine))),
        #[cfg(feature = "https")]
        protection: Some(&https::Https),
        ..Contexte::nouveau(std::io::sink())
    };
    let ici = std::env::current_dir().ok();
    Ok(match arguments.first().map(String::as_str) {
        None => commande::console(contexte(&[String::new()], ici.as_deref())),
        Some("-c") => {
            let source = arguments.get(1).map_or("", String::as_str);
            let mut vus = arguments[1..].to_vec();
            if let Some(premier) = vus.first_mut() {
                *premier = "-c".into();
            }
            let contexte = contexte(&vus, ici.as_deref());
            commande::executer(contexte, source, "commande", None, true)
        }
        Some("atlas") => {
            let suite: Vec<&str> = arguments[1..].iter().map(String::as_str).collect();
            let ici = || contexte(&["atlas".to_string()], Some(Path::new(".")));
            let faire = || feron::atlas::ouvrier(ici());
            feron::atlas::commander(&suite, feron::atlas::Fabrique::Seul(&faire), &ici)
        }
        // Lancé par `feron tester`.
        Some("--essai") => {
            let argument = |rang: usize| arguments.get(rang).map_or("", String::as_str);
            let (chemin, mot) = (argument(1), argument(2));
            match commande::lire(chemin) {
                Ok(source) => {
                    let contexte = contexte(
                        &arguments[1..2],
                        Some(feron::monde::racine_des_tests(Path::new(chemin))),
                    );
                    feron::essais::executer_fichier(contexte, &source, chemin, mot)
                }
                Err(message) => commande::signaler(&message),
            }
        }
        Some(chemin) => match commande::lire(chemin) {
            Ok(source) => {
                let fichier = Path::new(chemin);
                let contexte = contexte(&arguments, fichier.parent());
                commande::executer(contexte, &source, chemin, Some(fichier), false)
            }
            Err(message) => commande::signaler(&message),
        },
    })
}

#[pymodule(gil_used = true)]
fn _feron(m: &Bound<'_, PyModule>) -> PyResult<()> {
    m.add_class::<Opaque>()?;
    m.add_function(wrap_pyfunction!(appeler, m)?)?;
    m.add_function(wrap_pyfunction!(lire, m)?)?;
    m.add_function(wrap_pyfunction!(noms, m)?)?;
    m.add_function(wrap_pyfunction!(a_installer, m)?)?;
    m.add_function(wrap_pyfunction!(lancer, m)?)?;
    m.add("__version__", env!("CARGO_PKG_VERSION"))
}
