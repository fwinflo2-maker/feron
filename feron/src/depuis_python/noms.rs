//! Première lecture d'un programme Python : quels noms il définit, et où.
//!
//! `list` est un type pour qui ne l'a pas pris comme nom de variable. Il faut
//! donc savoir, à chaque endroit, à qui appartient un nom.

use super::expressions::allonger;
use super::lecture::{Genre, Jeton, Programme};
use super::tables::{est_mot_python, module, ANNOTATIONS, PRIS, VALEURS};
use crate::internes::Interne;
use std::collections::{HashMap, HashSet};

/// Des jetons à traduire : ceux du programme, ou ceux d'une insertion dans un
/// texte formaté, qui sont alors tous dans la même portée.
pub struct Vue<'a> {
    pub jetons: &'a [Jeton],
    pub paires: &'a [usize],
    pub portee: Option<usize>,
}

impl Vue<'_> {
    /// Vrai si le jeton `k`, qui n'est pas un texte, s'écrit ainsi.
    pub fn est(&self, k: usize, ecrit: &str) -> bool {
        self.jetons
            .get(k)
            .is_some_and(|j| j.genre != Genre::Texte && j.texte == ecrit)
    }

    /// Pareil pour le jeton qui suit `k`, s'il est avant `fin`.
    pub fn suit(&self, k: usize, fin: usize, ecrit: &str) -> bool {
        k + 1 < fin && self.est(k + 1, ecrit)
    }

    pub fn genre(&self, k: usize) -> Option<Genre> {
        self.jetons.get(k).map(|j| j.genre)
    }

    pub fn est_nom(&self, k: usize) -> bool {
        self.genre(k) == Some(Genre::Nom) && !est_mot_python(&self.jetons[k].texte)
    }

    pub fn texte(&self, k: usize) -> &str {
        self.jetons.get(k).map_or("", |j| &j.texte)
    }

    pub fn ouvre(&self, k: usize) -> bool {
        self.est(k, "(") || self.est(k, "[") || self.est(k, "{")
    }

    pub fn ferme(&self, k: usize) -> bool {
        self.est(k, ")") || self.est(k, "]") || self.est(k, "}")
    }

    /// Vrai si une valeur finit ici : ce qui suit peut alors l'appeler.
    pub fn finit_une_valeur(&self, k: usize) -> bool {
        self.est_nom(k) || self.genre(k) == Some(Genre::Texte) || self.ferme(k)
    }

    /// Les deux-points qui terminent un en-tête ou les paramètres d'un lambda.
    pub fn deux_points(&self, debut: usize, fin: usize) -> Option<usize> {
        self.chercher(debut, fin, ":")
    }

    /// Première place de `ecrit`, hors des parenthèses et des lambdas.
    pub fn chercher(&self, debut: usize, fin: usize, ecrit: &str) -> Option<usize> {
        let mut k = debut;
        while k < fin {
            if self.est(k, ecrit) {
                return Some(k);
            }
            if self.ouvre(k) {
                k = self.paires[k];
            } else if self.est(k, "lambda") {
                k = self.chercher(k + 1, fin, ":")?;
            }
            k += 1;
        }
        None
    }

    /// Les morceaux que sépare `signe`, hors des parenthèses et des lambdas.
    /// Dans `f(x for a, b in c)`, la virgule ne sépare pas deux valeurs.
    pub fn morceaux(&self, debut: usize, fin: usize, signe: &str) -> Vec<(usize, usize)> {
        let mut morceaux = Vec::new();
        if signe == "," && self.chercher(debut, fin, "for").is_some() {
            return vec![(debut, fin)];
        }
        let mut depart = debut;
        while let Some(k) = self.chercher(depart, fin, signe) {
            morceaux.push((depart, k));
            depart = k + 1;
        }
        if depart < fin {
            morceaux.push((depart, fin));
        }
        morceaux
    }

    /// Début de la valeur dont le membre commence par le point `k`.
    pub fn racine(&self, debut: usize, k: usize) -> usize {
        let mut p = k.saturating_sub(1);
        loop {
            if self.ferme(p) {
                p = self.paires[p];
                if p > debut && self.finit_une_valeur(p - 1) {
                    p -= 1;
                    continue;
                }
            } else if p >= debut + 2 && self.est(p - 1, ".") {
                p -= 2;
                continue;
            }
            return p.max(debut);
        }
    }

    /// Mot qui ouvre un bloc au début de `debut..fin`, s'il y en a un.
    pub fn en_tete(&self, debut: usize, fin: usize) -> Option<&str> {
        const BLOCS: [&str; 11] = [
            "if", "elif", "else", "for", "while", "try", "except", "finally", "with", "def",
            "class",
        ];
        let mot = self.texte(debut);
        if self.genre(debut) != Some(Genre::Nom) {
            return None;
        }
        let souple = (mot == "match" || mot == "case")
            && self.est(fin - 1, ":")
            && debut + 2 < fin
            && !self.est(debut + 1, "=")
            && !self.est(debut + 1, ".");
        (BLOCS.contains(&mot) || mot == "async" || souple).then_some(mot)
    }

    /// Instructions simples d'une ligne : toutes, ou celles qui suivent les
    /// deux-points d'un en-tête.
    pub fn simples(&self, debut: usize, fin: usize) -> Vec<(usize, usize)> {
        let depart = match self.en_tete(debut, fin) {
            None => debut,
            Some(_) => self.deux_points(debut, fin).map_or(fin, |k| k + 1),
        };
        let mut simples = self.morceaux(depart, fin, ";");
        simples.retain(|(a, b)| a < b);
        simples
    }
}

#[derive(Default)]
struct Portee {
    parent: Option<usize>,
    classe: bool,
    noms: HashSet<String>,
}

/// Ce que l'on sait du programme entier avant de le traduire.
#[derive(Default)]
pub struct Noms {
    portees: Vec<Portee>,
    /// Portée de chaque jeton du programme.
    portee_de: Vec<usize>,
    /// Méthodes définies par les classes du programme.
    pub methodes: HashSet<String>,
    pub parametres: HashSet<String>,
    /// Attributs qui changent quelque part : `x.nom = ...`.
    pub changes: HashSet<String>,
    /// Noms à changer, parce que Feron les emploie déjà.
    pub renommes: HashMap<String, String>,
    /// Noms importés d'un module que Feron remplace : ce module et ses membres.
    pub modules: HashMap<String, &'static str>,
    /// Modules Python, et variables qui tiennent un objet de Python.
    pub de_python: HashSet<String>,
    pub modules_python: HashSet<String>,
    /// Variables qui tiennent un ensemble.
    pub ensembles: HashSet<String>,
    /// Variables et attributs qui reçoivent un texte, une liste, un
    /// dictionnaire ou un ensemble écrit sur place.
    pub natifs: HashSet<String>,
    pub dictionnaires: HashSet<String>,
    /// Classes du programme, et parmi elles les énumérations simples.
    pub classes: HashSet<String>,
    pub enums: HashSet<String>,
    /// Attributs déclarés dans le corps des classes.
    pub champs: HashSet<String>,
    utilises: HashSet<String>,
    /// Vrai si `sys` ne sert qu'à quitter le programme ou à `print(file=…)`.
    pub sys_pour_quitter: bool,
}

impl Noms {
    pub fn lire(p: &Programme) -> Self {
        let v = Vue {
            jetons: &p.jetons,
            paires: &p.paires,
            portee: None,
        };
        let mut noms = Self {
            portees: vec![Portee::default()],
            portee_de: vec![0; p.jetons.len()],
            utilises: p.jetons.iter().map(|j| j.texte.clone()).collect(),
            ..Self::default()
        };
        // Blocs ouverts : leur niveau et leur portée.
        let mut pile: Vec<(usize, usize)> = Vec::new();
        for ligne in &p.lignes {
            while pile.last().is_some_and(|(n, _)| *n >= ligne.niveau) {
                pile.pop();
            }
            let ici = pile.last().map_or(0, |(_, portee)| *portee);
            noms.portee_de[ligne.debut..ligne.fin].fill(ici);
            let (debut, fin) = (ligne.debut, ligne.fin);
            let mot = debut + usize::from(v.est(debut, "async"));
            if v.est(mot, "def") || v.est(mot, "class") {
                let nouvelle = noms.definir(&v, mot, fin, ici);
                pile.push((ligne.niveau, nouvelle));
            }
            noms.lier(&v, debut, fin);
            for (a, b) in v.simples(debut, fin) {
                noms.lier_une_instruction(&v, a, b);
            }
        }
        noms.importer(&v, p);
        let du_corps = noms.portees.iter().filter(|p| p.classe);
        let champs = du_corps.flat_map(|p| p.noms.iter().cloned()).collect();
        noms.champs = champs;
        // Deux passages : une variable peut en recevoir une autre, lue plus bas.
        for _ in 0..2 {
            for ligne in &p.lignes {
                noms.suivre_les_objets(&v, ligne.debut, ligne.fin);
            }
        }
        noms.renommer(&v);
        noms
    }

    /// Portée d'une fonction ou d'une classe, dont le mot est en `mot`.
    fn definir(&mut self, v: &Vue, mot: usize, fin: usize, ici: usize) -> usize {
        let classe = v.est(mot, "class");
        let nom = v.texte(mot + 1).to_string();
        if classe {
            self.classes.insert(nom.clone());
            if est_une_enumeration(v, mot, fin) {
                self.enums.insert(nom.clone());
            }
        } else if self.portees[ici].classe {
            self.methodes.insert(nom.clone());
        }
        self.portees[ici].noms.insert(nom);
        let nouvelle = self.portees.len();
        self.portees.push(Portee {
            parent: Some(ici),
            classe,
            noms: HashSet::new(),
        });
        let corps = v.deux_points(mot, fin).map_or(fin, |k| k + 1);
        let depart = if classe { corps } else { mot + 2 };
        self.portee_de[depart.min(fin)..fin].fill(nouvelle);
        if !classe && v.est(mot + 2, "(") {
            for (a, b) in v.morceaux(mot + 3, v.paires[mot + 2], ",") {
                if let Some(k) = (a..b).find(|k| v.est_nom(*k)) {
                    self.parametres.insert(v.texte(k).into());
                    self.portees[nouvelle].noms.insert(v.texte(k).into());
                }
            }
        }
        nouvelle
    }

    fn ajouter(&mut self, v: &Vue, k: usize) {
        let portee = self.portee_de[k];
        self.portees[portee].noms.insert(v.texte(k).into());
    }

    /// Noms qui reçoivent une valeur entre `debut` et `fin` : `a, (b, *c)`.
    fn recevoir(&mut self, v: &Vue, debut: usize, fin: usize) {
        let mut k = debut;
        while k < fin {
            if v.est(k, "[") && k > debut && v.finit_une_valeur(k - 1) {
                k = v.paires[k];
            } else if v.est_nom(k) {
                let membre = k > debut && v.est(k - 1, ".");
                let suite = ["(", "[", "."].iter().any(|s| v.suit(k, fin, s));
                if membre && !suite {
                    self.changes.insert(v.texte(k).into());
                } else if !membre && !suite {
                    self.ajouter(v, k);
                }
            }
            k += 1;
        }
    }

    /// Ce qui donne une valeur à un nom n'importe où dans une ligne.
    fn lier(&mut self, v: &Vue, debut: usize, fin: usize) {
        for k in debut..fin {
            if v.est(k, "for") {
                let dans = v.chercher(k + 1, fin, "in").unwrap_or(k + 1);
                self.recevoir(v, k + 1, dans);
            } else if v.est(k, "as") || v.est(k, "lambda") {
                let noms = match v.est(k, "as") {
                    true => k + 1..(k + 2).min(fin),
                    false => k + 1..v.deux_points(k + 1, fin).unwrap_or(k + 1),
                };
                for n in noms.filter(|n| v.est_nom(*n) && !v.est(n - 1, "=")) {
                    self.ajouter(v, n);
                }
            } else if v.est(k, ":=") {
                self.ajouter(v, k - 1);
            }
        }
    }

    fn lier_une_instruction(&mut self, v: &Vue, a: usize, b: usize) {
        if v.est(a, "global") || v.est(a, "nonlocal") {
            for k in (a + 1..b).filter(|k| v.est_nom(*k)) {
                self.portees[0].noms.insert(v.texte(k).into());
            }
            return;
        }
        if v.est(a, "import") || v.est(a, "from") {
            return;
        }
        let egal = (a..b)
            .rev()
            .find(|k| v.est(*k, "=") && hors_de_tout(v, a, *k));
        let augmente = (a..b).find(|k| {
            let signe = v.texte(*k);
            v.genre(*k) == Some(Genre::Signe)
                && signe.ends_with('=')
                && !matches!(signe, "=" | "==" | "!=" | "<=" | ">=" | ":=")
        });
        if let Some(k) = egal.or(augmente).or_else(|| v.deux_points(a, b)) {
            // Une annotation ne reçoit rien : elle s'arrête aux deux-points.
            self.recevoir(v, a, v.deux_points(a, k).unwrap_or(k));
        }
    }

    fn importer(&mut self, v: &Vue, p: &Programme) {
        let mut sys = false;
        for ligne in &p.lignes {
            for (a, b) in v.simples(ligne.debut, ligne.fin) {
                if v.est(a, "import") {
                    for (a, b) in v.morceaux(a + 1, b, ",") {
                        let comme = v.chercher(a, b, "as");
                        let local = v.texte(comme.map_or(a, |k| k + 1)).to_string();
                        let seul = comme.unwrap_or(b) == a + 1;
                        sys |= seul && v.est(a, "sys");
                        match module(v.texte(a)) {
                            Some((_, membres)) if seul && emplois_connus(v, &local, membres) => {
                                let python = VALEURS_DE_MODULES
                                    .iter()
                                    .find(|m| **m == v.texte(a))
                                    .copied();
                                self.modules.extend(python.map(|m| (local.clone(), m)));
                            }
                            _ => {
                                self.modules_python.insert(local.clone());
                                self.de_python.insert(local.clone());
                            }
                        }
                        self.ajouter(v, comme.map_or(a, |k| k + 1));
                    }
                } else if v.est(a, "from") {
                    self.importer_des_noms(v, a, b);
                }
            }
        }
        self.sys_pour_quitter = sys
            && (1..v.jetons.len())
                .filter(|k| v.est(*k, "sys") && !v.est(k - 1, "import"))
                .all(|k| {
                    let cle = k > 1 && v.est(k - 1, "=") && v.est(k - 2, "file");
                    v.est(k + 1, ".") && (v.est(k + 2, "exit") || cle && v.est(k + 2, "stderr"))
                });
        if self.sys_pour_quitter {
            self.de_python.remove("sys");
        }
    }

    fn importer_des_noms(&mut self, v: &Vue, a: usize, b: usize) {
        let Some(mot) = v.chercher(a, b, "import") else {
            return;
        };
        let source = v.texte(a + 1);
        let remplace = mot == a + 2 && (module(source).is_some() || ABSORBES.contains(&source));
        for k in mot + 1..b {
            let nomme = v.est_nom(k) && !v.suit(k, b, "as");
            if !nomme || source == "typing" && ANNOTATIONS.contains(&v.texte(k)) {
                continue;
            }
            self.ajouter(v, k);
            if !remplace {
                self.de_python.insert(v.texte(k).into());
            }
        }
    }

    /// Note les variables qui reçoivent un objet de Python ou un ensemble.
    fn suivre_les_objets(&mut self, v: &Vue, debut: usize, fin: usize) {
        for (a, b) in v.simples(debut, fin) {
            let Some(egal) = v.chercher(a, b, "=") else {
                continue;
            };
            if egal == a || egal + 1 >= b {
                continue;
            }
            let valeur = egal + 1;
            // `self.pile: list = []` : le nom est avant les deux-points.
            let cible = v.deux_points(a, egal).unwrap_or(egal) - 1;
            let nom = v.texte(cible).to_string();
            let de_python = self.de_python.contains(v.texte(valeur))
                && !self.rend_une_valeur(v, valeur, b, false)
                && !(["sys", "os"].contains(&v.texte(valeur)) && v.est(b - 1, "]"));
            if de_python || v.est(valeur, "open") {
                self.de_python.insert(nom);
                continue;
            }
            if est_un_ensemble(v, valeur, b) {
                self.ensembles.insert(nom.clone());
            }
            let natif = v.genre(valeur) == Some(Genre::Texte)
                || v.est(valeur, "[")
                || v.est(valeur, "{")
                || v.suit(valeur, b, "(") && FABRIQUES.contains(&v.texte(valeur));
            if v.est(valeur, "dict") || v.est(valeur, "{") && !est_un_ensemble(v, valeur, b) {
                self.dictionnaires.insert(nom.clone());
            }
            if natif {
                self.natifs.insert(nom);
            }
        }
        // avec `with open(...) as f`, la variable est un fichier de Python.
        if v.est(debut, "with") {
            for k in debut..fin {
                let ressource = (debut..k)
                    .rev()
                    .find(|n| v.est_nom(*n) && v.suit(*n, k, "("));
                if v.est(k, "as")
                    && ressource.is_some_and(|n| {
                        v.est(n, "open") || self.de_python.contains(v.texte(v.racine(debut, n + 1)))
                    })
                {
                    self.de_python.insert(v.texte(k + 1).into());
                }
            }
        }
    }

    fn renommer(&mut self, v: &Vue) {
        // Un nom de Feron ne gêne que si la traduction va l'écrire.
        let ecrit = |feron: &str| {
            // Les fonctions que la traduction ajoute en appellent d'autres ; celles
            // de min et max ne servent qu'avec une valeur par défaut.
            let defaut = v.jetons.iter().any(|j| j.texte == "default");
            let aide = v.jetons.iter().any(|j| {
                super::aides::appelle(&j.texte, feron)
                    && (defaut || !matches!(j.texte.as_str(), "min" | "max"))
            });
            aide || VALEURS.iter().filter(|(_, f)| *f == feron).any(|(p, _)| {
                v.jetons.iter().any(|j| match j.genre {
                    Genre::Nom => j.texte == *p,
                    Genre::Texte => j.texte.contains(&format!("{p}(")),
                    _ => false,
                })
            })
        };
        let tous: HashSet<&String> = self
            .portees
            .iter()
            .filter(|p| !p.classe)
            .flat_map(|p| &p.noms)
            .collect();
        let mut renommes = HashMap::new();
        for nom in &tous {
            let fourni = Interne::TOUTES.iter().any(|i| i.nom() == nom.as_str());
            let pris = PRIS.contains(&nom.as_str())
                || fourni && !VALEURS.iter().any(|(p, f)| p == f && p == nom) && ecrit(nom);
            if pris {
                let mut nouveau = format!("{nom}_");
                while tous.contains(&nouveau) {
                    nouveau.push('_');
                }
                renommes.insert((*nom).clone(), nouveau);
            }
        }
        if tous.iter().any(|n| *n == "self") && !tous.iter().any(|n| *n == "soi") {
            renommes.insert("self".into(), "soi".into());
        }
        self.renommes = renommes;
    }

    /// Vrai si le nom `k` est celui d'une variable ou d'une fonction du
    /// programme, à cet endroit.
    pub fn est_du_programme(&self, v: &Vue, k: usize) -> bool {
        let nom = v.texte(k);
        let mut portee = Some(self.portee(v, k));
        let mut ici = true;
        while let Some(rang) = portee {
            let p = &self.portees[rang];
            if (ici || !p.classe) && p.noms.contains(nom) {
                return true;
            }
            ici = false;
            portee = p.parent;
        }
        false
    }

    pub fn portee(&self, v: &Vue, k: usize) -> usize {
        v.portee.unwrap_or_else(|| self.portee_de[k])
    }

    pub fn dans_une_classe(&self, v: &Vue, k: usize) -> bool {
        self.portees[self.portee(v, k)].classe
    }

    pub fn au_dehors(&self, v: &Vue, k: usize) -> bool {
        self.portee(v, k) == 0
    }

    /// Un nom que le programme n'emploie pas.
    pub fn libre(&self, base: &str) -> String {
        let mut nom = base.to_string();
        while self.utilises.contains(&nom) {
            nom.push('_');
        }
        nom
    }

    /// Nom donné dans la traduction au module que Feron met à la place.
    pub fn nom_de_module(&self, python: &str, local: &str) -> String {
        let feron = module(python).map_or(python, |(feron, _)| feron);
        match local == python && !self.utilises.contains(feron) {
            true => feron.into(),
            false => local.into(),
        }
    }

    pub fn ecrire_un_membre(&self, nom: &str) -> String {
        allonger(nom)
    }

    /// Vrai si l'appel qui finit en `fin` rend un texte, un nombre ou une
    /// liste, que Feron reçoit sous sa propre forme.
    pub fn rend_une_valeur(&self, v: &Vue, debut: usize, fin: usize, de_texte: bool) -> bool {
        if !v.est(fin - 1, ")") || v.paires[fin - 1] <= debut {
            return false;
        }
        let nom = v.texte(v.paires[fin - 1] - 1);
        RENDENT.contains(&nom)
            || ["math", "random", "statistics", "string"].contains(&v.texte(debut))
            || de_texte && !nom.starts_with(char::is_uppercase) && nom != "compile"
    }

    /// Le nom tel que la traduction l'écrit.
    pub fn ecrire<'a>(&'a self, nom: &'a str) -> &'a str {
        self.renommes.get(nom).map_or(nom, String::as_str)
    }
}

/// Modules de Python dont la traduction absorbe tout ce qu'elle emploie.
pub const ABSORBES: [&str; 5] = ["typing", "dataclasses", "abc", "enum", "__future__"];

/// Ce qui crée une valeur ordinaire.
const FABRIQUES: [&str; 8] = [
    "list",
    "dict",
    "set",
    "str",
    "sorted",
    "tuple",
    "frozenset",
    "input",
];

/// Fonctions de la bibliothèque de Python qui rendent un texte, un nombre, une
/// liste ou un dictionnaire ordinaires.
const RENDENT: [&str; 44] = [
    "read",
    "readline",
    "readlines",
    "decode",
    "load",
    "loads",
    "dumps",
    "findall",
    "split",
    "sub",
    "group",
    "groups",
    "strftime",
    "isoformat",
    "listdir",
    "getcwd",
    "getenv",
    "join",
    "basename",
    "dirname",
    "splitext",
    "abspath",
    "exists",
    "isfile",
    "isdir",
    "getsize",
    "most_common",
    "hexdigest",
    "time",
    "perf_counter",
    "total_seconds",
    "weekday",
    "timestamp",
    "mean",
    "median",
    "token_hex",
    "as_posix",
    "read_text",
    "text",
    "escape",
    "quote",
    "unquote",
    "urlencode",
    "fill",
];

/// `class Nom(Enum):` ou `class Nom(enum.Enum):`, sans rien d'autre.
fn est_une_enumeration(v: &Vue, mot: usize, fin: usize) -> bool {
    let o = mot + 2;
    o < fin && v.est(o, "(") && {
        let f = v.paires[o];
        v.est(f - 1, "Enum") && (f == o + 2 || f == o + 4 && v.est(o + 1, "enum"))
    }
}

const VALEURS_DE_MODULES: [&str; 3] = ["math", "random", "json"];

/// Vrai si la place `k` n'est dans aucune parenthèse ouverte depuis `debut`.
fn hors_de_tout(v: &Vue, debut: usize, k: usize) -> bool {
    !(debut..k).any(|o| v.ouvre(o) && v.paires[o] > k)
}

pub fn est_un_ensemble(v: &Vue, debut: usize, fin: usize) -> bool {
    let appel = (v.est(debut, "set") || v.est(debut, "frozenset")) && v.suit(debut, fin, "(");
    let ecrit = v.est(debut, "{") && debut + 1 != v.paires[debut] && {
        let fin = v.paires[debut];
        v.chercher(debut + 1, fin, ":").is_none() && !v.est(debut + 1, "**")
    };
    let ouvrant = if appel { debut + 1 } else { debut };
    (appel || ecrit) && v.paires[ouvrant] + 1 == fin
}

/// Vrai si le programme n'emploie d'un module que des membres connus de Feron.
fn emplois_connus(v: &Vue, local: &str, membres: &[(&str, &str)]) -> bool {
    (1..v.jetons.len())
        .filter(|k| v.est(*k, local) && !v.est(k - 1, ".") && !v.est(k - 1, "import"))
        .filter(|k| !v.est(k - 1, "as"))
        .all(|k| v.est(k + 1, ".") && membres.iter().any(|(python, _)| v.est(k + 2, python)))
        && !v.jetons.iter().any(|j| {
            j.genre == Genre::Texte
                && j.texte.starts_with(['f', 'F'])
                && j.texte.contains(&format!("{local}."))
                && !membres
                    .iter()
                    .any(|(python, _)| j.texte.contains(&format!("{local}.{python}")))
        })
}
