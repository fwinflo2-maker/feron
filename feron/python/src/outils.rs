//! Fonctions de `prelude.py`, chargées une seule fois.

use feron::monde::Module;
use pyo3::prelude::*;
use pyo3::sync::PyOnceLock;
use pyo3::types::PyDict;
use std::ffi::CString;
use std::rc::Rc;

/// Valeur de Feron confiée à Python.
///
/// Le cœur se sert de `Rc`, que Rust réserve à un seul fil. Python peut
/// pourtant libérer ou appeler une fonction depuis n'importe quel fil.
///
/// SAFETY : le module se déclare `gil_used`, donc un seul fil à la fois exécute
/// du code Feron ou touche à ces valeurs. Le verrou n'est rendu qu'en trois
/// points (`respirer`, `relayer` et les appels à Python), où aucun compteur
/// n'est en cours de modification et où aucune valeur n'est empruntée.
pub struct Secret<T>(pub T);
unsafe impl<T> Send for Secret<T> {}
unsafe impl<T> Sync for Secret<T> {}

impl<T> Secret<T> {
    /// Oblige une fermeture à capturer le `Secret` entier plutôt que son
    /// contenu.
    pub fn prendre(self) -> T {
        self.0
    }
}

macro_rules! outils {
    ($($nom:ident),* $(,)?) => {
        // Les tables gardent le nom qu'elles ont dans `prelude.py`.
        #[allow(non_snake_case)]
        pub struct Outils {
            $(pub $nom: Py<PyAny>,)*
            /// Type des fonctions écrites en Python.
            pub type_fonction: Py<PyAny>,
        }

        impl Outils {
            fn charger(py: Python<'_>) -> PyResult<Self> {
                let source = CString::new(include_str!("prelude.py"))?;
                let m = PyModule::from_code(py, &source, c"<pont Feron>", c"_feron_prelude")?;
                m.setattr("_feron", py.import("_feron")?)?;
                let types: Bound<'_, PyModule> = py.import("types")?;
                Ok(Self {
                    $($nom: m.getattr(stringify!($nom))?.unbind(),)*
                    type_fonction: types.getattr("FunctionType")?.unbind(),
                })
            }
        }
    };
}

outils! {
    fonction, classe, copiable, vide, module, preparer, BINAIRES, EN_PLACE, COMPARAISONS, UNAIRES, INTERNES,
    attribut, importer, depuis, iterer, entrer, sortir, decrire, annoter, montrer_trace, ecrire,
    vider, demander, relayer,
}

static OUTILS: PyOnceLock<Outils> = PyOnceLock::new();
/// Module principal du programme en cours.
pub static PRINCIPAL: PyOnceLock<Secret<Rc<Module>>> = PyOnceLock::new();

/// À appeler une fois, avant tout le reste.
pub fn charger(py: Python<'_>) -> PyResult<()> {
    if OUTILS.get(py).is_none() {
        let _ = OUTILS.set(py, Outils::charger(py)?);
    }
    Ok(())
}

pub fn outils(py: Python<'_>) -> &'static Outils {
    OUTILS.get(py).expect("charger() précède toute exécution")
}

/// `None` si le dictionnaire est vide : Python évite alors de le lire.
pub fn options<'a, 'py>(d: &'a Bound<'py, PyDict>) -> Option<&'a Bound<'py, PyDict>> {
    (!d.is_empty()).then_some(d)
}
