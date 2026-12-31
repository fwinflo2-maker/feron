//! Portée des variables. Avant l'exécution, chaque nom reçoit l'emplacement
//! où l'évaluateur trouvera sa valeur.
//!
//! La règle est celle de Python : un nom qui reçoit une valeur dans une
//! fonction est local à cette fonction, sauf après `modifie`. Sinon, il est
//! cherché dans les fonctions qui l'entourent, puis parmi les variables du
//! programme.

use crate::ast::{
    Action, Adresse, Argument, Arguments, Bloc, Cible, Contrat, Definition, Expression,
    Instruction, Morceau, Noeud, Parametre, Sorte, Source, Variable,
};
use crate::erreurs::{Erreur, Etendue, Genre};
use crate::internes::Interne;
use crate::valeurs::Valeur;
use std::cell::Cell;
use std::collections::{HashMap, HashSet};
use std::rc::Rc;

/// Variables d'un module. Elles survivent d'une saisie à l'autre dans la
/// console. Les fonctions fournies par Feron en font partie.
#[derive(Default)]
pub struct Globales {
    rangs: HashMap<Rc<str>, usize>,
    pub valeurs: Vec<Option<Valeur>>,
    /// Nombre de valeurs fournies par Feron, placées au début.
    fournies: usize,
    /// Noms que le programme déclare avec `constante`.
    pub constantes: HashSet<Rc<str>>,
    /// Fonctions de ce module qui sont aussi fournies partout : `diviser`.
    pub natives: HashSet<Rc<str>>,
}

/// Vrai si ce nom désigne encore ce que Feron fournit : un module peut définir
/// sa propre fonction `copier`.
fn est_fournie(nom: &str, v: &Valeur) -> bool {
    match v {
        Valeur::Interne(Interne::DiviserExact) => nom == "diviser",
        Valeur::Interne(i) => i.nom() == nom,
        Valeur::Classe(c) => c.fournie && *c.nom == *nom,
        _ => false,
    }
}

impl Globales {
    pub fn nouvelles(fournies: &[(Rc<str>, Valeur)]) -> Self {
        let mut globales = Self::default();
        for (nom, valeur) in fournies {
            let rang = globales.rang(nom);
            globales.valeurs[rang] = Some(valeur.clone());
        }
        globales.fournies = globales.valeurs.len();
        globales
    }

    pub fn obtenir(&self, nom: &str) -> Option<&Valeur> {
        self.valeurs[*self.rangs.get(nom)?].as_ref()
    }

    pub fn adresse(&self, nom: &str) -> Option<Adresse> {
        self.rangs.get(nom).map(|rang| Adresse::Globale(*rang))
    }

    /// Range une valeur et renvoie celle qu'elle remplace.
    pub fn ranger(&mut self, nom: &Rc<str>, valeur: Option<Valeur>) -> Option<Valeur> {
        let rang = self.rang(nom);
        std::mem::replace(&mut self.valeurs[rang], valeur)
    }

    /// Valeur définie par le module lui-même, et non fournie par Feron.
    pub fn propre(&self, nom: &str) -> Option<&Valeur> {
        let rang = *self.rangs.get(nom)?;
        self.valeurs[rang]
            .as_ref()
            .filter(|v| rang >= self.fournies || self.natives.contains(nom) || !est_fournie(nom, v))
    }

    /// Noms définis par le module lui-même.
    pub fn propres(&self) -> impl Iterator<Item = &str> {
        self.rangs
            .iter()
            .filter(|(nom, r)| {
                self.valeurs[**r].as_ref().is_some_and(|v| {
                    **r >= self.fournies || self.natives.contains(*nom) || !est_fournie(nom, v)
                })
            })
            .map(|(nom, _)| nom.as_ref())
    }

    fn rang(&mut self, nom: &Rc<str>) -> usize {
        if let Some(rang) = self.rangs.get(nom) {
            return *rang;
        }
        self.rangs.insert(nom.clone(), self.valeurs.len());
        self.valeurs.push(None);
        self.valeurs.len() - 1
    }

    pub fn est_definie(&self, nom: &str) -> bool {
        self.obtenir(nom).is_some()
    }

    /// Noms qui ont une valeur, pour proposer une correction.
    pub fn noms(&self) -> impl Iterator<Item = &str> {
        self.rangs
            .iter()
            .filter(|(_, rang)| self.valeurs[**rang].is_some())
            .map(|(nom, _)| nom.as_ref())
    }
}

/// Donne une adresse à chaque variable du programme. Vrai s'il contient
/// l'instruction `pourquoi`, à quelque profondeur que ce soit.
pub fn resoudre(programme: &mut Bloc, source: &Rc<Source>, globales: &mut Globales) -> bool {
    bloc(programme, &mut |noeud| {
        if let Visite::Fonction(d) = noeud {
            preparer(d);
        }
    });
    let mut portee = Portee {
        source,
        globales,
        compteur: Some(&Cell::new(0)),
        fonction: None,
        interieures: None,
        interroge: false,
    };
    portee.bloc(programme);
    portee.interroge
}

/// Définitions d'un programme dont les adresses viennent d'être données, selon
/// leur numéro.
pub(crate) fn definitions(programme: &mut Bloc) -> HashMap<usize, Rc<Definition>> {
    fn recenser(b: &mut Bloc, table: &mut HashMap<usize, Rc<Definition>>) {
        bloc(b, &mut |vu| match vu {
            Visite::Fonction(d) => recenser(&mut d.corps, table),
            Visite::Faite(d) => {
                table.insert(d.numero, d.clone());
            }
            _ => {}
        });
    }
    let mut table = HashMap::new();
    recenser(programme, &mut table);
    table
}

/// Donne ses adresses à une fonction créée hors d'un programme.
pub(crate) fn resoudre_seule(d: &mut Definition, source: &Rc<Source>, globales: &mut Globales) {
    preparer(d);
    let mut portee = Portee {
        source,
        globales,
        compteur: None,
        fonction: None,
        interieures: None,
        interroge: false,
    };
    portee.definition(d);
}

/// Comme [`resoudre`], pour un texte lu à l'intérieur d'une fonction dont les
/// variables sont déjà placées.
pub(crate) fn resoudre_dans(
    instructions: &mut Bloc,
    source: &Rc<Source>,
    connues: Option<HashMap<Rc<str>, Adresse>>,
    globales: &mut Globales,
) {
    bloc(instructions, &mut |noeud| {
        if let Visite::Fonction(d) = noeud {
            preparer(d);
        }
    });
    let mut portee = Portee {
        source,
        globales,
        compteur: None,
        fonction: connues,
        interieures: None,
        interroge: false,
    };
    portee.bloc(instructions);
}

/// Noms qui reçoivent une valeur dans un bloc, autant de fois qu'ils en
/// reçoivent.
pub(crate) fn ecrites(instructions: &mut Bloc) -> Vec<Rc<str>> {
    let mut noms = Vec::new();
    bloc(instructions, &mut |vu| {
        if let Visite::Ecrite(v) = vu {
            noms.push(v.nom.clone());
        }
    });
    noms
}

/// Ce que les parcours rencontrent.
enum Visite<'a> {
    /// Le nom reçoit une valeur.
    Ecrite(&'a mut Variable),
    Lue(&'a mut Variable),
    /// Le nom suit `modifie`.
    Empruntee(&'a mut Variable),
    Fonction(&'a mut Definition),
    /// La même, une fois visitée.
    Faite(&'a Rc<Definition>),
    /// Une instruction `pourquoi`.
    Question,
}

fn bloc(instructions: &mut [Instruction], voir: &mut dyn FnMut(Visite)) {
    for instruction in instructions {
        match &mut instruction.action {
            Action::Expression(e) => expression(e, voir),
            Action::Affectation(c, e) => {
                expression(e, voir);
                cible(c, voir);
            }
            Action::Modifier(c, _, e) => {
                cible_lue(c, voir);
                expression(e, voir);
                cible(c, voir);
            }
            Action::Annotation(v, t, e) => {
                expression(t, voir);
                if let Some(e) = e {
                    expression(e, voir);
                }
                voir(Visite::Ecrite(v));
            }
            Action::Supprimer(cibles) => cibles.iter_mut().for_each(|c| cible(c, voir)),
            Action::Emprunter(variables) => {
                variables
                    .iter_mut()
                    .for_each(|v| voir(Visite::Empruntee(v)));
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
            Action::Choix(c) => bloc(&mut c.corps, voir),
            Action::SansCas(sujet) => expression(sujet, voir),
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
            Action::Justifier(corps, e) => {
                expression(e, voir);
                bloc(corps, voir);
            }
            Action::Pourquoi(e, _, v) => {
                voir(Visite::Question);
                expression(e, voir);
                if let Some(v) = v {
                    voir(Visite::Ecrite(v));
                }
            }
            Action::Toujours(v, d) => {
                definition(d, voir);
                voir(Visite::Ecrite(v));
            }
            Action::Fonction(v, d) => {
                definition(d, voir);
                voir(Visite::Ecrite(v));
            }
            Action::Classe(v, d) => {
                if let Some(d) = Rc::get_mut(d) {
                    arguments(&mut d.bases, voir);
                    definition(&mut d.definition, voir);
                    voir(Visite::Ecrite(&mut d.secrete));
                }
                voir(Visite::Ecrite(v));
            }
            Action::Essayer(essai) => {
                bloc(&mut essai.corps, voir);
                for sauf in &mut essai.saufs {
                    if let Some(types) = &mut sauf.types {
                        expression(types, voir);
                    }
                    if let Some(v) = &mut sauf.nom {
                        voir(Visite::Ecrite(v));
                    }
                    bloc(&mut sauf.corps, voir);
                }
                if let Some(corps) = &mut essai.finalement {
                    bloc(corps, voir);
                }
            }
            Action::Avec(ressources, corps) => {
                for (e, c) in ressources {
                    expression(e, voir);
                    if let Some(c) = c {
                        cible(c, voir);
                    }
                }
                bloc(corps, voir);
            }
            Action::Importer(modules) => {
                for module in modules {
                    voir(Visite::Ecrite(&mut module.variable));
                }
            }
            Action::Depuis(_, noms) => {
                for (_, v) in noms {
                    voir(Visite::Ecrite(v));
                }
            }
            Action::Exiger(c) => contrat(c, voir),
            Action::Garantir(g) => {
                bloc(&mut g.corps, voir);
                voir(Visite::Ecrite(&mut g.resultat));
                g.contrats.iter_mut().for_each(|c| contrat(c, voir));
            }
            Action::Recolter(a, b) => {
                expression(a, voir);
                if let Some(b) = b {
                    expression(b, voir);
                }
            }
        }
    }
}

fn contrat(c: &mut Contrat, voir: &mut dyn FnMut(Visite)) {
    expression(&mut c.condition, voir);
    if let Some(message) = &mut c.message {
        expression(message, voir);
    }
}

/// Une définition : ses décorateurs, ses types et ses valeurs par défaut sont
/// calculés à l'extérieur, son corps à l'intérieur.
fn definition(d: &mut Rc<Definition>, voir: &mut dyn FnMut(Visite)) {
    // Le parser vient de la créer : elle n'est pas encore partagée.
    let Some(interieur) = Rc::get_mut(d) else {
        return;
    };
    for e in interieur
        .decorateurs
        .iter_mut()
        .chain(&mut interieur.retour)
        .chain(&mut interieur.justification)
    {
        expression(e, voir);
    }
    for parametre in &mut interieur.parametres {
        for e in [&mut parametre.defaut, &mut parametre.annotation]
            .into_iter()
            .flatten()
        {
            expression(e, voir);
        }
    }
    voir(Visite::Fonction(interieur));
    voir(Visite::Faite(d));
}

fn arguments(a: &mut Arguments, voir: &mut dyn FnMut(Visite)) {
    for argument in &mut a.valeurs {
        match argument {
            Argument::Simple(e)
            | Argument::Nomme(_, e)
            | Argument::Etoile(e)
            | Argument::Etoiles(e) => expression(e, voir),
        }
    }
}

/// `x += 1` lit x avant de le modifier.
fn cible_lue(c: &mut Cible, voir: &mut dyn FnMut(Visite)) {
    if let Cible::Nom(v) = c {
        voir(Visite::Lue(v));
    }
}

fn cible(c: &mut Cible, voir: &mut dyn FnMut(Visite)) {
    match c {
        Cible::Nom(v) => voir(Visite::Ecrite(v)),
        Cible::Element(objet, rang) => {
            expression(objet, voir);
            expression(rang, voir);
        }
        Cible::Attribut(objet, ..) => expression(objet, voir),
        Cible::Plusieurs(cibles, _) => cibles.iter_mut().for_each(|c| cible(c, voir)),
        Cible::Reste(c) => cible(c, voir),
    }
}

fn expression(e: &mut Expression, voir: &mut dyn FnMut(Visite)) {
    match &mut e.noeud {
        Noeud::Entier(_)
        | Noeud::Grand(_)
        | Noeud::Decimal(_)
        | Noeud::Texte(_)
        | Noeud::Booleen(_)
        | Noeud::Rien
        | Noeud::Points => {}
        Noeud::Format(morceaux) => {
            for morceau in morceaux {
                if let Morceau::Valeur(e, _) = morceau {
                    expression(e, voir);
                }
            }
        }
        Noeud::Nom(v) => voir(Visite::Lue(v)),
        Noeud::Parent(classe, objet) => {
            voir(Visite::Lue(classe));
            voir(Visite::Lue(objet));
        }
        Noeud::Unaire(_, a) | Noeud::Attribut(a, _) => expression(a, voir),
        Noeud::Selon(s) => {
            expression(&mut s.0, voir);
            expression(&mut s.1, voir);
            expression(&mut s.2, voir);
        }
        Noeud::Binaire(_, a, b) | Noeud::Element(a, b) => {
            expression(a, voir);
            expression(b, voir);
        }
        Noeud::Comparaison(a, suites) => {
            expression(a, voir);
            suites.iter_mut().for_each(|(_, _, e)| expression(e, voir));
        }
        Noeud::Appel(a, valeurs) | Noeud::Methode(a, _, _, valeurs) => {
            expression(a, voir);
            arguments(valeurs, voir);
        }
        Noeud::Tranche(bornes) => bornes
            .iter_mut()
            .flatten()
            .for_each(|e| expression(e, voir)),
        Noeud::Comprehension(source, d) => {
            expression(source, voir);
            definition(d, voir);
        }
        Noeud::Anonyme(d) => definition(d, voir),
        Noeud::Liste(es) | Noeud::Tuple(es) => es.iter_mut().for_each(|e| expression(e, voir)),
        Noeud::Dictionnaire(paires) => {
            for (cle, valeur) in paires {
                expression(cle, voir);
                expression(valeur, voir);
            }
        }
    }
}

/// Vérifie les `modifie` d'une fonction : le nom ne sert pas avant, et n'est
/// ni un paramètre ni une constante de cette fonction.
pub(crate) fn verifier_empruntees(
    parametres: &[Parametre],
    constantes: &[(Rc<str>, Etendue)],
    corps: &mut Bloc,
) -> Result<(), Erreur> {
    let emprunte = |i: &Instruction| matches!(i.action, Action::Emprunter(_));
    if !corps.iter().any(emprunte) {
        return Ok(());
    }
    let mut vus: HashSet<Rc<str>> = HashSet::new();
    for instruction in corps {
        if let Action::Emprunter(variables) = &instruction.action {
            for Variable { nom, .. } in variables {
                let (cause, aide) = if parametres.iter().any(|p| p.nom == *nom) {
                    (
                        "est un paramètre de cette fonction",
                        "donnez un autre nom au paramètre",
                    )
                } else if constantes.iter().any(|(c, _)| c == nom) {
                    (
                        "est aussi une constante de cette fonction",
                        "choisissez un autre nom pour la constante",
                    )
                } else if vus.contains(nom) {
                    (
                        "sert déjà plus haut dans la fonction",
                        "placez « modifie » au début de la fonction",
                    )
                } else {
                    continue;
                };
                let message = format!("« modifie {nom} » : « {nom} » {cause}");
                let erreur = Erreur::nouvelle(Genre::Syntaxe, message, instruction.etendue);
                return Err(erreur.avec_aide(aide));
            }
        }
        bloc(std::slice::from_mut(instruction), &mut |noeud| {
            if let Visite::Ecrite(v) | Visite::Lue(v) = noeud {
                vus.insert(v.nom.clone());
            }
        });
    }
    Ok(())
}

/// Fonction intérieure qui change cette variable du bloc avec `modifie`.
pub(crate) fn emprunteuse(corps: &mut Bloc, nom: &str) -> Option<Rc<str>> {
    let mut trouvee = None;
    bloc(corps, &mut |noeud| {
        let Visite::Fonction(d) = noeud else { return };
        if trouvee.is_some() {
            return;
        }
        let mut empruntee = false;
        bloc(&mut d.corps, &mut |noeud| {
            empruntee |= matches!(noeud, Visite::Empruntee(v) if *v.nom == *nom);
        });
        // Une classe ne cache pas les variables du dehors à ses méthodes.
        trouvee = if empruntee {
            Some(d.nom.clone())
        } else if d.sorte != Sorte::Classe && locales(d).iter().any(|n| **n == *nom) {
            None
        } else {
            emprunteuse(&mut d.corps, nom)
        };
    });
    trouvee
}

/// Noms locaux d'une fonction, dans l'ordre : paramètres d'abord.
fn locales(d: &mut Definition) -> Vec<Rc<str>> {
    let mut noms: Vec<Rc<str>> = d.parametres.iter().map(|p| p.nom.clone()).collect();
    let mut vus: HashSet<Rc<str>> = noms.iter().cloned().collect();
    bloc(&mut d.corps, &mut |noeud| match noeud {
        Visite::Ecrite(v) => {
            if vus.insert(v.nom.clone()) {
                noms.push(v.nom.clone());
            }
        }
        // `modifie` précède tout emploi du nom : il n'est jamais local.
        Visite::Empruntee(v) => drop(vus.insert(v.nom.clone())),
        _ => {}
    });
    noms
}

/// « · » marque les noms que l'interpréteur se réserve.
fn est_reserve(nom: &str) -> bool {
    nom.starts_with('·')
}

/// Une valeur de départ qui construit quelque chose est refaite à chaque
/// appel : elle devient le corps d'une fonction cachée. Les noms qu'elle lit
/// gardent leur valeur de la définition, `f(x=i)` comme `f(x=[i])` : la
/// fonction les reçoit comme ses propres valeurs de départ.
fn departs(d: &mut Definition) {
    for parametre in &mut d.parametres {
        if !parametre.defaut.as_ref().is_some_and(construit) {
            continue;
        }
        let Some(valeur) = parametre.defaut.take() else {
            continue;
        };
        let (etendue, hauteur) = (valeur.etendue, valeur.hauteur + 1);
        let mut calcul = Definition {
            nom: crate::ast::DEPART.into(),
            corps: vec![Instruction::nouvelle(
                Action::Retourner(Some(valeur)),
                etendue,
            )],
            ..Definition::default()
        };
        calcul.parametres = lus_tout_de_suite(&mut calcul.corps)
            .into_iter()
            .map(|nom| Parametre {
                defaut: Some(Expression {
                    noeud: Noeud::Nom(Variable::nouvelle(&nom)),
                    etendue,
                    hauteur: 1,
                }),
                nom,
                place: crate::ast::Place::Normale,
                annotation: None,
            })
            .collect();
        calcul.simple = calcul.parametres.is_empty();
        preparer_corps(&mut calcul);
        parametre.defaut = Some(Expression {
            noeud: Noeud::Anonyme(Rc::new(calcul)),
            etendue,
            hauteur,
        });
    }
}

/// Vrai si le calcul donne un objet nouveau, qu'un appel pourrait modifier.
fn construit(e: &Expression) -> bool {
    match &e.noeud {
        Noeud::Liste(_) | Noeud::Dictionnaire(_) | Noeud::Comprehension(..) => true,
        Noeud::Methode(..) => true,
        // Un nombre exact ne change pas.
        Noeud::Appel(f, _) => !matches!(&f.noeud, Noeud::Nom(v) if &*v.nom == "exact"),
        Noeud::Tuple(elements) => elements.iter().any(construit),
        Noeud::Unaire(_, a) | Noeud::Attribut(a, _) => construit(a),
        Noeud::Binaire(_, a, b) | Noeud::Element(a, b) => construit(a) || construit(b),
        Noeud::Selon(s) => construit(&s.0) || construit(&s.1) || construit(&s.2),
        _ => false,
    }
}

/// Noms que ces instructions lisent en s'exécutant. Une compréhension
/// s'exécute aussitôt ; une fonction anonyme lit les siens plus tard.
fn lus_tout_de_suite(instructions: &mut Bloc) -> Vec<Rc<str>> {
    let mut noms: Vec<Rc<str>> = Vec::new();
    let mut ajouter = |nom: &Rc<str>| {
        if !est_reserve(nom) && !noms.contains(nom) {
            noms.push(nom.clone());
        }
    };
    bloc(instructions, &mut |noeud| match noeud {
        Visite::Lue(v) => ajouter(&v.nom),
        Visite::Fonction(d) if matches!(d.sorte, Sorte::Comprehension { .. }) => {
            preparer(d);
            d.libres.iter().for_each(&mut ajouter);
        }
        _ => {}
    });
    noms
}

/// Calcule la hauteur et les noms libres, en commençant par les fonctions
/// intérieures.
fn preparer(d: &mut Definition) {
    departs(d);
    preparer_corps(d);
}

fn preparer_corps(d: &mut Definition) {
    d.hauteur = hauteur(&d.corps);
    let locales: HashSet<Rc<str>> = locales(d).into_iter().collect();
    let mut libres = Vec::new();
    let mut vus = HashSet::new();
    let classe = d.sorte == Sorte::Classe;
    // Les méthodes ne voient pas les membres de leur classe par leur seul
    // nom : elles cherchent autour de la classe. Le nom réservé d'une classe
    // intérieure fait exception, `parent()` en a besoin.
    let mut ajouter = |nom: &Rc<str>, interieur: bool| {
        let visible = !locales.contains(nom) || classe && interieur && !est_reserve(nom);
        if visible && vus.insert(nom.clone()) {
            libres.push(nom.clone());
        }
    };
    bloc(&mut d.corps, &mut |noeud| match noeud {
        Visite::Lue(v) | Visite::Empruntee(v) => ajouter(&v.nom, false),
        Visite::Fonction(interieure) => {
            preparer(interieure);
            interieure.libres.iter().for_each(|nom| ajouter(nom, true));
        }
        Visite::Ecrite(_) | Visite::Faite(_) | Visite::Question => {}
    });
    d.libres = libres;
}

fn hauteur_contrat(c: &Contrat) -> usize {
    let message = c.message.as_ref().map_or(0, |m| m.hauteur);
    1 + c.condition.hauteur.max(message)
}

/// Place prise sur la pile par l'exécution d'un bloc.
fn hauteur(instructions: &Bloc) -> usize {
    let cible = |c: &Cible| {
        fn h(c: &Cible) -> usize {
            match c {
                Cible::Nom(_) => 0,
                Cible::Element(a, b) => a.hauteur.max(b.hauteur),
                Cible::Attribut(a, ..) => a.hauteur,
                Cible::Plusieurs(cs, _) => 1 + cs.iter().map(h).max().unwrap_or(0),
                Cible::Reste(c) => h(c),
            }
        }
        h(c)
    };
    1 + instructions
        .iter()
        .map(|i| match &i.action {
            Action::Expression(e) => e.hauteur,
            Action::Affectation(c, e) | Action::Modifier(c, _, e) => cible(c).max(e.hauteur),
            Action::Annotation(_, t, e) => t.hauteur.max(e.as_ref().map_or(0, |e| e.hauteur)),
            Action::Supprimer(cibles) => cibles.iter().map(cible).max().unwrap_or(0),
            Action::Si(branches, sinon) => branches
                .iter()
                .map(|(c, corps)| c.hauteur.max(hauteur(corps)))
                .chain(sinon.iter().map(hauteur))
                .max()
                .unwrap_or(0),
            Action::Choix(c) => hauteur(&c.corps),
            Action::SansCas(sujet) => sujet.hauteur,
            Action::TantQue(c, corps) => c.hauteur.max(hauteur(corps)),
            Action::Pour(c, e, corps) => cible(c).max(e.hauteur).max(hauteur(corps)),
            Action::Retourner(Some(e)) | Action::Pourquoi(e, ..) => e.hauteur,
            Action::Justifier(corps, e) => e.hauteur.max(hauteur(corps)),
            Action::Exiger(c) => hauteur_contrat(c),
            Action::Garantir(g) => g
                .contrats
                .iter()
                .map(hauteur_contrat)
                .fold(1 + hauteur(&g.corps), usize::max),
            Action::Essayer(essai) => std::iter::once(&essai.corps)
                .chain(essai.saufs.iter().map(|s| &s.corps))
                .chain(&essai.finalement)
                .map(hauteur)
                .chain(
                    essai
                        .saufs
                        .iter()
                        .filter_map(|s| s.types.as_ref())
                        .map(|t| t.hauteur),
                )
                .max()
                .unwrap_or(0),
            Action::Avec(ressources, corps) => ressources
                .iter()
                .map(|(e, c)| e.hauteur.max(c.as_ref().map_or(0, cible)))
                .fold(ressources.len() + hauteur(corps), usize::max),
            Action::Fonction(_, d) | Action::Toujours(_, d) => hauteur_definition(d),
            Action::Classe(_, d) => d
                .bases
                .valeurs
                .iter()
                .map(|a| match a {
                    Argument::Simple(e)
                    | Argument::Nomme(_, e)
                    | Argument::Etoile(e)
                    | Argument::Etoiles(e) => e.hauteur,
                })
                .fold(hauteur_definition(&d.definition), usize::max),
            Action::Recolter(a, b) => a.hauteur.max(b.as_ref().map_or(0, |b| b.hauteur)),
            Action::Arreter
            | Action::Continuer
            | Action::Emprunter(_)
            | Action::Importer(_)
            | Action::Depuis(..)
            | Action::Retourner(None) => 0,
        })
        .max()
        .unwrap_or(0)
}

/// Place prise par ce qui est calculé au moment de la définition.
fn hauteur_definition(d: &Definition) -> usize {
    d.decorateurs
        .iter()
        .chain(&d.retour)
        .chain(&d.justification)
        .chain(d.parametres.iter().flat_map(|p| {
            [&p.defaut, &p.annotation]
                .into_iter()
                .filter_map(Option::as_ref)
        }))
        .map(|e| e.hauteur)
        .max()
        .unwrap_or(0)
}

struct Portee<'a> {
    source: &'a Rc<Source>,
    globales: &'a mut Globales,
    /// Nombre de définitions déjà numérotées.
    compteur: Option<&'a Cell<usize>>,
    /// Noms connus de la fonction en cours ; `None` au niveau du programme.
    fonction: Option<HashMap<Rc<str>, Adresse>>,
    /// Noms que voient les fonctions intérieures, s'ils diffèrent : une classe
    /// ne leur montre pas ses membres.
    interieures: Option<HashMap<Rc<str>, Adresse>>,
    /// Vrai si une instruction `pourquoi` a été rencontrée.
    interroge: bool,
}

impl Portee<'_> {
    fn bloc(&mut self, instructions: &mut Bloc) {
        bloc(instructions, &mut |noeud| match noeud {
            Visite::Lue(v) | Visite::Ecrite(v) | Visite::Empruntee(v) => {
                let connue = self.fonction.as_ref().and_then(|f| f.get(&v.nom)).copied();
                v.adresse = connue.unwrap_or_else(|| Adresse::Globale(self.globales.rang(&v.nom)));
                if v.constante && matches!(v.adresse, Adresse::Globale(_)) {
                    self.globales.constantes.insert(v.nom.clone());
                }
            }
            Visite::Fonction(d) => self.definition(d),
            Visite::Faite(_) => {}
            Visite::Question => self.interroge = true,
        });
    }

    fn definition(&mut self, d: &mut Definition) {
        d.source = self.source.clone();
        if let Some(compteur) = self.compteur {
            compteur.set(compteur.get() + 1);
            d.numero = compteur.get();
        }
        let mut partagees: HashSet<Rc<str>> = HashSet::new();
        bloc(&mut d.corps, &mut |noeud| {
            if let Visite::Fonction(interieure) = noeud {
                partagees.extend(interieure.libres.iter().cloned());
            }
        });
        let mut adresses = HashMap::new();
        // Les variables prises à la fonction englobante viennent en premier.
        for nom in &d.libres {
            let visibles = self.interieures.as_ref().or(self.fonction.as_ref());
            let englobante = visibles.and_then(|f| f.get(nom));
            if let Some(Adresse::Partagee(case)) = englobante {
                adresses.insert(nom.clone(), Adresse::Partagee(d.captures.len()));
                d.captures.push(*case);
                d.noms_partages.push(nom.clone());
            }
        }
        let classe = d.sorte == Sorte::Classe;
        let mut interieures = classe.then(|| adresses.clone());
        for (rang, nom) in locales(d).into_iter().enumerate() {
            d.locales.push(nom.clone());
            let adresse = if (!classe || est_reserve(&nom)) && partagees.contains(&nom) {
                let case = d.captures.len() + d.partagees;
                d.partagees += 1;
                d.noms_partages.push(nom.clone());
                if rang < d.parametres.len() {
                    d.parametres_partages.push((rang, case));
                }
                Adresse::Partagee(case)
            } else {
                Adresse::Locale(rang)
            };
            if let (Some(vues), Adresse::Partagee(_)) = (&mut interieures, &adresse) {
                vues.insert(nom.clone(), adresse);
            }
            adresses.insert(nom, adresse);
        }
        let mut interieur = Portee {
            source: self.source,
            globales: &mut *self.globales,
            compteur: self.compteur,
            fonction: Some(adresses),
            interieures,
            interroge: false,
        };
        interieur.bloc(&mut d.corps);
        self.interroge |= interieur.interroge;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn pourquoi_se_voit_a_toute_profondeur() {
        let interroge = |texte: &str| {
            let mut programme = crate::analyser(texte).unwrap();
            let source = Rc::new(Source {
                nom: String::new(),
                texte: texte.into(),
            });
            resoudre(&mut programme, &source, &mut Globales::default())
        };
        for oui in [
            "x = 1\npourquoi x\n",
            "x = 1\npourquoi x + 1\n",
            "x = 1\nsi vrai:\n    pourquoi x\n",
            "fonction f(a):\n    fonction g():\n        pourquoi a\n",
            "classe C:\n    fonction f(soi):\n        pourquoi soi\n",
        ] {
            assert!(interroge(oui), "{oui}");
        }
        for non in [
            "pourquoi = 1\n",
            "afficher(\"pourquoi x\")\n",
            "# pourquoi x\n",
            "pourquoi(1)\n",
        ] {
            assert!(!interroge(non), "{non}");
        }
    }
}
