//! Arbre syntaxique abstrait : un programme est une suite d'instructions,
//! et une instruction contient des expressions et d'autres blocs.

use crate::erreurs::Etendue;
use crate::internes::Methode;
use std::fmt;
use std::rc::Rc;

pub type Bloc = Vec<Instruction>;

pub struct Instruction {
    pub action: Action,
    /// Mot-clé ou signe qui introduit l'instruction.
    pub etendue: Etendue,
}

pub enum Action {
    Expression(Expression),
    Affectation(Cible, Expression),
    /// Conditions testées dans l'ordre, puis le bloc `sinon`.
    Si(Vec<(Expression, Bloc)>, Option<Bloc>),
    TantQue(Expression, Bloc),
    Pour(Cible, Expression, Bloc),
    Arreter,
    Continuer,
    Fonction(Variable, Rc<Definition>),
    Retourner(Option<Expression>),
    Essayer(Bloc, Option<Variable>, Bloc),
}

/// Ce qui reçoit une valeur : `x`, `l[0]` ou `a, b`.
pub enum Cible {
    Nom(Variable),
    Element(Expression, Expression),
    Plusieurs(Vec<Cible>, Etendue),
}

pub struct Variable {
    pub nom: Rc<str>,
    pub adresse: Adresse,
}

/// Emplacement d'une variable, calculé une fois par [`crate::portee`] :
/// l'évaluateur n'a plus à chercher les noms.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Adresse {
    /// Pas encore calculée.
    Inconnue,
    Globale(usize),
    Locale(usize),
    /// Variable partagée entre une fonction et celles qu'elle contient.
    Partagee(usize),
}

#[derive(Default)]
pub struct Definition {
    pub nom: Rc<str>,
    pub parametres: Vec<Rc<str>>,
    pub corps: Bloc,
    /// Texte où la fonction est écrite, pour situer ses erreurs.
    pub source: Rc<str>,
    /// Place maximale prise sur la pile par un appel.
    pub hauteur: usize,
    pub locales: usize,
    /// Noms lus dans la fonction mais définis ailleurs.
    pub libres: Vec<Rc<str>>,
    /// Variables partagées à prendre à la fonction englobante.
    pub captures: Vec<usize>,
    /// Variables partagées créées à chaque appel.
    pub partagees: usize,
    /// Paramètres partagés : rang du paramètre, rang de la case.
    pub parametres_partages: Vec<(usize, usize)>,
}

pub struct Expression {
    pub noeud: Noeud,
    /// Endroit à montrer si l'évaluation de ce nœud échoue.
    pub etendue: Etendue,
    /// Hauteur du sous-arbre, bornée par le parser pour que le parcours
    /// récursif ne puisse pas épuiser la pile.
    pub hauteur: usize,
}

pub enum Noeud {
    Entier(i64),
    Decimal(f64),
    Texte(Rc<String>),
    Booleen(bool),
    Rien,
    Nom(Variable),
    Unaire(OpUnaire, Box<Expression>),
    Binaire(OpBinaire, Box<Expression>, Box<Expression>),
    /// `a < b < c` : chaque terme n'est évalué qu'une fois.
    Comparaison(Box<Expression>, Vec<(OpComparaison, Etendue, Expression)>),
    Appel(Box<Expression>, Vec<Expression>),
    Methode(Box<Expression>, Methode, Vec<Expression>),
    Element(Box<Expression>, Box<Expression>),
    Tranche(
        Box<Expression>,
        Option<Box<Expression>>,
        Option<Box<Expression>>,
    ),
    Liste(Vec<Expression>),
    Tuple(Vec<Expression>),
    Dictionnaire(Vec<(Expression, Expression)>),
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum OpUnaire {
    Plus,
    Moins,
    Non,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum OpBinaire {
    Plus,
    Moins,
    Fois,
    Divise,
    DiviseEntier,
    Reste,
    Puissance,
    Et,
    Ou,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum OpComparaison {
    Egal,
    Different,
    Inferieur,
    InferieurEgal,
    Superieur,
    SuperieurEgal,
    Dans,
}

impl fmt::Display for OpUnaire {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(match self {
            Self::Plus => "+",
            Self::Moins => "-",
            Self::Non => "non",
        })
    }
}

impl fmt::Display for OpBinaire {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(match self {
            Self::Plus => "+",
            Self::Moins => "-",
            Self::Fois => "*",
            Self::Divise => "/",
            Self::DiviseEntier => "//",
            Self::Reste => "%",
            Self::Puissance => "**",
            Self::Et => "et",
            Self::Ou => "ou",
        })
    }
}

impl fmt::Display for OpComparaison {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(match self {
            Self::Egal => "==",
            Self::Different => "!=",
            Self::Inferieur => "<",
            Self::InferieurEgal => "<=",
            Self::Superieur => ">",
            Self::SuperieurEgal => ">=",
            Self::Dans => "dans",
        })
    }
}

impl Variable {
    pub fn nouvelle(nom: &str) -> Self {
        Self {
            nom: nom.into(),
            adresse: Adresse::Inconnue,
        }
    }
}

/// Vue simplifiée d'un nœud, pour `--arbre` et pour le site.
pub struct Arbre {
    pub libelle: String,
    pub enfants: Vec<Arbre>,
}

impl Arbre {
    fn nouveau(libelle: impl Into<String>, enfants: Vec<Arbre>) -> Self {
        Self {
            libelle: libelle.into(),
            enfants,
        }
    }

    /// Dessine l'arbre, un nœud par ligne.
    pub fn dessiner(&self) -> String {
        fn suite(arbre: &Arbre, prefixe: &str, sortie: &mut String) {
            for (i, enfant) in arbre.enfants.iter().enumerate() {
                let dernier = i + 1 == arbre.enfants.len();
                sortie.push('\n');
                sortie.push_str(prefixe);
                sortie.push_str(if dernier { "└─ " } else { "├─ " });
                sortie.push_str(&enfant.libelle);
                let p = format!("{prefixe}{}", if dernier { "   " } else { "│  " });
                suite(enfant, &p, sortie);
            }
        }
        let mut sortie = self.libelle.clone();
        suite(self, "", &mut sortie);
        sortie
    }
}

fn liste(expressions: &[Expression]) -> Vec<Arbre> {
    expressions.iter().map(Expression::arbre).collect()
}

fn bloc(libelle: &str, instructions: &[Instruction]) -> Arbre {
    Arbre::nouveau(
        libelle,
        instructions.iter().map(Instruction::arbre).collect(),
    )
}

impl Expression {
    pub fn arbre(&self) -> Arbre {
        let (libelle, enfants) = match &self.noeud {
            Noeud::Entier(n) => (n.to_string(), Vec::new()),
            Noeud::Decimal(d) => (format!("{d:?}"), Vec::new()),
            Noeud::Texte(t) => (format!("{t:?}"), Vec::new()),
            Noeud::Booleen(b) => ((if *b { "vrai" } else { "faux" }).into(), Vec::new()),
            Noeud::Rien => ("rien".into(), Vec::new()),
            Noeud::Nom(v) => (v.nom.to_string(), Vec::new()),
            Noeud::Unaire(op, a) => (op.to_string(), vec![a.arbre()]),
            Noeud::Binaire(op, a, b) => (op.to_string(), vec![a.arbre(), b.arbre()]),
            Noeud::Comparaison(a, suites) => (
                suites
                    .iter()
                    .map(|(op, _, _)| op.to_string())
                    .collect::<Vec<_>>()
                    .join(" "),
                std::iter::once(a.as_ref())
                    .chain(suites.iter().map(|(_, _, e)| e))
                    .map(Expression::arbre)
                    .collect(),
            ),
            Noeud::Appel(cible, arguments) => match &cible.noeud {
                Noeud::Nom(v) => (format!("{}()", v.nom), liste(arguments)),
                _ => {
                    let mut enfants = vec![cible.arbre()];
                    enfants.extend(liste(arguments));
                    ("appel".into(), enfants)
                }
            },
            Noeud::Methode(objet, methode, arguments) => {
                let mut enfants = vec![objet.arbre()];
                enfants.extend(liste(arguments));
                (format!(".{}()", methode.nom()), enfants)
            }
            Noeud::Element(objet, rang) => ("[]".into(), vec![objet.arbre(), rang.arbre()]),
            Noeud::Tranche(objet, debut, fin) => {
                let borne = |b: &Option<Box<Expression>>, nom: &str| match b {
                    Some(e) => e.arbre(),
                    None => Arbre::nouveau(nom, Vec::new()),
                };
                (
                    "[:]".into(),
                    vec![objet.arbre(), borne(debut, "début"), borne(fin, "fin")],
                )
            }
            Noeud::Liste(e) => ("liste".into(), liste(e)),
            Noeud::Tuple(e) => ("tuple".into(), liste(e)),
            Noeud::Dictionnaire(paires) => (
                "dictionnaire".into(),
                paires
                    .iter()
                    .map(|(c, v)| Arbre::nouveau(":", vec![c.arbre(), v.arbre()]))
                    .collect(),
            ),
        };
        Arbre { libelle, enfants }
    }
}

impl Cible {
    fn arbre(&self) -> Arbre {
        match self {
            Cible::Nom(v) => Arbre::nouveau(&*v.nom, Vec::new()),
            Cible::Element(objet, rang) => Arbre::nouveau("[]", vec![objet.arbre(), rang.arbre()]),
            Cible::Plusieurs(cibles, _) => {
                Arbre::nouveau("tuple", cibles.iter().map(Cible::arbre).collect())
            }
        }
    }
}

impl Instruction {
    pub fn arbre(&self) -> Arbre {
        match &self.action {
            Action::Expression(e) => e.arbre(),
            Action::Affectation(cible, e) => Arbre::nouveau("=", vec![cible.arbre(), e.arbre()]),
            Action::Si(branches, sinon) => {
                let mut enfants = Vec::new();
                for (i, (condition, corps)) in branches.iter().enumerate() {
                    if i == 0 {
                        enfants.push(condition.arbre());
                        enfants.push(bloc("alors", corps));
                    } else {
                        enfants.push(Arbre::nouveau(
                            "sinon si",
                            vec![condition.arbre(), bloc("alors", corps)],
                        ));
                    }
                }
                enfants.extend(sinon.as_ref().map(|corps| bloc("sinon", corps)));
                Arbre::nouveau("si", enfants)
            }
            Action::TantQue(condition, corps) => {
                Arbre::nouveau("tant que", vec![condition.arbre(), bloc("répéter", corps)])
            }
            Action::Pour(cible, e, corps) => Arbre::nouveau(
                "pour",
                vec![cible.arbre(), e.arbre(), bloc("répéter", corps)],
            ),
            Action::Arreter => Arbre::nouveau("arrêter", Vec::new()),
            Action::Continuer => Arbre::nouveau("continuer", Vec::new()),
            Action::Fonction(v, d) => bloc(
                &format!("fonction {}({})", v.nom, d.parametres.join(", ")),
                &d.corps,
            ),
            Action::Retourner(e) => Arbre::nouveau(
                "retourner",
                e.iter().map(Expression::arbre).collect::<Vec<_>>(),
            ),
            Action::Essayer(corps, nom, sauf) => {
                let titre = match nom {
                    Some(v) => format!("sauf comme {}", v.nom),
                    None => "sauf".into(),
                };
                Arbre::nouveau("essayer", vec![bloc("essai", corps), bloc(&titre, sauf)])
            }
        }
    }
}
