//! Ce qui distingue deux textes, ligne par ligne.

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Sorte {
    Pareille,
    Ajoutee,
    Retiree,
}

/// Au-delà, la comparaison exacte coûterait trop : tout le milieu est changé.
const ECARTS_MAX: usize = 1500;

/// Les lignes des deux textes, dans l'ordre de lecture : une ligne changée
/// montre l'ancienne, puis la nouvelle. (Algorithme de Myers.)
pub fn comparer<'a>(avant: &'a str, apres: &'a str) -> Vec<(Sorte, &'a str)> {
    let lignes = |t: &'a str| -> Vec<&'a str> { t.lines().collect() };
    let (a, b) = (lignes(avant), lignes(apres));
    let debut = a.iter().zip(&b).take_while(|(x, y)| x == y).count();
    let reste = a.len().min(b.len()) - debut;
    let fin = (a.iter().rev().zip(b.iter().rev()).take(reste))
        .take_while(|(x, y)| x == y)
        .count();
    let mut lu: Vec<_> = a[..debut].iter().map(|l| (Sorte::Pareille, *l)).collect();
    milieu(&a[debut..a.len() - fin], &b[debut..b.len() - fin], &mut lu);
    lu.extend(a[a.len() - fin..].iter().map(|l| (Sorte::Pareille, *l)));
    lu
}

fn milieu<'a>(a: &[&'a str], b: &[&'a str], lu: &mut Vec<(Sorte, &'a str)>) {
    let (n, m) = (a.len() as isize, b.len() as isize);
    let max = (a.len() + b.len()).min(ECARTS_MAX) as isize;
    let place = |k: isize| (k + max + 1) as usize;
    let mut loin = vec![0isize; 2 * max as usize + 3];
    let mut traces = Vec::new();
    let mut trouve = false;
    'tours: for d in 0..=max {
        traces.push(loin[place(-d)..=place(d)].to_vec());
        for k in (-d..=d).step_by(2) {
            let bas = k == -d || k != d && loin[place(k - 1)] < loin[place(k + 1)];
            let mut x = match bas {
                true => loin[place(k + 1)],
                false => loin[place(k - 1)] + 1,
            };
            while x < n && x - k < m && a[x as usize] == b[(x - k) as usize] {
                x += 1;
            }
            loin[place(k)] = x;
            if x >= n && x - k >= m {
                trouve = true;
                break 'tours;
            }
        }
    }
    if !trouve {
        lu.extend(a.iter().map(|l| (Sorte::Retiree, *l)));
        lu.extend(b.iter().map(|l| (Sorte::Ajoutee, *l)));
        return;
    }
    // On remonte le chemin trouvé, de la fin vers le début.
    let (mut x, mut y) = (n, m);
    let mut envers = Vec::new();
    for d in (0..traces.len() as isize).rev() {
        let k = x - y;
        let lire = |k: isize| match (-d..=d).contains(&k) {
            true => traces[d as usize][(k + d) as usize],
            false => -1,
        };
        let bas = k == -d || k != d && lire(k - 1) < lire(k + 1);
        let (px, py) = match (d, bas) {
            (0, _) => (0, 0),
            (_, true) => (lire(k + 1), lire(k + 1) - k - 1),
            (_, false) => (lire(k - 1), lire(k - 1) - k + 1),
        };
        while x > px && y > py {
            (x, y) = (x - 1, y - 1);
            envers.push((Sorte::Pareille, a[x as usize]));
        }
        if d > 0 {
            match bas {
                true => envers.push((Sorte::Ajoutee, b[py as usize])),
                false => envers.push((Sorte::Retiree, a[px as usize])),
            }
        }
        (x, y) = (px, py);
    }
    envers.reverse();
    // Dans un même changement, ce qui part se lit avant ce qui arrive.
    for groupe in envers.chunk_by(|a, b| (a.0 == Sorte::Pareille) == (b.0 == Sorte::Pareille)) {
        let mut groupe = groupe.to_vec();
        groupe.sort_by_key(|(s, _)| *s == Sorte::Ajoutee);
        lu.extend(groupe);
    }
}

/// Lignes du nouveau texte qui ne sont pas dans l'ancien, et lignes devant
/// lesquelles quelque chose a disparu.
pub fn touchees(avant: &str, apres: &str) -> Vec<usize> {
    let mut l = 0;
    let mut lignes = Vec::new();
    for (sorte, _) in comparer(avant, apres) {
        if sorte != Sorte::Pareille && lignes.last() != Some(&l) {
            lignes.push(l);
        }
        l += usize::from(sorte != Sorte::Retiree);
    }
    lignes
}

#[cfg(test)]
mod tests {
    use super::*;

    fn cote(c: &[(Sorte, &str)], sans: Sorte) -> Vec<String> {
        let gardees = c.iter().filter(|(s, _)| *s != sans);
        gardees.map(|(_, l)| l.to_string()).collect()
    }

    #[test]
    fn un_changement_montre_l_ancien_puis_le_neuf() {
        use Sorte::*;
        assert_eq!(
            comparer("a\nb\nc\n", "a\nB\nc\nd\n"),
            [
                (Pareille, "a"),
                (Retiree, "b"),
                (Ajoutee, "B"),
                (Pareille, "c"),
                (Ajoutee, "d")
            ]
        );
        assert_eq!(comparer("", "x"), [(Ajoutee, "x")]);
        assert_eq!(comparer("x", ""), [(Retiree, "x")]);
        assert_eq!(touchees("a\nb\nc", "a\nB\nc\nd"), [1, 3]);
        assert_eq!(touchees("a\nb\nc", "a\nc"), [1]);
        assert_eq!(touchees("a", "a"), [0usize; 0]);
    }

    #[test]
    fn les_deux_textes_se_retrouvent_toujours() {
        // Des textes tirés d'une suite toujours la même.
        let mut graine = 7u32;
        let mut tirer = |n: u32| {
            graine = graine.wrapping_mul(1_103_515_245).wrapping_add(12345);
            (graine >> 16) % n
        };
        for _ in 0..3000 {
            let mut texte = || {
                let n = tirer(12);
                let l: Vec<String> = (0..n).map(|_| tirer(4).to_string()).collect();
                l.join("\n")
            };
            let (a, b) = (texte(), texte());
            let c = comparer(&a, &b);
            let lignes = |t: &str| t.lines().map(String::from).collect::<Vec<_>>();
            assert_eq!(cote(&c, Sorte::Ajoutee), lignes(&a), "{a:?} {b:?}");
            assert_eq!(cote(&c, Sorte::Retiree), lignes(&b), "{a:?} {b:?}");
        }
    }

    #[test]
    fn deux_longs_textes_sans_rapport_restent_rapides() {
        let long = |m: &str| (0..20_000).map(|i| format!("{m}{i}\n")).collect::<String>();
        let (a, b) = (long("a"), long("b"));
        assert_eq!(comparer(&a, &b).len(), 40_000);
    }
}
