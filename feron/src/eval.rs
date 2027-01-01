//! Exécution de l'arbre : instructions, appels et évaluation.
//!
//! Aucun programme ne peut interrompre l'interpréteur : les débordements, les
//! mélanges de types, les rangs hors limites et la récursion sans fin
//! deviennent des erreurs Feron, que `essayer` peut rattraper.

use crate::annotations::{Signature, Type};
use crate::ast::{
    Action, Adresse, Argument, Arguments, Bloc, Cible, Contrat, Definition, Essai, Expression,
    Garantie, Instruction, Morceau, Noeud, OpBinaire, OpComparaison, OpUnaire, Parametre, Place,
    Sorte, Source, Variable,
};
use crate::erreurs::{Erreur, Etendue, Genre};
use crate::internes::{equivalent, mauvais_nombre, proche, Interne, Methode, FONCTIONS_PYTHON};
use crate::modele::{garder_les_membres, membres_d_enumeration, Modele};
use crate::monde::{Module, Monde, Nommee, Pont};
use crate::objets::formule_fixe;
use crate::operations::{cle, ecrire_entier, MELANGE};
use crate::parallele::Tache;
use crate::parser::nom_affiche;
use crate::raisons::{longueur_suivie, Geste, Suivi};
pub(crate) use crate::valeurs::Resultat;
use crate::valeurs::{Case, Dico, Fonction, Intervalle, Liste, Tuple, Valeur};
use std::cell::{Cell, RefCell};
use std::rc::Rc;
use Valeur::{Booleen, Decimal, Entier, Rien, Texte};

/// Place disponible pour les appels imbriqués. L'unité est un niveau de
/// l'arbre d'une fonction ; [`crate::PILE`] est calculée pour la contenir.
#[cfg(not(target_arch = "wasm32"))]
pub(crate) const PLACE_MAX: usize = 100_000;
/// Le navigateur accorde bien moins de pile, quelle que soit la mémoire.
#[cfg(target_arch = "wasm32")]
pub(crate) const PLACE_MAX: usize = 4_000;
/// Place prise par l'appel lui-même, en plus du corps de la fonction.
pub(crate) const PLACE_APPEL: usize = 3;
/// Dans le navigateur, une formule lue par une autre et une méthode spéciale
/// comme `__texte__` passent par plus d'étages du moteur JavaScript qu'un appel
/// ordinaire : elles comptent davantage, pour que l'erreur vienne de Feron et
/// non d'une pile débordée. Ailleurs, [`crate::PILE`] suffit.
#[cfg(target_arch = "wasm32")]
const PLACE_RELAIS: usize = 17;
#[cfg(not(target_arch = "wasm32"))]
const PLACE_RELAIS: usize = 0;

/// Vrai si l'évaluateur appelle lui-même cette définition, au milieu d'une
/// lecture ou d'une opération.
fn relayee(d: &Definition) -> bool {
    d.sorte == Sorte::Formule
        || (d.nom.starts_with("__") && d.nom.ends_with("__") && &*d.nom != "__init__")
}
/// Au-delà de cette taille, en octets, le tampon des textes est rendu.
pub(crate) const TAMPON_MAX: usize = 64 * 1024;

/// Ce qui suit une instruction.
pub(crate) enum Flux {
    Suite,
    Arreter,
    Continuer,
    Retour(Valeur),
}

/// Valeurs données à une fonction.
#[derive(Default)]
pub struct Donnees {
    pub positions: Vec<Valeur>,
    pub nommes: Vec<Nommee>,
}

impl Donnees {
    pub fn simples(positions: Vec<Valeur>) -> Self {
        Self {
            positions,
            nommes: Vec::new(),
        }
    }
}

/// Ce qu'une compréhension ou une classe accumule pendant son exécution.
enum Recolte {
    Liste(Vec<Valeur>),
    Dictionnaire(Valeur),
    /// Types des attributs ; le nombre est le début des variables de la classe.
    Classe(usize, Vec<Nommee>),
}

pub struct Evaluateur {
    pub(crate) monde: Rc<Monde>,
    /// Module du code en cours.
    pub(crate) module: Rc<Module>,
    /// Règles de la classe où ce code est écrit.
    pub(crate) modele: Option<Rc<Modele>>,
    /// Variables locales de tous les appels en cours, bout à bout.
    pub(crate) locales: Vec<Option<Valeur>>,
    /// Début des variables de l'appel courant.
    pub(crate) base: usize,
    /// Variables que l'appel courant partage avec d'autres fonctions.
    pub(crate) cases: Vec<Case>,
    pub(crate) place: usize,
    /// Adresse sous laquelle il faut changer de pile ; 0 si `place` suffit.
    pub(crate) plancher: usize,
    recoltes: Vec<Recolte>,
    /// Place où s'écrivent les textes formatés, l'un dans l'autre si une de
    /// leurs valeurs en écrit un aussi.
    pub(crate) tampon: String,
    /// Place gardée d'un appel à l'autre pour les arguments d'une méthode.
    arguments: Vec<Valeur>,
    /// Erreurs traitées par les blocs `sauf` en cours.
    pub(crate) traitees: Vec<Erreur>,
    /// Places des fonctions qui ne font que des calculs.
    pub(crate) registres: Vec<i64>,
    /// Ce qu'ont laissé des appels finis, pour servir aux suivants. Chaque
    /// boîte passe telle quelle d'un appel à l'autre.
    #[allow(clippy::vec_box)]
    pub(crate) soins: Vec<Box<crate::machine::Soin>>,
    /// Histoire des valeurs, si un programme emploie `pourquoi`.
    pub(crate) suivi: Option<Box<Suivi>>,
    /// Texte du programme ou du module que cet évaluateur exécute.
    pub(crate) source: Rc<Source>,
}

/// Adresse approximative du sommet de la pile.
#[inline(never)]
pub(crate) fn sommet() -> usize {
    let repere = 0_u8;
    std::hint::black_box(std::ptr::from_ref(&repere)) as usize
}

/// Donne un endroit à une erreur venue de Python ou d'une comparaison.
pub(crate) fn situe<T>(resultat: Resultat<T>, e: Etendue) -> Resultat<T> {
    resultat.map_err(|mut erreur| {
        erreur.situer(e);
        erreur
    })
}

impl Evaluateur {
    pub fn nouveau(monde: Rc<Monde>, module: Rc<Module>) -> Self {
        let plancher = monde.pont.as_ref().map_or(0, |p| p.plancher());
        Self {
            monde,
            module,
            modele: None,
            locales: Vec::new(),
            base: 0,
            cases: Vec::new(),
            place: 0,
            plancher,
            recoltes: Vec::new(),
            tampon: String::new(),
            arguments: Vec::new(),
            traitees: Vec::new(),
            registres: Vec::new(),
            soins: Vec::new(),
            suivi: None,
            source: Rc::default(),
        }
    }

    /// Exécute un programme dont les variables ont déjà leur adresse. Renvoie
    /// la valeur de la dernière instruction si c'est une expression.
    pub fn programme(&mut self, programme: &Bloc) -> Result<Option<Valeur>, Erreur> {
        self.entrer_cadre(None);
        let resultat = self.instructions(programme);
        self.sortir_cadre();
        resultat
    }

    fn instructions(&mut self, programme: &Bloc) -> Result<Option<Valeur>, Erreur> {
        let mut derniere = None;
        for instruction in programme {
            derniere = None;
            let resultat = if let Action::Expression(e) = &instruction.action {
                self.debuter(&instruction.etendue);
                self.evaluer(e).map(|v| derniere = Some(v))
            } else {
                self.instruction(instruction).map(drop)
            };
            if let Err(erreur) = resultat {
                self.erreur_traverse(&erreur);
                return Err(*erreur);
            }
        }
        Ok(derniere)
    }

    /// Appelle une valeur depuis Python. `defaut` sert aux valeurs qui
    /// n'appartiennent à aucun module.
    pub fn rappeler(f: &Valeur, defaut: &Rc<Module>, donnees: Donnees) -> Resultat<Valeur> {
        let module = match f {
            Valeur::Fonction(f) | Valeur::Formule(f) => &f.module,
            _ => defaut,
        };
        let Some(monde) = module.monde.upgrade() else {
            return Err(Erreur::ailleurs(Genre::Interruption, "le programme est terminé").into());
        };
        // Sans ligne : c'est Python qui appelle.
        let nulle_part = Etendue::nouvelle(0, 0, 0);
        let mut evaluateur = Self::nouveau(monde, module.clone());
        if let Valeur::Fonction(f) = f {
            evaluateur.suivre(&f.definition.source);
        } else if evaluateur.monde.debogueur.is_some() {
            evaluateur.suivre_module();
        }
        match f {
            // Une fonction asynchrone est appelée ici pour exécuter son corps.
            Valeur::Fonction(f) => evaluateur.appeler_fonction(f, donnees, nulle_part),
            Valeur::Formule(f) => evaluateur.calculer(f, nulle_part),
            autre => evaluateur.appeler(autre, donnees, nulle_part),
        }
    }

    pub(crate) fn pont(&self) -> Option<Rc<dyn Pont>> {
        self.monde.pont.clone()
    }

    /// Le pont du langage qui tient la première de ces valeurs à ne pas être de
    /// Feron ; `None` si toutes en sont.
    #[inline]
    pub(crate) fn pont_de(&self, valeurs: &[&Valeur]) -> Option<Rc<dyn Pont>> {
        let mut trouve = false;
        for v in valeurs {
            match v.ailleurs() {
                Some(Valeur::Externe(x)) => match x.0.pont() {
                    Some(pont) => return Some(pont),
                    None => trouve = true,
                },
                Some(_) => trouve = true,
                None => {}
            }
        }
        self.pont().filter(|_| trouve)
    }

    /// Le pont, ou une erreur si le programme s'exécute sans Python.
    pub(crate) fn pont_requis(&self, quoi: &str, e: Etendue) -> Resultat<Rc<dyn Pont>> {
        self.pont().ok_or_else(|| {
            if self.monde.isole {
                return refus_isole(quoi, e);
            }
            Erreur::nouvelle(Genre::Import, format!("{quoi} a besoin de Python"), e)
                .avec_aide("tapez « feron python » pour savoir comment l'installer")
                .into()
        })
    }

    /// À appeler à chaque tour de boucle et à chaque appel.
    #[inline]
    pub(crate) fn tour(&mut self, e: Etendue) -> Resultat<()> {
        let mut reste = self.monde.tours.get();
        if reste & 1023 == 0 {
            reste = self.souffler(reste, e)?;
        }
        self.monde.tours.set(reste.wrapping_sub(1));
        Ok(())
    }

    /// Comme `nombre` appels de [`Evaluateur::tour`].
    pub(crate) fn tours(&mut self, mut nombre: usize, e: Etendue) -> Resultat<()> {
        while nombre > 0 {
            let reste = self.monde.tours.get();
            let libres = (reste & 1023).min(nombre as u64);
            if libres == 0 {
                self.tour(e)?;
                nombre -= 1;
            } else {
                self.monde.tours.set(reste - libres);
                nombre -= libres as usize;
            }
        }
        Ok(())
    }

    #[inline(never)]
    fn souffler(&mut self, tours: u64, e: Etendue) -> Resultat<u64> {
        let reste = match self.monde.memoire {
            Some(_) => self.monde.reserve.get(),
            None => tours,
        };
        if self.monde.tache.as_ref().is_some_and(Tache::annulee) {
            // Une autre tâche a échoué : celle-ci ne sert plus.
            return Err(Erreur::nouvelle(Genre::Interruption, "la tâche est annulée", e).into());
        }
        if reste == 0 {
            return Err(Erreur::nouvelle(
                Genre::Interruption,
                "le programme a été arrêté : il dure trop longtemps",
                e,
            )
            .avec_aide("vérifiez que chaque boucle finit par s'arrêter")
            .into());
        }
        if let Some(borne) = self.monde.memoire {
            if (borne.prise)() > borne.limite {
                self.monde.ramasser();
            }
            if (borne.prise)() > borne.limite {
                let limite = borne.limite / (1024 * 1024);
                return Err(Erreur::nouvelle(
                    Genre::Interruption,
                    format!("le programme a été arrêté : il emploie plus de {limite} Mio"),
                    e,
                )
                .avec_aide("gardez moins de valeurs à la fois, ou augmentez --mémoire")
                .into());
            }
            self.monde.reserve.set(reste - 1);
        }
        if self.monde.suspects.borrow().nombreux() {
            self.monde.menage();
        }
        if let Some(pont) = self.pont() {
            situe(pont.respirer(), e)?;
        }
        // Un de plus : `tour` le retire aussitôt.
        Ok(self.monde.memoire.map_or(reste, |_| 1))
    }

    pub(crate) fn bloc(&mut self, instructions: &Bloc) -> Resultat<Flux> {
        for instruction in instructions {
            match self.instruction(instruction) {
                Ok(Flux::Suite) => {}
                Err(erreur) => {
                    if self.suivi.is_some() {
                        self.erreur_traverse(&erreur);
                    }
                    return Err(erreur);
                }
                autre => return autre,
            }
        }
        Ok(Flux::Suite)
    }

    pub(crate) fn instruction(&mut self, i: &Instruction) -> Resultat<Flux> {
        self.debuter(&i.etendue);
        match &i.action {
            Action::Expression(e) => {
                self.evaluer(e)?;
            }
            Action::Affectation(cible, e) => {
                let valeur = self.evaluer(e)?;
                if self.suivi.is_some() {
                    self.noter_ecrite(e);
                }
                self.affecter(cible, valeur, i.etendue)?;
            }
            Action::Modifier(cible, op, e) => self.modifier(cible, *op, e, i.etendue)?,
            Action::Si(branches, sinon) => {
                for (condition, corps) in branches {
                    if self.condition(condition)? {
                        return self.selon(condition, true, corps);
                    }
                }
                if let (Some(corps), Some((condition, _))) = (sinon, branches.last()) {
                    return self.selon(condition, false, corps);
                }
            }
            Action::TantQue(condition, corps) => {
                if let Some(resultat) = self.boucle(i) {
                    return resultat;
                }
                while self.condition(condition)? {
                    self.tour(i.etendue)?;
                    let flux = self.selon(condition, true, corps)?;
                    // La condition se relit avant chaque tour.
                    self.debuter(&i.etendue);
                    match flux {
                        Flux::Suite | Flux::Continuer => {}
                        Flux::Arreter => break,
                        retour => return Ok(retour),
                    }
                }
            }
            Action::Pour(cible, e, corps) => {
                return match self.boucle(i) {
                    Some(resultat) => resultat,
                    None => self.pour(cible, e, corps, i.etendue),
                }
            }
            Action::Arreter => return Ok(Flux::Arreter),
            Action::Continuer => return Ok(Flux::Continuer),
            Action::Retourner(None) => {
                self.noter_retour(false);
                return Ok(Flux::Retour(Rien));
            }
            Action::Retourner(Some(e)) => {
                let valeur = self.evaluer(e)?;
                if self.suivi.is_some() {
                    self.noter_retour(true);
                }
                return Ok(Flux::Retour(valeur));
            }
            Action::Pourquoi(e, facon, None) => self.pourquoi(e, *facon, i.etendue)?,
            Action::Pourquoi(e, facon, Some(variable)) => {
                let reponse = self.reponse(e, *facon, i.etendue)?;
                self.donner(variable, reponse, i.etendue)?;
            }
            Action::Justifier(corps, justification) => {
                let motif = self.motiver(justification)?;
                self.annoncer_motif(motif);
                let resultat = self.bloc(corps);
                self.oublier_motif();
                return resultat;
            }
            Action::Essayer(essai) => return self.essayer(essai, i.etendue),
            Action::Avec(ressources, corps) => return self.avec(ressources, corps),
            Action::Recolter(a, b) => self.recolter(a, b.as_ref())?,
            Action::Exiger(c) => self.exiger(c)?,
            Action::Emprunter(variables) => self.emprunter(variables, i.etendue)?,
            Action::Garantir(g) => return self.garantir(g, i.etendue),
            Action::Choix(c) => return self.bloc(&c.corps),
            Action::SansCas(sujet) => return Err(self.sans_cas(sujet)),
            autre => self.definir(autre, i.etendue)?,
        }
        Ok(Flux::Suite)
    }

    #[inline(never)]
    fn garantir(&mut self, g: &Garantie, e: Etendue) -> Resultat<Flux> {
        let flux = self.bloc(&g.corps)?;
        if self.monde.contrats {
            let valeur = match &flux {
                Flux::Retour(v) => v.clone(),
                _ => Rien,
            };
            self.donner(&g.resultat, valeur, e)?;
            for contrat in &g.contrats {
                self.exiger(contrat)?;
            }
        }
        Ok(flux)
    }

    /// Aucun cas ne convient, et le programme n'a pas dit quoi faire.
    #[cold]
    #[inline(never)]
    fn sans_cas(&mut self, sujet: &Expression) -> Box<Erreur> {
        let valeur = match self
            .evaluer(sujet)
            .and_then(|v| Ok(self.representation(&v)?))
        {
            Ok(texte) => texte,
            Err(erreur) => return erreur,
        };
        let court: String = valeur.chars().take(60).collect();
        let suite = if court.len() < valeur.len() {
            "..."
        } else {
            ""
        };
        Erreur::nouvelle(
            Genre::Valeur,
            format!("aucun cas de « selon » ne convient à {court}{suite}"),
            sujet.etendue,
        )
        .avec_aide("ajoutez ce cas, ou « sinon: » pour tous les autres")
        .into()
    }

    fn exiger(&mut self, c: &Contrat) -> Resultat<()> {
        if !self.monde.contrats || self.condition(&c.condition)? {
            return Ok(());
        }
        let message = match &c.message {
            Some(m) => {
                let v = self.evaluer(m)?;
                self.en_texte(&v, m.etendue)?
            }
            None => match (&*c.fonction, c.garantie) {
                ("", _) => "cette condition n'est pas remplie".into(),
                (nom, false) => format!("{nom}() exige une condition qui n'est pas remplie"),
                (nom, true) => format!("{nom}() ne tient pas sa garantie"),
            },
        };
        let mut noms = Vec::new();
        c.condition.variables(&mut noms);
        let mut valeurs = Vec::new();
        for variable in noms {
            let Ok(v) = self.lire(variable, c.condition.etendue) else {
                continue;
            };
            let simple = !matches!(
                v,
                Valeur::Interne(_) | Valeur::Fonction(_) | Valeur::Classe(_) | Valeur::Module(_)
            );
            if simple && valeurs.len() < 4 {
                // Écrire une grande collection en entier coûterait plus que le
                // reste du bloc, pour n'en montrer que le début.
                if v.nombre_d_elements().is_some_and(|n| n > 60) {
                    let resume = crate::raisons::resumer(&v, false);
                    valeurs.push(format!("{} = {resume}", variable.nom));
                    continue;
                }
                let Ok(texte) = self.representation(&v) else {
                    continue;
                };
                let court: String = texte.chars().take(60).collect();
                let suite = if court.len() < texte.len() { "..." } else { "" };
                valeurs.push(format!("{} = {court}{suite}", variable.nom));
            }
        }
        let mut erreur = Erreur::nouvelle(Genre::Contrat, message, c.condition.etendue);
        if !valeurs.is_empty() {
            erreur = erreur.avec_aide(format!("ici, {}", valeurs.join(", ")));
        }
        Err(erreur.into())
    }

    /// Exécute un bloc choisi par une condition.
    #[inline]
    fn selon(&mut self, condition: &Expression, vraie: bool, corps: &Bloc) -> Resultat<Flux> {
        if self.suivi.is_none() {
            return self.bloc(corps);
        }
        self.bloc_suivi(condition, vraie, corps)
    }

    #[cold]
    #[inline(never)]
    fn bloc_suivi(&mut self, condition: &Expression, vraie: bool, corps: &Bloc) -> Resultat<Flux> {
        let avant = self.conditions();
        self.entrer_condition(condition, vraie);
        let resultat = self.bloc(corps);
        self.sortir_condition(avant);
        resultat
    }

    /// Les instructions qui définissent un nom.
    #[inline(never)]
    fn definir(&mut self, action: &Action, e: Etendue) -> Resultat<()> {
        match action {
            Action::Annotation(variable, annotation, valeur) => {
                if let Some(valeur) = valeur {
                    let ecrite = valeur;
                    let valeur = self.evaluer(ecrite)?;
                    self.noter_ecrite(ecrite);
                    if self.monde.types {
                        let nomme = |t: &Type| format!("« {} » est annoncé {t}", variable.nom);
                        Type::lire(annotation).exiger(&valeur, nomme, ecrite.etendue)?;
                    }
                    self.donner(variable, valeur, e)?;
                }
                // Le type d'un attribut sert à des bibliothèques Python ;
                // celui d'une variable ordinaire n'est là que pour le lecteur.
                let base = self.base;
                if self.monde.pont.is_some()
                    && matches!(self.recoltes.last(), Some(Recolte::Classe(b, _)) if *b == base)
                {
                    let annotation = self.evaluer_type(annotation)?;
                    if let Some(Recolte::Classe(_, types)) = self.recoltes.last_mut() {
                        types.push((variable.nom.clone(), annotation));
                    }
                }
            }
            Action::Supprimer(cibles) => {
                for cible in cibles {
                    self.supprimer(cible, e)?;
                }
            }
            Action::Fonction(variable, definition) => {
                let fonction = self.creer_fonction(definition)?;
                let fonction = self.decorer(&definition.decorateurs, fonction)?;
                self.donner(variable, fonction, e)?;
            }
            Action::Toujours(variable, definition) => {
                if let Valeur::Fonction(f) = self.creer_fonction(definition)? {
                    self.ranger(variable, Valeur::Formule(f));
                }
            }
            Action::Classe(variable, d) => {
                let donnees = self.donnees(&d.bases)?;
                let modele = Modele::preparer(d, &donnees, &self.module, e)?;
                let en_place = self.classe_en_place(&variable.nom, modele.as_ref(), &donnees);
                let modele = match &en_place {
                    Some(c) => c.modele.clone(),
                    None => modele,
                };
                let autour = std::mem::replace(&mut self.modele, modele.clone());
                let corps = self.corps_de_classe(&d.definition, e);
                self.modele = autour;
                let (membres, annotations) = corps?;
                let classe = self.creer_classe(
                    &d.definition.nom,
                    donnees,
                    (membres, annotations),
                    modele,
                    e,
                )?;
                let classe = match (en_place, classe) {
                    // Les objets existants suivent leur classe.
                    (Some(place), Valeur::Classe(neuve)) => {
                        self.monde.surveillance.tout_oublier();
                        place.membres.swap(&neuve.membres);
                        garder_les_membres(&place, &neuve);
                        Valeur::Classe(place)
                    }
                    (_, classe) => classe,
                };
                self.ranger(&d.secrete, classe.clone());
                let classe = self.decorer(&d.definition.decorateurs, classe)?;
                self.donner(variable, classe, e)?;
            }
            Action::Importer(modules) => {
                for m in modules {
                    let module = self.importer(&m.module, m.renomme, m.etendue)?;
                    self.suivre_module();
                    self.donner(&m.variable, module, m.etendue)?;
                }
            }
            Action::Depuis(module, noms) => {
                for (nom, variable) in noms {
                    let valeur = self.importer_depuis(module, nom, e)?;
                    self.suivre_module();
                    match valeur {
                        // Importer une formule la remplace par une formule.
                        Valeur::Formule(_) => self.ranger(variable, valeur),
                        _ => self.donner(variable, valeur, e)?,
                    }
                }
            }
            _ => unreachable!("les autres actions sont traitées par instruction"),
        }
        Ok(())
    }

    fn condition(&mut self, e: &Expression) -> Resultat<bool> {
        let valeur = self.evaluer(e)?;
        match valeur.est_vrai() {
            Some(vrai) => Ok(vrai),
            None => self.vrai(&valeur, e.etendue),
        }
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
        let mut parcours = self.parcours(valeur, "pour", e.etendue)?;
        let liens = self.lectures();
        let mut numero = 0;
        while let Some(element) = parcours.suivant(e.etendue)? {
            self.tour(etendue)?;
            numero += 1;
            if self.suivi.is_some() {
                self.noter_tour(&liens, numero, etendue);
            }
            self.affecter(cible, element, etendue)?;
            self.fin_imposee();
            match self.bloc(corps)? {
                Flux::Suite | Flux::Continuer => {}
                Flux::Arreter => break,
                retour => return Ok(retour),
            }
        }
        Ok(Flux::Suite)
    }

    #[inline(never)]
    fn essayer(&mut self, essai: &Essai, e: Etendue) -> Resultat<Flux> {
        let taille = self.locales.len();
        let conditions = self.conditions();
        let surveille = !essai.saufs.is_empty();
        if surveille {
            self.compter_essai(true);
        }
        let corps = self.corps_d_essai(essai, e);
        if surveille {
            self.compter_essai(false);
        }
        let arrete = |e: &Erreur| matches!(e.genre, Genre::Interruption | Genre::Sortie);
        let resultat = match corps {
            // Une sortie fermée ou un arrêt demandé de l'extérieur doivent
            // terminer le programme.
            Err(erreur) if !arrete(&erreur) => {
                self.locales.truncate(taille);
                self.sortir_condition(conditions);
                self.rattraper(essai, erreur, e)
            }
            autre => autre,
        };
        if let Some(corps) = &essai.finalement {
            let arrete = resultat.as_ref().is_err_and(|e| arrete(e));
            self.locales.truncate(taille);
            match self.bloc(corps)? {
                Flux::Suite => {}
                // Un retour ne retient pas un programme qui s'arrête.
                autre if !arrete => return Ok(autre),
                _ => {}
            }
        }
        resultat
    }

    fn corps_d_essai(&mut self, essai: &Essai, e: Etendue) -> Resultat<Flux> {
        if essai.atomique {
            self.tout_ou_rien(&essai.corps, e)
        } else {
            self.bloc(&essai.corps)
        }
    }

    pub(crate) fn rattraper(
        &mut self,
        essai: &Essai,
        erreur: Box<Erreur>,
        e: Etendue,
    ) -> Resultat<Flux> {
        for sauf in &essai.saufs {
            if let Some(types) = &sauf.types {
                let valeur = self.evaluer(types)?;
                if !self.correspond(&erreur, &valeur, types.etendue)? {
                    continue;
                }
            }
            if let Some(variable) = &sauf.nom {
                // L'objet donné à échouer(), sinon un objet qui porte le message.
                let valeur = match &erreur.exception {
                    Some(exception) => exception.valeur.clone(),
                    None => self.monde.erreur_en_objet(&erreur),
                };
                self.noter_echec(erreur.source(), erreur.etendue);
                self.donner(variable, valeur, e)?;
                self.fin_imposee();
            }
            self.erreur_rattrapee();
            self.traitees.push(*erreur);
            let resultat = self.bloc(&sauf.corps);
            self.traitees.pop();
            return situe(resultat, e);
        }
        Err(erreur)
    }

    #[inline(never)]
    fn avec(&mut self, ressources: &[(Expression, Option<Cible>)], corps: &Bloc) -> Resultat<Flux> {
        let Some(((ressource, cible), suite)) = ressources.split_first() else {
            return self.bloc(corps);
        };
        let e = ressource.etendue;
        let ressource = self.evaluer(ressource)?;
        let ouverte = self.entrer(&ressource, e)?;
        let taille = self.locales.len();
        let resultat = match cible {
            Some(cible) => self.affecter(cible, ouverte, e),
            None => Ok(()),
        }
        .and_then(|()| self.avec(suite, corps));
        self.locales.truncate(taille);
        let absorbee = self.sortir(&ressource, resultat.as_ref().err().map(|e| &**e), e)?;
        match resultat {
            Err(_) if absorbee => Ok(Flux::Suite),
            autre => autre,
        }
    }

    fn recolter(&mut self, a: &Expression, b: Option<&Expression>) -> Resultat<()> {
        let premiere = self.evaluer(a)?;
        let Some(b) = b else {
            return self.recolter_valeur(premiere, a.etendue);
        };
        let valeur = self.evaluer(b)?;
        if let Some(Recolte::Dictionnaire(d)) = self.recoltes.last() {
            let d = d.clone();
            self.changer_element(&d, &premiere, valeur, a.etendue)?;
        }
        Ok(())
    }

    /// Ajoute une valeur à la liste que la compréhension construit.
    pub(crate) fn recolter_valeur(&mut self, valeur: Valeur, e: Etendue) -> Resultat<()> {
        if let Some(Recolte::Liste(valeurs)) = self.recoltes.last_mut() {
            valeurs.push(valeur);
            if valeurs.len() > crate::valeurs::ELEMENTS_MAX {
                return Err(crate::operations::trop_d_elements(e).into());
            }
        }
        Ok(())
    }

    fn decorer(&mut self, decorateurs: &[Expression], mut valeur: Valeur) -> Resultat<Valeur> {
        // Le décorateur le plus proche s'applique en premier.
        let mut fonctions = Vec::with_capacity(decorateurs.len());
        for d in decorateurs {
            fonctions.push((self.evaluer(d)?, d.etendue));
        }
        for (decorateur, e) in fonctions.into_iter().rev() {
            valeur = self.appeler(&decorateur, Donnees::simples(vec![valeur]), e)?;
        }
        Ok(valeur)
    }

    #[inline(never)]
    fn creer_fonction(&mut self, definition: &Rc<Definition>) -> Resultat<Valeur> {
        let captures = definition
            .captures
            .iter()
            .map(|case| self.cases[*case].clone())
            .collect();
        let mut defauts = Vec::new();
        if !definition.simple {
            for parametre in &definition.parametres {
                defauts.push(match &parametre.defaut {
                    Some(e) => Some(self.evaluer(e)?),
                    None => None,
                });
            }
        }
        if let Some(justification) = &definition.justification {
            let motif = self.motiver(justification)?;
            self.retenir_motif(definition, motif);
        }
        // Des bibliothèques Python lisent les types ; Feron s'en passe.
        let mut annotations = Vec::new();
        if self.monde.pont.is_some() {
            for parametre in &definition.parametres {
                if let Some(e) = &parametre.annotation {
                    annotations.push((parametre.nom.clone(), self.evaluer_type(e)?));
                }
            }
            if let Some(e) = &definition.retour {
                annotations.push(("return".into(), self.evaluer_type(e)?));
            }
        }
        Ok(Valeur::Fonction(Rc::new(Fonction {
            definition: definition.clone(),
            captures,
            defauts,
            annotations,
            module: self.module.clone(),
            modele: self.modele.clone(),
            jumelle: RefCell::default(),
            memoire: Default::default(),
        })))
    }

    /// Exécute le corps d'une classe et renvoie ses membres.
    fn corps_de_classe(
        &mut self,
        d: &Rc<Definition>,
        e: Etendue,
    ) -> Resultat<(Vec<Nommee>, Vec<Nommee>)> {
        let fonction = Fonction {
            definition: d.clone(),
            captures: d.captures.iter().map(|c| self.cases[*c].clone()).collect(),
            defauts: Vec::new(),
            annotations: Vec::new(),
            module: self.module.clone(),
            modele: self.modele.clone(),
            jumelle: RefCell::default(),
            memoire: Default::default(),
        };
        let base = self.locales.len();
        self.recoltes.push(Recolte::Classe(base, Vec::new()));
        let mut membres = Vec::new();
        if let Some(texte) = d.documentation() {
            membres.push(("__doc__".into(), Texte(texte.clone())));
        }
        let resultat = self.executer_corps(&fonction, base, e, |ev| {
            for (nom, valeur) in d.locales.iter().zip(&mut ev.locales[base..]) {
                if let Some(valeur) = valeur.take() {
                    membres.push((nom.clone(), valeur));
                }
            }
        });
        let annotations = match self.recoltes.pop() {
            Some(Recolte::Classe(_, annotations)) => annotations,
            _ => Vec::new(),
        };
        resultat?;
        Ok((membres, annotations))
    }

    #[inline(never)]
    fn comprehension(
        &mut self,
        source: &Expression,
        d: &Rc<Definition>,
        e: Etendue,
    ) -> Resultat<Valeur> {
        let source = self.evaluer(source)?;
        let Valeur::Fonction(fonction) = self.creer_fonction(d)? else {
            return Ok(Rien);
        };
        let recolte = match d.sorte {
            Sorte::Comprehension { dictionnaire: true } => {
                Recolte::Dictionnaire(Valeur::dictionnaire(Dico::default()))
            }
            _ => Recolte::Liste(Vec::new()),
        };
        self.recoltes.push(recolte);
        let base = self.locales.len();
        self.locales.push(Some(source));
        let resultat = self.executer_fonction(&fonction, base, e);
        let recolte = self.recoltes.pop();
        resultat?;
        Ok(match recolte {
            Some(Recolte::Liste(valeurs)) => Valeur::liste(valeurs),
            Some(Recolte::Dictionnaire(d)) => d,
            _ => Rien,
        })
    }

    /// Valeurs successives d'une collection.
    pub(crate) fn parcours(&mut self, v: Valeur, qui: &str, e: Etendue) -> Resultat<Parcours> {
        if let Some(membres) = membres_d_enumeration(&v) {
            return Ok(Parcours::Liste(membres, 0, self.pont()));
        }
        if let (Some(x), Some(pont)) = (v.ailleurs(), self.pont_de(&[&v])) {
            let iterateur = situe(pont.iterer(x), e)?;
            return Ok(Parcours::Externe(pont, iterateur));
        }
        Ok(match v {
            Valeur::Liste(l) => Parcours::Liste(l, 0, self.pont()),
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
            Valeur::Objet(ref o) if o.classe.membre("__iter__").is_some() => {
                let suite = self.methode_de(&v, "__iter__", Donnees::default(), e)?;
                if let (Valeur::Objet(s), false) = (&suite, suite.est_ailleurs()) {
                    // Un parcours fait à la main, avec __suivant__, suit les
                    // règles de Python.
                    if let (Some(pont), Some(_)) = (self.pont(), s.classe.membre("__next__")) {
                        let iterateur = situe(pont.iterer(&suite), e)?;
                        return Ok(Parcours::Externe(pont, iterateur));
                    }
                    // Un objet qui en renvoie un autre pourrait tourner sans fin.
                    return Err(Erreur::nouvelle(
                        Genre::Type,
                        "__parcourir__() doit renvoyer une collection",
                        e,
                    )
                    .into());
                }
                return self.parcours(suite, qui, e);
            }
            autre => {
                let quoi = if qui == "pour" {
                    format!("« pour » ne parcourt pas {}", autre.article())
                } else {
                    format!("{qui}() attend une collection, pas {}", autre.article())
                };
                let erreur = Erreur::nouvelle(Genre::Type, quoi, e);
                return Err(
                    if qui == "pour" && matches!(autre, Entier(_) | Valeur::Grand(_)) {
                        erreur.avec_aide("pour compter, écrivez : pour i dans intervalle(10):")
                    } else {
                        erreur
                    }
                    .into(),
                );
            }
        })
    }

    pub(crate) fn ranger(&mut self, variable: &Variable, valeur: Valeur) {
        let ancienne = self.remplacer(variable, Some(valeur));
        drop(ancienne);
    }

    /// Comme [`Evaluateur::ranger`], sauf qu'une variable `toujours` refuse
    /// une autre valeur.
    #[inline]
    pub(crate) fn donner(
        &mut self,
        variable: &Variable,
        valeur: Valeur,
        e: Etendue,
    ) -> Resultat<()> {
        let ancienne = self.remplacer(variable, Some(valeur));
        if let Some(Valeur::Formule(_)) = &ancienne {
            self.remplacer(variable, ancienne);
            return Err(formule_fixe(&variable.nom, e));
        }
        Ok(())
    }

    /// Remet une valeur à sa place, sans rien noter d'autre.
    pub(crate) fn remettre(&mut self, variable: &Variable, valeur: Option<Valeur>) {
        self.remplacer(variable, valeur);
    }

    /// Renvoie l'ancienne valeur, à libérer une fois la place rendue.
    #[inline]
    fn remplacer(&mut self, variable: &Variable, valeur: Option<Valeur>) -> Option<Valeur> {
        if self.suivi.is_some() {
            let suivie = valeur.as_ref().is_some_and(|v| !v.est_definition());
            self.noter_ecriture(variable, suivie);
        }
        // L'ancienne valeur est libérée une fois la place rendue : sa
        // disparition peut exécuter du code Python.
        match variable.adresse {
            Adresse::Locale(rang) => std::mem::replace(&mut self.locales[self.base + rang], valeur),
            Adresse::Partagee(rang) => self.cases[rang].replace(valeur),
            Adresse::Globale(rang) => {
                let mut globales = self.module.globales.borrow_mut();
                std::mem::replace(&mut globales.valeurs[rang], valeur)
            }
            Adresse::Inconnue => unreachable!("la portée donne une adresse à chaque variable"),
        }
    }

    /// `modifie x` : la variable existe autour de la fonction. Si un bloc
    /// `tout ou rien` est ouvert, sa valeur est gardée maintenant.
    #[inline(never)]
    fn emprunter(&mut self, variables: &[Variable], e: Etendue) -> Resultat<()> {
        for variable in variables {
            self.lire(variable, e)?;
            let nom = &variable.nom;
            if matches!(variable.adresse, Adresse::Globale(_))
                && self.module.globales.borrow().propre(nom).is_none()
            {
                return Err(Erreur::nouvelle(
                    Genre::Nom,
                    format!("« {nom} » est fourni par Feron et ne se modifie pas"),
                    e,
                )
                .avec_aide("choisissez un autre nom pour votre variable")
                .into());
            }
            self.monde.emprunts.set(true);
            self.garder_variable(variable, e)?;
        }
        Ok(())
    }

    pub(crate) fn lire(&self, variable: &Variable, e: Etendue) -> Resultat<Valeur> {
        let valeur = match variable.adresse {
            Adresse::Locale(rang) => self.locales[self.base + rang].clone(),
            Adresse::Partagee(rang) => self.cases[rang].borrow().clone(),
            Adresse::Globale(rang) => self.module.globales.borrow().valeurs[rang].clone(),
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
        let globales = self.module.globales.borrow();
        if !matches!(variable.adresse, Adresse::Globale(_) | Adresse::Inconnue) {
            let erreur = Erreur::nouvelle(
                Genre::Nom,
                format!("« {nom} » n'a pas encore de valeur à cet endroit"),
                e,
            );
            return Box::new(if globales.est_definie(nom) {
                erreur.avec_aide(format!(
                    "« {nom} » reçoit une valeur dans la fonction, elle y est donc locale ; \
                     passez-la en paramètre"
                ))
            } else {
                erreur.avec_aide("donnez-lui une valeur avant de l'utiliser")
            });
        }
        if let Some(erreur) = self.reste_au_programme(&self.module, nom, e) {
            return erreur;
        }
        Box::new(nom_inconnu(nom, globales.noms(), e))
    }

    pub(crate) fn affecter(&mut self, cible: &Cible, valeur: Valeur, e: Etendue) -> Resultat<()> {
        match cible {
            Cible::Nom(variable) => self.donner(variable, valeur, e),
            Cible::Element(ou, rang) => {
                let e = rang.etendue;
                let marque = self.marque();
                let objet = self.evaluer(ou)?;
                self.oublier(marque);
                let rang = self.evaluer(rang)?;
                self.changer_element(&objet, &rang, valeur, e)?;
                self.noter_element_ecrit(ou, &objet, &rang);
                Ok(())
            }
            Cible::Attribut(ou, nom, e) => {
                let marque = self.marque();
                let objet = self.evaluer(ou)?;
                self.oublier(marque);
                self.changer_attribut(&objet, nom, Some(valeur), *e)?;
                self.noter_attribut_ecrit(ou, &objet, nom);
                Ok(())
            }
            Cible::Plusieurs(cibles, e) => self.repartir(cibles, valeur, *e),
            Cible::Reste(cible) => self.affecter(cible, valeur, e),
        }
    }

    #[inline(never)]
    fn supprimer(&mut self, cible: &Cible, e: Etendue) -> Resultat<()> {
        match cible {
            Cible::Nom(variable) => {
                self.lire(variable, e)?;
                let ancienne = self.remplacer(variable, None);
                drop(ancienne);
            }
            Cible::Element(objet, rang) => {
                let e = rang.etendue;
                let objet = self.evaluer(objet)?;
                let rang = self.evaluer(rang)?;
                let rangs = self.retirer_element(&objet, &rang, e)?;
                self.noter_retrait(&objet, &rang, rangs);
            }
            Cible::Attribut(objet, nom, e) => {
                let objet = self.evaluer(objet)?;
                self.changer_attribut(&objet, nom, None, *e)?;
                self.noter_retrait(&objet, &Valeur::texte(&**nom), 0..0);
            }
            Cible::Plusieurs(cibles, e) => {
                for cible in cibles {
                    self.supprimer(cible, *e)?;
                }
            }
            Cible::Reste(cible) => self.supprimer(cible, e)?,
        }
        Ok(())
    }

    /// `x += 1` ; l'objet et le rang ne sont évalués qu'une fois.
    #[inline(never)]
    fn modifier(
        &mut self,
        cible: &Cible,
        op: OpBinaire,
        valeur: &Expression,
        e: Etendue,
    ) -> Resultat<()> {
        match cible {
            Cible::Nom(variable) => {
                let avant = self.lire(variable, e)?;
                if let Valeur::Formule(_) = avant {
                    return Err(formule_fixe(&variable.nom, e));
                }
                if self.suivi.is_some() {
                    self.noter_lecture(variable, &avant);
                }
                let droite = self.evaluer(valeur)?;
                let longueur = longueur_suivie(&avant);
                let apres = self.binaire_en_place(op, avant, droite, e)?;
                if let (true, Some(longueur)) = (self.suivi.is_some(), longueur) {
                    self.noter_changement(&apres, Geste::Suite(longueur));
                    self.ranger_la_meme(variable, apres);
                    return Ok(());
                }
                self.ranger(variable, apres);
                Ok(())
            }
            Cible::Element(ou, rang) => {
                let debut = self.marque();
                let objet = self.evaluer(ou)?;
                let apres = self.marque();
                let r = self.evaluer(rang)?;
                self.oublier_retour();
                let avant = self.element(&objet, &r, rang.etendue)?;
                if self.suivi.is_some() {
                    self.noter_element(ou, (&objet, &r, &avant), (debut, apres));
                }
                let droite = self.evaluer(valeur)?;
                if !self.modifier_element((&objet, &r), op, (avant, droite), (e, rang.etendue))? {
                    self.noter_element_ecrit(ou, &objet, &r);
                }
                Ok(())
            }
            Cible::Attribut(ou, nom, place) => {
                let debut = self.marque();
                let objet = self.evaluer(ou)?;
                self.oublier_retour();
                let avant = self.attribut(&objet, nom, *place)?;
                if self.suivi.is_some() {
                    self.noter_attribut(ou, nom, (&objet, &avant), debut);
                }
                let droite = self.evaluer(valeur)?;
                if !self.modifier_attribut((&objet, nom), op, (avant, droite), (e, *place))? {
                    self.noter_attribut_ecrit(ou, &objet, nom);
                }
                Ok(())
            }
            // Le parser refuse déjà `*a += 1`.
            Cible::Reste(cible) => self.modifier(cible, op, valeur, e),
            Cible::Plusieurs(_, place) => Err(Erreur::nouvelle(
                Genre::Type,
                format!("« {op}= » modifie une seule variable à la fois"),
                *place,
            )
            .into()),
        }
    }

    /// La fin de `objet[rang] += droite` ; `avant` est la valeur qu'avait
    /// l'élément. Vrai si une liste s'est agrandie sur place.
    pub(crate) fn modifier_element(
        &mut self,
        (objet, rang): (&Valeur, &Valeur),
        op: OpBinaire,
        (avant, droite): (Valeur, Valeur),
        (e, e_rang): (Etendue, Etendue),
    ) -> Resultat<bool> {
        let liste = longueur_suivie(&avant).map(|n| (avant.clone(), n));
        let apres = self.binaire_en_place(op, avant, droite, e)?;
        let change = self.changer_element(objet, rang, apres.clone(), e_rang);
        self.agrandie(liste, &apres, change)
    }

    /// La fin de `objet.nom += droite`, de même.
    pub(crate) fn modifier_attribut(
        &mut self,
        (objet, nom): (&Valeur, &Rc<str>),
        op: OpBinaire,
        (avant, droite): (Valeur, Valeur),
        (e, e_nom): (Etendue, Etendue),
    ) -> Resultat<bool> {
        let liste = longueur_suivie(&avant).map(|n| (avant.clone(), n));
        let apres = self.binaire_en_place(op, avant, droite, e)?;
        let change = self.changer_attribut(objet, nom, Some(apres.clone()), e_nom);
        self.agrandie(liste, &apres, change)
    }

    /// Après `l += [...]` dans un élément ou un attribut : si celui-ci a refusé
    /// la valeur, la liste reprend sa longueur. Vrai si la même liste s'est
    /// agrandie.
    fn agrandie(
        &mut self,
        avant: Option<(Valeur, usize)>,
        apres: &Valeur,
        change: Resultat<()>,
    ) -> Resultat<bool> {
        if let (Some((Valeur::Liste(a), n)), Valeur::Liste(b)) = (&avant, apres) {
            if Rc::ptr_eq(a, b) {
                match change {
                    Ok(()) => self.noter_changement(apres, Geste::Suite(*n)),
                    Err(refus) => {
                        self.monde.surveillance.prevenir(Rc::as_ptr(a).cast());
                        a.0.borrow_mut().truncate(*n);
                        return Err(refus);
                    }
                }
                return Ok(true);
            }
        }
        change.map(|()| false)
    }

    /// `a, b = valeur`
    #[inline(never)]
    fn repartir(&mut self, cibles: &[Cible], valeur: Valeur, e: Etendue) -> Resultat<()> {
        if !valeur.est_ailleurs()
            && !matches!(
                valeur,
                Valeur::Liste(_) | Valeur::Tuple(_) | Valeur::Intervalle(_)
            )
        {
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
        let mut parcours = self.parcours(valeur, "pour", e)?;
        if let Some(rang) = cibles.iter().position(|c| matches!(c, Cible::Reste(_))) {
            return self.repartir_le_reste(cibles, rang, parcours, e);
        }
        let mut valeurs = Vec::with_capacity(cibles.len());
        while valeurs.len() <= cibles.len() {
            match parcours.suivant(e)? {
                Some(v) => valeurs.push(v),
                None => break,
            }
        }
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
            self.affecter(cible, valeur, e)?;
        }
        Ok(())
    }

    /// `a, *reste, b = valeur` : `reste`, placé à `rang`, reçoit une liste.
    #[inline(never)]
    fn repartir_le_reste(
        &mut self,
        cibles: &[Cible],
        rang: usize,
        mut parcours: Parcours,
        e: Etendue,
    ) -> Resultat<()> {
        let mut valeurs = Vec::new();
        self.etaler(&mut parcours, &mut valeurs, e)?;
        let attendues = cibles.len() - 1;
        let Some(en_trop) = valeurs.len().checked_sub(attendues) else {
            let recu = match valeurs.len() {
                0 => "aucune valeur".to_string(),
                1 => "une seule valeur".to_string(),
                n => format!("{n} valeurs"),
            };
            return Err(Erreur::nouvelle(
                Genre::Valeur,
                format!("{recu}, alors qu'il en faut au moins {attendues}"),
                e,
            )
            .avec_aide("la variable précédée de « * » peut rester vide, pas les autres")
            .into());
        };
        let reste = valeurs.drain(rang..rang + en_trop).collect();
        valeurs.insert(rang, Valeur::liste(reste));
        for (cible, valeur) in cibles.iter().zip(valeurs) {
            self.affecter(cible, valeur, e)?;
        }
        Ok(())
    }

    /// Ajoute à `valeurs` toutes celles d'une collection.
    fn etaler(
        &mut self,
        parcours: &mut Parcours,
        valeurs: &mut Vec<Valeur>,
        e: Etendue,
    ) -> Resultat<()> {
        while let Some(v) = parcours.suivant(e)? {
            self.tour(e)?;
            if valeurs.len() >= crate::valeurs::ELEMENTS_MAX {
                return Err(crate::operations::trop_d_elements(e).into());
            }
            valeurs.push(v);
        }
        Ok(())
    }

    /// Valeur d'un nombre écrit dans le programme ou d'une variable ordinaire.
    /// La moitié des expressions en sont : y répondre sur place évite l'appel
    /// de la grande fonction récursive. `None` laisse les autres cas, et les
    /// variables sans valeur, suivre le chemin général.
    #[inline(always)]
    fn feuille(&self, e: &Expression) -> Option<Valeur> {
        let ordinaire = |v: &Option<Valeur>| match v {
            None | Some(Valeur::Formule(_)) => None,
            Some(v) => Some(v.clone()),
        };
        match &e.noeud {
            Noeud::Entier(n) => Some(Entier(*n)),
            Noeud::Nom(variable) if self.suivi.is_none() => match variable.adresse {
                Adresse::Locale(rang) => ordinaire(&self.locales[self.base + rang]),
                Adresse::Globale(rang) => ordinaire(&self.module.globales.borrow().valeurs[rang]),
                _ => None,
            },
            _ => None,
        }
    }

    #[inline]
    pub(crate) fn evaluer(&mut self, e: &Expression) -> Resultat<Valeur> {
        match self.feuille(e) {
            Some(valeur) => Ok(valeur),
            None => self.evaluer_noeud(e),
        }
    }

    fn evaluer_noeud(&mut self, e: &Expression) -> Resultat<Valeur> {
        match &e.noeud {
            Noeud::Entier(n) => Ok(Entier(*n)),
            Noeud::Grand(n) => Ok(Valeur::Grand(n.clone())),
            Noeud::Decimal(d) => Ok(Decimal(*d)),
            Noeud::Texte(t) => Ok(Texte(t.clone())),
            Noeud::Booleen(b) => Ok(Booleen(*b)),
            Noeud::Rien => Ok(Rien),
            Noeud::Nom(variable) => {
                let valeur = self.lire(variable, e.etendue)?;
                if self.suivi.is_some() || matches!(valeur, Valeur::Formule(_)) {
                    return self.lecture_rare(variable, valeur, e.etendue);
                }
                Ok(valeur)
            }
            Noeud::Unaire(op, operande) => {
                let valeur = self.evaluer(operande)?;
                self.unaire(*op, valeur, e.etendue)
            }
            // `et` et `ou` n'évaluent la droite que si elle est utile.
            Noeud::Binaire(op @ (OpBinaire::Et | OpBinaire::Ou), a, b) => {
                let gauche = self.evaluer(a)?;
                let vraie = match gauche.est_vrai() {
                    Some(vraie) => vraie,
                    None => self.vrai(&gauche, a.etendue)?,
                };
                if vraie == (*op == OpBinaire::Ou) {
                    Ok(gauche)
                } else {
                    self.evaluer(b)
                }
            }
            Noeud::Binaire(OpBinaire::ADefaut, a, b) => {
                let gauche = self.evaluer(a)?;
                if gauche.est_rien() {
                    self.evaluer(b)
                } else {
                    Ok(gauche)
                }
            }
            Noeud::Binaire(op, a, b) => {
                let gauche = self.evaluer(a)?;
                let droite = self.evaluer(b)?;
                self.binaire(*op, gauche, droite, e.etendue)
            }
            Noeud::Comparaison(premier, suites) => self.comparaison(premier, suites),
            Noeud::Selon(s) => {
                let choisie = if self.condition(&s.0)? { &s.1 } else { &s.2 };
                self.evaluer(choisie)
            }
            Noeud::Appel(cible, arguments) => self.appel(cible, arguments, e.etendue),
            Noeud::Methode(objet, nom, methode, arguments) => {
                if self.suivi.is_some() {
                    return self.methode_suivie(e, objet, nom, arguments);
                }
                let objet = self.evaluer(objet)?;
                if let (Valeur::Objet(_), true, false) =
                    (&objet, arguments.simples, objet.est_ailleurs())
                {
                    return self.methode_directe(objet, nom, arguments, e.etendue);
                }
                if let (Some(m), true, false) = (methode, arguments.simples, objet.est_ailleurs()) {
                    let mut positions = Vec::with_capacity(arguments.valeurs.len());
                    self.positions(arguments, &mut positions)?;
                    return self.methode(
                        &objet,
                        nom,
                        Some(*m),
                        Donnees::simples(positions),
                        e.etendue,
                    );
                }
                let donnees = self.donnees(arguments)?;
                self.methode(&objet, nom, *methode, donnees, e.etendue)
            }
            Noeud::Attribut(objet, nom) => {
                if self.suivi.is_some() {
                    return self.membre_suivi(e);
                }
                let objet = self.evaluer(objet)?;
                self.attribut(&objet, nom, e.etendue)
            }
            Noeud::Element(objet, rang) => {
                if self.suivi.is_some() {
                    return self.membre_suivi(e);
                }
                let objet = self.evaluer(objet)?;
                let rang = self.evaluer(rang)?;
                self.element(&objet, &rang, e.etendue)
            }
            Noeud::Liste(elements) => Ok(Valeur::liste(self.liste(elements)?)),
            Noeud::Tuple(elements) => Ok(Valeur::tuple(self.liste(elements)?)),
            Noeud::Dictionnaire(paires) => self.dictionnaire(paires),
            Noeud::Comprehension(source, d) => self.comprehension(source, d, e.etendue),
            autre => self.evaluer_rare(autre, e.etendue),
        }
    }

    /// Lecture d'une variable `toujours`, ou suivie par `pourquoi`.
    #[cold]
    #[inline(never)]
    fn lecture_rare(&mut self, variable: &Variable, v: Valeur, e: Etendue) -> Resultat<Valeur> {
        if let Valeur::Formule(f) = &v {
            return self.calculer(f, e);
        }
        self.noter_lecture(variable, &v);
        Ok(v)
    }

    /// `objet.nom` et `objet[rang]` quand le programme emploie `pourquoi`.
    #[cold]
    #[inline(never)]
    fn membre_suivi(&mut self, e: &Expression) -> Resultat<Valeur> {
        let debut = self.marque();
        match &e.noeud {
            Noeud::Attribut(ou, nom) => {
                let objet = self.evaluer(ou)?;
                self.oublier_retour();
                let valeur = self.attribut(&objet, nom, e.etendue)?;
                self.noter_attribut(ou, nom, (&objet, &valeur), debut);
                Ok(valeur)
            }
            Noeud::Element(ou, rang) => {
                let objet = self.evaluer(ou)?;
                let apres = self.marque();
                let rang = self.evaluer(rang)?;
                self.oublier_retour();
                let valeur = self.element(&objet, &rang, e.etendue)?;
                self.noter_element(ou, (&objet, &rang, &valeur), (debut, apres));
                Ok(valeur)
            }
            _ => unreachable!("seuls les membres passent par ici"),
        }
    }

    #[cold]
    #[inline(never)]
    fn methode_suivie(
        &mut self,
        e: &Expression,
        ou: &Expression,
        nom: &Rc<str>,
        arguments: &Arguments,
    ) -> Resultat<Valeur> {
        let debut = self.marque();
        let objet = self.evaluer(ou)?;
        let donnees = self.donnees(arguments)?;
        let methode = Methode::depuis_nom(nom);
        let geste = match methode.filter(|m| m.modifie()) {
            Some(m) => Geste::de(m, &objet, donnees.positions.first()),
            None => None,
        };
        self.oublier_retour();
        let valeur = self.methode(&objet, nom, methode, donnees, e.etendue)?;
        self.noter_appel(Self::nom_appele_sur(ou, nom), debut, &valeur);
        if let Some(geste) = geste {
            self.noter_changement(&objet, geste);
        }
        Ok(valeur)
    }

    /// Les nœuds moins fréquents, à part pour que les appels imbriqués
    /// prennent moins de pile.
    #[inline(never)]
    fn evaluer_rare(&mut self, noeud: &Noeud, e: Etendue) -> Resultat<Valeur> {
        match noeud {
            Noeud::Points => Ok(Valeur::Points),
            Noeud::Format(morceaux) => {
                let debut = self.tampon.len();
                match self.ecrire_morceaux(morceaux, debut, e) {
                    Ok(()) => Ok(self.finir_texte(debut)),
                    Err(erreur) => {
                        self.tampon.truncate(debut);
                        Err(erreur)
                    }
                }
            }
            Noeud::Tranche(bornes) => {
                let mut valeurs = [Rien, Rien, Rien];
                for (valeur, borne) in valeurs.iter_mut().zip(bornes.iter()) {
                    if let Some(borne) = borne {
                        *valeur = self.evaluer(borne)?;
                    }
                }
                Ok(Valeur::Tranche(Rc::new(valeurs)))
            }
            Noeud::Anonyme(d) => self.creer_fonction(d),
            Noeud::Parent(classe, objet) => {
                let classe = self.lire(classe, e)?;
                let objet = self.lire(objet, e)?;
                match self.pont_de(&[&classe, &objet]) {
                    Some(pont) => situe(pont.parent(&classe, &objet), e),
                    None => Ok(Valeur::Parent(Rc::new((classe, objet)))),
                }
            }
            _ => unreachable!("les autres nœuds sont traités par evaluer"),
        }
    }

    fn ecrire_morceaux(&mut self, morceaux: &[Morceau], debut: usize, e: Etendue) -> Resultat<()> {
        for morceau in morceaux {
            match morceau {
                Morceau::Texte(t) => self.tampon.push_str(t),
                Morceau::Valeur(expression, format) => {
                    let valeur = self.evaluer(expression)?;
                    self.ecrire_valeur(&valeur, format, expression.etendue)?;
                }
            }
            self.verifier_texte(debut, e)?;
        }
        Ok(())
    }

    /// Écrit une valeur dans le tampon.
    pub(crate) fn ecrire_valeur(&mut self, v: &Valeur, format: &str, e: Etendue) -> Resultat<()> {
        match v {
            Texte(t) if format.is_empty() => self.tampon.push_str(t),
            Entier(n) if format.is_empty() => ecrire_entier(&mut self.tampon, *n),
            // Afficher un objet peut exécuter du code, qui a son propre texte.
            _ => {
                let texte = self.formater(v, format, e)?;
                self.tampon.push_str(&texte);
            }
        }
        Ok(())
    }

    #[inline]
    pub(crate) fn verifier_texte(&self, debut: usize, e: Etendue) -> Resultat<()> {
        if self.tampon.len() - debut > crate::valeurs::TEXTE_MAX {
            return Err(crate::operations::texte_trop_long(e).into());
        }
        Ok(())
    }

    /// Le texte écrit depuis `debut`, copié à la bonne taille.
    #[inline]
    pub(crate) fn finir_texte(&mut self, debut: usize) -> Valeur {
        let resultat = Valeur::texte(&self.tampon[debut..]);
        self.tampon.truncate(debut);
        if self.tampon.capacity() > TAMPON_MAX && debut == 0 {
            self.tampon = String::new();
        }
        resultat
    }

    #[inline(never)]
    fn liste(&mut self, expressions: &[Expression]) -> Resultat<Vec<Valeur>> {
        let mut valeurs = Vec::with_capacity(expressions.len());
        for e in expressions {
            if let Noeud::Unaire(OpUnaire::Etaler, collection) = &e.noeud {
                let collection = self.evaluer(collection)?;
                let mut parcours = self.parcours(collection, "pour", e.etendue)?;
                self.etaler(&mut parcours, &mut valeurs, e.etendue)?;
            } else {
                valeurs.push(self.evaluer(e)?);
            }
        }
        Ok(valeurs)
    }

    #[inline(never)]
    fn dictionnaire(&mut self, paires: &[(Expression, Expression)]) -> Resultat<Valeur> {
        let mut dico = Dico::default();
        // Présent dès qu'une clé vient de Python, qui seul sait la comparer.
        let mut ailleurs = None;
        for (c, v) in paires {
            if let Noeud::Unaire(OpUnaire::Etaler, source) = &c.noeud {
                let source = self.evaluer(source)?;
                for (originale, valeur) in self.paires(&source, c.etendue)? {
                    self.tour(c.etendue)?;
                    self.ajouter_paire(&mut dico, &mut ailleurs, originale, valeur, c.etendue)?;
                }
                continue;
            }
            let originale = self.evaluer(c)?;
            let valeur = self.evaluer(v)?;
            self.ajouter_paire(&mut dico, &mut ailleurs, originale, valeur, c.etendue)?;
        }
        Ok(ailleurs.unwrap_or_else(|| Valeur::dictionnaire(dico)))
    }

    #[inline]
    fn ajouter_paire(
        &mut self,
        dico: &mut Dico,
        ailleurs: &mut Option<Valeur>,
        originale: Valeur,
        valeur: Valeur,
        e: Etendue,
    ) -> Resultat<()> {
        if ailleurs.is_none() && originale.est_ailleurs() {
            *ailleurs = Some(Valeur::dictionnaire(std::mem::take(dico)));
        }
        if let Some(d) = ailleurs {
            return self.changer_element(d, &originale, valeur, e);
        }
        if dico.longueur() >= crate::valeurs::ELEMENTS_MAX {
            return Err(crate::operations::trop_d_elements(e).into());
        }
        dico.inserer(cle(&originale, e)?, originale, valeur);
        Ok(())
    }

    #[inline(never)]
    fn comparaison(
        &mut self,
        premier: &Expression,
        suites: &[(OpComparaison, Etendue, Expression)],
    ) -> Resultat<Valeur> {
        let mut gauche = self.evaluer(premier)?;
        let mut resultat = Booleen(true);
        for (i, (op, etendue, suivant)) in suites.iter().enumerate() {
            let droite = self.evaluer(suivant)?;
            // Comparer deux tableaux donne un tableau, pas un booléen.
            resultat = self.comparer(*op, &gauche, &droite, *etendue)?;
            if i + 1 < suites.len() && !self.vrai(&resultat, *etendue)? {
                return Ok(resultat);
            }
            gauche = droite;
        }
        Ok(resultat)
    }

    fn positions(&mut self, arguments: &Arguments, positions: &mut Vec<Valeur>) -> Resultat<()> {
        for argument in &arguments.valeurs {
            if let Argument::Simple(e) = argument {
                positions.push(self.evaluer(e)?);
            }
        }
        Ok(())
    }

    #[inline(never)]
    fn donnees(&mut self, arguments: &Arguments) -> Resultat<Donnees> {
        if self.suivi.is_some() {
            return self.donnees_suivies(arguments);
        }
        let mut d = Donnees::default();
        if arguments.simples {
            // Une place de plus : l'objet d'une méthode vient devant.
            d.positions.reserve_exact(arguments.valeurs.len() + 1);
            self.positions(arguments, &mut d.positions)?;
            return Ok(d);
        }
        for argument in &arguments.valeurs {
            self.argument(&mut d, argument)?;
        }
        Ok(d)
    }

    /// Évalue les arguments en notant d'où vient chacun.
    #[cold]
    #[inline(never)]
    fn donnees_suivies(&mut self, arguments: &Arguments) -> Resultat<Donnees> {
        let mut d = Donnees::default();
        let mut raisons = Vec::new();
        // Après `*valeurs`, la place des suivantes n'est plus connue.
        let (mut places, mut toutes) = (true, true);
        for argument in &arguments.valeurs {
            let marque = self.marque();
            self.argument(&mut d, argument)?;
            let (nom, e) = match argument {
                Argument::Simple(e) if places => (None, e.etendue),
                Argument::Nomme(nom, e) => (Some(nom), e.etendue),
                autre => {
                    places &= !matches!(autre, Argument::Etoile(_));
                    toutes = false;
                    continue;
                }
            };
            raisons.extend(self.argument_lu(nom, marque, e));
        }
        self.donner_arguments(raisons, toutes);
        Ok(d)
    }

    fn argument(&mut self, d: &mut Donnees, argument: &Argument) -> Resultat<()> {
        match argument {
            Argument::Simple(e) => d.positions.push(self.evaluer(e)?),
            Argument::Nomme(nom, e) => {
                let valeur = self.evaluer(e)?;
                self.nommer(d, nom.clone(), valeur, e.etendue)?;
            }
            Argument::Etoile(e) => {
                let valeur = self.evaluer(e)?;
                let mut parcours = self.parcours(valeur, "pour", e.etendue)?;
                while let Some(v) = parcours.suivant(e.etendue)? {
                    self.tour(e.etendue)?;
                    d.positions.push(v);
                }
            }
            Argument::Etoiles(e) => {
                let valeur = self.evaluer(e)?;
                for (cle, v) in self.paires(&valeur, e.etendue)? {
                    let Texte(nom) = &cle else {
                        return Err(Erreur::nouvelle(
                            Genre::Type,
                            format!("un nom de paramètre est un texte, pas {}", cle.article()),
                            e.etendue,
                        )
                        .into());
                    };
                    self.nommer(d, nom.as_str().into(), v, e.etendue)?;
                }
            }
        }
        Ok(())
    }

    fn nommer(&self, d: &mut Donnees, nom: Rc<str>, valeur: Valeur, e: Etendue) -> Resultat<()> {
        if d.nommes.iter().any(|(n, _)| *n == nom) {
            let message = format!("« {nom} » est donné deux fois");
            return Err(Erreur::nouvelle(Genre::Type, message, e).into());
        }
        d.nommes.push((nom, valeur));
        Ok(())
    }

    /// Clés et valeurs d'un dictionnaire, natif ou venu de Python.
    pub(crate) fn paires(&mut self, v: &Valeur, e: Etendue) -> Resultat<Vec<(Valeur, Valeur)>> {
        if let (Valeur::Dictionnaire(d), false) = (v, v.est_ailleurs()) {
            return Ok(d.0.borrow().paires().cloned().collect());
        }
        if !v.est_ailleurs() {
            return Err(Erreur::nouvelle(
                Genre::Type,
                format!("« ** » attend un dictionnaire, pas {}", v.article()),
                e,
            )
            .into());
        }
        let mut paires = Vec::new();
        let mut parcours = self.parcours(v.clone(), "pour", e)?;
        while let Some(cle) = parcours.suivant(e)? {
            let valeur = self.element(v, &cle, e)?;
            paires.push((cle, valeur));
        }
        Ok(paires)
    }

    #[inline(never)]
    fn appel(&mut self, cible: &Expression, arguments: &Arguments, e: Etendue) -> Resultat<Valeur> {
        if self.suivi.is_some() {
            return self.appel_suivi(cible, arguments, e);
        }
        let cible = self.evaluer(cible)?;
        if let (Valeur::Fonction(f), true) = (&cible, arguments.simples) {
            let d = &f.definition;
            if d.simple && d.sorte == Sorte::Fonction {
                let attendus = d.parametres.len();
                if attendus != arguments.valeurs.len() {
                    return Err(trop_ou_trop_peu(f, arguments.valeurs.len(), e));
                }
                // Les arguments sont posés là où la fonction lira ses
                // paramètres.
                let base = self.locales.len();
                for argument in &arguments.valeurs {
                    if let Argument::Simple(argument) = argument {
                        match self.evaluer(argument) {
                            Ok(valeur) => self.locales.push(Some(valeur)),
                            Err(erreur) => {
                                self.locales.truncate(base);
                                return Err(erreur);
                            }
                        }
                    }
                }
                return self.executer_fonction(f, base, e);
            }
        }
        let donnees = self.donnees(arguments)?;
        self.appeler(&cible, donnees, e)
    }

    /// `objet.nom(...)` sur un objet de Feron : l'objet et les arguments sont
    /// posés là où la méthode lira ses paramètres.
    #[inline(never)]
    fn methode_directe(
        &mut self,
        objet: Valeur,
        nom: &Rc<str>,
        arguments: &Arguments,
        e: Etendue,
    ) -> Resultat<Valeur> {
        let base = self.locales.len();
        self.locales.push(Some(objet.clone()));
        for argument in &arguments.valeurs {
            if let Argument::Simple(argument) = argument {
                match self.evaluer(argument) {
                    Ok(valeur) => self.locales.push(Some(valeur)),
                    Err(erreur) => {
                        self.locales.truncate(base);
                        return Err(erreur);
                    }
                }
            }
        }
        self.methode_posee(&objet, nom, base, e)
    }

    /// Appelle une méthode d'un objet de Feron. L'objet et les arguments sont
    /// posés à partir de `base`.
    #[inline]
    fn methode_posee(
        &mut self,
        objet: &Valeur,
        nom: &Rc<str>,
        base: usize,
        e: Etendue,
    ) -> Resultat<Valeur> {
        // La méthode se cherche après les arguments : l'un d'eux a pu la
        // changer.
        match self.fonction_simple(objet, nom, None, e) {
            Ok(Some(f)) => {
                let recus = self.locales.len() - base;
                if recus != f.definition.parametres.len() {
                    self.locales.truncate(base);
                    return Err(trop_ou_trop_peu(&f, recus, e));
                }
                self.executer_fonction(&f, base, e)
            }
            Ok(None) => {
                let positions = self.locales.drain(base..).skip(1).flatten().collect();
                self.methode(objet, nom, None, Donnees::simples(positions), e)
            }
            Err(refus) => {
                self.locales.truncate(base);
                Err(refus)
            }
        }
    }

    /// Appelle une méthode dont l'objet et les arguments sont rangés à ces
    /// places, qui se vident.
    pub(crate) fn methode_placee(
        &mut self,
        places: std::ops::Range<usize>,
        nom: &Rc<str>,
        methode: Option<Methode>,
        e: Etendue,
    ) -> Resultat<Valeur> {
        let objet = self.locales[places.start].take().unwrap_or(Rien);
        if matches!(objet, Valeur::Objet(_)) && !objet.est_ailleurs() {
            let base = self.locales.len();
            self.locales.push(Some(objet.clone()));
            for rang in places.start + 1..places.end {
                let argument = self.locales[rang].take();
                self.locales.push(argument);
            }
            return self.methode_posee(&objet, nom, base, e);
        }
        let mut positions = std::mem::take(&mut self.arguments);
        positions.extend(
            self.locales[places.start + 1..places.end]
                .iter_mut()
                .filter_map(Option::take),
        );
        let mut donnees = Donnees::simples(positions);
        if let (Some(m), false) = (methode, objet.est_ailleurs()) {
            if matches!(objet, Valeur::Liste(_) | Valeur::Dictionnaire(_) | Texte(_)) {
                let resultat = self.methode_connue(&objet, m, &donnees, e);
                if !matches!(resultat, Ok(None)) {
                    donnees.positions.clear();
                    self.arguments = donnees.positions;
                    return resultat.map(|v| v.unwrap_or(Rien));
                }
            }
        }
        self.methode(&objet, nom, methode, donnees, e)
    }

    /// La fonction que `objet.nom(...)` appelle, dans le cas courant où ses
    /// paramètres se remplissent dans l'ordre.
    #[inline]
    pub(crate) fn fonction_simple(
        &self,
        objet: &Valeur,
        nom: &str,
        piste: Option<&Cell<u32>>,
        e: Etendue,
    ) -> Resultat<Option<Rc<Fonction>>> {
        let Valeur::Objet(o) = objet else {
            return Ok(None);
        };
        if o.ailleurs.get().is_some() {
            return Ok(None);
        }
        if let Some(m) = &o.classe.modele {
            m.permettre(nom, self.modele.as_ref(), &self.module, e)?;
        }
        if o.attributs.borrow().obtenir(nom).is_some() {
            return Ok(None);
        }
        let membre = match piste {
            Some(piste) => o.classe.membre_a(nom, piste),
            None => o.classe.membre(nom),
        };
        Ok(match membre {
            Some(Valeur::Fonction(f))
                if f.definition.simple && f.definition.sorte == Sorte::Fonction =>
            {
                Some(f)
            }
            _ => None,
        })
    }

    /// Un appel quand le programme emploie `pourquoi`.
    #[cold]
    #[inline(never)]
    fn appel_suivi(
        &mut self,
        cible: &Expression,
        arguments: &Arguments,
        e: Etendue,
    ) -> Resultat<Valeur> {
        let marque = self.marque();
        let f = self.evaluer(cible)?;
        let donnees = self.donnees(arguments)?;
        self.oublier_retour();
        let valeur = self.appeler(&f, donnees, e)?;
        // `trier(l, clé=f)` appelle aussi une fonction, mais ce n'est pas
        // elle qui donne la valeur.
        if matches!(f, Valeur::Interne(_) | Valeur::Classe(_)) {
            self.oublier_retour();
        }
        self.noter_appel(Self::nom_appele(cible), marque, &valeur);
        Ok(valeur)
    }

    /// Appelle n'importe quelle valeur qui s'appelle.
    pub(crate) fn appeler(&mut self, f: &Valeur, mut d: Donnees, e: Etendue) -> Resultat<Valeur> {
        if let (Some(x), Some(pont)) = (f.ailleurs(), self.pont_de(&[f])) {
            self.garder_donnees(&d, e)?;
            return situe(pont.appeler(x, &d.positions, &d.nommes), e);
        }
        match f {
            Valeur::Interne(i) => self.interne(*i, d, e),
            Valeur::Fonction(fonction) if fonction.definition.sorte == Sorte::Asynchrone => {
                let pont = self.pont_requis("une fonction asynchrone", e)?;
                situe(pont.appeler(f, &d.positions, &d.nommes), e)
            }
            Valeur::Fonction(fonction) => self.appeler_fonction(fonction, d, e),
            Valeur::Methode(liee) => {
                d.positions.insert(0, liee.0.clone());
                self.appeler(&liee.1, d, e)
            }
            Valeur::Classe(c) => self.instancier(c, d, e),
            Valeur::Objet(o) if o.classe.membre("__call__").is_some() => {
                self.methode_de(f, "__call__", d, e)
            }
            Valeur::Descripteur(x) if x.0 == Interne::Statique => self.appeler(&x.1, d, e),
            autre => Err(Erreur::nouvelle(
                Genre::Type,
                format!("{} ne s'appelle pas comme une fonction", autre.article()),
                e,
            )
            .into()),
        }
    }

    /// Appelle la fonction cachée de chaque valeur de départ qui construit et
    /// que l'appel n'a pas donnée.
    fn refaire_les_departs(&mut self, f: &Fonction, places: &mut [Option<Valeur>]) -> Resultat<()> {
        for (i, parametre) in f.definition.parametres.iter().enumerate() {
            if places[i].is_some() || !parametre.refaite() {
                continue;
            }
            let (Some(Some(calcul)), Some(ecrite)) = (f.defauts.get(i), parametre.ecrite()) else {
                continue;
            };
            // Ce calcul ne doit ni prendre ni effacer ce que `pourquoi` a
            // noté sur les arguments de l'appel en cours.
            let note = self.mettre_de_cote_les_arguments();
            let marque = self.marque();
            let valeur = self.appeler(calcul, Donnees::default(), ecrite.etendue);
            self.oublier(marque);
            if let Some((arguments, toutes)) = note {
                self.donner_arguments(arguments, toutes);
            }
            places[i] = Some(valeur?);
        }
        Ok(())
    }

    fn appeler_fonction(&mut self, f: &Fonction, d: Donnees, e: Etendue) -> Resultat<Valeur> {
        let base = self.locales.len();
        if f.definition.simple && d.nommes.is_empty() {
            if d.positions.len() != f.definition.parametres.len() {
                return Err(trop_ou_trop_peu(f, d.positions.len(), e));
            }
            self.locales.extend(d.positions.into_iter().map(Some));
        } else {
            let mut places = lier(f, d, e)?;
            self.refaire_les_departs(f, &mut places)?;
            self.locales.extend(places);
        }
        self.executer_fonction(f, base, e)
    }

    pub(crate) fn appeler_formule(&mut self, f: &Fonction, e: Etendue) -> Resultat<Valeur> {
        let base = self.locales.len();
        self.executer_fonction(f, base, e)
    }

    /// Valeur d'un type écrit, pour les bibliothèques Python qui le lisent.
    /// Elles reçoivent `liste` à la place de `liste[entier]`.
    fn evaluer_type(&mut self, annotation: &Expression) -> Resultat<Valeur> {
        if let Noeud::Element(base, _) = &annotation.noeud {
            let base = self.evaluer(base)?;
            if matches!(base, Valeur::Interne(i) if i.est_type()) {
                return Ok(base);
            }
        }
        self.evaluer(annotation)
    }

    pub(crate) fn executer_fonction(
        &mut self,
        f: &Fonction,
        base: usize,
        e: Etendue,
    ) -> Resultat<Valeur> {
        match &f.definition.signature {
            Some(signature) if self.monde.types || signature.exacts => {
                self.executer_verifiee(f, signature, base, e)
            }
            _ => self.executer(f, base, e),
        }
    }

    /// Un appel avec `feron profiler`.
    #[cold]
    fn executer_mesuree(&mut self, f: &Fonction, base: usize, e: Etendue) -> Resultat<Valeur> {
        let monde = self.monde.clone();
        if let Some(profil) = &monde.profil {
            profil.borrow_mut().entrer(&f.definition);
        }
        let flux = self.executer_corps(f, base, e, |_| {});
        if let Some(profil) = &monde.profil {
            profil.borrow_mut().sortir(&f.definition);
        }
        match flux? {
            Flux::Retour(valeur) => Ok(valeur),
            _ => Ok(Rien),
        }
    }

    /// Un appel avec `feron --types`.
    #[cold]
    fn executer_verifiee(
        &mut self,
        f: &Fonction,
        signature: &Signature,
        base: usize,
        e: Etendue,
    ) -> Resultat<Valeur> {
        let nom = nom_affiche(&f.definition.nom);
        for (rang, parametre, t) in &signature.parametres {
            let Some(Some(valeur)) = self.locales.get(base + rang) else {
                continue;
            };
            let debut = |t: &Type| format!("{nom}() attend {t} pour « {parametre} »");
            // Sans `--types`, seul est refusé le décimal donné pour un exact :
            // il est déjà approché, et le calcul le garderait sans le dire.
            let refus = match self.monde.types {
                true => t.exiger(valeur, debut, e),
                false if t.veut_un_exact() && matches!(valeur, Valeur::Decimal(_)) => {
                    let message = format!("{} et reçoit décimal", debut(t));
                    Err(Erreur::nouvelle(Genre::Type, message, e)
                        .avec_aide(MELANGE)
                        .into())
                }
                false => Ok(()),
            };
            if let Err(refus) = refus {
                self.locales.truncate(base);
                return Err(refus);
            }
        }
        let valeur = self.executer(f, base, e)?;
        if let Some(t) = signature.retour.as_ref().filter(|_| self.monde.types) {
            if !t.accepte(&valeur) {
                let recu = t.recu(&valeur);
                let message = format!("{nom}() annonce {t} et renvoie {recu}");
                return Err(Erreur::nouvelle(Genre::Type, message, e)
                    .avec_aide("corrigez la valeur renvoyée, ou le type écrit après « -> »")
                    .into());
            }
        }
        Ok(valeur)
    }

    #[inline]
    fn executer(&mut self, f: &Fonction, base: usize, e: Etendue) -> Resultat<Valeur> {
        if self.monde.profil.is_some() {
            return self.executer_mesuree(f, base, e);
        }
        if let Some(valeur) = self.calculer_ici(f, base) {
            self.locales.truncate(base);
            return Ok(valeur);
        }
        match self.executer_corps(f, base, e, |_| {})? {
            Flux::Retour(valeur) => Ok(valeur),
            _ => Ok(Rien),
        }
    }

    /// Exécute le corps d'une fonction dont les paramètres sont déjà posés à
    /// partir de `base`. `fin` s'exécute avant l'effacement des variables.
    #[inline]
    fn executer_corps(
        &mut self,
        f: &Fonction,
        base: usize,
        e: Etendue,
        fin: impl FnOnce(&mut Self),
    ) -> Resultat<Flux> {
        let d = &*f.definition;
        self.tour(e)?;
        let mut place = d.hauteur + PLACE_APPEL;
        if PLACE_RELAIS != 0 && relayee(d) {
            place += PLACE_RELAIS;
        }
        if self.place + place > PLACE_MAX {
            self.locales.truncate(base);
            return Err(appels_sans_fin(d, e));
        }
        self.locales.resize_with(base + d.locales.len(), || None);
        let mut cases = Vec::new();
        if d.captures.len() + d.partagees > 0 {
            cases.extend(f.captures.iter().cloned());
            cases.resize_with(d.captures.len() + d.partagees, Case::default);
            if d.partagees > 0 {
                let mut suspects = self.monde.suspects.borrow_mut();
                cases[d.captures.len()..]
                    .iter()
                    .for_each(|c| suspects.case(c));
            }
            for (rang, case) in &d.parametres_partages {
                cases[*case].replace(self.locales[base + rang].take());
            }
        }
        let base_appelant = std::mem::replace(&mut self.base, base);
        let cases_appelant = std::mem::replace(&mut self.cases, cases);
        let module_appelant = if Rc::ptr_eq(&self.module, &f.module) {
            None
        } else {
            Some(std::mem::replace(&mut self.module, f.module.clone()))
        };
        let meme_modele = match (&self.modele, &f.modele) {
            (None, None) => true,
            (Some(a), Some(b)) => Rc::ptr_eq(a, b),
            _ => false,
        };
        let modele_appelant =
            (!meme_modele).then(|| std::mem::replace(&mut self.modele, f.modele.clone()));
        self.place += place;
        let appelant = match self.suivi {
            Some(_) => {
                self.entrer_cadre(Some(&f.definition));
                self.entrer_appel(d)
            }
            None => None,
        };

        // `hauteur` borne la récursion du corps lui-même.
        let besoin = d.hauteur * (crate::PILE / PLACE_MAX);
        let resultat = if self.plancher != 0 && sommet() < self.plancher + besoin {
            self.changer_de_pile(d)
        } else {
            self.corps(d)
        };
        if resultat.is_ok() {
            fin(self);
        }

        if let Some(appelant) = appelant {
            self.sortir_appel(*appelant, d, base, &resultat);
            self.sortir_cadre();
        }
        self.place -= place;
        if let Some(modele) = modele_appelant {
            self.modele = modele;
        }
        self.cases = cases_appelant;
        self.base = base_appelant;
        if let Some(module) = module_appelant {
            self.module = module;
        }
        self.locales.truncate(base);
        resultat.map_err(|mut erreur| {
            if matches!(d.sorte, Sorte::Comprehension { .. } | Sorte::Formule) {
                erreur.trace_dans(&d.source);
            } else {
                erreur.traverser(&d.nom, &d.source, e.ligne);
            }
            erreur
        })
    }

    #[inline(never)]
    fn changer_de_pile(&mut self, d: &Definition) -> Resultat<Flux> {
        let Some(pont) = self.pont() else {
            return self.corps(d);
        };
        let ancien = self.plancher;
        let mut resultat = None;
        pont.relayer(&mut || {
            self.plancher = pont.plancher();
            resultat = Some(self.corps(d));
        });
        self.plancher = ancien;
        resultat.unwrap_or_else(|| {
            Err(Erreur::ailleurs(Genre::Limite, "la mémoire manque pour cet appel").into())
        })
    }
}

/// Erreur d'une fonction ou d'une formule qui n'en finit pas de s'appeler.
#[cold]
pub(crate) fn appels_sans_fin(d: &Definition, e: Etendue) -> Box<Erreur> {
    if d.sorte == Sorte::Formule {
        return Erreur::nouvelle(
            Genre::Limite,
            format!("le calcul de « {} » ne finit pas", d.nom),
            e,
        )
        .avec_aide("une formule « toujours » ne peut pas dépendre d'elle-même")
        .into();
    }
    Erreur::nouvelle(
        Genre::Limite,
        format!("trop d'appels imbriqués dans {}()", d.nom),
        e,
    )
    .avec_aide("vérifiez que la fonction finit par ne plus s'appeler elle-même")
    .into()
}

/// Erreur d'un programme isolé qui veut sortir de son espace.
pub(crate) fn refus_isole(quoi: &str, e: Etendue) -> Box<Erreur> {
    Erreur::nouvelle(
        Genre::Fichier,
        format!("{quoi} est refusé en mode isolé"),
        e,
    )
    .avec_aide("retirez l'option --isolé si vous avez confiance dans ce programme")
    .into()
}

/// Erreur pour un nom qui n'a de valeur nulle part, avec une correction
/// cherchée parmi `noms`.
pub(crate) fn nom_inconnu<'a>(
    nom: &str,
    noms: impl Iterator<Item = &'a str>,
    e: Etendue,
) -> Erreur {
    let erreur = Erreur::nouvelle(Genre::Nom, format!("le nom « {nom} » n'est pas défini"), e);
    match nom {
        "pourquoi" => return erreur.avec_aide("écrivez pourquoi x, sans parenthèses"),
        "exige" | "garantit" => {
            return erreur.avec_aide(format!("écrivez {nom} x > 0, sans parenthèses"))
        }
        _ => {}
    }
    if let Some(feron) = equivalent(nom) {
        erreur.avec_aide(format!("écrivez {feron}"))
    } else if FONCTIONS_PYTHON.contains(&nom) {
        erreur.avec_aide(format!(
            "c'est une fonction de Python : depuis builtins importer {nom}"
        ))
    } else if let Some(proche) = proche(nom, noms) {
        erreur.avec_aide(format!("vouliez-vous écrire « {proche} » ?"))
    } else {
        erreur.avec_aide(format!("donnez-lui d'abord une valeur : {nom} = ..."))
    }
}

pub(crate) fn trop_ou_trop_peu(f: &Fonction, recus: usize, e: Etendue) -> Box<Erreur> {
    let objet = objet_compris(f);
    let attendus = f.definition.parametres.len() - objet;
    let recus = recus.saturating_sub(objet);
    let nom = nom_affiche(&f.definition.nom);
    mauvais_nombre(nom, &attendus.to_string(), attendus, recus, e).into()
}

/// 1 si le premier paramètre est l'objet d'une méthode : Feron le donne
/// lui-même, un message ne doit pas le compter.
fn objet_compris(f: &Fonction) -> usize {
    let premier = f.definition.parametres.first();
    usize::from(premier.is_some_and(|p| &*p.nom == "soi" && p.place == Place::Normale))
}

/// Associe les valeurs données aux paramètres de `f`.
#[inline(never)]
fn lier(f: &Fonction, d: Donnees, e: Etendue) -> Resultat<Vec<Option<Valeur>>> {
    let definition = &f.definition;
    let nom = nom_affiche(&definition.nom);
    let parametres = &definition.parametres;
    let erreur = |message: String| Box::new(Erreur::nouvelle(Genre::Type, message, e));
    let mut places: Vec<Option<Valeur>> = vec![None; parametres.len()];
    let recus = d.positions.len();
    let mut positions = d.positions.into_iter();
    for (place, p) in places.iter_mut().zip(parametres) {
        if p.place == Place::Normale {
            *place = positions.next();
            if place.is_none() {
                break;
            }
        }
    }
    let reste: Vec<Valeur> = positions.collect();
    match parametres.iter().position(|p| p.place == Place::Reste) {
        Some(rang) => places[rang] = Some(Valeur::tuple(reste)),
        None if !reste.is_empty() => {
            let normaux = parametres.iter().filter(|p| p.place == Place::Normale);
            let requis = normaux.clone().filter(|p| p.defaut.is_none()).count();
            // « soi » est donné par Feron : il ne se compte pas.
            let objet = objet_compris(f);
            let requis = requis.saturating_sub(objet);
            let nombre = normaux.count() - objet;
            let attendu = if requis == nombre {
                requis.to_string()
            } else {
                format!("de {requis} à {nombre}")
            };
            return Err(
                mauvais_nombre(nom, &attendu, nombre, recus.saturating_sub(objet), e).into(),
            );
        }
        None => {}
    }
    let options = parametres.iter().position(|p| p.place == Place::Options);
    let mut dico = Dico::default();
    for (n, valeur) in d.nommes {
        let rang = parametres
            .iter()
            .position(|p| p.nom == n && matches!(p.place, Place::Normale | Place::Nommee));
        match rang {
            Some(rang) if places[rang].is_some() => {
                return Err(erreur(format!("{nom}() reçoit deux fois « {n} »")))
            }
            Some(rang) => places[rang] = Some(valeur),
            None if options.is_some() => {
                let originale = Valeur::texte(&*n);
                dico.inserer(cle(&originale, e)?, originale, valeur);
            }
            None => {
                let mut erreur = erreur(format!("{nom}() n'a pas de paramètre « {n} »"));
                if let Some(proche) = proche(&n, parametres.iter().map(|p| &*p.nom)) {
                    erreur.aide = Some(format!("vouliez-vous écrire « {proche} » ?"));
                }
                return Err(erreur);
            }
        }
    }
    if let Some(rang) = options {
        places[rang] = Some(Valeur::dictionnaire(dico));
    }
    for (i, place) in places.iter_mut().enumerate() {
        // Une valeur à refaire reste absente jusqu'à `refaire_les_departs`.
        if place.is_none() && !parametres[i].refaite() {
            *place = f.defauts.get(i).cloned().flatten();
        }
    }
    let manque = |(place, p): &(&Option<Valeur>, &Parametre)| place.is_none() && !p.refaite();
    if !places.iter().zip(parametres).any(|couple| manque(&couple)) {
        return Ok(places);
    }
    let manquants: Vec<String> = places
        .iter()
        .zip(parametres)
        .filter(manque)
        .map(|(_, p)| format!("« {} »", p.nom))
        .collect();
    Err(erreur(format!(
        "{nom}() attend une valeur pour {}",
        manquants.join(" et ")
    )))
}

/// Position dans une collection. Une liste modifiée pendant la boucle est
/// relue à chaque tour, comme en Python.
pub(crate) enum Parcours {
    Liste(Rc<Liste>, usize, Option<Rc<dyn Pont>>),
    Tuple(Rc<Tuple>, usize),
    /// Le nombre est une position en octets.
    Texte(Rc<String>, usize),
    Intervalle(Rc<Intervalle>, usize, usize),
    Cles(std::vec::IntoIter<Valeur>),
    Externe(Rc<dyn Pont>, Valeur),
}

impl Parcours {
    pub(crate) fn suivant(&mut self, e: Etendue) -> Resultat<Option<Valeur>> {
        Ok(match self {
            Self::Liste(l, i, pont) => {
                // La liste a pu déménager dans Python pendant la boucle.
                if let (Some(x), Some(pont)) = (l.1.get(), pont) {
                    let longueur = situe(
                        pont.interne(Interne::Longueur, std::slice::from_ref(x), &[]),
                        e,
                    )?;
                    if !matches!(longueur, Entier(n) if (*i as i64) < n) {
                        return Ok(None);
                    }
                    *i += 1;
                    return situe(pont.element(x, &Entier(*i as i64 - 1)), e).map(Some);
                }
                let valeur = l.0.borrow().get(*i).cloned();
                *i += 1;
                valeur
            }
            Self::Tuple(t, i) => {
                let valeur = t.0.get(*i).cloned();
                *i += 1;
                valeur
            }
            Self::Texte(t, i) => t[*i..].chars().next().map(|c| {
                *i += c.len_utf8();
                Valeur::texte(c)
            }),
            Self::Intervalle(intervalle, i, longueur) => (*i < *longueur).then(|| {
                *i += 1;
                Entier(intervalle.element(*i - 1))
            }),
            Self::Cles(cles) => cles.next(),
            Self::Externe(pont, iterateur) => situe(pont.suivant(iterateur), e)?,
        })
    }
}
