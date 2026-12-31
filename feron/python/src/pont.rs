//! Le pont lui-même : chaque opération de Feron sur un objet Python.

use crate::conversion::{
    self, depuis_exception, depuis_python, dictionnaire, exception, nouvelle_classe, retenir,
    tuple, vers_python, Opaque, Resultat,
};
use crate::outils::{options, outils, Secret, PRINCIPAL};
use crate::pile;
use feron::ast::{OpBinaire, OpComparaison, OpUnaire};
use feron::erreurs::{Erreur, Genre};
use feron::internes::Interne;
use feron::monde::{Module, Nommee, Pont};
use feron::valeurs::{Forme, Table, Valeur};
use pyo3::exceptions::{PyBaseException, PyKeyboardInterrupt};
use pyo3::prelude::*;
use pyo3::types::{PyCFunction, PyDict, PyIterator, PyList, PyType};
use std::path::Path;
use std::rc::Rc;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::mpsc::{channel, RecvTimeoutError};
use std::time::Duration;

/// Ctrl+C reçu pendant que le programme s'exécute dans un autre fil.
static INTERROMPU: AtomicBool = AtomicBool::new(false);

/// Accès à l'interpréteur Python qui a chargé ce module.
pub struct AccesPython {
    pub arguments: Vec<String>,
}

/// Fait `travail` et traduit l'exception éventuelle.
fn avec<T>(travail: impl for<'py> FnOnce(Python<'py>) -> PyResult<T>) -> Resultat<T> {
    Python::attach(|py| travail(py).map_err(|e| depuis_exception(py, e)))
}

fn valeur(
    travail: impl for<'py> FnOnce(Python<'py>) -> PyResult<Bound<'py, PyAny>>,
) -> Resultat<Valeur> {
    avec(|py| travail(py).map(|o| depuis_python(&o)))
}

impl Pont for AccesPython {
    fn preparer(&self, principal: &Rc<Module>, fichier: Option<&Path>) -> Resultat<()> {
        avec(|py| {
            let _ = PRINCIPAL.set(py, Secret(principal.clone()));
            let texte = |p: &Path| p.to_string_lossy().into_owned();
            let absolu = fichier.map(|f| std::path::absolute(f).unwrap_or_else(|_| f.into()));
            let dossier = match &absolu {
                Some(f) => f.parent().map(texte),
                None => std::env::current_dir().ok().map(|d| texte(&d)),
            };
            outils(py).preparer.bind(py).call1((
                Opaque::nouveau(Valeur::Module(principal.clone())),
                &self.arguments,
                dossier,
                absolu.as_deref().map(texte),
            ))?;
            Ok(())
        })
    }

    fn ecrire(&self, texte: &str) -> Resultat<()> {
        avec(|py| outils(py).ecrire.bind(py).call1((texte,)).map(drop)).map_err(|mut e| {
            // Un tuyau fermé termine le programme sans bruit, comme ailleurs.
            if e.genre == Genre::Fichier {
                e.genre = Genre::Sortie;
            }
            e
        })
    }

    fn vider(&self) -> Resultat<()> {
        avec(|py| outils(py).vider.bind(py).call0().map(drop))
    }

    fn montrer_trace(&self, erreur: &Erreur) {
        let _ = avec(|py| {
            let e = exception(py, erreur)?;
            outils(py).montrer_trace.bind(py).call1((e,)).map(drop)
        });
    }

    fn demander(&self, question: &str) -> Resultat<String> {
        avec(|py| outils(py).demander.bind(py).call1((question,))?.extract())
    }

    fn importer(&self, module: &str) -> Resultat<Valeur> {
        valeur(|py| outils(py).importer.bind(py).call1((module,)))
    }

    fn depuis(&self, module: &str, nom: &str) -> Resultat<Valeur> {
        valeur(|py| outils(py).depuis.bind(py).call1((module, nom)))
    }

    fn appeler(&self, f: &Valeur, positions: &[Valeur], nommes: &[Nommee]) -> Resultat<Valeur> {
        valeur(|py| {
            let f = vers_python(py, f)?;
            f.call(tuple(py, positions)?, options(&dictionnaire(py, nommes)?))
        })
    }

    fn methode(
        &self,
        objet: &Valeur,
        nom: &str,
        positions: &[Valeur],
        nommes: &[Nommee],
    ) -> Resultat<Valeur> {
        valeur(|py| {
            let f = attribut(&vers_python(py, objet)?, nom)?;
            f.call(tuple(py, positions)?, options(&dictionnaire(py, nommes)?))
        })
    }

    fn attribut(&self, objet: &Valeur, nom: &str) -> Resultat<Valeur> {
        valeur(|py| attribut(&vers_python(py, objet)?, nom))
    }

    fn changer_attribut(&self, objet: &Valeur, nom: &str, valeur: Option<&Valeur>) -> Resultat<()> {
        avec(|py| {
            let o = vers_python(py, objet)?;
            match valeur {
                Some(v) => o.setattr(nom, vers_python(py, v)?)?,
                None => o.delattr(nom)?,
            }
            retenir(objet, &o);
            Ok(())
        })
    }

    fn element(&self, objet: &Valeur, rang: &Valeur) -> Resultat<Valeur> {
        valeur(|py| vers_python(py, objet)?.get_item(vers_python(py, rang)?))
    }

    fn changer_element(
        &self,
        objet: &Valeur,
        rang: &Valeur,
        valeur: Option<&Valeur>,
    ) -> Resultat<()> {
        avec(|py| {
            let o = vers_python(py, objet)?;
            let rang = vers_python(py, rang)?;
            match valeur {
                Some(v) => o.set_item(rang, vers_python(py, v)?),
                None => o.del_item(rang),
            }
        })
    }

    fn binaire(&self, op: OpBinaire, a: &Valeur, b: &Valeur, en_place: bool) -> Resultat<Valeur> {
        valeur(|py| {
            let o = outils(py);
            let table = if en_place { &o.EN_PLACE } else { &o.BINAIRES };
            let f = table.bind(py).get_item(op as usize)?;
            f.call1((vers_python(py, a)?, vers_python(py, b)?))
        })
    }

    fn unaire(&self, op: OpUnaire, a: &Valeur) -> Resultat<Valeur> {
        valeur(|py| {
            let rang = match op {
                OpUnaire::Plus => 0,
                OpUnaire::Moins => 1,
                OpUnaire::Non => 2,
                OpUnaire::Inverse => 3,
                OpUnaire::Etaler => unreachable!("« * » étale une collection, sans calcul"),
            };
            let f = outils(py).UNAIRES.bind(py).get_item(rang)?;
            f.call1((vers_python(py, a)?,))
        })
    }

    fn comparer(&self, op: OpComparaison, a: &Valeur, b: &Valeur) -> Resultat<Valeur> {
        valeur(|py| {
            let f = outils(py).COMPARAISONS.bind(py).get_item(op as usize)?;
            f.call1((vers_python(py, a)?, vers_python(py, b)?))
        })
    }

    fn copiable(&self, v: &Valeur) -> Resultat<bool> {
        avec(|py| {
            let o = vers_python(py, v)?;
            outils(py).copiable.bind(py).call1((o,))?.is_truthy()
        })
    }

    fn vrai(&self, v: &Valeur) -> Resultat<bool> {
        avec(|py| vers_python(py, v)?.is_truthy())
    }

    fn forme(&self, v: &Valeur, texte: bool) -> Resultat<Forme> {
        avec(|py| {
            let o = vers_python(py, v)?;
            if let Ok(liste) = o.cast_exact::<PyList>() {
                return Ok(Forme::Liste(
                    liste.iter().map(|e| depuis_python(&e)).collect(),
                ));
            }
            if let Ok(d) = o.cast_exact::<PyDict>() {
                let paires = d.iter();
                return Ok(Forme::Dictionnaire(
                    paires
                        .map(|(c, v)| (depuis_python(&c), depuis_python(&v)))
                        .collect(),
                ));
            }
            let ecrit = if texte { o.str()? } else { o.repr()? };
            Ok(Forme::Texte(ecrit.to_string_lossy().into_owned()))
        })
    }

    fn format(&self, v: &Valeur, format: &str) -> Resultat<String> {
        avec(|py| {
            let f = py.import("builtins")?.getattr("format")?;
            f.call1((vers_python(py, v)?, format))?.extract()
        })
    }

    fn interne(&self, f: Interne, positions: &[Valeur], nommes: &[Nommee]) -> Resultat<Valeur> {
        valeur(|py| {
            conversion::interne(py, f)?
                .call(tuple(py, positions)?, options(&dictionnaire(py, nommes)?))
        })
    }

    fn iterer(&self, v: &Valeur) -> Resultat<Valeur> {
        valeur(|py| outils(py).iterer.bind(py).call1((vers_python(py, v)?,)))
    }

    fn suivant(&self, iterateur: &Valeur) -> Resultat<Option<Valeur>> {
        avec(|py| {
            let mut suite = vers_python(py, iterateur)?.cast_into::<PyIterator>()?;
            suite
                .next()
                .map(|o| o.map(|o| depuis_python(&o)))
                .transpose()
        })
    }

    fn parent(&self, classe: &Valeur, objet: &Valeur) -> Resultat<Valeur> {
        valeur(|py| {
            let parent = py.import("builtins")?.getattr("super")?;
            parent.call1((vers_python(py, classe)?, vers_python(py, objet)?))
        })
    }

    fn creer_classe(
        &self,
        nom: &str,
        bases: &[Valeur],
        nommes: &[Nommee],
        membres: &Table,
        annotations: &[Nommee],
    ) -> Resultat<Valeur> {
        valeur(|py| {
            nouvelle_classe(
                py,
                nom,
                tuple(py, bases)?,
                dictionnaire(py, nommes)?,
                membres,
                annotations,
            )
        })
    }

    fn lever(&self, v: &Valeur) -> Box<Erreur> {
        let levee = avec(|py| {
            let mut o = vers_python(py, v)?;
            if o.is_instance_of::<PyType>() {
                o = o.call0()?;
            }
            if o.is_instance_of::<PyBaseException>() {
                return Err(PyErr::from_value(o));
            }
            Ok(o.str()?.to_string())
        });
        match levee {
            Ok(message) => Erreur::ailleurs(Genre::Programme, message).into(),
            Err(erreur) => erreur,
        }
    }

    fn correspond(&self, erreur: &Erreur, types: &Valeur) -> Resultat<bool> {
        avec(|py| exception(py, erreur)?.is_instance(&vers_python(py, types)?))
    }

    fn entrer(&self, v: &Valeur) -> Resultat<Valeur> {
        valeur(|py| outils(py).entrer.bind(py).call1((vers_python(py, v)?,)))
    }

    fn sortir(&self, v: &Valeur, erreur: Option<&Erreur>) -> Resultat<bool> {
        avec(|py| {
            let e = erreur.map(|e| exception(py, e)).transpose()?;
            let f = outils(py).sortir.bind(py);
            f.call1((vers_python(py, v)?, e))?.extract()
        })
    }

    fn respirer(&self) -> Resultat<()> {
        avec(|py| {
            // Rendre puis reprendre le verrou laisse avancer les autres fils.
            py.detach(|| {});
            py.check_signals()?;
            if INTERROMPU.swap(false, Ordering::Relaxed) {
                return Err(PyKeyboardInterrupt::new_err(()));
            }
            Ok(())
        })
    }

    fn plancher(&self) -> usize {
        pile::plancher()
    }

    fn relayer(&self, travail: &mut dyn FnMut()) {
        // SAFETY : la durée de vie est effacée, mais ce fil attend la fin de
        // l'autre avant de rendre `travail` à son propriétaire.
        let travail: *mut (dyn FnMut() + 'static) =
            unsafe { std::mem::transmute(travail as *mut dyn FnMut()) };
        Python::attach(|py| {
            let pret = Secret(travail);
            let prete = PyCFunction::new_closure(py, None, None, move |_, _| {
                let pret = &pret;
                // SAFETY : voir plus haut ; Python n'appelle cette fonction
                // qu'une fois, depuis le fil lancé ci-dessous.
                unsafe { (*pret.0)() };
            })
            .and_then(|f| outils(py).relayer.bind(py).call1((f,)));
            let Ok(prete) = prete.map(Bound::unbind) else {
                return;
            };
            let (fini, attendre) = channel::<()>();
            let fil = std::thread::Builder::new()
                .stack_size(feron::PILE)
                .spawn(move || {
                    Python::attach(|py| {
                        let _ = prete.call0(py);
                        drop(prete);
                    });
                    drop(fini);
                });
            let Ok(fil) = fil else { return };
            // Python ne signale Ctrl+C qu'au fil principal, celui qui attend.
            loop {
                let attendre = Secret(&attendre);
                let etat =
                    py.detach(move || attendre.prendre().recv_timeout(Duration::from_millis(50)));
                if etat != Err(RecvTimeoutError::Timeout) {
                    break;
                }
                if py.check_signals().is_err() {
                    INTERROMPU.store(true, Ordering::Relaxed);
                }
            }
            let _ = py.detach(|| fil.join());
        });
    }
}

fn attribut<'py>(o: &Bound<'py, PyAny>, nom: &str) -> PyResult<Bound<'py, PyAny>> {
    match o.getattr_opt(nom)? {
        Some(a) => Ok(a),
        None => outils(o.py()).attribut.bind(o.py()).call1((o, nom)),
    }
}
