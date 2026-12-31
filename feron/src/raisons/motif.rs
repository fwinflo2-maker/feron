//! `parce que` : la justification qu'un programme donne à une valeur ou à une
//! formule. Feron la répète ; il n'en invente jamais.

use crate::ast::Expression;
use crate::erreurs::{Erreur, Etendue, Genre};
use crate::eval::Evaluateur;
use crate::valeurs::{Resultat, Valeur};
use std::rc::Rc;

/// Clés d'une justification, dans l'ordre où une réponse les montre.
const CLES: [&str; 11] = [
    "motif",
    "règle",
    "source",
    "référence",
    "auteur",
    "date",
    "début",
    "fin",
    "nom",
    "unité",
    "secret",
];

/// Ce qui remplace une valeur secrète.
pub(super) const MASQUE: &str = "(masqué)";

/// Une justification, déjà mise en texte.
#[derive(Default)]
pub(crate) struct Motif {
    /// Nom à montrer à la place de celui de la variable.
    pub(super) nom: Option<String>,
    pub(super) unite: Option<String>,
    pub(super) secret: bool,
    /// Le reste, dans l'ordre de [`CLES`].
    pub(super) details: Vec<(&'static str, String)>,
}

impl Motif {
    pub(super) fn texte(&self) -> Option<&str> {
        let motif = self.details.iter().find(|(cle, _)| *cle == "motif");
        motif.map(|(_, texte)| texte.as_str())
    }

    /// Vrai si l'auteur a dit pourquoi, et pas seulement comment la montrer.
    pub(super) fn justifie(&self) -> bool {
        !self.details.is_empty()
    }
}

fn mal_donnee(message: String, e: Etendue) -> Box<Erreur> {
    Erreur::nouvelle(Genre::Type, message, e)
        .avec_aide(format!(
            "écrivez un texte, ou un dictionnaire avec ces clés : {}",
            CLES.join(", ")
        ))
        .into()
}

impl Evaluateur {
    /// Calcule une justification et la vérifie, que le programme emploie
    /// `pourquoi` ou non : une faute s'y voit tout de suite.
    pub(crate) fn motiver(&mut self, ecrite: &Expression) -> Resultat<Rc<Motif>> {
        let marque = self.marque();
        let v = self.evaluer(ecrite)?;
        self.oublier(marque);
        let e = ecrite.etendue;
        let mut motif = Motif::default();
        let paires = match &v {
            Valeur::Texte(t) => {
                motif.details.push(("motif", t.to_string()));
                return Ok(Rc::new(motif));
            }
            Valeur::Dictionnaire(_) if !v.est_ailleurs() => self.paires(&v, e)?,
            _ => {
                let message = format!("une justification ne peut pas être {}", v.article());
                return Err(mal_donnee(message, e));
            }
        };
        for (cle, valeur) in paires {
            let connue = match &cle {
                Valeur::Texte(t) => CLES.iter().find(|c| **c == t.as_str()),
                _ => None,
            };
            let Some(connue) = connue else {
                let message = format!("une justification n'a pas de clé {}", cle.representation());
                return Err(mal_donnee(message, e));
            };
            match (*connue, &valeur) {
                (_, Valeur::Rien) => {}
                ("secret", Valeur::Booleen(oui)) => motif.secret = *oui,
                ("secret", _) => {
                    let message = "« secret » vaut vrai ou faux".to_string();
                    return Err(mal_donnee(message, e));
                }
                ("nom", _) => motif.nom = Some(self.en_texte(&valeur, e)?),
                ("unité", _) => motif.unite = Some(self.en_texte(&valeur, e)?),
                (cle, _) => {
                    let texte = self.en_texte(&valeur, e)?;
                    motif.details.push((cle, texte));
                }
            }
        }
        let rang = |cle: &str| CLES.iter().position(|c| *c == cle);
        motif.details.sort_by_key(|(cle, _)| rang(cle));
        Ok(Rc::new(motif))
    }
}
