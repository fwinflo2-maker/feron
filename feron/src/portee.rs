//! Portée des variables. Avant l'exécution, chaque nom reçoit l'emplacement
//! où l'évaluateur trouvera sa valeur.
//!
//! La règle est celle de Python : un nom qui reçoit une valeur dans une
//! fonction est local à cette fonction. Sinon, il est cherché dans les
//! fonctions qui l'entourent, puis parmi les variables du programme.

use crate::ast::{Action, Adresse, Bloc, Cible, Definition, Expression, Noeud, Variable};
use crate::internes::Interne;
use crate::valeurs::Valeur;
use std::collections::{HashMap, HashSet};
use std::rc::Rc;

/// Variables du programme. Elles survivent d'une saisie à l'autre dans la
/// console. Les fonctions fournies par Feron en font partie.
pub struct Globales {
    rangs: HashMap<Rc<str>, usize>,
    pub valeurs: Vec<Option<Valeur>>,
}

impl Default for Globales {
    fn default() -> Self {
        let mut globales = Self {
            rangs: HashMap::new(),
            valeurs: Vec::new(),
        };
        for interne in Interne::TOUTES {
            let rang = globales.rang(&interne.nom().into());
            globales.valeurs[rang] = Some(Valeur::Interne(interne));
        }
        globales
    }
}

impl Globales {
    fn rang(&mut self, nom: &Rc<str>) -> usize {
        if let Some(rang) = self.rangs.get(nom) {
            return *rang;
        }
        self.rangs.insert(nom.clone(), self.valeurs.len());
        self.valeurs.push(None);
        self.valeurs.len() - 1
    }

    pub fn est_definie(&self, nom: &str) -> bool {
        self.rangs
            .get(nom)
            .is_some_and(|rang| self.valeurs[*rang].is_some())
    }

    /// Noms qui ont une valeur, pour proposer une correction.
    pub fn noms(&self) -> impl Iterator<Item = &str> {
        self.rangs
            .iter()
            .filter(|(_, rang)| self.valeurs[**rang].is_some())
            .map(|(nom, _)| nom.as_ref())
    }
}

/// Donne une adresse à chaque variable du programme.
pub fn resoudre(programme: &mut Bloc, source: &Rc<str>, globales: &mut Globales) {
    bloc(programme, &mut |noeud| {
        if let Visite::Fonction(d) = noeud {
            preparer(d);
        }
    });
    let mut portee = Portee {
        source,
        globales,
        fonction: None,
    };
    portee.bloc(programme);
}

/// Ce que les parcours rencontrent.
enum Visite<'a> {
    /// Le nom reçoit une valeur.
    Ecrite(&'a mut Variable),
    Lue(&'a mut Variable),
    Fonction(&'a mut Definition),
}

fn bloc(instructions: &mut Bloc, voir: &mut dyn FnMut(Visite)) {
    for instruction in instructions {
        match &mut instruction.action {
            Action::Expression(e) => expression(e, voir),
            Action::Affectation(c, e) => {
                expression(e, voir);
                cible(c, voir);
            }
            Action::Si(branches, sinon) => {
                for (condition, corps) in branches {
                    expression(condition, voir);
                    bloc(corps, voir);
                }
                if let Some(corps) = sinon {
                    bloc(corps, voir);
                }
            }
            Action::TantQue(condition, corps) => {
                expression(condition, voir);
                bloc(corps, voir);
            }
            Action::Pour(c, e, corps) => {
                expression(e, voir);
                cible(c, voir);
                bloc(corps, voir);
            }
            Action::Arreter | Action::Continuer | Action::Retourner(None) => {}
            Action::Retourner(Some(e)) => expression(e, voir),
            Action::Fonction(v, d) => {
                // Le parser vient de créer la définition : elle n'est pas
                // encore partagée.
                if let Some(d) = Rc::get_mut(d) {
                    voir(Visite::Fonction(d));
                }
                voir(Visite::Ecrite(v));
            }
            Action::Essayer(corps, nom, sauf) => {
                bloc(corps, voir);
                if let Some(v) = nom {
                    voir(Visite::Ecrite(v));
                }
                bloc(sauf, voir);
            }
        }
    }
}

fn cible(c: &mut Cible, voir: &mut dyn FnMut(Visite)) {
    match c {
        Cible::Nom(v) => voir(Visite::Ecrite(v)),
        Cible::Element(objet, rang) => {
            expression(objet, voir);
            expression(rang, voir);
        }
        Cible::Plusieurs(cibles, _) => cibles.iter_mut().for_each(|c| cible(c, voir)),
    }
}

fn expression(e: &mut Expression, voir: &mut dyn FnMut(Visite)) {
    match &mut e.noeud {
        Noeud::Entier(_)
        | Noeud::Decimal(_)
        | Noeud::Texte(_)
        | Noeud::Booleen(_)
        | Noeud::Rien => {}
        Noeud::Nom(v) => voir(Visite::Lue(v)),
        Noeud::Unaire(_, a) => expression(a, voir),
        Noeud::Binaire(_, a, b) | Noeud::Element(a, b) => {
            expression(a, voir);
            expression(b, voir);
        }
        Noeud::Comparaison(a, suites) => {
            expression(a, voir);
            suites.iter_mut().for_each(|(_, _, e)| expression(e, voir));
        }
        Noeud::Appel(a, arguments) | Noeud::Methode(a, _, arguments) => {
            expression(a, voir);
            arguments.iter_mut().for_each(|e| expression(e, voir));
        }
        Noeud::Tranche(a, debut, fin) => {
            expression(a, voir);
            for borne in [debut, fin].into_iter().flatten() {
                expression(borne, voir);
            }
        }
        Noeud::Liste(es) | Noeud::Tuple(es) => es.iter_mut().for_each(|e| expression(e, voir)),
        Noeud::Dictionnaire(paires) => {
            for (cle, valeur) in paires {
                expression(cle, voir);
                expression(valeur, voir);
            }
        }
    }
}

/// Noms locaux d'une fonction, dans l'ordre : paramètres d'abord.
fn locales(d: &mut Definition) -> Vec<Rc<str>> {
    let mut noms = d.parametres.clone();
    let mut vus: HashSet<Rc<str>> = noms.iter().cloned().collect();
    bloc(&mut d.corps, &mut |noeud| {
        if let Visite::Ecrite(v) = noeud {
            if vus.insert(v.nom.clone()) {
                noms.push(v.nom.clone());
            }
        }
    });
    noms
}

/// Calcule la hauteur et les noms libres, en commençant par les fonctions
/// intérieures.
fn preparer(d: &mut Definition) {
    d.hauteur = hauteur(&d.corps);
    let locales: HashSet<Rc<str>> = locales(d).into_iter().collect();
    let mut libres = Vec::new();
    let mut vus = HashSet::new();
    let mut ajouter = |nom: &Rc<str>| {
        if !locales.contains(nom) && vus.insert(nom.clone()) {
            libres.push(nom.clone());
        }
    };
    bloc(&mut d.corps, &mut |noeud| match noeud {
        Visite::Lue(v) => ajouter(&v.nom),
        Visite::Fonction(interieure) => {
            preparer(interieure);
            interieure.libres.iter().for_each(&mut ajouter);
        }
        Visite::Ecrite(_) => {}
    });
    d.libres = libres;
}

/// Place prise sur la pile par l'exécution d'un bloc.
fn hauteur(instructions: &Bloc) -> usize {
    let cible = |c: &Cible| {
        fn h(c: &Cible) -> usize {
            match c {
                Cible::Nom(_) => 0,
                Cible::Element(a, b) => a.hauteur.max(b.hauteur),
                Cible::Plusieurs(cs, _) => 1 + cs.iter().map(h).max().unwrap_or(0),
            }
        }
        h(c)
    };
    1 + instructions
        .iter()
        .map(|i| match &i.action {
            Action::Expression(e) => e.hauteur,
            Action::Affectation(c, e) => cible(c).max(e.hauteur),
            Action::Si(branches, sinon) => branches
                .iter()
                .map(|(c, corps)| c.hauteur.max(hauteur(corps)))
                .chain(sinon.iter().map(hauteur))
                .max()
                .unwrap_or(0),
            Action::TantQue(c, corps) => c.hauteur.max(hauteur(corps)),
            Action::Pour(c, e, corps) => cible(c).max(e.hauteur).max(hauteur(corps)),
            Action::Retourner(Some(e)) => e.hauteur,
            Action::Essayer(corps, _, sauf) => hauteur(corps).max(hauteur(sauf)),
            Action::Arreter
            | Action::Continuer
            | Action::Retourner(None)
            | Action::Fonction(..) => 0,
        })
        .max()
        .unwrap_or(0)
}

struct Portee<'a> {
    source: &'a Rc<str>,
    globales: &'a mut Globales,
    /// Noms connus de la fonction en cours ; `None` au niveau du programme.
    fonction: Option<HashMap<Rc<str>, Adresse>>,
}

impl Portee<'_> {
    fn bloc(&mut self, instructions: &mut Bloc) {
        bloc(instructions, &mut |noeud| match noeud {
            Visite::Lue(v) | Visite::Ecrite(v) => {
                let connue = self.fonction.as_ref().and_then(|f| f.get(&v.nom)).copied();
                v.adresse = connue.unwrap_or_else(|| Adresse::Globale(self.globales.rang(&v.nom)));
            }
            Visite::Fonction(d) => self.definition(d),
        });
    }

    fn definition(&mut self, d: &mut Definition) {
        d.source = self.source.clone();
        let mut partagees: HashSet<Rc<str>> = HashSet::new();
        bloc(&mut d.corps, &mut |noeud| {
            if let Visite::Fonction(interieure) = noeud {
                partagees.extend(interieure.libres.iter().cloned());
            }
        });
        let mut adresses = HashMap::new();
        // Les variables prises à la fonction englobante viennent en premier.
        for nom in &d.libres {
            let englobante = self.fonction.as_ref().and_then(|f| f.get(nom));
            if let Some(Adresse::Partagee(case)) = englobante {
                adresses.insert(nom.clone(), Adresse::Partagee(d.captures.len()));
                d.captures.push(*case);
            }
        }
        for (rang, nom) in locales(d).into_iter().enumerate() {
            let adresse = if partagees.contains(&nom) {
                let case = d.captures.len() + d.partagees;
                d.partagees += 1;
                if rang < d.parametres.len() {
                    d.parametres_partages.push((rang, case));
                }
                Adresse::Partagee(case)
            } else {
                Adresse::Locale(rang)
            };
            adresses.insert(nom, adresse);
            d.locales = rang + 1;
        }
        let mut interieur = Portee {
            source: self.source,
            globales: &mut *self.globales,
            fonction: Some(adresses),
        };
        interieur.bloc(&mut d.corps);
    }
}
