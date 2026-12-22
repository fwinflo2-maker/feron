//! Analyse syntaxique par descente récursive : les instructions d'abord, puis
//! les expressions avec leurs niveaux de priorité. La grammaire est décrite
//! dans `docs/grammaire.ebnf`.

use crate::ast::{
    Action, Bloc, Cible, Definition, Expression, Instruction, Noeud, OpBinaire, OpComparaison,
    OpUnaire, Variable,
};
use crate::erreurs::{Erreur, Etendue, Genre};
use crate::internes::{equivalent, Methode};
use crate::lexer::{Jeton, MotCle, TypeJeton};
use std::rc::Rc;

/// Imbrication maximale (parenthèses, `non`, signes, puissances).
pub const IMBRICATION_MAX: usize = 200;
/// Hauteur maximale de l'arbre, par exemple le nombre de `+` d'une somme.
pub const HAUTEUR_MAX: usize = 1000;
/// Nombre maximal de blocs les uns dans les autres.
pub const BLOCS_MAX: usize = 100;

// Priorités, de la plus faible à la plus forte.
const OU: u8 = 1;
const ET: u8 = 2;
const NON: u8 = 3;
const COMPARAISON: u8 = 4;
const SOMME: u8 = 5;
const PRODUIT: u8 = 6;
const SIGNE: u8 = 7;
const PUISSANCE: u8 = 8;

pub fn analyser(jetons: &[Jeton]) -> Result<Bloc, Erreur> {
    let mut parser = Parser {
        jetons,
        pos: 0,
        imbrication: 0,
        blocs: 0,
        boucles: 0,
        dans_fonction: false,
    };
    let mut programme = Vec::new();
    while !matches!(parser.genre(), Some(TypeJeton::Fin) | None) {
        programme.push(parser.instruction()?);
    }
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
            Some(TypeJeton::Mot(MotCle::Fonction)) => self.fonction()?,
            Some(TypeJeton::Mot(MotCle::Essayer)) => self.essayer()?,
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
        Ok(Instruction { action, etendue })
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
            _ => self.affectation(),
        }
    }

    /// Une affectation, ou une simple expression s'il n'y a pas de « = ».
    fn affectation(&mut self) -> Result<Action, Erreur> {
        let debut = self.etendue();
        let premiere = self.expression(OU)?;
        let virgule = self.pos;
        let mut gauche = vec![premiere];
        while self.passer(",") && !self.est_symbole("=") {
            gauche.push(self.expression(OU)?);
        }
        if !self.est_symbole("=") {
            if self.pos > virgule {
                self.pos = virgule;
                return Err(self.suite_inattendue());
            }
            return Ok(Action::Expression(gauche.swap_remove(0)));
        }
        let plusieurs = self.pos > virgule;
        self.pos += 1;
        let mut cibles = Vec::with_capacity(gauche.len());
        for expression in gauche {
            cibles.push(cible(expression)?);
        }
        let cible = if plusieurs {
            Cible::Plusieurs(cibles, debut)
        } else {
            cibles.swap_remove(0)
        };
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
        let premiere = self.expression(OU)?;
        if !self.est_symbole(",") {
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
            elements.push(self.expression(OU)?);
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

    fn condition(&mut self) -> Result<Expression, Erreur> {
        let condition = self.expression(OU)?;
        if self.est_symbole("=") {
            return Err(self
                .erreur("« = » donne une valeur, il ne compare pas")
                .avec_aide("pour comparer, écrivez =="));
        }
        Ok(condition)
    }

    fn pour(&mut self) -> Result<Action, Erreur> {
        self.pos += 1;
        let debut = self.etendue();
        let mut cibles = Vec::new();
        let mut plusieurs = false;
        loop {
            // La priorité SOMME s'arrête devant « dans ».
            cibles.push(cible(self.expression(SOMME)?)?);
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
        let cible = if plusieurs {
            Cible::Plusieurs(cibles, debut)
        } else {
            cibles.swap_remove(0)
        };
        let suite = self.expression(OU)?;
        Ok(Action::Pour(cible, suite, self.boucle("pour")?))
    }

    fn fonction(&mut self) -> Result<Action, Erreur> {
        self.pos += 1;
        let nom = self.nom(
            "nom de la fonction attendu",
            "écrivez : fonction doubler(n):",
        )?;
        if !self.passer("(") {
            return Err(self
                .erreur(format!("« ( » attendu après « {nom} »"))
                .avec_aide(format!("même sans paramètre, écrivez : fonction {nom}():")));
        }
        let mut parametres: Vec<Rc<str>> = Vec::new();
        while !self.est_symbole(")") {
            let etendue = self.etendue();
            let parametre = self.nom(
                "nom de paramètre attendu",
                "séparez les paramètres par des virgules",
            )?;
            if parametres.contains(&parametre) {
                return Err(Erreur::nouvelle(
                    Genre::Syntaxe,
                    format!("le paramètre « {parametre} » apparaît deux fois"),
                    etendue,
                ));
            }
            parametres.push(parametre);
            if self.est_symbole("=") {
                return Err(self
                    .erreur("un paramètre n'a pas de valeur par défaut en Feron")
                    .avec_aide("donnez toutes les valeurs à chaque appel"));
            }
            if !self.passer(",") {
                break;
            }
        }
        self.fermer(")")?;
        // Une boucle autour de la fonction ne compte pas à l'intérieur.
        let boucles = std::mem::take(&mut self.boucles);
        let dans_fonction = std::mem::replace(&mut self.dans_fonction, true);
        let corps = self.bloc("fonction");
        self.boucles = boucles;
        self.dans_fonction = dans_fonction;
        let definition = Definition {
            nom: nom.clone(),
            parametres,
            corps: corps?,
            ..Definition::default()
        };
        Ok(Action::Fonction(
            Variable::nouvelle(&nom),
            Rc::new(definition),
        ))
    }

    fn essayer(&mut self) -> Result<Action, Erreur> {
        self.pos += 1;
        let corps = self.bloc("essayer")?;
        if !self.est_mot(MotCle::Sauf) {
            let erreur = self
                .erreur("« sauf » attendu après le bloc « essayer »")
                .avec_aide("écrivez sauf: puis ce qu'il faut faire en cas d'erreur");
            return Err(self.incomplete_a_la_fin(erreur));
        }
        self.pos += 1;
        let nom = if self.est_mot(MotCle::Comme) {
            self.pos += 1;
            let nom = self.nom(
                "nom attendu après « comme »",
                "écrivez : sauf comme erreur:",
            )?;
            Some(Variable::nouvelle(&nom))
        } else if !self.est_symbole(":") {
            return Err(self
                .erreur("« : » ou « comme » attendu après « sauf »")
                .avec_aide("pour lire le message, écrivez : sauf comme erreur:"));
        } else {
            None
        };
        Ok(Action::Essayer(corps, nom, self.bloc("sauf")?))
    }

    fn nom(&mut self, message: &str, aide: &str) -> Result<Rc<str>, Erreur> {
        match self.genre() {
            Some(TypeJeton::Nom(nom)) => {
                self.pos += 1;
                Ok(nom.as_str().into())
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
    fn bloc(&mut self, mot: &str) -> Result<Bloc, Erreur> {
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
        self.blocs += 1;
        let mut bloc = Vec::new();
        while !matches!(
            self.genre(),
            Some(TypeJeton::Desindentation | TypeJeton::Fin) | None
        ) {
            bloc.push(self.instruction()?);
        }
        self.pos += 1;
        self.blocs -= 1;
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
                self.pos += 1;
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
                    suites.push((op, e, self.expression(SOMME)?));
                }
                gauche = noeud(Noeud::Comparaison(Box::new(gauche), suites), etendue)?;
            } else {
                return Ok(gauche);
            }
        }
    }

    fn operateur_binaire(&self) -> Option<(OpBinaire, u8)> {
        Some(match self.genre()? {
            TypeJeton::Mot(MotCle::Ou) => (OpBinaire::Ou, OU),
            TypeJeton::Mot(MotCle::Et) => (OpBinaire::Et, ET),
            TypeJeton::Symbole("+") => (OpBinaire::Plus, SOMME),
            TypeJeton::Symbole("-") => (OpBinaire::Moins, SOMME),
            TypeJeton::Symbole("*") => (OpBinaire::Fois, PRODUIT),
            TypeJeton::Symbole("/") => (OpBinaire::Divise, PRODUIT),
            TypeJeton::Symbole("//") => (OpBinaire::DiviseEntier, PRODUIT),
            TypeJeton::Symbole("%") => (OpBinaire::Reste, PRODUIT),
            TypeJeton::Symbole("**") => (OpBinaire::Puissance, PUISSANCE),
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
            Some(TypeJeton::Decimal(d)) => Noeud::Decimal(*d),
            Some(TypeJeton::Texte(t)) => Noeud::Texte(Rc::new(t.clone())),
            Some(TypeJeton::Mot(MotCle::Vrai)) => Noeud::Booleen(true),
            Some(TypeJeton::Mot(MotCle::Faux)) => Noeud::Booleen(false),
            Some(TypeJeton::Mot(MotCle::Rien)) => Noeud::Rien,
            Some(TypeJeton::Nom(nom)) => Noeud::Nom(Variable::nouvelle(nom)),
            Some(TypeJeton::Symbole("(")) => return self.parentheses(),
            Some(TypeJeton::Symbole("[")) => {
                self.pos += 1;
                return noeud(Noeud::Liste(self.suite("]")?), etendue);
            }
            Some(TypeJeton::Symbole("{")) => {
                self.pos += 1;
                return noeud(Noeud::Dictionnaire(self.paires()?), etendue);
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
                let arguments = self.suite(")")?;
                // Un appel par son nom montre ce nom en cas d'erreur.
                let place = match &e.noeud {
                    Noeud::Nom(_) => e.etendue,
                    _ => etendue,
                };
                e = noeud(Noeud::Appel(Box::new(e), arguments), place)?;
            } else if self.passer("[") {
                e = self.element(e, etendue)?;
            } else if self.passer(".") {
                e = self.methode(e)?;
            } else {
                return Ok(e);
            }
        }
    }

    /// `[rang]` ou `[début:fin]`, après le crochet ouvrant.
    fn element(&mut self, objet: Expression, etendue: Etendue) -> Result<Expression, Erreur> {
        if self.est_symbole("]") {
            return Err(self
                .erreur("rang ou clé attendu entre les crochets")
                .avec_aide("le premier élément s'écrit liste[0]"));
        }
        let objet = Box::new(objet);
        let debut = if self.est_symbole(":") {
            None
        } else {
            Some(Box::new(self.expression(OU)?))
        };
        if !self.passer(":") {
            self.fermer("]")?;
            return match debut {
                Some(rang) => noeud(Noeud::Element(objet, rang), etendue),
                None => Err(self.expression_attendue()),
            };
        }
        let fin = if self.est_symbole("]") {
            None
        } else {
            Some(Box::new(self.expression(OU)?))
        };
        if self.est_symbole(":") {
            return Err(self.erreur("un extrait n'a pas de pas en Feron").avec_aide(
                "écrivez liste[début:fin], ou parcourez un intervalle(début, fin, pas)",
            ));
        }
        self.fermer("]")?;
        noeud(Noeud::Tranche(objet, debut, fin), etendue)
    }

    fn methode(&mut self, objet: Expression) -> Result<Expression, Erreur> {
        let etendue = self.etendue();
        let nom = self.nom(
            "nom de méthode attendu après « . »",
            "par exemple : liste.ajouter(3)",
        )?;
        let methode = Methode::depuis_nom(&nom);
        if !self.est_symbole("(") {
            return Err(Erreur::nouvelle(
                Genre::Syntaxe,
                format!("« .{nom} » doit être suivi de parenthèses"),
                etendue,
            )
            .avec_aide(format!("écrivez .{nom}(...)")));
        }
        self.pos += 1;
        let arguments = self.suite(")")?;
        let Some(methode) = methode else {
            let erreur = Erreur::nouvelle(
                Genre::Nom,
                format!("la méthode « {nom} » n'existe pas"),
                etendue,
            );
            return Err(match Methode::suggestion(&nom) {
                Some(proche) => erreur.avec_aide(format!("écrivez .{proche}(...)")),
                None => erreur,
            });
        };
        noeud(Noeud::Methode(Box::new(objet), methode, arguments), etendue)
    }

    /// Une expression entre parenthèses, ou un tuple.
    fn parentheses(&mut self) -> Result<Expression, Erreur> {
        let etendue = self.etendue();
        self.pos += 1;
        if self.passer(")") {
            return noeud(Noeud::Tuple(Vec::new()), etendue);
        }
        let interieur = self.expression(OU)?;
        if !self.passer(",") {
            self.fermer(")")?;
            return Ok(interieur);
        }
        let mut elements = vec![interieur];
        elements.extend(self.suite(")")?);
        noeud(Noeud::Tuple(elements), etendue)
    }

    /// Expressions séparées par des virgules, jusqu'au symbole fermant.
    fn suite(&mut self, fermant: &str) -> Result<Vec<Expression>, Erreur> {
        let mut elements = Vec::new();
        while !self.est_symbole(fermant) {
            elements.push(self.expression(OU)?);
            if self.est_symbole("=") {
                return Err(self
                    .erreur("« = » ne s'emploie pas ici")
                    .avec_aide("donnez les valeurs dans l'ordre ; pour comparer, écrivez =="));
            }
            if !self.passer(",") {
                break;
            }
        }
        self.fermer(fermant)?;
        Ok(elements)
    }

    fn paires(&mut self) -> Result<Vec<(Expression, Expression)>, Erreur> {
        let mut paires = Vec::new();
        while !self.est_symbole("}") {
            let cle = self.expression(OU)?;
            if !self.passer(":") {
                return Err(self
                    .erreur("« : » attendu entre une clé et sa valeur")
                    .avec_aide("un dictionnaire s'écrit {\"nom\": \"Awa\", \"âge\": 30}"));
            }
            paires.push((cle, self.expression(OU)?));
            if !self.passer(",") {
                break;
            }
        }
        self.fermer("}")?;
        Ok(paires)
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

    /// Le jeton précédent, s'il touche le jeton courant.
    fn colle_a_gauche(&self) -> Option<&'a TypeJeton> {
        let precedent = self.jetons.get(self.pos.checked_sub(1)?)?;
        let (avant, ici) = (precedent.etendue, self.etendue());
        (avant.ligne == ici.ligne && avant.colonne + avant.longueur == ici.colonne)
            .then_some(&precedent.genre)
    }

    /// Une expression devait commencer ici.
    fn expression_attendue(&self) -> Erreur {
        match self.genre() {
            Some(TypeJeton::Indentation) => self
                .erreur("indentation inattendue")
                .avec_aide("supprimez les espaces en début de ligne"),
            Some(TypeJeton::Mot(MotCle::Importer | MotCle::Depuis)) => self
                .erreur("l'import de modules n'est pas encore disponible")
                .avec_aide("il arrive en phase 3, avec le pont Python"),
            Some(TypeJeton::Mot(m @ (MotCle::Sinon | MotCle::SinonSi))) => self
                .erreur(format!("« {} » sans « si » au même niveau", m.texte()))
                .avec_aide("alignez-le sur le « si » qu'il complète"),
            Some(TypeJeton::Mot(MotCle::Sauf)) => self
                .erreur("« sauf » sans « essayer » au même niveau")
                .avec_aide("alignez-le sur le « essayer » qu'il complète"),
            Some(TypeJeton::Mot(
                m @ (MotCle::Si
                | MotCle::Pour
                | MotCle::TantQue
                | MotCle::Fonction
                | MotCle::Essayer
                | MotCle::Retourner
                | MotCle::Arreter
                | MotCle::Continuer),
            )) => self
                .erreur(format!(
                    "« {} » ne s'emploie pas dans une expression",
                    m.texte()
                ))
                .avec_aide("placez-le au début de sa propre ligne"),
            Some(TypeJeton::Symbole("=")) => match self.colle_a_gauche() {
                Some(TypeJeton::Symbole(op @ ("+" | "-" | "*" | "/" | "//" | "%" | "**"))) => self
                    .erreur(format!("« {op}= » n'existe pas en Feron"))
                    .avec_aide(format!("écrivez x = x {op} 1")),
                _ => self.erreur("valeur attendue, « = » trouvé"),
            },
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

/// Transforme une expression lue à gauche de « = » en cible.
fn cible(e: Expression) -> Result<Cible, Erreur> {
    match e.noeud {
        Noeud::Nom(v) => Ok(Cible::Nom(v)),
        Noeud::Element(objet, rang) => Ok(Cible::Element(*objet, *rang)),
        autre => {
            let quoi = match autre {
                Noeud::Appel(..) | Noeud::Methode(..) => "un appel de fonction",
                Noeud::Tranche(..) => "un extrait",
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

fn hauteur_enfants(noeud: &Noeud) -> usize {
    let plus_haut = |es: &[Expression]| es.iter().map(|e| e.hauteur).max().unwrap_or(0);
    let option = |e: &Option<Box<Expression>>| e.as_ref().map_or(0, |e| e.hauteur);
    match noeud {
        Noeud::Unaire(_, a) => a.hauteur,
        Noeud::Binaire(_, a, b) | Noeud::Element(a, b) => a.hauteur.max(b.hauteur),
        Noeud::Comparaison(a, suites) => suites
            .iter()
            .map(|(_, _, e)| e.hauteur)
            .fold(a.hauteur, usize::max),
        Noeud::Appel(a, arguments) | Noeud::Methode(a, _, arguments) => {
            a.hauteur.max(plus_haut(arguments))
        }
        Noeud::Tranche(a, debut, fin) => a.hauteur.max(option(debut)).max(option(fin)),
        Noeud::Liste(e) | Noeud::Tuple(e) => plus_haut(e),
        Noeud::Dictionnaire(paires) => paires
            .iter()
            .map(|(c, v)| c.hauteur.max(v.hauteur))
            .max()
            .unwrap_or(0),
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
            ("fonction f(a=1):\n  1", 1, 13, "par défaut"),
            ("fonction si():\n  1", 1, 10, "mot-clé"),
            ("pour x l:\n  1", 1, 8, "« dans » attendu"),
            ("3 = x", 1, 1, "ne peut pas recevoir"),
            ("f() = x", 1, 1, "un appel"),
            ("a = b = 3", 1, 7, "une seule affectation"),
            ("x += 1", 1, 4, "« += » n'existe pas"),
            ("x = si", 1, 5, "dans une expression"),
            ("def f():\n  1", 1, 1, "« def » n'existe pas"),
            ("while vrai:\n  1", 1, 1, "« while » n'existe pas"),
            ("l.append(1)", 1, 3, "« append » n'existe pas"),
            ("l.ajouter", 1, 3, "parenthèses"),
            ("l[1:2:3]", 1, 6, "pas de pas"),
            ("l[]", 1, 3, "rang"),
            ("{1, 2}", 1, 3, "entre une clé"),
            ("f(a=1)", 1, 4, "ne s'emploie pas ici"),
            ("importer numpy comme np", 1, 1, "import"),
            ("1, 2", 1, 2, "inattendu"),
            ("1 + non vrai", 1, 5, "parenthèses"),
            ("* 3", 1, 1, "valeur attendue"),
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
