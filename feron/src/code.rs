//! Forme intermédiaire : une fonction ou une boucle traduite en une suite
//! d'opérations simples, que [`crate::machine`] exécute.
//!
//! La traduction ne remplace pas l'arbre. Les deux partagent les mêmes
//! variables, et ce que ce module ne sait pas traduire garde son nœud, que
//! l'évaluateur exécute comme avant. Une opération ne fait donc jamais qu'une
//! chose que l'arbre ferait, dans le même ordre et avec les mêmes erreurs.

use crate::ast::{
    Action, Adresse, Argument, Arguments, Bloc, Cible, Definition, Expression, Instruction,
    Morceau, Noeud, OpBinaire, OpComparaison, OpUnaire, Place, Sorte, Variable,
};
use crate::erreurs::Etendue;
use crate::eval::PLACE_APPEL;
use crate::internes::Methode;
use crate::nombres::Specialisation;
use crate::valeurs::{Dico, Valeur};
use std::cell::OnceCell;
use std::rc::Rc;

/// Où se trouve une valeur. Le second nombre d'une variable est le rang du
/// nœud qui la lit, pour les cas rares : sans valeur, ou `toujours`.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) enum Lieu {
    Locale(u16, u16),
    Globale(u16, u16),
    /// Variable partagée entre des fonctions : rang de sa case.
    Partagee(u16, u16),
    /// Place de travail ; sa valeur n'est lue qu'une fois.
    Temporaire(u16),
    Entier(i32),
    Constante(u16),
    /// Le résultat ne sert pas.
    NullePart,
}

/// Où se trouve un nombre, pour les opérations qui ne traitent que des
/// nombres. Leur nom dit d'où viennent leurs opérandes : rien n'est à
/// aiguiller pendant l'exécution.
#[derive(Clone, Copy)]
enum Source {
    /// Variable de la fonction ou place de travail, comptée depuis la première
    /// variable.
    Place(u16),
    Globale(u16),
    Ecrit(i32),
    Constante(u16),
}

/// Ce bit distingue une variable du programme dans la destination d'un calcul.
pub(crate) const GLOBALE: u16 = 1 << 15;
/// Le texte est écrit sans format.
pub(crate) const SANS_FORMAT: u16 = u16::MAX;
/// Arguments nommés que la machine range elle-même.
pub(crate) const NOMMES_MAX: usize = 8;

/// `e` est toujours le rang d'un endroit du programme, dans `Code::endroits`.
#[derive(Clone, Copy, Debug)]
pub(crate) enum Op {
    // Un calcul ou une comparaison de deux nombres. S'il réussit, l'opération
    // suivante est sautée : c'est la forme générale du même calcul, qui traite
    // tous les autres cas.
    CalculPP {
        op: OpBinaire,
        a: u16,
        b: u16,
        vers: u16,
    },
    CalculPG {
        op: OpBinaire,
        a: u16,
        b: u16,
        vers: u16,
    },
    CalculPE {
        op: OpBinaire,
        a: u16,
        vers: u16,
        b: i32,
    },
    CalculPC {
        op: OpBinaire,
        a: u16,
        b: u16,
        vers: u16,
    },
    CalculGP {
        op: OpBinaire,
        a: u16,
        b: u16,
        vers: u16,
    },
    CalculGG {
        op: OpBinaire,
        a: u16,
        b: u16,
        vers: u16,
    },
    CalculGE {
        op: OpBinaire,
        a: u16,
        vers: u16,
        b: i32,
    },
    CalculGC {
        op: OpBinaire,
        a: u16,
        b: u16,
        vers: u16,
    },
    SiPP {
        op: OpComparaison,
        a: u16,
        b: u16,
        sinon: u32,
    },
    SiPG {
        op: OpComparaison,
        a: u16,
        b: u16,
        sinon: u32,
    },
    SiPE {
        op: OpComparaison,
        a: u16,
        b: i32,
        sinon: u32,
    },
    SiPC {
        op: OpComparaison,
        a: u16,
        b: u16,
        sinon: u32,
    },
    SiGP {
        op: OpComparaison,
        a: u16,
        b: u16,
        sinon: u32,
    },
    SiGG {
        op: OpComparaison,
        a: u16,
        b: u16,
        sinon: u32,
    },
    SiGE {
        op: OpComparaison,
        a: u16,
        b: i32,
        sinon: u32,
    },
    SiGC {
        op: OpComparaison,
        a: u16,
        b: u16,
        sinon: u32,
    },
    Copier {
        a: Lieu,
        vers: Lieu,
    },
    Binaire {
        op: OpBinaire,
        a: Lieu,
        b: Lieu,
        vers: Lieu,
        e: u32,
    },
    /// `x += b` ; `a` est `x`, ou la place où sa valeur a été prise.
    EnPlace {
        op: OpBinaire,
        a: Lieu,
        b: Lieu,
        vers: Lieu,
        e: u32,
    },
    /// Lit une variable pour la modifier : une formule `toujours` refuse.
    Prendre {
        a: Lieu,
        vers: Lieu,
    },
    Unaire {
        op: OpUnaire,
        a: Lieu,
        vers: Lieu,
        e: u32,
    },
    Comparer {
        op: OpComparaison,
        a: Lieu,
        b: Lieu,
        vers: Lieu,
        e: u32,
    },
    Element {
        objet: Lieu,
        rang: Lieu,
        vers: Lieu,
        e: u32,
    },
    ChangerElement {
        valeur: Lieu,
        objet: Lieu,
        rang: Lieu,
        e: u32,
    },
    /// Lit `objet[rang]` sans vider leurs places, `place` et la suivante ; la
    /// valeur va dans celle d'après.
    PrendreElement {
        place: u16,
        e: u32,
    },
    /// La fin de `objet[rang] += b`. L'endroit du rang suit celui de
    /// l'instruction.
    ModifierElement {
        op: OpBinaire,
        place: u16,
        b: Lieu,
        e: u32,
    },
    /// `objet.nom = valeur`
    ChangerAttribut {
        valeur: Lieu,
        objet: Lieu,
        nom: u16,
        e: u32,
    },
    /// Lit `objet.nom` sans vider la place de l'objet ; la valeur va dans la
    /// suivante.
    PrendreAttribut {
        place: u16,
        nom: u16,
        e: u32,
    },
    /// La fin de `objet.nom += b`. L'endroit du nom suit celui de l'instruction.
    ModifierAttribut {
        op: OpBinaire,
        place: u16,
        b: Lieu,
        nom: u16,
        e: u32,
    },
    Attribut {
        objet: Lieu,
        nom: u16,
        vers: Lieu,
        e: u32,
    },
    /// Lit la fonction à appeler avant ses arguments, et vérifie leur nombre.
    Preparer {
        f: Lieu,
        place: u16,
        nombre: u16,
        e: u32,
    },
    /// La fonction est à `place`, ses arguments aux places suivantes.
    Appeler {
        place: u16,
        nombre: u16,
        vers: Lieu,
        e: u32,
    },
    /// Un appel dont les derniers arguments sont donnés par leur nom.
    AppelerNomme {
        place: u16,
        nombre: u16,
        noms: u16,
        vers: Lieu,
        e: u32,
    },
    /// L'objet est à `place`, les arguments aux places suivantes.
    AppelerMethode {
        place: u16,
        nombre: u16,
        nom: u16,
        vers: Lieu,
        e: u32,
    },
    /// Une liste ou un tuple fait des valeurs rangées à partir de `place`.
    Assembler {
        place: u16,
        nombre: u16,
        tuple: bool,
        vers: Lieu,
    },
    /// Un dictionnaire dont les clés sont écrites dans le programme ; ses
    /// valeurs sont rangées à partir de `place`.
    Fiche {
        cles: u16,
        place: u16,
        vers: Lieu,
    },
    /// Commence un texte `f"..."` : `place` retient où il commence.
    TexteDebut(u16),
    TexteFixe {
        morceau: u16,
        debut: u16,
        e: u32,
    },
    /// L'endroit du texte suit celui de la valeur.
    TexteValeur {
        a: Lieu,
        format: u16,
        debut: u16,
        e: u32,
    },
    TexteFin {
        debut: u16,
        vers: Lieu,
    },
    /// Entre dans un bloc `essayer`. L'instruction garde les blocs `sauf`.
    Essayer {
        instruction: u16,
        /// Blocs `essayer` à quitter avec la boucle qui contient celui-ci.
        fermer: u16,
        fin: u32,
        arreter: u32,
        continuer: u32,
    },
    /// Quitte autant de blocs `essayer`.
    Fermer(u16),
    Aller(u32),
    /// Va à `sinon` si la comparaison est fausse. L'endroit de la condition
    /// suit celui de l'opérateur.
    SiCompare {
        op: OpComparaison,
        a: Lieu,
        b: Lieu,
        e: u32,
        sinon: u32,
    },
    SiVrai {
        a: Lieu,
        e: u32,
        sinon: u32,
    },
    /// Va à `cible` si la valeur, qui reste en place, vaut `attendu`.
    Garder {
        a: u16,
        attendu: bool,
        e: u32,
        cible: u32,
    },
    /// `objet[a][b]` entre variables, devant les deux lectures qu'elle saute
    /// si elle aboutit : la ligne du milieu n'est pas retenue pour rien.
    ElementDouble {
        objet: u16,
        a: u16,
        b: u16,
        vers: Lieu,
    },
    /// Un tour de `tant que`.
    Tour(u32),
    /// Devant l'appel dont `pour` parcourt le résultat. Si c'est `énumérer` ou
    /// `associer`, la boucle commence en `suite` et fait ses tuples un par un.
    Paires {
        place: u16,
        nombre: u16,
        e: u32,
        suite: u32,
    },
    Parcourir {
        a: Lieu,
        e: u32,
    },
    /// L'endroit de la boucle suit celui de la collection.
    Suivant {
        vers: Lieu,
        e: u32,
        fin: u32,
    },
    /// Oublie la collection de la boucle qu'on quitte.
    Quitter,
    Recolter {
        a: Lieu,
        e: u32,
    },
    Affecter {
        cible: u16,
        a: Lieu,
        e: u32,
    },
    Retourner(Lieu),
    /// Une expression laissée à l'arbre.
    Evaluer {
        noeud: u16,
        vers: Lieu,
    },
    /// Une instruction laissée à l'arbre.
    Executer {
        instruction: u16,
        fermer: u16,
        arreter: u32,
        continuer: u32,
    },
    Fin,
}

#[derive(Default)]
pub(crate) struct Code {
    pub ops: Vec<Op>,
    pub temporaires: usize,
    pub constantes: Vec<Valeur>,
    pub noeuds: Vec<Expression>,
    pub instructions: Vec<Instruction>,
    pub cibles: Vec<Cible>,
    /// Pour chaque cible `a, b` faite de variables ordinaires, où elles sont.
    pub repartitions: Vec<Option<Box<[Lieu]>>>,
    /// Clés des dictionnaires écrits dans le programme.
    pub fiches: Vec<Box<[Valeur]>>,
    /// Textes et formats des `f"..."`.
    pub morceaux: Vec<Rc<str>>,
    pub noms: Vec<(Rc<str>, Option<Methode>)>,
    /// Noms écrits dans un appel comme `f(a, pas=2)`.
    pub etiquettes: Vec<Box<[Rc<str>]>>,
    pub endroits: Vec<Etendue>,
    /// Vrai pour une fonction dont l'appel ne demande rien de particulier :
    /// la machine l'exécute sans repasser par l'évaluateur.
    pub direct: bool,
    /// Hauteur de l'arbre, pour mesurer la pile qu'il prendrait.
    pub hauteur: usize,
    /// Nombre de variables de la fonction, et place que prend un appel.
    pub locales: usize,
    pub place: usize,
    pub nombres: Specialisation,
}

/// Le code d'un nœud, traduit à sa première exécution. Une copie du nœud
/// repart sans code.
#[derive(Default)]
pub struct Cellule(OnceCell<Option<Box<Code>>>);

impl Clone for Cellule {
    fn clone(&self) -> Self {
        Self::default()
    }
}

impl Cellule {
    #[inline]
    pub(crate) fn corps(&self, d: &Definition) -> Option<&Code> {
        let traduire = || {
            let mut code = Traducteur::traduire(d.corps.iter(), d.locales.len())?;
            code.direct = d.parametres.iter().all(|p| p.place == Place::Normale)
                && d.sorte == Sorte::Fonction
                && d.signature.as_ref().is_none_or(|s| !s.exacts);
            code.hauteur = d.hauteur.max(1);
            code.place = d.hauteur + PLACE_APPEL;
            Some(code)
        };
        self.0.get_or_init(traduire).as_deref()
    }

    /// Le code du corps, s'il a déjà été traduit.
    #[inline(always)]
    pub(crate) fn traduit(&self) -> Option<&Code> {
        self.0.get()?.as_deref()
    }

    #[inline]
    pub(crate) fn boucle(&self, boucle: &Instruction) -> Option<&Code> {
        let traduire = || Traducteur::traduire(std::iter::once(boucle), 0);
        self.0.get_or_init(traduire).as_deref()
    }
}

struct Boucle {
    debut: u32,
    /// Opérations dont la destination est la sortie de la boucle.
    sorties: Vec<usize>,
    /// Blocs `essayer` déjà ouverts à son début.
    essais: usize,
}

/// Trop de variables ou de nœuds pour les nombres courts des opérations :
/// l'arbre exécute tout.
struct Trop;

type Fait<T = ()> = Result<T, Trop>;

#[derive(Default)]
struct Traducteur {
    code: Code,
    prochain: usize,
    boucles: Vec<Boucle>,
    /// Blocs `essayer` ouverts ici.
    essais: usize,
    /// Vrai si une opération au moins fait mieux que l'arbre.
    utile: bool,
}

fn court(n: usize) -> Fait<u16> {
    u16::try_from(n).map_err(|_| Trop)
}

fn ranger<T>(table: &mut Vec<T>, valeur: T) -> Fait<u16> {
    table.push(valeur);
    court(table.len() - 1)
}

/// Les noms d'un appel où tout est écrit, sans `*liste` ni `**options`. Les
/// valeurs nommées y viennent toujours en dernier.
fn noms_donnes(arguments: &Arguments) -> Option<Box<[Rc<str>]>> {
    let mut noms = Vec::new();
    for argument in &arguments.valeurs {
        match argument {
            Argument::Simple(_) => {}
            Argument::Nomme(nom, _) => noms.push(nom.clone()),
            Argument::Etoile(_) | Argument::Etoiles(_) => return None,
        }
    }
    (noms.len() <= NOMMES_MAX).then(|| noms.into())
}

/// Vrai si la condition donne toujours un booléen, sauf objets : `et`, `ou` et
/// `non` peuvent alors devenir des sauts.
fn est_logique(e: &Expression) -> bool {
    match &e.noeud {
        Noeud::Comparaison(_, suites) => suites.len() == 1,
        Noeud::Booleen(_) => true,
        Noeud::Binaire(OpBinaire::Et | OpBinaire::Ou, a, b) => est_logique(a) && est_logique(b),
        Noeud::Unaire(OpUnaire::Non, a) => est_logique(a),
        _ => false,
    }
}

/// Vrai si lire l'expression ne peut rien changer d'autre. Une formule
/// `toujours` fait exception : la machine la calcule à son tour.
fn est_feuille(e: &Expression) -> bool {
    match &e.noeud {
        Noeud::Entier(_)
        | Noeud::Grand(_)
        | Noeud::Decimal(_)
        | Noeud::Texte(_)
        | Noeud::Booleen(_)
        | Noeud::Rien => true,
        Noeud::Nom(v) => !matches!(v.adresse, Adresse::Inconnue),
        _ => false,
    }
}

/// Les clés d'un dictionnaire, si ce sont des textes ou des entiers écrits
/// dans le programme et tous différents.
fn cles_ecrites(paires: &[(Expression, Expression)]) -> Option<Box<[Valeur]>> {
    let mut cles: Vec<Valeur> = Vec::with_capacity(paires.len());
    for (cle, _) in paires {
        let cle = match &cle.noeud {
            Noeud::Texte(t) => Valeur::Texte(t.clone()),
            Noeud::Entier(n) => Valeur::Entier(*n),
            _ => return None,
        };
        if cles.iter().any(|autre| autre.est_le_meme(&cle)) {
            return None;
        }
        cles.push(cle);
    }
    Some(cles.into())
}

impl Traducteur {
    /// `locales` est le nombre de variables de la fonction, zéro pour une
    /// boucle traduite seule.
    fn traduire<'a>(
        suite: impl Iterator<Item = &'a Instruction>,
        locales: usize,
    ) -> Option<Box<Code>> {
        let mut t = Self::default();
        t.code.locales = locales;
        for instruction in suite {
            t.instruction(instruction).ok()?;
        }
        t.code.ops.push(Op::Fin);
        t.utile.then(|| Box::new(t.code))
    }

    fn ici(&self) -> u32 {
        self.code.ops.len() as u32
    }

    fn emettre(&mut self, op: Op) -> usize {
        self.code.ops.push(op);
        self.code.ops.len() - 1
    }

    /// Ajoute une opération que la machine exécute mieux que l'arbre.
    fn gagner(&mut self, op: Op) -> usize {
        self.utile = true;
        self.emettre(op)
    }

    fn endroit(&mut self, e: Etendue) -> u32 {
        self.code.endroits.push(e);
        self.code.endroits.len() as u32 - 1
    }

    fn deux_endroits(&mut self, premier: Etendue, second: Etendue) -> u32 {
        let rang = self.endroit(premier);
        self.endroit(second);
        rang
    }

    fn reserver(&mut self, nombre: usize) -> Fait<u16> {
        let place = court(self.prochain)?;
        self.prochain += nombre;
        self.code.temporaires = self.code.temporaires.max(self.prochain);
        Ok(place)
    }

    fn temporaire(&mut self) -> Fait<Lieu> {
        Ok(Lieu::Temporaire(self.reserver(1)?))
    }

    /// Donne à un saut sa destination : l'opération qui vient.
    fn relier(&mut self, sauts: Vec<usize>) {
        let ici = self.ici();
        for rang in sauts {
            match &mut self.code.ops[rang] {
                Op::Aller(cible)
                | Op::SiPP { sinon: cible, .. }
                | Op::SiPG { sinon: cible, .. }
                | Op::SiPE { sinon: cible, .. }
                | Op::SiPC { sinon: cible, .. }
                | Op::SiGP { sinon: cible, .. }
                | Op::SiGG { sinon: cible, .. }
                | Op::SiGE { sinon: cible, .. }
                | Op::SiGC { sinon: cible, .. }
                | Op::Essayer { arreter: cible, .. }
                | Op::SiCompare { sinon: cible, .. }
                | Op::SiVrai { sinon: cible, .. }
                | Op::Garder { cible, .. }
                | Op::Suivant { fin: cible, .. }
                | Op::Executer { arreter: cible, .. } => *cible = ici,
                _ => unreachable!("seuls les sauts ont une destination"),
            }
        }
    }

    /// Où un nombre se lit sans aiguillage, si c'est possible.
    fn source(&self, lieu: Lieu) -> Option<Source> {
        let courte = |n: usize| u16::try_from(n).ok().filter(|n| *n < GLOBALE);
        Some(match lieu {
            // Le code d'une boucle seule ne sait pas où sont ces variables.
            Lieu::Locale(rang, _) if usize::from(rang) < self.code.locales => {
                Source::Place(courte(usize::from(rang))?)
            }
            Lieu::Temporaire(rang) => Source::Place(courte(self.code.locales + usize::from(rang))?),
            Lieu::Globale(rang, _) => Source::Globale(courte(usize::from(rang))?),
            Lieu::Entier(n) => Source::Ecrit(n),
            Lieu::Constante(rang) => match self.code.constantes[usize::from(rang)] {
                Valeur::Entier(_) | Valeur::Decimal(_) => Source::Constante(rang),
                _ => return None,
            },
            _ => return None,
        })
    }

    /// Le calcul de deux nombres, à placer juste avant sa forme générale.
    fn calcul(&mut self, op: OpBinaire, a: Lieu, b: Lieu, vers: Lieu) {
        if !matches!(
            op,
            OpBinaire::Plus
                | OpBinaire::Moins
                | OpBinaire::Fois
                | OpBinaire::Divise
                | OpBinaire::DiviseEntier
                | OpBinaire::Reste
        ) {
            return;
        }
        let vers = match self.source(vers) {
            Some(Source::Place(rang)) => rang,
            Some(Source::Globale(rang)) => rang | GLOBALE,
            _ => return,
        };
        use Source::{Constante, Ecrit, Globale, Place};
        let rapide = match (self.source(a), self.source(b)) {
            (Some(Place(a)), Some(Place(b))) => Op::CalculPP { op, a, b, vers },
            (Some(Place(a)), Some(Globale(b))) => Op::CalculPG { op, a, b, vers },
            (Some(Place(a)), Some(Ecrit(b))) => Op::CalculPE { op, a, b, vers },
            (Some(Place(a)), Some(Constante(b))) => Op::CalculPC { op, a, b, vers },
            (Some(Globale(a)), Some(Place(b))) => Op::CalculGP { op, a, b, vers },
            (Some(Globale(a)), Some(Globale(b))) => Op::CalculGG { op, a, b, vers },
            (Some(Globale(a)), Some(Ecrit(b))) => Op::CalculGE { op, a, b, vers },
            (Some(Globale(a)), Some(Constante(b))) => Op::CalculGC { op, a, b, vers },
            _ => return,
        };
        self.gagner(rapide);
    }

    /// Devant la lecture de `objet[rang]`, quand `objet` vient d'être lu dans
    /// une autre collection.
    fn element_double(&mut self, ligne: Lieu, b: Lieu, vers: Lieu) {
        let (
            Some(&Op::Element {
                objet,
                rang,
                vers: lu,
                ..
            }),
            Lieu::Temporaire(t),
        ) = (self.code.ops.last(), ligne)
        else {
            return;
        };
        let variable = |lieu: Lieu| match self.source(lieu)? {
            Source::Place(n) if matches!(lieu, Lieu::Locale(..)) => Some(n),
            Source::Globale(n) => Some(n | GLOBALE),
            _ => None,
        };
        if !matches!(lu, Lieu::Temporaire(n) if n == t) {
            return;
        }
        if let (Some(objet), Some(a), Some(b)) = (variable(objet), variable(rang), variable(b)) {
            let premiere = self.code.ops.len() - 1;
            self.code
                .ops
                .insert(premiere, Op::ElementDouble { objet, a, b, vers });
        }
    }

    /// La comparaison de deux nombres, à placer juste avant sa forme générale.
    fn si_nombres(&mut self, op: OpComparaison, a: Lieu, b: Lieu) -> Option<usize> {
        if op == OpComparaison::Dans {
            return None;
        }
        use Source::{Constante, Ecrit, Globale, Place};
        let sinon = 0;
        let rapide = match (self.source(a)?, self.source(b)?) {
            (Place(a), Place(b)) => Op::SiPP { op, a, b, sinon },
            (Place(a), Globale(b)) => Op::SiPG { op, a, b, sinon },
            (Place(a), Ecrit(b)) => Op::SiPE { op, a, b, sinon },
            (Place(a), Constante(b)) => Op::SiPC { op, a, b, sinon },
            (Globale(a), Place(b)) => Op::SiGP { op, a, b, sinon },
            (Globale(a), Globale(b)) => Op::SiGG { op, a, b, sinon },
            (Globale(a), Ecrit(b)) => Op::SiGE { op, a, b, sinon },
            (Globale(a), Constante(b)) => Op::SiGC { op, a, b, sinon },
            _ => return None,
        };
        Some(self.gagner(rapide))
    }

    fn variable(&mut self, v: &Variable, e: Etendue) -> Fait<Option<Lieu>> {
        let noeud = |t: &mut Self| {
            let expression = Expression {
                noeud: Noeud::Nom(v.clone()),
                etendue: e,
                hauteur: 1,
            };
            ranger(&mut t.code.noeuds, expression)
        };
        Ok(match v.adresse {
            Adresse::Locale(rang) => Some(Lieu::Locale(court(rang)?, noeud(self)?)),
            Adresse::Globale(rang) => Some(Lieu::Globale(court(rang)?, noeud(self)?)),
            Adresse::Partagee(rang) => Some(Lieu::Partagee(court(rang)?, noeud(self)?)),
            Adresse::Inconnue => None,
        })
    }

    fn feuille(&mut self, e: &Expression) -> Fait<Option<Lieu>> {
        let constante = match &e.noeud {
            Noeud::Entier(n) => match i32::try_from(*n) {
                Ok(n) => return Ok(Some(Lieu::Entier(n))),
                Err(_) => Valeur::Entier(*n),
            },
            Noeud::Grand(n) => Valeur::Grand(n.clone()),
            Noeud::Decimal(d) => Valeur::Decimal(*d),
            Noeud::Texte(t) => Valeur::Texte(t.clone()),
            Noeud::Booleen(b) => Valeur::Booleen(*b),
            Noeud::Rien => Valeur::Rien,
            Noeud::Nom(v) => return self.variable(v, e.etendue),
            _ => return Ok(None),
        };
        ranger(&mut self.code.constantes, constante).map(|rang| Some(Lieu::Constante(rang)))
    }

    /// Calcule des valeurs dans l'ordre et dit où elles sont. Une variable est
    /// copiée si un calcul placé après elle peut la changer.
    fn operandes<const N: usize>(&mut self, expressions: [&Expression; N]) -> Fait<[Lieu; N]> {
        let mut lieux = [Lieu::NullePart; N];
        for (i, e) in expressions.iter().enumerate() {
            let tranquille = expressions[i + 1..].iter().all(|e| est_feuille(e));
            lieux[i] = match self.feuille(e)? {
                Some(lieu @ (Lieu::Locale(..) | Lieu::Globale(..) | Lieu::Partagee(..)))
                    if !tranquille =>
                {
                    let vers = self.temporaire()?;
                    self.emettre(Op::Copier { a: lieu, vers });
                    vers
                }
                Some(lieu) => lieu,
                None => {
                    let vers = self.temporaire()?;
                    self.calculer(e, vers)?;
                    vers
                }
            };
        }
        Ok(lieux)
    }

    /// Calcule une expression et range son résultat dans `vers`, en une seule
    /// fois et à la fin : `vers` peut être une variable que l'expression lit.
    fn calculer(&mut self, expression: &Expression, vers: Lieu) -> Fait {
        if let Some(a) = self.feuille(expression)? {
            self.emettre(Op::Copier { a, vers });
            return Ok(());
        }
        let marque = self.prochain;
        let place = expression.etendue;
        match &expression.noeud {
            Noeud::Binaire(op @ (OpBinaire::Et | OpBinaire::Ou), a, b) => {
                let t = self.reserver(1)?;
                self.calculer(a, Lieu::Temporaire(t))?;
                let e = self.endroit(a.etendue);
                let saut = self.gagner(Op::Garder {
                    a: t,
                    attendu: *op == OpBinaire::Ou,
                    e,
                    cible: 0,
                });
                self.calculer(b, Lieu::Temporaire(t))?;
                self.relier(vec![saut]);
                self.emettre(Op::Copier {
                    a: Lieu::Temporaire(t),
                    vers,
                });
            }
            Noeud::Binaire(op, a, b) if *op != OpBinaire::ADefaut => {
                let [a, b] = self.operandes([a, b])?;
                let e = self.endroit(place);
                self.calcul(*op, a, b, vers);
                self.gagner(Op::Binaire {
                    op: *op,
                    a,
                    b,
                    vers,
                    e,
                });
            }
            Noeud::Unaire(op, a) => {
                let [a] = self.operandes([a])?;
                let e = self.endroit(place);
                self.gagner(Op::Unaire {
                    op: *op,
                    a,
                    vers,
                    e,
                });
            }
            Noeud::Comparaison(a, suites) if suites.len() == 1 => {
                let (op, endroit, b) = &suites[0];
                let [a, b] = self.operandes([a, b])?;
                let e = self.endroit(*endroit);
                self.gagner(Op::Comparer {
                    op: *op,
                    a,
                    b,
                    vers,
                    e,
                });
            }
            Noeud::Selon(s) => {
                let t = self.temporaire()?;
                let sinon = self.condition(&s.0)?;
                self.calculer(&s.1, t)?;
                let fin = self.emettre(Op::Aller(0));
                self.relier(sinon);
                self.calculer(&s.2, t)?;
                self.relier(vec![fin]);
                self.emettre(Op::Copier { a: t, vers });
            }
            Noeud::Element(objet, rang) => {
                let [objet, rang] = self.operandes([objet, rang])?;
                self.element_double(objet, rang, vers);
                let e = self.endroit(place);
                self.gagner(Op::Element {
                    objet,
                    rang,
                    vers,
                    e,
                });
            }
            Noeud::Attribut(objet, nom) => {
                let [objet] = self.operandes([objet])?;
                let nom = ranger(&mut self.code.noms, (nom.clone(), None))?;
                let e = self.endroit(place);
                self.gagner(Op::Attribut {
                    objet,
                    nom,
                    vers,
                    e,
                });
            }
            Noeud::Appel(f, arguments) if arguments.simples => {
                let nombre = court(arguments.valeurs.len())?;
                let premiere = self.reserver(1 + arguments.valeurs.len())?;
                let f = match self.feuille(f)? {
                    Some(lieu) => lieu,
                    None => {
                        self.calculer(f, Lieu::Temporaire(premiere))?;
                        Lieu::Temporaire(premiere)
                    }
                };
                let e = self.endroit(place);
                self.gagner(Op::Preparer {
                    f,
                    place: premiere,
                    nombre,
                    e,
                });
                self.arguments(arguments, premiere)?;
                self.emettre(Op::Appeler {
                    place: premiere,
                    nombre,
                    vers,
                    e,
                });
            }
            Noeud::Appel(f, arguments) => {
                let Some(noms) = noms_donnes(arguments) else {
                    return self.evaluer(expression, vers);
                };
                let nombre = court(arguments.valeurs.len())?;
                let premiere = self.reserver(1 + arguments.valeurs.len())?;
                self.calculer(f, Lieu::Temporaire(premiere))?;
                self.arguments(arguments, premiere)?;
                let noms = ranger(&mut self.code.etiquettes, noms)?;
                let e = self.endroit(place);
                self.emettre(Op::AppelerNomme {
                    place: premiere,
                    nombre,
                    noms,
                    vers,
                    e,
                });
            }
            Noeud::Methode(objet, nom, methode, arguments) if arguments.simples => {
                let nombre = court(arguments.valeurs.len())?;
                let premiere = self.reserver(1 + arguments.valeurs.len())?;
                self.calculer(objet, Lieu::Temporaire(premiere))?;
                self.arguments(arguments, premiere)?;
                let nom = ranger(&mut self.code.noms, (nom.clone(), *methode))?;
                let e = self.endroit(place);
                self.gagner(Op::AppelerMethode {
                    place: premiere,
                    nombre,
                    nom,
                    vers,
                    e,
                });
            }
            Noeud::Liste(elements) | Noeud::Tuple(elements)
                if !elements.iter().any(Expression::est_etalee) =>
            {
                let nombre = court(elements.len())?;
                let premiere = self.reserver(elements.len())?;
                for (i, element) in elements.iter().enumerate() {
                    self.calculer(element, Lieu::Temporaire(premiere + i as u16))?;
                }
                self.emettre(Op::Assembler {
                    place: premiere,
                    nombre,
                    tuple: matches!(expression.noeud, Noeud::Tuple(_)),
                    vers,
                });
            }
            Noeud::Dictionnaire(paires) if paires.len() <= Dico::FICHE_MAX => {
                let Some(cles) = cles_ecrites(paires) else {
                    return self.evaluer(expression, vers);
                };
                let premiere = self.reserver(paires.len())?;
                for (i, (_, valeur)) in paires.iter().enumerate() {
                    self.calculer(valeur, Lieu::Temporaire(premiere + i as u16))?;
                }
                let cles = ranger(&mut self.code.fiches, cles)?;
                self.gagner(Op::Fiche {
                    cles,
                    place: premiere,
                    vers,
                });
            }
            Noeud::Format(morceaux) => {
                let debut = self.reserver(1)?;
                self.gagner(Op::TexteDebut(debut));
                for morceau in morceaux {
                    let marque = self.prochain;
                    match morceau {
                        Morceau::Texte(t) => {
                            let morceau = ranger(&mut self.code.morceaux, t.clone())?;
                            let e = self.endroit(place);
                            self.emettre(Op::TexteFixe { morceau, debut, e });
                        }
                        Morceau::Valeur(valeur, format) => {
                            let [a] = self.operandes([valeur])?;
                            let format = match format.is_empty() {
                                true => SANS_FORMAT,
                                false => ranger(&mut self.code.morceaux, format.clone())?,
                            };
                            let e = self.deux_endroits(valeur.etendue, place);
                            self.emettre(Op::TexteValeur {
                                a,
                                format,
                                debut,
                                e,
                            });
                        }
                    }
                    self.prochain = marque;
                }
                self.emettre(Op::TexteFin { debut, vers });
            }
            // Créer une fonction reste à l'arbre, mais la machine doit alors
            // exécuter elle-même celle qui la crée.
            Noeud::Anonyme(_) => {
                self.utile = true;
                return self.evaluer(expression, vers);
            }
            _ => return self.evaluer(expression, vers),
        }
        self.prochain = marque;
        Ok(())
    }

    /// Laisse une expression à l'arbre.
    fn evaluer(&mut self, expression: &Expression, vers: Lieu) -> Fait {
        let noeud = ranger(&mut self.code.noeuds, expression.clone())?;
        self.emettre(Op::Evaluer { noeud, vers });
        Ok(())
    }

    fn arguments(&mut self, arguments: &Arguments, premiere: u16) -> Fait {
        for (i, argument) in arguments.valeurs.iter().enumerate() {
            if let Argument::Simple(e) | Argument::Nomme(_, e) = argument {
                self.calculer(e, Lieu::Temporaire(premiere + 1 + i as u16))?;
            }
        }
        Ok(())
    }

    /// Continue si la condition est vraie ; renvoie les sauts à relier à
    /// l'endroit où aller sinon.
    fn condition(&mut self, condition: &Expression) -> Fait<Vec<usize>> {
        let marque = self.prochain;
        let sauts = match &condition.noeud {
            Noeud::Comparaison(a, suites) if suites.len() == 1 => {
                let (op, endroit, b) = &suites[0];
                let [a, b] = self.operandes([a, b])?;
                let e = self.deux_endroits(*endroit, condition.etendue);
                let mut sauts: Vec<usize> = self.si_nombres(*op, a, b).into_iter().collect();
                sauts.push(self.gagner(Op::SiCompare {
                    op: *op,
                    a,
                    b,
                    e,
                    sinon: 0,
                }));
                sauts
            }
            Noeud::Binaire(OpBinaire::Et, a, b) if est_logique(a) && est_logique(b) => {
                let mut sauts = self.condition(a)?;
                sauts.extend(self.condition(b)?);
                sauts
            }
            Noeud::Binaire(OpBinaire::Ou, a, b) if est_logique(a) && est_logique(b) => {
                let faux = self.condition(a)?;
                let vrai = self.emettre(Op::Aller(0));
                self.relier(faux);
                let sauts = self.condition(b)?;
                self.relier(vec![vrai]);
                sauts
            }
            Noeud::Unaire(OpUnaire::Non, a) if est_logique(a) => {
                let faux = self.condition(a)?;
                let vrai = self.emettre(Op::Aller(0));
                self.relier(faux);
                vec![vrai]
            }
            _ => {
                let [a] = self.operandes([condition])?;
                let e = self.endroit(condition.etendue);
                vec![self.gagner(Op::SiVrai { a, e, sinon: 0 })]
            }
        };
        self.prochain = marque;
        Ok(sauts)
    }

    fn bloc(&mut self, instructions: &Bloc) -> Fait {
        instructions.iter().try_for_each(|i| self.instruction(i))
    }

    fn instruction(&mut self, i: &Instruction) -> Fait {
        let marque = self.prochain;
        match &i.action {
            Action::Expression(e) => self.calculer(e, Lieu::NullePart)?,
            Action::Affectation(cible, e) => self.affectation(cible, e, i.etendue)?,
            Action::Modifier(Cible::Nom(variable), op, valeur) => {
                let Some(x) = self.variable(variable, i.etendue)? else {
                    return self.laisser(i);
                };
                let e = self.endroit(i.etendue);
                let a = if est_feuille(valeur) {
                    x
                } else {
                    let vers = self.temporaire()?;
                    self.emettre(Op::Prendre { a: x, vers });
                    vers
                };
                let [b] = self.operandes([valeur])?;
                self.calcul(*op, a, b, x);
                self.gagner(Op::EnPlace {
                    op: *op,
                    a,
                    b,
                    vers: x,
                    e,
                });
            }
            Action::Modifier(Cible::Element(objet, rang), op, valeur) => {
                let place = self.reserver(3)?;
                self.calculer(objet, Lieu::Temporaire(place))?;
                self.calculer(rang, Lieu::Temporaire(place + 1))?;
                let e = self.endroit(rang.etendue);
                self.gagner(Op::PrendreElement { place, e });
                let [b] = self.operandes([valeur])?;
                let e = self.deux_endroits(i.etendue, rang.etendue);
                self.gagner(Op::ModifierElement {
                    op: *op,
                    place,
                    b,
                    e,
                });
            }
            Action::Modifier(Cible::Attribut(objet, nom, lieu), op, valeur) => {
                let place = self.reserver(2)?;
                self.calculer(objet, Lieu::Temporaire(place))?;
                let nom = ranger(&mut self.code.noms, (nom.clone(), None))?;
                let e = self.endroit(*lieu);
                self.gagner(Op::PrendreAttribut { place, nom, e });
                let [b] = self.operandes([valeur])?;
                let e = self.deux_endroits(i.etendue, *lieu);
                self.gagner(Op::ModifierAttribut {
                    op: *op,
                    place,
                    b,
                    nom,
                    e,
                });
            }
            Action::Essayer(essai)
                if !essai.atomique && essai.finalement.is_none() && !essai.saufs.is_empty() =>
            {
                let instruction = ranger(&mut self.code.instructions, i.clone())?;
                let (fermer, continuer) = self.sortie_de_boucle()?;
                let entree = self.gagner(Op::Essayer {
                    instruction,
                    fermer,
                    fin: 0,
                    arreter: 0,
                    continuer,
                });
                if let Some(boucle) = self.boucles.last_mut() {
                    boucle.sorties.push(entree);
                }
                self.essais += 1;
                let fait = self.bloc(&essai.corps);
                self.essais -= 1;
                fait?;
                self.emettre(Op::Fermer(1));
                let ici = self.ici();
                if let Op::Essayer { fin, .. } = &mut self.code.ops[entree] {
                    *fin = ici;
                }
            }
            Action::Si(branches, sinon) => {
                let mut fins = Vec::new();
                for (rang, (condition, corps)) in branches.iter().enumerate() {
                    let faux = self.condition(condition)?;
                    self.bloc(corps)?;
                    if rang + 1 < branches.len() || sinon.is_some() {
                        fins.push(self.emettre(Op::Aller(0)));
                    }
                    self.relier(faux);
                }
                if let Some(corps) = sinon {
                    self.bloc(corps)?;
                }
                self.relier(fins);
            }
            Action::TantQue(condition, corps) => {
                let debut = self.ici();
                let faux = self.condition(condition)?;
                let e = self.endroit(i.etendue);
                self.gagner(Op::Tour(e));
                let sorties = self.repeter(debut, corps)?;
                self.relier(faux);
                self.relier(sorties);
            }
            Action::Pour(cible, collection, corps) => {
                let [a] = self.operandes([collection])?;
                let paires = self.code.ops.len().wrapping_sub(1);
                let par_lignes = matches!(&collection.noeud, Noeud::Appel(f, _)
                    if matches!(&f.noeud, Noeud::Nom(v) if matches!(&*v.nom, "énumérer" | "associer")));
                let appel = match self.code.ops.last() {
                    Some(Op::Appeler {
                        place, nombre, e, ..
                    }) if par_lignes => Some((*place, *nombre, *e)),
                    _ => None,
                };
                if let Some((place, nombre, e)) = appel {
                    // Un saut vers l'appel arrive ici d'abord.
                    let suite = 0;
                    self.code.ops.insert(
                        paires,
                        Op::Paires {
                            place,
                            nombre,
                            e,
                            suite,
                        },
                    );
                }
                let e = self.deux_endroits(collection.etendue, i.etendue);
                self.prochain = marque;
                self.gagner(Op::Parcourir { a, e });
                let debut = self.ici();
                if appel.is_some() {
                    if let Op::Paires { suite, .. } = &mut self.code.ops[paires] {
                        *suite = debut;
                    }
                }
                let directe = match cible {
                    Cible::Nom(variable) => self.variable(variable, i.etendue)?,
                    _ => None,
                };
                let vers = match directe {
                    Some(lieu) => lieu,
                    None => self.temporaire()?,
                };
                let fin = self.emettre(Op::Suivant { vers, e, fin: 0 });
                if directe.is_none() {
                    self.ranger_dans(cible, vers, i.etendue)?;
                }
                self.prochain = marque;
                let sorties = self.repeter(debut, corps)?;
                if !sorties.is_empty() {
                    self.relier(sorties);
                    self.emettre(Op::Quitter);
                }
                self.relier(vec![fin]);
            }
            Action::Arreter => {
                self.fermer_essais()?;
                let saut = self.emettre(Op::Aller(0));
                self.boucles.last_mut().ok_or(Trop)?.sorties.push(saut);
            }
            Action::Continuer => {
                self.fermer_essais()?;
                let debut = self.boucles.last().ok_or(Trop)?.debut;
                self.emettre(Op::Aller(debut));
            }
            Action::Retourner(None) => {
                let rang = ranger(&mut self.code.constantes, Valeur::Rien)?;
                self.emettre(Op::Retourner(Lieu::Constante(rang)));
            }
            Action::Retourner(Some(e)) => {
                let [a] = self.operandes([e])?;
                self.emettre(Op::Retourner(a));
            }
            Action::Recolter(valeur, None) => {
                let [a] = self.operandes([valeur])?;
                let e = self.endroit(valeur.etendue);
                self.gagner(Op::Recolter { a, e });
            }
            Action::Choix(c) => self.bloc(&c.corps)?,
            _ => self.laisser(i)?,
        }
        self.prochain = marque;
        Ok(())
    }

    fn affectation(&mut self, cible: &Cible, valeur: &Expression, place: Etendue) -> Fait {
        match cible {
            Cible::Nom(variable) => match self.variable(variable, place)? {
                Some(vers) => self.calculer(valeur, vers),
                None => {
                    let [a] = self.operandes([valeur])?;
                    self.ranger_dans(cible, a, place)
                }
            },
            Cible::Element(objet, rang) => {
                let [valeur, objet, lieu] = self.operandes([valeur, objet, rang])?;
                let e = self.endroit(rang.etendue);
                self.gagner(Op::ChangerElement {
                    valeur,
                    objet,
                    rang: lieu,
                    e,
                });
                Ok(())
            }
            Cible::Attribut(objet, nom, lieu) => {
                let [valeur, objet] = self.operandes([valeur, objet])?;
                let nom = ranger(&mut self.code.noms, (nom.clone(), None))?;
                let e = self.endroit(*lieu);
                self.gagner(Op::ChangerAttribut {
                    valeur,
                    objet,
                    nom,
                    e,
                });
                Ok(())
            }
            _ => {
                // Les nœuds de la cible s'évaluent après la valeur.
                let a = match self.feuille(valeur)? {
                    Some(lieu @ (Lieu::Entier(_) | Lieu::Constante(_))) => lieu,
                    _ => {
                        let vers = self.temporaire()?;
                        self.calculer(valeur, vers)?;
                        vers
                    }
                };
                self.ranger_dans(cible, a, place)
            }
        }
    }

    /// Blocs `essayer` à quitter pour sortir de la boucle en cours, et l'endroit
    /// où elle recommence.
    fn sortie_de_boucle(&self) -> Fait<(u16, u32)> {
        match self.boucles.last() {
            Some(b) => Ok((court(self.essais - b.essais)?, b.debut)),
            None => Ok((0, 0)),
        }
    }

    fn fermer_essais(&mut self) -> Fait {
        let (fermer, _) = self.sortie_de_boucle()?;
        if fermer > 0 {
            self.emettre(Op::Fermer(fermer));
        }
        Ok(())
    }

    /// Où sont les variables de `a, b = ...`, si toutes sont ordinaires.
    fn repartition(&mut self, cible: &Cible) -> Fait<Option<Box<[Lieu]>>> {
        let Cible::Plusieurs(cibles, place) = cible else {
            return Ok(None);
        };
        let mut lieux = Vec::with_capacity(cibles.len());
        for cible in cibles {
            let Cible::Nom(variable) = cible else {
                return Ok(None);
            };
            match self.variable(variable, *place)? {
                Some(lieu) => lieux.push(lieu),
                None => return Ok(None),
            }
        }
        Ok(Some(lieux.into()))
    }

    fn ranger_dans(&mut self, cible: &Cible, a: Lieu, place: Etendue) -> Fait {
        let repartition = self.repartition(cible)?;
        self.code.repartitions.push(repartition);
        let cible = ranger(&mut self.code.cibles, cible.clone())?;
        let e = self.endroit(place);
        self.emettre(Op::Affecter { cible, a, e });
        Ok(())
    }

    /// Le corps d'une boucle et le retour à son début. Renvoie les sauts qui
    /// en sortent.
    fn repeter(&mut self, debut: u32, corps: &Bloc) -> Fait<Vec<usize>> {
        self.boucles.push(Boucle {
            debut,
            sorties: Vec::new(),
            essais: self.essais,
        });
        let fait = self.bloc(corps);
        let boucle = self.boucles.pop();
        fait?;
        self.emettre(Op::Aller(debut));
        Ok(boucle.map_or_else(Vec::new, |b| b.sorties))
    }

    /// Laisse une instruction à l'arbre.
    fn laisser(&mut self, i: &Instruction) -> Fait {
        // Un module importé peut demander le suivi de `pourquoi`, que seul
        // l'arbre assure.
        if matches!(i.action, Action::Importer(_) | Action::Depuis(..)) {
            return Err(Trop);
        }
        let instruction = ranger(&mut self.code.instructions, i.clone())?;
        let (fermer, continuer) = self.sortie_de_boucle()?;
        let rang = self.emettre(Op::Executer {
            instruction,
            fermer,
            arreter: 0,
            continuer,
        });
        if let Some(boucle) = self.boucles.last_mut() {
            boucle.sorties.push(rang);
        }
        Ok(())
    }
}
