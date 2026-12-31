//! Types écrits dans un programme : `fonction doubler(n: entier) -> entier`.
//!
//! Ils sont facultatifs. L'exécution vérifie ceux des attributs déclarés et,
//! avec `feron --types`, tous les autres : voir `annotations`. Ici, `feron
//! verifier --types` compare ceux que l'auteur a écrits aux valeurs dont le type est
//! connu sans exécuter le programme. Le reste ne donne aucun message.

use crate::ast::{
    Action, Argument, Arguments, Bloc, Definition, Expression, Noeud, OpBinaire, OpUnaire, Place,
    Sorte, Variable,
};
use crate::erreurs::{Erreur, Etendue, Genre};

/// Types que Feron fournit et qu'une annotation peut nommer.
const CONNUS: [&str; 8] = [
    "entier",
    "décimal",
    "exact",
    "texte",
    "booléen",
    "liste",
    "tuple",
    "dictionnaire",
];

type Retour<'a, 'p> = &'a dyn Fn(&Variable) -> Option<&'p Expression>;

pub(crate) struct Types<'a, 'p> {
    /// Vrai si le nom désigne bien la fonction fournie par Feron.
    pub fourni: &'a dyn Fn(&Variable) -> bool,
    /// Type que renvoie une fonction du projet, s'il est écrit.
    pub retour: Retour<'a, 'p>,
}

impl Types<'_, '_> {
    /// Type écrit, s'il fait partie de ceux que Feron connaît.
    fn ecrit(&self, annotation: &Expression) -> Option<&'static str> {
        match &annotation.noeud {
            Noeud::Rien => Some("rien"),
            Noeud::Nom(v) if (self.fourni)(v) => CONNUS.into_iter().find(|t| *t == &*v.nom),
            // `liste[entier]` est d'abord une liste.
            Noeud::Element(base, _) => self.ecrit(base),
            _ => None,
        }
    }

    /// Type d'une expression, quand il est certain.
    fn deduit(&self, e: &Expression) -> Option<&'static str> {
        Some(match &e.noeud {
            Noeud::Entier(_) | Noeud::Grand(_) => "entier",
            Noeud::Decimal(_) => "décimal",
            Noeud::Texte(_) | Noeud::Format(_) => "texte",
            Noeud::Booleen(_) | Noeud::Unaire(OpUnaire::Non, _) => "booléen",
            Noeud::Rien => "rien",
            Noeud::Liste(_) => "liste",
            Noeud::Tuple(_) => "tuple",
            Noeud::Dictionnaire(_) => "dictionnaire",
            Noeud::Comprehension(_, d) => match d.sorte {
                Sorte::Comprehension { dictionnaire: true } => "dictionnaire",
                _ => "liste",
            },
            Noeud::Unaire(OpUnaire::Moins | OpUnaire::Plus, a) => match self.deduit(a)? {
                t @ ("entier" | "décimal") => t,
                _ => return None,
            },
            Noeud::Binaire(op, a, b) => match (op, self.deduit(a)?, self.deduit(b)?) {
                (OpBinaire::Plus, "texte", "texte") => "texte",
                (OpBinaire::Plus | OpBinaire::Moins | OpBinaire::Fois, "entier", "entier") => {
                    "entier"
                }
                (
                    OpBinaire::Plus | OpBinaire::Moins | OpBinaire::Fois | OpBinaire::Divise,
                    "entier" | "décimal",
                    "entier" | "décimal",
                ) => "décimal",
                _ => return None,
            },
            Noeud::Selon(s) => {
                let (oui, non) = (self.deduit(&s.1)?, self.deduit(&s.2)?);
                return (oui == non).then_some(oui);
            }
            Noeud::Appel(f, _) => {
                let Noeud::Nom(v) = &f.noeud else {
                    return None;
                };
                if (self.fourni)(v) {
                    return match &*v.nom {
                        "longueur" => Some("entier"),
                        "est_un" | "même_objet" => Some("booléen"),
                        "type" => Some("texte"),
                        "trier" | "associer" | "énumérer" => Some("liste"),
                        nom => CONNUS.into_iter().find(|t| *t == nom),
                    };
                }
                return self.ecrit((self.retour)(v)?);
            }
            _ => return None,
        })
    }

    /// Couple (attendu, reçu) si la valeur ne peut pas convenir.
    fn desaccord(
        &self,
        annotation: &Expression,
        valeur: &Expression,
    ) -> Option<(&'static str, &'static str)> {
        let (attendu, recu) = (self.ecrit(annotation)?, self.deduit(valeur)?);
        // Un entier s'emploie partout où un décimal est attendu.
        let accepte = attendu == recu || (attendu, recu) == ("décimal", "entier");
        (!accepte).then_some((attendu, recu))
    }

    pub fn annotation(
        &self,
        nom: &str,
        annotation: &Expression,
        valeur: &Expression,
        erreurs: &mut Vec<Erreur>,
    ) {
        if let Some((attendu, recu)) = self.desaccord(annotation, valeur) {
            erreurs.push(faute(
                format!("« {nom} » est annoncé {attendu} et reçoit {recu}"),
                valeur.etendue,
            ));
        }
    }

    pub fn appel(&self, d: &Definition, arguments: &Arguments, erreurs: &mut Vec<Erreur>) {
        let mut normaux = d.parametres.iter().filter(|p| p.place == Place::Normale);
        for argument in &arguments.valeurs {
            let (parametre, valeur) = match argument {
                Argument::Simple(e) => (normaux.next(), e),
                Argument::Nomme(nom, e) => (d.parametres.iter().find(|p| p.nom == *nom), e),
                // Le nombre de valeurs n'est plus connu.
                Argument::Etoile(_) | Argument::Etoiles(_) => return,
            };
            let Some(parametre) = parametre.filter(|p| p.place != Place::Options) else {
                continue;
            };
            let Some(annotation) = &parametre.annotation else {
                continue;
            };
            // `n: entier = rien` accepte aussi rien.
            let facultatif = parametre
                .defaut
                .as_ref()
                .is_some_and(|x| matches!(x.noeud, Noeud::Rien));
            match self.desaccord(annotation, valeur) {
                Some((_, "rien")) if facultatif => {}
                Some((attendu, recu)) => erreurs.push(faute(
                    format!(
                        "{}() attend {attendu} pour « {} » et reçoit {recu}",
                        d.nom, parametre.nom
                    ),
                    valeur.etendue,
                )),
                None => {}
            }
        }
    }

    pub fn definition(&self, d: &Definition, erreurs: &mut Vec<Erreur>) {
        for p in &d.parametres {
            if let (Some(annotation), Some(defaut)) = (&p.annotation, p.ecrite()) {
                match self.desaccord(annotation, defaut) {
                    Some((_, "rien")) | None => {}
                    Some((attendu, recu)) => erreurs.push(faute(
                        format!(
                            "« {} » est annoncé {attendu} et vaut {recu} par défaut",
                            p.nom
                        ),
                        defaut.etendue,
                    )),
                }
            }
        }
        if let (Some(annotation), Sorte::Fonction | Sorte::Asynchrone) = (&d.retour, d.sorte) {
            self.retours(&d.nom, annotation, &d.corps, erreurs);
        }
    }

    /// Compare chaque `retourner` du corps au type annoncé.
    fn retours(&self, nom: &str, annotation: &Expression, corps: &Bloc, e: &mut Vec<Erreur>) {
        for instruction in corps {
            match &instruction.action {
                Action::Retourner(Some(valeur)) => {
                    if let Some((attendu, recu)) = self.desaccord(annotation, valeur) {
                        let message = format!("{nom}() annonce {attendu} et renvoie {recu}");
                        e.push(faute(message, valeur.etendue));
                    }
                }
                Action::Si(branches, sinon) => {
                    let blocs = branches.iter().map(|(_, b)| b).chain(sinon);
                    blocs.for_each(|b| self.retours(nom, annotation, b, e));
                }
                Action::TantQue(_, b) | Action::Pour(_, _, b) | Action::Avec(_, b) => {
                    self.retours(nom, annotation, b, e);
                }
                Action::Choix(c) => self.retours(nom, annotation, &c.corps, e),
                Action::Garantir(g) => self.retours(nom, annotation, &g.corps, e),
                Action::Essayer(essai) => {
                    let blocs = std::iter::once(&essai.corps)
                        .chain(essai.saufs.iter().map(|s| &s.corps))
                        .chain(&essai.finalement);
                    blocs.for_each(|b| self.retours(nom, annotation, b, e));
                }
                _ => {}
            }
        }
    }
}

fn faute(message: String, e: Etendue) -> Erreur {
    Erreur::nouvelle(Genre::Type, message, e)
        .avec_aide("corrigez la valeur, ou le type écrit dans le programme")
}
