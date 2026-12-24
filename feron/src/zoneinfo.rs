//! Lit les règles d'un fuseau horaire dans un fichier `zoneinfo`, le format
//! de Linux et de macOS (RFC 9636). Aucun accès au disque : le contenu est donné.

/// Vrai si `nom` ressemble à « Europe/Paris » : il ne peut pas sortir du
/// dossier des fuseaux.
pub fn nom_valide(nom: &str) -> bool {
    let partie = |p: &str| {
        p.starts_with(|c: char| c.is_ascii_alphabetic())
            && p.chars()
                .all(|c| c.is_ascii_alphanumeric() || "_-+".contains(c))
    };
    nom.len() <= 64 && nom.split('/').all(partie)
}

/// Secondes à ajouter à l'heure universelle, à cet instant. `None` si le
/// contenu n'est pas celui d'un fuseau.
pub fn decalage(contenu: &[u8], instant: i64) -> Option<i64> {
    // Des millions d'années : assez, et aucun calcul ne déborde.
    let instant = instant.clamp(-(1 << 50), 1 << 50);
    let premiere = Entete::lire(contenu)?;
    if premiere.version == 0 {
        return premiere.chercher(contenu, 4, instant).map(|(d, _)| d);
    }
    // Depuis la version 2, tout est répété avec des instants sur 64 bits.
    let suite = contenu.get(Entete::TAILLE + premiere.corps(4)?..)?;
    let entete = Entete::lire(suite)?;
    let (decalage, apres) = entete.chercher(suite, 8, instant)?;
    if !apres {
        return Some(decalage);
    }
    // Après le dernier changement écrit, une règle dit la suite.
    let pied = suite.get(Entete::TAILLE + entete.corps(8)?..)?;
    let pied = pied.strip_prefix(b"\n")?;
    let fin = pied.iter().position(|o| *o == b'\n')?;
    match std::str::from_utf8(&pied[..fin]).ok()? {
        "" => Some(decalage),
        regle => Regle::lire(regle)?.decalage(instant),
    }
}

struct Entete {
    version: u8,
    /// Marques « universel », marques « normale », secondes intercalaires,
    /// changements, sortes d'heure, lettres.
    nombres: [usize; 6],
}

impl Entete {
    const TAILLE: usize = 44;

    fn lire(contenu: &[u8]) -> Option<Self> {
        if !contenu.starts_with(b"TZif") {
            return None;
        }
        let mut nombres = [0; 6];
        for (rang, nombre) in nombres.iter_mut().enumerate() {
            *nombre = usize::try_from(entier(contenu, 20 + rang * 4, 4)?).ok()?;
        }
        Some(Self {
            version: *contenu.get(4)?,
            nombres,
        })
    }

    /// Taille de ce qui suit l'entête, si un instant occupe `mot` octets.
    fn corps(&self, mot: usize) -> Option<usize> {
        let [universel, normale, secondes, changements, sortes, lettres] = self.nombres;
        [
            changements.checked_mul(mot + 1)?,
            sortes.checked_mul(6)?,
            lettres,
            secondes.checked_mul(mot + 4)?,
            normale,
            universel,
        ]
        .into_iter()
        .try_fold(0_usize, usize::checked_add)
    }

    /// Le décalage à cet instant, et vrai si aucun changement écrit ne le suit.
    fn chercher(&self, contenu: &[u8], mot: usize, instant: i64) -> Option<(i64, bool)> {
        let [_, _, _, changements, _, _] = self.nombres;
        let corps = contenu.get(Self::TAILLE..Self::TAILLE.checked_add(self.corps(mot)?)?)?;
        // Nombre de changements déjà passés, par dichotomie.
        let (mut bas, mut haut) = (0, changements);
        while bas < haut {
            let milieu = (bas + haut) / 2;
            if entier(corps, milieu * mot, mot)? <= instant {
                bas = milieu + 1;
            } else {
                haut = milieu;
            }
        }
        let sorte = match bas {
            0 => 0,
            n => usize::from(*corps.get(changements * mot + n - 1)?),
        };
        let decalage = entier(corps, changements * (mot + 1) + sorte * 6, 4)?;
        Some((decalage, bas == changements))
    }
}

/// Entier signé, l'octet fort en premier.
fn entier(contenu: &[u8], debut: usize, taille: usize) -> Option<i64> {
    let octets = contenu.get(debut..debut + taille)?;
    let signe = if octets[0] >= 128 { -1 } else { 0 };
    Some(octets.iter().fold(signe, |n, o| (n << 8) | i64::from(*o)))
}

/// Règle comme « CET-1CEST,M3.5.0,M10.5.0/3 ».
struct Regle {
    normale: i64,
    ete: Option<Ete>,
}

struct Ete {
    decalage: i64,
    debut: Jour,
    fin: Jour,
}

/// Jour d'un changement et heure locale, en secondes.
struct Jour {
    sorte: Sorte,
    heure: i64,
}

enum Sorte {
    /// Mois, semaine (5 pour la dernière), jour depuis dimanche.
    Semaine(i64, i64, i64),
    /// De 1 à 365 ; le 29 février ne compte jamais.
    SansBissextile(i64),
    /// De 0 à 365.
    Rang(i64),
}

impl Regle {
    fn lire(texte: &str) -> Option<Self> {
        let mut suite = apres_nom(texte)?;
        // Le signe est celui de l'heure universelle vue du fuseau : inversé.
        let normale = -duree(&mut suite)?;
        if suite.is_empty() {
            return Some(Self { normale, ete: None });
        }
        suite = apres_nom(suite)?;
        let decalage = match suite.starts_with(',') {
            true => normale + 3600,
            false => -duree(&mut suite)?,
        };
        let (debut, fin) = suite.strip_prefix(',')?.split_once(',')?;
        let ete = Ete {
            decalage,
            debut: Jour::lire(debut)?,
            fin: Jour::lire(fin)?,
        };
        Some(Self {
            normale,
            ete: Some(ete),
        })
    }

    fn decalage(&self, instant: i64) -> Option<i64> {
        let Some(ete) = &self.ete else {
            return Some(self.normale);
        };
        let annee = annee((instant + self.normale).div_euclid(86400));
        let debut = ete.debut.instant(annee) - self.normale;
        let fin = ete.fin.instant(annee) - ete.decalage;
        let en_ete = match debut < fin {
            true => (debut..fin).contains(&instant),
            // Au sud, l'été passe d'une année à l'autre.
            false => !(fin..debut).contains(&instant),
        };
        Some(if en_ete { ete.decalage } else { self.normale })
    }
}

impl Jour {
    fn lire(texte: &str) -> Option<Self> {
        let (jour, heure) = match texte.split_once('/') {
            Some((jour, mut heure)) => (jour, duree(&mut heure).filter(|_| heure.is_empty())?),
            None => (texte, 7200),
        };
        let sorte = if let Some(parties) = jour.strip_prefix('M') {
            let mut parties = parties.split('.').map(|p| p.parse::<i64>().ok());
            let (mois, semaine, jour) = (parties.next()??, parties.next()??, parties.next()??);
            let juste = (1..=12).contains(&mois)
                && (1..=5).contains(&semaine)
                && (0..=6).contains(&jour)
                && parties.next().is_none();
            juste.then_some(Sorte::Semaine(mois, semaine, jour))?
        } else if let Some(rang) = jour.strip_prefix('J') {
            let rang = rang.parse().ok().filter(|n| (1..=365).contains(n))?;
            Sorte::SansBissextile(rang)
        } else {
            Sorte::Rang(jour.parse().ok().filter(|n| (0..=365).contains(n))?)
        };
        Some(Self { sorte, heure })
    }

    /// Instant du changement, à l'heure locale.
    fn instant(&self, annee: i64) -> i64 {
        let premier = rang(annee, 1);
        let jour = match self.sorte {
            Sorte::Rang(n) => premier + n,
            Sorte::SansBissextile(n) => {
                let fevrier = rang(annee, 3) - rang(annee, 2) == 29;
                premier + n - 1 + i64::from(fevrier && n >= 60)
            }
            Sorte::Semaine(mois, semaine, jour) => {
                let debut = rang(annee, mois);
                let suivant = match mois {
                    12 => rang(annee + 1, 1),
                    _ => rang(annee, mois + 1),
                };
                // Le 1er janvier 1970 était un jeudi.
                let mut trouve = debut + (jour - (debut + 4)).rem_euclid(7) + (semaine - 1) * 7;
                if trouve >= suivant {
                    trouve -= 7;
                }
                trouve
            }
        };
        jour * 86400 + self.heure
    }
}

/// Ce qui suit un nom d'heure, « CET » ou « <+0330> ».
fn apres_nom(texte: &str) -> Option<&str> {
    if let Some(suite) = texte.strip_prefix('<') {
        return suite.split_once('>').map(|(_, suite)| suite);
    }
    let suite = texte.trim_start_matches(|c: char| c.is_ascii_alphabetic());
    (suite.len() < texte.len()).then_some(suite)
}

/// Lit « 3 », « -5:30 » ou « 3:30:15 » au début du texte, en secondes.
fn duree(texte: &mut &str) -> Option<i64> {
    let (signe, mut suite) = match texte.as_bytes().first()? {
        b'-' => (-1, &texte[1..]),
        b'+' => (1, &texte[1..]),
        _ => (1, *texte),
    };
    let mut total = 0;
    for (rang, poids) in [3600, 60, 1].into_iter().enumerate() {
        if rang > 0 {
            match suite.strip_prefix(':') {
                Some(s) => suite = s,
                None => break,
            }
        }
        let reste = suite.trim_start_matches(|c: char| c.is_ascii_digit());
        let chiffres = &suite[..suite.len() - reste.len()];
        // Une heure va jusqu'à 167.
        total += chiffres.parse::<i64>().ok().filter(|n| *n <= 167)? * poids;
        suite = reste;
    }
    *texte = suite;
    Some(signe * total)
}

/// Jours entre 1970 et le premier du mois.
fn rang(annee: i64, mois: i64) -> i64 {
    let annee = annee - i64::from(mois <= 2);
    let siecle = annee.div_euclid(400);
    let reste = annee.rem_euclid(400);
    let jour = (153 * ((mois + 9) % 12) + 2) / 5;
    siecle * 146_097 + reste * 365 + reste / 4 - reste / 100 + jour - 719_468
}

/// Année d'un jour compté depuis 1970.
fn annee(jour: i64) -> i64 {
    // Le calendrier se répète tous les 400 ans.
    let (cycles, jour) = (jour.div_euclid(146_097), jour.rem_euclid(146_097));
    let mut annee = 1970 + jour / 366;
    while rang(annee + 1, 1) <= jour {
        annee += 1;
    }
    annee + cycles * 400
}

#[cfg(test)]
mod essais {
    use super::*;

    /// Instant de « année, mois, jour » à `heure`, universelle.
    fn le(annee: i64, mois: i64, jour: i64, heure: i64) -> i64 {
        (rang(annee, mois) + jour - 1) * 86400 + heure * 3600
    }

    fn selon(regle: &str, instant: i64) -> i64 {
        Regle::lire(regle).unwrap().decalage(instant).unwrap()
    }

    #[test]
    fn regles_ecrites() {
        let paris = "CET-1CEST,M3.5.0,M10.5.0/3";
        // 2026 : du 29 mars à 1 h au 25 octobre à 1 h, heure universelle.
        for (instant, attendu) in [
            (le(2026, 1, 1, 0), 3600),
            (le(2026, 3, 29, 1) - 1, 3600),
            (le(2026, 3, 29, 1), 7200),
            (le(2026, 10, 25, 1) - 1, 7200),
            (le(2026, 10, 25, 1), 3600),
            (le(2100, 7, 1, 0), 7200),
        ] {
            assert_eq!(selon(paris, instant), attendu, "{instant}");
        }
        let auckland = "NZST-12NZDT,M9.5.0,M4.1.0/3";
        assert_eq!(selon(auckland, le(2026, 1, 1, 0)), 13 * 3600);
        assert_eq!(selon(auckland, le(2026, 7, 1, 0)), 12 * 3600);
        // En Irlande, c'est l'heure d'hiver qui est l'exception.
        let dublin = "IST-1GMT0,M10.5.0,M3.5.0/1";
        assert_eq!(selon(dublin, le(2026, 1, 1, 0)), 0);
        assert_eq!(selon(dublin, le(2026, 7, 1, 0)), 3600);
        // Heure négative, noms entre chevrons, minutes.
        let nuuk = "<-02>2<-01>,M3.5.0/-1,M10.5.0/0";
        assert_eq!(selon(nuuk, le(2026, 3, 29, 1) - 1), -7200);
        assert_eq!(selon(nuuk, le(2026, 3, 29, 1)), -3600);
        assert_eq!(selon("<+0545>-5:45", 0), 5 * 3600 + 45 * 60);
        // J60 est toujours le 1er mars ; 59 est le 29 février s'il existe.
        let jours = "A0B,J60/0,J300/0";
        assert_eq!(selon(jours, le(2024, 3, 1, 0) - 1), 0);
        assert_eq!(selon(jours, le(2024, 3, 1, 0)), 3600);
        assert_eq!(selon("A0B,59/0,300/0", le(2024, 2, 29, 0)), 3600);
        assert_eq!(selon("A0B,59/0,300/0", le(2023, 2, 28, 23)), 0);
    }

    #[test]
    fn regles_refusees() {
        for regle in [
            "",
            "CET",
            "-1",
            "CET-1CEST",
            "CET-1CEST,M3.5.0",
            "CET-1CEST,M13.5.0,M10.5.0",
            "CET-1CEST,M3.6.0,M10.5.0",
            "CET-1CEST,M3.5,M10.5.0",
            "CET-1CEST,J0,J5",
            "CET-1CEST,M3.5.0/x,M10.5.0",
            "<CET-1",
            "CET-999",
        ] {
            assert!(Regle::lire(regle).is_none(), "{regle}");
        }
    }

    /// Un fichier de version 2 : une partie vide sur 32 bits, puis la vraie.
    fn fichier(changements: &[(i64, u8)], sortes: &[i32], regle: &str) -> Vec<u8> {
        let entete = |changements: usize, sortes: usize| {
            let mut e = b"TZif2".to_vec();
            e.resize(20, 0);
            for n in [0, 0, 0, changements, sortes, 1] {
                e.extend((n as u32).to_be_bytes());
            }
            e
        };
        let mut f = entete(0, 1);
        f.extend([0; 7]);
        f.extend(entete(changements.len(), sortes.len()));
        for (instant, _) in changements {
            f.extend(instant.to_be_bytes());
        }
        f.extend(changements.iter().map(|(_, sorte)| *sorte));
        for decalage in sortes {
            f.extend(decalage.to_be_bytes());
            f.extend([0, 0]);
        }
        f.push(0);
        f.extend(format!("\n{regle}\n").as_bytes());
        f
    }

    #[test]
    fn fichiers() {
        let f = fichier(&[(-1000, 1), (5000, 2)], &[561, 3600, -7200], "UTC0");
        for (instant, attendu) in [(-1001, 561), (-1000, 3600), (4999, 3600), (5000, 0)] {
            assert_eq!(decalage(&f, instant), Some(attendu), "{instant}");
        }
        let sans_regle = fichier(&[(0, 1)], &[0, -7200], "");
        assert_eq!(decalage(&sans_regle, i64::MAX), Some(-7200));
        // Coupé n'importe où ou abîmé : jamais de panique.
        for fin in 0..f.len() {
            let _ = decalage(&f[..fin], 0);
        }
        for rang in 0..f.len() {
            for octet in [0, 1, 127, 255] {
                let mut abime = f.clone();
                abime[rang] = octet;
                for instant in [i64::MIN, 0, i64::MAX] {
                    let _ = decalage(&abime, instant);
                }
            }
        }
        assert_eq!(decalage(b"pas un fuseau", 0), None);
    }

    #[test]
    fn noms() {
        for nom in [
            "Europe/Paris",
            "UTC",
            "Etc/GMT+5",
            "America/Argentina/Ushuaia",
        ] {
            assert!(nom_valide(nom), "{nom}");
        }
        for nom in [
            "",
            "/etc/passwd",
            "../x",
            "Europe/../x",
            "Europe/",
            "a\\b",
            "C:x",
            "é",
        ] {
            assert!(!nom_valide(nom), "{nom}");
        }
    }
}
