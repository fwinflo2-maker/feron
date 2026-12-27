//! Renomme une méthode ou un attribut dans tout le projet.
//!
//! Un membre change dans sa classe et dans celles qui lui sont liées par
//! l'héritage. Pour `x.nom`, il faut encore savoir ce qu'est `x` : le texte le
//! dit souvent (`soi`, `x = Livre()`, `x: Livre`). Sinon, `x.nom` ne change que
//! si aucun autre objet du programme ne peut avoir ce nom.

use super::{meme_fichier, module_fourni, nom_court, voies, Changement, Lu, MembreVu, Projet};
use crate::erreurs::Etendue;
use crate::fournis;
use crate::internes::Methode;
use crate::symboles::{Ajout, Donne, Emploi, Import, Membre, Occurrence, Recepteur, Sorte, Type};
use std::collections::{BTreeMap, BTreeSet, HashMap, HashSet};
use std::path::{Path, PathBuf};
use std::rc::Rc;

/// Le fichier d'une classe, et sa portée dans ce fichier.
type Cle = (PathBuf, usize);

/// Types fournis dont aucun objet n'est écrit par le programme.
const TYPES: [&str; 8] = [
    "texte",
    "entier",
    "décimal",
    "booléen",
    "liste",
    "dictionnaire",
    "tuple",
    "ensemble",
];
/// Attributs des erreurs.
const DES_ERREURS: [&str; 2] = ["message", "args"];
/// Un membre que sa seule classe emploie.
const PRIVES: [&str; 2] = ["privé", "privée"];
/// Ces fonctions prennent le nom d'un membre dans un texte.
const PAR_UN_TEXTE: [&str; 4] = ["getattr", "hasattr", "setattr", "delattr"];
/// Un nom n'est pas importé à travers plus de modules que cela.
const RELAIS_MAX: usize = 16;
/// `a = b`, `b = c`… : une valeur n'est pas suivie plus loin.
const DETOURS_MAX: usize = 16;
/// Au-delà, le programme est trop emmêlé : ce qui reste est inconnu.
const PAS_MAX: usize = 20_000;

/// Une valeur que l'on est en train de suivre, ou ses éléments.
type Suivi = (usize, usize, String, bool);

/// Chemin parcouru pour savoir ce qu'est un objet.
#[derive(Default)]
pub(super) struct Piste {
    en_cours: Vec<Suivi>,
    pas: usize,
}

/// Ce que désigne un nom employé comme une classe.
enum Trouve {
    Classe(Cle),
    /// `texte`, `liste`…
    Type,
    /// Une fonction, un module, ou un nom fourni par Feron.
    Autre,
    Python,
    Inconnu,
}

struct Classe {
    cle: Cle,
    nom: String,
    bases: Vec<Trouve>,
    /// Hors du projet : fournie par Feron, ou venue d'un paquet.
    fournie: bool,
    fiche: bool,
    /// Rang d'une classe de la même famille, le même pour toutes.
    famille: usize,
}

struct Ecrit {
    fichier: usize,
    portee: usize,
    type_: Type,
    garde: bool,
    /// Classe à laquelle il appartient, si elle est certaine.
    classe: Option<usize>,
}

pub(super) struct Classes {
    fichiers: Vec<(PathBuf, Rc<Lu>)>,
    /// Les fichiers du projet viennent d'abord.
    du_projet: usize,
    liste: Vec<Classe>,
    rangs: HashMap<Cle, usize>,
    /// Module qui n'est pas écrit en Feron.
    python: Option<String>,
    ecrits: HashMap<String, Vec<Ecrit>>,
}

/// Ce qu'est un objet, d'après le texte du programme.
#[derive(Clone, Copy)]
enum Nature {
    De(usize),
    /// Une valeur de Feron ou un module.
    Dehors,
    Inconnue,
}

#[derive(PartialEq)]
enum Avis {
    Oui,
    Non,
    Doute,
}

fn est_special(nom: &str) -> bool {
    nom.starts_with("__") || nom == "constructeur"
}

impl Classes {
    /// Rang de la classe dont `soi` est l'objet, dans ce fichier.
    fn de_soi(&self, fichier: usize, portee: usize) -> Option<usize> {
        let (chemin, lu) = &self.fichiers[fichier];
        self.rang(chemin, lu.symboles.classe_de_soi(portee)?)
    }

    fn rang(&self, chemin: &Path, portee: usize) -> Option<usize> {
        self.rangs.get(&(chemin.to_path_buf(), portee)).copied()
    }

    fn famille(&self, rang: usize) -> impl Iterator<Item = &Classe> {
        let famille = self.liste[rang].famille;
        self.liste.iter().filter(move |c| c.famille == famille)
    }

    /// Classes hors du projet dont cette famille hérite.
    fn ancetres(&self, famille: usize) -> BTreeSet<usize> {
        let mut vus = BTreeSet::new();
        let mut reste: Vec<&Classe> = self.famille(famille).collect();
        while let Some(c) = reste.pop() {
            for b in &c.bases {
                let Trouve::Classe(cle) = b else { continue };
                let Some(r) = self.rangs.get(cle).copied() else {
                    continue;
                };
                if self.liste[r].fournie && vus.insert(r) {
                    reste.push(&self.liste[r]);
                }
            }
        }
        vus
    }

    /// Une classe de cette famille dont une base n'est pas connue.
    fn obscure(&self, famille: usize) -> Option<(&Classe, &Trouve)> {
        let ancetres = self.ancetres(famille).into_iter().map(|r| &self.liste[r]);
        self.famille(famille).chain(ancetres).find_map(|c| {
            let floue = |b: &&Trouve| match b {
                Trouve::Python | Trouve::Inconnu => true,
                Trouve::Classe(cle) => !self.rangs.contains_key(cle),
                _ => false,
            };
            Some((c, c.bases.iter().find(floue)?))
        })
    }

    /// Classes qui donnent ce membre à leurs objets. Avec `lues`, celles qui
    /// l'emploient par `soi` comptent aussi.
    fn qui_ont(&self, nom: &str, lues: bool) -> BTreeSet<usize> {
        let mut rangs = BTreeSet::new();
        for (f, (chemin, lu)) in self.fichiers.iter().enumerate() {
            let s = &lu.symboles;
            let ecrites = s.occurrences.iter();
            let ecrites = ecrites.filter(|o| o.nom == nom && o.ecrite.is_some());
            rangs.extend(ecrites.filter_map(|o| self.rang(chemin, o.portee)));
            let de_soi = s.membres.iter().filter(|m| {
                let ici = m.recepteur == Recepteur::Noms && m.objet == "soi";
                ici && m.nom == nom && (lues || m.ecrit.is_some())
            });
            rangs.extend(de_soi.filter_map(|m| self.de_soi(f, m.portee)));
        }
        rangs
    }

    fn avis(&self, famille: usize, nature: Nature) -> Avis {
        match nature {
            Nature::Dehors => Avis::Non,
            Nature::Inconnue => Avis::Doute,
            Nature::De(r) if self.liste[r].famille == self.liste[famille].famille => Avis::Oui,
            // Un objet du projet peut se présenter comme sa classe fournie.
            Nature::De(r) if self.liste[r].fournie => match self.ancetres(famille).contains(&r) {
                true => Avis::Doute,
                false => Avis::Non,
            },
            Nature::De(r) => match self.obscure(r) {
                Some((_, Trouve::Python)) | None => Avis::Non,
                Some(_) => Avis::Doute,
            },
        }
    }

    /// Vrai si un objet de cette nature peut avoir les attributs de la famille.
    fn proche(&self, famille: Option<usize>, nature: Nature) -> bool {
        match (famille, nature) {
            (_, Nature::Dehors) => false,
            (Some(f), Nature::De(r)) => self.liste[r].famille == f,
            _ => true,
        }
    }

    /// Vrai si une autre partie du programme peut changer cette liste.
    fn fuit(&self, fichier: usize, portee: usize, emploi: &Emploi) -> bool {
        match emploi {
            Emploi::Sur => false,
            Emploi::Fuite => true,
            // Les fonctions de Feron ne changent pas ce qu'elles reçoivent.
            Emploi::Donne(f) => self.fichiers[fichier]
                .1
                .symboles
                .chercher(f, portee)
                .is_some(),
        }
    }

    /// La nature commune à toutes, s'il y en a une.
    fn ensemble(&self, natures: impl IntoIterator<Item = Nature>) -> Nature {
        let mut natures = natures.into_iter();
        let Some(premiere) = natures.next() else {
            return Nature::Inconnue;
        };
        let memes = natures.all(|n| match (premiere, n) {
            (Nature::De(a), Nature::De(b)) => self.liste[a].famille == self.liste[b].famille,
            (Nature::Dehors, Nature::Dehors) => true,
            _ => false,
        });
        match memes {
            true => premiere,
            false => Nature::Inconnue,
        }
    }
}

impl Projet<'_> {
    /// Fichiers d'un module, tels que le projet les nomme.
    fn vers(&mut self, depuis: &Path, module: &str) -> Vec<PathBuf> {
        if module_fourni(depuis) {
            return fournis::chemin(module).into_iter().collect();
        }
        let trouves = self.modules(depuis, module).into_iter();
        trouves
            .map(|f| match module_fourni(&f) {
                true => f,
                false => self.du_projet(&f).ok().flatten().unwrap_or(f),
            })
            .collect()
    }

    /// Lit toutes les classes que le projet emploie.
    pub(super) fn classes(&mut self, nom: &str) -> Result<Rc<Classes>, String> {
        if let Some(c) = &self.classes {
            return Ok(c.clone());
        }
        let mut chemins = Vec::new();
        for f in self.fichiers()? {
            // Une classe que l'on ne peut pas lire peut hériter de celle-ci.
            let utile = [nom, "classe", "interface", "fiche", "énumération"];
            match self.lire(&f) {
                Ok(_) => chemins.push(f),
                Err(e) if utile.iter().any(|mot| self.contient(&f, &[mot])) => return Err(e),
                Err(_) => {}
            }
        }
        let du_projet = chemins.len();
        let mut python = None;
        let mut suivant = 0;
        while let Some(chemin) = chemins.get(suivant).cloned() {
            suivant += 1;
            let lu = self.lire(&chemin)?;
            for i in &lu.symboles.imports {
                let voies = voies(i);
                let modules = voies.iter().map(|v| v.module.as_str());
                let mut trouves = Vec::new();
                for module in modules.chain([i.module.as_str()]) {
                    trouves.extend(self.vers(&chemin, module));
                }
                if trouves.is_empty() && !module_fourni(&chemin) {
                    python.get_or_insert(i.module.clone());
                }
                for f in trouves {
                    if !chemins.iter().any(|c| meme_fichier(c, &f)) && self.lire(&f).is_ok() {
                        chemins.push(f);
                    }
                }
            }
        }
        let mut fichiers = Vec::new();
        for chemin in chemins {
            let lu = self.lire(&chemin)?;
            fichiers.push((chemin, lu));
        }
        let mut c = Classes {
            fichiers,
            du_projet,
            liste: Vec::new(),
            rangs: HashMap::new(),
            python,
            ecrits: HashMap::new(),
        };
        self.ranger_les_classes(&mut c);
        c.ranger_les_ecrits();
        let c = Rc::new(c);
        self.classes = Some(c.clone());
        Ok(c)
    }

    fn ranger_les_classes(&mut self, c: &mut Classes) {
        for (f, (chemin, lu)) in c.fichiers.iter().enumerate() {
            let s = &lu.symboles;
            for (portee, p) in s.portees.iter().enumerate().filter(|(_, p)| p.classe) {
                let nom = p.definition.map(|d| s.occurrences[d].nom.clone());
                let dehors = p.parent.unwrap_or(0);
                let bases = p.bases.iter();
                let bases = bases.map(|b| self.classe_nommee(chemin, dehors, b, RELAIS_MAX));
                let rang = c.liste.len();
                c.rangs.insert((chemin.clone(), portee), rang);
                c.liste.push(Classe {
                    cle: (chemin.clone(), portee),
                    nom: nom.unwrap_or_default(),
                    bases: bases.collect(),
                    fournie: f >= c.du_projet,
                    fiche: p.fiche,
                    famille: rang,
                });
            }
        }
        // Chaque lien donne aux deux familles le même numéro.
        for rang in 0..c.liste.len() {
            let bases: Vec<usize> = (c.liste[rang].bases.iter())
                .filter_map(|b| match b {
                    Trouve::Classe(cle) => c.rangs.get(cle).copied(),
                    _ => None,
                })
                .collect();
            for base in bases {
                if c.liste[rang].fournie || c.liste[base].fournie {
                    continue;
                }
                let (a, b) = (c.liste[rang].famille, c.liste[base].famille);
                let memes = c.liste.iter_mut().filter(|x| x.famille == b);
                memes.for_each(|x| x.famille = a);
            }
        }
    }

    /// Ce que désigne `a.b.Nom`, écrit dans cette portée.
    fn classe_nommee(&mut self, depuis: &Path, portee: usize, nom: &str, reste: usize) -> Trouve {
        let Ok(lu) = self.lire(depuis) else {
            return Trouve::Inconnu;
        };
        let s = &lu.symboles;
        let (tete, dernier) = match nom.rsplit_once('.') {
            Some((tete, dernier)) => (Some(tete), dernier),
            None => (None, nom),
        };
        let premier = nom.split('.').next().unwrap_or_default();
        let Some(origine) = s.chercher(premier, portee) else {
            return match tete {
                None if TYPES.contains(&nom) => Trouve::Type,
                None => Trouve::Autre,
                Some(_) => Trouve::Inconnu,
            };
        };
        let ecrit = |o: &Occurrence| {
            o.nom == premier && o.ecrite.is_some() && s.chercher(premier, o.portee) == Some(origine)
        };
        let places: Vec<usize> = (0..s.occurrences.len())
            .filter(|i| ecrit(&s.occurrences[*i]))
            .collect();
        let toutes = |sorte| {
            places
                .iter()
                .all(|i| s.occurrences[*i].ecrite == Some(sorte))
        };
        if toutes(Sorte::Fonction) && tete.is_none() {
            return Trouve::Autre;
        }
        if places.len() != 1 && !toutes(Sorte::Module) {
            return Trouve::Inconnu;
        }
        if toutes(Sorte::Classe) {
            let mut portees = s.portees.iter();
            let classe = portees.position(|p| p.classe && p.definition == Some(places[0]));
            return match classe.filter(|_| tete.is_none()) {
                Some(classe) => Trouve::Classe((depuis.to_path_buf(), classe)),
                None => Trouve::Inconnu,
            };
        }
        for i in s.imports.iter().filter(|i| i.nom == premier) {
            let Some(tete) = tete else {
                return match &i.membre {
                    Some(membre) => self.classe_importee(depuis, &i.module, membre, reste),
                    None => Trouve::Autre,
                };
            };
            if let Some(voie) = voies(i).into_iter().find(|v| v.objet == tete) {
                return self.classe_importee(depuis, &voie.module, dernier, reste);
            }
        }
        Trouve::Inconnu
    }

    fn classe_importee(&mut self, depuis: &Path, module: &str, nom: &str, reste: usize) -> Trouve {
        let trouves = self.vers(depuis, module);
        let [fichier] = trouves.as_slice() else {
            let sous_module = !self.vers(depuis, &format!("{module}.{nom}")).is_empty();
            return match trouves.is_empty() {
                true if sous_module => Trouve::Autre,
                true => Trouve::Python,
                false => Trouve::Inconnu,
            };
        };
        if fournis::module(fichier).is_some_and(|m| fournis::natives(m).any(|(n, _)| n == nom)) {
            return Trouve::Autre;
        }
        let donne = self.lire(fichier).is_ok_and(|lu| {
            let mut occurrences = lu.symboles.occurrences.iter();
            occurrences.any(|o| o.portee == 0 && o.ecrite.is_some() && o.nom == nom)
        });
        match donne && reste > 0 {
            true => self.classe_nommee(fichier, 0, nom, reste - 1),
            false => Trouve::Inconnu,
        }
    }

    /// Ce que vaut une valeur de ce type ; rien si elle n'apprend rien.
    fn nature_du_type(
        &mut self,
        c: &Classes,
        fichier: usize,
        portee: usize,
        type_: &Type,
    ) -> Option<Nature> {
        let nom = match type_ {
            Type::Inchange => return None,
            Type::Inconnu => return Some(Nature::Inconnue),
            Type::Fourni | Type::Liste(..) => return Some(Nature::Dehors),
            Type::Ajoute(_) => return None,
            Type::Valeur(nom) => return self.suivre(c, fichier, portee, nom, false),
            Type::Element(nom) => return self.suivre(c, fichier, portee, nom, true),
            Type::Classe(nom) => nom,
        };
        let trouve = self.classe_nommee(&c.fichiers[fichier].0, portee, nom, RELAIS_MAX);
        Some(match trouve {
            Trouve::Classe(cle) => c
                .rangs
                .get(&cle)
                .map_or(Nature::Inconnue, |r| Nature::De(*r)),
            Trouve::Type => Nature::Dehors,
            _ => Nature::Inconnue,
        })
    }

    /// Ce que contient une valeur de ce type ; rien si elle n'apprend rien.
    fn elements_du_type(
        &mut self,
        c: &Classes,
        fichier: usize,
        portee: usize,
        type_: &Type,
    ) -> Option<Nature> {
        match type_ {
            Type::Inchange => None,
            Type::Ajoute(t) => self.elements_du_type(c, fichier, portee, t),
            Type::Valeur(nom) => self.suivre(c, fichier, portee, nom, true),
            Type::Liste(types, _) => {
                let mut natures = Vec::new();
                for t in types {
                    natures.extend(self.nature_du_type(c, fichier, portee, t));
                }
                (!natures.is_empty()).then(|| c.ensemble(natures))
            }
            _ => Some(Nature::Inconnue),
        }
    }

    /// Ce qu'est `a.b`, ou ce qu'il contient ; rien si on le cherche déjà.
    fn suivre(
        &mut self,
        c: &Classes,
        fichier: usize,
        portee: usize,
        nom: &str,
        elements: bool,
    ) -> Option<Nature> {
        let suivi = (fichier, portee, nom.to_string(), elements);
        if self.piste.en_cours.contains(&suivi) {
            return None;
        }
        if self.piste.en_cours.len() >= DETOURS_MAX || self.piste.pas >= PAS_MAX {
            return Some(Nature::Inconnue);
        }
        self.piste.pas += 1;
        self.piste.en_cours.push(suivi);
        let nature = match elements {
            true => self.elements_des_noms(c, fichier, portee, nom),
            false => self.nature_des_noms(c, fichier, portee, nom),
        };
        self.piste.en_cours.pop();
        Some(nature)
    }

    /// Ce que contient la liste `a.b`, d'après tout ce que le projet y range.
    fn elements_des_noms(
        &mut self,
        c: &Classes,
        fichier: usize,
        portee: usize,
        objet: &str,
    ) -> Nature {
        let Some((avant, nom)) = objet.rsplit_once('.') else {
            return self.elements_de_la_variable(c, fichier, portee, objet);
        };
        let famille = match self.nature_des_noms(c, fichier, portee, avant) {
            Nature::De(r) => Some(c.liste[r].famille),
            Nature::Inconnue if c.python.is_none() => None,
            _ => return Nature::Inconnue,
        };
        let ecrits = c.ecrits_de(nom, famille);
        let mut natures = Vec::new();
        for e in &ecrits {
            natures.extend(self.elements_du_type(c, e.fichier, e.portee, &e.type_));
        }
        let annoncee = ecrits
            .iter()
            .any(|e| matches!(e.type_, Type::Liste(_, true)));
        for (f, (chemin, lu)) in c.fichiers[..c.du_projet].iter().enumerate() {
            let s = &lu.symboles;
            for a in s.ajouts.iter().filter(|a| a.nom == nom) {
                if let Some(nature) = self.avant_l_ajout(c, f, a) {
                    if c.proche(famille, nature) {
                        natures.extend(self.elements_du_type(c, f, a.portee, &a.type_));
                    }
                }
            }
            if annoncee {
                continue;
            }
            for m in s
                .membres
                .iter()
                .filter(|m| m.nom == nom && m.ecrit.is_none())
            {
                if c.fuit(f, m.portee, &m.emploi) && c.proche(famille, self.nature(c, f, m)) {
                    return Nature::Inconnue;
                }
            }
            // Dans le corps de la classe, l'attribut se lit par son seul nom.
            let lus = s
                .occurrences
                .iter()
                .filter(|o| o.nom == nom && o.ecrite.is_none());
            for o in lus.filter(|o| c.fuit(f, o.portee, &o.emploi)) {
                let classe = s.origine(o).and_then(|p| c.rang(chemin, p));
                if classe.is_some_and(|r| c.proche(famille, Nature::De(r))) {
                    return Nature::Inconnue;
                }
            }
        }
        c.ensemble(natures)
    }

    /// Ce qu'est `a` dans `a.livres.ajouter(x)` ; rien pour `livres.ajouter(x)`.
    fn avant_l_ajout(&mut self, c: &Classes, fichier: usize, a: &Ajout) -> Option<Nature> {
        match a.objet.rsplit_once('.') {
            Some((avant, _)) => Some(self.nature_des_noms(c, fichier, a.portee, avant)),
            None => a.objet.is_empty().then_some(Nature::Inconnue),
        }
    }

    fn elements_de_la_variable(
        &mut self,
        c: &Classes,
        fichier: usize,
        portee: usize,
        nom: &str,
    ) -> Nature {
        let s = &c.fichiers[fichier].1.symboles;
        let Some(origine) = s.chercher(nom, portee) else {
            return Nature::Inconnue;
        };
        let siennes = s.occurrences.iter();
        let siennes = siennes.filter(|o| o.nom == nom && s.origine(o) == Some(origine));
        let (mut natures, mut annoncee, mut fuit) = (Vec::new(), false, false);
        for o in siennes {
            if o.ecrite.is_some() {
                annoncee |= matches!(o.type_, Type::Liste(_, true));
                natures.extend(self.elements_du_type(c, fichier, o.portee, &o.type_));
            } else {
                fuit |= c.fuit(fichier, o.portee, &o.emploi);
            }
        }
        for a in s.ajouts.iter().filter(|a| a.objet == nom) {
            if s.chercher(nom, a.portee) == Some(origine) {
                natures.extend(self.elements_du_type(c, fichier, a.portee, &a.type_));
            }
        }
        // Une variable du module se change aussi depuis un autre fichier.
        if origine == 0 {
            for e in c.ecrits.get(nom).into_iter().flatten() {
                if e.classe.is_none() {
                    natures.extend(self.elements_du_type(c, e.fichier, e.portee, &e.type_));
                }
            }
            for (f, (_, lu)) in c.fichiers[..c.du_projet].iter().enumerate() {
                let autre = &lu.symboles;
                for a in autre.ajouts.iter().filter(|a| a.nom == nom) {
                    if !matches!(self.avant_l_ajout(c, f, a), None | Some(Nature::De(_))) {
                        natures.extend(self.elements_du_type(c, f, a.portee, &a.type_));
                    }
                }
                let pris = |i: &Import| i.membre.as_deref() == Some(nom);
                fuit |= f != fichier && autre.imports.iter().any(pris);
                for m in autre.membres.iter().filter(|m| m.nom == nom) {
                    fuit |= m.ecrit.is_none()
                        && c.fuit(f, m.portee, &m.emploi)
                        && !matches!(self.nature(c, f, m), Nature::De(_));
                }
            }
        }
        match fuit && !annoncee {
            true => Nature::Inconnue,
            false => c.ensemble(natures),
        }
    }

    /// Ce qu'est l'objet placé avant le point.
    fn nature(&mut self, c: &Classes, fichier: usize, m: &Membre) -> Nature {
        let (chemin, lu) = &c.fichiers[fichier];
        let rang = |r: Option<usize>| r.map_or(Nature::Inconnue, Nature::De);
        match &m.recepteur {
            Recepteur::Fourni => Nature::Dehors,
            Recepteur::Autre => Nature::Inconnue,
            Recepteur::Element(nom) => {
                let nature = self.suivre(c, fichier, m.portee, nom, true);
                nature.unwrap_or(Nature::Inconnue)
            }
            Recepteur::Appel(nom) if nom == "parent" => {
                let classe = lu.symboles.classe_autour(m.portee);
                rang(classe.and_then(|p| c.rang(chemin, p)))
            }
            Recepteur::Appel(nom) => {
                let type_ = Type::Classe(nom.clone());
                let nature = self.nature_du_type(c, fichier, m.portee, &type_);
                nature.unwrap_or(Nature::Inconnue)
            }
            Recepteur::Noms if m.objet.is_empty() => Nature::Inconnue,
            Recepteur::Noms => self.nature_des_noms(c, fichier, m.portee, &m.objet),
        }
    }

    /// Ce que désigne `a.b.c`.
    fn nature_des_noms(
        &mut self,
        c: &Classes,
        fichier: usize,
        portee: usize,
        objet: &str,
    ) -> Nature {
        let (chemin, lu) = &c.fichiers[fichier];
        let s = &lu.symboles;
        if objet == "soi" {
            if let Some(r) = c.de_soi(fichier, portee) {
                return Nature::De(r);
            }
        }
        let premier = objet.split('.').next().unwrap_or_default();
        let origine = s.chercher(premier, portee);
        let importe = origine.is_some_and(|p| {
            let mut occurrences = s.occurrences.iter();
            occurrences.any(|o| {
                let import = |i: &Import| i.nom == premier;
                o.portee == p
                    && o.nom == premier
                    && o.ecrite.is_some()
                    && s.imports.iter().any(import)
            })
        });
        if importe {
            for voie in s.imports.iter().flat_map(voies) {
                if voie.objet == objet && !self.vers(chemin, &voie.module).is_empty() {
                    return Nature::Dehors;
                }
            }
            if self.par_un_autre(chemin, s, objet) {
                return Nature::Dehors;
            }
        }
        if origine.is_some() {
            match self.classe_nommee(chemin, portee, objet, RELAIS_MAX) {
                Trouve::Classe(cle) => {
                    return c
                        .rangs
                        .get(&cle)
                        .map_or(Nature::Inconnue, |r| Nature::De(*r))
                }
                Trouve::Autre => return Nature::Dehors,
                _ => {}
            }
        }
        let Some((avant, dernier)) = objet.rsplit_once('.') else {
            return self.nature_de_la_variable(c, fichier, objet, origine);
        };
        let famille = match self.nature_des_noms(c, fichier, portee, avant) {
            Nature::De(r) => Some(c.liste[r].famille),
            Nature::Inconnue if c.python.is_none() => None,
            _ => return Nature::Inconnue,
        };
        self.nature_de_l_attribut(c, dernier, famille)
    }

    fn nature_de_la_variable(
        &mut self,
        c: &Classes,
        fichier: usize,
        nom: &str,
        origine: Option<usize>,
    ) -> Nature {
        let Some(origine) = origine else {
            return Nature::Inconnue;
        };
        let s = &c.fichiers[fichier].1.symboles;
        let mut natures = Vec::new();
        for o in s.occurrences.iter().filter(|o| o.nom == nom) {
            if o.ecrite.is_some() && s.origine(o) == Some(origine) {
                natures.extend(self.nature_du_type(c, fichier, o.portee, &o.type_));
            }
        }
        // `module.nom = valeur`, depuis un autre fichier.
        if origine == 0 {
            for e in c.ecrits.get(nom).into_iter().flatten() {
                if e.classe.is_none() {
                    natures.extend(self.nature_du_type(c, e.fichier, e.portee, &e.type_));
                }
            }
        }
        c.ensemble(natures)
    }

    /// Ce que contient cet attribut, d'après tout ce que le projet y range.
    fn nature_de_l_attribut(&mut self, c: &Classes, nom: &str, famille: Option<usize>) -> Nature {
        let mut natures = Vec::new();
        for e in c.ecrits_de(nom, famille) {
            natures.extend(self.nature_du_type(c, e.fichier, e.portee, &e.type_));
        }
        c.ensemble(natures)
    }

    /// La famille du membre placé sous le curseur.
    pub(super) fn famille_du_membre(&mut self, chemin: &Path, m: &Membre) -> Result<usize, String> {
        let c = self.classes(&m.nom)?;
        let absent = || {
            let nom = &m.nom;
            format!("« {nom} » n'est pas parmi les membres d'une classe de ce projet")
        };
        let ont = c.qui_ont(&m.nom, false);
        let mut familles: Vec<usize> = ont
            .into_iter()
            .filter(|r| !c.liste[*r].fournie)
            .map(|r| c.liste[r].famille)
            .collect();
        familles.sort_unstable();
        familles.dedup();
        let fichiers = c.fichiers.iter();
        let ici = fichiers.enumerate().find_map(|(f, (autre, lu))| {
            let mut membres = lu.symboles.membres.iter();
            let place = membres.position(|x| x.place == m.place)?;
            meme_fichier(autre, chemin).then_some((f, place))
        });
        let Some((fichier, place)) = ici else {
            return Err(absent());
        };
        let lu = c.fichiers[fichier].1.clone();
        match self.nature(&c, fichier, &lu.symboles.membres[place]) {
            Nature::De(r) if familles.contains(&c.liste[r].famille) => Ok(c.liste[r].famille),
            Nature::Inconnue => match familles.as_slice() {
                [] => Err(absent()),
                [seule] => Ok(*seule),
                _ => Err(format!(
                    "plusieurs classes ont « {} » : placez le curseur là où il est défini",
                    m.nom
                )),
            },
            _ => Err(absent()),
        }
    }

    /// Ce que l'on peut écrire après `objet.` à cette ligne ; rien si le
    /// texte ne dit pas de quelle classe est l'objet.
    pub(super) fn membres_visibles(&mut self, ligne: usize, objet: &str) -> Option<Vec<MembreVu>> {
        // Une classe illisible ailleurs n'empêche pas de répondre ici.
        let c = self.classes("classe").ok()?;
        let depart = self.depart;
        let mut fichiers = c.fichiers.iter();
        let fichier = fichiers.position(|(f, _)| meme_fichier(f, depart))?;
        let s = &c.fichiers[fichier].1.symboles;
        let portee = s.portee_a(ligne);
        let nom = objet.trim_end_matches(['(', ')', '[', ']']);
        let autour = s.classe_autour(portee);
        let autour = autour.and_then(|p| c.rang(&c.fichiers[fichier].0, p));
        let nature = match &objet[nom.len()..] {
            "" => self.nature_des_noms(&c, fichier, portee, nom),
            "()" if nom == "parent" => Nature::De(autour?),
            "()" => self.nature_du_type(&c, fichier, portee, &Type::Classe(nom.into()))?,
            _ => self.suivre(&c, fichier, portee, nom, true)?,
        };
        let Nature::De(rang) = nature else {
            return None;
        };
        // La classe, puis celles dont elle hérite : la plus proche l'emporte.
        let mut rangs = vec![rang];
        let mut suivant = 0;
        let mut vus: Vec<MembreVu> = Vec::new();
        while let Some(r) = rangs.get(suivant).copied() {
            suivant += 1;
            for base in &c.liste[r].bases {
                match base {
                    Trouve::Classe(cle) => {
                        let base = c.rangs.get(cle).copied();
                        rangs.extend(base.filter(|b| !rangs.contains(b)));
                    }
                    // `Erreur` et les siennes.
                    Trouve::Autre => vus.push(MembreVu {
                        nom: DES_ERREURS[0].into(),
                        methode: false,
                        ecrit: String::new(),
                    }),
                    _ => {}
                }
            }
            if objet == "parent()" && r == rang {
                continue;
            }
            vus.extend(c.siens(r, autour == Some(r)));
        }
        if c.liste[rang].fiche {
            vus.push(MembreVu {
                nom: "avec".into(),
                methode: true,
                ecrit: String::new(),
            });
        }
        let mut noms = HashSet::new();
        vus.retain(|m| noms.insert(m.nom.clone()));
        Some(vus)
    }

    /// La famille de la classe qui a cette portée.
    pub(super) fn famille_de_la_classe(
        &mut self,
        chemin: &Path,
        portee: usize,
        nom: &str,
    ) -> Result<usize, String> {
        let c = self.classes(nom)?;
        let mut liste = c.liste.iter();
        let classe = liste.find(|x| x.cle.1 == portee && meme_fichier(&x.cle.0, chemin));
        classe
            .map(|x| x.famille)
            .ok_or_else(|| "classe inconnue".into())
    }

    /// Refuse un nom que ces classes emploient déjà.
    pub(super) fn membre_libre(&mut self, famille: usize, mot: &str) -> Result<(), String> {
        if est_special(mot) {
            return Err(format!("« {mot} » a un sens particulier dans une classe"));
        }
        let c = self.classes(mot)?;
        let ancetres = c.ancetres(famille);
        let fiche = c.famille(famille).any(|x| x.fiche) && mot == "avec";
        let mut prises = c.qui_ont(mot, true).into_iter();
        let prise = prises
            .find(|r| c.liste[*r].famille == c.liste[famille].famille || ancetres.contains(r));
        match prise.or(fiche.then_some(famille)) {
            Some(r) => Err(format!(
                "la classe {} emploie déjà un membre « {mot} »",
                c.liste[r].nom
            )),
            None => Ok(()),
        }
    }

    /// Toutes les places du membre, fichier par fichier.
    pub(super) fn changer_le_membre(
        &mut self,
        nom: &str,
        famille: usize,
    ) -> Result<Vec<Changement>, String> {
        if est_special(nom) {
            return Err(format!("« {nom} » est un nom de Feron, il ne change pas"));
        }
        let c = self.classes(nom)?;
        if let Some((classe, base)) = c.obscure(famille) {
            let raison = match base {
                Trouve::Python => "d'une classe qui n'est pas écrite en Feron",
                _ => "d'une classe que l'on ne retrouve pas",
            };
            return Err(format!(
                "{} hérite {raison} : « {nom} » peut y servir ; changez-le à la main",
                classe.nom
            ));
        }
        let ancetres = c.ancetres(famille);
        let employe = c.qui_ont(nom, true);
        if let Some(r) = ancetres.intersection(&employe).next() {
            return Err(format!(
                "« {nom} » sert aussi à la classe {}, qui n'est pas dans ce projet",
                c.liste[*r].nom
            ));
        }
        let erreur = c.famille(famille).any(|x| {
            x.bases.iter().any(|b| matches!(b, Trouve::Autre)) && DES_ERREURS.contains(&nom)
        });
        if erreur {
            return Err(format!("« {nom} » est fourni par Feron"));
        }
        c.par_un_texte(nom)?;
        let ont = c.qui_ont(nom, false);
        let rivale = ont
            .iter()
            .find(|r| c.liste[**r].famille != c.liste[famille].famille);
        let doute = if Methode::depuis_nom(nom).is_some() || DES_ERREURS.contains(&nom) {
            Some(format!(
                "des valeurs fournies par Feron ont aussi « {nom} »"
            ))
        } else if let Some(r) = rivale {
            Some(format!("{} a aussi un membre de ce nom", c.liste[*r].nom))
        } else {
            let module = c.python.as_ref();
            module.map(|m| format!("ce projet emploie « {m} », qui n'est pas écrit en Feron"))
        };
        // Une classe dont aucune autre du projet n'est la base accepte ses héritières.
        let premiere = c.famille(famille).find(|x| {
            let du_projet = |b: &Trouve| match b {
                Trouve::Classe(cle) => c.rangs.get(cle).is_some_and(|r| !c.liste[*r].fournie),
                _ => false,
            };
            !x.bases.iter().any(du_projet)
        });
        let conseillee = &premiere.unwrap_or(&c.liste[famille]).nom;
        let mut places: BTreeMap<PathBuf, Vec<Etendue>> = BTreeMap::new();
        for (fichier, (chemin, lu)) in c.fichiers.iter().enumerate() {
            let s = &lu.symboles;
            let douter = |ecrit: String, place: Etendue| match &doute {
                None => Ok(()),
                Some(raison) => Err(format!(
                    "dans {}, ligne {}, on ne sait pas de quelle classe est « {ecrit} », et \
                     {raison} ; indiquez un type, comme (x: {classe}) ou (l: liste[{classe}]), ou \
                     changez ce nom à la main",
                    nom_court(chemin),
                    place.ligne,
                    classe = conseillee,
                )),
            };
            let montrer = |m: &Membre| match (m.objet.as_str(), m.voisin.as_str()) {
                ("", "") => format!("….{nom}"),
                ("", voisin) => format!("….{voisin}.{nom}"),
                (objet, _) => format!("{objet}.{nom}"),
            };
            if fichier >= c.du_projet {
                let connu = ont.iter().any(|r| c.liste[*r].fournie);
                for m in s.membres.iter().filter(|m| m.nom == nom && !connu) {
                    if Methode::depuis_nom(nom).is_none()
                        && c.avis(famille, self.nature(&c, fichier, m)) == Avis::Doute
                    {
                        return Err(format!(
                            "le module {} emploie aussi « {nom} » ; changez-le à la main",
                            nom_court(chemin)
                        ));
                    }
                }
                continue;
            }
            let mut ici = Vec::new();
            let siennes: HashSet<usize> = (0..s.portees.len())
                .filter(|p| {
                    let rang = c.rang(chemin, *p);
                    rang.is_some_and(|r| c.liste[r].famille == c.liste[famille].famille)
                })
                .collect();
            for o in s.occurrences.iter().filter(|o| o.nom == nom) {
                if s.origine(o).is_some_and(|p| siennes.contains(&p)) {
                    ici.push(o.etendue);
                }
            }
            for m in s.membres.iter().filter(|m| m.nom == nom) {
                match c.avis(famille, self.nature(&c, fichier, m)) {
                    Avis::Oui => ici.push(m.place),
                    Avis::Non => {}
                    Avis::Doute => {
                        douter(montrer(m), m.place)?;
                        ici.push(m.place);
                    }
                }
            }
            if c.famille(famille).any(|x| x.fiche) {
                for d in s.donnes.iter().filter(|d| d.nom == nom || d.nom == "**") {
                    let avis = self.avis_de_l_appel(&c, famille, fichier, d);
                    if avis == Avis::Non {
                        continue;
                    }
                    if d.nom == "**" {
                        return Err(format!(
                            "dans {}, ligne {}, les champs viennent d'un dictionnaire ; changez \
                             « {nom} » à la main",
                            nom_court(chemin),
                            d.place.ligne
                        ));
                    }
                    if avis == Avis::Doute {
                        douter(format!("{}({nom}=...)", d.dernier), d.place)?;
                    }
                    ici.push(d.place);
                }
            }
            if !ici.is_empty() {
                places.insert(chemin.clone(), ici);
            }
        }
        self.ranger(places)
    }

    /// Vrai si cet appel remplit un champ de la fiche : `Client(nom=1)` ou
    /// `client.avec(nom=1)`.
    fn avis_de_l_appel(&mut self, c: &Classes, famille: usize, fichier: usize, d: &Donne) -> Avis {
        let (chemin, lu) = &c.fichiers[fichier];
        if let Some(place) = d.methode.filter(|_| d.dernier == "avec") {
            let membre = lu.symboles.membres.iter().find(|m| m.place == place);
            return membre.map_or(Avis::Doute, |m| c.avis(famille, self.nature(c, fichier, m)));
        }
        if d.appele.is_empty() {
            return Avis::Non;
        }
        match self.classe_nommee(chemin, d.portee, &d.appele, RELAIS_MAX) {
            Trouve::Classe(cle) => match c.rangs.get(&cle) {
                Some(r) => c.avis(famille, Nature::De(*r)),
                None => Avis::Doute,
            },
            Trouve::Inconnu if d.methode.is_none() && d.nom != "**" => Avis::Doute,
            _ => Avis::Non,
        }
    }
}

impl Classes {
    /// Membres que cette classe définit elle-même. Ceux qui sont privés ne se
    /// montrent que `dedans`.
    fn siens(&self, rang: usize, dedans: bool) -> Vec<MembreVu> {
        let (chemin, portee) = &self.liste[rang].cle;
        let mut fichiers = self.fichiers.iter();
        let Some(f) = fichiers.position(|(autre, _)| autre == chemin) else {
            return Vec::new();
        };
        let lu = &self.fichiers[f].1;
        let s = &lu.symboles;
        let dans_la_classe = s.occurrences.iter();
        let dans_la_classe = dans_la_classe
            .filter(|o| o.portee == *portee && o.ecrite.is_some())
            .map(|o| (&o.nom, o.etendue, o.ecrite == Some(Sorte::Fonction)));
        let par_soi = s.membres.iter();
        let par_soi = par_soi
            .filter(|m| m.ecrit.is_some() && m.recepteur == Recepteur::Noms && m.objet == "soi")
            .filter(|m| self.de_soi(f, m.portee) == Some(rang))
            .map(|m| (&m.nom, m.place, false));
        dans_la_classe
            .chain(par_soi)
            .filter(|(nom, ..)| !est_special(nom))
            .filter_map(|(nom, place, methode)| {
                let ligne = lu.texte.lines().nth(place.ligne - 1).unwrap_or_default();
                let avant: String = ligne.chars().take(place.colonne - 1).collect();
                let prive = avant.split_whitespace().any(|m| PRIVES.contains(&m));
                (dedans || !prive).then(|| MembreVu {
                    nom: nom.clone(),
                    methode,
                    ecrit: ligne.trim().trim_end_matches(':').into(),
                })
            })
            .collect()
    }

    /// Ce que le projet range dans cet attribut.
    fn ecrits_de(&self, nom: &str, famille: Option<usize>) -> Vec<&Ecrit> {
        let ecrits = self.ecrits.get(nom).into_iter().flatten();
        let mut ecrits: Vec<&Ecrit> = ecrits
            .filter(|e| match (famille, e.classe) {
                (Some(f), Some(r)) => self.liste[r].famille == f,
                _ => true,
            })
            .collect();
        // Feron refuse toute autre valeur dans un attribut dont le type est écrit.
        if famille.is_some() && ecrits.iter().any(|e| e.garde) {
            ecrits.retain(|e| e.garde);
        }
        ecrits
    }

    fn ranger_les_ecrits(&mut self) {
        let mut ecrits: HashMap<String, Vec<Ecrit>> = HashMap::new();
        for (fichier, (chemin, lu)) in self.fichiers.iter().enumerate() {
            let s = &lu.symboles;
            for o in s.occurrences.iter().filter(|o| o.ecrite.is_some()) {
                if let Some(rang) = self.rang(chemin, o.portee) {
                    ecrits.entry(o.nom.clone()).or_default().push(Ecrit {
                        fichier,
                        portee: o.portee,
                        type_: o.type_.clone(),
                        garde: o.garde,
                        classe: Some(rang),
                    });
                }
            }
            for m in &s.membres {
                let Some(type_) = &m.ecrit else { continue };
                let de_soi = m.recepteur == Recepteur::Noms && m.objet == "soi";
                ecrits.entry(m.nom.clone()).or_default().push(Ecrit {
                    fichier,
                    portee: m.portee,
                    type_: type_.clone(),
                    garde: false,
                    classe: match de_soi {
                        true => self.de_soi(fichier, m.portee),
                        false => None,
                    },
                });
            }
        }
        self.ecrits = ecrits;
    }

    /// Refuse un membre que `getattr(objet, "nom")` peut chercher.
    fn par_un_texte(&self, nom: &str) -> Result<(), String> {
        let projet = &self.fichiers[..self.du_projet];
        let cherche = projet.iter().any(|(_, lu)| {
            let mut lus = lu.symboles.occurrences.iter();
            lus.any(|o| PAR_UN_TEXTE.contains(&o.nom.as_str()))
        });
        let ecrit = |(_, lu): &&(PathBuf, Rc<Lu>)| lu.symboles.textes.iter().any(|t| t == nom);
        match projet.iter().find(ecrit).filter(|_| cherche) {
            Some((chemin, _)) => Err(format!(
                "« {nom} » est peut-être cherché par son texte, dans {} ; changez-le à la main",
                nom_court(chemin)
            )),
            None => Ok(()),
        }
    }
}

#[cfg(test)]
mod essais {
    use crate::renommage::essais::{essayer, paires};

    const LIVRES: &str = "classe Livre:
    attribut page = 0

    fonction lire(soi, n):
        soi.page = n

    fonction relire(soi):
        soi.lire(0)

classe Roman hérite de Livre:
    fonction lire(soi, n):
        parent().lire(n)
";
    const A: &str = "depuis livres importer Livre
livre = Livre()
livre.lire(3)
afficher(f\"{Livre().lire(1)}\", livre.page)
";
    const B: &str = "importer livres
fonction f(x: livres.Roman, y):
    x.lire(1)
    x.page = 2
";
    /// Le même mot, sans rapport.
    const DISQUE: &str = "classe Disque:
    fonction lire(soi):
        rien

    fonction jouer(soi):
        soi.lire()
disque = Disque()
disque.lire()
lire = 2
afficher(lire)
";

    /// Place le curseur à la énième fois où ce mot est écrit.
    fn viser(texte: &str, mot: &str, rang: usize) -> String {
        let (place, _) = texte.match_indices(mot).nth(rang).expect("une place");
        format!("{}¦{}", &texte[..place], &texte[place..])
    }

    #[test]
    fn une_methode_change_dans_toute_sa_famille() {
        let change = |t: &str| {
            t.replace("lire(", "feuilleter(")
                .replace("refeuilleter", "relire")
        };
        let (livres, a, b) = (change(LIVRES), change(A), change(B));
        let attendu = paires(&[("a.fe", &a), ("b.fe", &b), ("livres.fe", &livres)]);
        // Depuis la définition, `soi`, `parent()`, l'héritière ou un emploi.
        for (essai, (fichier, rang)) in [(0, 0), (0, 2), (0, 3), (0, 4), (1, 0), (1, 1), (2, 0)]
            .into_iter()
            .enumerate()
        {
            let mut textes = [LIVRES, A, B].map(String::from);
            textes[fichier] = viser(&textes[fichier], "lire(", rang);
            let fichiers = [
                ("a.fe", textes[1].as_str()),
                ("b.fe", &textes[2]),
                ("disque.fe", DISQUE),
                ("livres.fe", &textes[0]),
            ];
            let changes = essayer(&format!("methode{essai}"), &fichiers, "feuilleter");
            assert_eq!(changes.unwrap(), attendu, "{fichier} {rang}");
        }
    }

    #[test]
    fn un_attribut_ne_se_confond_pas_avec_une_liste() {
        let panier = "classe Panier:
    attribut articles = []
    fonction ajouter(soi, article):
        soi.articles.ajouter(article)
        autres = []
        autres.ajouter(article)
panier = Panier()
panier.ajouter(1)
panier.articles.ajouter(2)
";
        let changes = essayer("panier", &[("a.fe", &viser(panier, "ajouter", 0))], "poser");
        let attendu = panier
            .replace("fonction ajouter", "fonction poser")
            .replace("panier.ajouter", "panier.poser");
        assert_eq!(changes.unwrap(), paires(&[("a.fe", &attendu)]));
        let changes = essayer(
            "articles",
            &[("a.fe", &viser(panier, "articles", 2))],
            "contenu",
        );
        let attendu = panier.replace("articles", "contenu");
        assert_eq!(changes.unwrap(), paires(&[("a.fe", &attendu)]));
    }

    #[test]
    fn un_champ_de_fiche_change_dans_ses_appels() {
        let clients = "fiche Client:
    nom: texte
    ville: texte = \"Douala\"
    exige nom != \"\"
    toujours adresse = nom + ville
    fonction dire(soi):
        retourner soi.nom
";
        let a = "depuis clients importer Client
fonction autre(nom):
    retourner nom
c = Client(nom=\"Awa\")
d = c.avec(nom=\"Koffi\")
afficher(d.nom, autre(nom=\"Abla\"))
";
        let changes = essayer(
            "fiche",
            &[("a.fe", a), ("clients.fe", &viser(clients, "nom", 0))],
            "patronyme",
        );
        let a = a
            .replace("Client(nom", "Client(patronyme")
            .replace("avec(nom", "avec(patronyme")
            .replace("d.nom", "d.patronyme");
        let clients = clients.replace("nom", "patronyme");
        let attendu = paires(&[("a.fe", &a), ("clients.fe", &clients)]);
        assert_eq!(changes.unwrap(), attendu);
    }

    #[test]
    fn un_objet_inconnu_change_si_rien_d_autre_ne_convient() {
        let changes = essayer(
            "inconnu",
            &[
                ("a.fe", "fonction f(x):\n    x.lire(1)\n"),
                ("livres.fe", &viser(LIVRES, "lire(", 0)),
            ],
            "feuilleter",
        );
        assert_eq!(
            changes.unwrap()[0].1,
            "fonction f(x):\n    x.feuilleter(1)\n"
        );
    }

    #[test]
    fn les_objets_d_une_liste_sont_suivis() {
        // Disque a aussi « lire » : sans connaître la liste, rien ne changerait.
        for (essai, programme) in [
            "livres = [Livre(), Livre()]\npour livre dans livres:\n    livre.lire(1)\n",
            "livres = []\nlivre = Livre()\nlivres.ajouter(livre)\nafficher(livres)\nlivres[0].lire(1)\n",
            "fonction f(livres: liste[Livre]):\n    pour chaque livre dans livres:\n        livre.lire(1)\n",
            "livres: liste[Livre] = []\ngarder = livres\nx = [l.lire(1) pour l dans livres si l.page]\n",
            "classe Rayon:\n    attribut livres = []\n    fonction poser(soi, livre: Livre):\n        soi.livres.ajouter(livre)\n    fonction tout(soi):\n        pour livre dans soi.livres:\n            livre.lire(1)\n",
            "livres = [Livre()]\nlivres += [Livre()]\npremier = livres[0]\nautre = premier\nautre.lire(1)\n",
        ]
        .into_iter()
        .enumerate()
        {
            let a = format!("depuis livres importer Livre\n{programme}");
            let livres = viser(LIVRES, "lire(", 0);
            let fichiers = [("a.fe", a.as_str()), ("disque.fe", DISQUE), ("livres.fe", &livres)];
            let changes = essayer(&format!("liste{essai}"), &fichiers, "feuilleter").unwrap();
            assert_eq!(changes[0].1, a.replace("lire(", "feuilleter("), "{programme}");
            assert_eq!(changes.len(), 2, "{programme}");
        }
    }

    #[test]
    fn une_liste_melee_ou_partagee_reste_inconnue() {
        for (essai, programme) in [
            "livres = [Livre(), Disque()]\n",
            "livres = [Livre()]\nlivres.ajouter(Disque())\n",
            "livres = [Livre()]\nlivres[0] = Disque()\n",
            "livres = [Livre()]\nlivres.insérer(0, Disque())\n",
            "livres: liste[Livre] = []\nlivres += [Disque()]\n",
            "livres = [Livre()]\nautres = livres\nautres.ajouter(Disque())\n",
            "fonction f(l):\n    l.ajouter(Disque())\nlivres = [Livre()]\nf(livres)\n",
            "livres = []\nlivres = livres\n",
            "livres = {Livre(): 1}\n",
        ]
        .into_iter()
        .enumerate()
        {
            let a = format!(
                "depuis livres importer Livre\ndepuis disque importer Disque\n{programme}\
                 pour livre dans livres:\n    livre.lire(1)\n"
            );
            let livres = viser(LIVRES, "lire(", 0);
            // DISQUE se lance seul : ici, sa classe suffit.
            let disque = DISQUE.split("disque = ").next().unwrap();
            let fichiers = [
                ("a.fe", a.as_str()),
                ("disque.fe", disque),
                ("livres.fe", &livres),
            ];
            let refus = essayer(&format!("melee{essai}"), &fichiers, "feuilleter");
            let refus = refus.expect_err(programme);
            assert!(refus.contains("« livre.lire »"), "{programme}\n{refus}");
            assert!(refus.contains("liste[Livre]"), "{refus}");
        }
    }

    #[test]
    fn dans_le_doute_le_membre_reste() {
        let sorte = "fonction f(x):\n    x.lire()\n";
        for (rang, (programme, nouveau, raison)) in [
            (
                format!("{DISQUE}{sorte}"),
                "feuilleter",
                "ligne 12, on ne sait pas de quelle classe est « x.lire », et Disque",
            ),
            (
                format!("importer numpy\n{sorte}"),
                "feuilleter",
                "ce projet emploie « numpy »",
            ),
            (
                "depuis livres importer Livre\nclasse B hérite de Livre:\n    fonction feuilleter(soi):\n        rien\n".into(),
                "feuilleter",
                "B emploie déjà un membre « feuilleter »",
            ),
            (
                "depuis livres importer Livre\nafficher(getattr(Livre(), \"lire\"))\n".into(),
                "feuilleter",
                "cherché par son texte, dans « a.fe »",
            ),
            (
                "importer numpy\ndepuis livres importer Livre\nclasse B(Livre, numpy.Base):\n    rien\n".into(),
                "feuilleter",
                "B hérite d'une classe qui n'est pas écrite en Feron",
            ),
            (String::new(), "__lire__", "un sens particulier"),
        ]
        .into_iter()
        .enumerate()
        {
            let livres = viser(LIVRES, "lire(", 0);
            let fichiers = [("a.fe", programme.as_str()), ("livres.fe", &livres)];
            let refus = essayer(&format!("membre{rang}"), &fichiers, nouveau);
            let refus = refus.expect_err(&programme);
            assert!(refus.contains(raison), "{programme}\n{refus}");
        }
        let panier = "classe Panier:\n    fonction ¦ajouter(soi):\n        rien\nfonction f(x):\n    x.ajouter(1)\n";
        let refus = essayer("natif", &[("a.fe", panier)], "poser").unwrap_err();
        assert!(refus.contains("fournies par Feron"), "{refus}");
    }
}
