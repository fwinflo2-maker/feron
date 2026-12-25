//! Exécute la forme intermédiaire produite par [`crate::code`].
//!
//! Chaque opération a un chemin court pour les cas courants (deux entiers, une
//! liste et un rang) et laisse le reste aux fonctions de l'évaluateur : les
//! règles du langage ne sont écrites qu'une fois.

use crate::ast::{Definition, Instruction, Noeud, OpBinaire, OpComparaison, Sorte};
use crate::code::{Code, Lieu, Op};
use crate::erreurs::Etendue;
use crate::eval::{
    appels_sans_fin, sommet, trop_ou_trop_peu, Donnees, Evaluateur, Flux, Parcours, PLACE_APPEL,
    PLACE_MAX,
};
use crate::modele::Modele;
use crate::monde::Module;
use crate::objets::formule_fixe;
use crate::ramasseur::relie;
use crate::valeurs::Valeur::{self, Booleen, Decimal, Entier, Rien};
use crate::valeurs::{Fonction, Resultat};
use std::rc::Rc;

/// Une collection en cours de parcours.
enum Etape {
    /// Prochain entier, pas, nombre d'entiers qui restent.
    Entiers(i64, i64, usize),
    Autre(Parcours),
}

/// Le résultat d'une fonction, en route vers l'appelant. Un entier voyage à
/// part : le copier de place en place coûterait plus que le calculer.
enum Rendue {
    Rien,
    Entier(Lieu, i64),
    Autre(Lieu, Valeur),
}

/// Ce qu'il faut remettre à l'appelant au retour d'une fonction.
struct Cadre {
    /// La fonction qui appelle ; `None` pour le code de départ.
    appelant: Option<Rc<Fonction>>,
    /// Opération suivante de l'appelant, et endroit de l'appel dans son code.
    i: u32,
    e: u32,
    /// Où l'appelant attend le résultat.
    vers: Lieu,
    base: u32,
    haut: u32,
    /// Fin des places de la fonction appelée.
    fin: u32,
    /// Nombre de boucles en cours chez l'appelant.
    boucles: u32,
    /// Vrai si la fonction appelée vient d'un autre module ou d'une autre
    /// classe que l'appelant.
    ailleurs: bool,
}

/// Module et règles de classe du code de départ.
type Depart = (Rc<Module>, Option<Rc<Modele>>);

/// Ce que devient l'évaluateur en entrant dans une fonction.
struct Entree {
    /// Début des variables de l'appelant.
    base: usize,
    haut: usize,
    fin: usize,
    ailleurs: bool,
}

/// Le code de la fonction en cours, ou celui du départ.
#[inline]
fn code_de<'a>(active: &'a Option<Rc<Fonction>>, depart: &'a Code) -> &'a Code {
    let corps = |f: &'a Rc<Fonction>| f.definition.code.corps(&f.definition);
    active.as_ref().and_then(corps).unwrap_or(depart)
}

/// Le résultat d'un calcul sur deux entiers. `None` laisse les cas rares, dont
/// les erreurs, au chemin général.
#[inline(always)]
fn calcul(op: OpBinaire, a: i64, b: i64) -> Option<i64> {
    match op {
        OpBinaire::Plus => a.checked_add(b),
        OpBinaire::Moins => a.checked_sub(b),
        OpBinaire::Fois => a.checked_mul(b),
        OpBinaire::Reste if b > 0 => Some(a.rem_euclid(b)),
        OpBinaire::DiviseEntier if b > 0 => Some(a.div_euclid(b)),
        _ => None,
    }
}

/// Le même calcul quand un des nombres est à virgule. Une division par zéro ou
/// un résultat infini sont des erreurs, que le chemin général explique.
#[inline(always)]
fn calcul_decimal(op: OpBinaire, a: f64, b: f64) -> Option<f64> {
    let resultat = match op {
        OpBinaire::Plus => a + b,
        OpBinaire::Moins => a - b,
        OpBinaire::Fois => a * b,
        OpBinaire::Divise => a / b,
        _ => return None,
    };
    resultat.is_finite().then_some(resultat)
}

/// Compare deux nombres. `None` pour `dans`, qui échoue sur un nombre.
#[inline(always)]
fn ordre<T: PartialOrd>(op: OpComparaison, a: T, b: T) -> Option<bool> {
    // Un bit pour « plus petit », un pour « égal », un pour « plus grand » :
    // il n'y a pas d'aiguillage à prévoir.
    let acceptes = match op {
        OpComparaison::Egal => 0b010,
        OpComparaison::Different => 0b101,
        OpComparaison::Inferieur => 0b001,
        OpComparaison::InferieurEgal => 0b011,
        OpComparaison::Superieur => 0b100,
        OpComparaison::SuperieurEgal => 0b110,
        OpComparaison::Dans => 0,
    };
    let bit = 1 << (u8::from(a >= b) + u8::from(a > b));
    (acceptes != 0).then_some(acceptes & bit != 0)
}

impl Evaluateur {
    /// Le suivi de `pourquoi` et le débogueur ont besoin de l'arbre.
    #[inline]
    fn machine_permise(&self) -> bool {
        self.suivi.is_none()
    }

    /// Exécute le corps d'une fonction.
    #[inline]
    pub(crate) fn corps(&mut self, d: &Definition) -> Resultat<Flux> {
        if self.machine_permise() && d.sorte != Sorte::Classe {
            if let Some(code) = d.code.corps(d) {
                return self.executer_code(code);
            }
        }
        self.bloc(&d.corps)
    }

    /// Exécute une boucle, si elle se traduit.
    #[inline]
    pub(crate) fn boucle(&mut self, i: &Instruction) -> Option<Resultat<Flux>> {
        if !self.machine_permise() {
            return None;
        }
        let code = i.code.boucle(i)?;
        let haut = self.locales.len();
        let resultat = self.executer_code(code);
        self.locales.truncate(haut);
        Some(resultat)
    }

    /// L'entier qui se trouve à cet endroit, si c'en est un.
    #[inline(always)]
    fn entier(&self, haut: usize, lieu: Lieu) -> Option<i64> {
        let valeur = match lieu {
            Lieu::Entier(n) => return Some(i64::from(n)),
            Lieu::Locale(rang, _) => self.locales.get(self.base + usize::from(rang)),
            Lieu::Temporaire(rang) => self.locales.get(haut + usize::from(rang)),
            Lieu::Globale(rang, _) => {
                return match self.module.globales.borrow().valeurs.get(usize::from(rang)) {
                    Some(Some(Entier(n))) => Some(*n),
                    _ => None,
                }
            }
            Lieu::Constante(_) | Lieu::NullePart => return None,
        };
        match valeur {
            Some(Some(Entier(n))) => Some(*n),
            _ => None,
        }
    }

    /// Regarde une valeur sur place. `None` si la variable n'en a pas ou si
    /// c'est une formule.
    #[inline(always)]
    fn regarder<T>(
        &self,
        code: &Code,
        haut: usize,
        lieu: Lieu,
        voir: impl FnOnce(&Valeur) -> Option<T>,
    ) -> Option<T> {
        match lieu {
            Lieu::Locale(rang, _) => voir(self.locales[self.base + usize::from(rang)].as_ref()?),
            Lieu::Temporaire(rang) => voir(self.locales[haut + usize::from(rang)].as_ref()?),
            Lieu::Globale(rang, _) => {
                let globales = self.module.globales.borrow();
                voir(globales.valeurs[usize::from(rang)].as_ref()?)
            }
            Lieu::Constante(rang) => voir(&code.constantes[usize::from(rang)]),
            Lieu::Entier(n) => voir(&Entier(i64::from(n))),
            Lieu::NullePart => None,
        }
    }

    /// Deux nombres dont l'un au moins est à virgule.
    #[inline(always)]
    fn decimaux(&self, code: &Code, haut: usize, a: Lieu, b: Lieu) -> Option<(f64, f64)> {
        let nombre = |v: &Valeur| match v {
            Decimal(d) if !d.is_nan() => Some((*d, true)),
            // Au-delà, un entier n'a pas toujours d'équivalent exact.
            Entier(n) if n.unsigned_abs() < 1 << 53 => Some((*n as f64, false)),
            _ => None,
        };
        let (a, premier) = self.regarder(code, haut, a, nombre)?;
        let (b, second) = self.regarder(code, haut, b, nombre)?;
        (premier || second).then_some((a, b))
    }

    /// La valeur qui se trouve à cet endroit ; une place de travail se vide.
    #[inline]
    fn valeur(&mut self, code: &Code, haut: usize, lieu: Lieu) -> Resultat<Valeur> {
        let (valeur, noeud) = match lieu {
            Lieu::Temporaire(rang) => {
                let valeur = self.locales[haut + usize::from(rang)].take();
                return Ok(valeur.unwrap_or(Rien));
            }
            Lieu::Entier(n) => return Ok(Entier(i64::from(n))),
            Lieu::Constante(rang) => return Ok(code.constantes[usize::from(rang)].clone()),
            Lieu::NullePart => return Ok(Rien),
            Lieu::Locale(rang, noeud) => {
                (self.locales[self.base + usize::from(rang)].clone(), noeud)
            }
            Lieu::Globale(rang, noeud) => {
                let globales = self.module.globales.borrow();
                (globales.valeurs[usize::from(rang)].clone(), noeud)
            }
        };
        match valeur {
            Some(valeur) if !matches!(valeur, Valeur::Formule(_)) => Ok(valeur),
            // Une formule se calcule, une variable vide est une erreur.
            _ => self.evaluer(&code.noeuds[usize::from(noeud)]),
        }
    }

    /// Range un résultat.
    #[inline(always)]
    fn poser(&mut self, code: &Code, haut: usize, lieu: Lieu, valeur: Valeur) -> Resultat<()> {
        // L'ancienne valeur est libérée une fois la place rendue : sa
        // disparition peut exécuter du code Python.
        let ancienne = match lieu {
            Lieu::Locale(rang, _) => self.locales[self.base + usize::from(rang)].replace(valeur),
            Lieu::Temporaire(rang) => {
                self.locales[haut + usize::from(rang)] = Some(valeur);
                return Ok(());
            }
            Lieu::Globale(rang, _) => {
                self.module.globales.borrow_mut().valeurs[usize::from(rang)].replace(valeur)
            }
            Lieu::NullePart | Lieu::Entier(_) | Lieu::Constante(_) => return Ok(()),
        };
        if let Some(Valeur::Formule(_)) = &ancienne {
            return self.refuser_formule(code, lieu, ancienne);
        }
        Ok(())
    }

    /// Range un entier. Remplacer un entier par un autre ne libère rien.
    #[inline(always)]
    fn poser_entier(&mut self, code: &Code, haut: usize, lieu: Lieu, n: i64) -> Resultat<()> {
        let place = match lieu {
            Lieu::Locale(rang, _) => self.locales.get_mut(self.base + usize::from(rang)),
            Lieu::Temporaire(rang) => self.locales.get_mut(haut + usize::from(rang)),
            Lieu::Globale(rang, _) => {
                let mut globales = self.module.globales.borrow_mut();
                if let Some(Some(Entier(place))) = globales.valeurs.get_mut(usize::from(rang)) {
                    *place = n;
                    return Ok(());
                }
                None
            }
            _ => None,
        };
        match place {
            Some(Some(Entier(place))) => {
                *place = n;
                Ok(())
            }
            Some(place @ None) => {
                *place = Some(Entier(n));
                Ok(())
            }
            _ => self.poser(code, haut, lieu, Entier(n)),
        }
    }

    /// Remet une formule `toujours` à sa place, et refuse le changement.
    #[cold]
    #[inline(never)]
    fn refuser_formule(
        &mut self,
        code: &Code,
        lieu: Lieu,
        formule: Option<Valeur>,
    ) -> Resultat<()> {
        let (Lieu::Locale(_, rang) | Lieu::Globale(_, rang)) = lieu else {
            return Ok(());
        };
        let noeud = &code.noeuds[usize::from(rang)];
        let Noeud::Nom(variable) = &noeud.noeud else {
            return Ok(());
        };
        self.remettre(variable, formule);
        Err(formule_fixe(&variable.nom, noeud.etendue))
    }

    /// La valeur d'une variable que `x += 1` va changer.
    fn prendre(&mut self, code: &Code, haut: usize, lieu: Lieu) -> Resultat<Valeur> {
        if let Lieu::Locale(_, rang) | Lieu::Globale(_, rang) = lieu {
            let noeud = &code.noeuds[usize::from(rang)];
            if let Noeud::Nom(variable) = &noeud.noeud {
                let valeur = self.lire(variable, noeud.etendue)?;
                if matches!(valeur, Valeur::Formule(_)) {
                    return Err(formule_fixe(&variable.nom, noeud.etendue));
                }
                return Ok(valeur);
            }
        }
        self.valeur(code, haut, lieu)
    }

    /// `liste[rang]` quand les deux sont ordinaires.
    #[inline(always)]
    fn element_court(&self, code: &Code, haut: usize, objet: Lieu, rang: Lieu) -> Option<Valeur> {
        let rang = usize::try_from(self.entier(haut, rang)?).ok()?;
        self.regarder(code, haut, objet, |objet| match objet {
            Valeur::Liste(l) if l.1.get().is_none() => l.0.borrow().get(rang).cloned(),
            Valeur::Tuple(t) => t.0.get(rang).cloned(),
            _ => None,
        })
    }

    /// Vide une place de travail lue sur place.
    #[inline(always)]
    fn liberer(&mut self, haut: usize, lieu: Lieu) {
        if let Lieu::Temporaire(rang) = lieu {
            self.locales[haut + usize::from(rang)] = None;
        }
    }

    /// `liste[rang] = valeur` quand rien n'est à surveiller. Rend faux sans
    /// avoir rien fait pour les autres cas.
    #[inline(always)]
    fn changer_court(
        &mut self,
        code: &Code,
        haut: usize,
        valeur: Lieu,
        objet: Lieu,
        rang: Lieu,
    ) -> bool {
        if self.monde.niveau.get() != 0 {
            return false;
        }
        let Some(rang) = self
            .entier(haut, rang)
            .and_then(|n| usize::try_from(n).ok())
        else {
            return false;
        };
        let simple = |v: &Valeur| match v {
            Valeur::Formule(_) => None,
            v if relie(v) => None,
            v => Some(v.clone()),
        };
        let Some(neuve) = self.regarder(code, haut, valeur, simple) else {
            return false;
        };
        let ancienne = self.regarder(code, haut, objet, |objet| match objet {
            Valeur::Liste(l) if l.1.get().is_none() => {
                let mut l = l.0.borrow_mut();
                Some(std::mem::replace(l.get_mut(rang)?, neuve))
            }
            _ => None,
        });
        if ancienne.is_none() {
            return false;
        }
        drop(ancienne);
        self.liberer(haut, valeur);
        self.liberer(haut, objet);
        true
    }

    /// Un calcul qui n'est pas une simple affaire d'entiers.
    #[inline(never)]
    fn binaire_general(
        &mut self,
        code: &Code,
        haut: usize,
        op: OpBinaire,
        (a, b, vers, e): (Lieu, Lieu, Lieu, u32),
    ) -> Resultat<()> {
        let a = self.valeur(code, haut, a)?;
        let b = self.valeur(code, haut, b)?;
        let valeur = self.binaire(op, a, b, code.endroits[e as usize])?;
        self.poser(code, haut, vers, valeur)
    }

    fn est_vraie(&mut self, valeur: &Valeur, e: Etendue) -> Resultat<bool> {
        match valeur.est_vrai() {
            Some(vraie) => Ok(vraie),
            None => self.vrai(valeur, e),
        }
    }

    /// Exécute un code. Les places de travail restent au-dessus des variables :
    /// l'appelant les retire.
    pub(crate) fn executer_code(&mut self, depart: &Code) -> Resultat<Flux> {
        let origine = (self.module.clone(), self.modele.clone());
        let (mut active, mut pile) = (None, Vec::new());
        let resultat = self.derouler(depart, &origine, &mut active, &mut pile);
        resultat.map_err(|mut erreur| {
            // Chaque fonction en cours rend sa place et laisse sa trace.
            while let (Some(finie), Some(cadre)) = (active.take(), pile.pop()) {
                let ligne = code_de(&cadre.appelant, depart).endroits[cadre.e as usize].ligne;
                let d = &finie.definition;
                erreur.traverser(&d.nom, &d.source, ligne);
                active = self.revenir(&finie, cadre, &origine);
            }
            erreur
        })
    }

    /// Le code d'une fonction que la machine peut exécuter elle-même. `None`
    /// si elle demande un soin que seul l'évaluateur a : variables partagées,
    /// types à vérifier, temps à mesurer, pile presque pleine.
    #[inline]
    fn admettre<'a>(&self, fonction: &'a Fonction, sommet: usize) -> Option<&'a Code> {
        let d = &*fonction.definition;
        let code = d.code.corps(d).filter(|code| code.leger)?;
        let particulier = self.monde.profil.is_some()
            || d.signature
                .as_ref()
                .is_some_and(|s| self.monde.types || s.exacts)
            || self.plancher != 0 && sommet < self.plancher + d.hauteur * (crate::PILE / PLACE_MAX);
        (!particulier).then_some(code)
    }

    /// Commence l'exécution d'une fonction admise, comme
    /// [`Evaluateur::executer_fonction`]. Ses variables commencent là où ses
    /// arguments ont été calculés : les places de travail qui suivent ne
    /// servent plus à l'appelant.
    #[inline]
    fn descendre(
        &mut self,
        fonction: &Fonction,
        code: &Code,
        places: std::ops::Range<usize>,
        endroit: Etendue,
    ) -> Resultat<Entree> {
        self.tour(endroit)?;
        if self.place + code.place > PLACE_MAX {
            return Err(appels_sans_fin(&fonction.definition, endroit));
        }
        self.place += code.place;
        let base = places.start;
        let haut = base + code.locales;
        let fin = haut + code.temporaires;
        for variable in places.end..haut {
            match self.locales.get_mut(variable) {
                Some(place) => *place = None,
                None => break,
            }
        }
        if self.locales.len() < fin {
            self.locales.resize_with(fin, || None);
        }
        let meme_modele = match (&self.modele, &fonction.modele) {
            (None, None) => true,
            (Some(a), Some(b)) => Rc::ptr_eq(a, b),
            _ => false,
        };
        let ailleurs = !meme_modele || !Rc::ptr_eq(&self.module, &fonction.module);
        if ailleurs {
            self.module = fonction.module.clone();
            self.modele = fonction.modele.clone();
        }
        let base = std::mem::replace(&mut self.base, base);
        Ok(Entree {
            base,
            haut,
            fin,
            ailleurs,
        })
    }

    /// Rend à l'appelant ses variables et ses droits, et le désigne.
    #[inline]
    fn revenir(&mut self, finie: &Fonction, cadre: Cadre, depart: &Depart) -> Option<Rc<Fonction>> {
        self.place -= finie.definition.hauteur + PLACE_APPEL;
        let base = std::mem::replace(&mut self.base, cadre.base as usize);
        if cadre.ailleurs {
            let (module, modele) = match &cadre.appelant {
                Some(f) => (&f.module, &f.modele),
                None => (&depart.0, &depart.1),
            };
            self.module = module.clone();
            self.modele = modele.clone();
        }
        // Un entier n'a rien à libérer : il reste là, et l'appel suivant écrit
        // par-dessus.
        for place in &mut self.locales[base..cadre.fin as usize] {
            if !matches!(place, None | Some(Entier(_))) {
                *place = None;
            }
        }
        cadre.appelant
    }

    /// Exécute les opérations. `active` est la fonction en cours et `pile`
    /// celles qui l'attendent : en cas d'erreur, l'appelant les y retrouve.
    fn derouler(
        &mut self,
        depart: &Code,
        origine: &Depart,
        active: &mut Option<Rc<Fonction>>,
        pile: &mut Vec<Cadre>,
    ) -> Resultat<Flux> {
        let mut haut = self.locales.len();
        self.locales.resize_with(haut + depart.temporaires, || None);
        let mut boucles: Vec<Etape> = Vec::new();
        let mut rendue = Rendue::Rien;
        let mut i = 0;
        // Les appels de la machine n'emploient pas la pile du système : son
        // sommet ne bouge pas d'ici.
        let sommet = sommet();
        // Un tour de cette boucle pour chaque fonction où l'on entre, et pour
        // chacune où l'on revient.
        'fonction: loop {
            let code = code_de(active, depart);
            match std::mem::replace(&mut rendue, Rendue::Rien) {
                Rendue::Rien => {}
                Rendue::Entier(vers, n) => self.poser_entier(code, haut, vers, n)?,
                Rendue::Autre(vers, valeur) => self.poser(code, haut, vers, valeur)?,
            }
            let endroit = |e: u32| code.endroits[e as usize];
            let flux = loop {
                let op = &code.ops[i];
                i += 1;
                match *op {
                    Op::Copier { a, vers } => {
                        if let Some(n) = self.entier(haut, a) {
                            self.poser_entier(code, haut, vers, n)?;
                            continue;
                        }
                        let valeur = self.valeur(code, haut, a)?;
                        self.poser(code, haut, vers, valeur)?;
                    }
                    Op::Binaire { op, a, b, vers, e } => {
                        if let (Some(x), Some(y)) = (self.entier(haut, a), self.entier(haut, b)) {
                            if let Some(n) = calcul(op, x, y) {
                                self.poser_entier(code, haut, vers, n)?;
                                continue;
                            }
                        }
                        if let Some((x, y)) = self.decimaux(code, haut, a, b) {
                            if let Some(d) = calcul_decimal(op, x, y) {
                                self.poser(code, haut, vers, Decimal(d))?;
                                continue;
                            }
                        }
                        self.binaire_general(code, haut, op, (a, b, vers, e))?;
                    }
                    Op::EnPlace { op, a, b, vers, e } => {
                        if let (Some(x), Some(y)) = (self.entier(haut, a), self.entier(haut, b)) {
                            if let Some(n) = calcul(op, x, y) {
                                self.poser_entier(code, haut, vers, n)?;
                                continue;
                            }
                        }
                        if let Some((x, y)) = self.decimaux(code, haut, a, b) {
                            if let Some(d) = calcul_decimal(op, x, y) {
                                self.poser(code, haut, vers, Decimal(d))?;
                                continue;
                            }
                        }
                        let a = self.prendre(code, haut, a)?;
                        let b = self.valeur(code, haut, b)?;
                        let valeur = self.binaire_en_place(op, a, b, endroit(e))?;
                        self.poser(code, haut, vers, valeur)?;
                    }
                    Op::Prendre { a, vers } => {
                        let valeur = self.prendre(code, haut, a)?;
                        self.poser(code, haut, vers, valeur)?;
                    }
                    Op::Unaire { op, a, vers, e } => {
                        let a = self.valeur(code, haut, a)?;
                        let valeur = self.unaire(op, a, endroit(e))?;
                        self.poser(code, haut, vers, valeur)?;
                    }
                    Op::Comparer { op, a, b, vers, e } => {
                        let entiers = (self.entier(haut, a), self.entier(haut, b));
                        if let (Some(x), Some(y)) = entiers {
                            if let Some(vrai) = ordre(op, x, y) {
                                self.poser(code, haut, vers, Booleen(vrai))?;
                                continue;
                            }
                        }
                        if let Some((x, y)) = self.decimaux(code, haut, a, b) {
                            if let Some(vrai) = ordre(op, x, y) {
                                self.poser(code, haut, vers, Booleen(vrai))?;
                                continue;
                            }
                        }
                        let a = self.valeur(code, haut, a)?;
                        let b = self.valeur(code, haut, b)?;
                        let valeur = self.comparer(op, &a, &b, endroit(e))?;
                        self.poser(code, haut, vers, valeur)?;
                    }
                    Op::SiCompare { op, a, b, e, sinon } => {
                        let entiers = (self.entier(haut, a), self.entier(haut, b));
                        if let (Some(x), Some(y)) = entiers {
                            if let Some(vrai) = ordre(op, x, y) {
                                if !vrai {
                                    i = sinon as usize;
                                }
                                continue;
                            }
                        }
                        if let Some((x, y)) = self.decimaux(code, haut, a, b) {
                            if let Some(vrai) = ordre(op, x, y) {
                                if !vrai {
                                    i = sinon as usize;
                                }
                                continue;
                            }
                        }
                        let a = self.valeur(code, haut, a)?;
                        let b = self.valeur(code, haut, b)?;
                        let valeur = self.comparer(op, &a, &b, endroit(e))?;
                        if !self.est_vraie(&valeur, endroit(e + 1))? {
                            i = sinon as usize;
                        }
                    }
                    Op::SiVrai { a, e, sinon } => {
                        let valeur = self.valeur(code, haut, a)?;
                        if !self.est_vraie(&valeur, endroit(e))? {
                            i = sinon as usize;
                        }
                    }
                    Op::Garder {
                        a,
                        attendu,
                        e,
                        cible,
                    } => {
                        let place = haut + usize::from(a);
                        let vraie = match self.locales[place].as_ref().and_then(Valeur::est_vrai) {
                            Some(vraie) => vraie,
                            None => {
                                let valeur = self.locales[place].clone().unwrap_or(Rien);
                                self.vrai(&valeur, endroit(e))?
                            }
                        };
                        if vraie == attendu {
                            i = cible as usize;
                        }
                    }
                    Op::Aller(cible) => i = cible as usize,
                    Op::Tour(e) => self.un_tour(code, e)?,
                    Op::Element {
                        objet,
                        rang,
                        vers,
                        e,
                    } => {
                        if let Some(valeur) = self.element_court(code, haut, objet, rang) {
                            self.liberer(haut, objet);
                            self.poser(code, haut, vers, valeur)?;
                            continue;
                        }
                        let objet = self.valeur(code, haut, objet)?;
                        let rang = self.valeur(code, haut, rang)?;
                        let valeur = self.element(&objet, &rang, endroit(e))?;
                        self.poser(code, haut, vers, valeur)?;
                    }
                    Op::ChangerElement {
                        valeur,
                        objet,
                        rang,
                        e,
                    } => {
                        if self.changer_court(code, haut, valeur, objet, rang) {
                            continue;
                        }
                        let valeur = self.valeur(code, haut, valeur)?;
                        let objet = self.valeur(code, haut, objet)?;
                        let rang = self.valeur(code, haut, rang)?;
                        self.changer_element(&objet, &rang, valeur, endroit(e))?;
                    }
                    Op::Attribut {
                        objet,
                        nom,
                        vers,
                        e,
                    } => {
                        let nom = &code.noms[usize::from(nom)].0;
                        // Un attribut ordinaire, dans une classe sans règles.
                        let connue = self.regarder(code, haut, objet, |objet| match objet {
                            Valeur::Objet(o)
                                if o.classe.modele.is_none() && o.ailleurs.get().is_none() =>
                            {
                                o.attributs.borrow().obtenir(nom).cloned()
                            }
                            _ => None,
                        });
                        if let Some(valeur) = connue {
                            self.liberer(haut, objet);
                            self.poser(code, haut, vers, valeur)?;
                            continue;
                        }
                        let objet = self.valeur(code, haut, objet)?;
                        let valeur = self.attribut(&objet, nom, endroit(e))?;
                        self.poser(code, haut, vers, valeur)?;
                    }
                    Op::Preparer {
                        f,
                        place,
                        nombre,
                        e,
                    } => {
                        let connue = self.regarder(code, haut, f, |f| match f {
                            Valeur::Fonction(f) => Some(f.clone()),
                            _ => None,
                        });
                        let f = match connue {
                            Some(f) => {
                                let d = &f.definition;
                                let nombre = usize::from(nombre);
                                if d.simple
                                    && d.sorte == Sorte::Fonction
                                    && d.parametres.len() != nombre
                                {
                                    return Err(trop_ou_trop_peu(&f, nombre, endroit(e)));
                                }
                                Valeur::Fonction(f)
                            }
                            None => self.valeur(code, haut, f)?,
                        };
                        self.locales[haut + usize::from(place)] = Some(f);
                    }
                    Op::Appeler {
                        place,
                        nombre,
                        vers,
                        e,
                    } => {
                        let place = haut + usize::from(place);
                        let fin = place + 1 + usize::from(nombre);
                        let f = self.locales[place].take().unwrap_or(Rien);
                        let valeur = match f {
                            Valeur::Fonction(f)
                                if f.definition.simple && f.definition.sorte == Sorte::Fonction =>
                            {
                                let places = place + 1..fin;
                                if let Some(corps) = self.admettre(&f, sommet) {
                                    let endroit = endroit(e);
                                    let entree = self.descendre(&f, corps, places, endroit)?;
                                    // Une place est bornée par `PLACE_MAX`, bien en
                                    // dessous de `u32`.
                                    pile.push(Cadre {
                                        appelant: active.replace(f),
                                        i: i as u32,
                                        e,
                                        vers,
                                        base: entree.base as u32,
                                        haut: haut as u32,
                                        fin: entree.fin as u32,
                                        boucles: boucles.len() as u32,
                                        ailleurs: entree.ailleurs,
                                    });
                                    haut = entree.haut;
                                    i = 0;
                                    continue 'fonction;
                                }
                                // Les arguments passent là où la fonction lira ses
                                // paramètres.
                                let base = self.locales.len();
                                for rang in places {
                                    let argument = self.locales[rang].take();
                                    self.locales.push(argument);
                                }
                                self.executer_fonction(&f, base, endroit(e))?
                            }
                            f => {
                                // Une place de plus : l'objet d'une méthode vient
                                // devant.
                                let mut positions = Vec::with_capacity(usize::from(nombre) + 1);
                                positions.extend(
                                    self.locales[place + 1..fin]
                                        .iter_mut()
                                        .filter_map(Option::take),
                                );
                                self.appeler(&f, Donnees::simples(positions), endroit(e))?
                            }
                        };
                        self.poser(code, haut, vers, valeur)?;
                    }
                    Op::AppelerMethode {
                        place,
                        nombre,
                        nom,
                        vers,
                        e,
                    } => {
                        let place = haut + usize::from(place);
                        let (nom, methode) = &code.noms[usize::from(nom)];
                        let fin = place + 1 + usize::from(nombre);
                        let trouvee = match &self.locales[place] {
                            Some(objet @ Valeur::Objet(_)) => {
                                self.fonction_simple(objet, nom, endroit(e))?
                            }
                            _ => None,
                        };
                        if let Some(f) = trouvee {
                            let admise = self.admettre(&f, sommet);
                            if let Some(corps) =
                                admise.filter(|_| f.definition.parametres.len() == fin - place)
                            {
                                let endroit = endroit(e);
                                let entree = self.descendre(&f, corps, place..fin, endroit)?;
                                // Une place est bornée par `PLACE_MAX`, bien en
                                // dessous de `u32`.
                                pile.push(Cadre {
                                    appelant: active.replace(f),
                                    i: i as u32,
                                    e,
                                    vers,
                                    base: entree.base as u32,
                                    haut: haut as u32,
                                    fin: entree.fin as u32,
                                    boucles: boucles.len() as u32,
                                    ailleurs: entree.ailleurs,
                                });
                                haut = entree.haut;
                                i = 0;
                                continue 'fonction;
                            }
                        }
                        let valeur = self.methode_placee(place..fin, nom, *methode, endroit(e))?;
                        self.poser(code, haut, vers, valeur)?;
                    }
                    Op::Assembler {
                        place,
                        nombre,
                        tuple,
                        vers,
                    } => {
                        let place = haut + usize::from(place);
                        let mut valeurs = Vec::with_capacity(usize::from(nombre));
                        valeurs.extend(
                            self.locales[place..place + usize::from(nombre)]
                                .iter_mut()
                                .filter_map(Option::take),
                        );
                        let valeur = if tuple {
                            Valeur::tuple(valeurs)
                        } else {
                            Valeur::liste(valeurs)
                        };
                        self.poser(code, haut, vers, valeur)?;
                    }
                    Op::Parcourir { a, e } => {
                        let valeur = self.valeur(code, haut, a)?;
                        boucles.push(match self.parcours(valeur, "pour", endroit(e))? {
                            Parcours::Intervalle(i, _, reste) => {
                                Etape::Entiers(i.debut, i.pas, reste)
                            }
                            autre => Etape::Autre(autre),
                        });
                    }
                    Op::Suivant { vers, e, fin } => {
                        let element = match boucles.last_mut() {
                            Some(Etape::Entiers(n, pas, reste)) if *reste > 0 => {
                                let element = *n;
                                *n = n.wrapping_add(*pas);
                                *reste -= 1;
                                self.un_tour(code, e + 1)?;
                                self.poser_entier(code, haut, vers, element)?;
                                continue;
                            }
                            Some(Etape::Autre(parcours)) => parcours.suivant(endroit(e))?,
                            _ => None,
                        };
                        let Some(element) = element else {
                            boucles.pop();
                            i = fin as usize;
                            continue;
                        };
                        self.un_tour(code, e + 1)?;
                        self.poser(code, haut, vers, element)?;
                    }
                    Op::Quitter => drop(boucles.pop()),
                    Op::Recolter { a, e } => {
                        let valeur = self.valeur(code, haut, a)?;
                        self.recolter_valeur(valeur, endroit(e))?;
                    }
                    Op::Affecter { cible, a, e } => {
                        let valeur = self.valeur(code, haut, a)?;
                        self.affecter(&code.cibles[usize::from(cible)], valeur, endroit(e))?;
                    }
                    Op::Retourner(a) => {
                        if let Some(n) = self.entier(haut, a) {
                            let (Some(cadre), Some(finie)) = (pile.pop(), active.take()) else {
                                return Ok(Flux::Retour(Entier(n)));
                            };
                            rendue = Rendue::Entier(cadre.vers, n);
                            i = cadre.i as usize;
                            haut = cadre.haut as usize;
                            if boucles.len() > cadre.boucles as usize {
                                boucles.truncate(cadre.boucles as usize);
                            }
                            *active = self.revenir(&finie, cadre, origine);
                            continue 'fonction;
                        }
                        break Flux::Retour(self.valeur(code, haut, a)?);
                    }
                    Op::Evaluer { noeud, vers } => {
                        let valeur = self.evaluer(&code.noeuds[usize::from(noeud)])?;
                        self.poser(code, haut, vers, valeur)?;
                    }
                    Op::Executer {
                        instruction,
                        arreter,
                        continuer,
                    } => match self.instruction(&code.instructions[usize::from(instruction)])? {
                        Flux::Suite => {}
                        Flux::Arreter => i = arreter as usize,
                        Flux::Continuer => i = continuer as usize,
                        retour => break retour,
                    },
                    Op::Fin => break Flux::Suite,
                }
            };
            let (Some(cadre), Some(finie)) = (pile.pop(), active.take()) else {
                return Ok(flux);
            };
            let valeur = match flux {
                Flux::Retour(valeur) => valeur,
                _ => Rien,
            };
            rendue = Rendue::Autre(cadre.vers, valeur);
            i = cadre.i as usize;
            haut = cadre.haut as usize;
            boucles.truncate(cadre.boucles as usize);
            *active = self.revenir(&finie, cadre, origine);
        }
    }

    /// Comme [`Evaluateur::tour`], sans chercher l'endroit quand il ne sert pas.
    #[inline(always)]
    fn un_tour(&mut self, code: &Code, e: u32) -> Resultat<()> {
        let reste = self.monde.tours.get();
        if reste & 1023 == 0 {
            return self.tour(code.endroits[e as usize]);
        }
        self.monde.tours.set(reste - 1);
        Ok(())
    }
}
