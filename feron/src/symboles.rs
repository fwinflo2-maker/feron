//! Noms d'un programme et leur place dans le texte, pour les éditeurs.
//!
//! L'arbre oublie où un nom est écrit. Ce module relit donc les jetons et
//! retrouve les fonctions, les classes et les variables avec les règles de
//! [`crate::portee`]. Un renommage est ensuite contrôlé sur l'arbre lui-même :
//! voir [`crate::verification::meme_programme`].

use crate::erreurs::{Erreur, Etendue};
use crate::lexer::{decouper, Fragment, Jeton, MotCle, TypeJeton};
use crate::vocabulaire::{Adjectif, DEBUTS};
use TypeJeton::{Mot, Nom, Symbole};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Sorte {
    Fonction,
    Classe,
    Parametre,
    Variable,
    Module,
    /// `depuis module importer nom`
    Importe,
}

#[derive(Debug, Clone)]
pub struct Occurrence {
    pub nom: String,
    pub etendue: Etendue,
    pub portee: usize,
    /// Présente si le nom reçoit une valeur ici.
    pub ecrite: Option<Sorte>,
}

#[derive(Debug, Default)]
pub struct Portee {
    pub parent: Option<usize>,
    pub classe: bool,
    /// Place de la définition dans les occurrences.
    pub definition: Option<usize>,
    pub derniere_ligne: usize,
    /// Noms du dehors que `modifie` annonce.
    pub empruntes: Vec<String>,
}

/// `depuis module importer nom` ou `importer module`.
#[derive(Debug, Clone)]
pub struct Import {
    pub module: String,
    /// Nom pris dans le module, s'il n'est pas importé en entier.
    pub membre: Option<String>,
    /// Place de ce nom dans l'import.
    pub place: Option<Etendue>,
    /// Nom qu'il porte dans ce programme.
    pub nom: String,
    /// Module tel qu'il est écrit : `a.b`, même si le programme reçoit `a`.
    pub entier: String,
    /// `comme` lui donne un autre nom.
    pub renomme: bool,
}

/// `objet.nom`
#[derive(Debug, Clone)]
pub struct Membre {
    /// Tout ce qui précède : `a.b` dans `a.b.nom`. Vide si ce n'est pas une
    /// suite de noms.
    pub objet: String,
    /// Dernier nom avant le point.
    pub voisin: String,
    pub nom: String,
    pub place: Etendue,
}

/// Aucun module n'est rangé dans autant de dossiers.
const NOMS_SUIVIS: usize = 64;

#[derive(Debug, Default)]
pub struct Symboles {
    pub occurrences: Vec<Occurrence>,
    pub portees: Vec<Portee>,
    pub imports: Vec<Import>,
    pub membres: Vec<Membre>,
    /// Noms donnés dans un appel : `f(nom=1)`.
    pub nommes: Vec<String>,
}

impl Symboles {
    pub fn lire(source: &str) -> Result<Self, Erreur> {
        let mut symboles = Self::default();
        symboles.portees.push(Portee::default());
        Lecture {
            s: &mut symboles,
            jetons: &decouper(source)?,
            pos: 0,
            portee: 0,
        }
        .programme();
        Ok(symboles)
    }

    /// Portée où ce nom reçoit sa valeur ; `None` s'il vient de Feron.
    pub fn origine(&self, o: &Occurrence) -> Option<usize> {
        self.chercher(&o.nom, o.portee)
    }

    fn chercher(&self, nom: &str, depuis: usize) -> Option<usize> {
        let mut ici = Some(depuis);
        while let Some(portee) = ici {
            // Une méthode ne voit pas les membres de sa classe par leur seul
            // nom.
            let visible = portee == depuis || !self.portees[portee].classe;
            if visible && self.ecrit(nom, portee) {
                return Some(portee);
            }
            ici = self.portees[portee].parent;
        }
        None
    }

    fn ecrit(&self, nom: &str, portee: usize) -> bool {
        if self.portees[portee].empruntes.iter().any(|n| n == nom) {
            return false;
        }
        self.occurrences
            .iter()
            .any(|o| o.portee == portee && o.ecrite.is_some() && o.nom == nom)
    }

    /// Toutes les places du même nom que l'occurrence donnée.
    pub fn memes(&self, o: &Occurrence) -> Vec<&Occurrence> {
        let origine = self.origine(o);
        self.occurrences
            .iter()
            .filter(|x| x.nom == o.nom && self.origine(x) == origine)
            .collect()
    }

    /// Première place où le nom reçoit une valeur.
    pub fn definition(&self, o: &Occurrence) -> Option<&Occurrence> {
        let origine = self.origine(o)?;
        self.occurrences
            .iter()
            .find(|x| x.portee == origine && x.ecrite.is_some() && x.nom == o.nom)
    }

    /// Nom placé sous une position.
    pub fn sous(&self, ligne: usize, colonne: usize) -> Option<&Occurrence> {
        self.occurrences
            .iter()
            .find(|o| contient(o.etendue, ligne, colonne))
    }

    /// Portée la plus intérieure d'une ligne.
    pub fn portee_a(&self, ligne: usize) -> usize {
        let debut = |p: &Portee| {
            p.definition
                .map_or(0, |d| self.occurrences[d].etendue.ligne)
        };
        (0..self.portees.len())
            .rev()
            .find(|i| {
                let p = &self.portees[*i];
                p.definition.is_some() && debut(p) < ligne && ligne <= p.derniere_ligne
            })
            .unwrap_or(0)
    }

    /// Noms qu'un programme peut lire dans cette portée.
    pub fn visibles(&self, depuis: usize) -> Vec<&Occurrence> {
        let mut trouves: Vec<&Occurrence> = Vec::new();
        for o in self.occurrences.iter().filter(|o| o.ecrite.is_some()) {
            if self.chercher(&o.nom, depuis) == Some(o.portee)
                && trouves.iter().all(|t| t.nom != o.nom)
            {
                trouves.push(o);
            }
        }
        trouves
    }
}

pub fn contient(e: Etendue, ligne: usize, colonne: usize) -> bool {
    e.ligne == ligne && e.colonne <= colonne && colonne <= e.colonne + e.longueur
}

struct Lecture<'a> {
    s: &'a mut Symboles,
    jetons: &'a [Jeton],
    pos: usize,
    portee: usize,
}

impl Lecture<'_> {
    fn genre(&self, i: usize) -> Option<&TypeJeton> {
        self.jetons.get(i).map(|j| &j.genre)
    }

    fn est(&self, i: usize, symbole: &str) -> bool {
        matches!(self.genre(i), Some(Symbole(s)) if *s == symbole)
    }

    fn fin_de_ligne(&self, i: usize) -> bool {
        matches!(
            self.genre(i),
            None | Some(TypeJeton::NouvelleLigne | TypeJeton::Fin)
        )
    }

    fn noter(&mut self, i: usize, ecrite: Option<Sorte>) -> Option<usize> {
        let jeton = self.jetons.get(i)?;
        let Nom(nom) = &jeton.genre else {
            return None;
        };
        self.s.occurrences.push(Occurrence {
            nom: nom.clone(),
            etendue: jeton.etendue,
            portee: self.portee,
            ecrite,
        });
        Some(self.s.occurrences.len() - 1)
    }

    fn ouvrir(&mut self, classe: bool, definition: Option<usize>) -> usize {
        self.s.portees.push(Portee {
            parent: Some(self.portee),
            classe,
            definition,
            derniere_ligne: 0,
            empruntes: Vec::new(),
        });
        self.s.portees.len() - 1
    }

    fn programme(&mut self) {
        // Portée à reprendre à la fin de chaque bloc.
        let mut blocs = Vec::new();
        let mut suivante = None;
        while let Some(genre) = self.genre(self.pos) {
            match genre {
                TypeJeton::Indentation => {
                    blocs.push(self.portee);
                    self.portee = suivante.take().unwrap_or(self.portee);
                    self.pos += 1;
                }
                TypeJeton::Desindentation => {
                    let ligne = self.derniere_ligne();
                    let avant = blocs.pop().unwrap_or(0);
                    if avant != self.portee {
                        self.s.portees[self.portee].derniere_ligne = ligne;
                    }
                    self.portee = avant;
                    self.pos += 1;
                }
                TypeJeton::NouvelleLigne | TypeJeton::Fin => self.pos += 1,
                _ => suivante = self.instruction(),
            }
        }
    }

    /// Ligne du dernier jeton visible.
    fn derniere_ligne(&self) -> usize {
        let visibles = self.jetons[..self.pos].iter().rev();
        visibles
            .filter(|j| {
                !matches!(
                    j.genre,
                    TypeJeton::NouvelleLigne | TypeJeton::Desindentation | TypeJeton::Indentation
                )
            })
            .map(|j| j.etendue.ligne)
            .next()
            .unwrap_or(0)
    }

    /// Lit une ligne logique ; renvoie la portée du bloc qu'elle ouvre.
    fn instruction(&mut self) -> Option<usize> {
        let mut fin = self.pos;
        while !self.fin_de_ligne(fin) {
            fin += 1;
        }
        if let Some(Nom(mot)) = self.genre(self.pos) {
            let suite = self.genre(self.pos + 1);
            let ouvre = DEBUTS.contains(&mot.as_str())
                && matches!(
                    suite,
                    Some(
                        Nom(_)
                            | TypeJeton::Entier(_)
                            | TypeJeton::Grand(_)
                            | TypeJeton::Texte(_)
                            | Mot(MotCle::Fonction | MotCle::Non)
                    )
                )
                || mot == "tout" && matches!(suite, Some(Mot(MotCle::Ou)))
                || matches!(mot.as_str(), "finalement" | "enfin")
                    && matches!(suite, Some(Symbole(":")));
            let supprimer = mot == "supprimer";
            let nommee = matches!(suite, Some(Nom(_)));
            let interne = self.s.portees[self.portee].classe;
            match mot.as_str() {
                "classe" | "interface" | "fiche" if nommee => {
                    self.pos += 1;
                    self.adjectifs();
                    let nom = self.noter(self.pos, Some(Sorte::Classe));
                    self.pos += 1;
                    self.heritage(fin);
                    return Some(self.ouvrir(true, nom));
                }
                "attribut" if nommee && interne => {
                    self.pos += 1;
                    self.adjectifs();
                    self.noter(self.pos, Some(Sorte::Variable));
                    self.pos += 1;
                    self.valeurs(fin);
                    return None;
                }
                "modifie" if nommee => {
                    for i in self.pos + 1..fin {
                        if let Some(Nom(nom)) = self.genre(i) {
                            let nom = nom.to_string();
                            self.s.portees[self.portee].empruntes.push(nom);
                            self.noter(i, None);
                        }
                    }
                    self.pos = fin;
                    return None;
                }
                "propriété" if nommee && interne => return Some(self.fonction(fin)),
                "constructeur"
                    if interne && self.est(self.pos + 1, "(") && self.est(fin - 1, ":") =>
                {
                    self.pos += 1;
                    let interieur = self.ouvrir(false, None);
                    self.parametres(interieur);
                    self.valeurs(fin);
                    return Some(interieur);
                }
                _ => {}
            }
            if ouvre {
                self.pos += 1;
                if supprimer {
                    self.cibles(fin);
                    return None;
                }
            }
        }
        match self.genre(self.pos) {
            Some(Mot(MotCle::Fonction)) if matches!(self.genre(self.pos + 1), Some(Nom(_))) => {
                return Some(self.fonction(fin));
            }
            Some(Mot(MotCle::Importer)) => self.importer(fin),
            Some(Mot(MotCle::Depuis)) => self.depuis(fin),
            _ => {
                if let Some(limite) = self.affectation(fin) {
                    self.cibles(limite);
                }
                self.valeurs(fin);
            }
        }
        None
    }

    /// `fonction privée nom(...)`, à partir de son premier mot.
    fn fonction(&mut self, fin: usize) -> usize {
        self.pos += 1;
        self.adjectifs();
        let nom = self.noter(self.pos, Some(Sorte::Fonction));
        self.pos += 1;
        let interieur = self.ouvrir(false, nom);
        self.parametres(interieur);
        self.valeurs(fin);
        interieur
    }

    /// Passe les adjectifs placés devant un nom.
    fn adjectifs(&mut self) {
        while let (Some(Nom(mot)), Some(Nom(suite))) =
            (self.genre(self.pos), self.genre(self.pos + 1))
        {
            let nomme = matches!(suite.as_str(), "hérite" | "respecte")
                && matches!(self.genre(self.pos + 2), Some(Nom(_)));
            if Adjectif::lire(mot, true).is_none() || nomme {
                return;
            }
            self.pos += 1;
        }
    }

    /// Les bases d'une classe ; « hérite de » et « respecte » ne sont pas des
    /// noms du programme.
    fn heritage(&mut self, fin: usize) {
        while self.pos < fin {
            match self.genre(self.pos) {
                Some(Nom(mot))
                    if matches!(mot.as_str(), "hérite" | "de" | "respecte")
                        && matches!(self.genre(self.pos + 1), Some(Nom(_)))
                        && !self.apres_point(self.pos) =>
                {
                    self.pos += 1;
                }
                _ => self.valeur(),
            }
        }
    }

    /// Vrai si le mot placé là relie deux valeurs : `x est un Livre`,
    /// `x pas dans liste`.
    fn est_liaison(&self, i: usize) -> bool {
        let Some(Nom(mot)) = self.genre(i) else {
            return false;
        };
        let apres_valeur = |i: usize| {
            i.checked_sub(1).is_some_and(|a| {
                matches!(
                    self.genre(a),
                    Some(
                        Nom(_)
                            | TypeJeton::Entier(_)
                            | TypeJeton::Grand(_)
                            | TypeJeton::Decimal(_)
                            | TypeJeton::Texte(_)
                            | TypeJeton::Format(_)
                            | Mot(MotCle::Vrai | MotCle::Faux | MotCle::Rien)
                            | Symbole(")" | "]" | "}")
                    )
                )
            })
        };
        match mot.as_str() {
            "pas" => apres_valeur(i) && self.genre(i + 1) == Some(&Mot(MotCle::Dans)),
            "est" => apres_valeur(i),
            "un" | "une" => {
                matches!(self.genre(i.wrapping_sub(1)), Some(Nom(m)) if m == "est")
                    && apres_valeur(i - 1)
                    && matches!(self.genre(i + 1), Some(Nom(_) | Symbole("(")))
            }
            _ => false,
        }
    }

    /// Place du signe qui donne une valeur : `=`, `+=` ou le « : » d'un type.
    fn affectation(&self, fin: usize) -> Option<usize> {
        if matches!(self.genre(self.pos), Some(Nom(_))) && self.est(self.pos + 1, ":") {
            return (self.pos + 2 < fin).then_some(self.pos + 1);
        }
        let mut profondeur = 0;
        for i in self.pos..fin {
            match self.genre(i) {
                Some(Symbole("(" | "[" | "{")) => profondeur += 1,
                Some(Symbole(")" | "]" | "}")) => profondeur -= 1,
                Some(Symbole(s))
                    if profondeur == 0
                        && s.ends_with('=')
                        && !matches!(*s, "==" | "!=" | "<=" | ">=") =>
                {
                    return Some(i)
                }
                _ => {}
            }
        }
        None
    }

    /// Noms qui reçoivent une valeur, jusqu'à `fin`.
    fn cibles(&mut self, fin: usize) {
        let mut crochets = 0;
        while self.pos < fin {
            let i = self.pos;
            match self.genre(i) {
                Some(Symbole("[")) => crochets += 1,
                Some(Symbole("]")) => crochets -= 1,
                Some(Nom(_)) if crochets == 0 && !self.apres_point(i) => {
                    let suivie =
                        self.est(i + 1, ".") || self.est(i + 1, "[") || self.est(i + 1, "(");
                    self.noter(i, (!suivie).then_some(Sorte::Variable));
                }
                _ => {
                    self.valeur();
                    continue;
                }
            }
            self.pos += 1;
        }
    }

    fn apres_point(&self, i: usize) -> bool {
        i > 0 && self.est(i - 1, ".")
    }

    /// `a.b.c`, dont le dernier nom est en `fin`. Vide après `f().` ou `t[0].`,
    /// et au-delà de [`NOMS_SUIVIS`] : chaque point relit ce qui le précède.
    fn suite_de_noms(&self, fin: usize) -> String {
        let (mut noms, mut i) = (Vec::new(), fin);
        while let Some(Nom(nom)) = self.genre(i) {
            noms.push(nom.as_str());
            if !self.apres_point(i) {
                noms.reverse();
                return noms.join(".");
            }
            match i.checked_sub(2) {
                Some(avant) if noms.len() < NOMS_SUIVIS => i = avant,
                _ => break,
            }
        }
        String::new()
    }

    /// `(a, b: entier = 1, *reste)` ; les noms vont dans `interieur`.
    fn parametres(&mut self, interieur: usize) {
        if !self.est(self.pos, "(") {
            return;
        }
        self.pos += 1;
        let mut attendu = true;
        while !self.fin_de_ligne(self.pos) && !self.est(self.pos, ")") {
            match self.genre(self.pos) {
                Some(Symbole(",")) => attendu = true,
                Some(Symbole("*" | "**")) if attendu => {}
                Some(Nom(_)) if attendu => {
                    let ici = std::mem::replace(&mut self.portee, interieur);
                    self.noter(self.pos, Some(Sorte::Parametre));
                    self.portee = ici;
                    attendu = false;
                }
                _ => {
                    self.valeur();
                    continue;
                }
            }
            self.pos += 1;
        }
        self.pos += 1;
    }

    fn valeurs(&mut self, fin: usize) {
        while self.pos < fin {
            self.valeur();
        }
    }

    /// Lit un élément d'expression ; une parenthèse est lue jusqu'au bout.
    fn valeur(&mut self) {
        let i = self.pos;
        self.pos += 1;
        match self.jetons.get(i).map(|j| &j.genre) {
            Some(Nom(nom)) if self.apres_point(i) => {
                if let Some(Nom(voisin)) = i.checked_sub(2).and_then(|o| self.genre(o)) {
                    let membre = Membre {
                        objet: self.suite_de_noms(i - 2),
                        voisin: voisin.clone(),
                        nom: nom.clone(),
                        place: self.jetons[i].etendue,
                    };
                    self.s.membres.push(membre);
                }
            }
            Some(Nom(mot)) if mot == "attendre" && matches!(self.genre(i + 1), Some(Nom(_))) => {}
            Some(Nom(_)) if self.est_liaison(i) => {}
            Some(Nom(_)) => {
                self.noter(i, None);
            }
            Some(Mot(MotCle::Comme)) if matches!(self.genre(i + 1), Some(Nom(_))) => {
                let mut fin = self.pos;
                while !self.fin_de_ligne(fin) && !self.est(fin, ":") && !self.est(fin, ",") {
                    fin += 1;
                }
                self.cibles(fin);
            }
            Some(Mot(MotCle::Pour)) => {
                let mut fin = self.pos;
                while !self.fin_de_ligne(fin) && self.genre(fin) != Some(&Mot(MotCle::Dans)) {
                    fin += 1;
                }
                self.cibles(fin);
            }
            Some(Mot(MotCle::Fonction)) if self.est(i + 1, "(") => self.anonyme(),
            Some(Symbole("(" | "[" | "{")) => self.parenthese(i),
            Some(TypeJeton::Format(fragments)) => {
                for fragment in fragments {
                    if let Fragment::Valeur(jetons, _) = fragment {
                        let mut interieure = Lecture {
                            s: &mut *self.s,
                            jetons,
                            pos: 0,
                            portee: self.portee,
                        };
                        interieure.valeurs(jetons.len());
                    }
                }
            }
            _ => {}
        }
    }

    /// `fonction(x): x + 1`, jusqu'à la virgule ou la parenthèse qui suit.
    fn anonyme(&mut self) {
        let avant = self.portee;
        let interieur = self.ouvrir(false, None);
        self.parametres(interieur);
        self.pos += 1;
        self.portee = interieur;
        while !self.fin_de_ligne(self.pos)
            && !matches!(self.genre(self.pos), Some(Symbole("," | ")" | "]" | "}")))
        {
            self.valeur();
        }
        self.portee = avant;
    }

    fn parenthese(&mut self, ouvrante: usize) {
        // Une compréhension a ses propres variables.
        let (mut profondeur, mut comprehension) = (0, false);
        for i in ouvrante..self.jetons.len() {
            match self.genre(i) {
                Some(Symbole("(" | "[" | "{")) => profondeur += 1,
                Some(Symbole(")" | "]" | "}")) => profondeur -= 1,
                Some(Mot(MotCle::Pour)) if profondeur == 1 => comprehension = true,
                _ => {}
            }
            if profondeur == 0 {
                break;
            }
        }
        let avant = self.portee;
        if comprehension {
            self.portee = self.ouvrir(false, None);
        }
        while self.pos < self.jetons.len()
            && !matches!(self.genre(self.pos), Some(Symbole(")" | "]" | "}")))
        {
            match self.genre(self.pos) {
                Some(Nom(nom)) if self.est(self.pos + 1, "=") => {
                    let nom = nom.clone();
                    self.s.nommes.push(nom);
                    self.pos += 1;
                }
                _ => self.valeur(),
            }
        }
        self.pos += 1;
        self.portee = avant;
    }

    /// Chemin `a.b.c` ; `pos` avance après lui.
    fn chemin(&mut self) -> String {
        let mut chemin = String::new();
        loop {
            match self.genre(self.pos) {
                Some(Nom(nom)) => chemin.push_str(nom),
                Some(Symbole(".")) => chemin.push('.'),
                Some(Mot(m)) if chemin.ends_with('.') => chemin.push_str(m.texte()),
                _ => return chemin,
            }
            self.pos += 1;
        }
    }

    /// Nom que reçoit le programme, avec ou sans « comme ».
    fn recu(&mut self, premier: usize, sorte: Sorte) -> String {
        let place = if self.genre(self.pos) == Some(&Mot(MotCle::Comme)) {
            self.pos += 2;
            self.noter(self.pos - 1, Some(Sorte::Variable))
        } else {
            self.noter(premier, Some(sorte))
        };
        place.map_or(String::new(), |p| self.s.occurrences[p].nom.clone())
    }

    /// `importer nom, autre depuis module`
    fn importer_depuis(&mut self, depuis: usize, fin: usize) {
        let debut = self.pos;
        self.pos = depuis + 1;
        let module = self.chemin();
        self.pos = debut + 1;
        while self.pos < depuis {
            let premier = self.pos;
            let Some(Nom(membre)) = self.genre(premier) else {
                self.pos += 1;
                continue;
            };
            let membre = Some(membre.clone());
            self.pos += 1;
            let renomme = self.genre(self.pos) == Some(&Mot(MotCle::Comme));
            let nom = self.recu(premier, Sorte::Importe);
            self.s.imports.push(Import {
                module: module.clone(),
                membre,
                place: Some(self.jetons[premier].etendue),
                nom,
                entier: module.clone(),
                renomme,
            });
        }
        self.pos = fin;
    }

    fn importer(&mut self, fin: usize) {
        if let Some(depuis) = (self.pos..fin).find(|i| self.genre(*i) == Some(&Mot(MotCle::Depuis)))
        {
            return self.importer_depuis(depuis, fin);
        }
        while self.pos < fin {
            self.pos += 1;
            let premier = self.pos;
            let module = self.chemin();
            let entier = module.clone();
            let renomme = self.genre(self.pos) == Some(&Mot(MotCle::Comme));
            let nom = self.recu(premier, Sorte::Module);
            // `importer a.b` donne `a`.
            let autre = nom != module.split('.').next().unwrap_or_default();
            let module = match (autre, module.split_once('.')) {
                (false, Some((debut, _))) => debut.to_string(),
                _ => module,
            };
            self.s.imports.push(Import {
                module,
                membre: None,
                place: None,
                nom,
                entier,
                renomme,
            });
        }
    }

    fn depuis(&mut self, fin: usize) {
        self.pos += 1;
        let module = self.chemin();
        while self.pos < fin {
            self.pos += 1;
            let premier = self.pos;
            let Some(Nom(membre)) = self.genre(premier) else {
                continue;
            };
            let membre = Some(membre.clone());
            self.pos += 1;
            let renomme = self.genre(self.pos) == Some(&Mot(MotCle::Comme));
            let nom = self.recu(premier, Sorte::Importe);
            self.s.imports.push(Import {
                module: module.clone(),
                membre,
                place: Some(self.jetons[premier].etendue),
                nom,
                entier: module.clone(),
                renomme,
            });
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Lignes et colonnes de tout ce qui porte le même nom qu'une place.
    fn memes(source: &str, ligne: usize, colonne: usize) -> Vec<(usize, usize)> {
        let s = Symboles::lire(source).unwrap();
        let o = s.sous(ligne, colonne).expect("aucun nom à cet endroit");
        let memes = s.memes(o).into_iter();
        let mut places: Vec<_> = memes
            .map(|o| (o.etendue.ligne, o.etendue.colonne))
            .collect();
        places.sort_unstable();
        places
    }

    #[test]
    fn une_variable_locale_n_est_pas_la_globale() {
        let source = "x = 1\nfonction f(a):\n    x = a\n    retourner f\"{x} {a}\"\nafficher(x)\n";
        assert_eq!(memes(source, 1, 1), [(1, 1), (5, 10)]);
        assert_eq!(memes(source, 3, 5), [(3, 5), (4, 18)]);
        assert_eq!(memes(source, 2, 12), [(2, 12), (3, 9), (4, 22)]);
    }

    #[test]
    fn une_longue_suite_de_noms_reste_petite() {
        let s = Symboles::lire(&("a.".repeat(1_000) + "a")).unwrap();
        assert_eq!(s.membres.len(), 1_000);
        assert_eq!(s.membres[1].objet, "a.a");
        assert_eq!(s.membres[63].objet.matches('a').count(), 64);
        assert!(s.membres[64..].iter().all(|m| m.objet.is_empty()));
    }

    #[test]
    fn modifie_designe_la_variable_du_dehors() {
        let source = "x = 1\nfonction f():\n    modifie x\n    x += 1\nf()\nafficher(x)\n";
        assert_eq!(memes(source, 1, 1), [(1, 1), (3, 13), (4, 5), (6, 10)]);
        assert_eq!(memes(source, 4, 5), memes(source, 1, 1));
    }

    #[test]
    fn comprehensions_et_fonctions_anonymes() {
        let source = "n = 2\nl = [n * k pour k dans [n]]\nf = fonction(n): n + 1\nt = (n, l)\n";
        assert_eq!(memes(source, 1, 1), [(1, 1), (2, 6), (2, 25), (4, 6)]);
        assert_eq!(memes(source, 3, 14), [(3, 14), (3, 18)]);
    }

    #[test]
    fn classes_imports_et_arguments_nommes() {
        let source = "depuis outils importer aider comme aide, montrer\nimporter a.b\n\
                      classe C:\n    taille = 1\n    fonction m(soi, taille=2):\n        retourner soi.taille + taille\n\
                      montrer(taille=3)\n";
        let s = Symboles::lire(source).unwrap();
        let imports: Vec<_> = s
            .imports
            .iter()
            .map(|i| (i.module.as_str(), i.membre.as_deref(), i.nom.as_str()))
            .collect();
        assert_eq!(
            imports,
            [
                ("outils", Some("aider"), "aide"),
                ("outils", Some("montrer"), "montrer"),
                ("a", None, "a")
            ]
        );
        assert_eq!(s.nommes, ["taille"]);
        assert_eq!(memes(source, 5, 21), [(5, 21), (6, 32)]);
        assert_eq!(memes(source, 4, 5), [(4, 5)]);
    }
}
