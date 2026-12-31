//! Ce que `feron verifier` cherche autour de `toujours` et de `tout ou rien`.
//!
//! Le parcours suit l'ordre du texte et ne retient que ce qui est vrai quel
//! que soit le chemin suivi : après un `si`, une formule n'est connue que si
//! toutes les branches la laissent en place.

use crate::ast::{
    Action, Argument, Bloc, Cible, Definition, Expression, Noeud, OpComparaison, Sauf, Sorte,
    Variable,
};
use crate::erreurs::{Erreur, Etendue, Genre};
use crate::exact::Exact;
use crate::internes::Methode;
use crate::objets::formule_fixe;
use crate::verification::expressions;
use std::collections::{HashMap, HashSet};
use std::rc::Rc;

/// Modules Python où une valeur rendue est une liste, un dictionnaire ou un
/// nombre, que Feron sait remettre.
const SANS_OBJETS: [&str; 6] = ["json", "math", "copy", "operator", "itertools", "time"];

/// Ce qu'une variable contient à coup sûr.
#[derive(Clone, Copy, PartialEq)]
enum Nature {
    /// Une formule ; vrai si elle construit une collection à chaque lecture.
    Formule(bool),
    ModulePython,
    /// Classe ou fonction venue de Python.
    NomPython,
    ObjetPython,
    Exact,
}

type Connues = HashMap<Rc<str>, Nature>;

pub(crate) struct Veille<'a> {
    /// Vrai si le module s'importe de Python.
    pub python: &'a dyn Fn(&str) -> bool,
    /// Vrai si ce nom d'un module Feron désigne une fonction ou une classe.
    pub definition: &'a dyn Fn(&str, &str) -> bool,
    /// Méthodes écrites dans le fichier : un nom comme « ajouter » n'y dit
    /// rien de ce qu'elles font.
    pub methodes: HashSet<Rc<str>>,
    /// Variables qu'une fonction peut changer avec `modifie` : leur contenu
    /// n'est jamais certain.
    pub empruntees: HashSet<Rc<str>>,
    connues: Connues,
    /// Variables du programme, vues d'une fonction.
    globales: Connues,
    atomiques: usize,
    /// Vrai si une erreur serait rattrapée.
    attendue: bool,
    pub erreurs: Vec<Erreur>,
    pub avertissements: Vec<Erreur>,
}

impl<'a> Veille<'a> {
    pub fn nouvelle(
        python: &'a dyn Fn(&str) -> bool,
        definition: &'a dyn Fn(&str, &str) -> bool,
    ) -> Self {
        Self {
            python,
            definition,
            methodes: HashSet::new(),
            empruntees: HashSet::new(),
            connues: Connues::new(),
            globales: Connues::new(),
            atomiques: 0,
            attendue: false,
            erreurs: Vec::new(),
            avertissements: Vec::new(),
        }
    }

    pub fn programme(&mut self, programme: &Bloc) {
        self.bloc(programme);
        // Une fonction s'exécute plus tard : elle voit les variables telles
        // que la fin du programme les laisse.
        self.globales = std::mem::take(&mut self.connues);
        self.fonctions(programme);
    }

    fn nature(&self, nom: &str) -> Option<Nature> {
        let nature = self.connues.get(nom).or_else(|| self.globales.get(nom));
        nature.copied()
    }

    fn bloc(&mut self, bloc: &Bloc) {
        for i in bloc {
            self.action(&i.action, i.etendue);
        }
    }

    /// Un bloc qui ne s'exécute peut-être pas.
    fn peut_etre(&mut self, bloc: &Bloc) -> Connues {
        let avant = self.connues.clone();
        self.bloc(bloc);
        std::mem::replace(&mut self.connues, avant)
    }

    fn garder_le_commun(&mut self, issues: Vec<Connues>) {
        for issue in issues {
            self.connues.retain(|nom, n| issue.get(nom) == Some(n));
        }
    }

    fn action(&mut self, action: &Action, e: Etendue) {
        match action {
            Action::Expression(x) | Action::Retourner(Some(x)) => self.lire(x),
            Action::Pourquoi(x, nom) => {
                // Ce que change une question est annulé : rien à signaler.
                if let Some(nom) = nom {
                    self.ecrire(nom, None, x.etendue);
                }
            }
            Action::Affectation(cible, x) => {
                self.lire(x);
                self.cible(cible, self.valeur(x), e);
            }
            Action::Modifier(cible, _, x) => {
                self.lire(x);
                self.cible(cible, None, e);
            }
            Action::Annotation(v, _, Some(x)) => {
                self.lire(x);
                self.ecrire(v, self.valeur(x), e);
            }
            Action::Toujours(v, d) => self.formule(v, d),
            Action::Supprimer(cibles) => {
                for cible in cibles {
                    match cible {
                        Cible::Nom(v) => drop(self.connues.remove(&v.nom)),
                        autre => self.cible(autre, None, e),
                    }
                }
            }
            Action::Fonction(v, _) => self.ecrire(v, None, e),
            Action::Classe(v, _) => self.ecrire(v, None, e),
            Action::Si(branches, sinon) => {
                let mut issues = Vec::new();
                for (condition, corps) in branches {
                    self.lire(condition);
                    issues.push(self.peut_etre(corps));
                }
                if let Some(corps) = sinon {
                    issues.push(self.peut_etre(corps));
                }
                self.garder_le_commun(issues);
            }
            Action::Choix(c) => self.bloc(&c.corps),
            Action::SansCas(_) => {}
            Action::TantQue(condition, corps) => {
                self.lire(condition);
                let issue = self.peut_etre(corps);
                self.garder_le_commun(vec![issue]);
            }
            Action::Pour(cible, x, corps) => {
                self.gardees(cible, corps);
                self.lire(x);
                self.cible(cible, None, x.etendue);
                let issue = self.peut_etre(corps);
                self.garder_le_commun(vec![issue]);
            }
            Action::Essayer(essai) => {
                let avant = self.attendue;
                self.attendue |= !essai.saufs.is_empty();
                self.atomiques += usize::from(essai.atomique);
                let mut issues = vec![self.peut_etre(&essai.corps)];
                self.atomiques -= usize::from(essai.atomique);
                self.attendue = avant;
                for sauf in &essai.saufs {
                    // « tout ou rien » a déjà remis les valeurs en place.
                    if !essai.atomique {
                        self.avalee(sauf);
                    }
                    let avant = self.connues.clone();
                    if let Some(nom) = &sauf.nom {
                        self.ecrire(nom, None, e);
                    }
                    self.bloc(&sauf.corps);
                    issues.push(std::mem::replace(&mut self.connues, avant));
                }
                self.garder_le_commun(issues);
                if let Some(corps) = &essai.finalement {
                    self.bloc(corps);
                }
            }
            Action::Avec(ressources, corps) => {
                for (x, cible) in ressources {
                    self.lire(x);
                    if let Some(cible) = cible {
                        self.cible(cible, self.valeur(x), x.etendue);
                    }
                }
                self.bloc(corps);
            }
            Action::Importer(modules) => {
                for m in modules {
                    let nature = (self.python)(&m.module).then_some(Nature::ModulePython);
                    self.ecrire(&m.variable, nature, m.etendue);
                }
            }
            Action::Depuis(module, noms) => {
                let python = (self.python)(module);
                for (nom, v) in noms {
                    if python || (self.definition)(module, nom) {
                        self.ecrire(v, python.then_some(Nature::NomPython), e);
                    } else {
                        // Peut-être une formule, que `toujours` laisse passer.
                        self.connues.remove(&v.nom);
                    }
                }
            }
            Action::Garantir(g) => self.bloc(&g.corps),
            Action::Exiger(c) => self.lire(&c.condition),
            Action::Recolter(a, b) => {
                self.lire(a);
                b.iter().for_each(|b| self.lire(b));
            }
            Action::Annotation(_, _, None)
            | Action::Retourner(None)
            | Action::Emprunter(_)
            | Action::Arreter
            | Action::Continuer => {}
        }
    }

    /// `sauf: rien` cache toute erreur, même celles que l'auteur ignore.
    fn avalee(&mut self, sauf: &Sauf) {
        let toutes = match &sauf.types {
            None => true,
            Some(t) => matches!(&t.noeud, Noeud::Nom(v) if &*v.nom == "Erreur"),
        };
        let [seule] = &sauf.corps[..] else { return };
        let vide = matches!(&seule.action, Action::Expression(x) if matches!(x.noeud, Noeud::Rien));
        if toutes && vide {
            let message = "toute erreur est cachée ici, même une faute de frappe".into();
            self.avertissements
                .push(avertir(message, seule.etendue).avec_aide(
                    "nommez l'erreur attendue, comme « rattraper ErreurFichier: », ou affichez-la",
                ));
        }
    }

    /// Une fonction rangée pendant une boucle lit la variable plus tard :
    /// toutes verront sa dernière valeur.
    fn gardees(&mut self, cible: &Cible, corps: &Bloc) {
        let mut noms = Vec::new();
        noms_de(cible, &mut noms);
        let mut rangees = Vec::new();
        self.rangees(corps, &mut rangees);
        for x in rangees {
            let Noeud::Anonyme(d) = &x.noeud else {
                continue;
            };
            let mut lu = None;
            for i in &d.corps {
                if let Action::Retourner(Some(x)) = &i.action {
                    expressions(x, &mut |x| {
                        if let Noeud::Nom(v) = &x.noeud {
                            if noms.contains(&v.nom) && d.parametres.iter().all(|p| p.nom != v.nom)
                            {
                                lu.get_or_insert_with(|| v.nom.clone());
                            }
                        }
                    });
                }
            }
            if let Some(nom) = lu {
                let message = format!(
                    "cette fonction lira « {nom} » plus tard : elle verra sa dernière valeur"
                );
                let aide = format!("pour garder celle de ce tour : fonction({nom}={nom}): ...");
                self.avertissements
                    .push(avertir(message, x.etendue).avec_aide(aide));
            }
        }
    }

    /// Fonctions anonymes que ce bloc range dans une collection ou un objet.
    fn rangees<'b>(&self, bloc: &'b Bloc, trouvees: &mut Vec<&'b Expression>) {
        for i in bloc {
            match &i.action {
                Action::Expression(Expression {
                    noeud: Noeud::Methode(_, nom, _, a),
                    ..
                }) if matches!(&**nom, "ajouter" | "insérer") && !self.methodes.contains(nom) => {
                    trouvees.extend(a.valeurs.iter().filter_map(|a| match a {
                        Argument::Simple(x) => Some(x),
                        _ => None,
                    }));
                }
                Action::Affectation(Cible::Element(..) | Cible::Attribut(..), x) => {
                    trouvees.push(x)
                }
                Action::Si(branches, sinon) => {
                    for corps in branches.iter().map(|(_, c)| c).chain(sinon) {
                        self.rangees(corps, trouvees);
                    }
                }
                Action::Choix(c) => self.rangees(&c.corps, trouvees),
                _ => {}
            }
        }
    }

    /// Le corps des fonctions et des méthodes du programme.
    fn fonctions(&mut self, bloc: &Bloc) {
        for i in bloc {
            match &i.action {
                Action::Fonction(_, d) => {
                    self.departs(d);
                    self.fonction(d);
                }
                Action::Classe(_, d) => self.fonctions(&d.definition.corps),
                Action::Si(branches, sinon) => {
                    for corps in branches.iter().map(|(_, c)| c).chain(sinon) {
                        self.fonctions(corps);
                    }
                }
                Action::Essayer(essai) => {
                    self.fonctions(&essai.corps);
                }
                Action::Choix(c) => self.fonctions(&c.corps),
                _ => {}
            }
        }
    }

    /// La version 1.0 recalculera les valeurs de départ à chaque appel : dit
    /// où cela changera quelque chose.
    fn departs(&mut self, d: &Definition) {
        const AIDE: &str = "la version 1.0 la recalculera à chaque appel ; pour ne pas dépendre \
                            de ce changement, partez de rien et donnez la valeur dans la fonction";
        for p in &d.parametres {
            let Some(x) = &p.defaut else { continue };
            let constat = match &x.noeud {
                Noeud::Liste(_) | Noeud::Dictionnaire(_) | Noeud::Comprehension(..) => {
                    "la même à chaque appel"
                }
                Noeud::Appel(f, _) if !matches!(&f.noeud, Noeud::Nom(v) if &*v.nom == "exact") => {
                    "calculée une seule fois"
                }
                _ => continue,
            };
            let message = format!("la valeur de départ de « {} » est {constat}", p.nom);
            self.avertissements
                .push(avertir(message, x.etendue).avec_aide(AIDE));
        }
    }

    fn fonction(&mut self, d: &Definition) {
        if !matches!(d.sorte, Sorte::Fonction | Sorte::Asynchrone) {
            return;
        }
        // Une variable locale cache celle du programme.
        let mut dehors = self.globales.clone();
        dehors.retain(|nom, _| !d.locales.contains(nom));
        let globales = std::mem::replace(&mut self.globales, dehors);
        let connues = std::mem::take(&mut self.connues);
        self.bloc(&d.corps);
        self.globales
            .extend(std::mem::replace(&mut self.connues, connues));
        self.fonctions(&d.corps);
        self.globales = globales;
    }

    fn formule(&mut self, v: &Variable, d: &Definition) {
        let Some(Action::Retourner(Some(x))) = d.corps.first().map(|i| &i.action) else {
            return;
        };
        expressions(x, &mut |x| {
            if let Noeud::Methode(_, nom, ..) = &x.noeud {
                if self.modifie(nom) {
                    self.avertissements.push(
                        avertir(
                            format!(
                                "la formule de « {} » modifie une valeur avec {nom}() à chaque lecture",
                                v.nom
                            ),
                            x.etendue,
                        )
                        .avec_aide("une formule calcule ; faites ce changement dans une instruction à part"),
                    );
                }
            }
        });
        let neuve = matches!(
            x.noeud,
            Noeud::Liste(_)
                | Noeud::Dictionnaire(_)
                | Noeud::Binaire(..)
                | Noeud::Comprehension(_, _)
        );
        self.connues.insert(v.nom.clone(), Nature::Formule(neuve));
    }

    fn modifie(&self, nom: &str) -> bool {
        Methode::depuis_nom(nom).is_some_and(Methode::modifie) && !self.methodes.contains(nom)
    }

    /// Ce que donne `x`, si c'est certain.
    fn valeur(&self, x: &Expression) -> Option<Nature> {
        let de = |x: &Expression| match &x.noeud {
            Noeud::Nom(v) => self.nature(&v.nom),
            _ => None,
        };
        match &x.noeud {
            Noeud::Nom(_) => de(x).filter(|n| !matches!(n, Nature::Formule(_))),
            Noeud::Appel(cible, _) if matches!(&cible.noeud, Noeud::Nom(v) if &*v.nom == "exact") => {
                Some(Nature::Exact)
            }
            Noeud::Appel(cible, _) if de(cible) == Some(Nature::NomPython) => {
                Some(Nature::ObjetPython)
            }
            Noeud::Methode(objet, ..) => match de(objet)? {
                Nature::ModulePython | Nature::ObjetPython => Some(Nature::ObjetPython),
                _ => None,
            },
            _ => None,
        }
    }

    fn cible(&mut self, cible: &Cible, valeur: Option<Nature>, e: Etendue) {
        match cible {
            Cible::Nom(v) => self.ecrire(v, valeur, e),
            Cible::Element(objet, rang) => {
                self.lire(objet);
                self.lire(rang);
                self.perdu(objet, e);
            }
            Cible::Attribut(objet, ..) => self.lire(objet),
            Cible::Plusieurs(cibles, _) => cibles.iter().for_each(|c| self.cible(c, None, e)),
            Cible::Reste(c) => self.cible(c, None, e),
        }
    }

    fn ecrire(&mut self, v: &Variable, valeur: Option<Nature>, e: Etendue) {
        if let Some(Nature::Formule(_)) = self.connues.get(&v.nom) {
            if !self.attendue {
                self.erreurs.push(*formule_fixe(&v.nom, e));
            }
            return;
        }
        match valeur.filter(|_| !self.empruntees.contains(&v.nom)) {
            Some(nature) => drop(self.connues.insert(v.nom.clone(), nature)),
            None => drop(self.connues.remove(&v.nom)),
        }
    }

    /// Signale un changement fait sur place au résultat d'une formule.
    fn perdu(&mut self, objet: &Expression, e: Etendue) {
        let Noeud::Nom(v) = &objet.noeud else { return };
        if self.nature(&v.nom) == Some(Nature::Formule(true)) {
            let nom = &v.nom;
            self.avertissements.push(
                avertir(
                    format!("ce changement est perdu : « {nom} » est recalculé à chaque lecture"),
                    e,
                )
                .avec_aide("changez les valeurs dont il dépend, ou copiez-le dans une variable"),
            );
        }
    }

    fn lire(&mut self, x: &Expression) {
        let mut appels = Vec::new();
        let mut pieges = Vec::new();
        expressions(x, &mut |x| {
            if let Noeud::Comparaison(gauche, suites) = &x.noeud {
                let mut gauche = &**gauche;
                for (op, e, droite) in suites {
                    let egalite = matches!(op, OpComparaison::Egal | OpComparaison::Different);
                    let piege = |a: &Expression, b: &Expression| match b.noeud {
                        Noeud::Decimal(d) if self.valeur(a) == Some(Nature::Exact) => {
                            let ecrit = Exact::lire(&d.to_string()).and_then(Result::ok);
                            ecrit.filter(|x| x.binaire() != Some(d)).map(|_| d)
                        }
                        _ => None,
                    };
                    if let Some(d) = piege(gauche, droite).or_else(|| piege(droite, gauche)) {
                        if egalite {
                            pieges.push((d, *e));
                        }
                    }
                    gauche = droite;
                }
            }
            if let Noeud::Methode(objet, nom, ..) = &x.noeud {
                appels.push((&**objet, nom.clone(), x.etendue));
            }
        });
        for (d, e) in pieges {
            let message = format!("un nombre exact n'est jamais égal à {d}, qui est approché");
            let aide = format!("écrivez l'autre nombre exact aussi : exact(\"{d}\")");
            self.avertissements
                .push(avertir(message, e).avec_aide(aide));
        }
        for (objet, nom, e) in appels {
            if self.modifie(&nom) {
                self.perdu(objet, e);
            }
            let Noeud::Nom(v) = &objet.noeud else {
                continue;
            };
            // Une liste ou un dictionnaire de Python est remis comme avant :
            // une méthode que Feron traduit s'adresse sans doute à l'un d'eux.
            if self.atomiques > 0
                && self.nature(&v.nom) == Some(Nature::ObjetPython)
                && Methode::depuis_nom(&nom).is_none()
            {
                self.avertissements.push(
                    avertir(
                        format!(
                            "« tout ou rien » n'annulera pas ce que change {}.{nom}() dans un objet Python",
                            v.nom
                        ),
                        e,
                    )
                    .avec_aide("faites cet appel après le bloc, ou défaites-le dans « sauf »"),
                );
            }
        }
    }
}

pub(crate) fn avertir(message: String, e: Etendue) -> Erreur {
    Erreur::nouvelle(Genre::Avertissement, message, e)
}

/// Noms simples qui reçoivent une valeur.
fn noms_de(cible: &Cible, noms: &mut Vec<Rc<str>>) {
    match cible {
        Cible::Nom(v) => noms.push(v.nom.clone()),
        Cible::Plusieurs(cibles, _) => cibles.iter().for_each(|c| noms_de(c, noms)),
        Cible::Reste(c) => noms_de(c, noms),
        _ => {}
    }
}

/// Vrai pour un module dont les valeurs peuvent être des objets que Feron ne
/// sait pas remettre.
pub(crate) fn rend_des_objets(module: &str) -> bool {
    let premier = module.split('.').next().unwrap_or_default();
    !SANS_OBJETS.contains(&premier)
}
