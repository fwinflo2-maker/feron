//! Opérations sur les valeurs : éléments, calculs, comparaisons, affichage.
//!
//! Les valeurs de Feron se traitent ici directement. Dès qu'un objet Python
//! est concerné, l'opération passe par [`crate::monde::Pont`] ; pour un objet
//! d'une classe Feron, elle appelle la méthode spéciale correspondante.

use crate::ast::{OpBinaire, OpComparaison, OpUnaire};
use crate::erreurs::{Erreur, Etendue, Genre};
use crate::eval::{situe, Donnees, Evaluateur};
use crate::exact::{Exact, Faute};
use crate::grand::{self, Grand};
use crate::modele::membres_d_enumeration;
use crate::ramasseur::relie;
use crate::valeurs::{
    ecrire, egal, ordre, Cle, Forme, Intervalle, Resultat, Secours, Valeur, ELEMENTS_MAX, TEXTE_MAX,
};
use std::cmp::Ordering;
use std::ops::Range;
use std::rc::Rc;
use Valeur::{Booleen, Decimal, Entier, Rien, Texte};

/// Répond aux questions des comparaisons et de l'affichage sur les objets.
struct Juge<'a> {
    ev: &'a mut Evaluateur,
    e: Etendue,
}

impl Secours for Juge<'_> {
    fn egal(&mut self, a: &Valeur, b: &Valeur) -> Resultat<bool> {
        let resultat = self.ev.comparer(OpComparaison::Egal, a, b, self.e)?;
        self.ev.vrai(&resultat, self.e)
    }

    fn ordre(&mut self, a: &Valeur, b: &Valeur) -> Resultat<Option<Ordering>> {
        let mut inferieur = |a, b| {
            let r = self.ev.comparer(OpComparaison::Inferieur, a, b, self.e)?;
            self.ev.vrai(&r, self.e)
        };
        Ok(Some(if inferieur(a, b)? {
            Ordering::Less
        } else if inferieur(b, a)? {
            Ordering::Greater
        } else {
            Ordering::Equal
        }))
    }

    fn texte(&mut self, v: &Valeur) -> Resultat<Forme> {
        self.ev.forme(v, false, self.e)
    }
}

/// Écrit un entier chiffre à chiffre, plus vite que la mise en forme générale
/// de Rust.
pub(crate) fn ecrire_entier(sortie: &mut String, n: i64) {
    let mut chiffres = [b'0'; 20];
    let mut debut = chiffres.len();
    let mut reste = n.unsigned_abs();
    loop {
        debut -= 1;
        chiffres[debut] = b'0' + (reste % 10) as u8;
        reste /= 10;
        if reste == 0 {
            break;
        }
    }
    if n < 0 {
        sortie.push('-');
    }
    // Des chiffres sont toujours un texte.
    sortie.push_str(std::str::from_utf8(&chiffres[debut..]).unwrap_or_default());
}

/// Méthodes spéciales d'un opérateur : quand l'objet est à gauche, à droite.
fn speciale(op: OpBinaire) -> (&'static str, &'static str) {
    use OpBinaire::*;
    match op {
        Plus => ("__add__", "__radd__"),
        Moins => ("__sub__", "__rsub__"),
        Fois => ("__mul__", "__rmul__"),
        Divise => ("__truediv__", "__rtruediv__"),
        DiviseEntier => ("__floordiv__", "__rfloordiv__"),
        Reste => ("__mod__", "__rmod__"),
        Puissance => ("__pow__", "__rpow__"),
        Matrices => ("__matmul__", "__rmatmul__"),
        EtBinaire => ("__and__", "__rand__"),
        OuBinaire => ("__or__", "__ror__"),
        OuExclusif => ("__xor__", "__rxor__"),
        DecalerGauche => ("__lshift__", "__rlshift__"),
        DecalerDroite => ("__rshift__", "__rrshift__"),
        Et | Ou | ADefaut => ("", ""),
    }
}

/// Vrai pour ce qui désigne un type : `texte | rien` et `liste[entier]` ont
/// un sens pour les bibliothèques Python.
fn est_type(v: &Valeur) -> bool {
    matches!(v, Valeur::Classe(_)) || matches!(v, Valeur::Interne(i) if i.est_type())
}

impl Evaluateur {
    /// Valeur de vérité ; un objet peut la calculer lui-même.
    pub(crate) fn vrai(&mut self, v: &Valeur, e: Etendue) -> Resultat<bool> {
        if let Some(vrai) = v.est_vrai() {
            return Ok(vrai);
        }
        if let (Some(x), Some(pont)) = (v.ailleurs(), self.pont()) {
            return situe(pont.vrai(x), e);
        }
        for nom in ["__bool__", "__len__"] {
            if let Some(resultat) = self.appeler_speciale(v, nom, &[], e) {
                let resultat = resultat?;
                return match (&resultat, resultat.ailleurs(), self.pont()) {
                    (Valeur::Booleen(_) | Valeur::Entier(_) | Valeur::Grand(_), ..) => {
                        Ok(resultat.est_vrai() == Some(true))
                    }
                    (_, Some(x), Some(pont)) => situe(pont.vrai(x), e),
                    _ => Err(Erreur::nouvelle(
                        Genre::Type,
                        if nom == "__bool__" {
                            "__booléen__() doit renvoyer vrai ou faux"
                        } else {
                            "__longueur__() doit renvoyer un entier"
                        },
                        e,
                    )
                    .into()),
                };
            }
        }
        Ok(true)
    }

    /// Appelle la méthode spéciale d'un objet Feron, s'il l'a.
    pub(crate) fn appeler_speciale(
        &mut self,
        v: &Valeur,
        nom: &str,
        valeurs: &[Valeur],
        e: Etendue,
    ) -> Option<Resultat<Valeur>> {
        let Valeur::Objet(o) = v else { return None };
        let methode = o.classe.membre(nom)?;
        let mut positions = vec![v.clone()];
        positions.extend_from_slice(valeurs);
        Some(self.appeler(&methode, Donnees::simples(positions), e))
    }

    /// Texte ou contenu d'un objet. `texte` demande la forme destinée au
    /// lecteur, celle d'afficher().
    pub(crate) fn forme(&mut self, v: &Valeur, texte: bool, e: Etendue) -> Resultat<Forme> {
        if let (Some(x), Some(pont)) = (v.ailleurs(), self.pont()) {
            return situe(pont.forme(x, texte), e);
        }
        let Valeur::Objet(o) = v else {
            return Ok(Forme::Texte(v.representation()));
        };
        let noms: &[&str] = if texte {
            &["__str__", "__repr__"]
        } else {
            &["__repr__"]
        };
        for nom in noms {
            if let Some(resultat) = self.appeler_speciale(v, nom, &[], e) {
                return match resultat? {
                    Texte(t) => Ok(Forme::Texte(t.to_string())),
                    autre => Err(Erreur::nouvelle(
                        Genre::Type,
                        format!(
                            "la méthode {nom} doit renvoyer un texte, pas {}",
                            autre.article()
                        ),
                        e,
                    )
                    .into()),
                };
            }
        }
        if o.classe.genre.is_none() {
            return Ok(Forme::Texte(format!("<objet {}>", o.classe.nom)));
        }
        let donnees = o.attributs.borrow().obtenir("args").cloned();
        let donnees = donnees.unwrap_or_else(|| Valeur::tuple(Vec::new()));
        Ok(Forme::Texte(match &donnees {
            _ if !texte => format!(
                "{}{}",
                o.classe.nom,
                self.texte_entre_guillemets(&donnees, e)?
            ),
            Valeur::Tuple(t) if t.0.is_empty() => String::new(),
            Valeur::Tuple(t) if t.0.len() == 1 => self.en_texte(&t.0[0], e)?,
            _ => self.texte_entre_guillemets(&donnees, e)?,
        }))
    }

    /// Écrit à la suite de `sortie` le texte montré par `afficher`.
    pub(crate) fn ajouter_texte(
        &mut self,
        sortie: &mut String,
        v: &Valeur,
        e: Etendue,
    ) -> Resultat<()> {
        match v {
            Texte(t) => sortie.push_str(t),
            Entier(n) => ecrire_entier(sortie, *n),
            _ => sortie.push_str(&self.en_texte(v, e)?),
        }
        Ok(())
    }

    /// Texte montré par `afficher`.
    pub(crate) fn en_texte(&mut self, v: &Valeur, e: Etendue) -> Resultat<String> {
        match v {
            Texte(t) => return Ok(t.to_string()),
            Entier(n) => return Ok(n.to_string()),
            _ => {}
        }
        if matches!(v, Valeur::Objet(_)) || v.est_ailleurs() {
            if let Forme::Texte(t) = self.forme(v, true, e)? {
                return Ok(t);
            }
        }
        self.texte_entre_guillemets(v, e)
    }

    pub(crate) fn texte_entre_guillemets(&mut self, v: &Valeur, e: Etendue) -> Resultat<String> {
        let mut sortie = String::new();
        let resultat = ecrire(v, &mut sortie, &mut Vec::new(), &mut Juge { ev: self, e });
        situe(resultat, e)?;
        Ok(sortie)
    }

    /// Forme d'une valeur dans la console.
    pub fn representation(&mut self, v: &Valeur) -> Result<String, Erreur> {
        let ici = Etendue::nouvelle(1, 1, 1);
        self.texte_entre_guillemets(v, ici).map_err(|e| *e)
    }

    pub(crate) fn formater(&mut self, v: &Valeur, format: &str, e: Etendue) -> Resultat<String> {
        if format.is_empty() {
            return self.en_texte(v, e);
        }
        if !v.est_ailleurs() {
            let texte = self.en_texte(v, e)?;
            if let Some(t) = crate::format::formater(v, &texte, format) {
                return Ok(t);
            }
        }
        match self.pont() {
            Some(pont) => situe(pont.format(v, format), e),
            None => Err(Erreur::nouvelle(
                Genre::Valeur,
                format!("le format « {format} » ne convient pas à {}", v.article()),
                e,
            )
            .avec_aide("par exemple : {prix:.2f} pour deux décimales, {nom:10} pour dix places")
            .into()),
        }
    }

    pub(crate) fn egaux(&mut self, a: &Valeur, b: &Valeur, e: Etendue) -> Resultat<bool> {
        situe(egal(a, b, &mut Juge { ev: self, e }), e)
    }

    pub(crate) fn ordre(
        &mut self,
        a: &Valeur,
        b: &Valeur,
        e: Etendue,
    ) -> Resultat<Option<Ordering>> {
        situe(ordre(a, b, &mut Juge { ev: self, e }), e)
    }

    /// Ordre de deux valeurs pour `qui`, ou une erreur si elles n'en ont pas.
    pub(crate) fn comparables(
        &mut self,
        a: &Valeur,
        b: &Valeur,
        qui: &str,
        e: Etendue,
    ) -> Resultat<Ordering> {
        self.ordre(a, b, e)?.ok_or_else(|| {
            Erreur::nouvelle(
                Genre::Type,
                format!(
                    "{qui}() ne peut pas comparer {} et {}",
                    a.article(),
                    b.article()
                ),
                e,
            )
            .into()
        })
    }

    #[inline(never)]
    pub(crate) fn element(&mut self, objet: &Valeur, r: &Valeur, e: Etendue) -> Resultat<Valeur> {
        if let Some(pont) = &self.monde.pont {
            if objet.est_ailleurs() || r.est_ailleurs() || est_type(objet) {
                let pont = pont.clone();
                return situe(pont.element(objet, r), e);
            }
        }
        if let Valeur::Tranche(bornes) = r {
            if !matches!(objet, Valeur::Objet(_)) {
                return tranche(objet, bornes, e);
            }
        }
        match objet {
            Valeur::Liste(l) => {
                let l = l.0.borrow();
                Ok(l[rang_entier(r, l.len(), e)?].clone())
            }
            Valeur::Tuple(t) => Ok(t.0[rang_entier(r, t.0.len(), e)?].clone()),
            Valeur::Intervalle(i) => Ok(Entier(i.element(rang_entier(r, i.longueur(), e)?))),
            Texte(t) => {
                // Sans accent ni emoji, un caractère est un octet.
                let ascii = t.is_ascii();
                let longueur = if ascii { t.len() } else { t.chars().count() };
                let place = rang_entier(r, longueur, e)?;
                let caractere = if ascii {
                    t.as_bytes().get(place).map(|o| char::from(*o))
                } else {
                    t.chars().nth(place)
                };
                Ok(caractere.map_or(Rien, Valeur::texte))
            }
            Valeur::Dictionnaire(d) => {
                let d = d.0.borrow();
                if let Some(trouvee) = d.lire(r) {
                    return trouvee.cloned().ok_or_else(|| cle_absente(r, e).into());
                }
                let cherchee = cle(r, e)?;
                match d.obtenir(&cherchee) {
                    Some(v) => Ok(v.clone()),
                    None => Err(cle_absente(r, e).into()),
                }
            }
            autre => self
                .appeler_speciale(autre, "__getitem__", std::slice::from_ref(r), e)
                .unwrap_or_else(|| Err(sans_element(autre, e))),
        }
    }

    #[inline(never)]
    pub(crate) fn changer_element(
        &mut self,
        objet: &Valeur,
        r: &Valeur,
        valeur: Valeur,
        e: Etendue,
    ) -> Resultat<()> {
        if let (Some(pont), true) = (self.pont(), objet.est_ailleurs() || r.est_ailleurs()) {
            self.garder(objet, e)?;
            return situe(pont.changer_element(objet, r, Some(&valeur)), e);
        }
        self.garder(objet, e)?;
        if let (Valeur::Liste(l), Valeur::Tranche(bornes)) = (objet, r) {
            let mut nouvelles = Vec::new();
            let mut parcours = self.parcours(valeur, "pour", e)?;
            while let Some(v) = parcours.suivant(e)? {
                self.tour(e)?;
                nouvelles.push(v);
            }
            self.relier(objet, &nouvelles);
            let (a, b) = simple(bornes, l.0.borrow().len(), e)?;
            let anciennes: Vec<Valeur> = l.0.borrow_mut().splice(a..b, nouvelles).collect();
            drop(anciennes);
            return Ok(());
        }
        if relie(&valeur) || relie(r) {
            self.monde.suspects.borrow_mut().collection(objet);
        }
        let ancienne = match objet {
            Valeur::Liste(l) => {
                let mut l = l.0.borrow_mut();
                let place = rang_entier(r, l.len(), e)?;
                Some(std::mem::replace(&mut l[place], valeur))
            }
            Valeur::Dictionnaire(d) => {
                let range = d.0.borrow_mut().ranger(r, valeur);
                match range {
                    Ok(ancienne) => ancienne,
                    Err(valeur) => {
                        let c = cle(r, e)?;
                        let mut d = d.0.borrow_mut();
                        if d.longueur() >= ELEMENTS_MAX && d.obtenir(&c).is_none() {
                            return Err(trop_d_elements(e).into());
                        }
                        d.inserer(c, r.clone(), valeur)
                    }
                }
            }
            Texte(_) | Valeur::Tuple(_) | Valeur::Intervalle(_) => return Err(fige(objet, e)),
            autre => {
                return self
                    .appeler_speciale(autre, "__setitem__", &[r.clone(), valeur], e)
                    .unwrap_or_else(|| Err(sans_element(autre, e)))
                    .map(drop)
            }
        };
        drop(ancienne);
        Ok(())
    }

    /// `supprimer objet[rang]`
    pub(crate) fn retirer_element(
        &mut self,
        objet: &Valeur,
        r: &Valeur,
        e: Etendue,
    ) -> Resultat<Range<usize>> {
        let mut rangs = 0..0;
        if let (Some(pont), true) = (self.pont(), objet.est_ailleurs() || r.est_ailleurs()) {
            self.garder(objet, e)?;
            return situe(pont.changer_element(objet, r, None), e).map(|()| rangs);
        }
        self.garder(objet, e)?;
        let retirees: Vec<Valeur> = match (objet, r) {
            (Valeur::Liste(l), Valeur::Tranche(bornes)) => {
                let (a, b) = simple(bornes, l.0.borrow().len(), e)?;
                rangs = a..b;
                l.0.borrow_mut().drain(a..b).collect()
            }
            (Valeur::Liste(l), _) => {
                let place = rang_entier(r, l.0.borrow().len(), e)?;
                rangs = place..place + 1;
                vec![l.0.borrow_mut().remove(place)]
            }
            (Valeur::Dictionnaire(d), _) => {
                let c = cle(r, e)?;
                let retiree = d.0.borrow_mut().retirer(&c);
                vec![retiree.ok_or_else(|| cle_absente(r, e))?]
            }
            (Texte(_) | Valeur::Tuple(_) | Valeur::Intervalle(_), _) => return Err(fige(objet, e)),
            (autre, _) => {
                return self
                    .appeler_speciale(autre, "__delitem__", std::slice::from_ref(r), e)
                    .unwrap_or_else(|| Err(sans_element(autre, e)))
                    .map(|_| rangs)
            }
        };
        drop(retirees);
        Ok(rangs)
    }

    #[inline(never)]
    pub(crate) fn unaire(&mut self, op: OpUnaire, v: Valeur, e: Etendue) -> Resultat<Valeur> {
        if op == OpUnaire::Non {
            return Ok(Booleen(!self.vrai(&v, e)?));
        }
        if let (Some(pont), true) = (self.pont(), v.est_ailleurs()) {
            return situe(pont.unaire(op, &v), e);
        }
        match (op, v) {
            (
                OpUnaire::Plus,
                v @ (Entier(_) | Valeur::Grand(_) | Decimal(_) | Valeur::Exact(_)),
            ) => Ok(v),
            (OpUnaire::Moins, Valeur::Exact(x)) => Ok(Valeur::exact(x.oppose())),
            (OpUnaire::Moins, Entier(n)) => Ok(match n.checked_neg() {
                Some(n) => Entier(n),
                None => Grand::from(n).oppose().en_valeur(),
            }),
            (OpUnaire::Moins, Valeur::Grand(n)) => Ok(n.oppose().en_valeur()),
            (OpUnaire::Inverse, Valeur::Grand(n)) => Ok(n.inverse().en_valeur()),
            (OpUnaire::Moins, Decimal(d)) => Ok(Decimal(-d)),
            (OpUnaire::Inverse, Entier(n)) => Ok(Entier(!n)),
            (OpUnaire::Inverse, Booleen(b)) => Ok(Booleen(!b)),
            (op, v) => {
                let nom = match op {
                    OpUnaire::Moins => "__neg__",
                    OpUnaire::Inverse => "__invert__",
                    _ => "__pos__",
                };
                if let Some(resultat) = self.appeler_speciale(&v, nom, &[], e) {
                    return resultat;
                }
                Err(Erreur::nouvelle(
                    Genre::Type,
                    format!("« {op} » attend un nombre, pas {}", v.article()),
                    e,
                )
                .into())
            }
        }
    }

    #[inline]
    pub(crate) fn binaire(
        &mut self,
        op: OpBinaire,
        a: Valeur,
        b: Valeur,
        e: Etendue,
    ) -> Resultat<Valeur> {
        Ok(match (&a, &b) {
            (Entier(a), Entier(b)) => entiers(op, *a, *b, e),
            (Decimal(a), Decimal(b)) => decimaux(op, *a, *b, e),
            (Entier(a), Decimal(b)) => decimaux(op, *a as f64, *b, e),
            (Decimal(a), Entier(b)) => decimaux(op, *a, *b as f64, e),
            (Texte(a), Texte(b))
                if op == OpBinaire::Plus && a.len().saturating_add(b.len()) <= TEXTE_MAX =>
            {
                let mut reunis = String::with_capacity(a.len() + b.len());
                reunis.push_str(a);
                reunis.push_str(b);
                return Ok(Valeur::texte(reunis));
            }
            _ => return self.binaire_autre(op, a, b, e),
        }?)
    }

    #[inline(never)]
    fn binaire_autre(
        &mut self,
        op: OpBinaire,
        a: Valeur,
        b: Valeur,
        e: Etendue,
    ) -> Resultat<Valeur> {
        if let Some(pont) = self.pont() {
            let types = op == OpBinaire::OuBinaire && (est_type(&a) || est_type(&b));
            if a.est_ailleurs() || b.est_ailleurs() || types {
                return situe(pont.binaire(op, &a, &b, false), e);
            }
        }
        if matches!(a, Valeur::Grand(_)) || matches!(b, Valeur::Grand(_)) {
            if let Some(resultat) = avec_un_grand(op, &a, &b, e) {
                return Ok(resultat?);
            }
        }
        if let Some(resultat) = exacts(op, &a, &b, e) {
            return Ok(resultat?);
        }
        let (gauche, droite) = speciale(op);
        if let Some(resultat) = self.appeler_speciale(&a, gauche, std::slice::from_ref(&b), e) {
            return resultat;
        }
        if let Some(resultat) = self.appeler_speciale(&b, droite, std::slice::from_ref(&a), e) {
            return resultat;
        }
        Ok(collections(op, a, b, e)?)
    }

    /// Prévient le ramasseur si `collection` reçoit de quoi fermer un cercle.
    pub(crate) fn relier(&self, collection: &Valeur, ajoutees: &[Valeur]) {
        if ajoutees.iter().any(relie) {
            self.monde.suspects.borrow_mut().collection(collection);
        }
    }

    /// `a += b` : une liste est complétée sur place, comme en Python.
    pub(crate) fn binaire_en_place(
        &mut self,
        op: OpBinaire,
        a: Valeur,
        b: Valeur,
        e: Etendue,
    ) -> Resultat<Valeur> {
        if let (Some(pont), true) = (self.pont(), a.est_ailleurs() || b.est_ailleurs()) {
            self.garder_si_possible(&a, e)?;
            return situe(pont.binaire(op, &a, &b, true), e);
        }
        if let (OpBinaire::Plus, Valeur::Liste(l), Valeur::Liste(ajout)) = (op, &a, &b) {
            self.garder(&a, e)?;
            let ajout = ajout.0.borrow().clone();
            if l.0.borrow().len() + ajout.len() > ELEMENTS_MAX {
                return Err(trop_d_elements(e).into());
            }
            self.relier(&a, &ajout);
            l.0.borrow_mut().extend(ajout);
            return Ok(a);
        }
        self.binaire(op, a, b, e)
    }

    #[inline(never)]
    pub(crate) fn contient(
        &mut self,
        collection: &Valeur,
        v: &Valeur,
        e: Etendue,
    ) -> Resultat<bool> {
        if let Some(membres) = membres_d_enumeration(collection) {
            return self.contient(&Valeur::Liste(membres), v, e);
        }
        match (collection, v) {
            (Valeur::Liste(_) | Valeur::Tuple(_), _) => {
                let mut parcours = self.parcours(collection.clone(), "pour", e)?;
                while let Some(candidate) = parcours.suivant(e)? {
                    if self.egaux(&candidate, v, e)? {
                        return Ok(true);
                    }
                }
                Ok(false)
            }
            (Valeur::Dictionnaire(d), _) => {
                let d = d.0.borrow();
                Ok(match d.lire(v) {
                    Some(trouvee) => trouvee.is_some(),
                    None => d.obtenir(&cle(v, e)?).is_some(),
                })
            }
            (Valeur::Intervalle(i), _) => Ok(match Cle::depuis(v) {
                Some(Cle::Entier(n)) => i.contient(n),
                _ => false,
            }),
            (Texte(t), Texte(cherche)) => Ok(t.contains(cherche.as_str())),
            (Texte(_), _) => Err(Erreur::nouvelle(
                Genre::Type,
                format!("un texte ne contient que du texte, pas {}", v.article()),
                e,
            )
            .into()),
            _ => {
                match self.appeler_speciale(collection, "__contains__", std::slice::from_ref(v), e)
                {
                    Some(resultat) => {
                        let resultat = resultat?;
                        self.vrai(&resultat, e)
                    }
                    None => Err(Erreur::nouvelle(
                        Genre::Type,
                        format!(
                            "« dans » attend une collection à droite, pas {}",
                            collection.article()
                        ),
                        e,
                    )
                    .into()),
                }
            }
        }
    }

    #[inline]
    pub(crate) fn comparer(
        &mut self,
        op: OpComparaison,
        a: &Valeur,
        b: &Valeur,
        e: Etendue,
    ) -> Resultat<Valeur> {
        use OpComparaison::*;
        if let (Entier(a), Entier(b)) = (a, b) {
            return Ok(Booleen(match op {
                Egal => a == b,
                Different => a != b,
                Inferieur => a < b,
                InferieurEgal => a <= b,
                Superieur => a > b,
                SuperieurEgal => a >= b,
                Dans => return self.contient(&Entier(*b), &Entier(*a), e).map(Booleen),
            }));
        }
        self.comparer_autre(op, a, b, e)
    }

    #[inline(never)]
    fn comparer_autre(
        &mut self,
        op: OpComparaison,
        a: &Valeur,
        b: &Valeur,
        e: Etendue,
    ) -> Resultat<Valeur> {
        use OpComparaison::*;
        if let (Texte(a), Texte(b)) = (a, b) {
            return Ok(Booleen(match op {
                Egal => a == b,
                Different => a != b,
                Inferieur => a < b,
                InferieurEgal => a <= b,
                Superieur => a > b,
                SuperieurEgal => a >= b,
                Dans => b.contains(a.as_str()),
            }));
        }
        if let (Some(pont), true) = (self.pont(), a.est_ailleurs() || b.est_ailleurs()) {
            // « x == rien » demande si x est rien, même pour un tableau.
            if matches!(op, Egal | Different) && (a.est_rien() || b.est_rien()) {
                return Ok(Booleen(op == Different));
            }
            return situe(pont.comparer(op, a, b), e);
        }
        if matches!(a, Valeur::Objet(_)) || matches!(b, Valeur::Objet(_)) {
            if let Some(resultat) = self.comparer_objets(op, a, b, e) {
                return resultat;
            }
        }
        match op {
            Egal | Different => {
                // Deux objets sans méthode __égal__ ne sont égaux qu'à
                // eux-mêmes : comparer_objets a déjà répondu.
                return Ok(Booleen(self.egaux(a, b, e)? == (op == Egal)));
            }
            Dans => return self.contient(b, a, e).map(Booleen),
            _ => {}
        }
        let Some(o) = self.ordre(a, b, e)? else {
            return Err(incomparables(op, a, b, e));
        };
        Ok(Booleen(match op {
            Inferieur => o.is_lt(),
            InferieurEgal => o.is_le(),
            Superieur => o.is_gt(),
            _ => o.is_ge(),
        }))
    }

    /// Comparaison dont un côté au moins est un objet d'une classe Feron.
    fn comparer_objets(
        &mut self,
        op: OpComparaison,
        a: &Valeur,
        b: &Valeur,
        e: Etendue,
    ) -> Option<Resultat<Valeur>> {
        use OpComparaison::*;
        let (droit, inverse) = match op {
            Egal | Different => ("__eq__", "__eq__"),
            Inferieur => ("__lt__", "__gt__"),
            Superieur => ("__gt__", "__lt__"),
            InferieurEgal => ("__le__", "__ge__"),
            SuperieurEgal => ("__ge__", "__le__"),
            Dans => return None,
        };
        let resultat = self
            .appeler_speciale(a, droit, std::slice::from_ref(b), e)
            .or_else(|| self.appeler_speciale(b, inverse, std::slice::from_ref(a), e));
        Some(match (op, resultat) {
            (Different, Some(Ok(v))) => self.vrai(&v, e).map(|v| Booleen(!v)),
            (_, Some(resultat)) => resultat,
            (Egal | Different, None) => {
                let memes =
                    matches!((a, b), (Valeur::Objet(a), Valeur::Objet(b)) if Rc::ptr_eq(a, b));
                Ok(Booleen(memes == (op == Egal)))
            }
            _ => Err(incomparables(op, a, b, e)),
        })
    }
}

fn incomparables(op: OpComparaison, a: &Valeur, b: &Valeur, e: Etendue) -> Box<Erreur> {
    let erreur = Erreur::nouvelle(
        Genre::Type,
        format!("« {op} » ne compare pas {} et {}", a.article(), b.article()),
        e,
    );
    match (a, b) {
        (Valeur::Exact(_), Decimal(_)) | (Decimal(_), Valeur::Exact(_)) => {
            erreur.avec_aide(MELANGE).into()
        }
        _ => erreur.into(),
    }
}

fn fige(objet: &Valeur, e: Etendue) -> Box<Erreur> {
    Erreur::nouvelle(
        Genre::Type,
        format!("{} ne se modifie pas", objet.article()),
        e,
    )
    .avec_aide("une liste se modifie : convertissez avec liste(...)")
    .into()
}

/// Bornes d'une tranche sans pas, ramenées aux limites de la collection.
fn simple(bornes: &[Valeur; 3], longueur: usize, e: Etendue) -> Resultat<(usize, usize)> {
    if !matches!(bornes[2], Rien | Entier(1)) {
        return Err(Erreur::nouvelle(
            Genre::Valeur,
            "une tranche modifiée ne peut pas avoir de pas",
            e,
        )
        .into());
    }
    let borne = |v: &Valeur, defaut: usize| match v {
        Rien => Ok(defaut),
        Entier(n) if *n < 0 => {
            let recul = usize::try_from(n.unsigned_abs()).unwrap_or(usize::MAX);
            Ok(longueur.saturating_sub(recul))
        }
        Entier(n) => Ok(usize::try_from(*n).unwrap_or(usize::MAX).min(longueur)),
        Valeur::Grand(n) => Ok(if n.est_negatif() { 0 } else { longueur }),
        autre => Err(pas_un_rang(autre, e)),
    };
    let debut = borne(&bornes[0], 0)?;
    Ok((debut, borne(&bornes[1], longueur)?.max(debut)))
}

fn pas_un_rang(v: &Valeur, e: Etendue) -> Box<Erreur> {
    Erreur::nouvelle(
        Genre::Type,
        format!("un rang est un entier, pas {}", v.article()),
        e,
    )
    .into()
}

/// `objet[debut:fin:pas]` ; les bornes trop grandes sont ramenées aux limites.
#[inline(never)]
fn tranche(objet: &Valeur, bornes: &[Valeur; 3], e: Etendue) -> Resultat<Valeur> {
    let pas = match &ramener(&bornes[2]) {
        Rien => 1,
        Entier(0) => {
            return Err(Erreur::nouvelle(
                Genre::Valeur,
                "le pas d'une tranche ne peut pas être 0",
                e,
            )
            .into())
        }
        Entier(n) => *n,
        autre => return Err(pas_un_rang(autre, e)),
    };
    // Rangs des éléments gardés, comme les calcule Python.
    let rangs = |longueur: usize| -> Resultat<Intervalle> {
        let n = longueur as i64;
        let (bas, haut) = if pas > 0 { (0, n) } else { (-1, n - 1) };
        let borne = |v: &Valeur, defaut: i64| match &ramener(v) {
            Rien => Ok(defaut),
            Entier(i) if *i < 0 => Ok(i.saturating_add(n).max(bas)),
            Entier(i) => Ok((*i).min(haut)),
            autre => Err(pas_un_rang(autre, e)),
        };
        let (premier, dernier) = if pas > 0 { (bas, haut) } else { (haut, bas) };
        Ok(Intervalle {
            debut: borne(&bornes[0], premier)?,
            fin: borne(&bornes[1], dernier)?,
            pas,
        })
    };
    let choisir = |v: &[Valeur]| -> Resultat<Vec<Valeur>> {
        let rangs = rangs(v.len())?;
        Ok((0..rangs.longueur())
            .map(|i| v[rangs.element(i) as usize].clone())
            .collect())
    };
    match objet {
        Valeur::Liste(l) => choisir(&l.0.borrow()).map(Valeur::liste),
        Valeur::Tuple(t) => choisir(&t.0).map(Valeur::tuple),
        Texte(t) => {
            let caracteres: Vec<char> = t.chars().collect();
            let rangs = rangs(caracteres.len())?;
            let extrait: String = (0..rangs.longueur())
                .map(|i| caracteres[rangs.element(i) as usize])
                .collect();
            Ok(Valeur::texte(extrait))
        }
        Valeur::Intervalle(i) => {
            let rangs = rangs(i.longueur())?;
            let n = rangs.longueur();
            let (debut, fin, pas) = if n == 0 {
                (0, 0, 1)
            } else {
                let pas = i.pas.saturating_mul(rangs.pas);
                let dernier = i.element(rangs.element(n - 1) as usize);
                let debut = i.element(rangs.element(0) as usize);
                (debut, dernier.saturating_add(pas.signum()), pas)
            };
            Ok(Valeur::Intervalle(Rc::new(Intervalle { debut, fin, pas })))
        }
        Valeur::Dictionnaire(_) => {
            Err(
                Erreur::nouvelle(Genre::Type, "un dictionnaire n'a pas de rangs", e)
                    .avec_aide("lisez une valeur par sa clé : d[\"nom\"]")
                    .into(),
            )
        }
        autre => Err(sans_element(autre, e)),
    }
}

/// Un grand entier devient le plus grand ou le plus petit des autres : aucune
/// collection n'est assez longue pour voir la différence.
fn ramener(v: &Valeur) -> Valeur {
    match v {
        Valeur::Grand(n) if n.est_negatif() => Entier(i64::MIN),
        Valeur::Grand(_) => Entier(i64::MAX),
        autre => autre.clone(),
    }
}

/// Rang réel d'un élément ; `-1` désigne le dernier.
pub(crate) fn rang(n: i64, longueur: usize) -> Option<usize> {
    let place = if n < 0 {
        longueur.checked_sub(usize::try_from(n.unsigned_abs()).ok()?)?
    } else {
        usize::try_from(n).ok()?
    };
    (place < longueur).then_some(place)
}

pub(crate) fn hors_limites(n: impl std::fmt::Display, longueur: usize, e: Etendue) -> Erreur {
    let erreur = Erreur::nouvelle(Genre::Acces, format!("aucun élément au rang {n}"), e);
    erreur.avec_aide(match longueur {
        0 => "la collection est vide".to_string(),
        1 => "il n'y a qu'un élément, au rang 0".to_string(),
        _ => format!("les rangs vont de 0 à {}", longueur - 1),
    })
}

pub(crate) fn cle(v: &Valeur, e: Etendue) -> Resultat<Cle> {
    Cle::depuis(v).ok_or_else(|| {
        let aide = match v {
            Valeur::Objet(o) if o.classe.membre("__eq__").is_some() => {
                "sa classe définit son égalité : prenez comme clé un de ses champs, ou un tuple de champs"
            }
            _ => "une clé est un texte, un nombre, un booléen ou un tuple de ces valeurs",
        };
        Erreur::nouvelle(
            Genre::Type,
            format!("{} ne peut pas servir de clé", v.article()),
            e,
        )
        .avec_aide(aide)
        .into()
    })
}

pub(crate) fn cle_absente(cle: &Valeur, e: Etendue) -> Erreur {
    let mut nom: String = cle.representation();
    if nom.chars().count() > 40 {
        nom = nom.chars().take(40).chain("...".chars()).collect();
    }
    Erreur::nouvelle(Genre::Acces, format!("la clé {nom} est absente"), e)
        .avec_aide("obtenir(clé, défaut) donne une valeur de remplacement")
}

fn rang_entier(v: &Valeur, longueur: usize, e: Etendue) -> Resultat<usize> {
    match v {
        Entier(n) => rang(*n, longueur).ok_or_else(|| hors_limites(*n, longueur, e).into()),
        Valeur::Grand(n) => {
            let n = crate::internes::extrait(&n.to_string());
            Err(hors_limites(n, longueur, e).into())
        }
        autre => Err(pas_un_rang(autre, e)),
    }
}

fn sans_element(v: &Valeur, e: Etendue) -> Box<Erreur> {
    Erreur::nouvelle(
        Genre::Type,
        format!("{} n'a pas d'éléments", v.article()),
        e,
    )
    .into()
}

pub(crate) fn trop_d_elements(e: Etendue) -> Erreur {
    Erreur::nouvelle(Genre::Limite, "la collection devient trop grande", e)
        .avec_aide(format!("la limite est de {ELEMENTS_MAX} éléments"))
}

/// Calcul où entre un nombre exact ; `None` si l'autre valeur n'est pas un
/// nombre. Un décimal binaire est refusé : il est presque toujours approché.
fn exacts(op: OpBinaire, a: &Valeur, b: &Valeur, e: Etendue) -> Option<Result<Valeur, Erreur>> {
    let lire = |v: &Valeur| match v {
        Entier(n) => Some(Ok(Exact::from(*n))),
        Valeur::Grand(n) => Some(n.exact().ok_or(Faute::TropGrand)),
        Valeur::Exact(x) => Some(Ok(**x)),
        _ => None,
    };
    let (x, y) = match (a, b) {
        (Valeur::Exact(_), Decimal(_)) | (Decimal(_), Valeur::Exact(_)) => {
            let message = format!("« {op} » ne mélange pas un exact et un décimal");
            return Some(Err(
                Erreur::nouvelle(Genre::Type, message, e).avec_aide(MELANGE)
            ));
        }
        (Valeur::Exact(_), _) | (_, Valeur::Exact(_)) => (lire(a)?, lire(b)?),
        _ => return None,
    };
    let (x, y) = match (x, y) {
        (Ok(x), Ok(y)) => (x, y),
        (Err(faute), _) | (_, Err(faute)) => return Some(Err(faute_exacte(faute, e))),
    };
    let calcul = match op {
        OpBinaire::Plus => x.plus(y),
        OpBinaire::Moins => x.moins(y),
        OpBinaire::Fois => x.fois(y),
        OpBinaire::Divise => x.divise(y),
        OpBinaire::DiviseEntier => x.quotient_et_reste(y).map(|r| r.0),
        OpBinaire::Reste => x.quotient_et_reste(y).map(|r| r.1),
        OpBinaire::Puissance => match y.entier().and_then(|n| u32::try_from(n).ok()) {
            Some(n) => x.puissance(n),
            None => {
                let message = "un nombre exact n'a qu'un exposant entier et positif";
                return Some(Err(Erreur::nouvelle(Genre::Calcul, message, e)));
            }
        },
        _ => return None,
    };
    Some(calcul.map(Valeur::exact).map_err(|f| faute_exacte(f, e)))
}

pub(crate) const MELANGE: &str =
    "un décimal est approché ; écrivez l'autre nombre entre guillemets : exact(\"0.1\")";

pub(crate) fn faute_exacte(faute: Faute, e: Etendue) -> Erreur {
    let (message, aide) = match faute {
        Faute::DivisionParZero => return division_par_zero(e),
        Faute::TropGrand => (
            "ce nombre exact est trop grand",
            "un nombre exact a au plus 38 chiffres",
        ),
        Faute::TropDeDecimales => (
            "ce nombre exact a trop de décimales",
            "il en garde au plus 28 ; arrondissez avant : arrondir(x, 2)",
        ),
        Faute::SansFin => (
            "cette division ne tombe pas juste",
            "dites comment l'arrondir : diviser(a, b, 2)",
        ),
    };
    Erreur::nouvelle(Genre::Calcul, message, e).avec_aide(aide)
}

/// `+` et `*` sur les textes, les listes et les tuples.
#[inline(never)]
fn collections(op: OpBinaire, a: Valeur, b: Valeur, e: Etendue) -> Result<Valeur, Erreur> {
    let reunir = |a: &[Valeur], b: &[Valeur]| {
        if a.len() + b.len() > ELEMENTS_MAX {
            return Err(trop_d_elements(e));
        }
        Ok([a, b].concat())
    };
    let repeter = |v: &[Valeur], n: i64| {
        let n = usize::try_from(n.max(0)).unwrap_or(usize::MAX);
        match v.len().checked_mul(n) {
            Some(taille) if taille <= ELEMENTS_MAX => {
                Ok(v.iter().cycle().take(taille).cloned().collect::<Vec<_>>())
            }
            _ => Err(trop_d_elements(e)),
        }
    };
    let (a, b) = match op {
        OpBinaire::Fois => (ramener(&a), ramener(&b)),
        _ => (a, b),
    };
    match (op, &a, &b) {
        (OpBinaire::EtBinaire, Booleen(a), Booleen(b)) => Ok(Booleen(a & b)),
        (OpBinaire::OuBinaire, Booleen(a), Booleen(b)) => Ok(Booleen(a | b)),
        (OpBinaire::OuExclusif, Booleen(a), Booleen(b)) => Ok(Booleen(a ^ b)),
        (OpBinaire::Plus, Texte(a), Texte(b)) => {
            if a.len() + b.len() > TEXTE_MAX {
                return Err(texte_trop_long(e));
            }
            Ok(Valeur::texte([a.as_str(), b.as_str()].concat()))
        }
        (OpBinaire::Fois, Texte(t), Entier(n)) | (OpBinaire::Fois, Entier(n), Texte(t)) => {
            let n = usize::try_from((*n).max(0)).unwrap_or(usize::MAX);
            match t.len().checked_mul(n) {
                Some(0) => Ok(Valeur::texte("")),
                Some(taille) if taille <= TEXTE_MAX => Ok(Valeur::texte(t.repeat(n))),
                _ => Err(texte_trop_long(e)),
            }
        }
        (OpBinaire::Plus, Valeur::Liste(a), Valeur::Liste(b)) => {
            reunir(&a.0.borrow(), &b.0.borrow()).map(Valeur::liste)
        }
        (OpBinaire::Plus, Valeur::Tuple(a), Valeur::Tuple(b)) => {
            reunir(&a.0, &b.0).map(Valeur::tuple)
        }
        (OpBinaire::Fois, Valeur::Liste(l), Entier(n))
        | (OpBinaire::Fois, Entier(n), Valeur::Liste(l)) => {
            repeter(&l.0.borrow(), *n).map(Valeur::liste)
        }
        (OpBinaire::Fois, Valeur::Tuple(t), Entier(n))
        | (OpBinaire::Fois, Entier(n), Valeur::Tuple(t)) => repeter(&t.0, *n).map(Valeur::tuple),
        _ => {
            let erreur = Erreur::nouvelle(
                Genre::Type,
                format!(
                    "« {op} » ne s'applique pas entre {} et {}",
                    a.article(),
                    b.article()
                ),
                e,
            );
            Err(match (op, &a, &b) {
                (OpBinaire::Plus, Texte(_), _) | (OpBinaire::Plus, _, Texte(_)) => erreur
                    .avec_aide("convertissez avec texte(...), ou séparez-les : afficher(a, b)"),
                (OpBinaire::Plus, Valeur::Liste(_), _) => {
                    erreur.avec_aide("pour ajouter un élément, écrivez liste.ajouter(valeur)")
                }
                _ => erreur,
            })
        }
    }
}

pub(crate) fn texte_trop_long(e: Etendue) -> Erreur {
    Erreur::nouvelle(Genre::Limite, "le texte produit est trop long", e)
        .avec_aide("la limite est de 16 Mio")
}

pub(crate) fn trop_grand(e: Etendue) -> Erreur {
    Erreur::nouvelle(Genre::Calcul, "le résultat est trop grand", e).avec_aide(grand::LIMITE)
}

/// Un grand entier en décimal, ou une erreur s'il n'en a pas la capacité.
pub(crate) fn approcher(n: &Grand, e: Etendue) -> Result<f64, Erreur> {
    n.decimal().ok_or_else(|| {
        let message = "cet entier est trop grand pour un calcul en décimal";
        Erreur::nouvelle(Genre::Calcul, message, e)
            .avec_aide("« // » et « % » donnent un résultat entier, sans passer par un décimal")
    })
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

fn sans_nombre(op: OpBinaire, e: Etendue) -> Erreur {
    Erreur::nouvelle(
        Genre::Type,
        format!("« {op} » ne s'applique pas à ces nombres"),
        e,
    )
}

fn division_par_zero(e: Etendue) -> Erreur {
    Erreur::nouvelle(Genre::Calcul, "division par zéro", e)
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
        EtBinaire => Some(a & b),
        OuBinaire => Some(a | b),
        OuExclusif => Some(a ^ b),
        DecalerGauche | DecalerDroite if b < 0 => return Err(decalage_negatif(e)),
        DecalerDroite => Some(a >> b.min(63)),
        DecalerGauche if a == 0 => Some(0),
        DecalerGauche => u32::try_from(b)
            .ok()
            .and_then(|n| 2_i64.checked_pow(n))
            .and_then(|n| a.checked_mul(n)),
        Matrices | Et | Ou | ADefaut => return Err(sans_nombre(op, e)),
    };
    match resultat {
        Some(n) => Ok(Entier(n)),
        None => grands(op, &a.into(), &b.into(), e),
    }
}

fn decalage_negatif(e: Etendue) -> Erreur {
    Erreur::nouvelle(Genre::Valeur, "un décalage est positif", e)
}

/// Calcul entre deux nombres dont l'un est un grand entier ; `None` si l'autre
/// valeur est exacte ou n'est pas un nombre.
fn avec_un_grand(
    op: OpBinaire,
    a: &Valeur,
    b: &Valeur,
    e: Etendue,
) -> Option<Result<Valeur, Erreur>> {
    Some(match (a, b) {
        (Valeur::Grand(a), Valeur::Grand(b)) => grands(op, a, b, e),
        (Valeur::Grand(a), Entier(b)) => grands(op, a, &(*b).into(), e),
        (Entier(a), Valeur::Grand(b)) => grands(op, &(*a).into(), b, e),
        (Valeur::Grand(a), Decimal(b)) => approcher(a, e).and_then(|a| decimaux(op, a, *b, e)),
        (Decimal(a), Valeur::Grand(b)) => approcher(b, e).and_then(|b| decimaux(op, *a, b, e)),
        _ => return None,
    })
}

/// Les mêmes calculs que [`entiers`], sans limite de 64 bits.
#[cold]
#[inline(never)]
fn grands(op: OpBinaire, a: &Grand, b: &Grand, e: Etendue) -> Result<Valeur, Erreur> {
    use OpBinaire::*;
    let calcul = match op {
        Plus => a.plus(b),
        Moins => a.moins(b),
        Fois => a.fois(b),
        Divise | DiviseEntier | Reste if b.est_zero() => return Err(division_par_zero(e)),
        Divise => {
            return a.rapport(b).map(Decimal).ok_or_else(|| {
                let message = "le résultat dépasse la capacité d'un décimal";
                Erreur::nouvelle(Genre::Calcul, message, e)
                    .avec_aide("« // » donne un quotient entier")
            })
        }
        DiviseEntier | Reste => match a.quotient_et_reste(b) {
            Some((quotient, _)) if op == DiviseEntier => Ok(quotient),
            Some((_, reste)) => Ok(reste),
            None => return Err(division_par_zero(e)),
        },
        Puissance if b.est_negatif() => {
            return decimaux(op, approcher(a, e)?, approcher(b, e)?, e);
        }
        Puissance => a.puissance(b),
        EtBinaire => Ok(a.bit_a_bit(b, |a, b| a & b)),
        OuBinaire => Ok(a.bit_a_bit(b, |a, b| a | b)),
        OuExclusif => Ok(a.bit_a_bit(b, |a, b| a ^ b)),
        DecalerGauche | DecalerDroite if b.est_negatif() => return Err(decalage_negatif(e)),
        DecalerGauche => a.a_gauche(b),
        DecalerDroite => Ok(a.a_droite(b)),
        Matrices | Et | Ou | ADefaut => return Err(sans_nombre(op, e)),
    };
    calcul.map(Grand::en_valeur).map_err(|_| trop_grand(e))
}

/// Diviser puis arrondir se trompe quand l'arrondi du quotient tombe juste :
/// `1 // 0.1` vaut 9, car 0.1 est un peu plus grand qu'un dixième.
fn division_entiere(a: f64, b: f64) -> f64 {
    let reste = a % b;
    let mut quotient = (a - reste) / b;
    if reste != 0.0 && (reste < 0.0) != (b < 0.0) {
        quotient -= 1.0;
    }
    if quotient == 0.0 {
        0.0_f64.copysign(a / b)
    } else {
        quotient.round()
    }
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
        DiviseEntier => division_entiere(a, b),
        Reste => {
            let r = a % b;
            if r != 0.0 && (r < 0.0) != (b < 0.0) {
                r + b
            } else {
                r
            }
        }
        Puissance => a.powf(b),
        _ => return Err(sans_nombre(op, e)),
    };
    decimal(resultat, e)
}

#[cfg(test)]
mod tests {
    #[test]
    fn les_entiers_s_ecrivent_comme_rust_les_ecrit() {
        for n in [0, 7, -7, 10, 99, 100, -1_234_567, i64::MAX, i64::MIN] {
            let mut obtenu = String::from("n=");
            super::ecrire_entier(&mut obtenu, n);
            assert_eq!(obtenu, format!("n={n}"));
        }
    }
}
