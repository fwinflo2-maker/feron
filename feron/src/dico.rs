//! Dictionnaires : des entrées dans leur ordre d'arrivée, et une table qui dit
//! où trouver chaque clé.
//!
//! La clé n'est rangée qu'une fois, dans son entrée. La table ne garde que son
//! empreinte et le rang de l'entrée, huit octets par place. Jusqu'à
//! [`PETIT`] entrées, il n'y a pas de table du tout : lire les clés une à une
//! va plus vite que calculer une empreinte, et une fiche de quelques champs
//! prend bien moins de mémoire.

use crate::exact::Exact;
use crate::grand::Grand;
use crate::internes::Interne;
use crate::valeurs::{identite, ordre_mixte, Valeur, AFFICHAGE_MAX, ELEMENTS_MAX};
use std::cmp::Ordering;
use std::collections::hash_map::RandomState;
use std::hash::BuildHasher;
use std::rc::Rc;
use std::sync::OnceLock;
use Valeur::{Booleen, Decimal, Entier, Rien, Texte};

/// Nombre maximal d'éléments dans un tuple qui sert de clé.
const CLE_MAX: usize = 100_000;
/// Nombre d'entrées, trous compris, jusqu'où aucune table n'est construite.
const PETIT: usize = 8;

/// Clé de dictionnaire. `1` et `1.0` sont égaux, donc c'est la même clé.
#[derive(Clone, PartialEq, Eq)]
pub enum Cle {
    Rien,
    Booleen(bool),
    Entier(i64),
    /// Entier de plus de 64 bits.
    Grand(Rc<Grand>),
    /// Représentation binaire d'un décimal sans équivalent entier.
    Decimal(u64),
    /// Nombre exact, sans zéros finaux, qu'aucun autre nombre n'égale.
    Exact(Rc<Exact>),
    Texte(Rc<String>),
    Tuple(Vec<Cle>),
    /// Fonction, classe, objet ou module : égal à lui seul.
    Adresse(*const ()),
    Interne(Interne),
}

impl std::hash::Hash for Cle {
    fn hash<H: std::hash::Hasher>(&self, etat: &mut H) {
        etat.write_u32(self.empreinte());
    }
}

impl Cle {
    /// `None` si la valeur peut changer (liste, dictionnaire) ou n'a pas
    /// d'égalité utile : elle ne peut pas servir de clé.
    pub fn depuis(v: &Valeur) -> Option<Self> {
        Self::a(v, 0, &mut { CLE_MAX }, false)
    }

    /// Clé d'une valeur déjà acceptée dans un dictionnaire. Depuis, un objet a
    /// pu déménager dans Python : il garde son adresse, donc sa place.
    fn rangee(v: &Valeur) -> Self {
        Self::a(v, 0, &mut { CLE_MAX }, true).unwrap_or(Self::Rien)
    }

    /// `reste` compte les éléments : un tuple qui contient deux fois le même,
    /// lui-même double, et ainsi de suite, grandirait sans mesure.
    fn a(v: &Valeur, profondeur: usize, reste: &mut usize, rangee: bool) -> Option<Self> {
        *reste = reste.checked_sub(1)?;
        Some(match v {
            Rien => Self::Rien,
            Booleen(b) => Self::Booleen(*b),
            Entier(n) => Self::Entier(*n),
            Valeur::Grand(n) => Self::Grand(n.clone()),
            Decimal(d) => Self::decimale(*d),
            Valeur::Exact(x) => Self::exacte(x),
            Texte(t) => Self::Texte(t.clone()),
            Valeur::Tuple(t) if profondeur < AFFICHAGE_MAX => Self::Tuple(
                t.0.iter()
                    .map(|e| Self::a(e, profondeur + 1, reste, rangee))
                    .collect::<Option<_>>()?,
            ),
            Valeur::Interne(i) => Self::Interne(*i),
            // Une classe qui dit quand deux objets sont égaux : les ranger
            // chacun à son adresse donnerait deux clés à deux objets égaux.
            Valeur::Objet(o) if !rangee && o.classe.membre("__eq__").is_some() => return None,
            _ if v.est_ailleurs() && !rangee => return None,
            _ => Self::Adresse(identite(v)?),
        })
    }

    fn exacte(x: &Exact) -> Self {
        let reduit = x.reduit();
        if reduit.decimales() == 0 {
            return Self::entiere(reduit.unites().into());
        }
        match x.binaire() {
            Some(d) => Self::Decimal(d.to_bits()),
            None => Self::Exact(Rc::new(reduit)),
        }
    }

    fn entiere(n: Grand) -> Self {
        match n.petit() {
            Some(n) => Self::Entier(n),
            None => Self::Grand(Rc::new(n)),
        }
    }

    fn decimale(d: f64) -> Self {
        match ordre_mixte(d as i64, d) {
            Ordering::Equal => Self::Entier(d as i64),
            // Au-delà de 2^63, un décimal est toujours entier.
            _ if d.abs() >= 9_223_372_036_854_775_808.0 => {
                Grand::depuis_decimal(d).map_or(Self::Decimal(d.to_bits()), Self::entiere)
            }
            _ => Self::Decimal(d.to_bits()),
        }
    }

    /// Vrai si `v`, la clé d'une entrée, est cette clé. Rien n'est alloué.
    #[inline]
    fn designe(&self, v: &Valeur) -> bool {
        match (self, v) {
            (Self::Texte(a), Texte(b)) => Rc::ptr_eq(a, b) || a == b,
            (Self::Entier(a), Entier(b)) => a == b,
            (Self::Grand(a), Valeur::Grand(b)) => a == b,
            (_, Decimal(d)) => *self == Self::decimale(*d),
            (_, Valeur::Exact(x)) => *self == Self::exacte(x),
            (Self::Booleen(a), Booleen(b)) => a == b,
            (Self::Rien, Rien) => true,
            (Self::Interne(a), Valeur::Interne(b)) => a == b,
            (Self::Tuple(a), Valeur::Tuple(b)) => {
                a.len() == b.0.len() && a.iter().zip(&b.0).all(|(a, b)| a.designe(b))
            }
            (Self::Adresse(a), _) => identite(v) == Some(*a),
            _ => false,
        }
    }

    fn empreinte(&self) -> u32 {
        self.empreinte_avec(secret())
    }

    fn empreinte_avec(&self, secret: (u64, u64)) -> u32 {
        reduire(self.melanger(secret.0, secret.1))
    }

    fn melanger(&self, h: u64, facteur: u64) -> u64 {
        match self {
            Self::Entier(n) => plier(h ^ *n as u64, facteur),
            Self::Texte(t) => melanger_texte(t, h, facteur),
            Self::Grand(n) => n
                .morceaux()
                .iter()
                .fold(plier(h ^ u64::from(n.est_negatif()), facteur), |h, m| {
                    plier(h ^ u64::from(*m), facteur)
                }),
            Self::Rien => plier(h ^ 1, facteur),
            Self::Booleen(b) => plier(h ^ (2 + u64::from(*b)), facteur),
            Self::Decimal(bits) => plier(h ^ bits, facteur),
            Self::Exact(x) => {
                let n = x.unites();
                plier(plier(h ^ n as u64, facteur) ^ (n >> 64) as u64, facteur)
            }
            Self::Adresse(a) => plier(h ^ *a as usize as u64, facteur),
            Self::Interne(i) => plier(h ^ *i as u64, facteur),
            Self::Tuple(cles) => cles
                .iter()
                .fold(plier(h ^ cles.len() as u64, facteur), |h, c| {
                    c.melanger(h.rotate_left(7), facteur)
                }),
        }
    }
}

/// Multiplie en 128 bits et réunit les deux moitiés : chaque bit de l'entrée
/// agit sur tous ceux du résultat.
#[inline]
fn plier(a: u64, b: u64) -> u64 {
    let produit = u128::from(a) * u128::from(b);
    produit as u64 ^ (produit >> 64) as u64
}

/// Avec certains secrets, un seul pli laisse des clés régulières trop proches ;
/// le second les sépare quel que soit le tirage.
#[inline]
fn reduire(h: u64) -> u32 {
    let h = plier(h, 0x9E37_79B9_7F4A_7C15);
    (h ^ (h >> 32)) as u32
}

#[inline]
fn melanger_texte(t: &str, h: u64, facteur: u64) -> u64 {
    let mut h = h ^ t.len() as u64;
    let (morceaux, reste) = t.as_bytes().as_chunks::<8>();
    for m in morceaux {
        h = plier(h ^ u64::from_le_bytes(*m), facteur);
    }
    let mut fin = 0;
    for (rang, octet) in reste.iter().enumerate() {
        fin |= u64::from(*octet) << (8 * rang);
    }
    plier(h ^ fin, facteur).rotate_left(23)
}

/// Nombres tirés au lancement. Sans eux, un visiteur malveillant pourrait
/// envoyer des clés choisies pour tomber toutes à la même place.
fn secret() -> (u64, u64) {
    static SECRET: OnceLock<(u64, u64)> = OnceLock::new();
    *SECRET.get_or_init(|| {
        let hasard = RandomState::new();
        (hasard.hash_one(1_u8), hasard.hash_one(2_u8) | 1)
    })
}

/// Place de la table : empreinte de la clé, et rang de l'entrée.
type Place = (u32, u32);
const VIDE: u32 = u32::MAX;
/// Une clé retirée laisse une marque : une autre a pu être placée plus loin.
const RETIREE: u32 = u32::MAX - 1;

/// Dictionnaire qui garde l'ordre d'insertion.
#[derive(Default)]
pub struct Dico {
    /// Une entrée retirée laisse un trou, comblé de temps en temps.
    entrees: Vec<Option<(Valeur, Valeur)>>,
    /// Vide tant que le dictionnaire est petit ; sinon, une puissance de deux.
    table: Box<[Place]>,
    longueur: usize,
}

impl Dico {
    pub fn longueur(&self) -> usize {
        self.longueur
    }

    pub fn obtenir(&self, cle: &Cle) -> Option<&Valeur> {
        let rang = self.rang(cle, &mut None)?;
        self.entrees[rang].as_ref().map(|(_, v)| v)
    }

    /// Valeur dont la clé est celle d'une entrée d'un autre dictionnaire.
    pub fn homologue(&self, cle: &Valeur) -> Option<&Valeur> {
        self.obtenir(&Cle::rangee(cle))
    }

    /// Fiche dont les clés, des textes ou des entiers tous différents, sont
    /// connues d'avance : rien n'est à comparer, et la place prise est juste.
    pub(crate) fn fiche(cles: &[Valeur], valeurs: impl Iterator<Item = Valeur>) -> Self {
        debug_assert!(cles.len() <= PETIT);
        let mut entrees = Vec::with_capacity(cles.len());
        entrees.extend(cles.iter().cloned().zip(valeurs).map(Some));
        Self {
            longueur: entrees.len(),
            entrees,
            table: Box::default(),
        }
    }

    /// Nombre d'entrées jusqu'où [`Dico::fiche`] sert.
    pub(crate) const FICHE_MAX: usize = PETIT;

    /// Cherche une clé sans la copier. Le premier `None` dit qu'elle n'est ni
    /// un texte ni un entier : elle demande une [`Cle`].
    #[inline]
    pub(crate) fn lire(&self, cle: &Valeur) -> Option<Option<&Valeur>> {
        let rang = self.rang_direct(cle, &mut None)?;
        Some(rang.and_then(|r| self.entrees[r].as_ref()).map(|(_, v)| v))
    }

    /// Range une valeur sous une clé lue sans la copier, et renvoie celle
    /// qu'elle remplace. Rend `valeur` si la clé demande une [`Cle`], ou si le
    /// dictionnaire est plein.
    #[inline]
    pub(crate) fn ranger(
        &mut self,
        cle: &Valeur,
        valeur: Valeur,
    ) -> Result<Option<Valeur>, Valeur> {
        let mut empreinte = None;
        let Some(rang) = self.rang_direct(cle, &mut empreinte) else {
            return Err(valeur);
        };
        if let Some(rang) = rang {
            if let Some((_, place)) = &mut self.entrees[rang] {
                return Ok(Some(std::mem::replace(place, valeur)));
            }
        }
        if self.longueur >= ELEMENTS_MAX {
            return Err(valeur);
        }
        self.ajouter(cle.clone(), valeur, empreinte);
        Ok(None)
    }

    /// Rang d'une clé courante, lue sur place.
    #[inline]
    fn rang_direct(&self, cle: &Valeur, empreinte: &mut Option<u32>) -> Option<Option<usize>> {
        match cle {
            Texte(t) => Some(self.trouver(
                || {
                    let (h, facteur) = secret();
                    reduire(melanger_texte(t, h, facteur))
                },
                |c| matches!(c, Texte(autre) if Rc::ptr_eq(t, autre) || t == autre),
                empreinte,
            )),
            Entier(n) => Some(self.trouver(
                || Cle::Entier(*n).empreinte(),
                |c| match c {
                    Entier(autre) => n == autre,
                    // `1.0` est la même clé que `1`.
                    Decimal(_) | Valeur::Exact(_) => Cle::Entier(*n).designe(c),
                    _ => false,
                },
                empreinte,
            )),
            _ => None,
        }
    }

    /// Rang de l'entrée. `empreinte` reçoit celle de la clé, si elle a servi.
    #[inline]
    fn rang(&self, cle: &Cle, empreinte: &mut Option<u32>) -> Option<usize> {
        self.trouver(|| cle.empreinte(), |c| cle.designe(c), empreinte)
    }

    #[inline]
    fn trouver(
        &self,
        hacher: impl FnOnce() -> u32,
        designe: impl Fn(&Valeur) -> bool,
        empreinte: &mut Option<u32>,
    ) -> Option<usize> {
        if self.table.is_empty() {
            return self
                .entrees
                .iter()
                .position(|e| matches!(e, Some((c, _)) if designe(c)));
        }
        let h = hacher();
        *empreinte = Some(h);
        let place = self.place(h, designe)?;
        Some(self.table[place].1 as usize)
    }

    /// Place de la clé dans la table.
    #[inline]
    fn place(&self, h: u32, designe: impl Fn(&Valeur) -> bool) -> Option<usize> {
        let masque = self.table.len() - 1;
        let mut place = h as usize & masque;
        // La table a toujours des places vides : la boucle se termine.
        loop {
            let (autre, rang) = self.table[place];
            if rang == VIDE {
                return None;
            }
            if autre == h && rang != RETIREE {
                if let Some((c, _)) = &self.entrees[rang as usize] {
                    if designe(c) {
                        return Some(place);
                    }
                }
            }
            place = (place + 1) & masque;
        }
    }

    /// Range `valeur` et renvoie celle qu'elle remplace.
    pub fn inserer(&mut self, cle: Cle, originale: Valeur, valeur: Valeur) -> Option<Valeur> {
        let mut empreinte = None;
        if let Some(rang) = self.rang(&cle, &mut empreinte) {
            if let Some((_, place)) = &mut self.entrees[rang] {
                return Some(std::mem::replace(place, valeur));
            }
        }
        self.ajouter(originale, valeur, empreinte);
        None
    }

    /// Ajoute une clé absente. `empreinte` est la sienne, si elle est connue.
    fn ajouter(&mut self, cle: Valeur, valeur: Valeur, empreinte: Option<u32>) {
        // Les marques comptent comme des entrées : il y en a au plus autant
        // que de trous.
        let table_pleine = self.entrees.len() + 1 > self.table.len() / 4 * 3;
        if self.entrees.len() >= PETIT && table_pleine {
            self.agrandir();
        }
        let rang = self.entrees.len();
        self.longueur += 1;
        if !self.table.is_empty() {
            let h = empreinte.unwrap_or_else(|| Cle::rangee(&cle).empreinte());
            poser(&mut self.table, h, rang as u32);
        }
        self.entrees.push(Some((cle, valeur)));
    }

    /// Comble les trous et reconstruit la table, avec de la place pour la
    /// suite.
    fn agrandir(&mut self) {
        let empreintes = self.empreintes();
        self.entrees.retain(Option::is_some);
        if self.longueur < PETIT {
            self.table = Box::default();
            return;
        }
        let taille = ((self.longueur + 1) * 2).next_power_of_two();
        self.table = vec![(0, VIDE); taille].into_boxed_slice();
        for (rang, h) in empreintes.into_iter().enumerate() {
            poser(&mut self.table, h, rang as u32);
        }
    }

    /// Empreinte de chaque clé, dans l'ordre des entrées. La table les connaît
    /// déjà, si elle existe.
    fn empreintes(&self) -> Vec<u32> {
        if self.table.is_empty() {
            return self
                .paires()
                .map(|(c, _)| Cle::rangee(c).empreinte())
                .collect();
        }
        let mut par_rang = vec![0; self.entrees.len()];
        for (h, rang) in &self.table {
            if *rang < RETIREE {
                par_rang[*rang as usize] = *h;
            }
        }
        let gardees = self.entrees.iter().zip(par_rang);
        gardees.filter(|(e, _)| e.is_some()).map(|e| e.1).collect()
    }

    pub fn retirer(&mut self, cle: &Cle) -> Option<Valeur> {
        let rang = if self.table.is_empty() {
            self.rang(cle, &mut None)?
        } else {
            let place = self.place(cle.empreinte(), |c| cle.designe(c))?;
            std::mem::replace(&mut self.table[place].1, RETIREE) as usize
        };
        let retiree = self.entrees[rang].take().map(|(_, v)| v);
        self.longueur -= 1;
        if self.entrees.len() > 32 && self.longueur * 2 < self.entrees.len() {
            self.agrandir();
        }
        retiree
    }

    pub fn paires(&self) -> impl Iterator<Item = &(Valeur, Valeur)> {
        self.entrees.iter().flatten()
    }

    pub fn copier(&self) -> Self {
        Self {
            entrees: self.entrees.clone(),
            table: self.table.clone(),
            longueur: self.longueur,
        }
    }

    /// Retire tout et le confie à `pile`.
    pub(crate) fn vider_dans(&mut self, pile: &mut Vec<Valeur>) {
        self.table = Box::default();
        self.longueur = 0;
        for (cle, valeur) in self.entrees.drain(..).flatten() {
            pile.push(cle);
            pile.push(valeur);
        }
    }
}

/// Écrit une clé qui n'est pas encore dans la table.
fn poser(table: &mut [Place], h: u32, rang: u32) {
    let masque = table.len() - 1;
    let mut place = h as usize & masque;
    while table[place].1 != VIDE {
        place = (place + 1) & masque;
    }
    table[place] = (h, rang);
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::collections::HashMap;

    fn cle(v: &Valeur) -> Cle {
        Cle::depuis(v).unwrap_or(Cle::Rien)
    }

    /// Une même suite d'opérations tirées au hasard doit donner le même
    /// contenu, dans le même ordre, qu'un modèle simple et lent.
    #[test]
    fn se_comporte_comme_un_modele() {
        let mut graine = 0x9E37_79B9_7F4A_7C15_u64;
        let mut tirer = |n: u64| {
            graine ^= graine << 13;
            graine ^= graine >> 7;
            graine ^= graine << 17;
            graine % n
        };
        for etendue in [3, 9, 20, 300, 5_000] {
            let mut dico = Dico::default();
            let mut rangs: HashMap<String, usize> = HashMap::new();
            let mut modele: Vec<Option<(String, i64)>> = Vec::new();
            for tour in 0..20_000_i64 {
                let n = tirer(etendue) as i64;
                let v = match n % 5 {
                    0 => Valeur::texte(format!("clé numéro {n}")),
                    1 => Decimal(n as f64 / 2.0),
                    2 => Valeur::tuple(vec![Entier(n), Valeur::texte("x")]),
                    3 => Booleen(n % 2 == 0),
                    _ => Entier(n),
                };
                let nom = v.representation().replace(".0", "");
                let attendue = rangs.get(&nom).and_then(|r| modele[*r].clone());
                let trouvee = match dico.obtenir(&cle(&v)) {
                    Some(Entier(n)) => Some(*n),
                    _ => None,
                };
                // La lecture sans copie répond comme l'autre.
                if let Some(directe) = dico.lire(&v) {
                    let directe = directe.map(Valeur::representation);
                    assert_eq!(directe, trouvee.map(|n| n.to_string()), "{nom}");
                }
                assert_eq!(trouvee, attendue.map(|a| a.1), "{nom}");
                // Les phases de retrait font apparaître les trous.
                if tirer(10) < if tour / 2_000 % 2 == 0 { 2 } else { 8 } {
                    let retiree = dico.retirer(&cle(&v)).is_some();
                    let rang = rangs.remove(&nom);
                    assert_eq!(retiree, rang.is_some());
                    if let Some(rang) = rang {
                        modele[rang] = None;
                    }
                } else {
                    if tour % 2 == 0 || dico.ranger(&v, Entier(tour)).is_err() {
                        dico.inserer(cle(&v), v, Entier(tour));
                    }
                    match rangs.get(&nom) {
                        Some(rang) => modele[*rang] = Some((nom, tour)),
                        None => {
                            rangs.insert(nom.clone(), modele.len());
                            modele.push(Some((nom, tour)));
                        }
                    }
                }
                assert_eq!(dico.longueur(), rangs.len());
            }
            let obtenu: Vec<String> = dico
                .paires()
                .map(|(c, v)| format!("{}={v:?}", c.representation().replace(".0", "")))
                .collect();
            let voulu: Vec<String> = modele
                .iter()
                .flatten()
                .map(|(c, v)| format!("{c}={v}"))
                .collect();
            assert_eq!(obtenu, voulu);
        }
    }

    #[test]
    fn un_entier_et_son_decimal_sont_la_meme_cle() {
        for nombre in [0, PETIT as i64 + 5] {
            let mut dico = Dico::default();
            for n in 0..nombre {
                dico.inserer(Cle::Entier(100 + n), Entier(100 + n), Rien);
            }
            dico.inserer(cle(&Entier(1)), Entier(1), Entier(10));
            let ancienne = dico.inserer(cle(&Decimal(1.0)), Decimal(1.0), Entier(20));
            assert!(matches!(ancienne, Some(Entier(10))));
            assert!(dico.obtenir(&cle(&Booleen(true))).is_none());
            assert!(dico.obtenir(&cle(&Decimal(1.5))).is_none());
        }
    }

    /// Des clés régulières ne doivent pas s'entasser aux mêmes places.
    #[test]
    fn les_empreintes_se_repartissent() {
        for tirage in 0..20_u64 {
            let hasard = RandomState::new();
            let secret = (hasard.hash_one(tirage), hasard.hash_one(!tirage) | 1);
            for pas in [1_i64, 8, 1024, 1 << 32, 1 << 48] {
                let mut places = std::collections::HashSet::new();
                for n in 0..4096 {
                    places.insert(Cle::Entier(n * pas).empreinte_avec(secret) & 8191);
                }
                // Un tirage parfait en occuperait environ 3 220.
                assert!(places.len() > 3_050, "pas {pas} : {}", places.len());
            }
        }
    }
}
