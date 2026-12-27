//! Nombre décimal exact : un entier de 128 bits et un nombre de décimales.
//!
//! `12.50` est rangé 1250 et 2. Rien n'est jamais arrondi sans le dire : une
//! opération donne le résultat juste, ou une erreur qui explique pourquoi elle
//! ne le peut pas.

use std::cmp::Ordering;
use std::fmt;

/// Au plus 28 décimales, et 38 chiffres en tout.
pub const DECIMALES_MAX: u8 = 28;
pub const CHIFFRES_MAX: usize = 38;

/// Toujours sous 10^38 en valeur absolue.
#[derive(Debug, Clone, Copy)]
pub struct Exact {
    n: i128,
    decimales: u8,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Faute {
    TropGrand,
    TropDeDecimales,
    DivisionParZero,
    /// Le quotient a trop de décimales, ou une infinité.
    SansFin,
}

/// Que faire de ce qui dépasse quand on arrondit.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Arrondi {
    /// Au plus proche ; la moitié s'éloigne de zéro : 2.5 donne 3.
    Commercial,
    /// Au plus proche ; la moitié va au chiffre pair : 2.5 donne 2.
    Bancaire,
    Inferieur,
    Superieur,
    Tronque,
}

impl Arrondi {
    pub const NOMS: [(&'static str, Arrondi); 5] = [
        ("commercial", Arrondi::Commercial),
        ("bancaire", Arrondi::Bancaire),
        ("inférieur", Arrondi::Inferieur),
        ("supérieur", Arrondi::Superieur),
        ("tronqué", Arrondi::Tronque),
    ];

    pub fn lire(nom: &str) -> Option<Arrondi> {
        let trouve = Self::NOMS.iter().find(|(n, _)| *n == nom);
        trouve.map(|(_, a)| *a)
    }

    /// `n / d` arrondi à l'entier, avec d > 0.
    fn diviser(self, n: i128, d: i128) -> i128 {
        let (bas, reste) = (n.div_euclid(d), n.rem_euclid(d));
        if reste == 0 {
            return bas;
        }
        let monter = match self {
            Arrondi::Inferieur => false,
            Arrondi::Superieur => true,
            Arrondi::Tronque => n < 0,
            // `d - reste` ne déborde pas, contrairement à `reste * 2`.
            Arrondi::Commercial | Arrondi::Bancaire => match reste.cmp(&(d - reste)) {
                Ordering::Less => false,
                Ordering::Greater => true,
                Ordering::Equal if self == Arrondi::Commercial => n > 0,
                Ordering::Equal => bas % 2 != 0,
            },
        };
        bas + i128::from(monter)
    }
}

fn dix(puissance: u8) -> i128 {
    10_i128.pow(u32::from(puissance))
}

type Calcul = Result<Exact, Faute>;

impl Exact {
    pub const ZERO: Exact = Exact { n: 0, decimales: 0 };

    /// Retire des zéros finaux s'il y a trop de décimales : la valeur ne
    /// change pas, et rien d'autre n'est retiré.
    pub fn nouveau(mut n: i128, mut decimales: u8) -> Calcul {
        while decimales > DECIMALES_MAX && n % 10 == 0 {
            n /= 10;
            decimales -= 1;
        }
        if decimales > DECIMALES_MAX {
            return Err(Faute::TropDeDecimales);
        }
        if n.unsigned_abs() >= dix(CHIFFRES_MAX as u8).unsigned_abs() {
            return Err(Faute::TropGrand);
        }
        Ok(Exact { n, decimales })
    }

    /// Lit `-1250.50`. `None` si le texte n'est pas un nombre décimal.
    pub fn lire(texte: &str) -> Option<Calcul> {
        let (negatif, chiffres) = match texte.strip_prefix('-') {
            Some(suite) => (true, suite),
            None => (false, texte.strip_prefix('+').unwrap_or(texte)),
        };
        let (entiere, decimale) = chiffres.split_once('.').unwrap_or((chiffres, "0"));
        let correct = |t: &str| !t.is_empty() && t.bytes().all(|c| c.is_ascii_digit());
        if !correct(entiere) || !correct(decimale) {
            return None;
        }
        let mut decimale = if chiffres.contains('.') { decimale } else { "" };
        // Les zéros de la fin ne comptent que s'ils tiennent : `12.50` les garde,
        // et ceux qui dépassent les limites s'en vont sans changer la valeur.
        let significatifs = |decimale: &str| {
            let tout = entiere.bytes().chain(decimale.bytes());
            tout.skip_while(|c| *c == b'0').count()
        };
        while decimale.ends_with('0')
            && (decimale.len() > usize::from(DECIMALES_MAX)
                || significatifs(decimale) > CHIFFRES_MAX)
        {
            decimale = &decimale[..decimale.len() - 1];
        }
        let mut n: i128 = 0;
        for c in entiere.bytes().chain(decimale.bytes()) {
            let suivant = n
                .checked_mul(10)
                .and_then(|n| n.checked_add(i128::from(c - b'0')));
            match suivant {
                Some(suivant) => n = suivant,
                None => return Some(Err(Faute::TropGrand)),
            }
        }
        let Ok(decimales) = u8::try_from(decimale.len()) else {
            return Some(Err(Faute::TropDeDecimales));
        };
        Some(Self::nouveau(if negatif { -n } else { n }, decimales))
    }

    /// Le nombre sans son point : 1250 pour 12.50.
    pub fn unites(self) -> i128 {
        self.n
    }

    pub fn decimales(self) -> u8 {
        self.decimales
    }

    /// Nombre de chiffres, sans le signe ni les zéros de tête.
    pub fn chiffres(self) -> usize {
        self.n
            .unsigned_abs()
            .checked_ilog10()
            .map_or(1, |n| n as usize + 1)
    }

    pub fn est_zero(self) -> bool {
        self.n == 0
    }

    pub fn est_negatif(self) -> bool {
        self.n < 0
    }

    fn vers(self, decimales: u8) -> Result<i128, Faute> {
        self.n
            .checked_mul(dix(decimales - self.decimales))
            .ok_or(Faute::TropGrand)
    }

    /// Les deux nombres avec le même nombre de décimales.
    fn aligner(self, autre: Exact) -> Result<(i128, i128, u8), Faute> {
        let decimales = self.decimales.max(autre.decimales);
        Ok((self.vers(decimales)?, autre.vers(decimales)?, decimales))
    }

    pub fn plus(self, autre: Exact) -> Calcul {
        let (a, b, decimales) = self.aligner(autre)?;
        Self::nouveau(a.checked_add(b).ok_or(Faute::TropGrand)?, decimales)
    }

    pub fn oppose(self) -> Exact {
        Exact { n: -self.n, ..self }
    }

    pub fn absolu(self) -> Exact {
        Exact {
            n: self.n.abs(),
            ..self
        }
    }

    pub fn moins(self, autre: Exact) -> Calcul {
        self.plus(autre.oppose())
    }

    pub fn fois(self, autre: Exact) -> Calcul {
        // Sans leurs zéros finaux, de grands facteurs tiennent mieux.
        let produit = self.n.checked_mul(autre.n);
        match produit {
            Some(n) => Self::nouveau(n, self.decimales + autre.decimales),
            None => {
                let (a, b) = (self.reduit(), autre.reduit());
                if (a.decimales, b.decimales) == (self.decimales, autre.decimales) {
                    return Err(Faute::TropGrand);
                }
                let n = a.n.checked_mul(b.n).ok_or(Faute::TropGrand)?;
                Self::nouveau(n, a.decimales + b.decimales)
            }
        }
    }

    /// Même valeur, sans zéros finaux après le point.
    pub fn reduit(mut self) -> Exact {
        while self.decimales > 0 && self.n % 10 == 0 {
            self.n /= 10;
            self.decimales -= 1;
        }
        self
    }

    /// Le quotient juste, avec au moins les décimales des deux nombres.
    pub fn divise(self, autre: Exact) -> Calcul {
        if autre.n == 0 {
            return Err(Faute::DivisionParZero);
        }
        let voulues = self.decimales.max(autre.decimales);
        let (mut reste, diviseur, _) = self.reduit().aligner(autre.reduit())?;
        let signe = if (reste < 0) == (diviseur < 0) { 1 } else { -1 };
        let diviseur = diviseur.abs();
        reste = reste.abs();
        let mut n = reste / diviseur;
        reste %= diviseur;
        let mut decimales = 0;
        while reste != 0 || decimales < voulues {
            if decimales == DECIMALES_MAX {
                return Err(Faute::SansFin);
            }
            reste = reste.checked_mul(10).ok_or(Faute::SansFin)?;
            let plein = n
                .checked_mul(10)
                .and_then(|n| n.checked_add(reste / diviseur));
            n = plein.ok_or(Faute::SansFin)?;
            reste %= diviseur;
            decimales += 1;
        }
        Self::nouveau(signe * n, decimales)
    }

    /// Le quotient arrondi une seule fois, à ce nombre de décimales.
    pub fn divise_a(self, autre: Exact, decimales: u8, arrondi: Arrondi) -> Calcul {
        if autre.n == 0 {
            return Err(Faute::DivisionParZero);
        }
        if decimales > DECIMALES_MAX {
            return Err(Faute::TropDeDecimales);
        }
        let (a, b, _) = self.reduit().aligner(autre.reduit())?;
        let (a, b) = if b < 0 { (-a, -b) } else { (a, b) };
        let a = a.checked_mul(dix(decimales)).ok_or(Faute::TropGrand)?;
        Self::nouveau(arrondi.diviser(a, b), decimales)
    }

    /// Quotient entier et reste ; le reste a le signe du diviseur, comme pour
    /// les entiers.
    pub fn quotient_et_reste(self, autre: Exact) -> Result<(Exact, Exact), Faute> {
        let quotient = self.divise_a(autre, 0, Arrondi::Inferieur)?;
        let reste = self.moins(quotient.fois(autre)?)?;
        Ok((quotient, reste))
    }

    pub fn puissance(self, exposant: u32) -> Calcul {
        let mut resultat = Exact { n: 1, decimales: 0 };
        if matches!(
            self.reduit(),
            Exact {
                n: 0 | 1,
                decimales: 0
            }
        ) {
            return Ok(if exposant == 0 { resultat } else { self });
        }
        // Tout autre nombre déborde en moins de 130 multiplications.
        for _ in 0..exposant {
            resultat = resultat.fois(self)?;
        }
        Ok(resultat)
    }

    /// Exactement ce nombre de décimales, en arrondissant s'il le faut.
    pub fn arrondi(self, decimales: u8, arrondi: Arrondi) -> Calcul {
        if decimales > DECIMALES_MAX {
            return Err(Faute::TropDeDecimales);
        }
        if decimales >= self.decimales {
            return Self::nouveau(self.vers(decimales)?, decimales);
        }
        let n = arrondi.diviser(self.n, dix(self.decimales - decimales));
        Self::nouveau(n, decimales)
    }

    /// La partie entière, sans arrondir vers le haut.
    pub fn tronque(self) -> i128 {
        self.n / dix(self.decimales)
    }

    /// L'entier égal à ce nombre, s'il existe.
    pub fn entier(self) -> Option<i64> {
        let r = self.reduit();
        (r.decimales == 0)
            .then(|| i64::try_from(r.n).ok())
            .flatten()
    }

    /// Le décimal binaire le plus proche.
    pub fn approche(self) -> f64 {
        self.to_string().parse().unwrap_or(f64::NAN)
    }

    /// Le décimal binaire égal à ce nombre, s'il existe : 0.5, mais pas 0.1.
    pub fn binaire(self) -> Option<f64> {
        let d = self.approche();
        (Self::depuis_binaire(d)?.cmp(&self) == Ordering::Equal).then_some(d)
    }

    /// La valeur exacte d'un décimal binaire, si elle tient.
    pub fn depuis_binaire(d: f64) -> Option<Exact> {
        if !d.is_finite() || d.abs() >= 1e38 {
            return None;
        }
        // Rust écrit tous les chiffres d'un décimal binaire quand on en
        // demande assez.
        let ecrit = format!("{d:.40}");
        let (utile, reste) = ecrit.split_at(ecrit.len() - 12);
        if reste.bytes().any(|c| c != b'0') || d != 0.0 && d.abs() < 1e-28 {
            return None;
        }
        Self::lire(utile)?.ok()
    }
}

impl From<i64> for Exact {
    fn from(n: i64) -> Self {
        Exact {
            n: n.into(),
            decimales: 0,
        }
    }
}

impl Ord for Exact {
    fn cmp(&self, autre: &Self) -> Ordering {
        match self.aligner(*autre) {
            Ok((a, b, _)) => a.cmp(&b),
            // L'un des deux déborde une fois aligné : les parties entières
            // puis les décimales suffisent.
            Err(_) => {
                let partie = |x: &Exact| {
                    let d = dix(x.decimales);
                    (
                        x.n.div_euclid(d),
                        x.n.rem_euclid(d) * dix(DECIMALES_MAX - x.decimales),
                    )
                };
                partie(self).cmp(&partie(autre))
            }
        }
    }
}

impl PartialOrd for Exact {
    fn partial_cmp(&self, autre: &Self) -> Option<Ordering> {
        Some(self.cmp(autre))
    }
}

impl PartialEq for Exact {
    fn eq(&self, autre: &Self) -> bool {
        self.cmp(autre) == Ordering::Equal
    }
}

impl Eq for Exact {}

impl fmt::Display for Exact {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        let signe = if self.n < 0 { "-" } else { "" };
        let (n, d) = (self.n.unsigned_abs(), dix(self.decimales).unsigned_abs());
        if self.decimales == 0 {
            return write!(f, "{signe}{n}");
        }
        write!(
            f,
            "{signe}{}.{:0>2$}",
            n / d,
            n % d,
            usize::from(self.decimales)
        )
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn x(t: &str) -> Exact {
        Exact::lire(t).unwrap().unwrap()
    }

    fn ecrit(c: Calcul) -> String {
        c.map_or_else(|f| format!("{f:?}"), |x| x.to_string())
    }

    #[test]
    fn ecriture_et_lecture() {
        for t in [
            "0",
            "0.00",
            "-0.05",
            "12.50",
            "-1250.5",
            "99999999999999999999999999999999999999",
        ] {
            assert_eq!(x(t).to_string(), t);
        }
        assert_eq!(x("+3.10").to_string(), "3.10");
        for t in [
            "", ".", "1.", ".5", "1,5", "1e3", "1 000", "--1", "1.2.3", "٣",
        ] {
            assert!(Exact::lire(t).is_none(), "{t}");
        }
        let long = "1".repeat(39);
        assert_eq!(Exact::lire(&long), Some(Err(Faute::TropGrand)));
        assert_eq!(
            Exact::lire("0.00000000000000000000000000001"),
            Some(Err(Faute::TropDeDecimales))
        );
        assert_eq!(
            (
                x("1250.50").chiffres(),
                x("0.05").chiffres(),
                x("0").chiffres()
            ),
            (6, 1, 1)
        );
    }

    #[test]
    fn zeros_finaux_en_trop() {
        let zeros = "0".repeat(60);
        for (entiere, decimale, attendu) in [
            ("1", "", "1.0000000000000000000000000000"),
            ("12", "5", "12.5000000000000000000000000000"),
            (
                "123456789012345678901234567890",
                "",
                "123456789012345678901234567890.00000000",
            ),
            ("0", "", "0.0000000000000000000000000000"),
        ] {
            assert_eq!(
                x(&format!("{entiere}.{decimale}{zeros}")).to_string(),
                attendu
            );
        }
        // Ce qui n'est pas un zéro reste refusé.
        assert_eq!(
            Exact::lire(&format!("1.{zeros}1")),
            Some(Err(Faute::TropGrand))
        );
    }

    #[test]
    fn calculs_justes_ou_refuses() {
        assert_eq!(ecrit(x("0.1").plus(x("0.2"))), "0.3");
        assert_eq!(ecrit(x("1.00").moins(x("1.005"))), "-0.005");
        assert_eq!(ecrit(x("19.99").fois(x("3"))), "59.97");
        assert_eq!(ecrit(x("10.00").divise(x("4"))), "2.50");
        assert_eq!(ecrit(x("-1").divise(x("8"))), "-0.125");
        assert_eq!(ecrit(x("10").divise(x("3"))), "SansFin");
        assert_eq!(ecrit(x("1").divise(x("0.00"))), "DivisionParZero");
        assert_eq!(
            ecrit(x("99999999999999999999999999999999999999").plus(x("1"))),
            "TropGrand"
        );
        assert_eq!(
            ecrit(x("99999999999999999999").fois(x("99999999999999999999"))),
            "TropGrand"
        );
        assert_eq!(
            ecrit(x("0.000000000000001").fois(x("0.000000000000001"))),
            "TropDeDecimales"
        );
        assert_eq!(ecrit(x("1.05").puissance(2)), "1.1025");
        assert_eq!(ecrit(x("2").puissance(4_000_000_000)), "TropGrand");
        assert_eq!(ecrit(x("1.0").puissance(4_000_000_000)), "1.0");
        let (q, r) = x("-7.5").quotient_et_reste(x("2")).unwrap();
        assert_eq!((q.to_string(), r.to_string()), ("-4".into(), "0.5".into()));
    }

    #[test]
    fn cinq_arrondis() {
        use Arrondi::*;
        for (valeur, attendus) in [
            ("2.5", ["3", "2", "2", "3", "2"]),
            ("3.5", ["4", "4", "3", "4", "3"]),
            ("-2.5", ["-3", "-2", "-3", "-2", "-2"]),
            ("2.4", ["2", "2", "2", "3", "2"]),
            ("-2.6", ["-3", "-3", "-3", "-2", "-2"]),
            ("2.0", ["2", "2", "2", "2", "2"]),
        ] {
            for (mode, attendu) in [Commercial, Bancaire, Inferieur, Superieur, Tronque]
                .iter()
                .zip(attendus)
            {
                assert_eq!(
                    ecrit(x(valeur).arrondi(0, *mode)),
                    attendu,
                    "{valeur} {mode:?}"
                );
            }
        }
        assert_eq!(ecrit(x("1.5").arrondi(3, Commercial)), "1.500");
        assert_eq!(ecrit(x("10").divise_a(x("3"), 2, Commercial)), "3.33");
        assert_eq!(ecrit(x("-20").divise_a(x("-3"), 2, Superieur)), "6.67");
    }

    #[test]
    fn ordre_et_decimaux_binaires() {
        assert!(x("2.50") == x("2.5") && x("2.5") > x("2.49") && x("-1") < x("0.1"));
        let grand = x("99999999999999999999999999999999999999");
        assert!(grand > x("0.0000000000000000000000000001") && grand.oppose() < x("0.01"));
        assert_eq!(
            (x("0.5").binaire(), x("0.1").binaire(), x("2").binaire()),
            (Some(0.5), None, Some(2.0))
        );
        assert!(Exact::depuis_binaire(0.1).is_none() && Exact::depuis_binaire(f64::NAN).is_none());
        assert_eq!(
            (x("3.00").entier(), x("3.5").entier(), x("-3.9").tronque()),
            (Some(3), None, -3)
        );
    }
}
