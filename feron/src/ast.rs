//! Arbre syntaxique abstrait : un programme est une suite d'instructions,
//! et une instruction contient des expressions et d'autres blocs.

use crate::annotations::{Signature, Type};
use crate::code::Cellule;
use crate::erreurs::Etendue;
use crate::grand::Grand;
use crate::internes::Methode;
use std::fmt;
use std::rc::Rc;

pub type Bloc = Vec<Instruction>;

#[derive(Clone)]
pub struct Instruction {
    pub action: Action,
    /// Mot-clé ou signe qui introduit l'instruction.
    pub etendue: Etendue,
    /// Forme intermédiaire, pour une boucle.
    pub code: Cellule,
}

impl Instruction {
    pub fn nouvelle(action: Action, etendue: Etendue) -> Self {
        Self {
            action,
            etendue,
            code: Cellule::default(),
        }
    }
}

#[derive(Clone)]
pub enum Action {
    Expression(Expression),
    Affectation(Cible, Expression),
    /// `x += 1`
    Modifier(Cible, OpBinaire, Expression),
    /// `nom: type` ou `nom: type = valeur`
    Annotation(Variable, Expression, Option<Expression>),
    Supprimer(Vec<Cible>),
    /// `modifie x` : dans cette fonction, `x` est la variable du dehors.
    Emprunter(Vec<Variable>),
    /// Conditions testées dans l'ordre, puis le bloc `sinon`.
    Si(Vec<(Expression, Bloc)>, Option<Bloc>),
    /// `selon valeur:`, réécrit avec un `si`.
    Choix(Box<Choix>),
    /// Aucun cas de `selon` ne convient à cette valeur : c'est une erreur.
    SansCas(Expression),
    TantQue(Expression, Bloc),
    Pour(Cible, Expression, Bloc),
    Arreter,
    Continuer,
    Fonction(Variable, Rc<Definition>),
    Classe(Variable, Rc<DefinitionClasse>),
    Retourner(Option<Expression>),
    /// `toujours x = formule` : la formule est relue à chaque usage.
    Toujours(Variable, Rc<Definition>),
    /// `pourquoi x` : montre d'où vient une valeur. Avec `comme raison`, la
    /// réponse est rangée dans une variable.
    Pourquoi(Expression, Facon, Option<Variable>),
    /// `x = 3 parce que "..."` : une seule instruction, et sa justification.
    Justifier(Bloc, Expression),
    Essayer(Box<Essai>),
    Avec(Vec<(Expression, Option<Cible>)>, Bloc),
    Importer(Vec<Importation>),
    /// `depuis module importer nom comme autre`
    Depuis(Rc<str>, Vec<(Rc<str>, Variable)>),
    /// `exige condition, "message"`
    Exiger(Contrat),
    /// Corps d'une fonction qui contient des `garantit`.
    Garantir(Box<Garantie>),
    /// Ajoute une valeur, ou une clé et sa valeur, à la compréhension en cours.
    Recolter(Expression, Option<Expression>),
}

/// Ce que `pourquoi` répond.
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Facon {
    /// Le calcul, étape par étape.
    Technique,
    /// `en clair` : la composition du résultat et ses justifications.
    Claire,
    /// `en données` : un dictionnaire.
    Donnees,
}

/// `selon valeur:` et ses cas.
#[derive(Clone)]
pub struct Choix {
    /// La valeur rangée une seule fois dans une variable cachée, si ce n'est
    /// pas déjà un nom ; puis un `si`, dont chaque branche est un cas.
    pub corps: Bloc,
    /// Vrai si l'auteur a écrit `sinon`.
    pub complet: bool,
}

impl Choix {
    /// Les valeurs que les cas comparent, dans l'ordre. `None` si l'un d'eux
    /// demande autre chose, comme `cas un Cercle:`.
    pub fn valeurs(&self) -> Option<Vec<&Expression>> {
        fn relever<'a>(condition: &'a Expression, valeurs: &mut Vec<&'a Expression>) -> Option<()> {
            match &condition.noeud {
                Noeud::Binaire(OpBinaire::Ou, a, b) => {
                    relever(a, valeurs)?;
                    relever(b, valeurs)
                }
                Noeud::Comparaison(_, suites) => {
                    valeurs.push(&suites.first()?.2);
                    Some(())
                }
                _ => None,
            }
        }
        let Action::Si(branches, _) = &self.corps.last()?.action else {
            return None;
        };
        let mut valeurs = Vec::new();
        for (condition, _) in branches {
            relever(condition, &mut valeurs)?;
        }
        Some(valeurs)
    }
}

/// Condition qu'un programme promet de respecter.
#[derive(Clone)]
pub struct Contrat {
    pub condition: Expression,
    pub message: Option<Expression>,
    /// Vrai pour `garantit`, faux pour `exige`.
    pub garantie: bool,
    /// Fonction qui contient le contrat ; vide au niveau du programme.
    pub fonction: Rc<str>,
}

#[derive(Clone)]
pub struct Garantie {
    pub corps: Bloc,
    /// Variable `résultat`, que lisent les conditions.
    pub resultat: Variable,
    pub contrats: Vec<Contrat>,
}

#[derive(Clone)]
pub struct Essai {
    /// Vrai pour `tout ou rien` : une erreur défait ce que le bloc a changé.
    pub atomique: bool,
    pub corps: Bloc,
    pub saufs: Vec<Sauf>,
    pub finalement: Option<Bloc>,
}

#[derive(Clone)]
pub struct Sauf {
    /// Classe d'erreur attendue, ou tuple de classes ; `None` les accepte toutes.
    pub types: Option<Expression>,
    pub nom: Option<Variable>,
    pub corps: Bloc,
}

/// `importer a.b comme c`
#[derive(Clone)]
pub struct Importation {
    pub module: Rc<str>,
    pub variable: Variable,
    /// Vrai avec « comme » : la variable reçoit `a.b`, sinon elle reçoit `a`.
    pub renomme: bool,
    pub etendue: Etendue,
}

/// Ce qui reçoit une valeur : `x`, `l[0]`, `objet.nom` ou `a, b`.
#[derive(Clone)]
pub enum Cible {
    Nom(Variable),
    Element(Expression, Expression),
    Attribut(Expression, Rc<str>, Etendue),
    Plusieurs(Vec<Cible>, Etendue),
    /// `*reste`, dans `a, *reste` : la liste des valeurs en trop.
    Reste(Box<Cible>),
}

#[derive(Clone)]
pub struct Variable {
    pub nom: Rc<str>,
    pub adresse: Adresse,
    /// Déclarée avec `constante`.
    pub constante: bool,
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

/// Texte d'un programme ou d'un module, pour situer ses erreurs.
#[derive(Debug, Default)]
pub struct Source {
    /// Nom du fichier ; vide si l'appelant le connaît déjà.
    pub nom: String,
    pub texte: String,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Place {
    Normale,
    /// `*reste` : les valeurs en trop, dans un tuple.
    Reste,
    /// Après `*` : se donne par son nom.
    Nommee,
    /// `**options` : les valeurs nommées en trop, dans un dictionnaire.
    Options,
}

pub struct Parametre {
    pub nom: Rc<str>,
    pub place: Place,
    pub defaut: Option<Expression>,
    pub annotation: Option<Expression>,
}

/// Nom de la fonction cachée qui refait une valeur de départ.
pub(crate) const DEPART: &str = "·départ";

impl Parametre {
    /// La fonction cachée, si la valeur de départ est refaite à chaque appel.
    pub(crate) fn refaite(&self) -> bool {
        matches!(&self.defaut, Some(Expression { noeud: Noeud::Anonyme(d), .. }) if &*d.nom == DEPART)
    }

    /// La valeur de départ telle que l'auteur l'a écrite.
    pub(crate) fn ecrite(&self) -> Option<&Expression> {
        let valeur = self.defaut.as_ref()?;
        let Noeud::Anonyme(d) = &valeur.noeud else {
            return Some(valeur);
        };
        match d.corps.first().map(|i| &i.action) {
            Some(Action::Retourner(Some(x))) if &*d.nom == DEPART => Some(x),
            _ => Some(valeur),
        }
    }
}

/// Ce que contient une définition.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum Sorte {
    #[default]
    Fonction,
    /// Fonction dont le corps s'exécute dans la boucle d'événements de Python.
    Asynchrone,
    /// Formule d'une variable `toujours`.
    Formule,
    /// Corps d'une classe : ses noms deviennent les membres de la classe.
    Classe,
    Comprehension {
        dictionnaire: bool,
    },
}

#[derive(Default)]
pub struct Definition {
    pub nom: Rc<str>,
    pub sorte: Sorte,
    pub parametres: Vec<Parametre>,
    /// Aucun paramètre n'a de défaut, d'étoile ni d'ordre imposé.
    pub simple: bool,
    pub retour: Option<Expression>,
    /// Les mêmes types, prêts à être vérifiés.
    pub signature: Option<Box<Signature>>,
    pub decorateurs: Vec<Expression>,
    /// `toujours x = formule parce que "..."`
    pub justification: Option<Expression>,
    pub corps: Bloc,
    /// Texte où la fonction est écrite, pour situer ses erreurs.
    pub source: Rc<Source>,
    /// Place maximale prise sur la pile par un appel.
    pub hauteur: usize,
    /// Noms des variables locales, dans l'ordre de leurs rangs.
    pub locales: Vec<Rc<str>>,
    /// Noms lus dans la fonction mais définis ailleurs.
    pub libres: Vec<Rc<str>>,
    /// Variables partagées à prendre à la fonction englobante.
    pub captures: Vec<usize>,
    /// Noms des variables partagées : celles qui sont prises, puis celles qui
    /// sont créées. Le débogueur les montre.
    pub noms_partages: Vec<Rc<str>>,
    /// Variables partagées créées à chaque appel.
    pub partagees: usize,
    /// Paramètres partagés : rang du paramètre, rang de la case.
    pub parametres_partages: Vec<(usize, usize)>,
    /// Rang de la définition dans son texte, à partir de 1 : une tâche relit le
    /// texte et y retrouve la même. 0 pour ce qui n'est pas un programme entier.
    pub numero: usize,
    /// Forme intermédiaire du corps.
    pub code: Cellule,
    /// Ce qu'une formule qui l'emploie doit surveiller.
    pub(crate) analyse: crate::formules::Analyse,
}

impl Definition {
    /// Texte placé au début du corps pour décrire ce que fait la définition.
    pub fn documentation(&self) -> Option<&Rc<String>> {
        match &self.corps.first()?.action {
            Action::Expression(Expression {
                noeud: Noeud::Texte(t),
                ..
            }) => Some(t),
            _ => None,
        }
    }
}

/// Ce qu'une classe permet.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum NatureClasse {
    #[default]
    Ordinaire,
    /// Ne crée pas d'objet : une classe héritière la complète.
    Abstraite,
    /// Aucune classe n'en hérite.
    Finale,
    /// Ne contient que les méthodes à définir.
    Interface,
    /// Liste fermée de membres, créés avec elle.
    Enumeration,
}

/// Code qui a le droit d'employer un membre.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum Visibilite {
    #[default]
    Publique,
    /// Le même module.
    Interne,
    /// La classe et celles qui en héritent.
    Protegee,
    /// La seule classe qui le déclare.
    Privee,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum GenreMembre {
    Attribut,
    Fonction,
    Propriete,
}

/// Membre annoncé par `attribut`, `propriété` ou une fonction qualifiée.
pub struct Declaration {
    pub nom: Rc<str>,
    pub genre: GenreMembre,
    /// `None` si l'auteur n'a rien écrit.
    pub visibilite: Option<Visibilite>,
    pub constant: bool,
    /// Tenu par la classe et non par chaque objet.
    pub partage: bool,
    pub abstrait: bool,
    pub finale: bool,
    /// L'attribut a une valeur de départ.
    pub defaut: bool,
    /// Nombre de paramètres, objet compris, d'une fonction à définir.
    pub parametres: usize,
    pub annotation: Option<Expression>,
    /// Le même type, prêt à être vérifié.
    pub type_: Option<Type>,
    pub etendue: Etendue,
}

/// Membre caché qui donne la valeur de départ d'un attribut.
pub fn nom_de_depart(nom: &str) -> Rc<str> {
    format!("·attribut·{nom}").into()
}

/// Membre caché qui reçoit la valeur donnée à une propriété.
pub fn nom_de_modification(nom: &str) -> Rc<str> {
    format!("·modifier·{nom}").into()
}

pub struct DefinitionClasse {
    pub definition: Rc<Definition>,
    pub nature: NatureClasse,
    /// Place de son nom dans le texte.
    pub place: Etendue,
    /// Nombre d'interfaces, placées à la fin de `bases`.
    pub interfaces: usize,
    pub declarations: Vec<Declaration>,
    /// Classes de base, puis options comme `metaclass=...`.
    pub bases: Arguments,
    /// Variable cachée qui garde la classe pour `parent()`.
    pub secrete: Variable,
}

#[derive(Clone)]
pub struct Expression {
    pub noeud: Noeud,
    /// Endroit à montrer si l'évaluation de ce nœud échoue.
    pub etendue: Etendue,
    /// Hauteur du sous-arbre, bornée par le parser pour que le parcours
    /// récursif ne puisse pas épuiser la pile.
    pub hauteur: usize,
}

#[derive(Clone)]
pub enum Argument {
    Simple(Expression),
    /// `nom=valeur`
    Nomme(Rc<str>, Expression),
    /// `*liste`
    Etoile(Expression),
    /// `**dictionnaire`
    Etoiles(Expression),
}

#[derive(Clone)]
pub struct Arguments {
    pub valeurs: Vec<Argument>,
    /// Vrai si toutes les valeurs sont données par leur position.
    pub simples: bool,
}

#[derive(Clone)]
pub enum Morceau {
    Texte(Rc<str>),
    /// Expression entre accolades et son format.
    Valeur(Expression, Rc<str>),
}

#[derive(Clone)]
pub enum Noeud {
    Entier(i64),
    /// Entier de plus de 64 bits.
    Grand(Rc<Grand>),
    Decimal(f64),
    Texte(Rc<String>),
    Booleen(bool),
    Rien,
    /// `...`
    Points,
    /// `f"..."`
    Format(Vec<Morceau>),
    Nom(Variable),
    Unaire(OpUnaire, Box<Expression>),
    Binaire(OpBinaire, Box<Expression>, Box<Expression>),
    /// `a < b < c` : chaque terme n'est évalué qu'une fois.
    Comparaison(Box<Expression>, Vec<(OpComparaison, Etendue, Expression)>),
    /// `a si condition sinon b`, rangé condition d'abord.
    Selon(Box<(Expression, Expression, Expression)>),
    Appel(Box<Expression>, Arguments),
    /// `objet.nom(...)`, avec la méthode de Feron qui porte ce nom.
    Methode(Box<Expression>, Rc<str>, Option<Methode>, Arguments),
    Attribut(Box<Expression>, Rc<str>),
    Element(Box<Expression>, Box<Expression>),
    /// `début:fin:pas`, entre les crochets d'un élément.
    Tranche(Box<[Option<Expression>; 3]>),
    Liste(Vec<Expression>),
    Tuple(Vec<Expression>),
    Dictionnaire(Vec<(Expression, Expression)>),
    /// La collection parcourue, puis le reste de la compréhension.
    Comprehension(Box<Expression>, Rc<Definition>),
    /// `fonction(x): x + 1`
    Anonyme(Rc<Definition>),
    /// `parent()` : la classe en cours, puis l'objet.
    Parent(Variable, Variable),
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum OpUnaire {
    Plus,
    Moins,
    Non,
    /// `~`
    Inverse,
    /// `*l` dans une liste ou un tuple. Dans un dictionnaire, `**d` est rangé
    /// comme une clé, avec `rien` pour valeur. Ne s'évalue jamais seul.
    Etaler,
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
    /// `@`, le produit de matrices.
    Matrices,
    /// `&`, `|` et `^`, bit à bit ou élément par élément.
    EtBinaire,
    OuBinaire,
    OuExclusif,
    DecalerGauche,
    DecalerDroite,
    Et,
    Ou,
    /// `à défaut` : la droite remplace `rien`.
    ADefaut,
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
            Self::Inverse => "~",
            Self::Etaler => "*",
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
            Self::Matrices => "@",
            Self::EtBinaire => "&",
            Self::OuBinaire => "|",
            Self::OuExclusif => "^",
            Self::DecalerGauche => "<<",
            Self::DecalerDroite => ">>",
            Self::Et => "et",
            Self::Ou => "ou",
            Self::ADefaut => "à défaut",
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

impl Expression {
    /// Vrai pour `*l`, dans une liste, un tuple ou un dictionnaire.
    pub fn est_etalee(&self) -> bool {
        matches!(self.noeud, Noeud::Unaire(OpUnaire::Etaler, _))
    }

    /// Variables que l'expression lit directement, sans doublon.
    pub fn variables<'a>(&'a self, noms: &mut Vec<&'a Variable>) {
        match &self.noeud {
            Noeud::Nom(v) if noms.iter().all(|n| n.nom != v.nom) => noms.push(v),
            Noeud::Unaire(_, a) | Noeud::Attribut(a, _) => a.variables(noms),
            Noeud::Binaire(_, a, b) | Noeud::Element(a, b) => {
                a.variables(noms);
                b.variables(noms);
            }
            Noeud::Comparaison(a, suites) => {
                a.variables(noms);
                suites.iter().for_each(|(_, _, e)| e.variables(noms));
            }
            Noeud::Appel(a, arguments) | Noeud::Methode(a, _, _, arguments) => {
                a.variables(noms);
                for argument in &arguments.valeurs {
                    if let Argument::Simple(e) | Argument::Nomme(_, e) = argument {
                        e.variables(noms);
                    }
                }
            }
            _ => {}
        }
    }
}

impl Default for Arguments {
    fn default() -> Self {
        Self {
            valeurs: Vec::new(),
            simples: true,
        }
    }
}

impl Variable {
    pub fn nouvelle(nom: &str) -> Self {
        Self {
            nom: nom.into(),
            adresse: Adresse::Inconnue,
            constante: false,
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

fn arguments(a: &Arguments) -> impl Iterator<Item = Arbre> + '_ {
    a.valeurs.iter().map(|a| match a {
        Argument::Simple(e) => e.arbre(),
        Argument::Nomme(nom, e) => Arbre::nouveau(format!("{nom}="), vec![e.arbre()]),
        Argument::Etoile(e) => Arbre::nouveau("*", vec![e.arbre()]),
        Argument::Etoiles(e) => Arbre::nouveau("**", vec![e.arbre()]),
    })
}

impl Definition {
    fn titre(&self) -> String {
        let parametres: Vec<String> = self
            .parametres
            .iter()
            .map(|p| {
                let etoiles = match p.place {
                    Place::Reste => "*",
                    Place::Options => "**",
                    _ => "",
                };
                format!("{etoiles}{}", p.nom)
            })
            .collect();
        format!("fonction {}({})", self.nom, parametres.join(", "))
    }
}

impl Expression {
    pub fn arbre(&self) -> Arbre {
        let (libelle, enfants): (String, Vec<Arbre>) = match &self.noeud {
            Noeud::Entier(n) => (n.to_string(), Vec::new()),
            Noeud::Grand(n) => (n.to_string(), Vec::new()),
            Noeud::Decimal(d) => (format!("{d:?}"), Vec::new()),
            Noeud::Texte(t) => (format!("{t:?}"), Vec::new()),
            Noeud::Booleen(b) => ((if *b { "vrai" } else { "faux" }).into(), Vec::new()),
            Noeud::Rien => ("rien".into(), Vec::new()),
            Noeud::Points => ("...".into(), Vec::new()),
            Noeud::Format(morceaux) => (
                "texte formaté".into(),
                morceaux
                    .iter()
                    .map(|m| match m {
                        Morceau::Texte(t) => Arbre::nouveau(format!("{t:?}"), Vec::new()),
                        Morceau::Valeur(e, format) if format.is_empty() => e.arbre(),
                        Morceau::Valeur(e, format) => {
                            Arbre::nouveau(format!(":{format}"), vec![e.arbre()])
                        }
                    })
                    .collect(),
            ),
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
            Noeud::Selon(s) => (
                "si sinon".into(),
                vec![s.0.arbre(), s.1.arbre(), s.2.arbre()],
            ),
            Noeud::Appel(cible, a) => match &cible.noeud {
                Noeud::Nom(v) => (format!("{}()", v.nom), arguments(a).collect()),
                _ => {
                    let mut enfants = vec![cible.arbre()];
                    enfants.extend(arguments(a));
                    ("appel".into(), enfants)
                }
            },
            Noeud::Methode(objet, nom, _, a) => {
                let mut enfants = vec![objet.arbre()];
                enfants.extend(arguments(a));
                (format!(".{nom}()"), enfants)
            }
            Noeud::Attribut(objet, nom) => (format!(".{nom}"), vec![objet.arbre()]),
            Noeud::Element(objet, rang) => match &rang.noeud {
                Noeud::Tranche(bornes) => {
                    let mut enfants = vec![objet.arbre()];
                    enfants.extend(tranche(bornes));
                    ("[:]".into(), enfants)
                }
                _ => ("[]".into(), vec![objet.arbre(), rang.arbre()]),
            },
            Noeud::Tranche(bornes) => (":".into(), tranche(bornes)),
            Noeud::Liste(e) => ("liste".into(), liste(e)),
            Noeud::Tuple(e) => ("tuple".into(), liste(e)),
            Noeud::Dictionnaire(paires) => (
                "dictionnaire".into(),
                paires
                    .iter()
                    .map(|(c, v)| match &c.noeud {
                        Noeud::Unaire(OpUnaire::Etaler, d) => Arbre::nouveau("**", vec![d.arbre()]),
                        _ => Arbre::nouveau(":", vec![c.arbre(), v.arbre()]),
                    })
                    .collect(),
            ),
            Noeud::Comprehension(source, d) => {
                let mut enfants = vec![source.arbre()];
                enfants.extend(d.corps.iter().map(Instruction::arbre));
                ("compréhension".into(), enfants)
            }
            Noeud::Anonyme(d) => (d.titre(), d.corps.iter().map(Instruction::arbre).collect()),
            Noeud::Parent(..) => ("parent()".into(), Vec::new()),
        };
        Arbre { libelle, enfants }
    }
}

fn tranche(bornes: &[Option<Expression>; 3]) -> Vec<Arbre> {
    let mut enfants: Vec<Arbre> = bornes
        .iter()
        .zip(["début", "fin", "pas"])
        .map(|(b, nom)| match b {
            Some(e) => e.arbre(),
            None => Arbre::nouveau(nom, Vec::new()),
        })
        .collect();
    if bornes[2].is_none() {
        enfants.pop();
    }
    enfants
}

impl Cible {
    fn arbre(&self) -> Arbre {
        match self {
            Cible::Nom(v) => Arbre::nouveau(&*v.nom, Vec::new()),
            Cible::Element(objet, rang) => Arbre::nouveau("[]", vec![objet.arbre(), rang.arbre()]),
            Cible::Attribut(objet, nom, _) => {
                Arbre::nouveau(format!(".{nom}"), vec![objet.arbre()])
            }
            Cible::Plusieurs(cibles, _) => {
                Arbre::nouveau("tuple", cibles.iter().map(Cible::arbre).collect())
            }
            Cible::Reste(cible) => Arbre::nouveau("*", vec![cible.arbre()]),
        }
    }
}

impl Contrat {
    fn arbre(&self) -> Arbre {
        let mut enfants = vec![self.condition.arbre()];
        enfants.extend(self.message.as_ref().map(Expression::arbre));
        let titre = if self.garantie { "garantit" } else { "exige" };
        Arbre::nouveau(titre, enfants)
    }
}

impl Instruction {
    pub fn arbre(&self) -> Arbre {
        let feuille = |t: &str| Arbre::nouveau(t, Vec::new());
        match &self.action {
            Action::Expression(e) => e.arbre(),
            Action::Affectation(cible, e) => Arbre::nouveau("=", vec![cible.arbre(), e.arbre()]),
            Action::Modifier(cible, op, e) => {
                Arbre::nouveau(format!("{op}="), vec![cible.arbre(), e.arbre()])
            }
            Action::Annotation(v, t, valeur) => {
                let mut enfants = vec![feuille(&v.nom), t.arbre()];
                enfants.extend(valeur.as_ref().map(Expression::arbre));
                Arbre::nouveau(":", enfants)
            }
            Action::Supprimer(cibles) => {
                Arbre::nouveau("supprimer", cibles.iter().map(Cible::arbre).collect())
            }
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
            Action::Choix(c) => bloc("selon", &c.corps),
            Action::SansCas(_) => feuille("aucun cas"),
            Action::TantQue(condition, corps) => {
                Arbre::nouveau("tant que", vec![condition.arbre(), bloc("répéter", corps)])
            }
            Action::Pour(cible, e, corps) => Arbre::nouveau(
                "pour",
                vec![cible.arbre(), e.arbre(), bloc("répéter", corps)],
            ),
            Action::Arreter => feuille("arrêter"),
            Action::Continuer => feuille("continuer"),
            Action::Fonction(_, d) => {
                let mut arbre = bloc(&d.titre(), &d.corps);
                for (rang, decorateur) in d.decorateurs.iter().enumerate() {
                    arbre
                        .enfants
                        .insert(rang, Arbre::nouveau("@", vec![decorateur.arbre()]));
                }
                arbre
            }
            Action::Classe(v, d) => {
                let mut enfants: Vec<Arbre> = arguments(&d.bases).collect();
                enfants.push(bloc("membres", &d.definition.corps));
                Arbre::nouveau(format!("classe {}", v.nom), enfants)
            }
            Action::Retourner(e) => Arbre::nouveau(
                "retourner",
                e.iter().map(Expression::arbre).collect::<Vec<_>>(),
            ),
            Action::Toujours(v, d) => bloc(&format!("toujours {}", v.nom), &d.corps),
            Action::Pourquoi(e, facon, nom) => {
                let mut titre = String::from("pourquoi");
                titre.push_str(match facon {
                    Facon::Technique => "",
                    Facon::Claire => " en clair",
                    Facon::Donnees => " en données",
                });
                if let Some(v) = nom {
                    titre.push_str(&format!(", comme {}", v.nom));
                }
                Arbre::nouveau(titre, vec![e.arbre()])
            }
            Action::Justifier(corps, e) => {
                let mut enfants: Vec<Arbre> = corps.iter().map(Instruction::arbre).collect();
                enfants.push(e.arbre());
                Arbre::nouveau("parce que", enfants)
            }
            Action::Emprunter(variables) => {
                let noms: Vec<&str> = variables.iter().map(|v| &*v.nom).collect();
                Arbre::nouveau(format!("modifie {}", noms.join(", ")), Vec::new())
            }
            Action::Exiger(c) => c.arbre(),
            Action::Garantir(g) => {
                let mut arbre = bloc("corps", &g.corps);
                arbre.enfants.extend(g.contrats.iter().map(Contrat::arbre));
                arbre
            }
            Action::Essayer(essai) => {
                let mut enfants = vec![bloc("essai", &essai.corps)];
                let titre = if essai.atomique {
                    "tout ou rien"
                } else {
                    "essayer"
                };
                for sauf in &essai.saufs {
                    let titre = match &sauf.nom {
                        Some(v) => format!("sauf comme {}", v.nom),
                        None => "sauf".into(),
                    };
                    let mut arbre = bloc(&titre, &sauf.corps);
                    if let Some(types) = &sauf.types {
                        arbre.enfants.insert(0, types.arbre());
                    }
                    enfants.push(arbre);
                }
                enfants.extend(essai.finalement.as_ref().map(|f| bloc("finalement", f)));
                Arbre::nouveau(titre, enfants)
            }
            Action::Avec(ressources, corps) => {
                let mut enfants = Vec::new();
                for (e, cible) in ressources {
                    enfants.push(e.arbre());
                    enfants.extend(cible.as_ref().map(Cible::arbre));
                }
                enfants.push(bloc("corps", corps));
                Arbre::nouveau("avec", enfants)
            }
            Action::Importer(modules) => Arbre::nouveau(
                "importer",
                modules.iter().map(|m| feuille(&m.module)).collect(),
            ),
            Action::Depuis(module, noms) => Arbre::nouveau(
                format!("depuis {module} importer"),
                noms.iter().map(|(nom, _)| feuille(nom)).collect(),
            ),
            Action::Recolter(e, None) => Arbre::nouveau("garder", vec![e.arbre()]),
            Action::Recolter(c, Some(v)) => Arbre::nouveau("garder", vec![c.arbre(), v.arbre()]),
        }
    }
}
