//! Ce que font les éléments d'un dessin : « quand on clique sur Envoyer, montrer
//! le nom dans le message ». Ces actions sont du Feron ordinaire, rangé sous un
//! commentaire que l'IDE retrouve.
//!
//! Une ligne que l'IDE ne sait pas récrire à l'identique est gardée telle
//! quelle : un programme peut toujours aller plus loin que le dessin.

use super::dessin::{en_clair, en_litteral, Chemin, Lien, Piece, Refus};
use std::collections::HashSet;

const ENTETE: &str = "# Ce que font les éléments du dessin.";
const DEPART: &str = "valeurs = {}";
const RETENIR: &str = "fonction retenir(nom):
    fonction garder(valeur):
        valeurs[nom] = valeur
    renvoyer garder";
/// La vue lancée sans action, puis avec.
const LANCEMENT: (&str, &str) = ("vue({}, {})", "vue(valeurs, gestes)");

/// Un morceau de phrase : des mots, ou la valeur d'un élément.
#[derive(Clone, PartialEq, Debug)]
pub enum Bout {
    Dit(String),
    /// Nom de l'élément, et sa valeur de départ comme dans le programme.
    Valeur(String, String),
}

#[derive(Clone, PartialEq, Debug)]
pub enum Effet {
    Ecrire(String, Vec<Bout>),
    Mettre(String, String),
    /// Élément, combien, et la borne à ne pas dépasser.
    Augmenter(String, String, String),
    Diminuer(String, String, String),
    Inverser(String),
    /// Vers un élément, la valeur d'un autre et son départ.
    Copier(String, String, String),
    /// Lignes écrites à la main.
    Libre(String),
}

/// Ce qui arrive quand un élément sert.
#[derive(Clone, PartialEq, Debug)]
pub struct Action {
    pub nom: String,
    pub fonction: String,
    /// L'élément donne sa nouvelle valeur.
    pub recoit: bool,
    /// Elle est retenue avant le reste.
    retient: bool,
    pub effets: Vec<Effet>,
}

#[derive(Clone, PartialEq, Debug)]
pub struct Actions {
    depart: String,
    pub actions: Vec<Action>,
    /// Gestes reliés à la main : nom de l'élément, expression.
    pub autres: Vec<(String, String)>,
    /// Le reste du programme, sans la vue.
    ailleurs: String,
}

/// Une action que l'on peut choisir, et l'élément qu'elle change.
pub struct Proposition {
    pub phrase: String,
    pub icone: &'static str,
    pub cible: Chemin,
    pub effet: Effet,
}

// ---------------------------------------------------------------- Expressions

/// Un texte entre guillemets, puis ce qui le suit.
fn litteral(t: &str) -> Option<(&str, &str)> {
    let mut echappe = false;
    if !t.starts_with('"') {
        return None;
    }
    for (i, c) in t.char_indices().skip(1) {
        match c {
            _ if echappe => echappe = false,
            '\\' => echappe = true,
            '"' => return Some(t.split_at(i + 1)),
            _ => {}
        }
    }
    None
}

/// `valeurs.obtenir("Nom", "")` : nom, valeur de départ, et ce qui suit.
pub fn obtenir(t: &str) -> Option<(String, String, &str)> {
    let (nom, reste) = litteral(t.strip_prefix("valeurs.obtenir(")?)?;
    let reste = reste.strip_prefix(", ")?;
    let (depart, reste) = match litteral(reste) {
        Some(lu) => lu,
        None => reste.split_at(reste.find(')')?),
    };
    Some((en_clair(nom)?, depart.into(), reste.strip_prefix(')')?))
}

fn valeur(nom: &str, depart: &str) -> String {
    format!("valeurs.obtenir({}, {depart})", en_litteral(nom))
}

pub fn est_un_nombre(t: &str) -> bool {
    t.parse::<f64>().is_ok_and(f64::is_finite)
        && !t.ends_with('.')
        && !t.starts_with(['.', '+'])
        && !t.contains(['e', 'E'])
}

fn bouts(mut t: &str) -> Option<Vec<Bout>> {
    let mut b = Vec::new();
    loop {
        let reste = if let Some((dit, reste)) = litteral(t) {
            b.push(Bout::Dit(en_clair(dit)?));
            reste
        } else if let Some(t) = t.strip_prefix("texte(") {
            let (nom, depart, reste) = obtenir(t)?;
            b.push(Bout::Valeur(nom, depart));
            reste.strip_prefix(')')?
        } else {
            let (nom, depart, reste) = obtenir(t)?;
            b.push(Bout::Valeur(nom, depart));
            reste
        };
        if reste.is_empty() {
            return Some(b);
        }
        t = reste.strip_prefix(" + ")?;
    }
}

impl Effet {
    /// Change l'élément visé.
    pub fn viser(&mut self, nom: &str) {
        if let Some(v) = self.noms().into_iter().next() {
            *v = nom.into();
        }
    }

    fn noms(&mut self) -> Vec<&mut String> {
        match self {
            Effet::Ecrire(v, bouts) => {
                let lus = bouts.iter_mut().filter_map(|b| match b {
                    Bout::Valeur(n, _) => Some(n),
                    Bout::Dit(_) => None,
                });
                std::iter::once(v).chain(lus).collect()
            }
            Effet::Mettre(v, _)
            | Effet::Augmenter(v, _, _)
            | Effet::Diminuer(v, _, _)
            | Effet::Inverser(v) => vec![v],
            Effet::Copier(v, de, _) => vec![v, de],
            Effet::Libre(_) => Vec::new(),
        }
    }

    fn ecrire(&self) -> String {
        let (vers, suite) = match self {
            Effet::Libre(t) => return t.clone(),
            Effet::Ecrire(v, bouts) => {
                let dits = bouts.iter().map(|b| match b {
                    Bout::Dit(t) => en_litteral(t),
                    Bout::Valeur(n, d) if d.starts_with('"') => valeur(n, d),
                    Bout::Valeur(n, d) => format!("texte({})", valeur(n, d)),
                });
                let dits: Vec<String> = dits.collect();
                let vide = || "\"\"".to_string();
                (
                    v,
                    if dits.is_empty() {
                        vide()
                    } else {
                        dits.join(" + ")
                    },
                )
            }
            Effet::Mettre(v, t) => (v, t.clone()),
            Effet::Augmenter(v, n, borne) => {
                (v, format!("minimum({borne}, {} + {n})", valeur(v, "0")))
            }
            Effet::Diminuer(v, n, borne) => {
                (v, format!("maximum({borne}, {} - {n})", valeur(v, "0")))
            }
            Effet::Inverser(v) => (v, format!("non {}", valeur(v, "faux"))),
            Effet::Copier(v, de, depart) => (v, valeur(de, depart)),
        };
        format!("    valeurs[{}] = {suite}", en_litteral(vers))
    }

    fn lire(ligne: &str) -> Option<Self> {
        let (nom, reste) = litteral(ligne.strip_prefix("    valeurs[")?)?;
        let (vers, t) = (en_clair(nom)?, reste.strip_prefix("] = ")?);
        let borne = |debut: &str, signe: &str| {
            let (borne, reste) = t.strip_prefix(debut)?.split_once(", ")?;
            let (_, _, reste) = obtenir(reste)?;
            let combien = reste.strip_prefix(signe)?.strip_suffix(')')?;
            (est_un_nombre(borne) && est_un_nombre(combien))
                .then(|| (vers.clone(), combien.to_string(), borne.to_string()))
        };
        let lu = if matches!(t, "vrai" | "faux") || est_un_nombre(t) {
            Effet::Mettre(vers, t.into())
        } else if t.starts_with("non ") {
            Effet::Inverser(vers)
        } else if let Some((v, n, b)) = borne("minimum(", " + ") {
            Effet::Augmenter(v, n, b)
        } else if let Some((v, n, b)) = borne("maximum(", " - ") {
            Effet::Diminuer(v, n, b)
        } else {
            match (obtenir(t), bouts(t)?) {
                (Some((de, d, "")), _) if !d.starts_with('"') => Effet::Copier(vers, de, d),
                (_, mut b) => {
                    b.retain(|b| *b != Bout::Dit(String::new()));
                    Effet::Ecrire(vers, b)
                }
            }
        };
        // Seul ce qui se récrit à l'identique est compris.
        (lu.ecrire() == ligne).then_some(lu)
    }
}

/// Montre une phrase comme on l'écrit dans l'IDE : « Bonjour {Nom} ».
pub fn en_phrase(bouts: &[Bout]) -> String {
    let dits = bouts.iter().map(|b| match b {
        Bout::Dit(t) => t.clone(),
        Bout::Valeur(n, _) => format!("{{{n}}}"),
    });
    dits.collect()
}

/// Lit une telle phrase. Un nom inconnu entre accolades reste du texte.
pub fn depuis_une_phrase(t: &str, racine: &Piece) -> Vec<Bout> {
    let mut b = Vec::new();
    let mut dit = String::new();
    let mut reste = t;
    while let Some(i) = reste.find('{') {
        let lu = reste[i + 1..].split_once('}').and_then(|(nom, suite)| {
            let p = racine.nommee(nom)?;
            Some((nom, p.depart()?, suite))
        });
        dit.push_str(&reste[..i]);
        match lu {
            Some((nom, depart, suite)) => {
                if !dit.is_empty() {
                    b.push(Bout::Dit(std::mem::take(&mut dit)));
                }
                b.push(Bout::Valeur(nom.into(), depart));
                reste = suite;
            }
            None => {
                dit.push('{');
                reste = &reste[i + 1..];
            }
        }
    }
    dit.push_str(reste);
    if !dit.is_empty() {
        b.push(Bout::Dit(dit));
    }
    b
}

// ------------------------------------------------------------------- Lecture

impl Action {
    fn lire(entete: &str, corps: &[&str]) -> Option<Self> {
        let suite = entete.strip_prefix("fonction ")?;
        let (fonction, parametres) = suite.split_once('(')?;
        let recoit = match parametres {
            "):" => false,
            "valeur):" => true,
            _ => return None,
        };
        let mut effets: Vec<Effet> = Vec::new();
        for ligne in corps {
            match (Effet::lire(ligne), effets.last_mut()) {
                (Some(e), _) => effets.push(e),
                (None, Some(Effet::Libre(t))) => {
                    t.push('\n');
                    t.push_str(ligne);
                }
                (None, _) => effets.push(Effet::Libre((*ligne).into())),
            }
        }
        Some(Self {
            nom: String::new(),
            fonction: fonction.into(),
            recoit,
            retient: false,
            effets,
        })
    }

    /// Relie l'action à son élément.
    fn relier(&mut self, nom: &str) {
        self.nom = nom.into();
        let garde = self.garde();
        if let Some(Effet::Libre(t)) = self.effets.first_mut().filter(|_| self.recoit) {
            if let Some(suite) = t.strip_prefix(&garde) {
                self.retient = suite.is_empty() || suite.starts_with('\n');
                let suite = suite.trim_start_matches('\n').to_string();
                match suite.is_empty() {
                    _ if !self.retient => {}
                    true => drop(self.effets.remove(0)),
                    false => *t = suite,
                }
            }
        }
    }

    fn garde(&self) -> String {
        format!("    valeurs[{}] = valeur", en_litteral(&self.nom))
    }

    fn ecrire(&self) -> String {
        let parametre = if self.recoit { "valeur" } else { "" };
        let mut t = format!("fonction {}({parametre}):", self.fonction);
        let garde = self.retient.then(|| self.garde());
        for ligne in garde
            .into_iter()
            .chain(self.effets.iter().map(Effet::ecrire))
        {
            t.push('\n');
            t.push_str(&ligne);
        }
        t
    }
}

fn est_defini(source: &str, nom: &str) -> bool {
    source.lines().any(|l| {
        let l = l.strip_prefix("fonction ").unwrap_or(l);
        l.strip_prefix(nom)
            .is_some_and(|s| s.starts_with('(') || s.trim_start().starts_with('='))
    })
}

/// Vrai si une instruction commence à cette ligne, au bord du programme : un
/// `sinon` ou une parenthèse fermante appartient à celle d'avant.
fn commence(ligne: &str) -> bool {
    let mot: String = ligne.chars().take_while(|c| c.is_alphabetic()).collect();
    !ligne.starts_with([' ', '\t', '\n', '\r', ')', ']', '}'])
        && !matches!(mot.as_str(), "sinon" | "sauf")
}

/// La partie des actions, en octets : du commentaire à la fin de `gestes`.
fn zone(source: &str) -> Option<(usize, usize)> {
    let mut place = 0;
    let mut debut = None;
    for ligne in source.split_inclusive('\n') {
        let nue = ligne.trim_end();
        match debut {
            None if nue == ENTETE => debut = Some((place, false)),
            Some((d, false)) if nue == "gestes = {}" => return Some((d, place + nue.len())),
            Some((d, false)) if nue == "gestes = {" => debut = Some((d, true)),
            Some((d, true)) if nue == "}" => return Some((d, place + nue.len())),
            _ => {}
        }
        place += ligne.len();
    }
    None
}

impl Actions {
    pub fn lire(source: &str) -> Result<Self, Refus> {
        let mut lues = Self {
            depart: DEPART.into(),
            actions: Vec::new(),
            autres: Vec::new(),
            ailleurs: String::new(),
        };
        let Some((debut, fin)) = zone(source) else {
            let pris = ["valeurs", "gestes", "retenir"];
            return match pris.iter().find(|n| est_defini(source, n)) {
                Some(nom) => Err(Refus {
                    ligne: None,
                    raison: format!(
                        "ce programme a déjà un « {nom} » à lui : ses actions s'écrivent dans le code"
                    ),
                }),
                None => Ok(lues),
            };
        };
        let premiere = source[..debut].matches('\n').count();
        let refus = |i: usize, raison: &str| Refus {
            ligne: Some(premiere + i + 1),
            raison: raison.into(),
        };
        let lignes: Vec<&str> = source[debut..fin].lines().map(str::trim_end).collect();
        let mut i = 1;
        while i < lignes.len() {
            let (ici, ligne) = (i, lignes[i]);
            i += 1;
            // Ce qui suit en retrait va avec cette ligne.
            while i < lignes.len() && (lignes[i].is_empty() || lignes[i].starts_with(' ')) {
                i += 1;
            }
            let mut corps = &lignes[ici + 1..i];
            while let Some((dernier, avant)) = corps.split_last().filter(|(d, _)| d.is_empty()) {
                debug_assert!(dernier.is_empty());
                corps = avant;
            }
            if ligne.starts_with("valeurs = {") {
                lues.depart = lignes[ici..=ici + corps.len()].join("\n");
                if lignes.get(i) == Some(&"}") {
                    lues.depart.push_str("\n}");
                    i += 1;
                }
            } else if ligne == "gestes = {" {
                for (k, entree) in corps.iter().enumerate() {
                    lues.relier(entree)
                        .ok_or_else(|| refus(ici + 1 + k, "ce geste ne se relit pas"))?;
                }
                i += 1;
            } else if [&[ligne], corps].concat().join("\n") == RETENIR
                || ligne.is_empty()
                || ligne == "gestes = {}"
            {
                continue;
            } else if let Some(a) = Action::lire(ligne, corps) {
                lues.actions.push(a);
            } else {
                return Err(refus(
                    ici,
                    "cette ligne empêche de relire les actions du dessin : déplacez-la plus haut",
                ));
            }
        }
        if let Some(a) = lues.actions.iter().find(|a| a.nom.is_empty()) {
            let entete = format!("fonction {}(", a.fonction);
            let ici = lignes.iter().position(|l| l.starts_with(&entete));
            return Err(refus(
                ici.unwrap_or(0),
                "cette fonction n'est reliée à aucun élément : déplacez-la plus haut",
            ));
        }
        Ok(lues)
    }

    /// Une ligne de `gestes` : `"Envoyer": au_clic_envoyer,`.
    fn relier(&mut self, entree: &str) -> Option<()> {
        let (nom, reste) = litteral(entree.trim_start())?;
        let expression = reste.strip_prefix(':')?.trim();
        let expression = expression.strip_suffix(',').unwrap_or(expression);
        if expression == format!("retenir({nom})") {
            return Some(());
        }
        let nom = en_clair(nom)?;
        let libre = |a: &&mut Action| a.fonction == expression && a.nom.is_empty();
        match self.actions.iter_mut().find(libre) {
            Some(a) => a.relier(&nom),
            None => self.autres.push((nom, expression.into())),
        }
        Some(())
    }

    // --------------------------------------------------------------- Écriture

    fn ecrire(&self, racine: &Piece) -> String {
        let mut entrees = Vec::new();
        let mut vus = HashSet::new();
        let mut retenir = false;
        let elements = racine.parcourir();
        let elements = elements
            .iter()
            .filter(|(_, p)| p.agit())
            .map(|(_, p)| (p.nom(), p.modele.lien != Lien::Geste));
        // Une action dont l'élément a disparu du code reste écrite.
        let restes = self.actions.iter().map(|a| (a.nom.clone(), false));
        let restes = restes.chain(self.autres.iter().map(|(n, _)| (n.clone(), false)));
        for (nom, garde) in elements.chain(restes) {
            if !vus.insert(nom.clone()) {
                continue;
            }
            let cle = en_litteral(&nom);
            if let Some((_, e)) = self.autres.iter().find(|(n, _)| *n == nom) {
                entrees.push(format!("    {cle}: {e},\n"));
            } else if let Some(a) = self.actions.iter().find(|a| a.nom == nom) {
                entrees.push(format!("    {cle}: {},\n", a.fonction));
            } else if garde {
                retenir = true;
                entrees.push(format!("    {cle}: retenir({cle}),\n"));
            }
        }
        let mut parties = vec![format!("{ENTETE}\n{}", self.depart)];
        parties.extend(retenir.then(|| RETENIR.to_string()));
        parties.extend(self.actions.iter().map(Action::ecrire));
        parties.push(match entrees.is_empty() {
            true => "gestes = {}".into(),
            false => format!("gestes = {{\n{}}}", entrees.concat()),
        });
        parties.join("\n\n\n")
    }

    /// Garde ce que le programme contient hors des actions et de la vue.
    pub fn hors_du_dessin(&mut self, source: &str, vue: (usize, usize)) {
        let (debut, fin) = zone(source).unwrap_or((source.len(), source.len()));
        let garde =
            |(i, _): &(usize, char)| !(vue.0..vue.1).contains(i) && !(debut..fin).contains(i);
        let reste = source.char_indices().filter(garde);
        self.ailleurs = reste.map(|(_, c)| c).collect();
    }

    /// Le programme avec ces actions. Sans action, il ne change pas.
    pub fn poser(&self, source: &str, racine: &Piece) -> String {
        if let Some((debut, fin)) = zone(source) {
            let neuve = self.ecrire(racine);
            return format!("{}{neuve}{}", &source[..debut], &source[fin..]);
        }
        if self.actions.is_empty() {
            return source.into();
        }
        let neuve = self.ecrire(racine);
        // Avant ce qui lance la vue, ou à la fin du programme.
        let Some(appel) = source.rfind(LANCEMENT.0) else {
            return format!("{}\n\n\n{neuve}\n", source.trim_end());
        };
        let mut place = 0;
        let mut debut = 0;
        for ligne in source[..appel].split_inclusive('\n') {
            if commence(ligne) {
                debut = place;
            }
            place += ligne.len();
        }
        let suite = source[debut..].replacen(LANCEMENT.0, LANCEMENT.1, 1);
        format!("{}\n\n\n{neuve}\n\n\n{suite}", source[..debut].trim_end())
    }

    // ------------------------------------------------------------------ Gestes

    pub fn de(&self, nom: &str) -> Option<&Action> {
        self.actions.iter().find(|a| a.nom == nom)
    }

    pub fn effet_mut(&mut self, nom: &str, n: usize) -> Option<&mut Effet> {
        let a = self.actions.iter_mut().find(|a| a.nom == nom)?;
        a.effets.get_mut(n)
    }

    pub fn ajouter(&mut self, p: &Piece, effet: Effet) {
        let nom = p.nom();
        if let Some(a) = self.actions.iter_mut().find(|a| a.nom == nom) {
            return a.effets.push(effet);
        }
        let recoit = p.modele.lien != Lien::Geste;
        let fonction = self.nom_de_fonction(&nom, recoit);
        self.actions.push(Action {
            fonction,
            nom,
            recoit,
            retient: recoit,
            effets: vec![effet],
        });
    }

    pub fn oter(&mut self, nom: &str, n: usize) {
        if let Some(a) = self.actions.iter_mut().find(|a| a.nom == nom) {
            if n < a.effets.len() {
                a.effets.remove(n);
            }
        }
        self.actions.retain(|a| !a.effets.is_empty());
    }

    /// Le nom que l'IDE donne à la fonction d'un élément, avant tout numéro.
    fn base_de_fonction(nom: &str, recoit: bool) -> String {
        let mot: String = nom
            .to_lowercase()
            .chars()
            .map(|c| if c.is_alphanumeric() { c } else { ' ' })
            .collect();
        let mot = mot.split_whitespace().collect::<Vec<_>>().join("_");
        let debut = if recoit { "au_changement" } else { "au_clic" };
        match mot.is_empty() {
            true => debut.to_string(),
            false => format!("{debut}_{mot}"),
        }
    }

    fn nom_de_fonction(&self, nom: &str, recoit: bool) -> String {
        let base = Self::base_de_fonction(nom, recoit);
        let pris = |n: &String| {
            self.actions.iter().any(|a| a.fonction == *n) || est_defini(&self.ailleurs, n)
        };
        let mut essai = base.clone();
        let mut k = 2;
        while pris(&essai) {
            essai = format!("{base}_{k}");
            k += 1;
        }
        essai
    }

    /// Un élément change de nom : les actions le suivent.
    pub fn renommer(&mut self, avant: &str, apres: &str) {
        for i in 0..self.actions.len() {
            if self.actions[i].nom == avant {
                let recoit = self.actions[i].recoit;
                let ancienne = std::mem::take(&mut self.actions[i].fonction);
                // Une fonction nommée à la main garde son nom.
                let suite = ancienne.strip_prefix(&Self::base_de_fonction(avant, recoit));
                let suivait = suite.is_some_and(|s| {
                    let numero = s.strip_prefix('_');
                    s.is_empty() || numero.is_some_and(|n| n.parse::<usize>().is_ok())
                });
                let nouvelle = match suivait {
                    true => self.nom_de_fonction(apres, recoit),
                    false => ancienne.clone(),
                };
                // Elle sert peut-être aussi à un autre élément.
                for (_, e) in self.autres.iter_mut().filter(|(_, e)| *e == ancienne) {
                    e.clone_from(&nouvelle);
                }
                self.actions[i].fonction = nouvelle;
                self.actions[i].nom = apres.into();
            }
            for e in &mut self.actions[i].effets {
                for n in e.noms().into_iter().filter(|n| *n == avant) {
                    *n = apres.into();
                }
            }
        }
        for (n, _) in self.autres.iter_mut().filter(|(n, _)| n == avant) {
            *n = apres.into();
        }
        // Sa valeur de départ aussi.
        let cle = |n: &str| format!("{}:", en_litteral(n));
        self.depart = self.depart.replace(&cle(avant), &cle(apres));
    }

    /// Des éléments ont été retirés du dessin : leurs actions aussi, sauf celles
    /// qui contiennent du code écrit à la main ou servent à un autre élément.
    pub fn oublier(&mut self, partis: &[String]) {
        self.autres.retain(|(n, _)| !partis.contains(n));
        let autres = &self.autres;
        self.actions.retain(|a| {
            !partis.contains(&a.nom)
                || a.effets.iter().any(|e| matches!(e, Effet::Libre(_)))
                || autres.iter().any(|(_, e)| e.contains(&a.fonction))
        });
        for a in &mut self.actions {
            a.effets.retain_mut(|e| {
                if let Effet::Ecrire(vers, bouts) = e {
                    bouts.retain(|b| !matches!(b, Bout::Valeur(n, _) if partis.contains(n)));
                    return !partis.contains(vers);
                }
                e.noms().iter().all(|n| !partis.contains(n))
            });
        }
        self.actions.retain(|a| !a.effets.is_empty());
    }

    /// Vrai si une action, ou du code écrit à la main, se sert de cet élément.
    pub fn emploie(&self, nom: &str) -> bool {
        let ecrit = en_litteral(nom);
        if self.ailleurs.contains(&format!("[{ecrit}]"))
            || self.depart.contains(&format!("{ecrit}:"))
        {
            return true;
        }
        let mut effets = self.actions.iter().flat_map(|a| &a.effets);
        effets.any(|e| match e {
            Effet::Libre(t) => t.contains(&ecrit),
            e => e.clone().noms().iter().any(|n| *n == nom),
        })
    }

    /// Ligne du programme où se lit l'action d'un élément.
    pub fn ligne(&self, source: &str, nom: &str) -> Option<usize> {
        let entete = format!("fonction {}(", self.de(nom)?.fonction);
        source.lines().position(|l| l.starts_with(&entete))
    }
}

// --------------------------------------------------------------- Propositions

/// Ce qu'un élément peut faire aux autres, d'après ce que le dessin contient.
pub fn propositions(racine: &Piece, depuis: &Piece) -> Vec<Proposition> {
    let toutes = racine.parcourir();
    let sources: Vec<(String, String)> = toutes
        .iter()
        .filter(|(_, p)| matches!(p.modele.genre, "Champ" | "Curseur" | "Case"))
        .filter_map(|(_, p)| Some((p.nom(), p.depart()?)))
        .collect();
    let mut b = Vec::new();
    for (chemin, p) in &toutes {
        let nom = p.nom();
        let montre = p.montre();
        let mut proposer = |icone, phrase: String, effet| {
            b.push(Proposition {
                phrase,
                icone,
                cible: chemin.clone(),
                effet,
            });
        };
        let soi = std::ptr::eq(*p, depuis) || p.agit() && nom == depuis.nom();
        match p.modele.genre {
            "Titre" | "Texte" => {
                for (n, d) in &sources {
                    proposer(
                        p.modele.genre,
                        format!("Montrer « {n} » dans « {montre} »"),
                        Effet::Ecrire(nom.clone(), vec![Bout::Valeur(n.clone(), d.clone())]),
                    );
                }
                proposer(
                    p.modele.genre,
                    format!("Écrire un texte dans « {montre} »"),
                    Effet::Ecrire(nom.clone(), vec![Bout::Dit("Bonjour".into())]),
                );
            }
            _ if soi => {}
            "Champ" => {
                proposer(
                    "Champ",
                    format!("Vider « {nom} »"),
                    Effet::Ecrire(nom.clone(), Vec::new()),
                );
                proposer(
                    "Champ",
                    format!("Écrire un texte dans « {nom} »"),
                    Effet::Ecrire(nom.clone(), vec![Bout::Dit("Bonjour".into())]),
                );
            }
            "Case" => {
                for (verbe, v) in [("Cocher", "vrai"), ("Décocher", "faux")] {
                    proposer(
                        "Case",
                        format!("{verbe} « {nom} »"),
                        Effet::Mettre(nom.clone(), v.into()),
                    );
                }
                proposer(
                    "Case",
                    format!("Cocher ou décocher « {nom} »"),
                    Effet::Inverser(nom.clone()),
                );
            }
            "Curseur" | "Progression" => {
                let borne = |option: &str, sinon: &str| {
                    let ecrite = p.brute(option).filter(|b| est_un_nombre(b));
                    ecrite.unwrap_or(sinon).to_string()
                };
                for (n, d) in sources.iter().filter(|(n, d)| d == "0" && *n != nom) {
                    proposer(
                        p.modele.genre,
                        format!("Donner à « {nom} » la valeur de « {n} »"),
                        Effet::Copier(nom.clone(), n.clone(), d.clone()),
                    );
                }
                proposer(
                    p.modele.genre,
                    format!("Augmenter « {nom} »"),
                    Effet::Augmenter(nom.clone(), "10".into(), borne("maximum", "100")),
                );
                proposer(
                    p.modele.genre,
                    format!("Diminuer « {nom} »"),
                    Effet::Diminuer(nom.clone(), "10".into(), borne("minimum", "0")),
                );
                proposer(
                    p.modele.genre,
                    format!("Remettre « {nom} » à {}", borne("minimum", "0")),
                    Effet::Mettre(nom.clone(), borne("minimum", "0")),
                );
            }
            _ => {}
        }
    }
    // Une réponse se montre plutôt dans un texte ; un titre change rarement.
    b.sort_by_key(|c| match c.icone {
        "Texte" => 0,
        "Titre" => 2,
        _ => 1,
    });
    b
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn une_ligne_se_relit_ou_reste_telle_quelle() {
        for ligne in [
            "    valeurs[\"Nom\"] = \"\"",
            "    valeurs[\"M\"] = \"Bonjour \" + valeurs.obtenir(\"Nom\", \"\") + \" !\"",
            "    valeurs[\"M\"] = texte(valeurs.obtenir(\"Volume\", 0))",
            "    valeurs[\"P\"] = valeurs.obtenir(\"Volume\", 0)",
            "    valeurs[\"C\"] = vrai",
            "    valeurs[\"C\"] = non valeurs.obtenir(\"C\", faux)",
            "    valeurs[\"P\"] = minimum(100, valeurs.obtenir(\"P\", 0) + 2.5)",
            "    valeurs[\"P\"] = maximum(-5, valeurs.obtenir(\"P\", 0) - 1)",
            "    valeurs[\"dit \\\"oui\\\"\"] = \"a\\nb\"",
        ] {
            let e = Effet::lire(ligne).unwrap_or_else(|| panic!("{ligne}"));
            assert_eq!(e.ecrire(), ligne);
        }
        for ligne in [
            "    valeurs[\"Nom\"] = calcul(3)",
            "    valeurs[\"P\"] = minimum(100, valeurs.obtenir(\"Q\", 0) + 1)",
            "    valeurs[\"C\"] = non valeurs.obtenir(\"D\", faux)",
            "    valeurs[\"Nom\"] = \"a\"  # note",
            "        valeurs[\"Nom\"] = \"a\"",
            "    afficher(\"é\")",
            "",
        ] {
            assert_eq!(Effet::lire(ligne), None, "{ligne}");
        }
    }

    #[test]
    fn ce_qui_est_ecrit_a_la_main_est_garde() {
        let source = "x = 1

# Ce que font les éléments du dessin.
valeurs = {\"Nom\": \"Awa\"}


fonction retenir(nom):
    fonction garder(valeur):
        valeurs[nom] = valeur
    renvoyer garder


fonction au_clic_envoyer():
    valeurs[\"Nom\"] = \"\"
    si x > 0:

        afficher(\"envoyé\")
    valeurs[\"Nom\"] = \"b\"


fonction suivre_le_volume(valeur):
    valeurs[\"Volume\"] = valeur
    afficher(valeur)


gestes = {
    \"Nom\": retenir(\"Nom\"),
    \"Volume\": suivre_le_volume,
    \"Envoyer\": au_clic_envoyer,
    \"Autre\": fonction(): afficher(1),
}

y = 2
";
        let mut a = Actions::lire(source).unwrap();
        assert_eq!(a.actions.len(), 2);
        assert_eq!(a.de("Envoyer").unwrap().effets.len(), 3);
        assert_eq!(a.de("Volume").unwrap().effets.len(), 1);
        assert_eq!(a.autres.len(), 1);
        let mut racine = Piece::creer("Colonne").unwrap();
        for (i, (genre, nom)) in [
            ("Champ", "Nom"),
            ("Curseur", "Volume"),
            ("Bouton", "Envoyer"),
        ]
        .into_iter()
        .enumerate()
        {
            let mut p = Piece::creer(genre).unwrap();
            let option = if genre == "Curseur" { "nom" } else { "écrit" };
            p.regler_texte(option, nom);
            racine.inserer(&[i], p);
        }
        assert_eq!(a.poser(source, &racine), source);
        a.renommer("Envoyer", "Dire bonjour");
        a.renommer("Volume", "Son");
        let neuf = a.poser(source, &racine);
        assert!(neuf.contains("fonction au_clic_dire_bonjour():"), "{neuf}");
        assert!(neuf.contains("fonction suivre_le_volume(valeur):\n    valeurs[\"Son\"] = valeur\n    afficher(valeur)\n"), "{neuf}");
        assert!(neuf.ends_with("}\n\ny = 2\n"));
        a.oublier(&["Nom".into()]);
        assert_eq!(a.de("Dire bonjour").unwrap().effets.len(), 1);
        // Une fonction seule ne disparaît pas : le dessin refuse d'y toucher.
        let seule = source.replace("    \"Envoyer\": au_clic_envoyer,\n", "");
        assert_eq!(Actions::lire(&seule).unwrap_err().ligne, Some(13));
        assert!(Actions::lire("valeurs = {}\n").is_err());
        assert!(Actions::lire("mes_valeurs = {}\n").is_ok());
    }

    const VUE: &str = "fonction vue(valeurs, gestes):\n    renvoyer Colonne(\n        Champ(\"Nom\", valeurs.obtenir(\"Nom\", \"\"), gestes.obtenir(\"Nom\")),\n        Bouton(\"Envoyer\", gestes.obtenir(\"Envoyer\")),\n        Texte(valeurs.obtenir(\"Message\", \"Prêt\")),\n    )\n";

    fn dessine(actions: &str) -> (String, crate::ide::dessin::Dessin) {
        let source = format!(
            "depuis écran importer Bouton, Champ, Colonne, Texte, lancer\n\n\n{VUE}{actions}"
        );
        let d = crate::ide::dessin::Dessin::lire(&source).ok().unwrap();
        (source, d)
    }

    #[test]
    fn retirer_un_element_garde_le_code_ecrit_a_la_main() {
        let zone = |corps: &str| {
            format!("\n\n{ENTETE}\nvaleurs = {{}}\n\n\nfonction au_clic_envoyer():\n{corps}\n\n\ngestes = {{\n    \"Envoyer\": au_clic_envoyer,\n}}\n")
        };
        let (source, mut d) = dessine(&zone("    afficher(\"à la main\")"));
        d.retirer(&[1]).unwrap();
        assert!(d.poser(&source).contains("afficher(\"à la main\")"));
        let (source, mut d) = dessine(&zone("    valeurs[\"Nom\"] = \"\""));
        d.retirer(&[1]).unwrap();
        assert!(!d.poser(&source).contains("au_clic_envoyer"));
    }

    #[test]
    fn un_texte_change_par_du_code_a_la_main_reste_relie() {
        let (source, mut d) =
            dessine("\n\nfonction finir():\n    valeurs[\"Message\"] = \"Fini\"\n");
        d.retirer(&[0]).unwrap();
        assert!(d.poser(&source).contains("valeurs.obtenir(\"Message\""));
        let (source, mut d) = dessine("");
        d.retirer(&[0]).unwrap();
        assert!(d.poser(&source).contains("Texte(\"Prêt\")"));
    }

    #[test]
    fn les_actions_ne_coupent_pas_une_condition() {
        assert!(commence("si pret:\n") && commence("enfin_pret = vrai\n"));
        for suite in [
            "sinon:\n",
            "sinon si x:\n",
            "sauf Erreur:\n",
            ")\n",
            "    x = 1\n",
            "\n",
        ] {
            assert!(!commence(suite), "{suite}");
        }
    }
}
