//! Entiers plus grands que 64 bits, sans aucun paquet extérieur.
//!
//! Un entier de Feron est rangé en 64 bits tant qu'il y tient, et ici sinon :
//! [`Grand::en_valeur`] choisit. Un programme ne voit qu'un seul type,
//! `entier`.
//!
//! Le nombre est coupé en morceaux de 32 bits, le plus faible en premier, sans
//! morceau nul à la fin. Le signe est à part, et zéro n'est pas négatif.

use crate::exact::Exact;
use crate::valeurs::Valeur;
use std::cmp::Ordering;
use std::fmt;
use std::rc::Rc;

/// Taille maximale, soit environ 301 000 chiffres. Au-delà, un seul calcul
/// prendrait trop de temps.
pub const BITS_MAX: usize = 1_000_000;

/// Ce que disent les erreurs qui la rencontrent.
pub(crate) const LIMITE: &str =
    "un entier a au plus un million de bits, soit environ 301 000 chiffres";

const MILLIARD: u32 = 1_000_000_000;

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Grand {
    negatif: bool,
    morceaux: Vec<u32>,
}

/// Le résultat dépasse [`BITS_MAX`].
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct TropGrand;

type Calcul = Result<Grand, TropGrand>;

// --- Calculs sur les morceaux, sans signe -----------------------------------

fn tailler(m: &mut Vec<u32>) {
    while m.last() == Some(&0) {
        m.pop();
    }
}

fn comparer(a: &[u32], b: &[u32]) -> Ordering {
    let tailles = a.len().cmp(&b.len());
    tailles.then_with(|| a.iter().rev().cmp(b.iter().rev()))
}

fn ajouter(a: &[u32], b: &[u32]) -> Vec<u32> {
    let (long, court) = if a.len() < b.len() { (b, a) } else { (a, b) };
    let mut somme = Vec::with_capacity(long.len() + 1);
    let mut retenue = 0;
    for (i, x) in long.iter().enumerate() {
        let t = u64::from(*x) + u64::from(court.get(i).copied().unwrap_or(0)) + retenue;
        somme.push(t as u32);
        retenue = t >> 32;
    }
    if retenue > 0 {
        somme.push(retenue as u32);
    }
    somme
}

/// `a - b`, avec a ≥ b.
fn soustraire(a: &[u32], b: &[u32]) -> Vec<u32> {
    let mut difference = Vec::with_capacity(a.len());
    let mut retenue = false;
    for (i, x) in a.iter().enumerate() {
        let (d, r1) = x.overflowing_sub(b.get(i).copied().unwrap_or(0));
        let (d, r2) = d.overflowing_sub(u32::from(retenue));
        difference.push(d);
        retenue = r1 || r2;
    }
    tailler(&mut difference);
    difference
}

fn multiplier(a: &[u32], b: &[u32]) -> Vec<u32> {
    let mut produit = vec![0; a.len() + b.len()];
    for (i, x) in a.iter().enumerate() {
        let mut retenue = 0;
        for (place, y) in produit[i..].iter_mut().zip(b) {
            let t = u64::from(*x) * u64::from(*y) + u64::from(*place) + retenue;
            *place = t as u32;
            retenue = t >> 32;
        }
        produit[i + b.len()] = retenue as u32;
    }
    tailler(&mut produit);
    produit
}

/// Divise sur place par un seul morceau et renvoie le reste.
fn diviser_par(m: &mut Vec<u32>, d: u32) -> u32 {
    let mut reste = 0;
    for x in m.iter_mut().rev() {
        let t = reste << 32 | u64::from(*x);
        *x = (t / u64::from(d)) as u32;
        reste = t % u64::from(d);
    }
    tailler(m);
    reste as u32
}

fn vers_la_gauche(m: &[u32], n: usize) -> Vec<u32> {
    if m.is_empty() {
        return Vec::new();
    }
    let mut decale = vec![0; n / 32];
    let n = n % 32;
    let mut retenue = 0;
    for x in m {
        let t = u64::from(*x) << n | retenue;
        decale.push(t as u32);
        retenue = t >> 32;
    }
    decale.push(retenue as u32);
    tailler(&mut decale);
    decale
}

/// Le nombre sans ses `n` derniers bits, et s'il y avait un 1 parmi eux.
fn vers_la_droite(m: &[u32], n: usize) -> (Vec<u32>, bool) {
    let (entiers, n) = (n / 32, n % 32);
    if entiers >= m.len() {
        return (Vec::new(), !m.is_empty());
    }
    let (partis, restent) = m.split_at(entiers);
    let perdus = partis.iter().any(|x| *x != 0) || restent[0] & ((1 << n) - 1) != 0;
    let mut decale: Vec<u32> = (0..restent.len())
        .map(|i| {
            let haut = u64::from(restent.get(i + 1).copied().unwrap_or(0));
            ((haut << 32 | u64::from(restent[i])) >> n) as u32
        })
        .collect();
    tailler(&mut decale);
    (decale, perdus)
}

fn bits(m: &[u32]) -> usize {
    m.last()
        .map_or(0, |x| m.len() * 32 - x.leading_zeros() as usize)
}

/// Quotient et reste : l'algorithme D de Knuth. `b` n'est pas nul.
fn diviser(a: &[u32], b: &[u32]) -> (Vec<u32>, Vec<u32>) {
    if comparer(a, b).is_lt() {
        return (Vec::new(), a.to_vec());
    }
    if let [d] = b {
        let mut quotient = a.to_vec();
        let mut reste = vec![diviser_par(&mut quotient, *d)];
        tailler(&mut reste);
        return (quotient, reste);
    }
    // Avec un premier bit à 1, le chiffre estimé dépasse le vrai d'au plus 2.
    let decalage = b[b.len() - 1].leading_zeros() as usize;
    let b = vers_la_gauche(b, decalage);
    let mut a = vers_la_gauche(a, decalage);
    a.push(0);
    let n = b.len();
    let (premier, second) = (u64::from(b[n - 1]), u64::from(b[n - 2]));
    let mut quotient = vec![0; a.len() - n];
    for j in (0..quotient.len()).rev() {
        let haut = u64::from(a[j + n]) << 32 | u64::from(a[j + n - 1]);
        let (mut q, mut r) = (haut / premier, haut % premier);
        while q >> 32 != 0 || q * second > (r << 32 | u64::from(a[j + n - 2])) {
            q -= 1;
            r += premier;
            if r >> 32 != 0 {
                break;
            }
        }
        let (mut retenue, mut emprunt) = (0, false);
        for (i, y) in b.iter().chain([&0]).enumerate() {
            let t = q * u64::from(*y) + retenue;
            retenue = t >> 32;
            let (d, r1) = a[i + j].overflowing_sub(t as u32);
            let (d, r2) = d.overflowing_sub(u32::from(emprunt));
            a[i + j] = d;
            emprunt = r1 || r2;
        }
        if emprunt {
            // Une fois de trop : on rend un diviseur.
            q -= 1;
            let mut retenue = 0;
            for (i, y) in b.iter().chain([&0]).enumerate() {
                let t = u64::from(a[i + j]) + u64::from(*y) + retenue;
                a[i + j] = t as u32;
                retenue = t >> 32;
            }
        }
        quotient[j] = q as u32;
    }
    tailler(&mut quotient);
    tailler(&mut a);
    (quotient, vers_la_droite(&a, decalage).0)
}

// --- Nombres avec leur signe ------------------------------------------------

impl Grand {
    fn nouveau(negatif: bool, mut morceaux: Vec<u32>) -> Self {
        tailler(&mut morceaux);
        Self {
            negatif: negatif && !morceaux.is_empty(),
            morceaux,
        }
    }

    fn mesure(self) -> Calcul {
        if self.bits() > BITS_MAX {
            return Err(TropGrand);
        }
        Ok(self)
    }

    /// La valeur de Feron : sur 64 bits dès que le nombre y tient.
    pub fn en_valeur(self) -> Valeur {
        match self.petit() {
            Some(n) => Valeur::Entier(n),
            None => Valeur::Grand(Rc::new(self)),
        }
    }

    pub fn petit(&self) -> Option<i64> {
        self.moyen().and_then(|n| i64::try_from(n).ok())
    }

    /// Le nombre sur 128 bits, s'il y tient.
    pub fn moyen(&self) -> Option<i128> {
        if self.bits() > 127 {
            return None;
        }
        let morceaux = self.morceaux.iter().rev();
        let n = morceaux.fold(0, |n: i128, x| n << 32 | i128::from(*x));
        Some(if self.negatif { -n } else { n })
    }

    /// Lit des chiffres, avec ou sans signe. `None` si ce n'en sont pas.
    pub fn lire(texte: &str) -> Option<Calcul> {
        let (negatif, chiffres) = match texte.strip_prefix('-') {
            Some(suite) => (true, suite),
            None => (false, texte.strip_prefix('+').unwrap_or(texte)),
        };
        if chiffres.is_empty() || !chiffres.bytes().all(|c| c.is_ascii_digit()) {
            return None;
        }
        let chiffres = chiffres.trim_start_matches('0').as_bytes();
        // Un chiffre vaut plus de trois bits.
        if chiffres.len() > BITS_MAX / 3 {
            return Some(Err(TropGrand));
        }
        let mut morceaux: Vec<u32> = Vec::with_capacity(chiffres.len() / 9 + 1);
        let (debut, suite) = chiffres.split_at(chiffres.len() % 9);
        for groupe in std::iter::once(debut).chain(suite.chunks(9)) {
            let mut retenue = groupe.iter().fold(0, |n, c| n * 10 + u64::from(c - b'0'));
            for x in &mut morceaux {
                let t = u64::from(*x) * u64::from(MILLIARD) + retenue;
                *x = t as u32;
                retenue = t >> 32;
            }
            if retenue > 0 {
                morceaux.push(retenue as u32);
            }
        }
        Some(Self::nouveau(negatif, morceaux).mesure())
    }

    /// La partie entière d'un décimal, exactement. `None` s'il est infini.
    pub fn depuis_decimal(d: f64) -> Option<Self> {
        if !d.is_finite() {
            return None;
        }
        let ecrit = d.abs().to_bits();
        let (exposant, fraction) = ((ecrit >> 52) as usize, ecrit & ((1 << 52) - 1));
        // Sous 2^52 il reste des chiffres après le point, à couper.
        let entiere = match exposant {
            0..1023 => 0,
            1023..1075 => (fraction | 1 << 52) >> (1075 - exposant),
            _ => fraction | 1 << 52,
        };
        let morceaux = [entiere as u32, (entiere >> 32) as u32];
        let morceaux = vers_la_gauche(&morceaux, exposant.saturating_sub(1075));
        Some(Self::nouveau(d < 0.0, morceaux))
    }

    pub fn est_negatif(&self) -> bool {
        self.negatif
    }

    /// Comparaison avec zéro.
    pub fn signe(&self) -> Ordering {
        match (self.negatif, self.est_zero()) {
            (true, _) => Ordering::Less,
            (_, true) => Ordering::Equal,
            _ => Ordering::Greater,
        }
    }

    pub fn est_zero(&self) -> bool {
        self.morceaux.is_empty()
    }

    /// Nombre de bits, sans le signe.
    pub fn bits(&self) -> usize {
        bits(&self.morceaux)
    }

    pub(crate) fn morceaux(&self) -> &[u32] {
        &self.morceaux
    }

    pub fn oppose(&self) -> Self {
        Self::nouveau(!self.negatif, self.morceaux.clone())
    }

    pub fn absolu(&self) -> Self {
        Self::nouveau(false, self.morceaux.clone())
    }

    pub fn plus(&self, autre: &Self) -> Calcul {
        let (a, b) = (&self.morceaux, &autre.morceaux);
        if self.negatif == autre.negatif {
            return Self::nouveau(self.negatif, ajouter(a, b)).mesure();
        }
        Ok(match comparer(a, b) {
            Ordering::Less => Self::nouveau(autre.negatif, soustraire(b, a)),
            _ => Self::nouveau(self.negatif, soustraire(a, b)),
        })
    }

    pub fn moins(&self, autre: &Self) -> Calcul {
        self.plus(&autre.oppose())
    }

    pub fn fois(&self, autre: &Self) -> Calcul {
        // Le produit a autant de bits que les deux nombres ensemble, ou un de
        // moins.
        if self.bits() + autre.bits() > BITS_MAX + 1 {
            return Err(TropGrand);
        }
        let produit = multiplier(&self.morceaux, &autre.morceaux);
        Self::nouveau(self.negatif != autre.negatif, produit).mesure()
    }

    /// Quotient arrondi vers le bas, et reste du signe du diviseur, comme pour
    /// les petits entiers. `None` si le diviseur est nul.
    pub fn quotient_et_reste(&self, autre: &Self) -> Option<(Self, Self)> {
        if autre.est_zero() {
            return None;
        }
        let (mut quotient, mut reste) = diviser(&self.morceaux, &autre.morceaux);
        if self.negatif != autre.negatif && !reste.is_empty() {
            quotient = ajouter(&quotient, &[1]);
            reste = soustraire(&autre.morceaux, &reste);
        }
        Some((
            Self::nouveau(self.negatif != autre.negatif, quotient),
            Self::nouveau(autre.negatif, reste),
        ))
    }

    pub fn puissance(&self, exposant: &Self) -> Calcul {
        if exposant.est_zero() {
            return Ok(Self::from(1));
        }
        if self.bits() < 2 {
            // -1, 0 ou 1.
            let impair = exposant.morceaux[0] % 2 == 1;
            return Ok(if impair { self.clone() } else { self.absolu() });
        }
        let n = exposant.petit().and_then(|n| usize::try_from(n).ok());
        let n = n.ok_or(TropGrand)?;
        // Le résultat a au moins autant de bits : inutile de le calculer.
        if (self.bits() - 1).saturating_mul(n) >= BITS_MAX {
            return Err(TropGrand);
        }
        let mut resultat = vec![1];
        for rang in (0..usize::BITS - n.leading_zeros()).rev() {
            resultat = multiplier(&resultat, &resultat);
            if n >> rang & 1 == 1 {
                resultat = multiplier(&resultat, &self.morceaux);
            }
        }
        Self::nouveau(self.negatif && n % 2 == 1, resultat).mesure()
    }

    /// `a << n`
    pub fn a_gauche(&self, n: &Self) -> Calcul {
        if self.est_zero() {
            return Ok(self.clone());
        }
        let n = n.petit().and_then(|n| usize::try_from(n).ok());
        let n = n.filter(|n| *n < BITS_MAX).ok_or(TropGrand)?;
        Self::nouveau(self.negatif, vers_la_gauche(&self.morceaux, n)).mesure()
    }

    /// `a >> n`, arrondi vers le bas.
    pub fn a_droite(&self, n: &Self) -> Self {
        let n = n.petit().and_then(|n| usize::try_from(n).ok());
        let (reste, perdus) = vers_la_droite(&self.morceaux, n.unwrap_or(usize::MAX));
        Self::nouveau(
            self.negatif,
            match self.negatif && perdus {
                true => ajouter(&reste, &[1]),
                false => reste,
            },
        )
    }

    /// `~a`, soit `-a - 1`.
    pub fn inverse(&self) -> Self {
        let un = [1];
        match self.negatif {
            true => Self::nouveau(false, soustraire(&self.morceaux, &un)),
            false => Self::nouveau(true, ajouter(&self.morceaux, &un)),
        }
    }

    /// Le nombre en complément à deux, sur `taille` morceaux.
    fn complement(&self, taille: usize) -> Vec<u32> {
        // `-a` s'écrit `~(a - 1)` : les bits de `~a` d'un nombre négatif.
        let mut m = match self.negatif {
            true => self.inverse().morceaux,
            false => self.morceaux.clone(),
        };
        m.resize(taille, 0);
        if self.negatif {
            m.iter_mut().for_each(|x| *x = !*x);
        }
        m
    }

    fn depuis_complement(mut m: Vec<u32>) -> Self {
        if m.last().is_none_or(|x| x >> 31 == 0) {
            return Self::nouveau(false, m);
        }
        m.iter_mut().for_each(|x| *x = !*x);
        Self::nouveau(false, m).inverse()
    }

    /// `&`, `|` ou `^`, bit à bit : un nombre négatif a une infinité de 1
    /// devant lui.
    pub fn bit_a_bit(&self, autre: &Self, f: impl Fn(u32, u32) -> u32) -> Self {
        let taille = self.morceaux.len().max(autre.morceaux.len()) + 1;
        let (a, b) = (self.complement(taille), autre.complement(taille));
        Self::depuis_complement(a.iter().zip(&b).map(|(a, b)| f(*a, *b)).collect())
    }

    /// Octets en complément à deux, le plus faible en premier.
    pub fn octets(&self) -> Vec<u8> {
        let m = self.complement(self.morceaux.len() + 1);
        m.iter().flat_map(|x| x.to_le_bytes()).collect()
    }

    /// L'inverse d'[`Grand::octets`].
    pub fn depuis_octets(octets: &[u8]) -> Self {
        let vide = match octets.last() {
            Some(o) if o >> 7 == 1 => 0xFF,
            _ => 0,
        };
        let morceau = |c: &[u8]| {
            let mut m = [vide; 4];
            m[..c.len()].copy_from_slice(c);
            u32::from_le_bytes(m)
        };
        Self::depuis_complement(octets.chunks(4).map(morceau).collect())
    }

    /// `a / b`, arrondi une seule fois au décimal le plus proche. `None` si le
    /// résultat dépasse la capacité d'un décimal ; `b` n'est pas nul.
    pub fn rapport(&self, autre: &Self) -> Option<f64> {
        // Le quotient garde de 65 à 67 bits : plus que les 53 d'un décimal.
        let decalage = 66 + autre.bits() as i64 - self.bits() as i64;
        let deplacer = |m: &[u32], n: i64| vers_la_gauche(m, n.max(0) as usize);
        let (quotient, reste) = diviser(
            &deplacer(&self.morceaux, decalage),
            &deplacer(&autre.morceaux, -decalage),
        );
        let q = quotient
            .iter()
            .rev()
            .fold(0, |n: u128, x| n << 32 | u128::from(*x));
        // Un reste départage une moitié apparente.
        let mut d = (q | u128::from(!reste.is_empty())) as f64;
        let mut n = -decalage;
        while n != 0 && d != 0.0 && d.is_finite() {
            let pas = n.clamp(-900, 900);
            d *= 2_f64.powi(pas as i32);
            n -= pas;
        }
        let d = if self.negatif != autre.negatif { -d } else { d };
        d.is_finite().then_some(d)
    }

    /// Le décimal le plus proche, s'il en a la capacité.
    pub fn decimal(&self) -> Option<f64> {
        self.rapport(&Self::from(1))
    }

    /// Compare à un décimal sans perdre de précision.
    pub fn ordre_decimal(&self, d: f64) -> Option<Ordering> {
        let Some(entiere) = Self::depuis_decimal(d) else {
            return 0.0.partial_cmp(&d);
        };
        let reste = 0.0.partial_cmp(&d.fract())?;
        Some(self.cmp(&entiere).then(reste))
    }

    /// Le même nombre exact, s'il a au plus 38 chiffres.
    pub fn exact(&self) -> Option<Exact> {
        Exact::nouveau(self.moyen()?, 0).ok()
    }

    pub fn ordre_exact(&self, x: Exact) -> Ordering {
        match self.exact() {
            Some(n) => n.cmp(&x),
            None if self.negatif => Ordering::Less,
            None => Ordering::Greater,
        }
    }

    /// Chiffres sans signe, en base 2, 8 ou 16 : `bits` vaut 1, 3 ou 4.
    pub fn chiffres(&self, bits: usize) -> String {
        let bit = |i: usize| {
            let morceau = self.morceaux.get(i / 32).copied().unwrap_or(0);
            morceau >> (i % 32) & 1
        };
        let chiffre = |i: usize| {
            let n = (0..bits).fold(0, |n, b| n | bit(i * bits + b) << b);
            char::from_digit(n, 16).unwrap_or('0')
        };
        let longueur = self.bits().div_ceil(bits).max(1);
        (0..longueur).rev().map(chiffre).collect()
    }
}

impl From<i128> for Grand {
    fn from(n: i128) -> Self {
        let absolu = n.unsigned_abs();
        let morceaux = (0..4).map(|i| (absolu >> (32 * i)) as u32).collect();
        Self::nouveau(n < 0, morceaux)
    }
}

impl From<i32> for Grand {
    fn from(n: i32) -> Self {
        i128::from(n).into()
    }
}

impl From<i64> for Grand {
    fn from(n: i64) -> Self {
        i128::from(n).into()
    }
}

impl Ord for Grand {
    fn cmp(&self, autre: &Self) -> Ordering {
        match (self.negatif, autre.negatif) {
            (false, true) => Ordering::Greater,
            (true, false) => Ordering::Less,
            (false, false) => comparer(&self.morceaux, &autre.morceaux),
            (true, true) => comparer(&autre.morceaux, &self.morceaux),
        }
    }
}

impl PartialOrd for Grand {
    fn partial_cmp(&self, autre: &Self) -> Option<Ordering> {
        Some(self.cmp(autre))
    }
}

impl fmt::Display for Grand {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let mut m = self.morceaux.clone();
        let mut groupes = vec![diviser_par(&mut m, MILLIARD)];
        while !m.is_empty() {
            groupes.push(diviser_par(&mut m, MILLIARD));
        }
        if self.negatif {
            f.write_str("-")?;
        }
        write!(f, "{}", groupes.pop().unwrap_or(0))?;
        groupes.iter().rev().try_for_each(|g| write!(f, "{g:09}"))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn g(t: &str) -> Grand {
        Grand::lire(t).unwrap().unwrap()
    }

    /// Des nombres où les morceaux pleins et vides se suivent : c'est là que
    /// la division rend un diviseur, ce qu'un tirage ordinaire ne fait jamais.
    fn difficiles() -> Vec<Grand> {
        let choix = [0, 1, 2, 0x7FFF_FFFF, 0x8000_0000, 0xFFFF_FFFE, 0xFFFF_FFFF];
        let mut suite = Vec::new();
        for a in choix {
            for b in choix {
                suite.push(Grand::nouveau(a == 1, vec![a, b]));
                for c in choix {
                    suite.push(Grand::nouveau(b == 2, vec![a, b, c]));
                }
            }
        }
        suite.push(g("340282366920938463463374607431768211456"));
        suite
    }

    #[test]
    fn le_quotient_et_le_reste_redonnent_le_nombre() {
        let nombres = difficiles();
        for a in &nombres {
            for b in nombres.iter().filter(|b| !b.est_zero()) {
                let a = &a.a_gauche(&Grand::from(32)).unwrap().plus(b).unwrap();
                let (q, r) = a.quotient_et_reste(b).unwrap();
                assert_eq!(&q.fois(b).unwrap().plus(&r).unwrap(), a, "{a} // {b}");
                assert!(r.absolu() < b.absolu(), "{a} % {b}");
                assert!(r.est_zero() || r.est_negatif() == b.est_negatif());
            }
        }
        assert!(g("5").quotient_et_reste(&g("0")).is_none());
    }

    #[test]
    fn lire_ecrire_et_convertir() {
        for n in difficiles() {
            assert_eq!(g(&n.to_string()), n);
            assert_eq!(Grand::depuis_octets(&n.octets()), n);
            assert_eq!(n.inverse().inverse(), n);
            if let Some(moyen) = n.moyen() {
                assert_eq!(Grand::from(moyen), n);
            }
            assert_eq!(n.moyen().is_some(), n.bits() < 128);
        }
        for t in ["", "-", "+", "1_0", " 1", "٣", "0x1"] {
            assert!(Grand::lire(t).is_none(), "{t}");
        }
        assert_eq!(g("-000"), Grand::from(0));
        assert_eq!(Grand::depuis_octets(&[]), Grand::from(0));
        assert_eq!(Grand::depuis_octets(&[0xFF, 0x7F]), Grand::from(32767));
        assert_eq!(Grand::depuis_octets(&[0, 0x80]), Grand::from(-32768));
        assert_eq!(g("-9223372036854775808").petit(), Some(i64::MIN));
        assert_eq!(g("9223372036854775808").petit(), None);
    }

    #[test]
    fn decimaux() {
        for d in [0.0, 0.9, -1.5, 4503599627370495.5, 9007199254740993.0, 1e22] {
            let attendu = format!("{:.0}", f64::trunc(d)).replace("-0", "0");
            assert_eq!(Grand::depuis_decimal(d).unwrap().to_string(), attendu);
        }
        assert!(Grand::depuis_decimal(f64::NAN).is_none());
        assert_eq!(
            Grand::depuis_decimal(f64::MAX).unwrap().decimal(),
            Some(f64::MAX)
        );
        // Au milieu de deux décimaux, vers le pair ; un rien au-dessus, plus haut.
        assert_eq!(g("9007199254740993").decimal(), Some(9007199254740992.0));
        assert_eq!(
            g("73786976294838214657").decimal(),
            Some(73786976294838222848.0)
        );
        let trop = Grand::from(2).puissance(&Grand::from(1024)).unwrap();
        assert_eq!(trop.decimal(), None);
        assert_eq!(trop.ordre_decimal(f64::INFINITY), Some(Ordering::Less));
        assert_eq!(trop.ordre_decimal(f64::NAN), None);
        assert_eq!(g("-3").ordre_decimal(-3.5), Some(Ordering::Greater));
    }

    #[test]
    fn la_limite_est_juste() {
        let puissance = |n: i64| Grand::from(2).puissance(&Grand::from(n));
        let (dernier, max) = (puissance(BITS_MAX as i64 - 1), BITS_MAX as i64);
        let dernier = dernier.unwrap();
        assert_eq!(dernier.bits(), BITS_MAX);
        assert_eq!(puissance(max), Err(TropGrand));
        assert_eq!(dernier.plus(&dernier), Err(TropGrand));
        assert_eq!(dernier.fois(&Grand::from(2)), Err(TropGrand));
        assert!(dernier.fois(&Grand::from(-1)).is_ok());
        assert_eq!(Grand::lire(&"9".repeat(400_000)), Some(Err(TropGrand)));
        assert_eq!(Grand::from(1).a_gauche(&Grand::from(max)), Err(TropGrand));
    }
}
