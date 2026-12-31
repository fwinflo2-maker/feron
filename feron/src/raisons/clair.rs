//! `pourquoi x en clair` et `pourquoi x en données`.
//!
//! La première réponse s'adresse à une personne du métier : de quoi se compose
//! le résultat, et ce qui a été écrit après `parce que`. Ce que personne n'a
//! justifié est annoncé. La seconde donne la même histoire à un programme.

use super::{
    enfants, nommer, sans_motif, Apercu, Cause, Dessin, Enfant, Lien, Motif, Raison, MASQUE,
};
use crate::ast::{Action, Expression, Noeud, OpBinaire, OpUnaire};
use crate::erreurs::Etendue;
use crate::operations::cle;
use crate::valeurs::{Dico, Resultat, Valeur};
use std::collections::HashSet;
use std::fmt::Write;
use std::rc::Rc;

/// Niveaux dépliés dans une composition.
const DEPLIS: usize = 6;
/// Étapes d'une réponse en données.
const ETAPES: usize = 500;
const PROFONDEUR: usize = 40;

/// Une valeur qui entre dans une composition.
struct Terme<'a> {
    lien: &'a Lien,
    /// Vrai si elle est retranchée ; `None` si le calcul n'est pas une somme.
    retranche: Option<bool>,
    niveau: usize,
}

/// L'instruction d'une étape, sans sa justification.
fn code(r: &Raison) -> String {
    let ligne = super::extrait(&r.source, r.etendue.ligne);
    sans_motif(&ligne).to_string()
}

/// Le calcul qu'une étape a fait, relu dans le texte du programme.
fn calcul(r: &Raison) -> Option<Expression> {
    if r.cause != Cause::Calcul || r.fois > 1 {
        return None;
    }
    let code = code(r);
    let rendu = ["retourner ", "renvoyer "]
        .iter()
        .find_map(|mot| code.strip_prefix(mot));
    let mut programme = crate::analyser(rendu.unwrap_or(&code)).ok()?;
    match programme.pop()?.action {
        Action::Affectation(_, e) | Action::Expression(e) => Some(e),
        Action::Annotation(_, _, e) => e,
        Action::Toujours(_, d) => match &d.corps.first()?.action {
            Action::Retourner(e) => e.clone(),
            _ => None,
        },
        _ => None,
    }
}

/// Les termes d'une somme, chacun avec son signe. Faux si le calcul contient
/// autre chose.
fn additionner(e: &Expression, retranche: bool, termes: &mut Vec<(String, bool)>) -> bool {
    match &e.noeud {
        Noeud::Binaire(OpBinaire::Plus, a, b) => {
            additionner(a, retranche, termes) && additionner(b, retranche, termes)
        }
        Noeud::Binaire(OpBinaire::Moins, a, b) => {
            additionner(a, retranche, termes) && additionner(b, !retranche, termes)
        }
        Noeud::Unaire(OpUnaire::Moins, a) => additionner(a, !retranche, termes),
        Noeud::Nom(_)
        | Noeud::Attribut(..)
        | Noeud::Element(..)
        | Noeud::Appel(..)
        | Noeud::Methode(..) => {
            termes.push((nommer(e), retranche));
            true
        }
        _ => false,
    }
}

/// Vrai si une lecture porte le nom d'un terme : `stock["riz"]` répond à
/// `stock[...]`.
fn correspond(lien: &Lien, terme: &str) -> bool {
    match terme.strip_suffix("[...]") {
        Some(debut) => lien
            .nom
            .strip_prefix(debut)
            .is_some_and(|reste| reste.starts_with('[')),
        None => *lien.nom == *terme,
    }
}

/// Ce qui compose un résultat. Une somme est dépliée ; sinon, chaque valeur lue
/// est montrée telle quelle.
fn composer<'a>(r: &'a Raison, retranche: bool, niveau: usize, sortie: &mut Vec<Terme<'a>>) {
    let mut ecrits = Vec::new();
    let somme = calcul(r).is_some_and(|e| additionner(&e, retranche, &mut ecrits));
    let mut restants: Vec<&Lien> = r.liens.iter().collect();
    let trouves: Option<Vec<(&Lien, bool)>> = ecrits
        .iter()
        .map(|(terme, retranche)| {
            let rang = restants.iter().position(|l| correspond(l, terme))?;
            Some((restants.remove(rang), *retranche))
        })
        .collect();
    let Some(trouves) = trouves.filter(|t| somme && !t.is_empty()) else {
        sortie.extend(r.liens.iter().map(|lien| Terme {
            lien,
            retranche: None,
            niveau,
        }));
        return;
    };
    for (lien, retranche) in trouves {
        let suite = lien.raison.as_ref().filter(|_| niveau < DEPLIS);
        let depliable = suite.filter(|r| !r.secrete()).filter(|r| {
            let mut termes = Vec::new();
            !r.liens.is_empty() && calcul(r).is_some_and(|e| additionner(&e, false, &mut termes))
        });
        // Une étape que l'auteur a nommée ou justifiée garde sa ligne, et sa
        // propre composition se lit dessous.
        let nommee = lien.raison.as_ref().is_some_and(|r| r.motif.is_some());
        let place = sortie.len();
        if nommee {
            sortie.push(Terme {
                lien,
                retranche: Some(retranche),
                niveau,
            });
        }
        if let Some(suite) = depliable {
            let debut = sortie.len();
            composer(suite, retranche, niveau + usize::from(nommee), sortie);
            let dessous = &sortie[debut..];
            // Une étape qui n'est pas entièrement une somme reste une ligne ;
            // une simple recopie n'apprend rien de plus.
            let somme = dessous.iter().all(|t| t.retranche.is_some());
            if somme && (!nommee || dessous.len() > 1) {
                continue;
            }
            sortie.truncate(debut);
        }
        if sortie.len() == place {
            sortie.push(Terme {
                lien,
                retranche: Some(retranche),
                niveau,
            });
        }
    }
}

/// « salaire_net » devient « Salaire net ».
fn lisible(nom: &str) -> String {
    let nom = nom.replace('_', " ");
    let mut lettres = nom.chars();
    match lettres.next() {
        Some(premiere) => premiere.to_uppercase().chain(lettres).collect(),
        None => nom,
    }
}

/// Un nombre, avec une espace entre les milliers.
fn grouper(ecrit: &str) -> String {
    let (signe, nombre) = match ecrit.strip_prefix('-') {
        Some(reste) => ("- ", reste),
        None => ("", ecrit),
    };
    let (entier, reste) = nombre
        .find('.')
        .map_or((nombre, ""), |point| nombre.split_at(point));
    if entier.is_empty() || !entier.bytes().all(|c| c.is_ascii_digit()) {
        return ecrit.to_string();
    }
    let mut groupe = String::from(signe);
    for (i, c) in entier.chars().enumerate() {
        if i > 0 && (entier.len() - i) % 3 == 0 {
            groupe.push(' ');
        }
        groupe.push(c);
    }
    groupe + reste
}

fn motif(lien: &Lien) -> Option<&Motif> {
    lien.raison.as_ref()?.motif.as_deref()
}

fn titre(lien: &Lien) -> String {
    motif(lien)
        .and_then(|m| m.nom.clone())
        .unwrap_or_else(|| lisible(&lien.nom))
}

fn avec_unite(lien: &Lien, nombre: &str, unite: Option<&str>) -> String {
    let nombre = grouper(nombre);
    match motif(lien).and_then(|m| m.unite.as_deref()).or(unite) {
        Some(unite) => format!("{nombre} {unite}"),
        None => nombre,
    }
}

fn montant(lien: &Lien, unite: Option<&str>) -> String {
    let Apercu::Simple(v) = &lien.valeur else {
        return lien.montree();
    };
    if lien.est_secret() {
        return lien.montree();
    }
    match v {
        Valeur::Exact(x) => avec_unite(lien, &x.to_string(), unite),
        Valeur::Entier(_) | Valeur::Grand(_) | Valeur::Decimal(_) => {
            avec_unite(lien, &lien.montree(), unite)
        }
        Valeur::Texte(t) => t.to_string(),
        _ => lien.montree(),
    }
}

/// Conditions qui ont mené aux étapes montrées.
fn conditions(liens: &[&Lien], dessin: &Dessin) -> Vec<String> {
    let mut lignes: Vec<String> = Vec::new();
    for raison in liens.iter().filter_map(|l| l.raison.as_ref()) {
        let mut suivante = raison.condition.as_ref();
        while let Some(c) = suivante {
            let verdict = match c.cause {
                Cause::Condition(false) => "faux",
                _ => "vrai",
            };
            let ecrite = code(c);
            let endroit = dessin.endroit(c);
            // Son résultat en dirait trop sur la valeur masquée.
            let mut ligne = match c.touche_un_secret() {
                true => "une condition sur une valeur masquée".to_string(),
                false => format!("« {} » est {verdict}", ecrite.trim_end_matches(':')),
            };
            if !endroit.is_empty() {
                let _ = write!(ligne, ", {endroit}");
            }
            if !lignes.contains(&ligne) {
                lignes.push(ligne);
            }
            suivante = c.condition.as_ref();
        }
    }
    lignes
}

/// La réponse à `pourquoi x en clair`.
pub(super) fn en_clair(dessin: &Dessin, racine: &Lien, question: bool) -> String {
    let mut termes = Vec::new();
    if let Some(r) = &racine.raison {
        composer(r, false, 0, &mut termes);
    }
    // L'unité du résultat est la sienne, ou celle que partagent ses termes.
    let unites: HashSet<&str> = termes
        .iter()
        .filter(|t| t.retranche.is_some())
        .filter_map(|t| motif(t.lien)?.unite.as_deref())
        .collect();
    let commune = match unites.len() {
        1 => unites.into_iter().next(),
        _ => None,
    };
    let unite = motif(racine).and_then(|m| m.unite.as_deref()).or(commune);
    let mut texte = format!("{} : {}\n", titre(racine), montant(racine, unite));
    let mut partie = |nom: &str, lignes: &[String]| {
        if !lignes.is_empty() {
            let _ = write!(texte, "\n{nom}\n");
            for ligne in lignes {
                let _ = writeln!(texte, "  {ligne}");
            }
        }
    };

    let somme = termes.iter().any(|t| t.retranche.is_some());
    let mut lignes = Vec::new();
    if let (false, false, Some(r)) = (somme, question, &racine.raison) {
        if !termes.is_empty() {
            lignes.push(code(r));
        }
    }
    let mut niveau = None;
    for t in &termes {
        // Le premier terme de chaque composition s'écrit sans signe.
        let premier = niveau.is_none_or(|n| t.niveau > n);
        niveau = Some(t.niveau);
        let signe = match t.retranche {
            Some(true) => "- ",
            Some(false) if !premier => "+ ",
            _ => "",
        };
        let marge = "  ".repeat(t.niveau);
        let valeur = montant(t.lien, unite.filter(|_| somme));
        lignes.push(format!("{marge}{} : {signe}{valeur}", titre(t.lien)));
    }
    partie(if somme { "Composition" } else { "Calcul" }, &lignes);

    // Le résultat d'abord, puis chaque terme, une seule fois.
    let mut vus = HashSet::new();
    let mut liens: Vec<&Lien> = vec![racine];
    liens.extend(termes.iter().map(|t| t.lien));
    liens.retain(|l| vus.insert(l.nom.clone()));
    partie("Conditions", &conditions(&liens, dessin));

    let (mut justifiees, mut nues) = (Vec::new(), Vec::new());
    for (rang, lien) in liens.iter().enumerate() {
        match motif(lien).filter(|m| m.justifie()) {
            Some(m) => {
                let mut debut = titre(lien);
                if let Some(motif) = m.texte() {
                    let _ = write!(debut, " : {motif}");
                }
                justifiees.push(debut);
                let suite = m.details.iter().filter(|(cle, _)| *cle != "motif");
                justifiees.extend(suite.map(|(cle, t)| format!("  {cle} : {t}")));
            }
            // Le résultat s'explique par ce qui le compose.
            None if rang == 0 && !termes.is_empty() => {}
            None => {
                let endroit = lien.raison.as_ref().map(|r| dessin.endroit(r));
                let endroit = endroit.filter(|e| !e.is_empty());
                nues.push(match endroit {
                    Some(endroit) => format!("{}, {endroit}", titre(lien)),
                    None => titre(lien),
                });
            }
        }
    }
    partie("Justifications", &justifiees);
    partie("Sans justification", &nues);
    if liens
        .iter()
        .any(|l| l.raison.as_ref().is_some_and(|r| r.coupee))
    {
        partie(
            "À savoir",
            &["une partie de l'histoire n'a pas été gardée".to_string()],
        );
    }
    texte.truncate(texte.trim_end().len());
    texte
}

/// Construit la réponse à `pourquoi x en données`.
struct Releve {
    vues: HashSet<*const Raison>,
    etapes: usize,
    e: Etendue,
}

pub(super) fn en_donnees(racine: &Lien, question: bool, e: Etendue) -> Resultat<Valeur> {
    let mut releve = Releve {
        vues: HashSet::new(),
        etapes: 0,
        e,
    };
    releve.lien(racine, question, 0)
}

impl Releve {
    fn ranger(&self, dico: &mut Dico, nom: &str, valeur: Valeur) -> Resultat<()> {
        let nom = Valeur::texte(nom);
        dico.inserer(cle(&nom, self.e)?, nom, valeur);
        Ok(())
    }

    fn lien(&mut self, lien: &Lien, question: bool, niveau: usize) -> Resultat<Valeur> {
        self.etapes += 1;
        let mut dico = Dico::default();
        self.ranger(&mut dico, "nom", Valeur::texte(&*lien.nom))?;
        let valeur = match &lien.valeur {
            Apercu::Simple(v) if !lien.est_secret() => v.clone(),
            _ => Valeur::texte(lien.montree()),
        };
        self.ranger(&mut dico, "valeur", valeur)?;
        if lien.est_secret() {
            self.ranger(&mut dico, "masquée", Valeur::Booleen(true))?;
        }
        if let Some(r) = &lien.raison {
            self.etape(&mut dico, r, question, niveau)?;
        }
        Ok(Valeur::dictionnaire(dico))
    }

    fn etape(
        &mut self,
        dico: &mut Dico,
        r: &Rc<Raison>,
        question: bool,
        niveau: usize,
    ) -> Resultat<()> {
        let cause = match r.cause {
            Cause::Calcul => "calcul",
            Cause::Ecrite => "écrite",
            Cause::Donnee => "donnée",
            Cause::Defaut => "par défaut",
            Cause::Tour(_) => "tour",
            Cause::Echec => "erreur",
            Cause::Condition(_) => "condition",
        };
        self.ranger(dico, "origine", Valeur::texte(cause))?;
        // Le résultat d'une condition en dirait trop sur une valeur masquée.
        let cachee = matches!(r.cause, Cause::Condition(_)) && r.touche_un_secret();
        if !question {
            let ligne = i64::try_from(r.etendue.ligne).unwrap_or(i64::MAX);
            self.ranger(dico, "ligne", Valeur::Entier(ligne))?;
            if !r.source.nom.is_empty() {
                self.ranger(dico, "fichier", Valeur::texte(&*r.source.nom))?;
            }
            if !r.secrete() && !cachee {
                self.ranger(dico, "code", Valeur::texte(code(r)))?;
            }
        }
        match r.cause {
            Cause::Condition(_) if cachee => {
                self.ranger(dico, "masquée", Valeur::Booleen(true))?;
            }
            Cause::Condition(vraie) => self.ranger(dico, "vraie", Valeur::Booleen(vraie))?,
            _ => {}
        }
        if r.fois > 1 {
            let fois = i64::try_from(r.fois).unwrap_or(i64::MAX);
            self.ranger(dico, "fois", Valeur::Entier(fois))?;
        }
        if let Some(motif) = r.motif.as_ref().filter(|m| m.justifie()) {
            let mut dit = Dico::default();
            for (nom, texte) in &motif.details {
                self.ranger(&mut dit, nom, Valeur::texte(&**texte))?;
            }
            self.ranger(dico, "justification", Valeur::dictionnaire(dit))?;
        }
        let suite = enfants(r);
        if suite.is_empty() {
            return Ok(());
        }
        // Une étape partagée n'est détaillée qu'une fois.
        let deja = !self.vues.insert(Rc::as_ptr(r));
        if deja || niveau >= PROFONDEUR || self.etapes + suite.len() > ETAPES {
            let cle = if deja {
                "déjà_montrée"
            } else {
                "incomplète"
            };
            return self.ranger(dico, cle, Valeur::Booleen(true));
        }
        let mut origines = Vec::new();
        for enfant in &suite {
            match enfant {
                Enfant::Condition(c, _) => {
                    let mut condition = Dico::default();
                    self.etape(&mut condition, c, false, niveau + 1)?;
                    self.ranger(dico, "condition", Valeur::dictionnaire(condition))?;
                }
                Enfant::Lien(l) | Enfant::Depart(l) | Enfant::Passage(_, l) => {
                    origines.push(self.lien(l, false, niveau + 1)?);
                }
                Enfant::Changement(_) => {}
                Enfant::Note(_) => {
                    self.ranger(dico, "incomplète", Valeur::Booleen(true))?;
                }
            }
        }
        if !origines.is_empty() {
            self.ranger(dico, "vient_de", Valeur::liste(origines))?;
        }
        Ok(())
    }
}
