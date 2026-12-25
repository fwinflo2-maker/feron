//! Sens d'un type écrit dans un programme, pour le vérifier à l'exécution.
//!
//! `entier`, `Client`, `texte ou rien`, `liste[entier]`,
//! `dictionnaire[texte, décimal]`, `tuple[entier, texte]`. Un attribut déclaré
//! est toujours vérifié ; les fonctions et les variables le sont avec
//! `feron --types`.
//!
//! Une classe est reconnue à son nom, ou à celui d'un de ses ancêtres : elle
//! peut donc être annoncée avant d'exister. Un objet Python passe toujours :
//! Feron ne sait pas ce qu'il est.

use crate::ast::{Expression, Noeud, OpBinaire, Parametre, Place};
use crate::erreurs::{Erreur, Etendue, Genre};
use crate::valeurs::{Resultat, Valeur};
use std::fmt;
use std::rc::Rc;
use std::sync::Arc;

/// Ce qu'un type accepte.
#[derive(Clone, PartialEq)]
pub enum Type {
    Tout,
    Simple(&'static str),
    Classe(Arc<str>),
    /// Une valeur au moins de cette liste.
    Un(Vec<Type>),
    Liste(Box<Type>),
    Tuple(Vec<Type>),
    Dictionnaire(Box<(Type, Type)>),
}

const SIMPLES: [&str; 9] = [
    "entier",
    "décimal",
    "exact",
    "texte",
    "booléen",
    "liste",
    "tuple",
    "dictionnaire",
    "intervalle",
];

impl Type {
    pub fn lire(e: &Expression) -> Type {
        match &e.noeud {
            Noeud::Rien => Type::Simple("rien"),
            Noeud::Nom(v) => match SIMPLES.into_iter().find(|t| *t == &*v.nom) {
                Some(t) => Type::Simple(t),
                None => Type::Classe(Arc::from(&*v.nom)),
            },
            // `modèles.Client`
            Noeud::Attribut(_, nom) => Type::Classe(Arc::from(&**nom)),
            Noeud::Binaire(OpBinaire::Ou | OpBinaire::OuBinaire, a, b) => {
                let mut choix = Vec::new();
                for t in [Type::lire(a), Type::lire(b)] {
                    match t {
                        Type::Un(autres) => choix.extend(autres),
                        t => choix.push(t),
                    }
                }
                Type::Un(choix)
            }
            Noeud::Element(base, dedans) => {
                let dedans: Vec<Type> = match &dedans.noeud {
                    Noeud::Tuple(t) => t.iter().map(Type::lire).collect(),
                    _ => vec![Type::lire(dedans)],
                };
                match (Type::lire(base), dedans.as_slice()) {
                    (Type::Simple("liste"), [t]) => Type::Liste(Box::new(t.clone())),
                    (Type::Simple("tuple"), _) => Type::Tuple(dedans),
                    (Type::Simple("dictionnaire"), [c, v]) => {
                        Type::Dictionnaire(Box::new((c.clone(), v.clone())))
                    }
                    _ => Type::Tout,
                }
            }
            _ => Type::Tout,
        }
    }

    pub fn accepte(&self, v: &Valeur) -> bool {
        if v.est_ailleurs() {
            return true;
        }
        match self {
            Type::Tout => true,
            // Un entier s'emploie partout où un décimal est attendu.
            Type::Simple("décimal") => {
                matches!(v, Valeur::Decimal(_) | Valeur::Entier(_) | Valeur::Grand(_))
            }
            Type::Simple(t) => !matches!(v, Valeur::Objet(_)) && v.nom_type() == *t,
            Type::Classe(nom) => match v {
                Valeur::Objet(o) => o.classe.lignee().any(|c| *c.nom == **nom),
                _ => false,
            },
            Type::Un(choix) => choix.iter().any(|t| t.accepte(v)),
            Type::Liste(t) => match v {
                Valeur::Liste(l) => l.0.borrow().iter().all(|x| t.accepte(x)),
                _ => false,
            },
            Type::Tuple(types) => match v {
                Valeur::Tuple(t) => {
                    t.0.len() == types.len() && t.0.iter().zip(types).all(|(x, t)| t.accepte(x))
                }
                _ => false,
            },
            Type::Dictionnaire(t) => match v {
                Valeur::Dictionnaire(d) => {
                    let d = d.0.borrow();
                    let tous = d.paires().all(|(c, v)| t.0.accepte(c) && t.1.accepte(v));
                    tous
                }
                _ => false,
            },
        }
    }

    /// Vrai pour `exact`, facultatif ou non.
    pub fn veut_un_exact(&self) -> bool {
        match self {
            Type::Simple("exact") => true,
            Type::Un(choix) => {
                choix.iter().any(Self::veut_un_exact) && !choix.contains(&Type::Simple("décimal"))
            }
            _ => false,
        }
    }

    /// Ce qui a été reçu, avec le premier élément fautif d'une collection.
    pub fn recu(&self, v: &Valeur) -> String {
        let nom = v.nom_type();
        match (self, v) {
            (Type::Liste(t), Valeur::Liste(l)) => {
                let l = l.0.borrow();
                let faute = l.iter().enumerate().find(|(_, x)| !t.accepte(x));
                faute.map_or(nom, |(rang, x)| {
                    format!("une liste dont l'élément {rang} est {}", t.recu(x))
                })
            }
            (Type::Tuple(types), Valeur::Tuple(t)) if t.0.len() != types.len() => {
                format!("un tuple de {} valeurs", t.0.len())
            }
            (Type::Tuple(types), Valeur::Tuple(t)) => {
                let mut paires = t.0.iter().zip(types).enumerate();
                let faute = paires.find(|(_, (x, t))| !t.accepte(x));
                faute.map_or(nom, |(rang, (x, t))| {
                    format!("un tuple dont l'élément {rang} est {}", t.recu(x))
                })
            }
            (Type::Dictionnaire(t), Valeur::Dictionnaire(d)) => {
                let d = d.0.borrow();
                let faute = d.paires().find(|(c, v)| !t.0.accepte(c) || !t.1.accepte(v));
                faute.map_or(nom, |(c, v)| match t.0.accepte(c) {
                    true => format!("un dictionnaire dont une valeur est {}", t.1.recu(v)),
                    false => format!("un dictionnaire dont une clé est {}", t.0.recu(c)),
                })
            }
            _ => nom,
        }
    }

    /// Erreur « `debut` ce type et reçoit autre chose », s'il y a lieu.
    pub fn exiger(&self, v: &Valeur, debut: impl Fn(&Type) -> String, e: Etendue) -> Resultat<()> {
        if self.accepte(v) {
            return Ok(());
        }
        let message = format!("{} et reçoit {}", debut(self), self.recu(v));
        Err(Erreur::nouvelle(Genre::Type, message, e)
            .avec_aide("corrigez la valeur, ou le type écrit dans le programme")
            .into())
    }
}

impl fmt::Display for Type {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        let plusieurs = |f: &mut fmt::Formatter, types: &[Type], entre: &str| {
            for (rang, t) in types.iter().enumerate() {
                if rang > 0 {
                    f.write_str(entre)?;
                }
                write!(f, "{t}")?;
            }
            Ok(())
        };
        match self {
            Type::Tout => f.write_str("n'importe quoi"),
            Type::Simple(t) => f.write_str(t),
            Type::Classe(nom) => f.write_str(nom),
            Type::Un(choix) => plusieurs(f, choix, " ou "),
            Type::Liste(t) => write!(f, "liste[{t}]"),
            Type::Tuple(types) => {
                f.write_str("tuple[")?;
                plusieurs(f, types, ", ")?;
                f.write_str("]")
            }
            Type::Dictionnaire(t) => write!(f, "dictionnaire[{}, {}]", t.0, t.1),
        }
    }
}

/// Types écrits dans la définition d'une fonction.
#[derive(Default)]
pub struct Signature {
    /// Rang, nom et type des paramètres annoncés.
    pub parametres: Vec<(usize, Rc<str>, Type)>,
    pub retour: Option<Type>,
    /// Vrai si un paramètre attend un nombre exact : ce type est toujours
    /// contrôlé.
    pub exacts: bool,
}

impl Signature {
    /// `None` si la définition n'annonce rien.
    pub fn lire(parametres: &[Parametre], retour: Option<&Expression>) -> Option<Box<Signature>> {
        let annonces = parametres.iter().enumerate().filter_map(|(rang, p)| {
            if !matches!(p.place, Place::Normale | Place::Nommee) {
                return None;
            }
            let facultatif = p.defaut.as_ref();
            let facultatif = facultatif.is_some_and(|d| matches!(d.noeud, Noeud::Rien));
            let t = facultative(Type::lire(p.annotation.as_ref()?), facultatif);
            Some((rang, p.nom.clone(), t))
        });
        let parametres: Vec<_> = annonces.collect();
        let signature = Signature {
            exacts: parametres.iter().any(|(_, _, t)| t.veut_un_exact()),
            parametres,
            retour: retour.map(Type::lire),
        };
        let vide = signature.parametres.is_empty() && signature.retour.is_none();
        (!vide).then(|| Box::new(signature))
    }
}

/// `n: entier = rien` accepte aussi rien.
pub fn facultative(t: Type, facultatif: bool) -> Type {
    match facultatif {
        true => Type::Un(vec![t, Type::Simple("rien")]),
        false => t,
    }
}
