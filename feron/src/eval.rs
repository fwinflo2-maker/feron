//! Évaluation de l'arbre : calculs, comparaisons, logique et affichage.
//!
//! Aucun calcul ne peut interrompre l'interpréteur : les débordements, les
//! divisions par zéro et les mélanges de types deviennent des erreurs Feron.

use crate::ast::{Expression, Noeud, OpBinaire, OpComparaison, OpUnaire};
use crate::erreurs::{Erreur, Etendue, Genre};
use std::cmp::Ordering;
use std::fmt;
use std::io::Write;

/// Taille maximale, en octets, d'un texte produit par un calcul.
const TEXTE_MAX: usize = 16 * 1024 * 1024;

#[derive(Debug, Clone, PartialEq)]
pub enum Valeur {
    Entier(i64),
    Decimal(f64),
    Texte(String),
    Booleen(bool),
    Rien,
}

use Valeur::{Booleen, Decimal, Entier, Rien, Texte};

impl fmt::Display for Valeur {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Entier(n) => write!(f, "{n}"),
            Decimal(d) => write!(f, "{d:?}"),
            Texte(t) => f.write_str(t),
            Booleen(true) => f.write_str("vrai"),
            Booleen(false) => f.write_str("faux"),
            Rien => f.write_str("rien"),
        }
    }
}

impl Valeur {
    pub fn nom_type(&self) -> &'static str {
        match self {
            Entier(_) => "entier",
            Decimal(_) => "décimal",
            Texte(_) => "texte",
            Booleen(_) => "booléen",
            Rien => "rien",
        }
    }

    /// Forme montrée par la console : un texte garde ses guillemets.
    pub fn representation(&self) -> String {
        match self {
            Texte(t) => format!("{t:?}"),
            autre => autre.to_string(),
        }
    }

    /// Comme en Python : zéro, le texte vide et `rien` valent faux.
    pub fn est_vrai(&self) -> bool {
        match self {
            Entier(n) => *n != 0,
            Decimal(d) => *d != 0.0,
            Texte(t) => !t.is_empty(),
            Booleen(b) => *b,
            Rien => false,
        }
    }
}

pub struct Evaluateur<'s> {
    sortie: &'s mut dyn Write,
}

impl<'s> Evaluateur<'s> {
    pub fn nouveau(sortie: &'s mut dyn Write) -> Self {
        Self { sortie }
    }

    pub fn evaluer(&mut self, e: &Expression) -> Result<Valeur, Erreur> {
        match &e.noeud {
            Noeud::Entier(n) => Ok(Entier(*n)),
            Noeud::Decimal(d) => Ok(Decimal(*d)),
            Noeud::Texte(t) => Ok(Texte(t.clone())),
            Noeud::Booleen(b) => Ok(Booleen(*b)),
            Noeud::Rien => Ok(Rien),
            Noeud::Nom(nom) => Err(nom_inconnu(nom, e.etendue)),
            Noeud::Unaire(op, operande) => {
                let valeur = self.evaluer(operande)?;
                unaire(*op, valeur, e.etendue)
            }
            // `et` et `ou` n'évaluent la droite que si elle est utile.
            Noeud::Binaire(op @ (OpBinaire::Et | OpBinaire::Ou), a, b) => {
                let gauche = self.evaluer(a)?;
                if gauche.est_vrai() == (*op == OpBinaire::Ou) {
                    Ok(gauche)
                } else {
                    self.evaluer(b)
                }
            }
            Noeud::Binaire(op, a, b) => {
                let gauche = self.evaluer(a)?;
                let droite = self.evaluer(b)?;
                binaire(*op, gauche, droite, e.etendue)
            }
            Noeud::Comparaison(premier, suites) => {
                let mut gauche = self.evaluer(premier)?;
                for (op, etendue, suivant) in suites {
                    let droite = self.evaluer(suivant)?;
                    if !comparer(*op, &gauche, &droite, *etendue)? {
                        return Ok(Booleen(false));
                    }
                    gauche = droite;
                }
                Ok(Booleen(true))
            }
            Noeud::Appel(nom, arguments) => self.appeler(nom, arguments, e.etendue),
        }
    }

    fn appeler(
        &mut self,
        nom: &str,
        arguments: &[Expression],
        etendue: Etendue,
    ) -> Result<Valeur, Erreur> {
        if nom != "afficher" {
            return Err(Erreur::nouvelle(
                Genre::Nom,
                format!("la fonction « {nom} » n'existe pas"),
                etendue,
            )
            .avec_aide("seule afficher(...) est disponible en phase 1"));
        }
        let mut textes = Vec::with_capacity(arguments.len());
        for argument in arguments {
            textes.push(self.evaluer(argument)?.to_string());
        }
        writeln!(self.sortie, "{}", textes.join(" ")).map_err(|cause| {
            Erreur::nouvelle(
                Genre::Sortie,
                format!("impossible d'écrire le résultat ({cause})"),
                etendue,
            )
        })?;
        Ok(Rien)
    }
}

fn nom_inconnu(nom: &str, etendue: Etendue) -> Erreur {
    let erreur = Erreur::nouvelle(
        Genre::Nom,
        format!("le nom « {nom} » n'est pas défini"),
        etendue,
    );
    let conseil = match nom {
        "True" | "true" => "écrivez vrai",
        "False" | "false" => "écrivez faux",
        "None" | "null" => "écrivez rien",
        "and" => "écrivez et",
        "or" => "écrivez ou",
        "not" => "écrivez non",
        "print" => "écrivez afficher(...)",
        "afficher" => "ajoutez des parenthèses : afficher(...)",
        _ => "les variables arrivent en phase 2",
    };
    erreur.avec_aide(conseil)
}

fn trop_grand(e: Etendue) -> Erreur {
    Erreur::nouvelle(Genre::Calcul, "le résultat est trop grand", e).avec_aide(format!(
        "un entier va de {} à {} ; ajoutez .0 à un nombre pour calculer en décimal",
        i64::MIN,
        i64::MAX
    ))
}

fn decimal(d: f64, e: Etendue) -> Result<Valeur, Erreur> {
    if d.is_finite() {
        Ok(Decimal(d))
    } else if d.is_nan() {
        Err(Erreur::nouvelle(
            Genre::Calcul,
            "ce calcul n'a pas de résultat réel",
            e,
        ))
    } else {
        Err(Erreur::nouvelle(
            Genre::Calcul,
            "le résultat dépasse la capacité d'un décimal",
            e,
        ))
    }
}

fn division_par_zero(e: Etendue) -> Erreur {
    Erreur::nouvelle(Genre::Calcul, "division par zéro", e)
}

fn unaire(op: OpUnaire, valeur: Valeur, e: Etendue) -> Result<Valeur, Erreur> {
    match (op, valeur) {
        (OpUnaire::Non, v) => Ok(Booleen(!v.est_vrai())),
        (OpUnaire::Plus, v @ (Entier(_) | Decimal(_))) => Ok(v),
        (OpUnaire::Moins, Entier(n)) => n.checked_neg().map(Entier).ok_or_else(|| trop_grand(e)),
        (OpUnaire::Moins, Decimal(d)) => Ok(Decimal(-d)),
        (op, v) => Err(Erreur::nouvelle(
            Genre::Type,
            format!("« {op} » attend un nombre, pas {}", article(&v)),
            e,
        )),
    }
}

fn article(v: &Valeur) -> String {
    match v {
        Rien => "rien".to_string(),
        _ => format!("un {}", v.nom_type()),
    }
}

fn binaire(op: OpBinaire, a: Valeur, b: Valeur, e: Etendue) -> Result<Valeur, Erreur> {
    match (op, a, b) {
        (_, Entier(a), Entier(b)) => entiers(op, a, b, e),
        (_, Decimal(a), Decimal(b)) => decimaux(op, a, b, e),
        (_, Entier(a), Decimal(b)) => decimaux(op, a as f64, b, e),
        (_, Decimal(a), Entier(b)) => decimaux(op, a, b as f64, e),
        (OpBinaire::Plus, Texte(mut a), Texte(b)) => {
            if a.len() + b.len() > TEXTE_MAX {
                return Err(texte_trop_long(e));
            }
            a.push_str(&b);
            Ok(Texte(a))
        }
        (OpBinaire::Fois, Texte(t), Entier(n)) | (OpBinaire::Fois, Entier(n), Texte(t)) => {
            let n = usize::try_from(n.max(0)).unwrap_or(usize::MAX);
            match t.len().checked_mul(n) {
                Some(taille) if taille <= TEXTE_MAX => Ok(Texte(t.repeat(n))),
                _ => Err(texte_trop_long(e)),
            }
        }
        (op, a, b) => {
            let erreur = Erreur::nouvelle(
                Genre::Type,
                format!(
                    "« {op} » ne s'applique pas entre {} et {}",
                    article(&a),
                    article(&b)
                ),
                e,
            );
            let melange = matches!((&a, &b), (Texte(_), _) | (_, Texte(_)));
            Err(if op == OpBinaire::Plus && melange {
                erreur.avec_aide("pour afficher les deux, séparez-les : afficher(a, b)")
            } else {
                erreur
            })
        }
    }
}

fn texte_trop_long(e: Etendue) -> Erreur {
    Erreur::nouvelle(Genre::Calcul, "le texte produit est trop long", e)
        .avec_aide("la limite est de 16 Mio")
}

fn entiers(op: OpBinaire, a: i64, b: i64, e: Etendue) -> Result<Valeur, Erreur> {
    use OpBinaire::*;
    if b == 0 && matches!(op, Divise | DiviseEntier | Reste) {
        return Err(division_par_zero(e));
    }
    let resultat = match op {
        Plus => a.checked_add(b),
        Moins => a.checked_sub(b),
        Fois => a.checked_mul(b),
        Divise => return decimal(a as f64 / b as f64, e),
        // Arrondi vers le bas, reste du signe du diviseur, comme en Python.
        DiviseEntier => a.checked_div(b).map(|q| {
            if a % b != 0 && (a < 0) != (b < 0) {
                q - 1
            } else {
                q
            }
        }),
        Reste => {
            let r = a.wrapping_rem(b);
            Some(if r != 0 && (r < 0) != (b < 0) {
                r + b
            } else {
                r
            })
        }
        Puissance if b < 0 => return decimaux(op, a as f64, b as f64, e),
        Puissance => match (a, u32::try_from(b)) {
            (0 | 1, _) => Some(if b == 0 { 1 } else { a }),
            (-1, _) => Some(if b % 2 == 0 { 1 } else { -1 }),
            (_, Ok(exposant)) => a.checked_pow(exposant),
            (_, Err(_)) => None,
        },
        Et | Ou => unreachable!("« et » et « ou » sont traités par evaluer"),
    };
    resultat.map(Entier).ok_or_else(|| trop_grand(e))
}

fn decimaux(op: OpBinaire, a: f64, b: f64, e: Etendue) -> Result<Valeur, Erreur> {
    use OpBinaire::*;
    if b == 0.0 && matches!(op, Divise | DiviseEntier | Reste)
        || op == Puissance && a == 0.0 && b < 0.0
    {
        return Err(division_par_zero(e));
    }
    let resultat = match op {
        Plus => a + b,
        Moins => a - b,
        Fois => a * b,
        Divise => a / b,
        DiviseEntier => (a / b).floor(),
        Reste => {
            let r = a % b;
            if r != 0.0 && (r < 0.0) != (b < 0.0) {
                r + b
            } else {
                r
            }
        }
        Puissance => a.powf(b),
        Et | Ou => unreachable!("« et » et « ou » sont traités par evaluer"),
    };
    decimal(resultat, e)
}

/// Compare un entier et un décimal sans perdre de précision.
fn ordre_mixte(a: i64, b: f64) -> Ordering {
    const LIMITE: f64 = 9_223_372_036_854_775_808.0; // 2^63
    if b >= LIMITE {
        Ordering::Less
    } else if b < -LIMITE {
        Ordering::Greater
    } else {
        // La troncature est exacte : b tient dans un i64.
        a.cmp(&(b.trunc() as i64))
            .then_with(|| 0.0_f64.partial_cmp(&b.fract()).unwrap_or(Ordering::Equal))
    }
}

/// Ordre entre deux valeurs, ou `None` si elles ne sont pas comparables.
fn ordre(a: &Valeur, b: &Valeur) -> Option<Ordering> {
    match (a, b) {
        (Entier(a), Entier(b)) => Some(a.cmp(b)),
        (Decimal(a), Decimal(b)) => a.partial_cmp(b),
        (Entier(a), Decimal(b)) => Some(ordre_mixte(*a, *b)),
        (Decimal(a), Entier(b)) => Some(ordre_mixte(*b, *a).reverse()),
        (Texte(a), Texte(b)) => Some(a.cmp(b)),
        _ => None,
    }
}

fn comparer(op: OpComparaison, a: &Valeur, b: &Valeur, e: Etendue) -> Result<bool, Erreur> {
    use OpComparaison::*;
    let ordre = ordre(a, b);
    // L'égalité accepte tous les types : deux types différents sont inégaux.
    let egal = ordre.map_or_else(|| a == b, |o| o == Ordering::Equal);
    match (op, ordre) {
        (Egal, _) => Ok(egal),
        (Different, _) => Ok(!egal),
        (Inferieur, Some(o)) => Ok(o.is_lt()),
        (InferieurEgal, Some(o)) => Ok(o.is_le()),
        (Superieur, Some(o)) => Ok(o.is_gt()),
        (SuperieurEgal, Some(o)) => Ok(o.is_ge()),
        (_, None) => Err(Erreur::nouvelle(
            Genre::Type,
            format!("« {op} » ne compare pas {} et {}", article(a), article(b)),
            e,
        )),
    }
}
