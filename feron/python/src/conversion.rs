//! Passage des valeurs et des erreurs d'un langage à l'autre.
//!
//! Nombres, textes, booléens, `rien` et tuples sont copiés. Tout le reste est
//! partagé : une liste de Feron donnée à Python devient une liste Python, que
//! Feron continue d'utiliser. Un tableau NumPy n'est jamais recopié.

use crate::outils::{outils, Secret, PRINCIPAL};
use feron::ast::{Place, Sorte};
use feron::erreurs::{Erreur, Genre};
use feron::eval::{Donnees, Evaluateur};
use feron::grand::{Grand, BITS_MAX};
use feron::internes::Interne;
use feron::monde::Nommee;
use feron::valeurs::{
    demenager, Classe, Dictionnaire, Externe, Fonction, Liste, Objet as ObjetFeron, Table, Valeur,
};
use pyo3::exceptions as ex;
use pyo3::prelude::*;
use pyo3::types::{
    PyBool, PyBytes, PyDict, PyFloat, PyInt, PyList, PyModule, PySlice, PyString, PyTuple, PyType,
};
use std::any::Any;
use std::rc::Rc;

pub type Resultat<T> = Result<T, Box<Erreur>>;

/// Imbrication de tuples au-delà de laquelle le contenu n'est plus converti.
const PROFONDEUR_MAX: usize = 100;

/// Objet Python tenu par Feron.
pub struct Objet(pub Py<PyAny>);

impl Externe for Objet {
    fn en_tout(&self) -> &dyn Any {
        self
    }

    fn adresse(&self) -> *const () {
        self.0.as_ptr().cast()
    }

    fn nom_type(&self) -> String {
        Python::attach(|py| nom_type(self.0.bind(py)))
    }

    fn texte(&self) -> String {
        Python::attach(|py| match self.0.bind(py).repr() {
            Ok(texte) => texte.to_string(),
            Err(_) => format!("<{}>", self.nom_type()),
        })
    }
}

fn nom_type(o: &Bound<'_, PyAny>) -> String {
    let court = if o.is_exact_instance_of::<PyList>() {
        "liste"
    } else if o.is_exact_instance_of::<PyDict>() {
        "dictionnaire"
    } else if o.is_exact_instance_of::<PyInt>() {
        "entier"
    } else if o.is_exact_instance_of::<PyString>() {
        "texte"
    } else if o.is_exact_instance_of::<PyTuple>() {
        "tuple"
    } else if o.is_instance_of::<PyType>() {
        "classe"
    } else if o.is_instance_of::<PyModule>() {
        "module"
    } else {
        match o.get_type().name() {
            Ok(nom) => {
                let nom = nom.to_string();
                return match nom.as_str() {
                    "function" | "builtin_function_or_method" => "fonction".into(),
                    "method" => "méthode".into(),
                    _ => nom,
                };
            }
            Err(_) => "objet",
        }
    };
    court.into()
}

/// Valeur de Feron emballée pour Python.
#[pyclass(module = "feron", name = "Valeur", frozen)]
pub struct Opaque(pub Secret<Contenu>);

pub enum Contenu {
    Valeur(Valeur),
    /// Erreur accrochée à l'exception qui la représente. Le booléen est vrai
    /// si le programme voyait déjà cette exception comme un objet.
    Erreur(Box<Erreur>, bool),
}

impl Opaque {
    pub fn nouveau(v: Valeur) -> Self {
        Self(Secret(Contenu::Valeur(v)))
    }

    pub fn valeur(&self) -> Valeur {
        match &self.0 .0 {
            Contenu::Valeur(v) => v.clone(),
            Contenu::Erreur(..) => Valeur::Rien,
        }
    }
}

#[pymethods]
impl Opaque {
    #[pyo3(signature = (*positions, **nommes))]
    fn __call__<'py>(
        &self,
        py: Python<'py>,
        positions: &Bound<'py, PyTuple>,
        nommes: Option<&Bound<'py, PyDict>>,
    ) -> PyResult<Bound<'py, PyAny>> {
        appeler(py, &self.valeur(), positions, nommes)
    }

    fn __repr__(&self) -> String {
        match &self.0 .0 {
            Contenu::Valeur(v) => v.representation(),
            Contenu::Erreur(e, _) => e.message.clone(),
        }
    }
}

/// Appelle une valeur de Feron avec des arguments venus de Python.
pub fn appeler<'py>(
    py: Python<'py>,
    f: &Valeur,
    positions: &Bound<'py, PyTuple>,
    nommes: Option<&Bound<'py, PyDict>>,
) -> PyResult<Bound<'py, PyAny>> {
    let mut donnees = Donnees::simples(positions.iter().map(|v| depuis_python(&v)).collect());
    for (nom, valeur) in nommes.into_iter().flat_map(|d| d.iter()) {
        let nom: String = nom.extract()?;
        donnees.nommes.push((nom.into(), depuis_python(&valeur)));
    }
    let Some(principal) = PRINCIPAL.get(py) else {
        return Err(ex::PyRuntimeError::new_err(
            "aucun programme Feron en cours",
        ));
    };
    match Evaluateur::rappeler(f, &principal.0, donnees) {
        Ok(v) => vers_python(py, &v),
        Err(e) => Err(vers_exception(py, &e)),
    }
}

fn externe(o: Bound<'_, PyAny>) -> Valeur {
    Valeur::externe(Objet(o.unbind()))
}

/// L'objet Python que contient une valeur externe.
fn interieur<'py>(py: Python<'py>, v: &Valeur) -> Option<Bound<'py, PyAny>> {
    let Valeur::Externe(x) = v else { return None };
    let objet = x.0.en_tout().downcast_ref::<Objet>()?;
    Some(objet.0.bind(py).clone())
}

// --- De Python vers Feron --------------------------------------------------

pub fn depuis_python(o: &Bound<'_, PyAny>) -> Valeur {
    depuis(o, 0)
}

fn depuis(o: &Bound<'_, PyAny>, profondeur: usize) -> Valeur {
    // Seuls les types exacts sont copiés : np.float64 ou un tuple nommé
    // perdraient leurs méthodes.
    if o.is_none() {
        return Valeur::Rien;
    }
    if o.is_exact_instance_of::<PyFloat>() {
        if let Ok(d) = o.extract() {
            return Valeur::Decimal(d);
        }
    } else if o.is_exact_instance_of::<PyInt>() {
        if let Ok(n) = o.extract() {
            return Valeur::Entier(n);
        }
        if let Some(n) = grand(o) {
            return n;
        }
        // Au-delà de ce que Feron calcule, l'entier reste dans Python.
    } else if o.is_exact_instance_of::<PyBool>() {
        if let Ok(b) = o.extract() {
            return Valeur::Booleen(b);
        }
    } else if o.is_exact_instance_of::<PyString>() {
        if let Ok(t) = o.extract::<String>() {
            return Valeur::texte(t);
        }
    } else if let (Ok(t), true) = (o.cast_exact::<PyTuple>(), profondeur < PROFONDEUR_MAX) {
        return Valeur::tuple(t.iter().map(|e| depuis(&e, profondeur + 1)).collect());
    } else if let Ok(opaque) = o.cast_exact::<Opaque>() {
        return opaque.get().valeur();
    } else if o.get_type().is(outils(o.py()).type_fonction.bind(o.py())) {
        if let Some(f) = jumelle_de(o) {
            return f;
        }
    } else if o.is(o.py().Ellipsis()) {
        return Valeur::Points;
    }
    externe(o.clone())
}

/// Un entier Python de plus de 64 bits, s'il n'est pas démesuré.
fn grand(o: &Bound<'_, PyAny>) -> Option<Valeur> {
    let bits: usize = o.call_method0("bit_length").ok()?.extract().ok()?;
    if bits > BITS_MAX {
        return None;
    }
    let options = PyDict::new(o.py());
    options.set_item("signed", true).ok()?;
    let octets = o.call_method("to_bytes", (bits / 8 + 1, "little"), Some(&options));
    let octets = octets.ok()?;
    let octets = octets.cast::<PyBytes>().ok()?;
    Some(Grand::depuis_octets(octets.as_bytes()).en_valeur())
}

/// La fonction Feron dont `o` est la version Python.
fn jumelle_de(o: &Bound<'_, PyAny>) -> Option<Valeur> {
    let marque = o.getattr_opt("__feron__").ok()??;
    let valeur = marque.cast_exact::<Opaque>().ok()?.get().valeur();
    let Valeur::Fonction(f) = &valeur else {
        return None;
    };
    // functools.wraps recopie la marque sur une autre fonction : seule celle
    // que Feron a créée compte.
    let connue = f.jumelle.borrow().clone();
    if !tenue(o.py(), connue.as_ref()?)?.is(o) {
        return None;
    }
    // Une bibliothèque a noté quelque chose sur la fonction : elle doit vivre
    // aussi longtemps que la fonction Feron.
    let notes = o.getattr("__dict__").ok()?;
    if notes.cast::<PyDict>().is_ok_and(|d| d.len() > 1) {
        let ancienne = f.jumelle.replace(Some(externe(o.clone())));
        drop(ancienne);
    }
    Some(valeur)
}

/// Une jumelle est tenue faiblement : elle contient la fonction Feron, et se
/// tenir l'une l'autre les empêcherait de disparaître.
fn tenue<'py>(py: Python<'py>, v: &Valeur) -> Option<Bound<'py, PyAny>> {
    let o = interieur(py, v)?;
    if o.get_type().is(outils(py).type_fonction.bind(py)) {
        return Some(o);
    }
    o.call0().ok().filter(|f| !f.is_none())
}

// --- De Feron vers Python --------------------------------------------------

/// Collection créée vide, à remplir : une structure peut se contenir.
enum Attente {
    Liste(Rc<Liste>),
    Dictionnaire(Rc<Dictionnaire>),
    Objet(Rc<ObjetFeron>),
}

pub fn vers_python<'py>(py: Python<'py>, v: &Valeur) -> PyResult<Bound<'py, PyAny>> {
    let mut attentes = Vec::new();
    let resultat = convertir(py, v, 0, &mut attentes)?;
    while let Some(attente) = attentes.pop() {
        remplir(py, attente, &mut attentes)?;
    }
    Ok(resultat)
}

pub fn tuple<'py>(py: Python<'py>, valeurs: &[Valeur]) -> PyResult<Bound<'py, PyTuple>> {
    let objets: Vec<_> = valeurs
        .iter()
        .map(|v| vers_python(py, v))
        .collect::<PyResult<_>>()?;
    PyTuple::new(py, objets)
}

pub fn dictionnaire<'py>(py: Python<'py>, nommes: &[Nommee]) -> PyResult<Bound<'py, PyDict>> {
    let d = PyDict::new(py);
    for (nom, valeur) in nommes {
        d.set_item(&**nom, vers_python(py, valeur)?)?;
    }
    Ok(d)
}

fn convertir<'py>(
    py: Python<'py>,
    v: &Valeur,
    profondeur: usize,
    attentes: &mut Vec<Attente>,
) -> PyResult<Bound<'py, PyAny>> {
    if let Some(o) = v.ailleurs().and_then(|x| interieur(py, x)) {
        return Ok(o);
    }
    Ok(match v {
        Valeur::Entier(n) => n.into_pyobject(py)?.into_any(),
        Valeur::Grand(n) => {
            // Par les octets : Python refuse de lire un texte de plus de 4300
            // chiffres.
            let options = PyDict::new(py);
            options.set_item("signed", true)?;
            let octets = PyBytes::new(py, &n.octets());
            let entier = py.get_type::<PyInt>();
            entier.call_method("from_bytes", (octets, "little"), Some(&options))?
        }
        Valeur::Decimal(d) => d.into_pyobject(py)?.into_any(),
        Valeur::Exact(x) => {
            let decimal = PyModule::import(py, "decimal")?.getattr("Decimal")?;
            decimal.call1((x.to_string(),))?
        }
        Valeur::Texte(t) => PyString::new(py, t).into_any(),
        Valeur::Booleen(b) => PyBool::new(py, *b).to_owned().into_any(),
        Valeur::Rien => py.None().into_bound(py),
        Valeur::Points => py.Ellipsis().into_bound(py),
        Valeur::Liste(l) => {
            let o = PyList::empty(py).into_any();
            demenager();
            let _ = l.1.set(externe(o.clone()));
            attentes.push(Attente::Liste(l.clone()));
            o
        }
        Valeur::Dictionnaire(d) => {
            let o = PyDict::new(py).into_any();
            demenager();
            let _ = d.1.set(externe(o.clone()));
            attentes.push(Attente::Dictionnaire(d.clone()));
            o
        }
        Valeur::Tuple(t) if profondeur < PROFONDEUR_MAX => {
            let objets: Vec<_> =
                t.0.iter()
                    .map(|v| convertir(py, v, profondeur + 1, attentes))
                    .collect::<PyResult<_>>()?;
            PyTuple::new(py, objets)?.into_any()
        }
        // Python ne connaît ni les membres privés ni les constantes : il ne
        // reçoit de ces objets qu'une poignée fermée.
        Valeur::Objet(o) if o.classe.est_gardee() => {
            Opaque::nouveau(v.clone()).into_pyobject(py)?.into_any()
        }
        Valeur::Classe(c) if c.est_gardee() => {
            Opaque::nouveau(v.clone()).into_pyobject(py)?.into_any()
        }
        Valeur::Objet(o) => {
            let classe = classe(py, &o.classe)?;
            let objet = outils(py).vide.bind(py).call1((classe,))?;
            demenager();
            let _ = o.ailleurs.set(externe(objet.clone()));
            attentes.push(Attente::Objet(o.clone()));
            objet
        }
        Valeur::Classe(c) => classe(py, c)?,
        Valeur::Fonction(f) => fonction(py, v, f)?,
        Valeur::Methode(m) => {
            let objet = convertir(py, &m.0, profondeur, attentes)?;
            let fonction = convertir(py, &m.1, profondeur, attentes)?;
            py.import("types")?
                .getattr("MethodType")?
                .call1((fonction, objet))?
        }
        Valeur::Descripteur(d) => {
            let genre = interne(py, d.0)?;
            genre.call1((convertir(py, &d.1, profondeur, attentes)?,))?
        }
        Valeur::Interne(i) => match interne(py, *i) {
            Ok(o) if i.est_type() || matches!(i, Interne::Intervalle | Interne::Longueur) => o,
            _ => Opaque::nouveau(v.clone()).into_pyobject(py)?.into_any(),
        },
        Valeur::Module(m) => {
            let opaque = Opaque::nouveau(v.clone());
            outils(py).module.bind(py).call1((opaque, &*m.nom))?
        }
        Valeur::Intervalle(i) => {
            interne(py, Interne::Intervalle)?.call1((i.debut, i.fin, i.pas))?
        }
        Valeur::Tranche(t) => {
            let bornes = [&t[0], &t[1], &t[2]].map(|v| convertir(py, v, profondeur, attentes));
            let [a, b, c] = bornes;
            py.get_type::<PySlice>().call1((a?, b?, c?))?
        }
        _ => Opaque::nouveau(v.clone()).into_pyobject(py)?.into_any(),
    })
}

/// Équivalent Python d'une fonction fournie par Feron.
pub fn interne(py: Python<'_>, i: Interne) -> PyResult<Bound<'_, PyAny>> {
    outils(py).INTERNES.bind(py).get_item(i.nom())
}

fn remplir(py: Python<'_>, attente: Attente, attentes: &mut Vec<Attente>) -> PyResult<()> {
    match attente {
        Attente::Liste(l) => {
            let Some(o) = l.1.get().and_then(|x| interieur(py, x)) else {
                return Ok(());
            };
            let o = o.cast_into::<PyList>()?;
            let valeurs = l.0.take();
            for v in &valeurs {
                o.append(convertir(py, v, 0, attentes)?)?;
            }
        }
        Attente::Dictionnaire(d) => {
            let Some(o) = d.1.get().and_then(|x| interieur(py, x)) else {
                return Ok(());
            };
            let contenu = d.0.take();
            for (cle, valeur) in contenu.paires() {
                let cle = convertir(py, cle, 0, attentes)?;
                o.set_item(cle, convertir(py, valeur, 0, attentes)?)?;
            }
        }
        Attente::Objet(objet) => {
            let Some(o) = objet.ailleurs.get().and_then(|x| interieur(py, x)) else {
                return Ok(());
            };
            let Table(attributs) = objet.attributs.take();
            let espace = o.getattr("__dict__")?;
            for (nom, valeur) in &attributs {
                let valeur = convertir(py, valeur, 0, attentes)?;
                if objet.classe.genre.is_some() && &**nom == "args" {
                    o.setattr("args", valeur)?;
                } else {
                    espace.set_item(&**nom, valeur)?;
                }
            }
        }
    }
    Ok(())
}

fn fonction<'py>(py: Python<'py>, v: &Valeur, f: &Rc<Fonction>) -> PyResult<Bound<'py, PyAny>> {
    let connue = f.jumelle.borrow().clone();
    if let Some(o) = connue.and_then(|c| tenue(py, &c)) {
        return Ok(o);
    }
    let d = &f.definition;
    let mut parametres = Vec::new();
    let mut defauts = Vec::new();
    for (i, p) in d.parametres.iter().enumerate() {
        let defaut = f.defauts.get(i).and_then(Option::as_ref);
        let place = match p.place {
            Place::Normale => 0,
            Place::Reste => 1,
            Place::Nommee => 2,
            Place::Options => 3,
        };
        parametres.push((&*p.nom, place, defaut.is_some()));
        defauts.push(match defaut {
            Some(v) => vers_python(py, v)?,
            None => py.None().into_bound(py),
        });
    }
    let nom = if d.nom.is_empty() {
        "<anonyme>"
    } else {
        &*d.nom
    };
    let ligne = d.corps.first().map_or(1, |i| i.etendue.ligne);
    let fichier = match d.source.nom.as_str() {
        "" => "<feron>",
        nom => nom,
    };
    let o = outils(py).fonction.bind(py).call1((
        Opaque::nouveau(v.clone()),
        nom,
        &*f.module.nom,
        d.documentation().map(|t| t.as_str()),
        PyTuple::new(py, parametres)?,
        PyTuple::new(py, defauts)?,
        dictionnaire(py, &f.annotations)?,
        d.sorte == Sorte::Asynchrone,
        fichier,
        ligne,
    ))?;
    let faible = py.import("weakref")?.getattr("ref")?.call1((&o,))?;
    let ancienne = f.jumelle.replace(Some(externe(faible)));
    drop(ancienne);
    Ok(o)
}

/// Garde la jumelle d'une fonction aussi longtemps que celle-ci.
pub fn retenir(v: &Valeur, o: &Bound<'_, PyAny>) {
    if let Valeur::Fonction(f) = v {
        let ancienne = f.jumelle.replace(Some(externe(o.clone())));
        drop(ancienne);
    }
}

fn classe<'py>(py: Python<'py>, c: &Rc<Classe>) -> PyResult<Bound<'py, PyAny>> {
    if let Some(o) = c.ailleurs.get().and_then(|x| interieur(py, x)) {
        return Ok(o);
    }
    if c.fournie {
        let genre = match &*c.nom {
            "Erreur" => Genre::Programme,
            _ => c.genre.unwrap_or(Genre::Programme),
        };
        return Ok(type_exception(py, genre).into_any());
    }
    let bases: Vec<_> = c
        .bases
        .iter()
        .map(|b| classe(py, b))
        .collect::<PyResult<_>>()?;
    let membres = c.membres.borrow().clone();
    let o = nouvelle_classe(
        py,
        &c.nom,
        PyTuple::new(py, bases)?,
        PyDict::new(py),
        &membres,
        &c.annotations,
    )?;
    let _ = c.ailleurs.set(externe(o.clone()));
    Ok(o)
}

pub fn nouvelle_classe<'py>(
    py: Python<'py>,
    nom: &str,
    bases: Bound<'py, PyTuple>,
    options: Bound<'py, PyDict>,
    membres: &Table,
    annotations: &[Nommee],
) -> PyResult<Bound<'py, PyAny>> {
    let module = membres.0.iter().find_map(|(_, v)| match v {
        Valeur::Fonction(f) => Some(f.module.nom.clone()),
        _ => None,
    });
    outils(py).classe.bind(py).call1((
        nom,
        module.as_deref().unwrap_or("__main__"),
        bases,
        options,
        dictionnaire(py, &membres.0)?,
        dictionnaire(py, annotations)?,
    ))
}

// --- Erreurs ---------------------------------------------------------------

fn type_exception(py: Python<'_>, genre: Genre) -> Bound<'_, PyType> {
    match genre {
        Genre::Type => py.get_type::<ex::PyTypeError>(),
        Genre::Nom => py.get_type::<ex::PyNameError>(),
        Genre::Calcul => py.get_type::<ex::PyArithmeticError>(),
        Genre::Acces => py.get_type::<ex::PyLookupError>(),
        Genre::Attribut => py.get_type::<ex::PyAttributeError>(),
        Genre::Import => py.get_type::<ex::PyImportError>(),
        Genre::Fichier | Genre::Sortie => py.get_type::<ex::PyOSError>(),
        Genre::Valeur => py.get_type::<ex::PyValueError>(),
        Genre::Limite => py.get_type::<ex::PyRecursionError>(),
        Genre::Contrat => py.get_type::<ex::PyAssertionError>(),
        Genre::Lexicale | Genre::Syntaxe => py.get_type::<ex::PySyntaxError>(),
        Genre::Interruption => py.get_type::<ex::PyKeyboardInterrupt>(),
        // Un avertissement de `verifier` n'arrive jamais ici : rien ne s'exécute.
        Genre::Programme | Genre::Python | Genre::Langage | Genre::Avertissement => {
            py.get_type::<ex::PyException>()
        }
    }
}

/// L'exception qui représente une erreur Feron dans du code Python. L'erreur
/// d'origine y est accrochée : si elle revient, rien n'est perdu.
pub fn vers_exception(py: Python<'_>, e: &Erreur) -> PyErr {
    match exception(py, e) {
        Ok(o) => PyErr::from_value(o),
        Err(autre) => autre,
    }
}

pub fn exception<'py>(py: Python<'py>, e: &Erreur) -> PyResult<Bound<'py, PyAny>> {
    if let Some(code) = e.code_de_sortie() {
        return py.get_type::<ex::PySystemExit>().call1((code,));
    }
    let objet = match &e.exception {
        Some(x) => Some(vers_python(py, &x.valeur)?),
        None => None,
    };
    let connue = objet.filter(|o| o.is_instance_of::<ex::PyBaseException>());
    let avec_objet = connue.is_some();
    let o = match connue {
        Some(o) => o,
        None => type_exception(py, e.genre).call1((&e.message,))?,
    };
    let nouvelle = o.getattr_opt("_feron")?.is_none();
    let mut copie = Box::new(e.clone());
    if avec_objet {
        copie.exception = None;
    }
    // Certaines exceptions refusent un nouvel attribut : l'erreur voyage alors
    // sans son endroit d'origine.
    let _ = o.setattr("_feron", Opaque(Secret(Contenu::Erreur(copie, avec_objet))));
    if nouvelle && e.trace.is_some() && e.etendue.ligne > 0 {
        let note = e.afficher("", "programme");
        let _ = outils(py).annoter.bind(py).call1((&o, note));
    }
    Ok(o)
}

/// Erreur Feron correspondant à une exception Python.
pub fn depuis_exception(py: Python<'_>, e: PyErr) -> Box<Erreur> {
    let o = e.into_value(py).into_bound(py).into_any();
    if let Ok(Some(marque)) = o.getattr_opt("_feron") {
        if let Ok(opaque) = marque.cast_exact::<Opaque>() {
            if let Contenu::Erreur(erreur, avec_objet) = &opaque.get().0 .0 {
                let mut erreur = erreur.clone();
                if *avec_objet {
                    let (_, python, _) = decrire(py, &o);
                    erreur = Box::new(erreur.avec_exception(externe(o), Some(python)));
                }
                return erreur;
            }
        }
    }
    if o.is_instance_of::<ex::PySystemExit>() {
        let code = o.getattr("code").ok();
        let code = code.map_or(Valeur::Rien, |c| depuis_python(&c));
        let code = match code {
            Valeur::Rien => 0,
            Valeur::Entier(n) => n,
            autre => {
                feron::commande::signaler(&autre.representation());
                1
            }
        };
        let erreur = Erreur::ailleurs(Genre::Interruption, "le programme s'est terminé");
        return Box::new(erreur.avec_exception(Valeur::Entier(code), None));
    }
    let (message, python, aide) = decrire(py, &o);
    let mut erreur = if o.is_instance_of::<ex::PyKeyboardInterrupt>() {
        Erreur::ailleurs(Genre::Interruption, "arrêt demandé avec Ctrl+C")
    } else {
        Erreur::ailleurs(genre(&o), message)
    };
    erreur.aide = aide;
    Box::new(erreur.avec_exception(externe(o), Some(python)))
}

fn decrire(py: Python<'_>, o: &Bound<'_, PyAny>) -> (String, String, Option<String>) {
    let decrite = outils(py).decrire.bind(py).call1((o,));
    decrite
        .and_then(|d| d.extract())
        .unwrap_or_else(|_| ("erreur sans description".into(), nom_type(o), None))
}

fn genre(o: &Bound<'_, PyAny>) -> Genre {
    macro_rules! premier {
        ($($($type:ident)|+ => $genre:ident),* $(,)?) => {
            $(if $(o.is_instance_of::<ex::$type>())||+ { return Genre::$genre; })*
        };
    }
    premier! {
        PyValueError => Valeur,
        PyTypeError => Type,
        PyLookupError => Acces,
        PyArithmeticError => Calcul,
        PyNameError => Nom,
        PyAttributeError => Attribut,
        PyImportError => Import,
        PyOSError => Fichier,
        PyRecursionError | PyMemoryError => Limite,
    }
    // Annulation d'une tâche, fermeture d'un générateur : `sauf` les laisse
    // passer, comme `except Exception`.
    if o.is_instance_of::<ex::PyException>() {
        Genre::Python
    } else {
        Genre::Interruption
    }
}
