//! Types écrits dans un programme : `fonction doubler(n: entier) -> entier`.
//!
//! Ils sont facultatifs. L'exécution vérifie ceux des attributs déclarés et,
//! avec `feron --types`, tous les autres : voir `annotations`. Ici, `feron
//! verifier --types` compare ceux que l'auteur a écrits aux valeurs dont le type est
//! connu sans exécuter le programme. Le reste ne donne aucun message.

use crate::ast::{
    Action, Argument, Arguments, Bloc, Cible, Definition, Expression, Noeud, OpBinaire, OpUnaire,
    Parametre, Place, Sorte, Variable,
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

/// Une valeur qui ne peut pas convenir au type écrit.
struct Ecart {
    attendu: &'static str,
    recu: &'static str,
    /// La valeur fautive : un élément, quand la faute est dans une collection.
    ou: Etendue,
    element: bool,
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

    /// Le même contrôle, puis celui des éléments écrits sur place :
    /// `[1, "deux"]` pour `liste[entier]`.
    fn ecart(&self, annotation: &Expression, valeur: &Expression) -> Option<Ecart> {
        if let Some((attendu, recu)) = self.desaccord(annotation, valeur) {
            return Some(Ecart {
                attendu,
                recu,
                ou: valeur.etendue,
                element: false,
            });
        }
        let Noeud::Element(base, dedans) = &annotation.noeud else {
            return None;
        };
        let faute = match (self.ecrit(base)?, &valeur.noeud, &dedans.noeud) {
            ("liste", Noeud::Liste(elements), _) => {
                elements.iter().find_map(|x| self.ecart(dedans, x))
            }
            ("tuple", Noeud::Tuple(elements), Noeud::Tuple(types))
                if elements.len() == types.len()
                    && !elements.iter().any(Expression::est_etalee) =>
            {
                let mut couples = types.iter().zip(elements);
                couples.find_map(|(t, x)| self.ecart(t, x))
            }
            ("dictionnaire", Noeud::Dictionnaire(paires), Noeud::Tuple(types)) => {
                let [cle, element] = types.as_slice() else {
                    return None;
                };
                let mut ecrites = paires.iter().filter(|(c, _)| !c.est_etalee());
                ecrites.find_map(|(c, v)| self.ecart(cle, c).or_else(|| self.ecart(element, v)))
            }
            _ => None,
        }?;
        Some(Ecart {
            element: true,
            ..faute
        })
    }

    pub fn annotation(
        &self,
        nom: &str,
        annotation: &Expression,
        valeur: &Expression,
        erreurs: &mut Vec<Erreur>,
    ) {
        if let Some(e) = self.ecart(annotation, valeur) {
            let (attendu, recu) = (e.attendu, e.recu);
            let message = match e.element {
                true => format!("« {nom} » contient {recu} là où {attendu} est annoncé"),
                false => format!("« {nom} » est annoncé {attendu} et reçoit {recu}"),
            };
            erreurs.push(faute(message, e.ou));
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
            let Some(e) = self.ecart(annotation, valeur) else {
                continue;
            };
            if facultatif && !e.element && e.recu == "rien" {
                continue;
            }
            let place = if e.element { "dans" } else { "pour" };
            let message = format!(
                "{}() attend {} {place} « {} » et reçoit {}",
                d.nom, e.attendu, parametre.nom, e.recu
            );
            erreurs.push(faute(message, e.ou));
        }
    }

    pub fn definition(&self, d: &Definition, erreurs: &mut Vec<Erreur>) {
        self.ajouts(&d.parametres, &d.corps, erreurs);
        for p in &d.parametres {
            if let (Some(annotation), Some(defaut)) = (&p.annotation, p.ecrite()) {
                let Some(e) = self.ecart(annotation, defaut) else {
                    continue;
                };
                let (nom, attendu, recu) = (&p.nom, e.attendu, e.recu);
                let message = match e.element {
                    true => {
                        format!("« {nom} » contient {recu} par défaut, là où {attendu} est annoncé")
                    }
                    false if recu == "rien" => continue,
                    false => format!("« {nom} » est annoncé {attendu} et vaut {recu} par défaut"),
                };
                erreurs.push(faute(message, e.ou));
            }
        }
        if let (Some(annotation), Sorte::Fonction | Sorte::Asynchrone) = (&d.retour, d.sorte) {
            self.retours(&d.nom, annotation, &d.corps, erreurs);
        }
    }

    /// Compare chaque `retourner` du corps au type annoncé.
    fn retours(&self, nom: &str, annotation: &Expression, corps: &Bloc, e: &mut Vec<Erreur>) {
        for instruction in corps {
            if let Action::Retourner(Some(valeur)) = &instruction.action {
                if let Some(x) = self.ecart(annotation, valeur) {
                    let place = if x.element { " dans son résultat" } else { "" };
                    let message =
                        format!("{nom}() annonce {}{place} et renvoie {}", x.attendu, x.recu);
                    e.push(faute(message, x.ou));
                }
            }
            for bloc in blocs(&instruction.action) {
                self.retours(nom, annotation, bloc, e);
            }
        }
    }

    /// Ce qu'un bloc ajoute plus loin aux collections qu'il annonce :
    /// `notes.ajouter("dix")` pour `notes: liste[entier]`. Un nom rangé
    /// ailleurs qu'à son annonce n'est plus certain : il est laissé de côté.
    pub fn ajouts(&self, parametres: &[Parametre], corps: &Bloc, erreurs: &mut Vec<Erreur>) {
        let mut annonces: Vec<(&str, Option<&Expression>)> = parametres
            .iter()
            .filter(|p| p.place == Place::Normale)
            .map(|p| (&*p.nom, p.annotation.as_ref()))
            .collect();
        relever(corps, &mut annonces);
        let connu = |v: &Variable| {
            let mut trouves = annonces.iter().filter(|a| *a.0 == *v.nom);
            match (trouves.next(), trouves.next()) {
                (Some((_, Some(t))), None) => Some(*t),
                _ => None,
            }
        };
        self.verifier_les_ajouts(corps, &connu, erreurs);
    }

    fn verifier_les_ajouts<'e>(
        &self,
        corps: &Bloc,
        connu: &dyn Fn(&Variable) -> Option<&'e Expression>,
        erreurs: &mut Vec<Erreur>,
    ) {
        for instruction in corps {
            let ajout = match &instruction.action {
                Action::Expression(e) => ajoute(e).map(|(v, x)| (v, None, x)),
                Action::Affectation(Cible::Element(o, rang), x) => match &o.noeud {
                    Noeud::Nom(v) if !matches!(rang.noeud, Noeud::Tranche(_)) => {
                        Some((v, Some(rang), x))
                    }
                    _ => None,
                },
                _ => None,
            };
            if let Some((v, rang, x)) = ajout {
                if let Some(e) = connu(v).and_then(|t| self.ecart_d_ajout(t, rang, x)) {
                    let message = format!(
                        "« {} » reçoit {} là où {} est annoncé",
                        v.nom, e.recu, e.attendu
                    );
                    erreurs.push(faute(message, e.ou));
                }
            }
            for bloc in blocs(&instruction.action) {
                self.verifier_les_ajouts(bloc, connu, erreurs);
            }
        }
    }

    /// Le même contrôle pour un élément rangé dans une collection annoncée.
    fn ecart_d_ajout(
        &self,
        annotation: &Expression,
        rang: Option<&Expression>,
        valeur: &Expression,
    ) -> Option<Ecart> {
        let Noeud::Element(base, dedans) = &annotation.noeud else {
            return None;
        };
        match (self.ecrit(base)?, &dedans.noeud, rang) {
            ("liste", _, _) => self.ecart(dedans, valeur),
            ("dictionnaire", Noeud::Tuple(types), Some(rang)) => match types.as_slice() {
                [cle, element] => self
                    .ecart(cle, rang)
                    .or_else(|| self.ecart(element, valeur)),
                _ => None,
            },
            _ => None,
        }
    }
}

/// `nom.ajouter(valeur)`.
fn ajoute(e: &Expression) -> Option<(&Variable, &Expression)> {
    let Noeud::Methode(objet, methode, _, arguments) = &e.noeud else {
        return None;
    };
    match (&objet.noeud, &**methode, arguments.valeurs.as_slice()) {
        (Noeud::Nom(v), "ajouter", [Argument::Simple(x)]) => Some((v, x)),
        _ => None,
    }
}

/// Les blocs d'une instruction, sans ceux des fonctions et des classes.
fn blocs(action: &Action) -> Vec<&Bloc> {
    match action {
        Action::Si(branches, sinon) => branches.iter().map(|(_, b)| b).chain(sinon).collect(),
        Action::TantQue(_, b) | Action::Pour(_, _, b) | Action::Avec(_, b) => vec![b],
        Action::Choix(c) => vec![&c.corps],
        Action::Garantir(g) => vec![&g.corps],
        Action::Justifier(corps, _) => vec![corps],
        Action::Essayer(essai) => std::iter::once(&essai.corps)
            .chain(essai.saufs.iter().map(|s| &s.corps))
            .chain(&essai.finalement)
            .collect(),
        _ => Vec::new(),
    }
}

/// Chaque endroit d'un bloc qui donne une valeur à un nom, avec son type écrit.
fn relever<'a>(corps: &'a Bloc, noms: &mut Vec<(&'a str, Option<&'a Expression>)>) {
    fn cible<'a>(c: &'a Cible, noms: &mut Vec<(&'a str, Option<&'a Expression>)>) {
        match c {
            Cible::Nom(v) => noms.push((&v.nom, None)),
            Cible::Plusieurs(cs, _) => cs.iter().for_each(|c| cible(c, noms)),
            Cible::Reste(c) => cible(c, noms),
            Cible::Element(..) | Cible::Attribut(..) => {}
        }
    }
    for instruction in corps {
        match &instruction.action {
            Action::Annotation(v, t, _) => noms.push((&v.nom, Some(t))),
            Action::Affectation(c, _) | Action::Pour(c, _, _) => cible(c, noms),
            Action::Avec(ressources, _) => {
                let cibles = ressources.iter().filter_map(|(_, c)| c.as_ref());
                cibles.for_each(|c| cible(c, noms));
            }
            Action::Emprunter(vs) => noms.extend(vs.iter().map(|v| (&*v.nom, None))),
            _ => {}
        }
        for bloc in blocs(&instruction.action) {
            relever(bloc, noms);
        }
    }
}

fn faute(message: String, e: Etendue) -> Erreur {
    Erreur::nouvelle(Genre::Type, message, e)
        .avec_aide("corrigez la valeur, ou le type écrit dans le programme")
}
