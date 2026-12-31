//! Ce qui accompagne un bloc `tout ou rien` hors de la mémoire : une base de
//! données qui valide et annule avec lui, des actions à faire une fois tout
//! validé, d'autres qui compensent un effet extérieur.
//!
//! Un objet participe s'il a ces méthodes : `commencer()`, `valider()`,
//! `annuler()`, `poser(point)`, `revenir(point)` et `lâcher(point)`. Si
//! `valider()` échoue, il s'est déjà annulé lui-même.

use crate::erreurs::{Erreur, Etendue, Genre};
use crate::eval::{Donnees, Evaluateur};
use crate::internes::Interne;
use crate::valeurs::{Resultat, Valeur};

/// Un bloc en cours.
#[derive(Default)]
pub(crate) struct Ouvert {
    /// Objet inscrit dans ce bloc même.
    participant: Option<Valeur>,
    apres: Vec<Valeur>,
    compensations: Vec<Valeur>,
    /// Vrai si une annulation intérieure n'a pas abouti : ce bloc ne peut plus
    /// être validé.
    abime: bool,
}

/// Ajoute une phrase à l'aide d'une erreur.
fn preciser(erreur: &mut Erreur, phrase: String) {
    erreur.aide = Some(match erreur.aide.take() {
        Some(aide) => format!("{aide} ; {phrase}"),
        None => phrase,
    });
}

/// Vrai si l'on ne sait pas ce que la base a fait.
fn incertaine(erreur: &Erreur) -> bool {
    let Some(exception) = &erreur.exception else {
        return false;
    };
    match &exception.valeur {
        Valeur::Objet(o) => o.classe.lignee().any(|c| &*c.nom == "ErreurIncertaine"),
        _ => false,
    }
}

impl Evaluateur {
    fn participant(&self) -> Option<Valeur> {
        let blocs = self.monde.blocs.borrow();
        blocs.iter().find_map(|b| b.participant.clone())
    }

    fn point(rang: usize) -> Donnees {
        Donnees::simples(vec![Valeur::Entier(i64::try_from(rang).unwrap_or(0))])
    }

    /// Ouvre un bloc : ce qui participe déjà pose un point où revenir.
    pub(crate) fn ouvrir_un_bloc(&mut self, e: Etendue) -> Resultat<()> {
        if let Some(p) = self.participant() {
            let rang = self.monde.blocs.borrow().len();
            self.methode_de(&p, "poser", Self::point(rang), e)?;
        }
        self.monde.blocs.borrow_mut().push(Ouvert::default());
        Ok(())
    }

    /// Le corps du bloc a réussi : valide ce qui participe. Si c'est refusé, le
    /// bloc a échoué. Rend les actions à faire ensuite.
    pub(crate) fn valider_le_bloc(&mut self, e: Etendue) -> Resultat<Vec<Valeur>> {
        let abime = self.monde.blocs.borrow().last().is_some_and(|b| b.abime);
        if abime {
            return Err(Erreur::nouvelle(
                Genre::Valeur,
                "ce bloc ne peut pas être validé : un bloc intérieur n'a pas pu s'annuler",
                e,
            )
            .into());
        }
        let rang = self.monde.blocs.borrow().len() - 1;
        let ici = self.monde.blocs.borrow()[rang].participant.is_some();
        match self.participant() {
            Some(p) if rang == 0 => {
                self.methode_de(&p, "valider", Donnees::default(), e)
                    .inspect_err(|_| {
                        // Il s'est déjà annulé.
                        self.monde.blocs.borrow_mut()[0].participant = None;
                    })?;
            }
            Some(p) if !ici => {
                self.methode_de(&p, "lâcher", Self::point(rang), e)?;
            }
            _ => {}
        }
        let mut blocs = self.monde.blocs.borrow_mut();
        let Some(ferme) = blocs.pop() else {
            return Ok(Vec::new());
        };
        let Some(dehors) = blocs.last_mut() else {
            return Ok(ferme.apres);
        };
        // Rien n'est définitif tant que le bloc extérieur n'a pas fini.
        dehors.participant = dehors.participant.take().or(ferme.participant);
        dehors.apres.extend(ferme.apres);
        dehors.compensations.extend(ferme.compensations);
        Ok(Vec::new())
    }

    /// Le bloc a échoué : annule ce qui participe, puis compense, de la
    /// dernière action à la première. La mémoire est remise juste après.
    pub(crate) fn annuler_le_bloc(&mut self, erreur: &mut Erreur, e: Etendue) {
        let Some(ferme) = self.monde.blocs.borrow_mut().pop() else {
            return;
        };
        let rang = self.monde.blocs.borrow().len();
        let annulation = match (&ferme.participant, self.participant()) {
            (Some(p), _) => self.methode_de(p, "annuler", Donnees::default(), e),
            (None, Some(p)) => {
                let fait = self.methode_de(&p, "revenir", Self::point(rang), e);
                if let (Err(_), Some(dehors)) = (&fait, self.monde.blocs.borrow_mut().last_mut()) {
                    dehors.abime = true;
                }
                fait
            }
            _ => Ok(Valeur::Rien),
        };
        if let Err(refus) = annulation {
            preciser(
                erreur,
                format!("l'annulation n'est pas confirmée : {}", refus.message),
            );
        }
        if ferme.compensations.is_empty() {
            return;
        }
        if incertaine(erreur) {
            let phrase = "rien n'a été compensé, puisque la base a peut-être tout validé";
            preciser(erreur, phrase.into());
            return;
        }
        for f in ferme.compensations.iter().rev() {
            if let Err(refus) = self.appeler(f, Donnees::default(), e) {
                preciser(
                    erreur,
                    format!("une compensation a échoué : {}", refus.message),
                );
            }
        }
    }

    /// Fait ce qui attendait la validation. Une action qui échoue n'empêche pas
    /// les suivantes ; la première erreur est ensuite signalée.
    pub(crate) fn finir_le_bloc(&mut self, apres: Vec<Valeur>, e: Etendue) -> Resultat<()> {
        let mut premiere = None;
        for f in apres {
            if let Err(erreur) = self.appeler(&f, Donnees::default(), e) {
                premiere.get_or_insert(erreur);
            }
        }
        match premiere {
            None => Ok(()),
            Some(mut erreur) => {
                let phrase = "le bloc est validé ; seule une action prévue après a échoué";
                preciser(&mut erreur, phrase.into());
                Err(erreur)
            }
        }
    }

    /// Les fonctions du module `transactions` qui reçoivent un objet ou une
    /// fonction.
    pub(crate) fn transaction(&mut self, f: Interne, v: &Valeur, e: Etendue) -> Resultat<Valeur> {
        if self.monde.blocs.borrow().is_empty() {
            let message = format!("{}() s'emploie dans un bloc « tout ou rien »", f.nom());
            return Err(Erreur::nouvelle(Genre::Valeur, message, e).into());
        }
        if f != Interne::Participer {
            if let Some(bloc) = self.monde.blocs.borrow_mut().last_mut() {
                match f {
                    Interne::Compenser => bloc.compensations.push(v.clone()),
                    _ => bloc.apres.push(v.clone()),
                }
            }
            return Ok(Valeur::Rien);
        }
        match self.participant() {
            Some(p) if p.est_le_meme(v) => Ok(Valeur::Rien),
            Some(_) => Err(Erreur::nouvelle(
                Genre::Valeur,
                "ce bloc « tout ou rien » emploie déjà une autre base",
                e,
            )
            .avec_aide("deux bases ne peuvent pas s'annuler ensemble : faites un bloc pour chacune, ou rangez l'action à faire dans la première")
            .into()),
            None => {
                self.methode_de(v, "commencer", Donnees::default(), e)?;
                if let Some(bloc) = self.monde.blocs.borrow_mut().last_mut() {
                    bloc.participant = Some(v.clone());
                }
                Ok(Valeur::Rien)
            }
        }
    }
}
