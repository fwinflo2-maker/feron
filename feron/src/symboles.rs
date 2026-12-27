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

/// Ce que l'on sait d'une valeur sans exécuter le programme.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub enum Type {
    #[default]
    Inconnu,
    /// `x = rien` : n'apprend rien de plus.
    Inchange,
    /// Une valeur de Feron, écrite telle quelle : `{}`, `"a"`, `12`.
    Fourni,
    /// `x: Livre` ou `x = Livre(...)`, avec le nom tel qu'il est écrit.
    Classe(String),
    /// Une liste, avec les types de ses éléments. Vrai si le programme les
    /// annonce : `livres: liste[Livre]`.
    Liste(Vec<Type>, bool),
    /// `x += ...` : la valeur garde son type, une liste reçoit des éléments.
    Ajoute(Box<Type>),
    /// La valeur de `a.b`.
    Valeur(String),
    /// Un élément de `a.b` : `a.b[0]`, `pour x dans a.b`.
    Element(String),
}

/// Ce que devient une valeur là où elle est lue.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub enum Emploi {
    /// Parcourue, comparée, ou l'objet d'une méthode : rien d'autre ne la garde.
    #[default]
    Sur,
    /// Donnée seule ou en premier à cette fonction.
    Donne(String),
    /// Rangée, renvoyée ou donnée : une autre variable peut la changer.
    Fuite,
}

/// `livres.ajouter(x)` ou `livres[0] = x`
#[derive(Debug, Clone)]
pub struct Ajout {
    /// La liste, comme [`Membre::objet`], et son dernier nom.
    pub objet: String,
    pub nom: String,
    pub portee: usize,
    /// Ce qu'elle reçoit, sous la forme d'une liste.
    pub type_: Type,
}

#[derive(Debug, Clone)]
pub struct Occurrence {
    pub nom: String,
    pub etendue: Etendue,
    pub portee: usize,
    /// Présente si le nom reçoit une valeur ici.
    pub ecrite: Option<Sorte>,
    pub type_: Type,
    pub emploi: Emploi,
    /// Feron refuse toute valeur d'un autre type : `attribut a: texte`.
    pub garde: bool,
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
    /// Classes et interfaces dont celle-ci hérite, telles qu'elles sont écrites.
    pub bases: Vec<String>,
    pub fiche: bool,
    /// Chaque nom seul sur sa ligne est un membre.
    pub enumeration: bool,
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

/// Ce qui est écrit avant un point.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Recepteur {
    /// Une suite de noms : voir [`Membre::objet`].
    Noms,
    /// `Livre(...)` ou `parent()`
    Appel(String),
    /// `livres[0]`
    Element(String),
    /// Un texte ou un dictionnaire écrit tel quel.
    Fourni,
    Autre,
}

/// `f(nom=1)`, ou `**` à la place du nom.
#[derive(Debug, Clone)]
pub struct Donne {
    pub nom: String,
    pub place: Etendue,
    pub portee: usize,
    /// Ce qui est appelé, `a.b` ; vide si ce n'est pas une suite de noms.
    pub appele: String,
    /// Dernier nom avant la parenthèse, et sa place s'il suit un point.
    pub dernier: String,
    pub methode: Option<Etendue>,
}

/// `objet.nom`
#[derive(Debug, Clone)]
pub struct Membre {
    /// Tout ce qui précède : `a.b` dans `a.b.nom`. Vide si ce n'est pas une
    /// suite de noms.
    pub objet: String,
    /// Dernier nom avant le point ; vide s'il n'y en a pas.
    pub voisin: String,
    pub nom: String,
    pub place: Etendue,
    pub portee: usize,
    pub recepteur: Recepteur,
    /// Ce qu'il reçoit : `objet.nom = valeur`.
    pub ecrit: Option<Type>,
    pub emploi: Emploi,
}

/// Aucun module n'est rangé dans autant de dossiers.
const NOMS_SUIVIS: usize = 64;
/// Un appel plus long que cela n'est pas relu à l'envers.
const JETONS_REMONTES: usize = 256;
/// Une liste écrite avec plus de sortes d'éléments reste inconnue.
const SORTES_SUIVIES: usize = 16;

#[derive(Debug, Default)]
pub struct Symboles {
    pub occurrences: Vec<Occurrence>,
    pub portees: Vec<Portee>,
    pub imports: Vec<Import>,
    pub membres: Vec<Membre>,
    /// Noms donnés dans un appel : `f(nom=1)`.
    pub nommes: Vec<String>,
    pub donnes: Vec<Donne>,
    pub ajouts: Vec<Ajout>,
    /// Textes du programme qui pourraient être un nom.
    pub textes: Vec<String>,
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
            donne: Type::Inconnu,
        }
        .programme();
        Ok(symboles)
    }

    /// Portée où ce nom reçoit sa valeur ; `None` s'il vient de Feron.
    pub fn origine(&self, o: &Occurrence) -> Option<usize> {
        self.chercher(&o.nom, o.portee)
    }

    /// Portée où ce nom, lu depuis une autre, reçoit sa valeur.
    pub fn chercher(&self, nom: &str, depuis: usize) -> Option<usize> {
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

    /// Classe de l'objet que `soi` désigne ici.
    pub fn classe_de_soi(&self, portee: usize) -> Option<usize> {
        let methode = self.chercher("soi", portee)?;
        let recu = |o: &&Occurrence| o.portee == methode && o.nom == "soi" && o.ecrite.is_some();
        let mut recus = self.occurrences.iter().filter(recu);
        let seul = recus.next()?.ecrite == Some(Sorte::Parametre) && recus.next().is_none();
        let classe = self.portees[methode].parent?;
        (seul && self.portees[classe].classe).then_some(classe)
    }

    /// Classe la plus proche autour d'une portée.
    pub fn classe_autour(&self, portee: usize) -> Option<usize> {
        let mut ici = Some(portee);
        while let Some(p) = ici.filter(|p| !self.portees[*p].classe) {
            ici = self.portees[p].parent;
        }
        ici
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
    /// Ce que reçoivent les noms lus par [`Self::cibles`].
    donne: Type,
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
        let emploi = self.emploi(i);
        self.s.occurrences.push(Occurrence {
            nom: nom.clone(),
            etendue: jeton.etendue,
            portee: self.portee,
            ecrite,
            type_: Type::Inconnu,
            emploi,
            garde: false,
        });
        Some(self.s.occurrences.len() - 1)
    }

    fn ouvrir(&mut self, classe: bool, definition: Option<usize>) -> usize {
        self.s.portees.push(Portee {
            parent: Some(self.portee),
            classe,
            definition,
            ..Portee::default()
        });
        self.s.portees.len() - 1
    }

    /// Place qui ferme la parenthèse ouverte en `i`.
    fn fermante(&self, i: usize) -> Option<usize> {
        let mut profondeur = 0;
        for j in i..self.jetons.len() {
            match self.genre(j) {
                Some(Symbole("(" | "[" | "{")) => profondeur += 1,
                Some(Symbole(")" | "]" | "}")) => profondeur -= 1,
                _ => {}
            }
            if profondeur == 0 {
                return Some(j);
            }
        }
        None
    }

    /// Premier de ces symboles hors des parenthèses.
    fn trouver(&self, debut: usize, fin: usize, symboles: &[&str]) -> Option<usize> {
        let mut i = debut;
        while i < fin {
            match self.genre(i) {
                Some(Symbole(s)) if symboles.contains(s) => return Some(i),
                Some(Symbole("(" | "[" | "{")) => i = self.fermante(i)?,
                _ => {}
            }
            i += 1;
        }
        None
    }

    /// `a.b.c` à partir de `i`, et la place qui suit.
    fn chaine(&self, mut i: usize) -> Option<(String, usize)> {
        let mut noms = Vec::new();
        loop {
            let Some(Nom(nom)) = self.genre(i) else {
                return None;
            };
            noms.push(nom.as_str());
            i += 1;
            if !self.est(i, ".") {
                return Some((noms.join("."), i));
            }
            i += 1;
        }
    }

    /// Type écrit entre ces places : `Livre`, `liste[texte]`, `Livre ou rien`.
    fn annotation(&self, debut: usize, mut fin: usize) -> Type {
        if fin >= debut + 3
            && self.genre(fin - 1) == Some(&Mot(MotCle::Rien))
            && self.genre(fin - 2) == Some(&Mot(MotCle::Ou))
        {
            fin -= 2;
        }
        match self.chaine(debut) {
            Some((nom, i))
                if nom == "liste" && i + 1 < fin && self.fermante(i) == Some(fin - 1) =>
            {
                Type::Liste(vec![self.annotation(i + 1, fin - 1)], true)
            }
            Some((nom, i)) if i == fin || self.est(i, "[") && self.fermante(i) == Some(fin - 1) => {
                Type::Classe(nom)
            }
            _ => Type::Inconnu,
        }
    }

    /// Type de la valeur écrite entre ces places, s'il se voit.
    fn type_ecrit(&self, debut: usize, fin: usize) -> Type {
        let seul = debut + 1 == fin;
        match self.genre(debut) {
            Some(Mot(MotCle::Rien)) if seul => Type::Inchange,
            Some(
                TypeJeton::Entier(_)
                | TypeJeton::Grand(_)
                | TypeJeton::Decimal(_)
                | TypeJeton::Texte(_)
                | TypeJeton::Format(_)
                | Mot(MotCle::Vrai | MotCle::Faux),
            ) if seul => Type::Fourni,
            Some(Symbole("[")) if self.fermante(debut) == Some(fin - 1) => {
                Type::Liste(self.elements(debut + 1, fin - 1), false)
            }
            Some(Symbole("{")) if self.fermante(debut) == Some(fin - 1) => Type::Fourni,
            Some(Nom(_)) => match self.chaine(debut) {
                Some((nom, i)) if i == fin => Type::Valeur(nom),
                Some((nom, i))
                    if self.est(i, "[")
                        && self.fermante(i) == Some(fin - 1)
                        && self.trouver(i + 1, fin - 1, &[":"]).is_none() =>
                {
                    Type::Element(nom)
                }
                Some((nom, i)) if self.est(i, "(") && self.fermante(i) == Some(fin - 1) => {
                    Type::Classe(nom)
                }
                _ => Type::Inconnu,
            },
            _ => Type::Inconnu,
        }
    }

    /// Vrai si la valeur se partage entre plusieurs noms : `a, b` ou `(a, b)`.
    fn plusieurs(&self, fin: usize) -> bool {
        matches!(self.genre(self.pos), Some(Symbole("(" | "[" | "*")))
            || self.trouver(self.pos, fin, &[","]).is_some()
    }

    /// Types des éléments écrits entre deux crochets.
    fn elements(&self, debut: usize, fin: usize) -> Vec<Type> {
        let mut types = Vec::new();
        let (mut premier, mut i) = (debut, debut);
        while i <= fin {
            match self.genre(i) {
                Some(Mot(MotCle::Pour)) if i < fin => {
                    // Les variables de `[x pour x dans l]` n'existent que là.
                    return vec![match self.type_ecrit(debut, i) {
                        t @ (Type::Classe(_) | Type::Fourni) => t,
                        _ => Type::Inconnu,
                    }];
                }
                Some(Symbole("(" | "[" | "{")) if i < fin => match self.fermante(i) {
                    Some(f) => i = f,
                    None => return vec![Type::Inconnu],
                },
                _ if i == fin || self.est(i, ",") => {
                    if premier < i {
                        let type_ = self.type_ecrit(premier, i);
                        if !types.contains(&type_) {
                            types.push(type_);
                        }
                    }
                    if types.len() > SORTES_SUIVIES {
                        return vec![Type::Inconnu];
                    }
                    premier = i + 1;
                }
                _ => {}
            }
            i += 1;
        }
        types
    }

    /// Type de ce que donne `dans livres`, dont le premier mot est en `dans`.
    fn parcouru(&self, dans: usize) -> Type {
        let mut fin = dans + 1;
        while !self.fin_de_ligne(fin) {
            match self.genre(fin) {
                Some(Symbole(",")) => return Type::Inconnu,
                Some(Symbole(":" | ")" | "]" | "}")) => break,
                Some(Mot(MotCle::Si | MotCle::Pour)) => break,
                Some(Symbole("(" | "[" | "{")) => match self.fermante(fin) {
                    Some(f) => fin = f,
                    None => return Type::Inconnu,
                },
                _ => {}
            }
            fin += 1;
        }
        match self.type_ecrit(dans + 1, fin) {
            Type::Valeur(nom) => Type::Element(nom),
            Type::Liste(mut types, _) if types.len() == 1 => types.remove(0),
            _ => Type::Inconnu,
        }
    }

    /// Ce que le programme fait du nom placé en `i`.
    fn emploi(&self, i: usize) -> Emploi {
        if self.est(i + 1, "[") {
            return Emploi::Sur;
        }
        if self.est(i + 1, ".") {
            // `f = livres.ajouter` garde de quoi changer la liste.
            let appelee = matches!(self.genre(i + 2), Some(Nom(_))) && self.est(i + 3, "(");
            return if appelee { Emploi::Sur } else { Emploi::Fuite };
        }
        let mut debut = i;
        while self.apres_point(debut) && debut >= 2 && i - debut < 2 * NOMS_SUIVIS {
            debut -= 2;
        }
        let compare = |i: usize| {
            matches!(
                self.genre(i),
                Some(Symbole("==" | "!=" | "<" | ">" | "<=" | ">="))
            )
        };
        let Some(avant) = debut.checked_sub(1).filter(|_| !self.apres_point(debut)) else {
            return Emploi::Fuite;
        };
        match self.genre(avant) {
            Some(Mot(
                MotCle::Dans | MotCle::Si | MotCle::SinonSi | MotCle::TantQue | MotCle::Non,
            )) => Emploi::Sur,
            _ if compare(avant) || compare(i + 1) => Emploi::Sur,
            Some(Symbole("(")) if self.est(i + 1, ")") || self.est(i + 1, ",") => {
                match avant.checked_sub(1).and_then(|f| Some((f, self.genre(f)?))) {
                    Some((f, Nom(nom))) if !self.apres_point(f) => Emploi::Donne(nom.clone()),
                    _ => Emploi::Fuite,
                }
            }
            _ => Emploi::Fuite,
        }
    }

    /// Retient ce que reçoit la liste nommée en `i`.
    fn ajouter(&mut self, i: usize, type_: Type) {
        if let Some(Nom(nom)) = self.genre(i) {
            let ajout = Ajout {
                nom: nom.clone(),
                objet: self.suite_de_noms(i),
                portee: self.portee,
                type_: Type::Liste(vec![type_], false),
            };
            self.s.ajouts.push(ajout);
        }
    }

    /// `livres[0] = x`, dont le nom est en `i`.
    fn case(&mut self, i: usize) {
        let Some(fin) = self.fermante(i + 1).filter(|_| self.est(i + 1, "[")) else {
            return;
        };
        if self.est(fin + 1, ".") || self.est(fin + 1, "[") || self.est(fin + 1, "(") {
            return;
        }
        let tranche = self.trouver(i + 2, fin, &[":"]).is_some();
        let type_ = if tranche {
            Type::Inconnu
        } else {
            self.donne.clone()
        };
        self.ajouter(i, type_);
    }

    /// `livres.ajouter(x)`, dont la méthode est en `i`.
    fn methode_de_liste(&mut self, i: usize) {
        let rang = match self.genre(i) {
            Some(Nom(m)) if m == "ajouter" => 0,
            Some(Nom(m)) if m == "insérer" => 1,
            _ => return,
        };
        let Some(fin) = self.fermante(i + 1).filter(|_| self.est(i + 1, "(")) else {
            return;
        };
        let mut debut = i + 2;
        for _ in 0..rang {
            debut = self.trouver(debut, fin, &[","]).map_or(fin, |v| v + 1);
        }
        let suite = self.trouver(debut, fin, &[","]).unwrap_or(fin);
        let type_ = self.type_ecrit(debut, suite);
        if let Some(liste) = i.checked_sub(2) {
            self.ajouter(liste, type_);
        }
    }

    /// Ce que reçoit une instruction dont le signe est en `signe`.
    fn type_donne(&self, signe: usize, fin: usize) -> Type {
        if self.est(signe, ":") {
            let egal = self.trouver(signe + 1, fin, &["="]);
            return self.annotation(signe + 1, egal.unwrap_or(fin));
        }
        match self.est(signe, "=") {
            false => Type::Ajoute(Box::new(self.type_ecrit(signe + 1, fin))),
            true if self.plusieurs(signe) => Type::Inconnu,
            true => self.type_ecrit(signe + 1, fin),
        }
    }

    /// Classes nommées après une classe, jusqu'à `fin`.
    fn bases(&self, debut: usize, fin: usize) -> Vec<String> {
        let mut bases = Vec::new();
        let mut i = debut;
        while i < fin {
            let relie = matches!(self.genre(i), Some(Nom(m)) if matches!(m.as_str(), "hérite" | "de" | "respecte"))
                && matches!(self.genre(i + 1), Some(Nom(_)));
            match self.chaine(i).filter(|_| !relie) {
                Some((nom, suite)) => {
                    bases.push(nom);
                    i = suite;
                }
                None => i += 1,
            }
        }
        bases
    }

    /// Ce qui est écrit juste avant un point, et finit en `i`.
    fn recepteur(&self, i: usize) -> Recepteur {
        match self.genre(i) {
            Some(Nom(_)) => Recepteur::Noms,
            Some(TypeJeton::Texte(_) | TypeJeton::Format(_) | Symbole("}")) => Recepteur::Fourni,
            Some(Symbole(ferme @ (")" | "]"))) => {
                let Some(debut) = self.ouvrante(i) else {
                    return Recepteur::Autre;
                };
                let nom = debut.checked_sub(1).map(|a| self.suite_de_noms(a));
                let tranche = || self.trouver(debut + 1, i, &[":"]).is_some();
                match nom.filter(|n| !n.is_empty()) {
                    Some(nom) if *ferme == ")" => Recepteur::Appel(nom),
                    Some(nom) if !tranche() => Recepteur::Element(nom),
                    _ => Recepteur::Autre,
                }
            }
            _ => Recepteur::Autre,
        }
    }

    /// Place qui ouvre la parenthèse fermée en `i`, si elle est proche.
    fn ouvrante(&self, i: usize) -> Option<usize> {
        let mut profondeur = 0;
        (i.saturating_sub(JETONS_REMONTES)..=i).rev().find(|j| {
            match self.genre(*j) {
                Some(Symbole(")" | "]" | "}")) => profondeur += 1,
                Some(Symbole("(" | "[" | "{")) => profondeur -= 1,
                _ => {}
            }
            profondeur == 0
        })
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
                "classe" | "interface" | "fiche" | "énumération" if nommee => {
                    let (fiche, enumeration) = (mot == "fiche", mot == "énumération");
                    self.pos += 1;
                    self.adjectifs();
                    let nom = self.noter(self.pos, Some(Sorte::Classe));
                    self.pos += 1;
                    let bases = self.bases(self.pos, fin);
                    self.heritage(fin);
                    let classe = self.ouvrir(true, nom);
                    let portee = &mut self.s.portees[classe];
                    (portee.bases, portee.fiche) = (bases, fiche);
                    portee.enumeration = enumeration;
                    return Some(classe);
                }
                "attribut" if nommee && interne => {
                    self.pos += 1;
                    self.adjectifs();
                    let nom = self.noter(self.pos, Some(Sorte::Variable));
                    self.pos += 1;
                    let garde = self.est(self.pos, ":");
                    let type_ = self.type_donne(self.pos, fin);
                    if let Some(n) = nom {
                        let o = &mut self.s.occurrences[n];
                        (o.type_, o.garde) = (type_, garde);
                    }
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
                "selon" | "cas"
                    if self.pos + 2 < fin
                        && self.est(fin - 1, ":")
                        && !matches!(suite, Some(Symbole("=" | "." | ":"))) =>
                {
                    let est_cas = mot == "cas";
                    self.pos += 1;
                    let article = est_cas
                        && matches!(self.genre(self.pos), Some(Nom(m)) if m == "un" || m == "une")
                        && matches!(self.genre(self.pos + 1), Some(Nom(_)));
                    self.pos += usize::from(article);
                    self.valeurs(fin);
                    return None;
                }
                _ if self.s.portees[self.portee].enumeration && self.pos + 1 == fin => {
                    self.noter(self.pos, Some(Sorte::Variable));
                    self.pos = fin;
                    return None;
                }
                _ => {}
            }
            if ouvre {
                self.pos += 1;
                if supprimer {
                    self.recevoir(fin, Type::Inchange);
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
                    let type_ = self.type_donne(limite, fin);
                    self.recevoir(limite, type_);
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
            "à" => apres_valeur(i) && matches!(self.genre(i + 1), Some(Nom(m)) if m == "défaut"),
            "défaut" => {
                matches!(self.genre(i.wrapping_sub(1)), Some(Nom(m)) if m == "à")
                    && apres_valeur(i - 1)
            }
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

    /// Noms qui reçoivent une valeur de ce type, jusqu'à `fin`.
    fn recevoir(&mut self, fin: usize, type_: Type) {
        let avant = std::mem::replace(&mut self.donne, type_);
        self.cibles(fin);
        self.donne = avant;
    }

    fn cibles(&mut self, fin: usize) {
        let mut crochets = 0;
        while self.pos < fin {
            let i = self.pos;
            match self.genre(i) {
                Some(Symbole("[")) => crochets += 1,
                Some(Symbole("]")) => crochets -= 1,
                // `(a, b) = paire` ; après un nom, ce serait un appel.
                Some(Symbole("(")) if crochets == 0 && !self.suit_une_valeur(i) => {}
                Some(Nom(_)) if crochets == 0 && !self.apres_point(i) => {
                    let suivie =
                        self.est(i + 1, ".") || self.est(i + 1, "[") || self.est(i + 1, "(");
                    let fiche = self.s.portees[self.portee].fiche;
                    let deux_points = self.est(i + 1, ":");
                    let note = self.noter(i, (!suivie).then_some(Sorte::Variable));
                    if let Some(n) = note {
                        let o = &mut self.s.occurrences[n];
                        // Une fiche garde ses champs comme une classe ses attributs.
                        let champ = fiche && deux_points;
                        (o.type_, o.garde) = (self.donne.clone(), champ);
                    }
                    self.case(i);
                }
                Some(Nom(_)) if crochets == 0 => {
                    let suivie =
                        self.est(i + 1, ".") || self.est(i + 1, "[") || self.est(i + 1, "(");
                    self.valeur();
                    self.case(i);
                    if let Some(m) = self.s.membres.last_mut().filter(|_| !suivie) {
                        m.ecrit = Some(self.donne.clone());
                    }
                    continue;
                }
                _ => {
                    self.valeur();
                    continue;
                }
            }
            self.pos += 1;
        }
    }

    fn suit_une_valeur(&self, i: usize) -> bool {
        let avant = i.checked_sub(1).and_then(|a| self.genre(a));
        matches!(avant, Some(Nom(_) | Symbole(")" | "]")))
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
                    let note = self.noter(self.pos, Some(Sorte::Parametre));
                    self.portee = ici;
                    let reste = self.est(self.pos - 1, "*") || self.est(self.pos - 1, "**");
                    if let Some(n) = note.filter(|_| self.est(self.pos + 1, ":") && !reste) {
                        let fin = self.trouver(self.pos + 2, self.jetons.len(), &[",", ")", "="]);
                        let type_ = fin.map(|f| self.annotation(self.pos + 2, f));
                        self.s.occurrences[n].type_ = type_.unwrap_or_default();
                    }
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
                let avant = i.saturating_sub(2);
                let voisin = match self.genre(avant) {
                    Some(Nom(voisin)) => voisin.clone(),
                    _ => String::new(),
                };
                let membre = Membre {
                    objet: self.suite_de_noms(avant),
                    voisin,
                    nom: nom.clone(),
                    place: self.jetons[i].etendue,
                    portee: self.portee,
                    recepteur: self.recepteur(avant),
                    ecrit: None,
                    emploi: self.emploi(i),
                };
                self.s.membres.push(membre);
                self.methode_de_liste(i);
            }
            Some(TypeJeton::Texte(t)) => {
                let lettre = |c: char| c.is_alphanumeric() || c == '_';
                if !t.is_empty() && t.chars().count() <= 64 && t.chars().all(lettre) {
                    self.s.textes.push(t.to_string());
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
                self.recevoir(fin, Type::Inconnu);
            }
            Some(Mot(MotCle::Pour)) => {
                let mut fin = self.pos;
                while !self.fin_de_ligne(fin) && self.genre(fin) != Some(&Mot(MotCle::Dans)) {
                    fin += 1;
                }
                let type_ = match self.plusieurs(fin) {
                    true => Type::Inconnu,
                    false => self.parcouru(fin),
                };
                self.recevoir(fin, type_);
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
                            donne: Type::Inconnu,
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
                    self.donner(ouvrante, avant, &nom);
                    self.s.nommes.push(nom);
                    self.pos += 1;
                }
                Some(Symbole("**")) if self.pos == ouvrante + 1 || self.est(self.pos - 1, ",") => {
                    self.donner(ouvrante, avant, "**");
                    self.pos += 1;
                }
                _ => self.valeur(),
            }
        }
        self.pos += 1;
        self.portee = avant;
    }

    /// Retient `nom=` dans l'appel dont la parenthèse est en `ouvrante`.
    fn donner(&mut self, ouvrante: usize, portee: usize, nom: &str) {
        let Some(avant) = ouvrante.checked_sub(1) else {
            return;
        };
        let Some(Nom(dernier)) = self.genre(avant).filter(|_| self.est(ouvrante, "(")) else {
            return;
        };
        let donne = Donne {
            nom: nom.to_string(),
            place: self.jetons[self.pos].etendue,
            portee,
            appele: self.suite_de_noms(avant),
            dernier: dernier.clone(),
            methode: self.apres_point(avant).then(|| self.jetons[avant].etendue),
        };
        self.s.donnes.push(donne);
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
    fn ce_que_contient_une_liste() {
        let source = "a = [Livre(), Livre()]\nb: liste[Livre] = []\nc = a[0]\nd = a[1:]\n\
                      a += b\na[0] = Disque()\nsoi.l.ajouter(c)\nb.insérer(0, Livre())\n\
                      pour e dans soi.l:\n    afficher(a)\npour (i, g) dans a:\n    garder(1, a)\n";
        let s = Symboles::lire(source).unwrap();
        let classe = |n: &str| Type::Classe(n.into());
        let livres = |annonce| Type::Liste(vec![classe("Livre")], annonce);
        let ecrites = s.occurrences.iter().filter(|o| o.ecrite.is_some());
        let types: Vec<_> = ecrites.map(|o| (o.nom.as_str(), o.type_.clone())).collect();
        let attendus = [
            ("a", livres(false)),
            ("b", livres(true)),
            ("c", Type::Element("a".into())),
            ("d", Type::Inconnu),
            ("a", Type::Ajoute(Box::new(Type::Valeur("b".into())))),
            ("e", Type::Element("soi.l".into())),
            ("i", Type::Inconnu),
            ("g", Type::Inconnu),
        ];
        assert_eq!(types, attendus);
        let ajouts: Vec<_> = (s.ajouts.iter())
            .map(|a| (a.objet.as_str(), a.type_.clone()))
            .collect();
        let un = |t| Type::Liste(vec![t], false);
        let attendus = [
            ("a", un(classe("Disque"))),
            ("soi.l", un(Type::Valeur("c".into()))),
            ("b", un(classe("Livre"))),
        ];
        assert_eq!(ajouts, attendus);
        let lues = s
            .occurrences
            .iter()
            .filter(|o| o.nom == "a" && o.ecrite.is_none());
        let emplois: Vec<_> = lues.map(|o| o.emploi.clone()).collect();
        let (sur, fuite) = (Emploi::Sur, Emploi::Fuite);
        let donne = Emploi::Donne("afficher".into());
        // c = a[0], d = a[1:], a[0] = ..., afficher(a), dans a, garder(1, a)
        assert_eq!(
            emplois,
            [sur.clone(), sur.clone(), sur.clone(), donne, sur, fuite]
        );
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
