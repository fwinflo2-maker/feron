//! Libère les valeurs qui se désignent entre elles.
//!
//! Le comptage de références ne rend pas un cercle : un parent et son enfant se
//! retiennent l'un l'autre. Ce ramasseur cherche les cercles que plus rien
//! d'autre ne retient, puis les vide.
//!
//! Il compare deux nombres pour chaque valeur : combien de références existent
//! ([`Rc::strong_count`]) et combien viennent des valeurs examinées. S'il y en a
//! davantage, quelqu'un d'autre s'en sert : une variable, un calcul en cours,
//! Python. Une référence oubliée par ce fichier garderait donc une valeur en
//! trop ; elle ne pourrait pas en libérer une de trop.

use crate::internes::Interne;
use crate::monde::Monde;
use crate::valeurs::{demonter, Case, Classe, Dictionnaire, Fonction, Liste, Objet, Tuple, Valeur};
use std::cell::RefCell;
use std::collections::{HashMap, HashSet};
use std::hash::{BuildHasherDefault, Hasher};
use std::rc::{Rc, Weak};

/// Nouvelles valeurs à suivre avant de chercher ce qui a disparu.
const LOT: usize = 2_000;

/// Valeur par laquelle un cercle peut passer.
enum Suspect {
    Objet(Weak<Objet>),
    Case(Weak<RefCell<Option<Valeur>>>),
    Liste(Weak<Liste>),
    Dictionnaire(Weak<Dictionnaire>),
}

/// Valeurs suivies. Un cercle passe toujours par une valeur qui change après sa
/// création : suivre celles-là suffit, les autres se trouvent en chemin.
pub(crate) struct Suspects {
    suivis: Vec<Suspect>,
    /// Nombre de suivis qui déclenche le tri des disparus.
    tri: usize,
    /// Nombre de survivants qui déclenche la recherche des cercles.
    recherche: usize,
}

impl Default for Suspects {
    fn default() -> Self {
        Self {
            suivis: Vec::new(),
            tri: LOT,
            recherche: LOT,
        }
    }
}

impl Suspect {
    fn adresse(&self) -> *const () {
        match self {
            Self::Objet(x) => x.as_ptr().cast(),
            Self::Case(x) => x.as_ptr().cast(),
            Self::Liste(x) => x.as_ptr().cast(),
            Self::Dictionnaire(x) => x.as_ptr().cast(),
        }
    }

    fn vivant(&self) -> bool {
        let references = match self {
            Self::Objet(x) => x.strong_count(),
            Self::Case(x) => x.strong_count(),
            Self::Liste(x) => x.strong_count(),
            Self::Dictionnaire(x) => x.strong_count(),
        };
        references > 0
    }

    fn noeud(&self) -> Option<Noeud> {
        Some(match self {
            Self::Objet(x) => Noeud::Objet(x.upgrade()?),
            Self::Case(x) => Noeud::Case(x.upgrade()?),
            Self::Liste(x) => Noeud::Liste(x.upgrade()?),
            Self::Dictionnaire(x) => Noeud::Dictionnaire(x.upgrade()?),
        })
    }
}

/// Vrai si ranger cette valeur dans une autre peut fermer un cercle.
#[inline]
pub(crate) fn relie(v: &Valeur) -> bool {
    matches!(
        v,
        Valeur::Liste(_)
            | Valeur::Tuple(_)
            | Valeur::Dictionnaire(_)
            | Valeur::Objet(_)
            | Valeur::Fonction(_)
            | Valeur::Formule(_)
            | Valeur::Methode(_)
            | Valeur::Parent(_)
            | Valeur::Classe(_)
            | Valeur::Descripteur(_)
    )
}

impl Suspects {
    pub fn objet(&mut self, o: &Rc<Objet>) {
        self.suivis.push(Suspect::Objet(Rc::downgrade(o)));
    }

    pub fn case(&mut self, c: &Case) {
        self.suivis.push(Suspect::Case(Rc::downgrade(c)));
    }

    /// Une liste ou un dictionnaire qui vient de recevoir une valeur.
    pub fn collection(&mut self, v: &Valeur) {
        let suspect = match v {
            Valeur::Liste(l) => Suspect::Liste(Rc::downgrade(l)),
            Valeur::Dictionnaire(d) => Suspect::Dictionnaire(Rc::downgrade(d)),
            _ => return,
        };
        // Remplir une même liste ne la fait suivre qu'une fois.
        if self.suivis.last().map(Suspect::adresse) != Some(suspect.adresse()) {
            self.suivis.push(suspect);
        }
    }

    #[inline]
    pub fn nombreux(&self) -> bool {
        self.suivis.len() >= self.tri
    }

    /// Oublie ce qui a disparu, et ce qui est suivi plusieurs fois : remplir
    /// deux listes à tour de rôle les note à chaque fois.
    fn trier(&mut self) {
        // La place est prise d'un coup : la table n'est pas refaite en route.
        let mut vus = HashSet::with_capacity_and_hasher(
            self.suivis.len(),
            BuildHasherDefault::<Melange>::default(),
        );
        self.suivis
            .retain(|suspect| suspect.vivant() && vus.insert(suspect.adresse()));
        self.tri = self.suivis.len() * 2 + LOT;
        if self.suivis.capacity() > self.tri * 2 {
            self.suivis.shrink_to(self.tri);
        }
    }
}

/// Valeur examinée. La référence qu'elle tient compte pour une.
#[derive(Clone)]
enum Noeud {
    Objet(Rc<Objet>),
    Case(Case),
    Liste(Rc<Liste>),
    Dictionnaire(Rc<Dictionnaire>),
    Tuple(Rc<Tuple>),
    Fonction(Rc<Fonction>),
    Classe(Rc<Classe>),
    Paire(Rc<(Valeur, Valeur)>),
    Descripteur(Rc<(Interne, Valeur)>),
}

/// Référence d'une valeur à une autre.
enum Lien<'a> {
    Valeur(&'a Valeur),
    Case(&'a Case),
    Classe(&'a Rc<Classe>),
}

impl Lien<'_> {
    /// Adresse de la valeur désignée, si un cercle peut y passer.
    fn adresse(&self) -> Option<*const ()> {
        Some(match self {
            Lien::Case(c) => Rc::as_ptr(c).cast(),
            Lien::Classe(c) => Rc::as_ptr(c).cast(),
            Lien::Valeur(v) => match v {
                Valeur::Objet(x) => Rc::as_ptr(x).cast(),
                Valeur::Liste(x) => Rc::as_ptr(x).cast(),
                Valeur::Dictionnaire(x) => Rc::as_ptr(x).cast(),
                Valeur::Tuple(x) => Rc::as_ptr(x).cast(),
                Valeur::Fonction(x) | Valeur::Formule(x) => Rc::as_ptr(x).cast(),
                Valeur::Classe(x) => Rc::as_ptr(x).cast(),
                Valeur::Methode(x) | Valeur::Parent(x) => Rc::as_ptr(x).cast(),
                Valeur::Descripteur(x) => Rc::as_ptr(x).cast(),
                _ => return None,
            },
        })
    }

    fn noeud(&self) -> Option<Noeud> {
        Some(match self {
            Lien::Case(c) => Noeud::Case((*c).clone()),
            Lien::Classe(c) => Noeud::Classe((*c).clone()),
            Lien::Valeur(v) => match v {
                Valeur::Objet(x) => Noeud::Objet(x.clone()),
                Valeur::Liste(x) => Noeud::Liste(x.clone()),
                Valeur::Dictionnaire(x) => Noeud::Dictionnaire(x.clone()),
                Valeur::Tuple(x) => Noeud::Tuple(x.clone()),
                Valeur::Fonction(x) | Valeur::Formule(x) => Noeud::Fonction(x.clone()),
                Valeur::Classe(x) => Noeud::Classe(x.clone()),
                Valeur::Methode(x) | Valeur::Parent(x) => Noeud::Paire(x.clone()),
                Valeur::Descripteur(x) => Noeud::Descripteur(x.clone()),
                _ => return None,
            },
        })
    }
}

impl Noeud {
    fn references(&self) -> usize {
        match self {
            Self::Objet(x) => Rc::strong_count(x),
            Self::Case(x) => Rc::strong_count(x),
            Self::Liste(x) => Rc::strong_count(x),
            Self::Dictionnaire(x) => Rc::strong_count(x),
            Self::Tuple(x) => Rc::strong_count(x),
            Self::Fonction(x) => Rc::strong_count(x),
            Self::Classe(x) => Rc::strong_count(x),
            Self::Paire(x) => Rc::strong_count(x),
            Self::Descripteur(x) => Rc::strong_count(x),
        }
    }

    /// Vrai si la valeur a un double chez Python : lui seul sait qui s'en sert.
    fn est_ailleurs(&self) -> bool {
        match self {
            Self::Objet(o) => o.ailleurs.get().is_some(),
            Self::Liste(l) => l.1.get().is_some(),
            Self::Dictionnaire(d) => d.1.get().is_some(),
            Self::Classe(c) => c.ailleurs.get().is_some(),
            _ => false,
        }
    }

    /// Montre chaque référence une fois et une seule. Un contenu en cours de
    /// modification n'est pas montré : ce qu'il retient reste donc retenu.
    fn liens(&self, voir: &mut dyn FnMut(Lien<'_>)) {
        match self {
            Self::Objet(o) => {
                voir(Lien::Classe(&o.classe));
                if let Ok(attributs) = o.attributs.try_borrow() {
                    attributs.0.iter().for_each(|(_, v)| voir(Lien::Valeur(v)));
                }
            }
            Self::Case(c) => {
                if let Ok(valeur) = c.try_borrow() {
                    valeur.iter().for_each(|v| voir(Lien::Valeur(v)));
                }
            }
            Self::Liste(l) => {
                if let Ok(elements) = l.0.try_borrow() {
                    elements.iter().for_each(|v| voir(Lien::Valeur(v)));
                }
            }
            Self::Dictionnaire(d) => {
                if let Ok(dico) = d.0.try_borrow() {
                    for (cle, valeur) in dico.paires() {
                        voir(Lien::Valeur(cle));
                        voir(Lien::Valeur(valeur));
                    }
                }
            }
            Self::Tuple(t) => t.0.iter().for_each(|v| voir(Lien::Valeur(v))),
            Self::Fonction(f) => {
                f.captures.iter().for_each(|c| voir(Lien::Case(c)));
                let defauts = f.defauts.iter().flatten();
                defauts.for_each(|v| voir(Lien::Valeur(v)));
                let types = f.annotations.iter();
                types.for_each(|(_, v)| voir(Lien::Valeur(v)));
            }
            Self::Classe(c) => {
                let classes = c.bases.iter().chain(&c.ancetres);
                classes.for_each(|c| voir(Lien::Classe(c)));
                let types = c.annotations.iter();
                types.for_each(|(_, v)| voir(Lien::Valeur(v)));
                if let Ok(membres) = c.membres.try_borrow() {
                    membres.0.iter().for_each(|(_, v)| voir(Lien::Valeur(v)));
                }
            }
            Self::Paire(p) => {
                voir(Lien::Valeur(&p.0));
                voir(Lien::Valeur(&p.1));
            }
            Self::Descripteur(d) => voir(Lien::Valeur(&d.1)),
        }
    }

    /// Retire le contenu, à libérer une fois tous les cercles ouverts.
    fn vider(&self, pile: &mut Vec<Valeur>) {
        match self {
            Self::Objet(o) => {
                if let Ok(mut attributs) = o.attributs.try_borrow_mut() {
                    pile.extend(attributs.0.drain(..).map(|(_, v)| v));
                }
            }
            Self::Case(c) => {
                if let Ok(mut valeur) = c.try_borrow_mut() {
                    pile.extend(valeur.take());
                }
            }
            Self::Liste(l) => {
                if let Ok(mut elements) = l.0.try_borrow_mut() {
                    pile.append(&mut elements);
                }
            }
            Self::Dictionnaire(d) => {
                if let Ok(mut dico) = d.0.try_borrow_mut() {
                    std::mem::take(&mut *dico).vider_dans(pile);
                }
            }
            Self::Classe(c) => {
                if let Ok(mut membres) = c.membres.try_borrow_mut() {
                    pile.extend(membres.0.drain(..).map(|(_, v)| v));
                }
            }
            // Ceux-ci ne changent jamais : un cercle s'ouvre toujours ailleurs.
            Self::Tuple(_) | Self::Fonction(_) | Self::Paire(_) | Self::Descripteur(_) => {}
        }
    }
}

/// Une adresse est déjà unique : la mélanger suffit.
#[derive(Default)]
struct Melange(u64);

impl Hasher for Melange {
    fn finish(&self) -> u64 {
        self.0
    }

    fn write(&mut self, octets: &[u8]) {
        for octet in octets {
            self.0 = (self.0 ^ u64::from(*octet)).wrapping_mul(0x0100_0000_01B3);
        }
    }

    fn write_usize(&mut self, n: usize) {
        let melange = (n as u64 >> 3).wrapping_mul(0x9E37_79B9_7F4A_7C15);
        self.0 = melange ^ (melange >> 32);
    }
}

/// Valeurs examinées, et nombre de références que chacune reçoit des autres.
#[derive(Default)]
struct Examen {
    noeuds: Vec<(Noeud, usize)>,
    rangs: HashMap<*const (), usize, BuildHasherDefault<Melange>>,
    liens: usize,
}

impl Examen {
    fn ajouter(
        &mut self,
        adresse: *const (),
        noeud: impl FnOnce() -> Option<Noeud>,
    ) -> Option<usize> {
        if let Some(rang) = self.rangs.get(&adresse) {
            return Some(*rang);
        }
        let rang = self.noeuds.len();
        self.noeuds.push((noeud()?, 0));
        self.rangs.insert(adresse, rang);
        Some(rang)
    }

    /// Suit toutes les références, à partir des suspects.
    fn parcourir(&mut self) {
        let mut rang = 0;
        while let Some((noeud, _)) = self.noeuds.get(rang) {
            let noeud = noeud.clone();
            if !noeud.est_ailleurs() {
                noeud.liens(&mut |lien| {
                    self.liens += 1;
                    if let Some(adresse) = lien.adresse() {
                        if let Some(cible) = self.ajouter(adresse, || lien.noeud()) {
                            self.noeuds[cible].1 += 1;
                        }
                    }
                });
            }
            rang += 1;
        }
    }

    /// Pour chaque valeur, vrai si le programme peut encore l'atteindre.
    fn atteintes(&self) -> Vec<bool> {
        let mut atteintes = vec![false; self.noeuds.len()];
        let mut pile = Vec::new();
        for (rang, (noeud, internes)) in self.noeuds.iter().enumerate() {
            // L'examen tient lui-même une référence.
            if noeud.est_ailleurs() || noeud.references() > internes + 1 {
                atteintes[rang] = true;
                pile.push(rang);
            }
        }
        while let Some(rang) = pile.pop() {
            let noeud = &self.noeuds[rang].0;
            if noeud.est_ailleurs() {
                continue;
            }
            noeud.liens(&mut |lien| {
                let cible = lien.adresse().and_then(|a| self.rangs.get(&a));
                if let Some(cible) = cible {
                    if !std::mem::replace(&mut atteintes[*cible], true) {
                        pile.push(*cible);
                    }
                }
            });
        }
        atteintes
    }
}

impl Monde {
    /// À appeler de temps en temps : ne cherche des cercles que s'il y a assez
    /// de nouvelles valeurs pour que cela vaille la peine.
    #[inline(never)]
    pub(crate) fn menage(&self) {
        let chercher = {
            let mut suspects = self.suspects.borrow_mut();
            suspects.trier();
            suspects.suivis.len() >= suspects.recherche
        };
        if chercher {
            self.ramasser();
        }
    }

    /// Libère les cercles que plus rien ne retient. Renvoie le nombre de
    /// valeurs libérées.
    pub(crate) fn ramasser(&self) -> usize {
        let mut examen = Examen::default();
        {
            let mut suspects = self.suspects.borrow_mut();
            suspects.suivis.retain(|suspect| {
                let connus = examen.noeuds.len();
                examen.ajouter(suspect.adresse(), || suspect.noeud());
                examen.noeuds.len() > connus
            });
        }
        examen.parcourir();
        let atteintes = examen.atteintes();
        let mut contenu = Vec::new();
        let mut liberees = 0;
        for ((noeud, _), atteinte) in examen.noeuds.iter().zip(&atteintes) {
            if !atteinte {
                noeud.vider(&mut contenu);
                liberees += 1;
            }
        }
        // Libérer un objet Python peut exécuter du code : rien n'est emprunté ici.
        let liens = examen.liens;
        drop(examen);
        demonter(contenu);
        let mut suspects = self.suspects.borrow_mut();
        suspects.trier();
        // La recherche suivante attend assez de nouvelles valeurs pour que son
        // coût reste petit devant celui de leur création.
        suspects.recherche = suspects.suivis.len() * 4 + LOT.max(liens / 4);
        liberees
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn une_valeur_suivie_une_seule_fois() {
        let (a, b) = (Valeur::liste(Vec::new()), Valeur::liste(Vec::new()));
        let mut suspects = Suspects::default();
        for _ in 0..10_000 {
            suspects.collection(&a);
            suspects.collection(&b);
        }
        suspects.trier();
        assert_eq!(suspects.suivis.len(), 2);
        drop(b);
        suspects.trier();
        assert_eq!(suspects.suivis.len(), 1);
    }
}
