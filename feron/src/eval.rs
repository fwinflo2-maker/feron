//! Exécution de l'arbre : instructions, appels, calculs et comparaisons.
//!
//! Aucun programme ne peut interrompre l'interpréteur : les débordements, les
//! mélanges de types, les rangs hors limites et la récursion sans fin
//! deviennent des erreurs Feron, que `essayer` peut rattraper.

use crate::ast::{
    Action, Adresse, Bloc, Cible, Definition, Expression, Instruction, Noeud, OpBinaire,
    OpComparaison, OpUnaire, Variable,
};
use crate::erreurs::{Erreur, Etendue, Genre};
use crate::internes::{equivalent, mauvais_nombre, ordre_ou_erreur, proche};
use crate::portee::Globales;
use crate::valeurs::{egal, Case, Cle, Dico, Fonction, Intervalle, Liste, Tuple, Valeur};
use crate::valeurs::{ELEMENTS_MAX, TEXTE_MAX};
use crate::Contexte;
use std::cmp::Ordering;
use std::io::{BufRead, Write};
use std::rc::Rc;
use Valeur::{Booleen, Decimal, Entier, Rien, Texte};

/// L'erreur est rangée hors de la pile : les résultats restent petits et les
/// appels imbriqués prennent moins de place.
pub(crate) type Resultat<T> = Result<T, Box<Erreur>>;

/// Place disponible pour les appels imbriqués. L'unité est un niveau de
/// l'arbre d'une fonction ; [`crate::PILE`] est calculée pour la contenir.
#[cfg(not(target_arch = "wasm32"))]
pub(crate) const PLACE_MAX: usize = 100_000;
/// Le navigateur accorde bien moins de pile, quelle que soit la mémoire.
#[cfg(target_arch = "wasm32")]
pub(crate) const PLACE_MAX: usize = 4_000;
/// Place prise par l'appel lui-même, en plus du corps de la fonction.
const PLACE_APPEL: usize = 3;

/// Ce qui suit une instruction.
enum Flux {
    Suite,
    Arreter,
    Continuer,
    Retour(Valeur),
}

pub struct Evaluateur<'s, 'g> {
    pub(crate) sortie: &'s mut dyn Write,
    pub(crate) entree: Option<&'s mut dyn BufRead>,
    globales: &'g mut Globales,
    /// Tours de boucle et appels encore permis.
    tours: u64,
    /// Variables locales de tous les appels en cours, bout à bout.
    locales: Vec<Option<Valeur>>,
    /// Début des variables de l'appel courant.
    base: usize,
    /// Variables que l'appel courant partage avec d'autres fonctions.
    cases: Vec<Case>,
    place: usize,
}

impl<'s, 'g> Evaluateur<'s, 'g> {
    pub fn nouveau(contexte: Contexte<'s>, globales: &'g mut Globales) -> Self {
        Self {
            sortie: contexte.sortie,
            entree: contexte.entree,
            globales,
            tours: contexte.tours_max,
            locales: Vec::new(),
            base: 0,
            cases: Vec::new(),
            place: 0,
        }
    }

    /// Exécute un programme dont les variables ont déjà leur adresse. Renvoie
    /// la valeur de la dernière instruction si c'est une expression.
    pub fn programme(&mut self, programme: &Bloc) -> Result<Option<Valeur>, Erreur> {
        let mut derniere = None;
        for instruction in programme {
            derniere = None;
            if let Action::Expression(e) = &instruction.action {
                derniere = Some(self.evaluer(e).map_err(|e| *e)?);
            } else {
                self.instruction(instruction).map_err(|e| *e)?;
            }
        }
        Ok(derniere)
    }

    /// À appeler à chaque tour de boucle et à chaque appel.
    pub(crate) fn tour(&mut self, e: Etendue) -> Resultat<()> {
        if self.tours == 0 {
            return Err(Erreur::nouvelle(
                Genre::Interruption,
                "le programme a été arrêté : il dure trop longtemps",
                e,
            )
            .avec_aide("vérifiez que chaque boucle finit par s'arrêter")
            .into());
        }
        self.tours -= 1;
        Ok(())
    }

    fn bloc(&mut self, instructions: &Bloc) -> Resultat<Flux> {
        for instruction in instructions {
            match self.instruction(instruction)? {
                Flux::Suite => {}
                autre => return Ok(autre),
            }
        }
        Ok(Flux::Suite)
    }

    fn instruction(&mut self, i: &Instruction) -> Resultat<Flux> {
        match &i.action {
            Action::Expression(e) => {
                self.evaluer(e)?;
            }
            Action::Affectation(cible, e) => {
                let valeur = self.evaluer(e)?;
                self.affecter(cible, valeur)?;
            }
            Action::Si(branches, sinon) => {
                for (condition, corps) in branches {
                    if self.evaluer(condition)?.est_vrai() {
                        return self.bloc(corps);
                    }
                }
                if let Some(corps) = sinon {
                    return self.bloc(corps);
                }
            }
            Action::TantQue(condition, corps) => {
                while self.evaluer(condition)?.est_vrai() {
                    self.tour(i.etendue)?;
                    match self.bloc(corps)? {
                        Flux::Suite | Flux::Continuer => {}
                        Flux::Arreter => break,
                        retour => return Ok(retour),
                    }
                }
            }
            Action::Pour(cible, e, corps) => return self.pour(cible, e, corps, i.etendue),
            Action::Arreter => return Ok(Flux::Arreter),
            Action::Continuer => return Ok(Flux::Continuer),
            Action::Fonction(variable, definition) => self.definir(variable, definition),
            Action::Retourner(None) => return Ok(Flux::Retour(Rien)),
            Action::Retourner(Some(e)) => return Ok(Flux::Retour(self.evaluer(e)?)),
            Action::Essayer(corps, nom, sauf) => {
                let taille = self.locales.len();
                match self.bloc(corps) {
                    // Une sortie fermée ou un arrêt demandé de l'extérieur
                    // doivent terminer le programme.
                    Err(e) if !matches!(e.genre, Genre::Interruption | Genre::Sortie) => {
                        self.locales.truncate(taille);
                        if let Some(variable) = nom {
                            self.ranger(variable, Valeur::texte(e.message.as_str()));
                        }
                        drop(e);
                        return self.bloc(sauf);
                    }
                    autre => return autre,
                }
            }
        }
        Ok(Flux::Suite)
    }

    #[inline(never)]
    fn pour(
        &mut self,
        cible: &Cible,
        e: &Expression,
        corps: &Bloc,
        etendue: Etendue,
    ) -> Resultat<Flux> {
        let valeur = self.evaluer(e)?;
        for element in self.parcours(valeur, "pour", e.etendue)? {
            self.tour(etendue)?;
            self.affecter(cible, element)?;
            match self.bloc(corps)? {
                Flux::Suite | Flux::Continuer => {}
                Flux::Arreter => break,
                retour => return Ok(retour),
            }
        }
        Ok(Flux::Suite)
    }

    #[inline(never)]
    fn definir(&mut self, variable: &Variable, definition: &Rc<Definition>) {
        let captures = definition
            .captures
            .iter()
            .map(|case| self.cases[*case].clone())
            .collect();
        let fonction = Fonction {
            definition: definition.clone(),
            captures,
        };
        self.ranger(variable, Valeur::Fonction(Rc::new(fonction)));
    }

    /// Valeurs successives d'une collection.
    pub(crate) fn parcours(&self, v: Valeur, qui: &str, e: Etendue) -> Resultat<Parcours> {
        Ok(match v {
            Valeur::Liste(l) => Parcours::Liste(l, 0),
            Valeur::Tuple(t) => Parcours::Tuple(t, 0),
            Texte(t) => Parcours::Texte(t, 0),
            Valeur::Intervalle(i) => {
                let longueur = i.longueur();
                Parcours::Intervalle(i, 0, longueur)
            }
            // Les clés sont copiées : la boucle peut modifier le dictionnaire.
            Valeur::Dictionnaire(d) => {
                let cles: Vec<Valeur> = d.0.borrow().paires().map(|(c, _)| c.clone()).collect();
                Parcours::Cles(cles.into_iter())
            }
            autre => {
                let quoi = if qui == "pour" {
                    format!("« pour » ne parcourt pas {}", autre.article())
                } else {
                    format!("{qui}() attend une collection, pas {}", autre.article())
                };
                let erreur = Erreur::nouvelle(Genre::Type, quoi, e);
                return Err(if qui == "pour" && matches!(autre, Entier(_)) {
                    erreur.avec_aide("pour compter, écrivez : pour i dans intervalle(10):")
                } else {
                    erreur
                }
                .into());
            }
        })
    }

    fn ranger(&mut self, variable: &Variable, valeur: Valeur) {
        match variable.adresse {
            Adresse::Locale(rang) => self.locales[self.base + rang] = Some(valeur),
            Adresse::Partagee(rang) => {
                // L'ancienne valeur est libérée une fois la case rendue.
                let ancienne = self.cases[rang].replace(Some(valeur));
                drop(ancienne);
            }
            Adresse::Globale(rang) => self.globales.valeurs[rang] = Some(valeur),
            Adresse::Inconnue => unreachable!("la portée donne une adresse à chaque variable"),
        }
    }

    fn lire(&self, variable: &Variable, e: Etendue) -> Resultat<Valeur> {
        let valeur = match variable.adresse {
            Adresse::Locale(rang) => self.locales[self.base + rang].clone(),
            Adresse::Partagee(rang) => self.cases[rang].borrow().clone(),
            Adresse::Globale(rang) => self.globales.valeurs[rang].clone(),
            Adresse::Inconnue => None,
        };
        match valeur {
            Some(valeur) => Ok(valeur),
            None => Err(self.sans_valeur(variable, e)),
        }
    }

    #[inline(never)]
    fn sans_valeur(&self, variable: &Variable, e: Etendue) -> Box<Erreur> {
        let nom = &variable.nom;
        if !matches!(variable.adresse, Adresse::Globale(_) | Adresse::Inconnue) {
            let erreur = Erreur::nouvelle(
                Genre::Nom,
                format!("« {nom} » n'a pas encore de valeur à cet endroit"),
                e,
            );
            return Box::new(if self.globales.est_definie(nom) {
                erreur.avec_aide(format!(
                    "« {nom} » reçoit une valeur dans la fonction, elle y est donc locale ; \
                     passez-la en paramètre"
                ))
            } else {
                erreur.avec_aide("donnez-lui une valeur avant de l'utiliser")
            });
        }
        let erreur = Erreur::nouvelle(Genre::Nom, format!("le nom « {nom} » n'est pas défini"), e);
        Box::new(if let Some(feron) = equivalent(nom) {
            erreur.avec_aide(format!("écrivez {feron}"))
        } else if let Some(proche) = proche(nom, self.globales.noms()) {
            erreur.avec_aide(format!("vouliez-vous écrire « {proche} » ?"))
        } else {
            erreur.avec_aide(format!("donnez-lui d'abord une valeur : {nom} = ..."))
        })
    }

    fn affecter(&mut self, cible: &Cible, valeur: Valeur) -> Resultat<()> {
        match cible {
            Cible::Nom(variable) => {
                self.ranger(variable, valeur);
                Ok(())
            }
            Cible::Element(objet, rang) => {
                let e = rang.etendue;
                let objet = self.evaluer(objet)?;
                let rang = self.evaluer(rang)?;
                changer_element(&objet, &rang, valeur, e)
            }
            Cible::Plusieurs(cibles, e) => self.repartir(cibles, valeur, *e),
        }
    }

    /// `a, b = valeur`
    #[inline(never)]
    fn repartir(&mut self, cibles: &[Cible], valeur: Valeur, e: Etendue) -> Resultat<()> {
        if !matches!(
            valeur,
            Valeur::Liste(_) | Valeur::Tuple(_) | Valeur::Intervalle(_)
        ) {
            return Err(Erreur::nouvelle(
                Genre::Type,
                format!(
                    "{} variables attendent un tuple ou une liste, pas {}",
                    cibles.len(),
                    valeur.article()
                ),
                e,
            )
            .into());
        }
        let valeurs: Vec<Valeur> = self
            .parcours(valeur, "pour", e)?
            .take(cibles.len() + 1)
            .collect();
        if valeurs.len() != cibles.len() {
            let recu = if valeurs.len() > cibles.len() {
                "davantage de valeurs".to_string()
            } else {
                match valeurs.len() {
                    0 => "aucune valeur".to_string(),
                    1 => "une seule valeur".to_string(),
                    n => format!("{n} valeurs"),
                }
            };
            let s = if cibles.len() > 1 { "s" } else { "" };
            return Err(Erreur::nouvelle(
                Genre::Valeur,
                format!("{recu} pour {} variable{s}", cibles.len()),
                e,
            )
            .avec_aide("il faut autant de variables à gauche que de valeurs à droite")
            .into());
        }
        for (cible, valeur) in cibles.iter().zip(valeurs) {
            self.affecter(cible, valeur)?;
        }
        Ok(())
    }

    fn evaluer(&mut self, e: &Expression) -> Resultat<Valeur> {
        match &e.noeud {
            Noeud::Entier(n) => Ok(Entier(*n)),
            Noeud::Decimal(d) => Ok(Decimal(*d)),
            Noeud::Texte(t) => Ok(Texte(t.clone())),
            Noeud::Booleen(b) => Ok(Booleen(*b)),
            Noeud::Rien => Ok(Rien),
            Noeud::Nom(variable) => self.lire(variable, e.etendue),
            Noeud::Unaire(op, operande) => {
                let valeur = self.evaluer(operande)?;
                unaire(*op, valeur, e.etendue)
            }
            // `et` et `ou` n'évaluent la droite que si elle est utile.
            Noeud::Binaire(op @ (OpBinaire::Et | OpBinaire::Ou), a, b) => {
                let gauche = self.evaluer(a)?;
                if gauche.est_vrai() == (*op == OpBinaire::Ou) {
                    Ok(gauche)
                } else {
                    self.evaluer(b)
                }
            }
            Noeud::Binaire(op, a, b) => {
                let gauche = self.evaluer(a)?;
                let droite = self.evaluer(b)?;
                binaire(*op, gauche, droite, e.etendue)
            }
            Noeud::Comparaison(premier, suites) => self.comparaison(premier, suites),
            Noeud::Appel(cible, arguments) => self.appel(cible, arguments, e.etendue),
            Noeud::Methode(objet, methode, arguments) => {
                let objet = self.evaluer(objet)?;
                let arguments = self.liste(arguments)?;
                self.methode(&objet, *methode, &arguments, e.etendue)
            }
            Noeud::Element(objet, rang) => {
                let objet = self.evaluer(objet)?;
                let rang = self.evaluer(rang)?;
                element(&objet, &rang, e.etendue)
            }
            Noeud::Tranche(objet, debut, fin) => {
                let objet = self.evaluer(objet)?;
                let debut = self.borne(debut)?;
                let fin = self.borne(fin)?;
                tranche(&objet, &debut, &fin, e.etendue)
            }
            Noeud::Liste(elements) => Ok(Valeur::liste(self.liste(elements)?)),
            Noeud::Tuple(elements) => Ok(Valeur::tuple(self.liste(elements)?)),
            Noeud::Dictionnaire(paires) => self.dictionnaire(paires),
        }
    }

    #[inline(never)]
    fn liste(&mut self, expressions: &[Expression]) -> Resultat<Vec<Valeur>> {
        let mut valeurs = Vec::with_capacity(expressions.len());
        for e in expressions {
            valeurs.push(self.evaluer(e)?);
        }
        Ok(valeurs)
    }

    fn borne(&mut self, e: &Option<Box<Expression>>) -> Resultat<Valeur> {
        match e {
            Some(e) => self.evaluer(e),
            None => Ok(Rien),
        }
    }

    #[inline(never)]
    fn dictionnaire(&mut self, paires: &[(Expression, Expression)]) -> Resultat<Valeur> {
        let mut dico = Dico::default();
        for (c, v) in paires {
            let originale = self.evaluer(c)?;
            let valeur = self.evaluer(v)?;
            dico.inserer(cle(&originale, c.etendue)?, originale, valeur);
        }
        Ok(Valeur::dictionnaire(dico))
    }

    #[inline(never)]
    fn comparaison(
        &mut self,
        premier: &Expression,
        suites: &[(OpComparaison, Etendue, Expression)],
    ) -> Resultat<Valeur> {
        let mut gauche = self.evaluer(premier)?;
        for (op, etendue, suivant) in suites {
            let droite = self.evaluer(suivant)?;
            if !comparer(*op, &gauche, &droite, *etendue)? {
                return Ok(Booleen(false));
            }
            gauche = droite;
        }
        Ok(Booleen(true))
    }

    #[inline(never)]
    fn appel(
        &mut self,
        cible: &Expression,
        arguments: &[Expression],
        e: Etendue,
    ) -> Resultat<Valeur> {
        match self.evaluer(cible)? {
            Valeur::Interne(f) => {
                let arguments = self.liste(arguments)?;
                self.interne(f, &arguments, e)
            }
            Valeur::Fonction(f) => {
                let attendus = f.definition.parametres.len();
                if attendus != arguments.len() {
                    return Err(mauvais_nombre(
                        &f.definition.nom,
                        &attendus.to_string(),
                        attendus,
                        arguments.len(),
                        e,
                    )
                    .into());
                }
                // Les arguments sont posés là où la fonction lira ses
                // paramètres.
                let base = self.locales.len();
                for argument in arguments {
                    let valeur = self.evaluer(argument)?;
                    self.locales.push(Some(valeur));
                }
                self.executer_fonction(&f, base, e)
            }
            autre => Err(Erreur::nouvelle(
                Genre::Type,
                format!("{} ne s'appelle pas comme une fonction", autre.article()),
                e,
            )
            .into()),
        }
    }

    fn executer_fonction(&mut self, f: &Fonction, base: usize, e: Etendue) -> Resultat<Valeur> {
        let d = &*f.definition;
        self.tour(e)?;
        let place = d.hauteur + PLACE_APPEL;
        if self.place + place > PLACE_MAX {
            self.locales.truncate(base);
            return Err(Erreur::nouvelle(
                Genre::Limite,
                format!("trop d'appels imbriqués dans {}()", d.nom),
                e,
            )
            .avec_aide("vérifiez que la fonction finit par ne plus s'appeler elle-même")
            .into());
        }
        self.locales.resize(base + d.locales, None);
        let mut cases = Vec::new();
        if d.captures.len() + d.partagees > 0 {
            cases.extend(f.captures.iter().cloned());
            cases.resize_with(d.captures.len() + d.partagees, Case::default);
            for (rang, case) in &d.parametres_partages {
                cases[*case].replace(self.locales[base + rang].take());
            }
        }
        let base_appelant = std::mem::replace(&mut self.base, base);
        let cases_appelant = std::mem::replace(&mut self.cases, cases);
        self.place += place;

        let resultat = self.bloc(&d.corps);

        self.place -= place;
        self.cases = cases_appelant;
        self.base = base_appelant;
        self.locales.truncate(base);
        match resultat {
            Ok(Flux::Retour(valeur)) => Ok(valeur),
            Ok(_) => Ok(Rien),
            Err(mut erreur) => {
                erreur.traverser(&d.nom, &d.source, e.ligne);
                Err(erreur)
            }
        }
    }
}

/// Itérateur sur une collection. Une liste modifiée pendant la boucle est
/// relue à chaque tour, comme en Python.
pub(crate) enum Parcours {
    Liste(Rc<Liste>, usize),
    Tuple(Rc<Tuple>, usize),
    /// Le nombre est une position en octets.
    Texte(Rc<String>, usize),
    Intervalle(Rc<Intervalle>, usize, usize),
    Cles(std::vec::IntoIter<Valeur>),
}

impl Iterator for Parcours {
    type Item = Valeur;

    fn next(&mut self) -> Option<Valeur> {
        match self {
            Self::Liste(l, i) => {
                let valeur = l.0.borrow().get(*i).cloned()?;
                *i += 1;
                Some(valeur)
            }
            Self::Tuple(t, i) => {
                let valeur = t.0.get(*i).cloned()?;
                *i += 1;
                Some(valeur)
            }
            Self::Texte(t, i) => {
                let c = t[*i..].chars().next()?;
                *i += c.len_utf8();
                Some(Valeur::texte(c))
            }
            Self::Intervalle(intervalle, i, longueur) => {
                if i >= longueur {
                    return None;
                }
                *i += 1;
                Some(Entier(intervalle.element(*i - 1)))
            }
            Self::Cles(cles) => cles.next(),
        }
    }
}

/// Rang réel d'un élément ; `-1` désigne le dernier.
pub(crate) fn rang(n: i64, longueur: usize) -> Option<usize> {
    let place = if n < 0 {
        longueur.checked_sub(usize::try_from(n.unsigned_abs()).ok()?)?
    } else {
        usize::try_from(n).ok()?
    };
    (place < longueur).then_some(place)
}

pub(crate) fn hors_limites(n: i64, longueur: usize, e: Etendue) -> Erreur {
    let erreur = Erreur::nouvelle(Genre::Acces, format!("aucun élément au rang {n}"), e);
    erreur.avec_aide(match longueur {
        0 => "la collection est vide".to_string(),
        1 => "il n'y a qu'un élément, au rang 0".to_string(),
        _ => format!("les rangs vont de 0 à {}", longueur - 1),
    })
}

pub(crate) fn cle(v: &Valeur, e: Etendue) -> Resultat<Cle> {
    Cle::depuis(v).ok_or_else(|| {
        Erreur::nouvelle(
            Genre::Type,
            format!("{} ne peut pas servir de clé", v.article()),
            e,
        )
        .avec_aide("une clé est un texte, un nombre, un booléen ou un tuple de ces valeurs")
        .into()
    })
}

pub(crate) fn cle_absente(cle: &Valeur, e: Etendue) -> Erreur {
    let mut nom: String = cle.representation();
    if nom.chars().count() > 40 {
        nom = nom.chars().take(40).chain("...".chars()).collect();
    }
    Erreur::nouvelle(Genre::Acces, format!("la clé {nom} est absente"), e)
        .avec_aide("obtenir(clé, défaut) donne une valeur de remplacement")
}

fn rang_entier(v: &Valeur, longueur: usize, e: Etendue) -> Resultat<usize> {
    match v {
        Entier(n) => rang(*n, longueur).ok_or_else(|| hors_limites(*n, longueur, e).into()),
        autre => Err(Erreur::nouvelle(
            Genre::Type,
            format!("un rang est un entier, pas {}", autre.article()),
            e,
        )
        .into()),
    }
}

fn sans_element(v: &Valeur, e: Etendue) -> Box<Erreur> {
    Erreur::nouvelle(
        Genre::Type,
        format!("{} n'a pas d'éléments", v.article()),
        e,
    )
    .into()
}

fn element(objet: &Valeur, r: &Valeur, e: Etendue) -> Resultat<Valeur> {
    match objet {
        Valeur::Liste(l) => {
            let l = l.0.borrow();
            Ok(l[rang_entier(r, l.len(), e)?].clone())
        }
        Valeur::Tuple(t) => Ok(t.0[rang_entier(r, t.0.len(), e)?].clone()),
        Valeur::Intervalle(i) => Ok(Entier(i.element(rang_entier(r, i.longueur(), e)?))),
        Texte(t) => {
            // Sans accent ni emoji, un caractère est un octet.
            let ascii = t.is_ascii();
            let longueur = if ascii { t.len() } else { t.chars().count() };
            let place = rang_entier(r, longueur, e)?;
            let caractere = if ascii {
                t.as_bytes().get(place).map(|o| char::from(*o))
            } else {
                t.chars().nth(place)
            };
            Ok(caractere.map_or(Rien, Valeur::texte))
        }
        Valeur::Dictionnaire(d) => {
            let cherchee = cle(r, e)?;
            let d = d.0.borrow();
            match d.obtenir(&cherchee) {
                Some(v) => Ok(v.clone()),
                None => Err(cle_absente(r, e).into()),
            }
        }
        autre => Err(sans_element(autre, e)),
    }
}

#[inline(never)]
fn changer_element(objet: &Valeur, r: &Valeur, valeur: Valeur, e: Etendue) -> Resultat<()> {
    let ancienne = match objet {
        Valeur::Liste(l) => {
            let mut l = l.0.borrow_mut();
            let place = rang_entier(r, l.len(), e)?;
            Some(std::mem::replace(&mut l[place], valeur))
        }
        Valeur::Dictionnaire(d) => {
            let c = cle(r, e)?;
            let mut d = d.0.borrow_mut();
            if d.longueur() >= ELEMENTS_MAX && d.obtenir(&c).is_none() {
                return Err(trop_d_elements(e).into());
            }
            d.inserer(c, r.clone(), valeur)
        }
        Texte(_) | Valeur::Tuple(_) | Valeur::Intervalle(_) => {
            return Err(Erreur::nouvelle(
                Genre::Type,
                format!("{} ne se modifie pas", objet.article()),
                e,
            )
            .avec_aide("une liste se modifie : convertissez avec liste(...)")
            .into())
        }
        autre => return Err(sans_element(autre, e)),
    };
    drop(ancienne);
    Ok(())
}

/// `objet[debut:fin]` ; les bornes trop grandes sont ramenées aux limites.
#[inline(never)]
fn tranche(objet: &Valeur, debut: &Valeur, fin: &Valeur, e: Etendue) -> Resultat<Valeur> {
    let bornes = |longueur: usize| -> Resultat<(usize, usize)> {
        let borne = |v: &Valeur, defaut: usize| match v {
            Rien => Ok(defaut),
            Entier(n) if *n < 0 => {
                let recul = usize::try_from(n.unsigned_abs()).unwrap_or(usize::MAX);
                Ok(longueur.saturating_sub(recul))
            }
            Entier(n) => Ok(usize::try_from(*n).unwrap_or(usize::MAX).min(longueur)),
            autre => Err(Box::new(Erreur::nouvelle(
                Genre::Type,
                format!("un rang est un entier, pas {}", autre.article()),
                e,
            ))),
        };
        let debut = borne(debut, 0)?;
        Ok((debut, borne(fin, longueur)?.max(debut)))
    };
    match objet {
        Valeur::Liste(l) => {
            let l = l.0.borrow();
            let (a, b) = bornes(l.len())?;
            Ok(Valeur::liste(l[a..b].to_vec()))
        }
        Valeur::Tuple(t) => {
            let (a, b) = bornes(t.0.len())?;
            Ok(Valeur::tuple(t.0[a..b].to_vec()))
        }
        Texte(t) => {
            let (a, b) = bornes(t.chars().count())?;
            let extrait: String = t.chars().skip(a).take(b - a).collect();
            Ok(Valeur::texte(extrait))
        }
        Valeur::Intervalle(i) => {
            let (a, b) = bornes(i.longueur())?;
            let (debut, fin) = if a == b {
                (0, 0)
            } else {
                (i.element(a), i.element(b - 1) + i.pas.signum())
            };
            let pas = i.pas;
            Ok(Valeur::Intervalle(Rc::new(Intervalle { debut, fin, pas })))
        }
        Valeur::Dictionnaire(_) => {
            Err(
                Erreur::nouvelle(Genre::Type, "un dictionnaire n'a pas de rangs", e)
                    .avec_aide("lisez une valeur par sa clé : d[\"nom\"]")
                    .into(),
            )
        }
        autre => Err(sans_element(autre, e)),
    }
}

pub(crate) fn trop_profond(e: Etendue) -> Erreur {
    Erreur::nouvelle(
        Genre::Limite,
        "ces valeurs sont imbriquées trop profondément pour être comparées",
        e,
    )
}

pub(crate) fn trop_d_elements(e: Etendue) -> Erreur {
    Erreur::nouvelle(Genre::Limite, "la collection devient trop grande", e)
        .avec_aide(format!("la limite est de {ELEMENTS_MAX} éléments"))
}

/// Ordre de deux valeurs pour `qui`, ou une erreur si elles n'en ont pas.
pub(crate) fn comparables(a: &Valeur, b: &Valeur, qui: &str, e: Etendue) -> Resultat<Ordering> {
    ordre_ou_erreur(a, b, e)?.ok_or_else(|| {
        Erreur::nouvelle(
            Genre::Type,
            format!(
                "{qui}() ne peut pas comparer {} et {}",
                a.article(),
                b.article()
            ),
            e,
        )
        .into()
    })
}

fn unaire(op: OpUnaire, valeur: Valeur, e: Etendue) -> Resultat<Valeur> {
    match (op, valeur) {
        (OpUnaire::Non, v) => Ok(Booleen(!v.est_vrai())),
        (OpUnaire::Plus, v @ (Entier(_) | Decimal(_))) => Ok(v),
        (OpUnaire::Moins, Entier(n)) => match n.checked_neg() {
            Some(n) => Ok(Entier(n)),
            None => Err(trop_grand(e).into()),
        },
        (OpUnaire::Moins, Decimal(d)) => Ok(Decimal(-d)),
        (op, v) => Err(Erreur::nouvelle(
            Genre::Type,
            format!("« {op} » attend un nombre, pas {}", v.article()),
            e,
        )
        .into()),
    }
}

pub(crate) fn binaire(op: OpBinaire, a: Valeur, b: Valeur, e: Etendue) -> Resultat<Valeur> {
    Ok(match (op, a, b) {
        (_, Entier(a), Entier(b)) => entiers(op, a, b, e)?,
        (_, Decimal(a), Decimal(b)) => decimaux(op, a, b, e)?,
        (_, Entier(a), Decimal(b)) => decimaux(op, a as f64, b, e)?,
        (_, Decimal(a), Entier(b)) => decimaux(op, a, b as f64, e)?,
        (_, a, b) => collections(op, a, b, e)?,
    })
}

/// `+` et `*` sur les textes, les listes et les tuples.
#[inline(never)]
fn collections(op: OpBinaire, a: Valeur, b: Valeur, e: Etendue) -> Result<Valeur, Erreur> {
    let reunir = |a: &[Valeur], b: &[Valeur]| {
        if a.len() + b.len() > ELEMENTS_MAX {
            return Err(trop_d_elements(e));
        }
        Ok([a, b].concat())
    };
    let repeter = |v: &[Valeur], n: i64| {
        let n = usize::try_from(n.max(0)).unwrap_or(usize::MAX);
        match v.len().checked_mul(n) {
            Some(taille) if taille <= ELEMENTS_MAX => {
                Ok(v.iter().cycle().take(taille).cloned().collect::<Vec<_>>())
            }
            _ => Err(trop_d_elements(e)),
        }
    };
    match (op, &a, &b) {
        (OpBinaire::Plus, Texte(a), Texte(b)) => {
            if a.len() + b.len() > TEXTE_MAX {
                return Err(texte_trop_long(e));
            }
            Ok(Valeur::texte([a.as_str(), b.as_str()].concat()))
        }
        (OpBinaire::Fois, Texte(t), Entier(n)) | (OpBinaire::Fois, Entier(n), Texte(t)) => {
            let n = usize::try_from((*n).max(0)).unwrap_or(usize::MAX);
            match t.len().checked_mul(n) {
                Some(0) => Ok(Valeur::texte("")),
                Some(taille) if taille <= TEXTE_MAX => Ok(Valeur::texte(t.repeat(n))),
                _ => Err(texte_trop_long(e)),
            }
        }
        (OpBinaire::Plus, Valeur::Liste(a), Valeur::Liste(b)) => {
            reunir(&a.0.borrow(), &b.0.borrow()).map(Valeur::liste)
        }
        (OpBinaire::Plus, Valeur::Tuple(a), Valeur::Tuple(b)) => {
            reunir(&a.0, &b.0).map(Valeur::tuple)
        }
        (OpBinaire::Fois, Valeur::Liste(l), Entier(n))
        | (OpBinaire::Fois, Entier(n), Valeur::Liste(l)) => {
            repeter(&l.0.borrow(), *n).map(Valeur::liste)
        }
        (OpBinaire::Fois, Valeur::Tuple(t), Entier(n))
        | (OpBinaire::Fois, Entier(n), Valeur::Tuple(t)) => repeter(&t.0, *n).map(Valeur::tuple),
        _ => {
            let erreur = Erreur::nouvelle(
                Genre::Type,
                format!(
                    "« {op} » ne s'applique pas entre {} et {}",
                    a.article(),
                    b.article()
                ),
                e,
            );
            Err(match (op, &a, &b) {
                (OpBinaire::Plus, Texte(_), _) | (OpBinaire::Plus, _, Texte(_)) => erreur
                    .avec_aide("convertissez avec texte(...), ou séparez-les : afficher(a, b)"),
                (OpBinaire::Plus, Valeur::Liste(_), _) => {
                    erreur.avec_aide("pour ajouter un élément, écrivez liste.ajouter(valeur)")
                }
                _ => erreur,
            })
        }
    }
}

pub(crate) fn texte_trop_long(e: Etendue) -> Erreur {
    Erreur::nouvelle(Genre::Limite, "le texte produit est trop long", e)
        .avec_aide("la limite est de 16 Mio")
}

fn contient(collection: &Valeur, v: &Valeur, e: Etendue) -> Resultat<bool> {
    let parmi = |valeurs: &[Valeur]| -> Resultat<bool> {
        for candidate in valeurs {
            if egal(candidate, v).map_err(|_| trop_profond(e))? {
                return Ok(true);
            }
        }
        Ok(false)
    };
    match (collection, v) {
        (Valeur::Liste(l), _) => parmi(&l.0.borrow()),
        (Valeur::Tuple(t), _) => parmi(&t.0),
        (Valeur::Dictionnaire(d), _) => Ok(d.0.borrow().obtenir(&cle(v, e)?).is_some()),
        (Valeur::Intervalle(i), _) => Ok(match Cle::depuis(v) {
            Some(Cle::Entier(n)) => i.contient(n),
            _ => false,
        }),
        (Texte(t), Texte(cherche)) => Ok(t.contains(cherche.as_str())),
        (Texte(_), _) => Err(Erreur::nouvelle(
            Genre::Type,
            format!("un texte ne contient que du texte, pas {}", v.article()),
            e,
        )
        .into()),
        _ => Err(Erreur::nouvelle(
            Genre::Type,
            format!(
                "« dans » attend une collection à droite, pas {}",
                collection.article()
            ),
            e,
        )
        .into()),
    }
}

#[inline(never)]
fn comparer(op: OpComparaison, a: &Valeur, b: &Valeur, e: Etendue) -> Resultat<bool> {
    use OpComparaison::*;
    match op {
        Egal | Different => {
            let egaux = egal(a, b).map_err(|_| trop_profond(e))?;
            return Ok(egaux == (op == Egal));
        }
        Dans => return contient(b, a, e),
        _ => {}
    }
    let Some(o) = ordre_ou_erreur(a, b, e)? else {
        return Err(Erreur::nouvelle(
            Genre::Type,
            format!("« {op} » ne compare pas {} et {}", a.article(), b.article()),
            e,
        )
        .into());
    };
    Ok(match op {
        Inferieur => o.is_lt(),
        InferieurEgal => o.is_le(),
        Superieur => o.is_gt(),
        _ => o.is_ge(),
    })
}

pub(crate) fn trop_grand(e: Etendue) -> Erreur {
    Erreur::nouvelle(Genre::Calcul, "le résultat est trop grand", e).avec_aide(format!(
        "un entier va de {} à {} ; ajoutez .0 à un nombre pour calculer en décimal",
        i64::MIN,
        i64::MAX
    ))
}

fn decimal(d: f64, e: Etendue) -> Result<Valeur, Erreur> {
    if d.is_finite() {
        Ok(Decimal(d))
    } else if d.is_nan() {
        Err(Erreur::nouvelle(
            Genre::Calcul,
            "ce calcul n'a pas de résultat réel",
            e,
        ))
    } else {
        Err(Erreur::nouvelle(
            Genre::Calcul,
            "le résultat dépasse la capacité d'un décimal",
            e,
        ))
    }
}

fn division_par_zero(e: Etendue) -> Erreur {
    Erreur::nouvelle(Genre::Calcul, "division par zéro", e)
}

fn entiers(op: OpBinaire, a: i64, b: i64, e: Etendue) -> Result<Valeur, Erreur> {
    use OpBinaire::*;
    if b == 0 && matches!(op, Divise | DiviseEntier | Reste) {
        return Err(division_par_zero(e));
    }
    let resultat = match op {
        Plus => a.checked_add(b),
        Moins => a.checked_sub(b),
        Fois => a.checked_mul(b),
        Divise => return decimal(a as f64 / b as f64, e),
        // Arrondi vers le bas, reste du signe du diviseur, comme en Python.
        DiviseEntier => a.checked_div(b).map(|q| {
            if a % b != 0 && (a < 0) != (b < 0) {
                q - 1
            } else {
                q
            }
        }),
        Reste => {
            let r = a.wrapping_rem(b);
            Some(if r != 0 && (r < 0) != (b < 0) {
                r + b
            } else {
                r
            })
        }
        Puissance if b < 0 => return decimaux(op, a as f64, b as f64, e),
        Puissance => match (a, u32::try_from(b)) {
            (0 | 1, _) => Some(if b == 0 { 1 } else { a }),
            (-1, _) => Some(if b % 2 == 0 { 1 } else { -1 }),
            (_, Ok(exposant)) => a.checked_pow(exposant),
            (_, Err(_)) => None,
        },
        Et | Ou => unreachable!("« et » et « ou » sont traités par evaluer"),
    };
    resultat.map(Entier).ok_or_else(|| trop_grand(e))
}

fn decimaux(op: OpBinaire, a: f64, b: f64, e: Etendue) -> Result<Valeur, Erreur> {
    use OpBinaire::*;
    if b == 0.0 && matches!(op, Divise | DiviseEntier | Reste)
        || op == Puissance && a == 0.0 && b < 0.0
    {
        return Err(division_par_zero(e));
    }
    let resultat = match op {
        Plus => a + b,
        Moins => a - b,
        Fois => a * b,
        Divise => a / b,
        DiviseEntier => (a / b).floor(),
        Reste => {
            let r = a % b;
            if r != 0.0 && (r < 0.0) != (b < 0.0) {
                r + b
            } else {
                r
            }
        }
        Puissance => a.powf(b),
        Et | Ou => unreachable!("« et » et « ou » sont traités par evaluer"),
    };
    decimal(resultat, e)
}
