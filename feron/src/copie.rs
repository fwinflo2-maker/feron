//! Copie de valeurs d'un interpréteur à un autre.
//!
//! Une valeur de Feron ne change pas de fil : ses références se comptent sans
//! protection. Une tâche de `parallèle` reçoit donc une copie de ce qu'elle
//! lit. Ce fichier écrit les valeurs sous une forme sans aucune référence,
//! puis les reconstruit de l'autre côté : ce qui était partagé le reste, un
//! cercle redevient un cercle.
//!
//! Une fonction ne se copie pas instruction par instruction : l'autre fil relit
//! le texte où elle est écrite et y prend la définition de même rang. Avec elle
//! viennent les variables du module qu'elle lit, et celles-là seulement. Une
//! fonction, une classe ou un module du programme qui revient d'une tâche
//! redevient l'original.
//!
//! Tout est fait sans récursion : une valeur très imbriquée n'épuise pas la
//! pile.

use crate::ast::{Definition, Source};
use crate::erreurs::{Erreur, Etendue, Genre};
use crate::eval::{Evaluateur, Resultat};
use crate::exact::Exact;
use crate::grand::Grand;
use crate::internes::Interne;
use crate::modele::{est_enumeration, CopieModele, Marques, Modele};
use crate::monde::{Module, Monde};
use crate::operations::cle;
use crate::ramasseur::relie;
use crate::valeurs::{Case, Classe, Dico, Fonction, Intervalle, Table, Valeur};
use std::cell::{OnceCell, RefCell};
use std::collections::{HashMap, HashSet};
use std::rc::Rc;

/// Une valeur : simple, ou rangée ailleurs dans la copie.
#[derive(Clone, Copy)]
pub(crate) enum Repere {
    Entier(i64),
    Decimal(f64),
    Booleen(bool),
    Rien,
    Points,
    Interne(Interne),
    /// Rang dans [`Copie::elements`].
    Place(usize),
    /// Fonction, classe ou module que le programme a lui-même envoyé : rang
    /// dans la copie de départ.
    Original(usize),
}

type Nommes = Vec<(String, Repere)>;

enum Element {
    Grand(Grand),
    Exact(Exact),
    Texte(String),
    Liste(Vec<Repere>),
    Tuple(Vec<Repere>),
    Dictionnaire(Vec<(Repere, Repere)>),
    Intervalle(i64, i64, i64),
    Fonction {
        source: usize,
        numero: usize,
        nom: String,
        captures: Vec<usize>,
        defauts: Vec<Option<Repere>>,
        module: usize,
        modele: Option<usize>,
        formule: bool,
    },
    Classe {
        nom: String,
        bases: Vec<Repere>,
        ancetres: Vec<Repere>,
        membres: Nommes,
        genre: Option<Genre>,
        modele: Option<usize>,
    },
    /// Classe d'erreur que Feron fournit.
    Fournie(String),
    Objet {
        classe: Repere,
        attributs: Nommes,
    },
    Methode(Repere, Repere),
    Parent(Repere, Repere),
    Descripteur(Interne, Repere),
    Tranche([Repere; 3]),
    Module {
        nom: String,
        /// Une variable qui ne se copie pas garde la raison : la lire donne une
        /// erreur, l'ignorer n'en donne pas.
        globales: Vec<(String, Result<Repere, String>)>,
    },
    /// Variable partagée entre une fonction et celles qu'elle contient.
    Case(Option<Repere>),
}

impl Element {
    /// Ce qui doit exister avant de créer l'élément.
    fn avant(&self) -> Vec<Repere> {
        match self {
            Element::Tuple(t) => t.clone(),
            Element::Fonction {
                captures,
                defauts,
                module,
                ..
            } => captures
                .iter()
                .chain([module])
                .map(|place| Repere::Place(*place))
                .chain(defauts.iter().flatten().copied())
                .collect(),
            Element::Classe {
                bases, ancetres, ..
            } => bases.iter().chain(ancetres).copied().collect(),
            Element::Objet { classe, .. } => vec![*classe],
            Element::Methode(a, b) | Element::Parent(a, b) => vec![*a, *b],
            Element::Descripteur(_, a) => vec![*a],
            Element::Tranche(t) => t.to_vec(),
            _ => Vec::new(),
        }
    }

    /// Ce qui le remplit une fois créé : c'est par là qu'un cercle passe.
    fn apres(&self) -> Vec<Repere> {
        let seconds = |nommes: &Nommes| nommes.iter().map(|(_, r)| *r).collect();
        match self {
            Element::Liste(l) => l.clone(),
            Element::Dictionnaire(d) => d.iter().flat_map(|(c, v)| [*c, *v]).collect(),
            Element::Classe { membres, .. } => seconds(membres),
            Element::Objet { attributs, .. } => seconds(attributs),
            Element::Module { globales, .. } => globales
                .iter()
                .filter_map(|(_, r)| r.as_ref().ok().copied())
                .collect(),
            Element::Case(contenu) => contenu.iter().copied().collect(),
            _ => Vec::new(),
        }
    }

    fn est_definition(&self) -> bool {
        matches!(
            self,
            Element::Fonction { .. } | Element::Classe { .. } | Element::Module { .. }
        )
    }
}

/// Des valeurs prêtes à changer de fil.
#[derive(Default)]
pub(crate) struct Copie {
    elements: Vec<Element>,
    /// Textes des programmes et des modules, avec leur nom.
    sources: Vec<(String, String)>,
    modeles: Vec<CopieModele>,
    /// Vrai pour ce que toutes les tâches se partagent.
    communs: Vec<bool>,
}

/// Erreur prête à changer de fil.
pub(crate) struct CopieErreur {
    genre: Genre,
    message: String,
    aide: Option<String>,
    etendue: Etendue,
    trace: Option<CopieTrace>,
    exception: Option<(Copie, Repere, Option<String>)>,
}

struct CopieTrace {
    /// Rang d'un texte envoyé par le programme, sinon le texte lui-même.
    source: Result<usize, (String, String)>,
    appels: Vec<(String, usize)>,
    omis: usize,
}

/// Valeur lue : la garder retient son adresse, qu'aucune autre ne peut prendre.
enum Lu {
    Valeur(Valeur),
    /// Seulement retenue.
    Case {
        _case: Case,
    },
}

/// Ce que le programme garde pour retrouver ses propres définitions.
#[derive(Default)]
pub(crate) struct Originaux {
    /// Un par élément de la copie, au même rang.
    lus: Vec<Lu>,
    sources: Vec<Rc<Source>>,
    modeles: Vec<Rc<Modele>>,
    /// Valeurs lues chez Python, qui n'existent nulle part ailleurs.
    empruntees: Vec<Valeur>,
}

/// Valeurs reçues qui viennent du programme : adresse, rang dans la copie.
type Origines = HashMap<*const (), usize>;

/// Écrit des valeurs dans une copie.
pub(crate) struct Depart<'a> {
    evaluateur: &'a mut Evaluateur,
    e: Etendue,
    copie: Copie,
    originaux: Originaux,
    vus: HashMap<*const (), usize>,
    modeles: HashMap<*const (), usize>,
    /// Valeurs dont la place est prise et le contenu à écrire.
    a_faire: Vec<(usize, Valeur)>,
    cases: Vec<(usize, Case)>,
    /// Variables de module dont une fonction a besoin.
    demandes: Vec<(usize, Rc<Module>, Rc<str>)>,
    demandees: HashSet<(usize, Rc<str>)>,
    /// Présent si ces valeurs reviennent d'une tâche.
    origines: Option<&'a Origines>,
}

fn quoi(v: &Valeur) -> String {
    match v {
        Valeur::Externe(x) if x.0.pont().is_some() => {
            format!("{}, qui appartient à un autre langage,", v.article())
        }
        Valeur::Externe(_) => format!("{}, qui appartient à Python,", v.article()),
        _ => v.article(),
    }
}

impl<'a> Depart<'a> {
    pub fn nouveau(evaluateur: &'a mut Evaluateur, e: Etendue) -> Self {
        Self {
            evaluateur,
            e,
            copie: Copie::default(),
            originaux: Originaux::default(),
            vus: HashMap::new(),
            modeles: HashMap::new(),
            a_faire: Vec::new(),
            cases: Vec::new(),
            demandes: Vec::new(),
            demandees: HashSet::new(),
            origines: None,
        }
    }

    fn retour(evaluateur: &'a mut Evaluateur, origines: &'a Origines, e: Etendue) -> Self {
        Self {
            origines: Some(origines),
            ..Self::nouveau(evaluateur, e)
        }
    }

    /// Copie une valeur et tout ce qu'elle contient. L'erreur dit ce qui ne se
    /// copie pas.
    pub fn copier(&mut self, v: &Valeur) -> Resultat<Result<Repere, String>> {
        let (lus, cases) = (self.originaux.lus.len(), self.cases.len());
        let (modeles, demandes) = (self.copie.modeles.len(), self.demandes.len());
        let resultat = self.essayer(v);
        if matches!(resultat, Ok(Err(_))) {
            // Rien ne reste d'un essai manqué : la suite pourrait y renvoyer.
            self.a_faire.clear();
            self.cases.truncate(cases);
            self.copie.elements.truncate(lus);
            self.originaux.lus.truncate(lus);
            self.copie.modeles.truncate(modeles);
            self.originaux.modeles.truncate(modeles);
            self.vus.retain(|_, place| *place < lus);
            self.modeles.retain(|_, place| *place < modeles);
            for (place, _, nom) in self.demandes.drain(demandes..) {
                self.demandees.remove(&(place, nom));
            }
        }
        resultat
    }

    fn essayer(&mut self, v: &Valeur) -> Resultat<Result<Repere, String>> {
        let repere = match self.repere(v) {
            Ok(repere) => repere,
            Err(refus) => return Ok(Err(refus)),
        };
        loop {
            let fait = if let Some((place, v)) = self.a_faire.pop() {
                self.ecrire(place, &v)?
            } else if let Some((place, case)) = self.cases.pop() {
                let contenu = case.borrow().clone();
                contenu
                    .map(|v| self.repere(&v))
                    .transpose()
                    .map(|r| self.copie.elements[place] = Element::Case(r))
            } else {
                return Ok(Ok(repere));
            };
            if let Err(refus) = fait {
                return Ok(Err(refus));
            }
        }
    }

    fn reserver(&mut self, adresse: *const (), lu: Lu) -> usize {
        let place = self.copie.elements.len();
        self.copie.elements.push(Element::Case(None));
        self.originaux.lus.push(lu);
        self.vus.insert(adresse, place);
        place
    }

    /// Place d'une valeur dans la copie ; son contenu s'écrira plus tard.
    fn repere(&mut self, v: &Valeur) -> Result<Repere, String> {
        let adresse: *const () = match v {
            Valeur::Entier(n) => return Ok(Repere::Entier(*n)),
            Valeur::Decimal(d) => return Ok(Repere::Decimal(*d)),
            Valeur::Booleen(b) => return Ok(Repere::Booleen(*b)),
            Valeur::Rien => return Ok(Repere::Rien),
            Valeur::Points => return Ok(Repere::Points),
            Valeur::Interne(i) => return Ok(Repere::Interne(*i)),
            Valeur::Grand(x) => Rc::as_ptr(x).cast(),
            Valeur::Exact(x) => Rc::as_ptr(x).cast(),
            Valeur::Texte(x) => Rc::as_ptr(x).cast(),
            Valeur::Liste(x) => Rc::as_ptr(x).cast(),
            Valeur::Tuple(x) => Rc::as_ptr(x).cast(),
            Valeur::Dictionnaire(x) => Rc::as_ptr(x).cast(),
            Valeur::Intervalle(x) => Rc::as_ptr(x).cast(),
            Valeur::Fonction(x) | Valeur::Formule(x) => Rc::as_ptr(x).cast(),
            Valeur::Classe(x) => Rc::as_ptr(x).cast(),
            Valeur::Objet(x) => Rc::as_ptr(x).cast(),
            Valeur::Methode(x) | Valeur::Parent(x) => Rc::as_ptr(x).cast(),
            Valeur::Descripteur(x) => Rc::as_ptr(x).cast(),
            Valeur::Tranche(x) => Rc::as_ptr(x).cast(),
            Valeur::Module(x) => Rc::as_ptr(x).cast(),
            Valeur::Externe(x) => x.0.adresse(),
        };
        if let Some(place) = self.origines.and_then(|o| o.get(&adresse)) {
            return Ok(Repere::Original(*place));
        }
        if let Some(place) = self.vus.get(&adresse).copied() {
            if let Valeur::Module(m) = v {
                self.demander_tout(place, m);
            }
            return Ok(Repere::Place(place));
        }
        if self.origines.is_some() {
            let nee = match v {
                Valeur::Fonction(_) | Valeur::Formule(_) => Some("une fonction créée".to_string()),
                Valeur::Classe(c) if !c.fournie => Some(format!("la classe {}, créée", c.nom)),
                Valeur::Module(m) => Some(format!("le module {}, importé", m.nom)),
                _ => None,
            };
            if let Some(nee) = nee {
                return Err(format!("{nee} dans la tâche"));
            }
        }
        let place = self.reserver(adresse, Lu::Valeur(v.clone()));
        self.a_faire.push((place, v.clone()));
        Ok(Repere::Place(place))
    }

    fn reperes(&mut self, valeurs: &[Valeur]) -> Result<Vec<Repere>, String> {
        valeurs.iter().map(|v| self.repere(v)).collect()
    }

    fn nommes(&mut self, table: &Table) -> Result<Nommes, String> {
        let paires = table.0.iter();
        paires
            .map(|(nom, v)| Ok((nom.to_string(), self.repere(v)?)))
            .collect()
    }

    fn module(&mut self, m: &Rc<Module>) -> Result<usize, String> {
        match self.repere(&Valeur::Module(m.clone()))? {
            Repere::Place(place) => Ok(place),
            _ => Err("une fonction du programme".into()),
        }
    }

    fn modele(&mut self, modele: Option<&Rc<Modele>>) -> Option<usize> {
        let modele = modele?;
        let adresse: *const () = Rc::as_ptr(modele).cast();
        if let Some(place) = self.modeles.get(&adresse) {
            return Some(*place);
        }
        let place = self.copie.modeles.len();
        self.copie.modeles.push(modele.emporter());
        self.modeles.insert(adresse, place);
        self.originaux.modeles.push(modele.clone());
        Some(place)
    }

    fn source(&mut self, source: &Rc<Source>) -> usize {
        let connue = self.originaux.rang_source(source);
        connue.unwrap_or_else(|| {
            self.originaux.sources.push(source.clone());
            let texte = (source.nom.clone(), source.texte.clone());
            self.copie.sources.push(texte);
            self.copie.sources.len() - 1
        })
    }

    /// Écrit le contenu d'une valeur à sa place.
    fn ecrire(&mut self, place: usize, v: &Valeur) -> Resultat<Result<(), String>> {
        let element = match v {
            _ if v.est_ailleurs() && !matches!(v, Valeur::Classe(_)) => self.de_python(v)?,
            Valeur::Fonction(f) | Valeur::Formule(f) => {
                self.fonction(f, matches!(v, Valeur::Formule(_)))
            }
            autre => self.element(place, autre),
        };
        Ok(element.map(|element| self.copie.elements[place] = element))
    }

    fn element(&mut self, place: usize, v: &Valeur) -> Result<Element, String> {
        Ok(match v {
            Valeur::Grand(n) => Element::Grand((**n).clone()),
            Valeur::Exact(x) => Element::Exact(**x),
            Valeur::Texte(t) => Element::Texte(t.to_string()),
            Valeur::Liste(l) => Element::Liste(self.reperes(&l.0.borrow())?),
            Valeur::Tuple(t) => Element::Tuple(self.reperes(&t.0)?),
            Valeur::Dictionnaire(d) => {
                let d = d.0.borrow();
                let paires = d.paires();
                Element::Dictionnaire(
                    paires
                        .map(|(c, v)| Ok((self.repere(c)?, self.repere(v)?)))
                        .collect::<Result<_, String>>()?,
                )
            }
            Valeur::Intervalle(i) => Element::Intervalle(i.debut, i.fin, i.pas),
            Valeur::Classe(c) if c.fournie => Element::Fournie(c.nom.to_string()),
            Valeur::Classe(c) => {
                let mut classes = |classes: &[Rc<Classe>]| -> Result<Vec<Repere>, String> {
                    let classes = classes.iter();
                    classes
                        .map(|c| self.repere(&Valeur::Classe(c.clone())))
                        .collect()
                };
                Element::Classe {
                    nom: c.nom.to_string(),
                    bases: classes(&c.bases)?,
                    ancetres: classes(&c.ancetres)?,
                    membres: self.nommes(&c.membres.borrow())?,
                    genre: c.genre,
                    modele: self.modele(c.modele.as_ref()),
                }
            }
            Valeur::Objet(o) => Element::Objet {
                classe: self.repere(&Valeur::Classe(o.classe.clone()))?,
                attributs: self.nommes(&o.attributs.borrow())?,
            },
            Valeur::Methode(m) => Element::Methode(self.repere(&m.0)?, self.repere(&m.1)?),
            Valeur::Parent(p) => Element::Parent(self.repere(&p.0)?, self.repere(&p.1)?),
            Valeur::Descripteur(d) => Element::Descripteur(d.0, self.repere(&d.1)?),
            Valeur::Tranche(t) => {
                let [a, b, c] = &**t;
                Element::Tranche([self.repere(a)?, self.repere(b)?, self.repere(c)?])
            }
            Valeur::Module(m) => {
                self.demander_tout(place, m);
                Element::Module {
                    nom: m.nom.to_string(),
                    globales: Vec::new(),
                }
            }
            autre => return Err(quoi(autre)),
        })
    }

    /// Lu comme une valeur, un module peut servir tout entier.
    fn demander_tout(&mut self, place: usize, module: &Rc<Module>) {
        let globales = module.globales.borrow();
        let mut noms: Vec<Rc<str>> = globales.propres().map(Rc::from).collect();
        noms.sort();
        for nom in noms {
            self.demander(place, module, &nom);
        }
    }

    fn demander(&mut self, place: usize, module: &Rc<Module>, nom: &Rc<str>) {
        if self.demandees.insert((place, nom.clone())) {
            self.demandes.push((place, module.clone(), nom.clone()));
        }
    }

    fn fonction(&mut self, f: &Fonction, formule: bool) -> Result<Element, String> {
        let d = &f.definition;
        if d.numero == 0 {
            return Err("une fonction écrite dans le débogueur".into());
        }
        let module = self.module_de(f)?;
        let captures = f.captures.iter().map(|case| self.case(case)).collect();
        let mut defauts = Vec::with_capacity(f.defauts.len());
        for v in &f.defauts {
            defauts.push(v.as_ref().map(|v| self.repere(v)).transpose()?);
        }
        let pris = &d.noms_partages[..d.captures.len().min(d.noms_partages.len())];
        for nom in d.libres.iter().filter(|nom| !pris.contains(nom)) {
            if f.module.globales.borrow().propre(nom).is_some() {
                self.demander(module, &f.module, nom);
            }
        }
        Ok(Element::Fonction {
            source: self.source(&d.source),
            numero: d.numero,
            nom: d.nom.to_string(),
            captures,
            defauts,
            module,
            modele: self.modele(f.modele.as_ref()),
            formule,
        })
    }

    /// Le module d'une fonction, sans demander toutes ses variables.
    fn module_de(&mut self, f: &Fonction) -> Result<usize, String> {
        let adresse: *const () = Rc::as_ptr(&f.module).cast();
        if let Some(place) = self.vus.get(&adresse) {
            return Ok(*place);
        }
        if self.origines.is_some() {
            return self.module(&f.module);
        }
        let place = self.reserver(adresse, Lu::Valeur(Valeur::Module(f.module.clone())));
        self.copie.elements[place] = Element::Module {
            nom: f.module.nom.to_string(),
            globales: Vec::new(),
        };
        Ok(place)
    }

    fn case(&mut self, case: &Case) -> usize {
        let adresse: *const () = Rc::as_ptr(case).cast();
        if let Some(place) = self.vus.get(&adresse) {
            return *place;
        }
        let place = self.reserver(
            adresse,
            Lu::Case {
                _case: case.clone(),
            },
        );
        self.cases.push((place, case.clone()));
        place
    }

    /// Une valeur passée chez Python : son contenu se lit à travers lui.
    fn de_python(&mut self, v: &Valeur) -> Resultat<Result<Element, String>> {
        let e = self.e;
        let retenir = |depart: &mut Self, v: Valeur| {
            let repere = depart.repere(&v);
            depart.originaux.empruntees.push(v);
            repere
        };
        if let (Valeur::Objet(o), Some(pont)) = (v, self.evaluateur.pont()) {
            let classe = match self.repere(&Valeur::Classe(o.classe.clone())) {
                Ok(classe) => classe,
                Err(refus) => return Ok(Err(refus)),
            };
            let espace = v.ailleurs().unwrap_or(v);
            let espace = crate::eval::situe(pont.attribut(espace, "__dict__"), e)?;
            let mut attributs = Vec::new();
            for (nom, valeur) in self.evaluateur.paires(&espace, e)? {
                match (nom, retenir(self, valeur)) {
                    (Valeur::Texte(nom), Ok(repere)) => attributs.push((nom.to_string(), repere)),
                    (_, Err(refus)) => return Ok(Err(refus)),
                    _ => return Ok(Err(quoi(v))),
                }
            }
            return Ok(Ok(Element::Objet { classe, attributs }));
        }
        Ok(match v.nom_type().as_str() {
            "liste" => {
                let elements = self.evaluateur.elements(v, "appliquer", e)?;
                let mut reperes = Vec::with_capacity(elements.len());
                for element in elements {
                    match retenir(self, element) {
                        Ok(repere) => reperes.push(repere),
                        Err(refus) => return Ok(Err(refus)),
                    }
                }
                Ok(Element::Liste(reperes))
            }
            "dictionnaire" => {
                let mut paires = Vec::new();
                for (c, v) in self.evaluateur.paires(v, e)? {
                    match (retenir(self, c), retenir(self, v)) {
                        (Ok(c), Ok(v)) => paires.push((c, v)),
                        (Err(refus), _) | (_, Err(refus)) => return Ok(Err(refus)),
                    }
                }
                Ok(Element::Dictionnaire(paires))
            }
            _ => Err(quoi(v)),
        })
    }

    /// Ajoute les variables que les fonctions copiées lisent, puis distingue ce
    /// que les tâches partagent. `racine` est la fonction à exécuter.
    pub fn finir(mut self, racine: Repere) -> Resultat<(Copie, Originaux)> {
        while let Some((place, module, nom)) = self.demandes.pop() {
            let valeur = module.globales.borrow().propre(&nom).cloned();
            let Some(valeur) = valeur else { continue };
            let copiee = self.copier(&valeur)?;
            if let Element::Module { globales, .. } = &mut self.copie.elements[place] {
                globales.push((nom.to_string(), copiee));
            }
        }
        let elements = &self.copie.elements;
        let mut communs = vec![false; elements.len()];
        let definitions = elements.iter().enumerate();
        let mut pile: Vec<usize> = definitions
            .filter(|(_, element)| element.est_definition())
            .map(|(place, _)| place)
            .collect();
        pile.extend(match racine {
            Repere::Place(place) => Some(place),
            _ => None,
        });
        while let Some(place) = pile.pop() {
            if !std::mem::replace(&mut communs[place], true) {
                let element = &elements[place];
                for suite in element.avant().into_iter().chain(element.apres()) {
                    if let Repere::Place(place) = suite {
                        pile.push(place);
                    }
                }
            }
        }
        self.copie.communs = communs;
        Ok((self.copie, self.originaux))
    }

    /// Écrit la valeur qu'une tâche renvoie.
    pub fn renvoyer(
        evaluateur: &mut Evaluateur,
        arrivee: &Arrivee,
        v: &Valeur,
        e: Etendue,
    ) -> Resultat<Result<(Copie, Repere), String>> {
        let mut depart = Depart::retour(evaluateur, &arrivee.origines, e);
        let repere = depart.copier(v)?;
        Ok(repere.map(|repere| (depart.copie, repere)))
    }

    /// Écrit l'erreur qui a arrêté une tâche.
    pub fn echouer(
        evaluateur: &mut Evaluateur,
        arrivee: &Arrivee,
        erreur: &Erreur,
        e: Etendue,
    ) -> CopieErreur {
        let trace = erreur.source().map(|source| {
            let connue = arrivee.sources.iter().position(|s| Rc::ptr_eq(s, source));
            let trace = erreur.trace.as_ref();
            let appels = trace.map_or(&[][..], |t| &t.appels);
            CopieTrace {
                source: connue.ok_or_else(|| (source.nom.clone(), source.texte.clone())),
                appels: appels.iter().map(|(f, l)| (f.to_string(), *l)).collect(),
                omis: trace.map_or(0, |t| t.omis),
            }
        });
        // Un objet qui ne se copie pas laisse au moins son message.
        let exception = erreur.exception.as_ref().and_then(|x| {
            let copie = Self::renvoyer(evaluateur, arrivee, &x.valeur, e).ok()?;
            copie.ok().map(|(c, r)| (c, r, x.python.clone()))
        });
        CopieErreur {
            genre: erreur.genre,
            message: erreur.message.clone(),
            aide: erreur.aide.clone(),
            etendue: erreur.etendue,
            trace,
            exception,
        }
    }
}

impl Originaux {
    fn rang_source(&self, source: &Rc<Source>) -> Option<usize> {
        self.sources.iter().position(|s| Rc::ptr_eq(s, source))
    }
}

/// Un élément reconstruit.
#[derive(Clone)]
enum Fait {
    Valeur(Valeur),
    Case(Case),
}

/// Définitions d'un texte relu, selon leur rang.
type Relues = HashMap<usize, Rc<Definition>>;

/// Reconstruit des valeurs dans un monde.
pub(crate) struct Arrivee<'a> {
    copie: &'a Copie,
    monde: Rc<Monde>,
    faits: Vec<Option<Fait>>,
    /// Éléments qui ne servent qu'à la tâche en cours.
    passagers: Vec<usize>,
    sources: Vec<Rc<Source>>,
    relues: HashMap<(usize, usize), Relues>,
    modeles: Vec<Option<Rc<Modele>>>,
    marques: Marques,
    origines: Origines,
    /// Présent quand des valeurs reviennent au programme.
    originaux: Option<&'a Originaux>,
}

impl<'a> Arrivee<'a> {
    pub fn nouvelle(copie: &'a Copie, monde: Rc<Monde>) -> Self {
        let sources = copie.sources.iter().map(|(nom, texte)| {
            Rc::new(Source {
                nom: nom.clone(),
                texte: texte.clone(),
            })
        });
        Self {
            copie,
            monde,
            faits: vec![None; copie.elements.len()],
            passagers: Vec::new(),
            sources: sources.collect(),
            relues: HashMap::new(),
            modeles: vec![None; copie.modeles.len()],
            marques: Marques::new(),
            origines: Origines::new(),
            originaux: None,
        }
    }

    fn revenue(copie: &'a Copie, monde: Rc<Monde>, originaux: &'a Originaux) -> Self {
        Self {
            originaux: Some(originaux),
            ..Self::nouvelle(copie, monde)
        }
    }

    /// Reconstruit ce qu'une tâche a renvoyé.
    pub fn recevoir(
        monde: &Rc<Monde>,
        originaux: &Originaux,
        (copie, repere): &(Copie, Repere),
        e: Etendue,
    ) -> Resultat<Valeur> {
        Arrivee::revenue(copie, monde.clone(), originaux).valeur(*repere, e)
    }

    /// Reconstruit l'erreur qui a arrêté une tâche.
    pub fn recevoir_erreur(
        monde: &Rc<Monde>,
        originaux: &Originaux,
        copie: CopieErreur,
        e: Etendue,
    ) -> Box<Erreur> {
        let mut erreur = Erreur::nouvelle(copie.genre, copie.message, copie.etendue);
        erreur.aide = copie.aide;
        if let Some(trace) = copie.trace {
            let source = match trace.source {
                Ok(rang) => originaux.sources[rang].clone(),
                Err((nom, texte)) => Rc::new(Source { nom, texte }),
            };
            let appels = trace.appels.into_iter();
            let appels = appels.map(|(f, l)| (f.into(), l)).collect();
            erreur = erreur.avec_trace(source, appels, trace.omis);
        }
        if let Some((copie, repere, python)) = copie.exception {
            match Self::recevoir(monde, originaux, &(copie, repere), e) {
                Ok(valeur) => erreur = erreur.avec_exception(valeur, python),
                Err(autre) => return autre,
            }
        }
        erreur.into()
    }

    fn fait(&self, repere: Repere) -> Option<Fait> {
        Some(Fait::Valeur(match repere {
            Repere::Entier(n) => Valeur::Entier(n),
            Repere::Decimal(d) => Valeur::Decimal(d),
            Repere::Booleen(b) => Valeur::Booleen(b),
            Repere::Rien => Valeur::Rien,
            Repere::Points => Valeur::Points,
            Repere::Interne(i) => Valeur::Interne(i),
            Repere::Place(place) => return self.faits[place].clone(),
            Repere::Original(place) => match self.originaux.map(|o| &o.lus[place]) {
                Some(Lu::Valeur(v)) => v.clone(),
                _ => Valeur::Rien,
            },
        }))
    }

    /// La valeur d'un repère déjà reconstruit.
    fn prete(&self, repere: Repere) -> Valeur {
        match self.fait(repere) {
            Some(Fait::Valeur(v)) => v,
            _ => Valeur::Rien,
        }
    }

    /// Reconstruit une valeur et tout ce qu'elle contient.
    pub fn valeur(&mut self, repere: Repere, e: Etendue) -> Resultat<Valeur> {
        let mut a_remplir = Vec::new();
        self.creer(repere, &mut a_remplir, e)?;
        while let Some(place) = a_remplir.pop() {
            for suite in self.copie.elements[place].apres() {
                self.creer(suite, &mut a_remplir, e)?;
            }
            self.remplir(place, e)?;
        }
        Ok(self.prete(repere))
    }

    /// Crée un élément après ceux dont il a besoin.
    fn creer(&mut self, repere: Repere, a_remplir: &mut Vec<usize>, e: Etendue) -> Resultat<()> {
        let Repere::Place(place) = repere else {
            return Ok(());
        };
        let mut pile = vec![place];
        while let Some(&place) = pile.last() {
            if self.faits[place].is_some() {
                pile.pop();
                continue;
            }
            let element = &self.copie.elements[place];
            let avant = pile.len();
            pile.extend(element.avant().into_iter().filter_map(|r| match r {
                Repere::Place(p) if self.faits[p].is_none() => Some(p),
                _ => None,
            }));
            if pile.len() > avant {
                continue;
            }
            pile.pop();
            let fait = self.construire(element, e)?;
            // Un membre d'énumération n'existe qu'une fois : il revient tel quel.
            let membre =
                matches!(&fait, Fait::Valeur(Valeur::Objet(o)) if est_enumeration(&o.classe));
            if membre || element.est_definition() {
                if let Fait::Valeur(v) = &fait {
                    let adresse: *const () = match v {
                        Valeur::Fonction(f) | Valeur::Formule(f) => Rc::as_ptr(f).cast(),
                        Valeur::Classe(c) => Rc::as_ptr(c).cast(),
                        Valeur::Module(m) => Rc::as_ptr(m).cast(),
                        Valeur::Objet(o) => Rc::as_ptr(o).cast(),
                        _ => std::ptr::null(),
                    };
                    self.origines.insert(adresse, place);
                }
            }
            self.faits[place] = Some(fait);
            if !self.copie.communs.get(place).copied().unwrap_or(true) {
                self.passagers.push(place);
            }
            a_remplir.push(place);
        }
        Ok(())
    }

    fn classe(&self, repere: Repere) -> Option<Rc<Classe>> {
        match self.prete(repere) {
            Valeur::Classe(c) => Some(c),
            _ => None,
        }
    }

    fn modele(&mut self, place: Option<usize>) -> Option<Rc<Modele>> {
        let place = place?;
        if self.modeles[place].is_none() {
            let copie = &self.copie.modeles[place];
            self.modeles[place] = Some(Modele::retrouver(copie, &mut self.marques));
        }
        self.modeles[place].clone()
    }

    fn definition(
        &mut self,
        (source, numero, nom): (usize, usize, &str),
        module: (usize, &Rc<Module>),
        e: Etendue,
    ) -> Resultat<Rc<Definition>> {
        let relue = self.relues.get(&(source, module.0));
        if relue.is_none() {
            let texte = &self.sources[source];
            let mut programme = crate::analyser(&texte.texte)?;
            let mut globales = module.1.globales.borrow_mut();
            crate::portee::resoudre(&mut programme, texte, &mut globales);
            let relues = crate::portee::definitions(&mut programme);
            self.relues.insert((source, module.0), relues);
        }
        let trouvee = self.relues[&(source, module.0)].get(&numero).cloned();
        trouvee.filter(|d| *d.nom == *nom).ok_or_else(|| {
            let message = format!("la fonction « {nom} » ne se retrouve pas dans son texte");
            Erreur::nouvelle(Genre::Limite, message, e).into()
        })
    }

    fn construire(&mut self, element: &'a Element, e: Etendue) -> Resultat<Fait> {
        let paire = |arrivee: &Self, a, b| Rc::new((arrivee.prete(a), arrivee.prete(b)));
        Ok(Fait::Valeur(match element {
            Element::Grand(n) => n.clone().en_valeur(),
            Element::Exact(x) => Valeur::exact(*x),
            Element::Texte(t) => Valeur::texte(t.as_str()),
            Element::Liste(l) => Valeur::liste(Vec::with_capacity(l.len())),
            Element::Tuple(t) => Valeur::tuple(t.iter().map(|r| self.prete(*r)).collect()),
            Element::Dictionnaire(_) => Valeur::dictionnaire(Dico::default()),
            Element::Intervalle(debut, fin, pas) => Valeur::Intervalle(Rc::new(Intervalle {
                debut: *debut,
                fin: *fin,
                pas: *pas,
            })),
            Element::Fonction {
                source,
                numero,
                nom,
                captures,
                defauts,
                module,
                modele,
                formule,
            } => {
                let Valeur::Module(m) = self.prete(Repere::Place(*module)) else {
                    return Ok(Fait::Valeur(Valeur::Rien));
                };
                let definition = self.definition((*source, *numero, nom), (*module, &m), e)?;
                let captures = captures.iter().filter_map(|c| match &self.faits[*c] {
                    Some(Fait::Case(case)) => Some(case.clone()),
                    _ => None,
                });
                let fonction = Rc::new(Fonction {
                    definition,
                    captures: captures.collect(),
                    defauts: defauts.iter().map(|d| d.map(|d| self.prete(d))).collect(),
                    annotations: Vec::new(),
                    module: m,
                    modele: self.modele(*modele),
                    jumelle: RefCell::default(),
                    memoire: Default::default(),
                });
                match formule {
                    true => Valeur::Formule(fonction),
                    false => Valeur::Fonction(fonction),
                }
            }
            Element::Classe {
                nom,
                bases,
                ancetres,
                genre,
                modele,
                ..
            } => Valeur::Classe(Rc::new(Classe {
                taille: Default::default(),
                nom: nom.as_str().into(),
                bases: bases.iter().filter_map(|c| self.classe(*c)).collect(),
                ancetres: ancetres.iter().filter_map(|c| self.classe(*c)).collect(),
                membres: RefCell::default(),
                annotations: Vec::new(),
                genre: *genre,
                fournie: false,
                modele: self.modele(*modele),
                ailleurs: OnceCell::new(),
            })),
            Element::Fournie(nom) => self.monde.fournie(nom).unwrap_or(Valeur::Rien),
            Element::Objet { classe, .. } => match self.classe(*classe) {
                Some(classe) => self.monde.objet(&classe, Table::default()),
                None => Valeur::Rien,
            },
            Element::Methode(a, b) => Valeur::Methode(paire(self, *a, *b)),
            Element::Parent(a, b) => Valeur::Parent(paire(self, *a, *b)),
            Element::Descripteur(sorte, v) => {
                Valeur::Descripteur(Rc::new((*sorte, self.prete(*v))))
            }
            Element::Tranche(t) => Valeur::Tranche(Rc::new(t.map(|r| self.prete(r)))),
            Element::Module { nom, .. } => Valeur::Module(self.monde.module(nom)),
            Element::Case(_) => {
                let case = Case::default();
                self.monde.suspects.borrow_mut().case(&case);
                return Ok(Fait::Case(case));
            }
        }))
    }

    /// Donne son contenu à un élément dont toutes les parties existent.
    fn remplir(&mut self, place: usize, e: Etendue) -> Resultat<()> {
        let table = |arrivee: &Self, nommes: &Nommes| {
            let paires = nommes.iter();
            Table(
                paires
                    .map(|(nom, r)| (nom.as_str().into(), arrivee.prete(*r)))
                    .collect(),
            )
        };
        let Some(fait) = self.faits[place].clone() else {
            return Ok(());
        };
        match (&self.copie.elements[place], fait) {
            (Element::Liste(reperes), Fait::Valeur(v @ Valeur::Liste(_))) => {
                let Valeur::Liste(l) = &v else { return Ok(()) };
                let contenu = reperes.iter().map(|r| self.prete(*r));
                l.0.borrow_mut().extend(contenu);
                if l.0.borrow().iter().any(relie) {
                    self.monde.suspects.borrow_mut().collection(&v);
                }
            }
            (Element::Dictionnaire(paires), Fait::Valeur(v @ Valeur::Dictionnaire(_))) => {
                let Valeur::Dictionnaire(d) = &v else {
                    return Ok(());
                };
                let mut lie = false;
                for (c, r) in paires {
                    let (c, valeur) = (self.prete(*c), self.prete(*r));
                    lie |= relie(&valeur);
                    d.0.borrow_mut().inserer(cle(&c, e)?, c, valeur);
                }
                if lie {
                    self.monde.suspects.borrow_mut().collection(&v);
                }
            }
            (Element::Classe { membres, .. }, Fait::Valeur(Valeur::Classe(c))) => {
                c.membres.replace(table(self, membres));
            }
            (Element::Objet { attributs, .. }, Fait::Valeur(Valeur::Objet(o))) => {
                o.attributs.replace(table(self, attributs));
            }
            (Element::Case(contenu), Fait::Case(case)) => {
                case.replace(contenu.map(|r| self.prete(r)));
            }
            (Element::Module { globales, .. }, Fait::Valeur(Valeur::Module(m))) => {
                for (nom, contenu) in globales {
                    match contenu {
                        Ok(r) => {
                            let v = self.prete(*r);
                            m.globales
                                .borrow_mut()
                                .ranger(&nom.as_str().into(), Some(v));
                        }
                        Err(raison) => {
                            let cle = (m.nom.to_string(), nom.clone());
                            let mut absentes = self.monde.absentes.borrow_mut();
                            absentes.insert(cle, raison.clone());
                        }
                    }
                }
            }
            _ => {}
        }
        Ok(())
    }

    /// Oublie ce qui ne servait qu'à la tâche finie.
    pub fn tourner_la_page(&mut self) {
        for place in std::mem::take(&mut self.passagers) {
            self.faits[place] = None;
        }
    }

    /// Défait les cercles, pour rendre la mémoire avant de fermer le monde.
    pub fn fermer(self) {
        for fait in self.faits.into_iter().flatten() {
            match fait {
                Fait::Case(case) => drop(case.take()),
                Fait::Valeur(Valeur::Liste(l)) => drop(l.0.take()),
                Fait::Valeur(Valeur::Dictionnaire(d)) => drop(d.0.take()),
                Fait::Valeur(Valeur::Objet(o)) => drop(o.attributs.take()),
                Fait::Valeur(Valeur::Classe(c)) if !c.fournie => drop(c.membres.take()),
                Fait::Valeur(Valeur::Module(m)) => {
                    let valeurs = std::mem::take(&mut m.globales.borrow_mut().valeurs);
                    drop(valeurs);
                }
                _ => {}
            }
        }
    }
}
