//! Analyse syntaxique par descente récursive : les instructions d'abord, puis
//! les expressions avec leurs niveaux de priorité. La grammaire est décrite
//! dans `docs/grammaire.ebnf`.

use crate::annotations::{facultative, Signature, Type};
use crate::ast::{
    nom_de_depart, nom_de_modification, Action, Argument, Arguments, Bloc, Choix, Cible, Contrat,
    Declaration, Definition, DefinitionClasse, Essai, Expression, Facon, Garantie, GenreMembre,
    Importation, Instruction, Morceau, NatureClasse, Noeud, OpBinaire, OpComparaison, OpUnaire,
    Parametre, Place, Sauf, Sorte, Variable, Visibilite,
};
use crate::enumerations;
use crate::erreurs::{Erreur, Etendue, Genre};
use crate::fiches;
use crate::internes::{equivalent, Methode};
use crate::lexer::{Fragment, Jeton, MotCle, TypeJeton};
use crate::portee::{ecrites, emprunteuse, verifier_empruntees};
use crate::vocabulaire::Adjectif;
use std::cell::RefCell;
use std::collections::HashSet;
use std::rc::Rc;

/// Imbrication maximale (parenthèses, `non`, signes, puissances).
pub const IMBRICATION_MAX: usize = 200;
/// Hauteur maximale de l'arbre, par exemple le nombre de `+` d'une somme.
pub const HAUTEUR_MAX: usize = 1000;
/// Nombre maximal de blocs les uns dans les autres.
pub const BLOCS_MAX: usize = 100;

// Priorités, de la plus faible à la plus forte.
const TOUT: u8 = 1;
const OU: u8 = 2;
const ET: u8 = 3;
const NON: u8 = 4;
const COMPARAISON: u8 = 5;
const DEFAUT: u8 = 6;
const OU_BINAIRE: u8 = 7;
const OU_EXCLUSIF: u8 = 8;
const ET_BINAIRE: u8 = 9;
const DECALAGE: u8 = 10;
const SOMME: u8 = 11;
const PRODUIT: u8 = 12;
const SIGNE: u8 = 13;
const PUISSANCE: u8 = 14;

/// Paramètre caché d'une compréhension : la collection qu'elle parcourt. Le
/// point médian empêche un programme d'utiliser ce nom.
const COLLECTION: &str = "·collection";

pub fn analyser(jetons: &[Jeton]) -> Result<Bloc, Erreur> {
    let mut parser = Parser {
        jetons,
        pos: 0,
        imbrication: 0,
        blocs: 0,
        boucles: 0,
        dans_fonction: false,
        classe: None,
        objet: None,
        directement_dans_classe: false,
        fonction: "".into(),
        directement_dans_fonction: false,
        nature: NatureClasse::Ordinaire,
        declarations: Vec::new(),
        constantes: Vec::new(),
        noms: Rc::default(),
    };
    let mut programme = Vec::new();
    while !matches!(parser.genre(), Some(TypeJeton::Fin) | None) {
        programme.push(parser.instruction()?);
    }
    verifier_constantes(&parser.constantes, &mut programme)?;
    Ok(programme)
}

struct Parser<'a> {
    jetons: &'a [Jeton],
    pos: usize,
    imbrication: usize,
    blocs: usize,
    /// Boucles ouvertes dans la fonction en cours.
    boucles: usize,
    dans_fonction: bool,
    /// Variable cachée de la classe en cours, et premier paramètre de la
    /// méthode en cours : `parent()` a besoin des deux.
    classe: Option<Rc<str>>,
    objet: Option<Rc<str>>,
    directement_dans_classe: bool,
    /// Fonction en cours, pour nommer ses contrats.
    fonction: Rc<str>,
    /// Vrai entre les instructions du corps d'une fonction, faux dans les
    /// blocs qu'il contient.
    directement_dans_fonction: bool,
    /// Classe en cours : ce qu'elle permet, et les membres qu'elle annonce.
    nature: NatureClasse,
    declarations: Vec<Declaration>,
    /// Constantes du programme ou de la fonction en cours.
    constantes: Vec<(Rc<str>, Etendue)>,
    /// Un nom écrit plusieurs fois n'est gardé qu'une fois : deux noms égaux se
    /// reconnaissent alors à leur adresse, sans lire leurs lettres.
    noms: Rc<RefCell<HashSet<Rc<str>>>>,
}

/// Une constante ne reçoit qu'une valeur dans la fonction qui la déclare.
fn verifier_constantes(constantes: &[(Rc<str>, Etendue)], corps: &mut Bloc) -> Result<(), Erreur> {
    if constantes.is_empty() {
        return Ok(());
    }
    let ecrites = ecrites(corps);
    for (nom, etendue) in constantes {
        if ecrites.iter().filter(|n| *n == nom).count() > 1 {
            return Err(Erreur::nouvelle(
                Genre::Syntaxe,
                format!("la constante « {nom} » reçoit plusieurs valeurs"),
                *etendue,
            )
            .avec_aide("retirez « constante », ou choisissez un autre nom pour l'autre valeur"));
        }
        if let Some(fonction) = emprunteuse(corps, nom) {
            return Err(Erreur::nouvelle(
                Genre::Syntaxe,
                format!("la constante « {nom} » est changée par la fonction « {fonction} »"),
                *etendue,
            )
            .avec_aide(format!(
                "retirez « constante », ou « modifie {nom} » dans cette fonction"
            )));
        }
    }
    Ok(())
}

/// Adjectifs écrits entre `fonction` ou `attribut` et le nom du membre.
#[derive(Default)]
struct Qualites {
    visibilite: Option<Visibilite>,
    constant: bool,
    partage: bool,
    statique: bool,
    abstrait: bool,
    finale: bool,
    modifiee: bool,
}

impl Qualites {
    fn aucune(&self) -> bool {
        self.visibilite.is_none()
            && !(self.constant
                || self.partage
                || self.statique
                || self.abstrait
                || self.finale
                || self.modifiee)
    }
}

/// Réunit les `garantit` d'un corps : ils se vérifient à chaque sortie de la
/// fonction, où qu'elle ait lieu.
fn avec_garanties(corps: Bloc) -> Bloc {
    let est_garantie = |i: &Instruction| matches!(&i.action, Action::Exiger(c) if c.garantie);
    let Some(etendue) = corps.iter().find(|i| est_garantie(i)).map(|i| i.etendue) else {
        return corps;
    };
    let mut contrats = Vec::new();
    let mut suite = Vec::new();
    for instruction in corps {
        match instruction.action {
            Action::Exiger(c) if c.garantie => contrats.push(c),
            action => suite.push(Instruction::nouvelle(action, instruction.etendue)),
        }
    }
    // Le texte qui documente la fonction reste sa première instruction.
    let documentee = matches!(
        suite.first(),
        Some(Instruction {
            action: Action::Expression(Expression {
                noeud: Noeud::Texte(_),
                ..
            }),
            ..
        })
    );
    let mut bloc: Bloc = suite.drain(..usize::from(documentee)).collect();
    let garantie = Garantie {
        corps: suite,
        resultat: Variable::nouvelle("résultat"),
        contrats,
    };
    let action = Action::Garantir(Box::new(garantie));
    bloc.push(Instruction::nouvelle(action, etendue));
    bloc
}

/// Nom à montrer dans un message : `__init__` s'écrit `__créer__` en Feron.
pub fn nom_affiche(nom: &str) -> &str {
    match nom {
        crate::ast::DEPART => "valeur de départ",
        "__init__" => "__créer__",
        "__str__" => "__texte__",
        "__repr__" => "__représentation__",
        "__len__" => "__longueur__",
        "__bool__" => "__booléen__",
        "__call__" => "__appeler__",
        "__iter__" => "__parcourir__",
        "__contains__" => "__contient__",
        "__getitem__" => "__élément__",
        "__setitem__" => "__changer_élément__",
        "__delitem__" => "__retirer_élément__",
        "__enter__" => "__entrer__",
        "__exit__" => "__sortir__",
        autre => autre,
    }
}

/// Nom Python d'une méthode spéciale écrite en français.
pub fn nom_special(nom: &str) -> &str {
    match nom {
        "__créer__" => "__init__",
        "__texte__" => "__str__",
        "__représentation__" => "__repr__",
        "__longueur__" => "__len__",
        "__booléen__" => "__bool__",
        "__appeler__" => "__call__",
        "__parcourir__" => "__iter__",
        "__contient__" => "__contains__",
        "__élément__" => "__getitem__",
        "__changer_élément__" => "__setitem__",
        "__retirer_élément__" => "__delitem__",
        "__entrer__" => "__enter__",
        "__sortir__" => "__exit__",
        "__égal__" => "__eq__",
        "__inférieur__" => "__lt__",
        "__inférieur_égal__" => "__le__",
        "__supérieur__" => "__gt__",
        "__supérieur_égal__" => "__ge__",
        "__plus__" => "__add__",
        "__moins__" => "__sub__",
        "__fois__" => "__mul__",
        "__divisé__" => "__truediv__",
        "__divisé_entier__" => "__floordiv__",
        "__reste__" => "__mod__",
        "__puissance__" => "__pow__",
        "__opposé__" => "__neg__",
        autre => autre,
    }
}

impl<'a> Parser<'a> {
    fn genre(&self) -> Option<&'a TypeJeton> {
        self.jetons.get(self.pos).map(|j| &j.genre)
    }

    fn etendue(&self) -> Etendue {
        self.jetons
            .get(self.pos)
            .or(self.jetons.last())
            .map_or(Etendue::nouvelle(1, 1, 1), |j| j.etendue)
    }

    fn est_symbole(&self, symbole: &str) -> bool {
        matches!(self.genre(), Some(TypeJeton::Symbole(s)) if *s == symbole)
    }

    fn est_mot(&self, mot: MotCle) -> bool {
        matches!(self.genre(), Some(TypeJeton::Mot(m)) if *m == mot)
    }

    /// Genre du jeton placé `n` rangs plus loin.
    fn plus_loin(&self, n: usize) -> Option<&'a TypeJeton> {
        self.jetons.get(self.pos + n).map(|j| &j.genre)
    }

    /// Vrai devant `mot` suivi d'un nom : ces mots ne sont réservés que dans
    /// cette position, et restent utilisables comme noms de variables.
    fn est_debut(&self, mot: &str) -> bool {
        matches!(self.genre(), Some(TypeJeton::Nom(n)) if n == mot)
            && matches!(self.plus_loin(1), Some(TypeJeton::Nom(_)))
    }

    /// Vrai devant un bloc `avec`. Après ce mot, une parenthèse, un crochet ou un texte
    /// n'ouvre un bloc que si la ligne contient `:` hors des parenthèses :
    /// `avec(x)` reste l'appel d'une fonction nommée « avec ».
    fn est_avec(&self) -> bool {
        if self.est_debut("avec") {
            return true;
        }
        let mot = matches!(self.genre(), Some(TypeJeton::Nom(n)) if n == "avec");
        if !mot
            || !matches!(
                self.plus_loin(1),
                Some(TypeJeton::Symbole("(" | "[") | TypeJeton::Texte(_) | TypeJeton::Format(_))
            )
        {
            return false;
        }
        let mut profondeur = 0;
        for jeton in &self.jetons[self.pos + 1..] {
            match &jeton.genre {
                TypeJeton::Symbole("(" | "[" | "{") => profondeur += 1,
                TypeJeton::Symbole(")" | "]" | "}") => profondeur -= 1,
                TypeJeton::Symbole(":") if profondeur == 0 => return true,
                TypeJeton::NouvelleLigne | TypeJeton::Fin => return false,
                _ => {}
            }
        }
        false
    }

    /// Vrai devant un bloc `selon`. La ligne finit par deux-points, ce qu'aucun
    /// appel d'une fonction nommée « selon » ne fait ; sans eux, deux noms à la
    /// suite ne peuvent être qu'un bloc mal terminé.
    fn est_selon(&self) -> bool {
        if !matches!(self.genre(), Some(TypeJeton::Nom(n)) if n == "selon") {
            return false;
        }
        match self.plus_loin(1) {
            Some(TypeJeton::Symbole(":" | "=" | ".")) => return false,
            Some(TypeJeton::Nom(n)) if !matches!(n.as_str(), "est" | "pas" | "à") => return true,
            _ => {}
        }
        let ligne = self.jetons[self.pos..].iter().map(|j| &j.genre);
        let dernier = ligne
            .take_while(|g| !matches!(g, TypeJeton::NouvelleLigne | TypeJeton::Fin))
            .last();
        matches!(dernier, Some(TypeJeton::Symbole(":")))
    }

    /// Passe le symbole s'il est là.
    fn passer(&mut self, symbole: &str) -> bool {
        let present = self.est_symbole(symbole);
        self.pos += usize::from(present);
        present
    }

    fn instruction(&mut self) -> Result<Instruction, Erreur> {
        let etendue = self.etendue();
        let action = match self.genre() {
            Some(TypeJeton::Mot(MotCle::Si)) => self.si()?,
            Some(TypeJeton::Mot(MotCle::TantQue)) => {
                self.pos += 1;
                let condition = self.condition()?;
                Action::TantQue(condition, self.boucle("tant que")?)
            }
            Some(TypeJeton::Mot(MotCle::Pour)) => self.pour()?,
            Some(TypeJeton::Mot(MotCle::Fonction)) => self.fonction(Vec::new())?,
            Some(TypeJeton::Mot(MotCle::Essayer)) => self.essayer()?,
            Some(TypeJeton::Symbole("@")) => self.decoree()?,
            Some(TypeJeton::Nom(_)) if self.est_asynchrone() => self.fonction(Vec::new())?,
            Some(TypeJeton::Nom(_)) if self.est_debut("classe") || self.est_debut("interface") => {
                self.classe(Vec::new())?
            }
            Some(TypeJeton::Nom(_)) if fiches::commence(&self.jetons[self.pos..]) => {
                self.fiche()?
            }
            Some(TypeJeton::Nom(_)) if enumerations::commence(&self.jetons[self.pos..]) => {
                self.enumeration()?
            }
            Some(TypeJeton::Nom(_)) if self.est_selon() => self.selon()?,
            Some(TypeJeton::Nom(_)) if self.est_constructeur() => self.constructeur()?,
            Some(TypeJeton::Nom(_))
                if self.directement_dans_classe && self.est_debut("propriété") =>
            {
                self.fonction(Vec::new())?
            }
            Some(TypeJeton::Nom(_)) if self.est_avec() => self.avec()?,
            Some(TypeJeton::Nom(_)) if self.est_tout_ou_rien() => self.tout_ou_rien()?,
            _ => {
                let action = self.simple()?;
                match self.genre() {
                    Some(TypeJeton::NouvelleLigne) => self.pos += 1,
                    Some(TypeJeton::Fin) | None => {}
                    Some(_) => return Err(self.suite_inattendue()),
                }
                action
            }
        };
        Ok(Instruction::nouvelle(action, etendue))
    }

    /// Instruction qui tient sur une ligne.
    fn simple(&mut self) -> Result<Action, Erreur> {
        match self.genre() {
            Some(TypeJeton::Mot(mot @ (MotCle::Arreter | MotCle::Continuer))) => {
                if self.boucles == 0 {
                    return Err(self
                        .erreur(format!("« {} » hors d'une boucle", mot.texte()))
                        .avec_aide("ce mot-clé s'emploie dans un bloc pour ou tant que"));
                }
                self.pos += 1;
                Ok(if *mot == MotCle::Arreter {
                    Action::Arreter
                } else {
                    Action::Continuer
                })
            }
            Some(TypeJeton::Mot(MotCle::Retourner)) => {
                if !self.dans_fonction {
                    return Err(self
                        .erreur("« retourner » hors d'une fonction")
                        .avec_aide("pour montrer une valeur, écrivez afficher(...)"));
                }
                self.pos += 1;
                Ok(Action::Retourner(match self.genre() {
                    Some(TypeJeton::NouvelleLigne | TypeJeton::Fin) | None => None,
                    _ => Some(self.valeurs()?),
                }))
            }
            Some(TypeJeton::Mot(MotCle::Importer)) => self.importer(),
            Some(TypeJeton::Mot(MotCle::Depuis)) => self.depuis(),
            Some(TypeJeton::Nom(_)) if self.est_debut("toujours") => self.toujours(),
            Some(TypeJeton::Nom(_)) if self.est_debut("attribut") => self.attribut(),
            Some(TypeJeton::Nom(_)) if self.est_debut("constante") => self.constante(),
            Some(TypeJeton::Nom(_)) if self.est_debut("modifie") => self.modifie(),
            Some(TypeJeton::Nom(_)) if self.est_debut("pourquoi") => {
                self.pos += 1;
                let question = self.expression(TOUT)?;
                let facon = self.facon()?;
                if !self.est_mot(MotCle::Comme) {
                    return Ok(Action::Pourquoi(question, facon, None));
                }
                self.pos += 1;
                let nom = self.nom(
                    "nom attendu après « comme »",
                    "écrivez : pourquoi total comme raison",
                )?;
                let nom = Variable::nouvelle(&nom);
                Ok(Action::Pourquoi(question, facon, Some(nom)))
            }
            Some(TypeJeton::Nom(_)) if self.est_contrat() => self.contrat(),
            Some(TypeJeton::Nom(_)) if self.est_debut("supprimer") => {
                self.pos += 1;
                let mut cibles = Vec::new();
                loop {
                    cibles.push(cible(self.expression(SIGNE)?)?);
                    if !self.passer(",") {
                        return Ok(Action::Supprimer(cibles));
                    }
                }
            }
            _ => {
                let ici = self.etendue();
                let action = self.affectation()?;
                self.justifier(action, ici)
            }
        }
    }

    /// `en clair` ou `en données`, après la question de `pourquoi`.
    fn facon(&mut self) -> Result<Facon, Erreur> {
        if !matches!(self.genre(), Some(TypeJeton::Nom(n)) if n == "en") {
            return Ok(Facon::Technique);
        }
        let facon = match self.plus_loin(1) {
            Some(TypeJeton::Nom(n)) if n == "clair" => Facon::Claire,
            Some(TypeJeton::Nom(n)) if n == "données" => Facon::Donnees,
            _ => {
                return Err(self
                    .erreur("« clair » ou « données » attendu après « en »")
                    .avec_aide("écrivez : pourquoi total en clair"))
            }
        };
        self.pos += 2;
        Ok(facon)
    }

    /// La valeur qui suit `parce que`, si ces deux mots sont là.
    fn justification(&mut self) -> Result<Option<Expression>, Erreur> {
        let mot = |rang: usize, attendu: &str| matches!(self.plus_loin(rang), Some(TypeJeton::Nom(n)) if n == attendu);
        if !(mot(0, "parce") && mot(1, "que")) {
            return Ok(None);
        }
        self.pos += 2;
        self.expression(TOUT).map(Some)
    }

    /// Une affectation, avec sa justification si elle en a une.
    fn justifier(&mut self, action: Action, ici: Etendue) -> Result<Action, Erreur> {
        let mot = self.etendue();
        let Some(justification) = self.justification()? else {
            return Ok(action);
        };
        match action {
            Action::Affectation(..) | Action::Modifier(..) | Action::Annotation(_, _, Some(_)) => {
                let corps = vec![Instruction::nouvelle(action, ici)];
                Ok(Action::Justifier(corps, justification))
            }
            _ => Err(Erreur::nouvelle(
                Genre::Syntaxe,
                "« parce que » justifie une valeur que l'on range",
                mot,
            )
            .avec_aide("écrivez : prime = 50000 parce que \"prime de rendement\"")),
        }
    }

    /// Vrai devant `exige` ou `garantit` suivi d'une condition. Devant une
    /// parenthèse, ces mots restent des noms de fonctions.
    fn est_contrat(&self) -> bool {
        matches!(self.genre(), Some(TypeJeton::Nom(n)) if n == "exige" || n == "garantit")
            && matches!(
                self.plus_loin(1),
                Some(
                    TypeJeton::Nom(_)
                        | TypeJeton::Entier(_)
                        | TypeJeton::Grand(_)
                        | TypeJeton::Decimal(_)
                        | TypeJeton::Texte(_)
                        | TypeJeton::Format(_)
                        | TypeJeton::Symbole("-" | "~" | "{")
                        | TypeJeton::Mot(MotCle::Non | MotCle::Vrai | MotCle::Faux | MotCle::Rien)
                )
            )
    }

    /// `exige condition` ou `garantit condition, "message"`
    fn contrat(&mut self) -> Result<Action, Erreur> {
        let garantie = matches!(self.genre(), Some(TypeJeton::Nom(n)) if n == "garantit");
        if garantie && !self.directement_dans_fonction {
            return Err(self
                .erreur("« garantit » s'écrit directement dans le corps d'une fonction")
                .avec_aide(
                    "placez-le au début de la fonction ; « résultat » y désigne la valeur renvoyée",
                ));
        }
        self.pos += 1;
        let condition = self.condition()?;
        let message = match self.passer(",") {
            true => Some(self.expression(TOUT)?),
            false => None,
        };
        Ok(Action::Exiger(Contrat {
            condition,
            message,
            garantie,
            fonction: self.fonction.clone(),
        }))
    }

    fn est_tout_ou_rien(&self) -> bool {
        matches!(self.genre(), Some(TypeJeton::Nom(n)) if n == "tout")
            && matches!(self.plus_loin(1), Some(TypeJeton::Mot(MotCle::Ou)))
            && matches!(self.plus_loin(2), Some(TypeJeton::Mot(MotCle::Rien)))
            && matches!(self.plus_loin(3), Some(TypeJeton::Symbole(":")))
    }

    /// `toujours x = formule`. Dans une classe, la formule devient une
    /// propriété de chaque objet, qu'elle désigne par « soi ».
    fn toujours(&mut self) -> Result<Action, Erreur> {
        self.pos += 1;
        let nom = self.nom(
            "nom attendu après « toujours »",
            "écrivez : toujours x = ...",
        )?;
        if !self.passer("=") {
            return Err(self
                .erreur("« = » attendu après le nom")
                .avec_aide(format!("écrivez : toujours {nom} = une formule")));
        }
        let ici = self.etendue();
        let membre = self.directement_dans_classe;
        let objet = self.objet.clone();
        if membre {
            self.objet = Some("soi".into());
        }
        let formule = self.valeurs();
        self.objet = objet;
        let formule = formule?;
        let mut definition = Definition {
            nom: nom.clone(),
            justification: self.justification()?,
            sorte: Sorte::Formule,
            simple: true,
            corps: vec![Instruction::nouvelle(Action::Retourner(Some(formule)), ici)],
            ..Definition::default()
        };
        if !membre {
            return Ok(Action::Toujours(
                Variable::nouvelle(&nom),
                Rc::new(definition),
            ));
        }
        definition.sorte = Sorte::Fonction;
        definition.parametres.push(Parametre {
            nom: "soi".into(),
            place: Place::Normale,
            defaut: None,
            annotation: None,
        });
        let propriete = noeud(Noeud::Nom(Variable::nouvelle("propriété")), ici)?;
        definition.decorateurs.push(propriete);
        Ok(Action::Fonction(
            Variable::nouvelle(&nom),
            Rc::new(definition),
        ))
    }

    fn est_asynchrone(&self) -> bool {
        matches!(self.genre(), Some(TypeJeton::Nom(n)) if n == "asynchrone")
            && matches!(self.plus_loin(1), Some(TypeJeton::Mot(MotCle::Fonction)))
    }

    /// `@decorateur` sur les lignes qui précèdent une fonction ou une classe.
    fn decoree(&mut self) -> Result<Action, Erreur> {
        let mut decorateurs = Vec::new();
        while self.passer("@") {
            decorateurs.push(self.expression(TOUT)?);
            if !matches!(self.genre(), Some(TypeJeton::NouvelleLigne)) {
                return Err(self.suite_inattendue());
            }
            self.pos += 1;
        }
        if self.est_mot(MotCle::Fonction) || self.est_asynchrone() {
            self.fonction(decorateurs)
        } else if self.est_debut("classe") || self.est_debut("interface") {
            self.classe(decorateurs)
        } else {
            let erreur = self
                .erreur("fonction ou classe attendue après « @ »")
                .avec_aide("un décorateur se place juste au-dessus de ce qu'il décore");
            Err(self.incomplete_a_la_fin(erreur))
        }
    }

    /// `a.b.c`, avec des points au début pour un module voisin.
    fn module(&mut self) -> Result<Rc<str>, Erreur> {
        let mut chemin = String::new();
        if self.est_symbole(".") || self.est_symbole("...") {
            return Err(self
                .erreur("le nom du module manque avant le point")
                .avec_aide("écrivez le chemin depuis le dossier du programme : outils.texte"));
        }
        loop {
            chemin.push_str(&self.membre("nom de module attendu")?);
            if !self.passer(".") {
                return Ok(chemin.into());
            }
            chemin.push('.');
        }
    }

    /// Un nom placé après un point : les mots-clés y sont permis.
    fn membre(&mut self, message: &str) -> Result<Rc<str>, Erreur> {
        let nom: Rc<str> = match self.genre() {
            Some(TypeJeton::Nom(nom)) => nom_special(nom).into(),
            Some(TypeJeton::Mot(m)) if !m.texte().contains(' ') => m.texte().into(),
            _ => {
                return Err(self
                    .erreur(message)
                    .avec_aide("par exemple : liste.ajouter(3)"))
            }
        };
        self.pos += 1;
        Ok(nom)
    }

    fn importer(&mut self) -> Result<Action, Erreur> {
        self.pos += 1;
        let mut modules = Vec::new();
        loop {
            let etendue = self.etendue();
            let module = self.module()?;
            let renomme = self.est_mot(MotCle::Comme);
            let nom = if renomme {
                self.pos += 1;
                self.nom(
                    "nom attendu après « comme »",
                    "écrivez : importer numpy comme np",
                )?
            } else {
                module.split('.').next().unwrap_or_default().into()
            };
            modules.push(Importation {
                module,
                variable: Variable::nouvelle(&nom),
                renomme,
                etendue,
            });
            if self.est_mot(MotCle::Depuis) {
                return self.importer_depuis(modules);
            }
            if !self.passer(",") {
                return Ok(Action::Importer(modules));
            }
        }
    }

    /// `importer racine, pi depuis maths` : la même instruction, dans l'ordre
    /// de la phrase.
    fn importer_depuis(&mut self, noms: Vec<Importation>) -> Result<Action, Erreur> {
        if let Some(chemin) = noms.iter().find(|m| m.module.contains('.')) {
            return Err(Erreur::nouvelle(
                Genre::Syntaxe,
                format!("« {} » n'est pas un nom simple", chemin.module),
                chemin.etendue,
            )
            .avec_aide("écrivez : importer nom depuis dossier.module"));
        }
        self.pos += 1;
        let module = self.module()?;
        let noms = noms.into_iter().map(|m| (m.module, m.variable)).collect();
        Ok(Action::Depuis(module, noms))
    }

    fn depuis(&mut self) -> Result<Action, Erreur> {
        self.pos += 1;
        let module = self.module()?;
        if !self.est_mot(MotCle::Importer) {
            return Err(self
                .erreur("« importer » attendu")
                .avec_aide(format!("écrivez : depuis {module} importer nom")));
        }
        self.pos += 1;
        if self.est_symbole("*") {
            return Err(self
                .erreur("nommez ce que vous importez")
                .avec_aide(format!("ou écrivez : importer {module}")));
        }
        let parenthese = self.passer("(");
        let mut noms = Vec::new();
        loop {
            let nom = self.membre("nom à importer attendu")?;
            let variable = if self.est_mot(MotCle::Comme) {
                self.pos += 1;
                self.nom("nom attendu après « comme »", "choisissez un autre nom")?
            } else {
                nom.clone()
            };
            noms.push((nom, Variable::nouvelle(&variable)));
            if !self.passer(",") || parenthese && self.est_symbole(")") {
                break;
            }
        }
        if parenthese {
            self.fermer(")")?;
        }
        Ok(Action::Depuis(module, noms))
    }

    fn avec(&mut self) -> Result<Action, Erreur> {
        self.pos += 1;
        let mut ressources = Vec::new();
        loop {
            let ressource = self.expression(TOUT)?;
            let variable = if self.est_mot(MotCle::Comme) {
                self.pos += 1;
                Some(cible(self.expression(SIGNE)?)?)
            } else {
                None
            };
            ressources.push((ressource, variable));
            if !self.passer(",") {
                break;
            }
        }
        Ok(Action::Avec(ressources, self.bloc("avec")?))
    }

    fn classe(&mut self, decorateurs: Vec<Expression>) -> Result<Action, Erreur> {
        let ici = self.etendue();
        self.pos += 1;
        let interface =
            matches!(&self.jetons[self.pos - 1].genre, TypeJeton::Nom(n) if n == "interface");
        let mut nature = match interface {
            true => NatureClasse::Interface,
            false => NatureClasse::Ordinaire,
        };
        while let Some((adjectif, mot, place)) = self.adjectif(true)? {
            nature = match adjectif {
                Adjectif::Abstrait if nature == NatureClasse::Ordinaire => NatureClasse::Abstraite,
                Adjectif::Final if nature == NatureClasse::Ordinaire => NatureClasse::Finale,
                _ => {
                    return Err(Erreur::nouvelle(
                        Genre::Syntaxe,
                        format!("« {mot} » ne convient pas ici"),
                        place,
                    )
                    .avec_aide(
                        "une classe peut être abstraite ou finale, mais pas les deux ; une interface n'est ni l'une ni l'autre",
                    ))
                }
            };
        }
        let place = self.etendue();
        let nom = self.nom("nom de la classe attendu", "écrivez : classe Compte:")?;
        let mut bases = if self.passer("(") {
            self.arguments()?
        } else {
            Arguments::default()
        };
        let mut interfaces = 0;
        self.heritage(&nom, &mut bases, &mut interfaces)?;
        let nature_autour = std::mem::replace(&mut self.nature, nature);
        let declarations = std::mem::take(&mut self.declarations);
        let constantes = std::mem::take(&mut self.constantes);
        // Deux classes du même nom ne doivent pas se confondre.
        let secrete: Rc<str> = format!("·{nom}·{}·{}", ici.ligne, ici.colonne).into();
        let boucles = std::mem::take(&mut self.boucles);
        let dans_fonction = std::mem::take(&mut self.dans_fonction);
        let classe = self.classe.replace(secrete.clone());
        let objet = self.objet.take();
        let directement = std::mem::replace(&mut self.directement_dans_classe, true);
        let corps = self.bloc("classe");
        self.nature = nature_autour;
        let declarations = std::mem::replace(&mut self.declarations, declarations);
        self.constantes = constantes;
        self.boucles = boucles;
        self.dans_fonction = dans_fonction;
        self.classe = classe;
        self.objet = objet;
        self.directement_dans_classe = directement;
        let corps = corps?;
        let mut constructeurs = corps
            .iter()
            .filter(|i| matches!(&i.action, Action::Fonction(v, _) if &*v.nom == "__init__"));
        if let Some(second) = constructeurs.nth(1) {
            let message = format!("la classe « {nom} » a deux constructeurs");
            return Err(Erreur::nouvelle(Genre::Syntaxe, message, second.etendue)
                .avec_aide("gardez-en un, avec des valeurs par défaut : constructeur(soi, x=0):"));
        }
        let definition = Definition {
            nom: nom.clone(),
            sorte: Sorte::Classe,
            simple: true,
            decorateurs,
            corps,
            ..Definition::default()
        };
        Ok(Action::Classe(
            Variable::nouvelle(&nom),
            Rc::new(DefinitionClasse {
                definition: Rc::new(definition),
                nature,
                place,
                interfaces,
                declarations,
                bases,
                secrete: Variable::nouvelle(&secrete),
            }),
        ))
    }

    /// `hérite de Animal et respecte Affichable, Empruntable`
    fn heritage(
        &mut self,
        nom: &str,
        bases: &mut Arguments,
        interfaces: &mut usize,
    ) -> Result<(), Erreur> {
        let mot = |p: &Self, n: usize, mot: &str| matches!(p.plus_loin(n), Some(TypeJeton::Nom(m)) if m == mot);
        if mot(self, 0, "hérite") {
            if !bases.valeurs.is_empty() {
                return Err(self
                    .erreur("cette classe a déjà ses bases entre parenthèses")
                    .avec_aide(format!("écrivez : classe {nom} hérite de Base:")));
            }
            self.pos += 1;
            if !mot(self, 0, "de") {
                return Err(self
                    .erreur("« de » attendu après « hérite »")
                    .avec_aide(format!("écrivez : classe {nom} hérite de Base:")));
            }
            self.pos += 1;
            bases.valeurs.push(Argument::Simple(self.postfixe()?));
            if self.est_symbole(",") {
                return Err(self
                    .erreur("une classe hérite d'une seule autre")
                    .avec_aide("pour promettre d'autres méthodes, écrivez : hérite de Base et respecte Interface"));
            }
        }
        let respecte = usize::from(self.est_mot(MotCle::Et) || self.est_symbole(","));
        if mot(self, respecte, "respecte") {
            self.pos += respecte + 1;
            loop {
                bases.valeurs.push(Argument::Simple(self.postfixe()?));
                *interfaces += 1;
                if !self.passer(",") {
                    break;
                }
            }
        }
        Ok(())
    }

    /// Adjectif placé avant le nom d'un membre ou d'une classe. Devant autre
    /// chose qu'un nom, le mot est lui-même le nom.
    fn adjectif(&mut self, feminin: bool) -> Result<Option<(Adjectif, &'a str, Etendue)>, Erreur> {
        let (Some(TypeJeton::Nom(mot)), Some(TypeJeton::Nom(_))) =
            (self.genre(), self.plus_loin(1))
        else {
            return Ok(None);
        };
        let Some((adjectif, attendu)) = Adjectif::lire(mot, feminin) else {
            return Ok(None);
        };
        // `classe Interne hérite de` : le premier mot est le nom.
        if matches!(self.plus_loin(1), Some(TypeJeton::Nom(n)) if n == "hérite" || n == "respecte")
            && matches!(self.plus_loin(2), Some(TypeJeton::Nom(_)))
        {
            return Ok(None);
        }
        let place = self.etendue();
        if let Some(attendu) = attendu {
            return Err(self
                .erreur(format!(
                    "« {mot} » ne s'accorde pas avec le mot qui précède"
                ))
                .avec_aide(format!("écrivez « {attendu} »")));
        }
        self.pos += 1;
        Ok(Some((adjectif, mot, place)))
    }

    fn qualites(&mut self, feminin: bool, permis: &[Adjectif]) -> Result<Qualites, Erreur> {
        let mut q = Qualites::default();
        while let Some((adjectif, mot, place)) = self.adjectif(feminin)? {
            let mauvais = |message: String, aide: &str| {
                Err(Erreur::nouvelle(Genre::Syntaxe, message, place).avec_aide(aide))
            };
            if !self.directement_dans_classe {
                return mauvais(
                    format!("« {mot} » s'emploie dans une classe"),
                    "ailleurs, une fonction n'a pas de qualificatif",
                );
            }
            let visibilite = match adjectif {
                Adjectif::Public => Some(Visibilite::Publique),
                Adjectif::Prive => Some(Visibilite::Privee),
                Adjectif::Protege => Some(Visibilite::Protegee),
                Adjectif::Interne => Some(Visibilite::Interne),
                _ => None,
            };
            let deja = match adjectif {
                _ if visibilite.is_some() => q.visibilite.replace(visibilite.unwrap_or_default()).is_some(),
                _ if !permis.contains(&adjectif) => {
                    return mauvais(
                        format!("« {mot} » ne convient pas ici"),
                        match feminin {
                            true => "une fonction peut être privée, protégée, interne, publique, statique, abstraite ou finale",
                            false => "un attribut peut être privé, protégé, interne, public, constant ou partagé",
                        },
                    )
                }
                Adjectif::Constant => std::mem::replace(&mut q.constant, true),
                Adjectif::Partage => std::mem::replace(&mut q.partage, true),
                Adjectif::Statique => std::mem::replace(&mut q.statique, true),
                Adjectif::Abstrait => std::mem::replace(&mut q.abstrait, true),
                Adjectif::Final => std::mem::replace(&mut q.finale, true),
                _ => std::mem::replace(&mut q.modifiee, true),
            };
            if deja {
                return mauvais(
                    format!("« {mot} » est de trop"),
                    "un membre a une seule visibilité, et chaque mot ne s'écrit qu'une fois",
                );
            }
        }
        Ok(q)
    }

    fn declarer(&mut self, declaration: Declaration) -> Result<(), Erreur> {
        let double = self.declarations.iter().any(|d| {
            d.nom == declaration.nom
                && !(d.genre == GenreMembre::Propriete && declaration.genre == d.genre)
        });
        if double {
            return Err(Erreur::nouvelle(
                Genre::Syntaxe,
                format!(
                    "« {} » est déclaré deux fois dans cette classe",
                    declaration.nom
                ),
                declaration.etendue,
            ));
        }
        self.declarations.push(declaration);
        Ok(())
    }

    /// `attribut privé solde: décimal = 0`
    fn attribut(&mut self) -> Result<Action, Erreur> {
        if !self.directement_dans_classe {
            return Err(self
                .erreur("« attribut » s'écrit dans le corps d'une classe")
                .avec_aide("ailleurs, une variable se crée en lui donnant une valeur"));
        }
        if self.nature == NatureClasse::Interface {
            return Err(self
                .erreur("une interface n'a pas d'attribut")
                .avec_aide("écrivez : propriété nom(soi)"));
        }
        self.pos += 1;
        let q = self.qualites(false, &[Adjectif::Constant, Adjectif::Partage])?;
        let ici = self.etendue();
        let nom = self.nom("nom de l'attribut attendu", "écrivez : attribut solde = 0")?;
        let annotation = match self.passer(":") {
            true => Some(self.expression(TOUT)?),
            false => None,
        };
        let valeur = match self.passer("=") {
            true => {
                // La valeur de départ peut lire les attributs déjà donnés.
                let objet = self.objet.clone();
                if !q.partage {
                    self.objet = Some("soi".into());
                }
                let place = self.etendue();
                let valeur = self.valeurs();
                self.objet = objet;
                Some((valeur?, place))
            }
            false => None,
        };
        if q.partage && valeur.is_none() {
            return Err(self
                .erreur("un attribut partagé a besoin d'une valeur")
                .avec_aide(format!("écrivez : attribut partagé {nom} = ...")));
        }
        let facultatif = valeur.as_ref();
        let facultatif = facultatif.is_some_and(|(v, _)| matches!(v.noeud, Noeud::Rien));
        let type_ = annotation.as_ref().map(Type::lire);
        self.declarer(Declaration {
            nom: nom.clone(),
            genre: GenreMembre::Attribut,
            visibilite: q.visibilite,
            constant: q.constant,
            partage: q.partage,
            abstrait: false,
            finale: false,
            defaut: valeur.is_some(),
            parametres: 0,
            annotation,
            type_: type_.map(|t| facultative(t, facultatif)),
            etendue: ici,
        })?;
        let Some((valeur, place)) = valeur else {
            return Ok(Action::Expression(noeud(Noeud::Rien, ici)?));
        };
        if q.partage {
            return Ok(Action::Affectation(
                Cible::Nom(Variable::nouvelle(&nom)),
                valeur,
            ));
        }
        let depart = Variable::nouvelle(&nom_de_depart(&nom));
        if matches!(
            valeur.noeud,
            Noeud::Entier(_)
                | Noeud::Grand(_)
                | Noeud::Decimal(_)
                | Noeud::Texte(_)
                | Noeud::Booleen(_)
                | Noeud::Rien
        ) {
            return Ok(Action::Affectation(Cible::Nom(depart), valeur));
        }
        // Chaque objet a sa propre liste : la valeur est calculée pour lui.
        let definition = Definition {
            nom,
            simple: true,
            parametres: vec![Parametre {
                nom: "soi".into(),
                place: Place::Normale,
                defaut: None,
                annotation: None,
            }],
            corps: vec![Instruction::nouvelle(
                Action::Retourner(Some(valeur)),
                place,
            )],
            ..Definition::default()
        };
        Ok(Action::Fonction(depart, Rc::new(definition)))
    }

    /// `modifie compteur, total`
    fn modifie(&mut self) -> Result<Action, Erreur> {
        if !self.directement_dans_fonction {
            return Err(self
                .erreur("« modifie » s'écrit directement dans le corps d'une fonction")
                .avec_aide("placez-le au début de la fonction ; hors d'une fonction, une variable se change sans ce mot"));
        }
        self.pos += 1;
        let mut variables = Vec::new();
        loop {
            let nom = self.nom(
                "nom de la variable à modifier attendu",
                "écrivez : modifie compteur",
            )?;
            if self.est_symbole("=") {
                return Err(self
                    .erreur("« modifie » ne donne pas de valeur")
                    .avec_aide(format!(
                        "écrivez « modifie {nom} », puis « {nom} = ... » à la ligne suivante"
                    )));
            }
            variables.push(Variable::nouvelle(&nom));
            if !self.passer(",") {
                return Ok(Action::Emprunter(variables));
            }
        }
    }

    /// `constante TVA = 0.2`
    fn constante(&mut self) -> Result<Action, Erreur> {
        if self.boucles > 0 {
            return Err(self
                .erreur("une constante ne se déclare pas dans une boucle")
                .avec_aide("elle y recevrait une valeur à chaque tour : déclarez-la avant"));
        }
        self.pos += 1;
        let ici = self.etendue();
        let nom = self.nom(
            "nom de la constante attendu",
            "écrivez : constante TVA = 0.2",
        )?;
        let annotation = match self.passer(":") {
            true => Some(self.expression(TOUT)?),
            false => None,
        };
        if !self.passer("=") {
            return Err(self
                .erreur("une constante reçoit sa valeur en naissant")
                .avec_aide(format!("écrivez : constante {nom} = ...")));
        }
        let valeur = self.valeurs()?;
        if self.directement_dans_classe {
            self.declarer(Declaration {
                nom: nom.clone(),
                genre: GenreMembre::Attribut,
                visibilite: None,
                constant: true,
                partage: true,
                abstrait: false,
                finale: false,
                defaut: true,
                parametres: 0,
                type_: annotation.as_ref().map(Type::lire),
                annotation: None,
                etendue: ici,
            })?;
        }
        self.constantes.push((nom.clone(), ici));
        let mut variable = Variable::nouvelle(&nom);
        variable.constante = true;
        Ok(match annotation {
            Some(annotation) => Action::Annotation(variable, annotation, Some(valeur)),
            None => Action::Affectation(Cible::Nom(variable), valeur),
        })
    }

    /// Vrai devant `constructeur(soi, ...):`, et non devant l'appel d'une
    /// fonction qui porterait ce nom.
    fn est_constructeur(&self) -> bool {
        if !self.directement_dans_classe
            || !matches!(self.genre(), Some(TypeJeton::Nom(n)) if n == "constructeur")
            || !matches!(self.plus_loin(1), Some(TypeJeton::Symbole("(")))
        {
            return false;
        }
        let ligne = self.jetons[self.pos..]
            .iter()
            .take_while(|j| !matches!(j.genre, TypeJeton::NouvelleLigne | TypeJeton::Fin));
        matches!(
            ligne.last().map(|j| &j.genre),
            Some(TypeJeton::Symbole(":"))
        )
    }

    fn constructeur(&mut self) -> Result<Action, Erreur> {
        if self.nature == NatureClasse::Interface {
            return Err(self
                .erreur("une interface n'a pas de constructeur")
                .avec_aide("elle énumère des méthodes ; le constructeur appartient aux classes"));
        }
        // `fonction` attend un nom après son mot : la place est la même.
        self.corps_de_fonction("__init__".into(), Sorte::Fonction, Vec::new(), None, 1)
    }

    /// Une affectation, ou une simple expression s'il n'y a pas de « = ».
    fn affectation(&mut self) -> Result<Action, Erreur> {
        let debut = self.etendue();
        let premiere = self.valeur_ou_etalee(TOUT)?;
        if let Some(TypeJeton::Symbole(symbole)) = self.genre() {
            if let Some(op) = operation_affectee(symbole) {
                self.pos += 1;
                let cible = cible(premiere)?;
                return Ok(Action::Modifier(cible, op, self.valeurs()?));
            }
        }
        if let (true, Noeud::Nom(v)) = (self.est_symbole(":"), &premiere.noeud) {
            let suite = self.plus_loin(1);
            // `list: liste = []` déclare un nom ; `else: x = 1` est un mot de Python.
            if equivalent(&v.nom).is_none_or(|feron| feron.ends_with("(...)"))
                && !matches!(
                    suite,
                    Some(TypeJeton::NouvelleLigne | TypeJeton::Fin) | None
                )
            {
                self.pos += 1;
                let variable = Variable::nouvelle(&v.nom);
                let annotation = self.expression(TOUT)?;
                let valeur = match self.passer("=") {
                    true => Some(self.valeurs()?),
                    false => None,
                };
                return Ok(Action::Annotation(variable, annotation, valeur));
            }
        }
        let virgule = self.pos;
        let mut gauche = vec![premiere];
        while self.passer(",") && !self.est_symbole("=") {
            gauche.push(self.valeur_ou_etalee(TOUT)?);
        }
        if !self.est_symbole("=") {
            if self.pos > virgule {
                self.pos = virgule;
                return Err(self.suite_inattendue());
            }
            let seule = gauche.swap_remove(0);
            pas_etalee(&seule)?;
            return Ok(Action::Expression(seule));
        }
        let plusieurs = self.pos > virgule;
        self.pos += 1;
        let cible = cible_ou_plusieurs(gauche, plusieurs, debut)?;
        let valeur = self.valeurs()?;
        if self.est_symbole("=") {
            return Err(self
                .erreur("une seule affectation par ligne")
                .avec_aide("écrivez chaque affectation sur sa ligne ; pour comparer, écrivez =="));
        }
        Ok(Action::Affectation(cible, valeur))
    }

    /// `a` ou `a, b`, qui forme alors un tuple.
    fn valeurs(&mut self) -> Result<Expression, Erreur> {
        let etendue = self.etendue();
        let premiere = self.valeur_ou_etalee(TOUT)?;
        if !self.est_symbole(",") {
            pas_etalee(&premiere)?;
            return Ok(premiere);
        }
        let mut elements = vec![premiere];
        while self.passer(",") {
            if matches!(
                self.genre(),
                Some(TypeJeton::NouvelleLigne | TypeJeton::Fin)
            ) {
                break;
            }
            elements.push(self.valeur_ou_etalee(TOUT)?);
        }
        noeud(Noeud::Tuple(elements), etendue)
    }

    fn si(&mut self) -> Result<Action, Erreur> {
        let mut branches = Vec::new();
        let mut mot = "si";
        loop {
            self.pos += 1;
            let condition = self.condition()?;
            branches.push((condition, self.bloc(mot)?));
            if !self.est_mot(MotCle::SinonSi) {
                break;
            }
            mot = "sinon si";
        }
        let sinon = if self.est_mot(MotCle::Sinon) {
            self.pos += 1;
            Some(self.bloc("sinon")?)
        } else {
            None
        };
        Ok(Action::Si(branches, sinon))
    }

    /// `selon statut:`, réécrit avec un `si`. La valeur est lue une seule fois ;
    /// un nom reste tel quel, pour que `pourquoi` puisse le montrer.
    fn selon(&mut self) -> Result<Action, Erreur> {
        let ici = self.etendue();
        self.pos += 1;
        let valeur = self.condition()?;
        let place = valeur.etendue;
        let mut corps = Vec::new();
        let sujet = if matches!(valeur.noeud, Noeud::Nom(_)) {
            valeur
        } else {
            let nom = Variable::nouvelle(&format!("·selon·{}·{}", ici.ligne, ici.colonne));
            let sujet = noeud(Noeud::Nom(nom.clone()), place)?;
            let garder = Action::Affectation(Cible::Nom(nom), valeur);
            corps.push(Instruction::nouvelle(garder, place));
            sujet
        };
        self.entete_de_bloc("selon")?;
        self.blocs += 1;
        let directement = std::mem::replace(&mut self.directement_dans_fonction, false);
        let mut branches = Vec::new();
        let mut sinon = None;
        while !matches!(
            self.genre(),
            Some(TypeJeton::Desindentation | TypeJeton::Fin) | None
        ) {
            if sinon.is_some() {
                return Err(self
                    .erreur("rien ne suit « sinon » dans un bloc « selon »")
                    .avec_aide("placez « sinon: » en dernier"));
            }
            if self.est_mot(MotCle::Sinon) {
                self.pos += 1;
                sinon = Some(self.bloc("sinon")?);
                continue;
            }
            if !matches!(self.genre(), Some(TypeJeton::Nom(n)) if n == "cas") {
                return Err(self
                    .erreur("« cas » attendu")
                    .avec_aide("dans un bloc « selon », chaque choix s'écrit : cas valeur:"));
            }
            let condition = self.cas(&sujet)?;
            branches.push((condition, self.bloc("cas")?));
        }
        if branches.is_empty() {
            return Err(Erreur::nouvelle(
                Genre::Syntaxe,
                "« selon » contient au moins un cas",
                ici,
            )
            .avec_aide("écrivez dessous, avec un décalage : cas valeur:"));
        }
        self.pos += 1;
        self.blocs -= 1;
        self.directement_dans_fonction = directement;
        let complet = sinon.is_some();
        let sinon =
            sinon.unwrap_or_else(|| vec![Instruction::nouvelle(Action::SansCas(sujet), place)]);
        corps.push(Instruction::nouvelle(
            Action::Si(branches, Some(sinon)),
            place,
        ));
        Ok(Action::Choix(Box::new(Choix { corps, complet })))
    }

    /// `cas "a", "b"` ou `cas un Cercle`, comme condition sur la valeur.
    fn cas(&mut self, sujet: &Expression) -> Result<Expression, Erreur> {
        self.pos += 1;
        let mut condition: Option<Expression> = None;
        loop {
            let ici = self.etendue();
            let article = matches!(self.genre(), Some(TypeJeton::Nom(n)) if n == "un" || n == "une")
                && matches!(self.plus_loin(1), Some(TypeJeton::Nom(_)));
            self.pos += usize::from(article);
            let valeur = self.expression(DEFAUT)?;
            if self.est_mot(MotCle::Ou) {
                return Err(self
                    .erreur("« ou » ne sépare pas les valeurs d'un cas")
                    .avec_aide("mettez une virgule : cas A, B:"));
            }
            let une = if article {
                appel_simple("est_un", vec![sujet.clone(), valeur], ici)?
            } else {
                let suites = vec![(OpComparaison::Egal, ici, valeur)];
                noeud(Noeud::Comparaison(Box::new(sujet.clone()), suites), ici)?
            };
            condition = Some(match condition {
                None => une,
                Some(avant) => noeud(
                    Noeud::Binaire(OpBinaire::Ou, Box::new(avant), Box::new(une)),
                    ici,
                )?,
            });
            if !self.passer(",") {
                break;
            }
        }
        condition.ok_or_else(|| self.expression_attendue())
    }

    fn condition(&mut self) -> Result<Expression, Erreur> {
        let condition = self.expression(TOUT)?;
        if self.est_symbole("=") {
            return Err(self
                .erreur("« = » donne une valeur, il ne compare pas")
                .avec_aide("pour comparer, écrivez =="));
        }
        Ok(condition)
    }

    fn pour(&mut self) -> Result<Action, Erreur> {
        let cible = self.variables_de_boucle()?;
        let suite = self.valeurs()?;
        Ok(Action::Pour(cible, suite, self.boucle("pour")?))
    }

    /// `pour a, b dans`
    fn variables_de_boucle(&mut self) -> Result<Cible, Erreur> {
        self.pos += 1;
        let debut = self.etendue();
        let mut cibles = Vec::new();
        let mut plusieurs = false;
        loop {
            // Cette priorité s'arrête devant « dans ».
            cibles.push(self.valeur_ou_etalee(SOMME)?);
            if !self.passer(",") {
                break;
            }
            plusieurs = true;
            if self.est_mot(MotCle::Dans) {
                break;
            }
        }
        if !self.est_mot(MotCle::Dans) {
            return Err(self
                .erreur("« dans » attendu")
                .avec_aide("une boucle s'écrit : pour x dans liste:"));
        }
        self.pos += 1;
        cible_ou_plusieurs(cibles, plusieurs, debut)
    }

    fn fonction(&mut self, mut decorateurs: Vec<Expression>) -> Result<Action, Erreur> {
        let sorte = if self.est_asynchrone() {
            self.pos += 1;
            Sorte::Asynchrone
        } else {
            Sorte::Fonction
        };
        let propriete = matches!(self.genre(), Some(TypeJeton::Nom(_)));
        self.pos += 1;
        let ici = self.etendue();
        let q = match propriete {
            true => self.qualites(
                true,
                &[Adjectif::Abstrait, Adjectif::Final, Adjectif::Modifiee],
            )?,
            false => self.qualites(
                true,
                &[Adjectif::Abstrait, Adjectif::Final, Adjectif::Statique],
            )?,
        };
        let place = self.etendue();
        let nom = match propriete {
            true => self.nom(
                "nom de la propriété attendu",
                "écrivez : propriété aire(soi):",
            )?,
            false => self.nom(
                "nom de la fonction attendu",
                "écrivez : fonction doubler(n):",
            )?,
        };
        let nom: Rc<str> = if self.directement_dans_classe {
            nom_special(&nom).into()
        } else {
            nom
        };
        if propriete && !q.modifiee {
            decorateurs.push(noeud(Noeud::Nom(Variable::nouvelle("propriété")), ici)?);
        }
        if q.statique {
            decorateurs.push(noeud(Noeud::Nom(Variable::nouvelle("statique")), ici)?);
        }
        let interface = self.directement_dans_classe && self.nature == NatureClasse::Interface;
        if q.abstrait && self.nature != NatureClasse::Abstraite {
            return Err(Erreur::nouvelle(
                Genre::Syntaxe,
                "une fonction abstraite appartient à une classe abstraite",
                place,
            )
            .avec_aide(match interface {
                true => "dans une interface, « abstraite » est inutile : retirez ce mot",
                false => "écrivez : classe abstraite Nom:",
            }));
        }
        if q.abstrait && (q.finale || q.visibilite == Some(Visibilite::Privee)) {
            return Err(Erreur::nouvelle(
                Genre::Syntaxe,
                format!("« {nom} » ne pourrait jamais être définie"),
                place,
            )
            .avec_aide("une fonction abstraite n'est ni finale ni privée"));
        }
        let declaration = (interface || propriete || !q.aucune()).then(|| Declaration {
            nom: nom.clone(),
            genre: match propriete {
                true => GenreMembre::Propriete,
                false => GenreMembre::Fonction,
            },
            visibilite: q.visibilite,
            constant: false,
            partage: false,
            abstrait: q.abstrait || interface,
            finale: q.finale,
            defaut: false,
            parametres: 0,
            annotation: None,
            type_: None,
            etendue: place,
        });
        let nom = match q.modifiee {
            true => nom_de_modification(&nom),
            false => nom,
        };
        self.corps_de_fonction(nom, sorte, decorateurs, declaration, 0)
    }

    /// La suite d'une définition, à partir des paramètres. `sauter` passe le
    /// mot qui les précède.
    fn corps_de_fonction(
        &mut self,
        nom: Rc<str>,
        sorte: Sorte,
        decorateurs: Vec<Expression>,
        declaration: Option<Declaration>,
        sauter: usize,
    ) -> Result<Action, Erreur> {
        self.pos += sauter;
        let ici = self.etendue();
        if !self.passer("(") {
            return Err(self
                .erreur(format!("« ( » attendu après « {nom} »"))
                .avec_aide(format!("même sans paramètre, écrivez : fonction {nom}():")));
        }
        let parametres = self.parametres()?;
        let retour = if self.passer("->") {
            Some(self.expression(TOUT)?)
        } else {
            None
        };
        if let Some(mut declaration) = declaration {
            declaration.parametres = parametres.len();
            let abstrait = declaration.abstrait;
            let nature = self.nature;
            self.declarer(declaration)?;
            if abstrait {
                if self.est_symbole(":") {
                    return Err(self
                        .erreur(match nature {
                            NatureClasse::Interface => "une fonction d'interface n'a pas de corps",
                            _ => "une fonction abstraite n'a pas de corps",
                        })
                        .avec_aide("terminez la ligne sans « : » ; pour partager du code, placez-le dans une classe abstraite"));
                }
                if !matches!(
                    self.genre(),
                    Some(TypeJeton::NouvelleLigne | TypeJeton::Fin)
                ) {
                    return Err(self.suite_inattendue());
                }
                self.pos += 1;
                return Ok(Action::Expression(noeud(Noeud::Rien, ici)?));
            }
        }
        // Une boucle autour de la fonction ne compte pas à l'intérieur.
        let boucles = std::mem::take(&mut self.boucles);
        let dans_fonction = std::mem::replace(&mut self.dans_fonction, true);
        let directement = std::mem::take(&mut self.directement_dans_classe);
        let constantes = std::mem::take(&mut self.constantes);
        let objet = self.objet.clone();
        if directement {
            self.objet = parametres.first().map(|p| p.nom.clone());
        }
        let englobante = std::mem::replace(&mut self.fonction, nom.clone());
        let corps = self.bloc("fonction").and_then(|mut corps| {
            verifier_empruntees(&parametres, &self.constantes, &mut corps)?;
            Ok(avec_garanties(corps))
        });
        self.fonction = englobante;
        self.boucles = boucles;
        self.dans_fonction = dans_fonction;
        self.directement_dans_classe = directement;
        self.objet = objet;
        let constantes = std::mem::replace(&mut self.constantes, constantes);
        let mut corps = corps?;
        verifier_constantes(&constantes, &mut corps)?;
        let definition = Definition {
            nom: nom.clone(),
            sorte,
            signature: Signature::lire(&parametres, retour.as_ref()),
            simple: sont_simples(&parametres),
            parametres,
            retour,
            decorateurs,
            corps,
            ..Definition::default()
        };
        Ok(Action::Fonction(
            Variable::nouvelle(&nom),
            Rc::new(definition),
        ))
    }

    /// Paramètres d'une fonction, jusqu'à la parenthèse fermante comprise.
    fn parametres(&mut self) -> Result<Vec<Parametre>, Erreur> {
        let mut parametres: Vec<Parametre> = Vec::new();
        let mut place = Place::Normale;
        while !self.est_symbole(")") {
            let etendue = self.etendue();
            if parametres.last().is_some_and(|p| p.place == Place::Options) {
                return Err(self.erreur("rien ne peut suivre le paramètre « ** »"));
            }
            let ici = if self.passer("**") {
                Place::Options
            } else if self.passer("*") {
                if place == Place::Nommee {
                    return Err(Erreur::nouvelle(
                        Genre::Syntaxe,
                        "une fonction n'a qu'un seul paramètre « * »",
                        etendue,
                    ));
                }
                place = Place::Nommee;
                // « * » seule : les paramètres suivants se donnent par leur nom.
                if self.passer(",") {
                    if self.est_symbole(")") {
                        return Err(self
                            .erreur("un paramètre est attendu après « * »")
                            .avec_aide(
                                "« * » seule précède les paramètres à nommer : f(a, *, b)",
                            ));
                    }
                    continue;
                }
                Place::Reste
            } else {
                place
            };
            let nom = self.nom(
                "nom de paramètre attendu",
                "séparez les paramètres par des virgules",
            )?;
            if parametres.iter().any(|p| p.nom == nom) {
                return Err(Erreur::nouvelle(
                    Genre::Syntaxe,
                    format!("le paramètre « {nom} » apparaît deux fois"),
                    etendue,
                ));
            }
            // Dans une fonction anonyme, « : » introduit la valeur renvoyée,
            // mais seulement après la parenthèse fermante.
            let annotation = if self.passer(":") {
                Some(self.expression(TOUT)?)
            } else {
                None
            };
            let defaut = if matches!(ici, Place::Normale | Place::Nommee) && self.passer("=") {
                Some(self.expression(TOUT)?)
            } else {
                None
            };
            let avant_facultatif = parametres.last().is_some_and(|p| p.defaut.is_some());
            if ici == Place::Normale && defaut.is_none() && avant_facultatif {
                return Err(Erreur::nouvelle(
                    Genre::Syntaxe,
                    format!("« {nom} » a besoin d'une valeur par défaut"),
                    etendue,
                )
                .avec_aide("les paramètres obligatoires viennent avant les facultatifs"));
            }
            parametres.push(Parametre {
                nom,
                place: ici,
                defaut,
                annotation,
            });
            if !self.passer(",") {
                break;
            }
        }
        self.fermer(")")?;
        Ok(parametres)
    }

    /// `fonction(x): x + 1`, sans nom et sur une seule ligne.
    fn anonyme(&mut self) -> Result<Expression, Erreur> {
        let etendue = self.etendue();
        self.pos += 2;
        let parametres = self.parametres()?;
        if !self.passer(":") {
            return Err(self
                .erreur("« : » attendu après les paramètres")
                .avec_aide("une fonction sans nom s'écrit : fonction(x): x + 1"));
        }
        let ici = self.etendue();
        let resultat = self.expression(TOUT)?;
        let definition = Definition {
            nom: "anonyme".into(),
            simple: sont_simples(&parametres),
            parametres,
            corps: vec![Instruction::nouvelle(
                Action::Retourner(Some(resultat)),
                ici,
            )],
            ..Definition::default()
        };
        noeud(Noeud::Anonyme(Rc::new(definition)), etendue)
    }

    /// La suite d'une compréhension, à partir du premier « pour ».
    fn comprehension(
        &mut self,
        premiere: Expression,
        seconde: Option<Expression>,
        etendue: Etendue,
    ) -> Result<Expression, Erreur> {
        // L'étape vit le temps de cette fonction : sa taille ne coûte rien.
        #[allow(clippy::large_enum_variant)]
        enum Etape {
            Pour(Cible, Expression),
            Si(Expression),
        }
        let mut etapes = Vec::new();
        loop {
            let ici = self.etendue();
            if self.est_mot(MotCle::Pour) {
                let cible = self.variables_de_boucle()?;
                etapes.push((Etape::Pour(cible, self.expression(OU)?), ici));
            } else if self.est_mot(MotCle::Si) {
                self.pos += 1;
                etapes.push((Etape::Si(self.expression(OU)?), ici));
            } else {
                break;
            }
        }
        let dictionnaire = seconde.is_some();
        let mut corps = vec![Instruction::nouvelle(
            Action::Recolter(premiere, seconde),
            etendue,
        )];
        let mut source = None;
        for (rang, (etape, ici)) in etapes.into_iter().enumerate().rev() {
            let action = match etape {
                Etape::Si(condition) => Action::Si(vec![(condition, corps)], None),
                // La première collection est évaluée à l'extérieur.
                Etape::Pour(cible, collection) if rang == 0 => {
                    let place = collection.etendue;
                    source = Some(collection);
                    let nom = Noeud::Nom(Variable::nouvelle(COLLECTION));
                    Action::Pour(cible, noeud(nom, place)?, corps)
                }
                Etape::Pour(cible, collection) => Action::Pour(cible, collection, corps),
            };
            corps = vec![Instruction::nouvelle(action, ici)];
        }
        let Some(source) = source else {
            return Err(self.suite_inattendue());
        };
        let definition = Definition {
            nom: "compréhension".into(),
            sorte: Sorte::Comprehension { dictionnaire },
            simple: true,
            parametres: vec![Parametre {
                nom: COLLECTION.into(),
                place: Place::Normale,
                defaut: None,
                annotation: None,
            }],
            corps,
            ..Definition::default()
        };
        noeud(
            Noeud::Comprehension(Box::new(source), Rc::new(definition)),
            etendue,
        )
    }

    fn essayer(&mut self) -> Result<Action, Erreur> {
        self.pos += 1;
        self.essai("essayer")
    }

    fn tout_ou_rien(&mut self) -> Result<Action, Erreur> {
        self.pos += 3;
        self.essai("tout ou rien")
    }

    fn essai(&mut self, mot: &str) -> Result<Action, Erreur> {
        let atomique = mot != "essayer";
        let corps = self.bloc(mot)?;
        let mut saufs: Vec<Sauf> = Vec::new();
        while self.est_mot(MotCle::Sauf) {
            if saufs.last().is_some_and(|s| s.types.is_none()) {
                return Err(self
                    .erreur("ce bloc ne servirait jamais : le précédent accepte toutes les erreurs")
                    .avec_aide("placez les « sauf » précis avant le « sauf » général"));
            }
            self.pos += 1;
            let types = if self.est_mot(MotCle::Comme) || self.est_symbole(":") {
                None
            } else if matches!(
                self.genre(),
                Some(TypeJeton::Nom(_) | TypeJeton::Symbole("("))
            ) {
                Some(self.valeurs()?)
            } else {
                return Err(self
                    .erreur("« : » ou « comme » attendu après « sauf »")
                    .avec_aide("pour lire le message, écrivez : sauf comme erreur:"));
            };
            let nom = if self.est_mot(MotCle::Comme) {
                self.pos += 1;
                let nom = self.nom(
                    "nom attendu après « comme »",
                    "écrivez : sauf comme erreur:",
                )?;
                Some(Variable::nouvelle(&nom))
            } else {
                None
            };
            let corps = self.bloc("sauf")?;
            saufs.push(Sauf { types, nom, corps });
        }
        let est_finalement = matches!(self.genre(), Some(TypeJeton::Nom(n)) if n == "finalement" || n == "enfin")
            && matches!(self.plus_loin(1), Some(TypeJeton::Symbole(":")));
        let finalement = if est_finalement {
            self.pos += 1;
            Some(self.bloc("finalement")?)
        } else {
            None
        };
        if saufs.is_empty() && finalement.is_none() && !atomique {
            let erreur = self
                .erreur("« sauf » attendu après le bloc « essayer »")
                .avec_aide("écrivez sauf: puis ce qu'il faut faire en cas d'erreur");
            return Err(self.incomplete_a_la_fin(erreur));
        }
        Ok(Action::Essayer(Box::new(Essai {
            atomique,
            corps,
            saufs,
            finalement,
        })))
    }

    fn partager(&self, nom: &str) -> Rc<str> {
        let mut noms = self.noms.borrow_mut();
        if let Some(connu) = noms.get(nom) {
            return connu.clone();
        }
        let neuf: Rc<str> = nom.into();
        noms.insert(neuf.clone());
        neuf
    }

    fn nom(&mut self, message: &str, aide: &str) -> Result<Rc<str>, Erreur> {
        match self.genre() {
            Some(TypeJeton::Nom(nom)) => {
                self.pos += 1;
                Ok(self.partager(nom))
            }
            Some(TypeJeton::Mot(m)) => Err(self
                .erreur(format!("« {} » est un mot-clé", m.texte()))
                .avec_aide("choisissez un autre nom")),
            _ => Err(self.erreur(message).avec_aide(aide)),
        }
    }

    fn boucle(&mut self, mot: &str) -> Result<Bloc, Erreur> {
        self.boucles += 1;
        let corps = self.bloc(mot);
        self.boucles -= 1;
        corps
    }

    /// « : », une fin de ligne, puis des instructions en retrait.
    /// Passe « : », la fin de la ligne et le décalage qui ouvrent un bloc.
    fn entete_de_bloc(&mut self, mot: &str) -> Result<(), Erreur> {
        if !self.est_symbole(":") {
            return Err(match self.genre() {
                Some(TypeJeton::NouvelleLigne | TypeJeton::Fin) | None => self
                    .erreur("« : » attendu à la fin de la ligne")
                    .avec_aide(format!("un bloc « {mot} » commence par deux-points")),
                _ => self.suite_inattendue(),
            });
        }
        self.pos += 1;
        if !matches!(self.genre(), Some(TypeJeton::NouvelleLigne)) {
            return Err(self
                .erreur("le bloc commence à la ligne suivante")
                .avec_aide("allez à la ligne après « : » et ajoutez quatre espaces"));
        }
        self.pos += 1;
        if !matches!(self.genre(), Some(TypeJeton::Indentation)) {
            let erreur = self
                .erreur(format!("bloc attendu après « {mot} »"))
                .avec_aide("décalez ses lignes de quatre espaces ; un bloc vide s'écrit rien");
            return Err(self.incomplete_a_la_fin(erreur));
        }
        if self.blocs >= BLOCS_MAX {
            return Err(self
                .erreur(format!("trop de blocs imbriqués (plus de {BLOCS_MAX})"))
                .avec_aide("déplacez une partie du code dans une fonction"));
        }
        self.pos += 1;
        Ok(())
    }

    fn bloc(&mut self, mot: &str) -> Result<Bloc, Erreur> {
        self.entete_de_bloc(mot)?;
        self.blocs += 1;
        let directement = std::mem::replace(&mut self.directement_dans_fonction, mot == "fonction");
        let mut bloc = Vec::new();
        while !matches!(
            self.genre(),
            Some(TypeJeton::Desindentation | TypeJeton::Fin) | None
        ) {
            bloc.push(self.instruction()?);
        }
        self.pos += 1;
        self.blocs -= 1;
        self.directement_dans_fonction = directement;
        Ok(bloc)
    }

    /// À la fin du texte, la console peut encore recevoir la suite.
    fn incomplete_a_la_fin(&self, erreur: Erreur) -> Erreur {
        match self.genre() {
            Some(TypeJeton::Fin) | None => erreur.incomplete(),
            _ => erreur,
        }
    }

    fn expression(&mut self, minimum: u8) -> Result<Expression, Erreur> {
        if self.imbrication >= IMBRICATION_MAX {
            return Err(Erreur::nouvelle(
                Genre::Syntaxe,
                format!("expression trop imbriquée (plus de {IMBRICATION_MAX} niveaux)"),
                self.etendue(),
            )
            .avec_aide("découpez-la en plusieurs expressions"));
        }
        self.imbrication += 1;
        let resultat = self.operation(minimum);
        self.imbrication -= 1;
        resultat
    }

    fn operation(&mut self, minimum: u8) -> Result<Expression, Erreur> {
        let mut gauche = self.prefixe(minimum)?;
        loop {
            if let Some((op, priorite)) = self.operateur_binaire() {
                if priorite < minimum {
                    return Ok(gauche);
                }
                let etendue = self.etendue();
                self.pos += 1 + usize::from(op == OpBinaire::ADefaut);
                // `**` est associatif à droite et accepte un signe : 2 ** -1.
                let droite = self.expression(if op == OpBinaire::Puissance {
                    SIGNE
                } else {
                    priorite + 1
                })?;
                gauche = noeud(
                    Noeud::Binaire(op, Box::new(gauche), Box::new(droite)),
                    etendue,
                )?;
            } else if self.operateur_comparaison().is_some() && COMPARAISON >= minimum {
                let etendue = self.etendue();
                let mut suites = Vec::new();
                while let Some(op) = self.operateur_comparaison() {
                    let e = self.etendue();
                    self.pos += 1;
                    suites.push((op, e, self.expression(DEFAUT)?));
                }
                gauche = noeud(Noeud::Comparaison(Box::new(gauche), suites), etendue)?;
            } else if COMPARAISON >= minimum && self.est_pas_dans() {
                let etendue = self.etendue();
                self.pos += 2;
                let droite = self.expression(DEFAUT)?;
                let suites = vec![(OpComparaison::Dans, etendue, droite)];
                let dedans = noeud(Noeud::Comparaison(Box::new(gauche), suites), etendue)?;
                gauche = noeud(Noeud::Unaire(OpUnaire::Non, Box::new(dedans)), etendue)?;
            } else if COMPARAISON >= minimum
                && matches!(self.genre(), Some(TypeJeton::Nom(n)) if n == "est")
            {
                gauche = self.identite(gauche)?;
            } else if COMPARAISON >= minimum
                && self.genre() == Some(&TypeJeton::Symbole(crate::lexer::N_EST_PAS))
            {
                let etendue = self.etendue();
                let meme = self.identite(gauche)?;
                gauche = noeud(Noeud::Unaire(OpUnaire::Non, Box::new(meme)), etendue)?;
            } else if self.est_mot(MotCle::Si) && TOUT >= minimum {
                let etendue = self.etendue();
                self.pos += 1;
                let condition = self.expression(OU)?;
                if !self.est_mot(MotCle::Sinon) {
                    return Err(self
                        .erreur("« sinon » attendu")
                        .avec_aide("un choix s'écrit : a si condition sinon b"));
                }
                self.pos += 1;
                let sinon = self.expression(TOUT)?;
                gauche = noeud(Noeud::Selon(Box::new((condition, gauche, sinon))), etendue)?;
            } else {
                return Ok(gauche);
            }
        }
    }

    /// `x pas dans liste`
    fn est_pas_dans(&self) -> bool {
        matches!(self.genre(), Some(TypeJeton::Nom(n)) if n == "pas")
            && matches!(self.plus_loin(1), Some(TypeJeton::Mot(MotCle::Dans)))
    }

    /// `x est un Livre`, qui vaut `est_un(x, Livre)`, ou `a est b`, qui vaut
    /// `même_objet(a, b)`.
    fn identite(&mut self, gauche: Expression) -> Result<Expression, Erreur> {
        let etendue = self.etendue();
        self.pos += 1;
        let article = matches!(self.genre(), Some(TypeJeton::Nom(n)) if n == "un" || n == "une")
            && matches!(
                self.plus_loin(1),
                Some(TypeJeton::Nom(_) | TypeJeton::Symbole("("))
            );
        self.pos += usize::from(article);
        let droite = self.expression(DEFAUT)?;
        let nom = if article { "est_un" } else { "même_objet" };
        appel_simple(nom, vec![gauche, droite], etendue)
    }

    fn operateur_binaire(&self) -> Option<(OpBinaire, u8)> {
        Some(match self.genre()? {
            TypeJeton::Mot(MotCle::Ou) => (OpBinaire::Ou, OU),
            TypeJeton::Mot(MotCle::Et) => (OpBinaire::Et, ET),
            // `x à défaut y` ; deux noms ne se suivent jamais ailleurs.
            TypeJeton::Nom(n)
                if n == "à"
                    && matches!(self.plus_loin(1), Some(TypeJeton::Nom(m)) if m == "défaut") =>
            {
                (OpBinaire::ADefaut, DEFAUT)
            }
            TypeJeton::Symbole("+") => (OpBinaire::Plus, SOMME),
            TypeJeton::Symbole("-") => (OpBinaire::Moins, SOMME),
            TypeJeton::Symbole("*") => (OpBinaire::Fois, PRODUIT),
            TypeJeton::Symbole("/") => (OpBinaire::Divise, PRODUIT),
            TypeJeton::Symbole("//") => (OpBinaire::DiviseEntier, PRODUIT),
            TypeJeton::Symbole("%") => (OpBinaire::Reste, PRODUIT),
            TypeJeton::Symbole("**") => (OpBinaire::Puissance, PUISSANCE),
            TypeJeton::Symbole("@") => (OpBinaire::Matrices, PRODUIT),
            TypeJeton::Symbole("&") => (OpBinaire::EtBinaire, ET_BINAIRE),
            TypeJeton::Symbole("|") => (OpBinaire::OuBinaire, OU_BINAIRE),
            TypeJeton::Symbole("^") => (OpBinaire::OuExclusif, OU_EXCLUSIF),
            TypeJeton::Symbole("<<") => (OpBinaire::DecalerGauche, DECALAGE),
            TypeJeton::Symbole(">>") => (OpBinaire::DecalerDroite, DECALAGE),
            _ => return None,
        })
    }

    fn operateur_comparaison(&self) -> Option<OpComparaison> {
        Some(match self.genre()? {
            TypeJeton::Symbole("==") => OpComparaison::Egal,
            TypeJeton::Symbole("!=") => OpComparaison::Different,
            TypeJeton::Symbole("<") => OpComparaison::Inferieur,
            TypeJeton::Symbole("<=") => OpComparaison::InferieurEgal,
            TypeJeton::Symbole(">") => OpComparaison::Superieur,
            TypeJeton::Symbole(">=") => OpComparaison::SuperieurEgal,
            TypeJeton::Mot(MotCle::Dans) => OpComparaison::Dans,
            _ => return None,
        })
    }

    fn prefixe(&mut self, minimum: u8) -> Result<Expression, Erreur> {
        let (op, priorite) = match self.genre() {
            Some(TypeJeton::Mot(MotCle::Non)) if minimum <= NON => (OpUnaire::Non, NON),
            Some(TypeJeton::Mot(MotCle::Non)) => {
                return Err(self
                    .erreur("« non » doit être entre parenthèses ici")
                    .avec_aide("écrivez (non ...)"))
            }
            Some(TypeJeton::Symbole("+")) => (OpUnaire::Plus, SIGNE),
            Some(TypeJeton::Symbole("-")) => (OpUnaire::Moins, SIGNE),
            Some(TypeJeton::Symbole("~")) => (OpUnaire::Inverse, SIGNE),
            Some(TypeJeton::Mot(MotCle::Fonction))
                if minimum <= TOUT
                    && matches!(self.plus_loin(1), Some(TypeJeton::Symbole("("))) =>
            {
                return self.anonyme()
            }
            // `attendre x` est une autre écriture de `attendre(x)`.
            Some(TypeJeton::Nom(_)) if self.est_debut("attendre") => {
                let etendue = self.etendue();
                self.pos += 1;
                let attendue = self.postfixe()?;
                let nom = noeud(Noeud::Nom(Variable::nouvelle("attendre")), etendue)?;
                let arguments = Arguments {
                    valeurs: vec![Argument::Simple(attendue)],
                    simples: true,
                };
                return noeud(Noeud::Appel(Box::new(nom), arguments), etendue);
            }
            _ => return self.postfixe(),
        };
        let etendue = self.etendue();
        self.pos += 1;
        let operande = self.expression(priorite)?;
        noeud(Noeud::Unaire(op, Box::new(operande)), etendue)
    }

    fn primaire(&mut self) -> Result<Expression, Erreur> {
        let etendue = self.etendue();
        let feuille = match self.genre() {
            Some(TypeJeton::Entier(n)) => Noeud::Entier(*n),
            Some(TypeJeton::Grand(n)) => Noeud::Grand(n.clone()),
            Some(TypeJeton::Decimal(d)) => Noeud::Decimal(*d),
            Some(TypeJeton::Texte(t)) => Noeud::Texte(Rc::new(t.clone())),
            Some(TypeJeton::Mot(MotCle::Vrai)) => Noeud::Booleen(true),
            Some(TypeJeton::Mot(MotCle::Faux)) => Noeud::Booleen(false),
            Some(TypeJeton::Mot(MotCle::Rien)) => Noeud::Rien,
            Some(TypeJeton::Symbole("...")) => Noeud::Points,
            Some(TypeJeton::Format(fragments)) => {
                let mut morceaux = Vec::with_capacity(fragments.len());
                for fragment in fragments {
                    morceaux.push(match fragment {
                        Fragment::Texte(t) => Morceau::Texte(t.as_str().into()),
                        Fragment::Valeur(jetons, format) => Morceau::Valeur(
                            self.expression_interieure(jetons)?,
                            format.as_str().into(),
                        ),
                    });
                }
                Noeud::Format(morceaux)
            }
            Some(TypeJeton::Nom(nom)) => {
                let vide = matches!(self.plus_loin(1), Some(TypeJeton::Symbole("(")))
                    && matches!(self.plus_loin(2), Some(TypeJeton::Symbole(")")));
                match (&self.classe, &self.objet) {
                    (Some(classe), Some(objet)) if nom == "parent" && vide => {
                        let parent =
                            Noeud::Parent(Variable::nouvelle(classe), Variable::nouvelle(objet));
                        self.pos += 2;
                        parent
                    }
                    _ => Noeud::Nom(Variable::nouvelle(nom)),
                }
            }
            Some(TypeJeton::Symbole("(")) => return self.parentheses(),
            Some(TypeJeton::Symbole("[")) => {
                self.pos += 1;
                if !self.est_symbole("]") {
                    let premiere = self.valeur_ou_etalee(TOUT)?;
                    if self.est_mot(MotCle::Pour) {
                        pas_etalee(&premiere)?;
                        let liste = self.comprehension(premiere, None, etendue)?;
                        self.fermer("]")?;
                        return Ok(liste);
                    }
                    let mut elements = vec![premiere];
                    if self.passer(",") {
                        elements.extend(self.suite("]")?);
                    } else {
                        self.fermer("]")?;
                    }
                    return noeud(Noeud::Liste(elements), etendue);
                }
                self.pos += 1;
                return noeud(Noeud::Liste(Vec::new()), etendue);
            }
            Some(TypeJeton::Symbole("{")) => {
                self.pos += 1;
                return self.dictionnaire(etendue);
            }
            _ => return Err(self.expression_attendue()),
        };
        self.pos += 1;
        noeud(feuille, etendue)
    }

    /// Une valeur suivie d'appels, de méthodes et d'accès : `l[0].copier()`.
    fn postfixe(&mut self) -> Result<Expression, Erreur> {
        let mut e = self.primaire()?;
        loop {
            let etendue = self.etendue();
            if self.passer("(") {
                let arguments = self.arguments()?;
                // Un appel par son nom montre ce nom en cas d'erreur.
                let place = match &e.noeud {
                    Noeud::Nom(_) => e.etendue,
                    _ => etendue,
                };
                e = noeud(Noeud::Appel(Box::new(e), arguments), place)?;
            } else if self.passer("[") {
                e = self.element(e, etendue)?;
            } else if self.passer(".") {
                let etendue = self.etendue();
                let nom = self.membre("nom attendu après « . »")?;
                let nom: Rc<str> = match e.noeud {
                    Noeud::Parent(..) if &*nom == "constructeur" => "__init__".into(),
                    _ => nom,
                };
                e = if self.passer("(") {
                    let methode = Methode::depuis_nom(&nom);
                    let arguments = self.arguments()?;
                    noeud(
                        Noeud::Methode(Box::new(e), nom, methode, arguments),
                        etendue,
                    )?
                } else {
                    noeud(Noeud::Attribut(Box::new(e), nom), etendue)?
                };
            } else {
                return Ok(e);
            }
        }
    }

    /// `[rang]`, `[début:fin:pas]` ou plusieurs rangs séparés par des
    /// virgules, après le crochet ouvrant.
    fn element(&mut self, objet: Expression, etendue: Etendue) -> Result<Expression, Erreur> {
        if self.est_symbole("]") {
            return Err(self
                .erreur("rang ou clé attendu entre les crochets")
                .avec_aide("le premier élément s'écrit liste[0]"));
        }
        let ici = self.etendue();
        let mut rang = self.rang()?;
        if self.est_symbole(",") {
            let mut rangs = vec![rang];
            while self.passer(",") && !self.est_symbole("]") {
                rangs.push(self.rang()?);
            }
            rang = noeud(Noeud::Tuple(rangs), ici)?;
        }
        self.fermer("]")?;
        noeud(Noeud::Element(Box::new(objet), Box::new(rang)), etendue)
    }

    fn rang(&mut self) -> Result<Expression, Erreur> {
        let etendue = self.etendue();
        let mut bornes = [None, None, None];
        let mut deux_points = 0;
        loop {
            if !(self.est_symbole(":") || self.est_symbole("]") || self.est_symbole(",")) {
                bornes[deux_points] = Some(self.expression(TOUT)?);
            }
            if deux_points == 2 || !self.passer(":") {
                break;
            }
            deux_points += 1;
        }
        if deux_points == 0 {
            let [rang, ..] = bornes;
            return rang.ok_or_else(|| self.expression_attendue());
        }
        noeud(Noeud::Tranche(Box::new(bornes)), etendue)
    }

    /// Valeurs données à une fonction, jusqu'à la parenthèse comprise.
    fn arguments(&mut self) -> Result<Arguments, Erreur> {
        let mut valeurs = Vec::new();
        let mut simples = true;
        while !self.est_symbole(")") {
            let etendue = self.etendue();
            let nom: Option<Rc<str>> = match (self.genre(), self.plus_loin(1)) {
                (Some(TypeJeton::Nom(n)), Some(TypeJeton::Symbole("="))) => Some(self.partager(n)),
                (Some(TypeJeton::Mot(m)), Some(TypeJeton::Symbole("="))) => Some(m.texte().into()),
                _ => None,
            };
            let argument = if let Some(nom) = nom {
                self.pos += 2;
                if valeurs
                    .iter()
                    .any(|a| matches!(a, Argument::Nomme(n, _) if *n == nom))
                {
                    return Err(Erreur::nouvelle(
                        Genre::Syntaxe,
                        format!("« {nom} » est donné deux fois"),
                        etendue,
                    ));
                }
                Argument::Nomme(nom, self.expression(TOUT)?)
            } else if self.passer("**") {
                Argument::Etoiles(self.expression(DEFAUT)?)
            } else if self.passer("*") {
                Argument::Etoile(self.expression(DEFAUT)?)
            } else {
                let valeur = self.expression(TOUT)?;
                if self.est_mot(MotCle::Pour) {
                    Argument::Simple(self.comprehension(valeur, None, etendue)?)
                } else {
                    Argument::Simple(valeur)
                }
            };
            let simple = matches!(argument, Argument::Simple(_));
            if simple
                && valeurs
                    .iter()
                    .any(|a| matches!(a, Argument::Nomme(..) | Argument::Etoiles(_)))
            {
                return Err(Erreur::nouvelle(
                    Genre::Syntaxe,
                    "une valeur sans nom ne peut pas suivre une valeur nommée",
                    etendue,
                )
                .avec_aide("placez les valeurs nommées à la fin"));
            }
            if self.est_symbole("=") {
                return Err(self.erreur("« = » ne s'emploie pas ici").avec_aide(
                    "une valeur nommée s'écrit nom=valeur ; pour comparer, écrivez ==",
                ));
            }
            simples &= simple;
            valeurs.push(argument);
            if !self.passer(",") {
                break;
            }
        }
        self.fermer(")")?;
        Ok(Arguments { valeurs, simples })
    }

    /// `fiche Client:`, réécrite en classe.
    fn fiche(&mut self) -> Result<Action, Erreur> {
        let (jetons, lus) = fiches::developper(&self.jetons[self.pos..])?;
        let mut interieur = self.a_part(&jetons);
        interieur.blocs = self.blocs;
        let action = interieur.classe(Vec::new())?;
        self.pos += lus;
        Ok(action)
    }

    /// `énumération Statut:`, réécrite en classe.
    fn enumeration(&mut self) -> Result<Action, Erreur> {
        let (jetons, lus) = enumerations::developper(&self.jetons[self.pos..])?;
        let mut interieur = self.a_part(&jetons);
        interieur.blocs = self.blocs;
        let mut action = interieur.classe(Vec::new())?;
        if let Action::Classe(_, d) = &mut action {
            if let Some(d) = Rc::get_mut(d) {
                d.nature = NatureClasse::Enumeration;
            }
        }
        self.pos += lus;
        Ok(action)
    }

    /// Un parser pour des jetons pris ailleurs, avec la même classe en cours.
    fn a_part<'b>(&self, jetons: &'b [Jeton]) -> Parser<'b> {
        Parser {
            jetons,
            pos: 0,
            imbrication: self.imbrication,
            blocs: 0,
            boucles: 0,
            dans_fonction: false,
            classe: self.classe.clone(),
            objet: self.objet.clone(),
            directement_dans_classe: false,
            fonction: "".into(),
            directement_dans_fonction: false,
            nature: NatureClasse::Ordinaire,
            declarations: Vec::new(),
            constantes: Vec::new(),
            noms: self.noms.clone(),
        }
    }

    /// Analyse les jetons placés entre les accolades d'un texte formaté.
    fn expression_interieure(&mut self, jetons: &[Jeton]) -> Result<Expression, Erreur> {
        let mut interieur = self.a_part(jetons);
        let expression = interieur.expression(TOUT)?;
        match interieur.genre() {
            Some(TypeJeton::Fin) | None => Ok(expression),
            Some(_) => Err(interieur.suite_inattendue()),
        }
    }

    /// Une expression entre parenthèses, ou un tuple.
    fn parentheses(&mut self) -> Result<Expression, Erreur> {
        let etendue = self.etendue();
        self.pos += 1;
        if self.passer(")") {
            return noeud(Noeud::Tuple(Vec::new()), etendue);
        }
        let interieur = self.valeur_ou_etalee(TOUT)?;
        if self.est_mot(MotCle::Pour) {
            pas_etalee(&interieur)?;
            let liste = self.comprehension(interieur, None, etendue)?;
            self.fermer(")")?;
            return Ok(liste);
        }
        if !self.passer(",") {
            pas_etalee(&interieur)?;
            self.fermer(")")?;
            return Ok(interieur);
        }
        let mut elements = vec![interieur];
        elements.extend(self.suite(")")?);
        noeud(Noeud::Tuple(elements), etendue)
    }

    /// Une valeur, ou `*collection` là où plusieurs valeurs se suivent.
    fn valeur_ou_etalee(&mut self, minimum: u8) -> Result<Expression, Erreur> {
        let etendue = self.etendue();
        if !self.passer("*") {
            return self.expression(minimum);
        }
        let collection = Box::new(self.expression(minimum.max(DEFAUT))?);
        noeud(Noeud::Unaire(OpUnaire::Etaler, collection), etendue)
    }

    /// Expressions séparées par des virgules, jusqu'au symbole fermant.
    fn suite(&mut self, fermant: &str) -> Result<Vec<Expression>, Erreur> {
        let mut elements = Vec::new();
        while !self.est_symbole(fermant) {
            elements.push(self.valeur_ou_etalee(TOUT)?);
            if self.est_symbole("=") {
                return Err(self
                    .erreur("« = » ne s'emploie pas ici")
                    .avec_aide("pour comparer, écrivez =="));
            }
            if !self.passer(",") {
                break;
            }
        }
        self.fermer(fermant)?;
        Ok(elements)
    }

    fn dictionnaire(&mut self, etendue: Etendue) -> Result<Expression, Erreur> {
        let mut paires = Vec::new();
        while !self.est_symbole("}") {
            let debut = self.etendue();
            if self.passer("**") {
                let source = Box::new(self.expression(DEFAUT)?);
                let cle = noeud(Noeud::Unaire(OpUnaire::Etaler, source), debut)?;
                paires.push((cle, noeud(Noeud::Rien, debut)?));
                if self.est_mot(MotCle::Pour) {
                    return Err(self.suite_inattendue());
                }
                if !self.passer(",") {
                    break;
                }
                continue;
            }
            let cle = self.expression(TOUT)?;
            if !self.passer(":") {
                return Err(self
                    .erreur("« : » attendu entre une clé et sa valeur")
                    .avec_aide("un dictionnaire s'écrit {\"nom\": \"Awa\", \"âge\": 30}"));
            }
            let valeur = self.expression(TOUT)?;
            if paires.is_empty() && self.est_mot(MotCle::Pour) {
                let dictionnaire = self.comprehension(cle, Some(valeur), etendue)?;
                self.fermer("}")?;
                return Ok(dictionnaire);
            }
            paires.push((cle, valeur));
            if !self.passer(",") {
                break;
            }
        }
        self.fermer("}")?;
        noeud(Noeud::Dictionnaire(paires), etendue)
    }

    fn fermer(&mut self, symbole: &str) -> Result<(), Erreur> {
        if !self.passer(symbole) {
            return Err(self.suite_inattendue());
        }
        Ok(())
    }

    fn erreur(&self, message: impl Into<String>) -> Erreur {
        Erreur::nouvelle(Genre::Syntaxe, message, self.etendue())
    }

    /// Une expression devait commencer ici.
    fn expression_attendue(&self) -> Erreur {
        match self.genre() {
            Some(TypeJeton::Indentation) => self
                .erreur("indentation inattendue")
                .avec_aide("supprimez les espaces en début de ligne"),
            Some(TypeJeton::Mot(m @ (MotCle::Sinon | MotCle::SinonSi))) => self
                .erreur(format!("« {} » sans « si » au même niveau", m.texte()))
                .avec_aide("alignez-le sur le « si » qu'il complète"),
            Some(TypeJeton::Mot(MotCle::Sauf)) => self
                .erreur("« sauf » sans « essayer » au même niveau")
                .avec_aide("alignez-le sur le « essayer » ou le « tout ou rien » qu'il complète"),
            Some(TypeJeton::Mot(
                m @ (MotCle::Si
                | MotCle::Pour
                | MotCle::TantQue
                | MotCle::Fonction
                | MotCle::Essayer
                | MotCle::Retourner
                | MotCle::Arreter
                | MotCle::Importer
                | MotCle::Depuis
                | MotCle::Continuer),
            )) => self
                .erreur(format!(
                    "« {} » ne s'emploie pas dans une expression",
                    m.texte()
                ))
                .avec_aide("placez-le au début de sa propre ligne"),
            Some(TypeJeton::Symbole("=")) => self.erreur("valeur attendue, « = » trouvé"),
            Some(TypeJeton::NouvelleLigne | TypeJeton::Fin) | None => {
                self.erreur("expression incomplète : il manque une valeur à la fin")
            }
            Some(autre) => self.erreur(format!("valeur attendue, « {autre} » trouvé")),
        }
    }

    /// L'expression est terminée mais la ligne continue.
    fn suite_inattendue(&self) -> Erreur {
        // Un mot-clé de Python se lit comme un nom : `def f`, `while x`.
        let precedent = self.pos.checked_sub(1).and_then(|i| self.jetons.get(i));
        if let Some(Jeton {
            genre: TypeJeton::Nom(nom),
            etendue,
        }) = precedent
        {
            if let Some(feron) = equivalent(nom).filter(|_| !self.est_symbole("=")) {
                return Erreur::nouvelle(
                    Genre::Syntaxe,
                    format!("« {nom} » n'existe pas en Feron"),
                    *etendue,
                )
                .avec_aide(format!("écrivez {feron}"));
            }
            if let Some(verbe) = match nom.as_str() {
                "exiger" => Some("exige"),
                "garantir" => Some("garantit"),
                _ => None,
            } {
                return self
                    .erreur(format!("condition inattendue après « {nom} »"))
                    .avec_aide(format!("écrivez : {verbe} montant > 0"));
            }
        }
        match self.genre() {
            Some(TypeJeton::Symbole("=")) => self
                .erreur("« = » ne s'emploie pas ici")
                .avec_aide("pour comparer, écrivez =="),
            Some(TypeJeton::Symbole(";")) => self
                .erreur("« ; » n'existe pas en Feron")
                .avec_aide("écrivez une instruction par ligne"),
            Some(TypeJeton::Symbole("!")) => self
                .erreur("« ! » n'existe pas en Feron")
                .avec_aide("la négation s'écrit non, la différence s'écrit !="),
            Some(TypeJeton::Symbole("{")) => self
                .erreur("« { » inattendu après une expression")
                .avec_aide("un bloc commence par « : » puis des lignes en retrait"),
            Some(TypeJeton::Symbole(",")) => self
                .erreur("« , » inattendu après une expression")
                .avec_aide("un tuple s'écrit entre parenthèses : (1, 2)"),
            Some(autre) => self
                .erreur(format!("« {autre} » inattendu après une expression"))
                .avec_aide("il manque peut-être un opérateur ou une virgule"),
            None => self.erreur("fin du programme inattendue"),
        }
    }
}

fn sont_simples(parametres: &[Parametre]) -> bool {
    parametres
        .iter()
        .all(|p| p.place == Place::Normale && p.defaut.is_none())
}

fn operation_affectee(symbole: &str) -> Option<OpBinaire> {
    Some(match symbole {
        "+=" => OpBinaire::Plus,
        "-=" => OpBinaire::Moins,
        "*=" => OpBinaire::Fois,
        "/=" => OpBinaire::Divise,
        "//=" => OpBinaire::DiviseEntier,
        "%=" => OpBinaire::Reste,
        "**=" => OpBinaire::Puissance,
        "@=" => OpBinaire::Matrices,
        "&=" => OpBinaire::EtBinaire,
        "|=" => OpBinaire::OuBinaire,
        "^=" => OpBinaire::OuExclusif,
        "<<=" => OpBinaire::DecalerGauche,
        ">>=" => OpBinaire::DecalerDroite,
        _ => return None,
    })
}

/// Transforme une expression lue à gauche de « = » en cible.
fn cible(e: Expression) -> Result<Cible, Erreur> {
    match e.noeud {
        Noeud::Nom(v) => Ok(Cible::Nom(v)),
        Noeud::Element(objet, rang) => Ok(Cible::Element(*objet, *rang)),
        Noeud::Attribut(objet, nom) => Ok(Cible::Attribut(*objet, nom, e.etendue)),
        Noeud::Tuple(elements) if !elements.is_empty() => {
            cible_ou_plusieurs(elements, true, e.etendue)
        }
        Noeud::Unaire(OpUnaire::Etaler, _) => Err(Erreur::nouvelle(
            Genre::Syntaxe,
            "« * » reçoit ce que d'autres variables laissent",
            e.etendue,
        )
        .avec_aide("écrivez : premier, *reste = valeurs")),
        autre => {
            let quoi = match autre {
                Noeud::Appel(..) | Noeud::Methode(..) => "un appel de fonction",
                Noeud::Comparaison(..) | Noeud::Unaire(..) | Noeud::Binaire(..) => "un calcul",
                _ => "une valeur",
            };
            Err(Erreur::nouvelle(
                Genre::Syntaxe,
                format!("{quoi} ne peut pas recevoir une valeur"),
                e.etendue,
            )
            .avec_aide("à gauche de « = », écrivez un nom de variable ; pour comparer, écrivez =="))
        }
    }
}

/// `a`, ou `a, *reste, b`. Une seule étoile : deux ne sauraient pas se partager
/// les valeurs.
fn cible_ou_plusieurs(
    mut gauche: Vec<Expression>,
    plusieurs: bool,
    debut: Etendue,
) -> Result<Cible, Erreur> {
    if !plusieurs {
        return cible(gauche.swap_remove(0));
    }
    let mut cibles = Vec::with_capacity(gauche.len());
    let mut etoile = false;
    for e in gauche {
        let etendue = e.etendue;
        cibles.push(match e.noeud {
            Noeud::Unaire(OpUnaire::Etaler, _) if etoile => {
                return Err(Erreur::nouvelle(
                    Genre::Syntaxe,
                    "une seule variable peut recevoir le reste",
                    etendue,
                )
                .avec_aide("gardez une étoile, par exemple : premier, *milieu, dernier = valeurs"))
            }
            Noeud::Unaire(OpUnaire::Etaler, interieur) => {
                etoile = true;
                Cible::Reste(Box::new(cible(*interieur)?))
            }
            _ => cible(e)?,
        });
    }
    Ok(Cible::Plusieurs(cibles, debut))
}

/// Refuse `*l` employé seul : il lui faut une liste, un tuple ou un appel.
fn pas_etalee(e: &Expression) -> Result<(), Erreur> {
    if !e.est_etalee() {
        return Ok(());
    }
    Err(Erreur::nouvelle(
        Genre::Syntaxe,
        "« * » s'emploie dans une liste, un tuple ou un appel",
        e.etendue,
    )
    .avec_aide("pour copier une collection dans une liste, écrivez : [*valeurs]"))
}

/// Construit un nœud en vérifiant la hauteur de l'arbre.
fn noeud(noeud: Noeud, etendue: Etendue) -> Result<Expression, Erreur> {
    let hauteur = 1 + hauteur_enfants(&noeud);
    if hauteur > HAUTEUR_MAX {
        return Err(Erreur::nouvelle(
            Genre::Syntaxe,
            format!("expression trop longue (plus de {HAUTEUR_MAX} opérations enchaînées)"),
            etendue,
        )
        .avec_aide("découpez-la en plusieurs expressions"));
    }
    Ok(Expression {
        noeud,
        etendue,
        hauteur,
    })
}

/// `nom(a, b)`, que l'auteur a écrit autrement.
fn appel_simple(
    nom: &str,
    valeurs: Vec<Expression>,
    etendue: Etendue,
) -> Result<Expression, Erreur> {
    let nom = noeud(Noeud::Nom(Variable::nouvelle(nom)), etendue)?;
    let arguments = Arguments {
        valeurs: valeurs.into_iter().map(Argument::Simple).collect(),
        simples: true,
    };
    noeud(Noeud::Appel(Box::new(nom), arguments), etendue)
}

/// Hauteur des expressions d'un bloc construit par une compréhension ou une
/// fonction anonyme.
fn hauteur_corps(corps: &Bloc) -> usize {
    corps
        .iter()
        .map(|i| match &i.action {
            Action::Retourner(Some(e)) => e.hauteur,
            Action::Recolter(a, b) => a.hauteur.max(b.as_ref().map_or(0, |b| b.hauteur)),
            Action::Pour(_, e, corps) => 1 + e.hauteur.max(hauteur_corps(corps)),
            Action::Si(branches, _) => branches
                .iter()
                .map(|(c, corps)| 1 + c.hauteur.max(hauteur_corps(corps)))
                .max()
                .unwrap_or(0),
            _ => 0,
        })
        .max()
        .unwrap_or(0)
}

fn hauteur_enfants(noeud: &Noeud) -> usize {
    let plus_haut = |es: &[Expression]| es.iter().map(|e| e.hauteur).max().unwrap_or(0);
    let arguments = |a: &Arguments| {
        a.valeurs
            .iter()
            .map(|a| match a {
                Argument::Simple(e)
                | Argument::Nomme(_, e)
                | Argument::Etoile(e)
                | Argument::Etoiles(e) => e.hauteur,
            })
            .max()
            .unwrap_or(0)
    };
    match noeud {
        Noeud::Unaire(_, a) | Noeud::Attribut(a, _) => a.hauteur,
        Noeud::Binaire(_, a, b) | Noeud::Element(a, b) => a.hauteur.max(b.hauteur),
        Noeud::Comparaison(a, suites) => suites
            .iter()
            .map(|(_, _, e)| e.hauteur)
            .fold(a.hauteur, usize::max),
        Noeud::Selon(s) => s.0.hauteur.max(s.1.hauteur).max(s.2.hauteur),
        Noeud::Appel(a, valeurs) | Noeud::Methode(a, _, _, valeurs) => {
            a.hauteur.max(arguments(valeurs))
        }
        Noeud::Tranche(bornes) => bornes
            .iter()
            .flatten()
            .map(|e| e.hauteur)
            .max()
            .unwrap_or(0),
        Noeud::Format(morceaux) => morceaux
            .iter()
            .map(|m| match m {
                Morceau::Texte(_) => 0,
                Morceau::Valeur(e, _) => e.hauteur,
            })
            .max()
            .unwrap_or(0),
        Noeud::Liste(e) | Noeud::Tuple(e) => plus_haut(e),
        Noeud::Dictionnaire(paires) => paires
            .iter()
            .map(|(c, v)| c.hauteur.max(v.hauteur))
            .max()
            .unwrap_or(0),
        Noeud::Comprehension(source, d) => source.hauteur.max(hauteur_corps(&d.corps)),
        Noeud::Anonyme(d) => d
            .parametres
            .iter()
            .filter_map(|p| p.defaut.as_ref())
            .map(|e| e.hauteur)
            .fold(hauteur_corps(&d.corps), usize::max),
        _ => 0,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::ast::Arbre;
    use crate::lexer::decouper;

    fn analyse(source: &str) -> Result<Bloc, Erreur> {
        analyser(&decouper(source)?)
    }

    /// Écriture préfixée de l'arbre : `1 + 2` devient `(+ 1 2)`.
    fn forme(a: &Arbre) -> String {
        let enfants: Vec<_> = a.enfants.iter().map(forme).collect();
        if enfants.is_empty() {
            a.libelle.clone()
        } else {
            format!("({} {})", a.libelle, enfants.join(" "))
        }
    }

    fn arbre(source: &str) -> String {
        forme(&analyse(source).unwrap()[0].arbre())
    }

    #[test]
    fn priorites() {
        for (source, attendu) in [
            ("1 + 2 * 3", "(+ 1 (* 2 3))"),
            ("(1 + 2) * 3", "(* (+ 1 2) 3)"),
            ("1 - 2 - 3", "(- (- 1 2) 3)"),
            ("2 ** 3 ** 2", "(** 2 (** 3 2))"),
            ("-2 ** 2", "(- (** 2 2))"),
            ("2 ** -1", "(** 2 (- 1))"),
            ("2 ** -1 * 3", "(* (** 2 (- 1)) 3)"),
            ("-1 + 2", "(+ (- 1) 2)"),
            ("a ou b et c", "(ou a (et b c))"),
            ("non a et b", "(et (non a) b)"),
            ("non a == b", "(non (== a b))"),
            ("1 < 2 + 3 <= 4", "(< <= 1 (+ 2 3) 4)"),
            ("1 < 2 et 3 > 2", "(et (< 1 2) (> 3 2))"),
            ("7 // 2 % 3", "(% (// 7 2) 3)"),
        ] {
            assert_eq!(arbre(source), attendu, "{source}");
        }
    }

    #[test]
    fn appels() {
        assert_eq!(arbre("afficher(1, 2 + 3,)"), "(afficher() 1 (+ 2 3))");
        assert_eq!(arbre("afficher()"), "afficher()");
    }

    #[test]
    fn acces_et_structures() {
        for (source, attendu) in [
            ("l[0]", "([] l 0)"),
            ("l[1:]", "([:] l 1 fin)"),
            ("l[::-1]", "([:] l début fin (- 1))"),
            ("m[:, 0]", "([] m (tuple (: début fin) 0))"),
            ("a.b.c(1).d", "(.d (.c() (.b a) 1))"),
            ("f(1, x=2, *l, **d)", "(f() 1 (x= 2) (* l) (** d))"),
            (
                "a si b sinon c si d sinon e",
                "(si sinon b a (si sinon d c e))",
            ),
            ("(a > 1) & ~b | c", "(| (& (> a 1) (~ b)) c)"),
            (
                "[x * 2 pour x dans l si x]",
                "(compréhension l (pour x ·collection (répéter (si x (alors (garder (* x 2)))))))",
            ),
            (
                "f = fonction(x): x + 1",
                "(= f (fonction anonyme(x) (retourner (+ x 1))))",
            ),
            ("f\"a{b:.2f}\"", "(texte formaté \"a\" (:.2f b))"),
            ("attendre a.b()", "(attendre() (.b() a))"),
            ("-l[0] ** 2", "(- (** ([] l 0) 2))"),
            ("l.ajouter(1 + 2)", "(.ajouter() l (+ 1 2))"),
            ("f(1)(2)", "(appel (f() 1) 2)"),
            ("[1, [2],]", "(liste 1 (liste 2))"),
            ("(1,)", "(tuple 1)"),
            ("()", "tuple"),
            ("{\"a\": 1}", "(dictionnaire (: \"a\" 1))"),
            ("1 dans l et non x", "(et (dans 1 l) (non x))"),
            ("non 1 dans l", "(non (dans 1 l))"),
        ] {
            assert_eq!(arbre(source), attendu, "{source}");
        }
    }

    #[test]
    fn instructions() {
        for (source, attendu) in [
            ("x = 1 + 2", "(= x (+ 1 2))"),
            ("a, b = b, a", "(= (tuple a b) (tuple b a))"),
            ("l[0] = 1", "(= ([] l 0) 1)"),
            ("x += 1", "(+= x 1)"),
            ("a.b = 1", "(= (.b a) 1)"),
            ("n: entier = 1", "(: n entier 1)"),
            ("importer a.b comme c, d", "(importer a.b d)"),
            (
                "depuis a importer (b, c comme d)",
                "(depuis a importer b c)",
            ),
            ("avec f() comme g:\n  1", "(avec f() g (corps 1))"),
            (
                "@d\nclasse A(B):\n  fonction __créer__(soi):\n    parent().f()",
                "(classe A B (membres (fonction __init__(soi) (.f() parent()))))",
            ),
            (
                "essayer:\n  1\nsauf E:\n  2\nfinalement:\n  3",
                "(essayer (essai 1) (sauf E 2) (finalement 3))",
            ),
            // Ces mots restent des noms ordinaires ailleurs.
            ("avec = classe + attendre", "(= avec (+ classe attendre))"),
            (
                "si a:\n  1\nsinon si b:\n  2\nsinon:\n  3",
                "(si a (alors 1) (sinon si b (alors 2)) (sinon 3))",
            ),
            (
                "tant que a:\n    arrêter\n",
                "(tant que a (répéter arrêter))",
            ),
            (
                "pour c, v dans l:\n  si c:\n    continuer",
                "(pour (tuple c v) l (répéter (si c (alors continuer))))",
            ),
            (
                "fonction f(a, b):\n\n  # rien\n  retourner a, b",
                "(fonction f(a, b) (retourner (tuple a b)))",
            ),
            (
                "essayer:\n  1\nsauf comme e:\n  2",
                "(essayer (essai 1) (sauf comme e 2))",
            ),
        ] {
            assert_eq!(arbre(source), attendu, "{source}");
        }
    }

    #[test]
    fn plusieurs_lignes() {
        assert_eq!(analyse("1\n\n2 # deux\n(3 +\n 4)\n").unwrap().len(), 3);
        assert_eq!(analyse("").unwrap().len(), 0);
    }

    #[test]
    fn erreurs_situees() {
        for (source, ligne, colonne, extrait) in [
            ("1 +", 1, 4, "incomplète"),
            ("1 2", 1, 3, "inattendu"),
            ("1\n  2", 2, 1, "indentation"),
            ("si vrai:", 1, 9, "bloc attendu"),
            ("si vrai", 1, 8, "« : » attendu"),
            ("si x = 3:\n  1", 1, 6, "ne compare pas"),
            ("si vrai: 1", 1, 10, "ligne suivante"),
            ("si vrai:\n1", 2, 1, "bloc attendu"),
            ("si vrai:\n  1\n sinon:", 3, 1, "aucun bloc"),
            ("sinon:\n  1", 1, 1, "sans « si »"),
            ("sauf:\n  1", 1, 1, "sans « essayer »"),
            ("essayer:\n  1\n2", 3, 1, "« sauf » attendu"),
            ("arrêter", 1, 1, "hors d'une boucle"),
            ("retourner 1", 1, 1, "hors d'une fonction"),
            (
                "tant que 1:\n  fonction f():\n    arrêter",
                3,
                5,
                "hors d'une boucle",
            ),
            ("fonction f(a, a):\n  1", 1, 15, "deux fois"),
            ("fonction f(a=1, b):\n  1", 1, 17, "par défaut"),
            ("fonction f(**a, b):\n  1", 1, 17, "rien ne peut suivre"),
            ("x = 1 si y", 1, 11, "« sinon » attendu"),
            ("depuis x importer *", 1, 19, "nommez"),
            ("depuis x", 1, 9, "« importer » attendu"),
            ("@f\nx = 1", 2, 1, "fonction ou classe"),
            ("classe C:\n  retourner 1", 2, 3, "hors d'une fonction"),
            ("essayer:\n  1\nsauf:\n  2\nsauf E:\n  3", 5, 1, "jamais"),
            ("f(a=1, 2)", 1, 8, "valeur nommée"),
            ("f(a=1, a=2)", 1, 8, "deux fois"),
            ("f\"{1 +}\"", 1, 7, "incomplète"),
            ("f\"{}\"", 1, 3, "entre les accolades"),
            ("f\"{x\"", 1, 3, "n'est pas refermée"),
            ("\"\"\"abc", 1, 1, "jamais refermé"),
            ("class A:\n  1", 1, 1, "« class » n'existe pas"),
            ("import numpy", 1, 1, "« import » n'existe pas"),
            ("fonction si():\n  1", 1, 10, "mot-clé"),
            ("pour x l:\n  1", 1, 8, "« dans » attendu"),
            ("3 = x", 1, 1, "ne peut pas recevoir"),
            ("f() = x", 1, 1, "un appel"),
            ("a = b = 3", 1, 7, "une seule affectation"),
            ("1 += 1", 1, 1, "ne peut pas recevoir"),
            ("x = si", 1, 5, "dans une expression"),
            ("def f():\n  1", 1, 1, "« def » n'existe pas"),
            ("while vrai:\n  1", 1, 1, "« while » n'existe pas"),
            ("l[]", 1, 3, "rang"),
            ("{1, 2}", 1, 3, "entre une clé"),
            ("[a = 1]", 1, 4, "ne s'emploie pas ici"),
            ("1, 2", 1, 2, "inattendu"),
            ("1 + non vrai", 1, 5, "parenthèses"),
            ("* 3", 1, 1, "s'emploie dans une liste"),
            ("et 3", 1, 1, "valeur attendue"),
            ("afficher(1 2)", 1, 12, "inattendu"),
            ("afficher(,)", 1, 10, "valeur attendue"),
            ("1;", 1, 2, "n'existe pas"),
        ] {
            let e = analyse(source).err().expect(source);
            assert_eq!(
                (e.etendue.ligne, e.etendue.colonne),
                (ligne, colonne),
                "{source}"
            );
            assert!(e.message.contains(extrait), "{source} : {}", e.message);
        }
    }
}
