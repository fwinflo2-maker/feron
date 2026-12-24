//! Un dessin : la description d'une vue de Feron UI, lue dans le programme et
//! récrite à sa place. Le reste du fichier n'est jamais touché.
//!
//! Le format est celui de `feron concevoir` : `fonction vue(valeurs, gestes):`
//! renvoie un cadre. Une option que le dessin ne comprend pas est gardée telle
//! quelle ; un élément qu'il ne comprend pas fait refuser le dessin.

/// Chemin d'une pièce : le rang à suivre dans chaque cadre.
pub type Chemin = Vec<usize>;

pub struct Modele {
    pub genre: &'static str,
    pub cadre: bool,
    /// Son texte est sa première valeur.
    pub ecrit: bool,
    pub lien: Lien,
    pub depart: &'static [(&'static str, &'static str)],
}

#[derive(Clone, Copy, PartialEq)]
pub enum Lien {
    Aucun,
    Geste,
    /// Contenu, avec sa valeur de départ.
    Valeur(&'static str),
}

const fn cadre(genre: &'static str, depart: &'static [(&'static str, &'static str)]) -> Modele {
    Modele {
        genre,
        cadre: true,
        ecrit: false,
        lien: Lien::Aucun,
        depart,
    }
}

const fn piece(
    genre: &'static str,
    ecrit: bool,
    lien: Lien,
    depart: &'static [(&'static str, &'static str)],
) -> Modele {
    Modele {
        genre,
        cadre: false,
        ecrit,
        lien,
        depart,
    }
}

pub const MODELES: [Modele; 14] = [
    cadre("Colonne", &[("espace", "12")]),
    cadre("Ligne", &[("espace", "12")]),
    cadre("Grille", &[("espace", "12"), ("colonnes", "2")]),
    cadre("Carte", &[]),
    cadre("Défilant", &[("espace", "12")]),
    piece("Titre", true, Lien::Aucun, &[("écrit", "\"Titre\"")]),
    piece("Texte", true, Lien::Aucun, &[("écrit", "\"Texte\"")]),
    piece("Bouton", true, Lien::Geste, &[("écrit", "\"Bouton\"")]),
    piece(
        "Champ",
        true,
        Lien::Valeur("\"\""),
        &[("écrit", "\"Champ\"")],
    ),
    piece("Case", true, Lien::Valeur("faux"), &[("écrit", "\"Case\"")]),
    piece(
        "Curseur",
        false,
        Lien::Valeur("0"),
        &[("nom", "\"Curseur\"")],
    ),
    piece(
        "Progression",
        false,
        Lien::Valeur("0"),
        &[("nom", "\"Progression\"")],
    ),
    piece("Séparateur", false, Lien::Aucun, &[]),
    piece("Ressort", false, Lien::Aucun, &[]),
];

fn modele(genre: &str) -> Option<&'static Modele> {
    MODELES.iter().find(|m| m.genre == genre)
}

#[derive(Clone)]
pub struct Piece {
    pub modele: &'static Modele,
    /// Options dans l'ordre, chacune écrite comme dans le programme.
    pub options: Vec<(String, String)>,
    pub enfants: Vec<Piece>,
}

impl PartialEq for Piece {
    fn eq(&self, a: &Self) -> bool {
        self.modele.genre == a.modele.genre
            && self.options == a.options
            && self.enfants == a.enfants
    }
}

/// Un texte simple entre guillemets, sans ses guillemets.
fn en_clair(ecrit: &str) -> Option<String> {
    let dedans = ecrit.strip_prefix('"')?.strip_suffix('"')?;
    let mut lu = String::new();
    let mut lettres = dedans.chars();
    while let Some(c) = lettres.next() {
        match c {
            '"' => return None,
            '\\' => lu.push(match lettres.next()? {
                'n' => '\n',
                't' => '\t',
                c @ ('"' | '\\' | '\'') => c,
                _ => return None,
            }),
            c => lu.push(c),
        }
    }
    Some(lu)
}

fn en_litteral(t: &str) -> String {
    let protege = t.replace('\\', "\\\\").replace('"', "\\\"");
    format!("\"{}\"", protege.replace('\n', "\\n").replace('\t', "\\t"))
}

impl Piece {
    pub fn creer(genre: &str) -> Option<Self> {
        let modele = modele(genre)?;
        let depart = modele.depart.iter();
        Some(Self {
            modele,
            options: depart
                .map(|(n, v)| (n.to_string(), v.to_string()))
                .collect(),
            enfants: Vec::new(),
        })
    }

    pub fn brute(&self, option: &str) -> Option<&str> {
        self.options
            .iter()
            .find(|(n, _)| n == option)
            .map(|(_, v)| v.as_str())
    }

    pub fn texte(&self, option: &str) -> Option<String> {
        en_clair(self.brute(option)?)
    }

    pub fn nombre(&self, option: &str) -> Option<f32> {
        self.brute(option)?.parse().ok()
    }

    /// Nom qui relie la pièce au programme.
    pub fn nom(&self) -> String {
        let option = if self.modele.ecrit { "écrit" } else { "nom" };
        self.texte(option).unwrap_or_default()
    }

    /// Écrit une option ; `None` la retire.
    pub fn regler(&mut self, option: &str, valeur: Option<String>) {
        let place = self.options.iter().position(|(n, _)| n == option);
        match (place, valeur) {
            (Some(i), Some(v)) => self.options[i].1 = v,
            (Some(i), None) => drop(self.options.remove(i)),
            (None, Some(v)) => self.options.push((option.into(), v)),
            (None, None) => {}
        }
    }

    pub fn regler_texte(&mut self, option: &str, t: &str) {
        self.regler(option, Some(en_litteral(t)));
    }

    pub fn sous(&self, chemin: &[usize]) -> Option<&Piece> {
        chemin.iter().try_fold(self, |p, i| p.enfants.get(*i))
    }

    pub fn sous_mut(&mut self, chemin: &[usize]) -> Option<&mut Piece> {
        chemin.iter().try_fold(self, |p, i| p.enfants.get_mut(*i))
    }

    /// Toutes les pièces, dans l'ordre de l'écran.
    pub fn parcourir(&self) -> Vec<(Chemin, &Piece)> {
        fn suivre<'a>(p: &'a Piece, ici: Chemin, tous: &mut Vec<(Chemin, &'a Piece)>) {
            tous.push((ici.clone(), p));
            for (i, e) in p.enfants.iter().enumerate() {
                suivre(e, [&ici[..], &[i]].concat(), tous);
            }
        }
        let mut tous = Vec::new();
        suivre(self, Vec::new(), &mut tous);
        tous
    }

    pub fn retirer(&mut self, chemin: &[usize]) -> Option<Piece> {
        let (rang, parent) = chemin.split_last()?;
        let parent = self.sous_mut(parent)?;
        (*rang < parent.enfants.len()).then(|| parent.enfants.remove(*rang))
    }

    pub fn inserer(&mut self, chemin: &[usize], p: Piece) -> bool {
        let Some((rang, parent)) = chemin.split_last() else {
            return false;
        };
        match self.sous_mut(parent) {
            Some(cadre) if cadre.modele.cadre && *rang <= cadre.enfants.len() => {
                cadre.enfants.insert(*rang, p);
                true
            }
            _ => false,
        }
    }

    /// Où arrive ce qu'on lâche près d'une pièce.
    pub fn arrivee(&self, cible: &[usize], place: ecran::depot::Place) -> Option<Chemin> {
        use ecran::depot::Place;
        let mut vers = cible.to_vec();
        match place {
            Place::Dans => {
                let p = self.sous(cible).filter(|p| p.modele.cadre)?;
                vers.push(p.enfants.len());
            }
            Place::Avant => drop(vers.last()?),
            Place::Apres => *vers.last_mut()? += 1,
        }
        Some(vers)
    }

    /// Déplace une pièce. Renvoie son nouveau chemin.
    pub fn deplacer(&mut self, de: &[usize], vers: &[usize]) -> Option<Chemin> {
        // Rien ne se range dans soi-même.
        if de.is_empty() || vers.starts_with(de) && vers.len() > de.len() {
            return None;
        }
        let mut vers = vers.to_vec();
        let (rang, parent) = de.split_last()?;
        // Le départ décale ceux qui le suivent dans le même cadre.
        if vers.len() > parent.len() && vers.starts_with(parent) && vers[parent.len()] > *rang {
            vers[parent.len()] -= 1;
        }
        if vers == de {
            return None;
        }
        let avant = self.clone();
        let p = self.retirer(de)?;
        if !self.inserer(&vers, p) {
            *self = avant;
            return None;
        }
        Some(vers)
    }

    fn ecrire(&self, retrait: usize, sortie: &mut String) {
        let marge = " ".repeat(retrait);
        let mut morceaux = Vec::new();
        if self.modele.ecrit {
            morceaux.push(self.brute("écrit").unwrap_or("\"\"").to_string());
        }
        let nom = en_litteral(&self.nom());
        match self.modele.lien {
            Lien::Aucun => {}
            Lien::Geste => morceaux.push(format!("gestes.obtenir({nom})")),
            Lien::Valeur(depart) => {
                morceaux.push(format!("valeurs.obtenir({nom}, {depart})"));
                match self.modele.genre {
                    "Progression" => {}
                    "Curseur" => morceaux.push(format!("au_changement=gestes.obtenir({nom})")),
                    _ => morceaux.push(format!("gestes.obtenir({nom})")),
                }
            }
        }
        let options = self.options.iter().filter(|(n, _)| n != "écrit");
        let options: Vec<String> = options.map(|(n, v)| format!("{n}={v}")).collect();
        sortie.push_str(&marge);
        sortie.push_str(self.modele.genre);
        if self.enfants.is_empty() {
            morceaux.extend(options);
            sortie.push_str(&format!("({})", morceaux.join(", ")));
            return;
        }
        sortie.push_str("(\n");
        for e in &self.enfants {
            e.ecrire(retrait + 4, sortie);
            sortie.push_str(",\n");
        }
        for o in options {
            sortie.push_str(&format!("{marge}    {o},\n"));
        }
        sortie.push_str(&format!("{marge})"));
    }
}

/// Pourquoi un programme n'a pas de dessin, et à quelle ligne.
#[derive(Debug, Clone, PartialEq)]
pub struct Refus {
    pub ligne: Option<usize>,
    pub raison: String,
}

#[derive(Clone)]
pub struct Dessin {
    pub racine: Piece,
    /// Place de la description dans le programme, en octets.
    zone: (usize, usize),
}

const SIGNATURE: &str = "fonction vue(valeurs, gestes):";

/// Un dessin neuf, prêt à lancer.
pub fn modele_de_fichier() -> String {
    let mut racine = Piece::creer("Colonne").expect("un cadre connu");
    racine.regler("intérieur", Some("24".into()));
    let mut corps = String::new();
    racine.ecrire(4, &mut corps);
    format!(
        "# Dessiné avec « feron concevoir » : ce fichier peut être relu et réécrit.
#
# `valeurs` donne le contenu des champs et `gestes` les fonctions à appeler,
# rangés par le nom de chaque élément.

depuis écran importer Colonne, lancer


{SIGNATURE}
    renvoyer {}


si __name__ == \"__main__\":
    lancer(fonction(): vue({{}}, {{}}), titre=\"Aperçu\")
",
        corps.trim_start()
    )
}

impl Dessin {
    pub fn lire(source: &str) -> Result<Self, Refus> {
        let sans = |raison: &str| Refus {
            ligne: None,
            raison: raison.into(),
        };
        let mut place = 0;
        let mut debut = None;
        for ligne in source.split_inclusive('\n') {
            if ligne.trim_end() == SIGNATURE {
                debut = Some(place + ligne.len());
            } else if let (Some(d), true) = (debut, place >= debut.unwrap_or(0)) {
                let t = ligne.trim_start();
                let mot = ["renvoyer ", "retourner "]
                    .into_iter()
                    .find(|m| t.starts_with(m));
                if let Some(mot) = mot {
                    let depart = place + ligne.len() - t.len() + mot.len();
                    return Self::lire_a(source, depart);
                }
                if !t.trim().is_empty() && !t.starts_with('#') {
                    let ligne = source[..place.max(d)].matches('\n').count();
                    return Err(Refus {
                        ligne: Some(ligne),
                        raison:
                            "le dessin ne sait lire qu'une vue qui renvoie directement ses éléments"
                                .into(),
                    });
                }
            }
            place += ligne.len();
        }
        Err(sans(
            "ce programme n'a pas de « fonction vue(valeurs, gestes): »",
        ))
    }

    fn lire_a(source: &str, depart: usize) -> Result<Self, Refus> {
        let mut l = Lecteur {
            source,
            place: depart,
        };
        l.avancer();
        let debut = l.place;
        let racine = l.piece()?;
        if !racine.modele.cadre {
            l.place = debut;
            return Err(l.refus("la vue doit commencer par un cadre, comme Colonne"));
        }
        let fin = l.place;
        let reste = source[fin..].split('\n').next().unwrap_or("").trim();
        if !reste.is_empty() && !reste.starts_with('#') {
            return Err(l.refus("la vue contient un calcul après ses éléments"));
        }
        Ok(Self {
            racine,
            zone: (debut, fin),
        })
    }

    /// Le programme avec ce dessin à la place de l'ancien.
    pub fn poser(&self, source: &str) -> String {
        let (debut, fin) = self.zone;
        let mut corps = String::new();
        self.racine.ecrire(4, &mut corps);
        let (avant, apres) = (&source[..debut], &source[fin..]);
        let sans = format!("{avant}\0{apres}");
        importer(&sans, &self.racine).replacen('\0', corps.trim_start(), 1)
    }
}

/// Met à jour la ligne `depuis écran importer`.
fn importer(source: &str, racine: &Piece) -> String {
    const DEBUT: &str = "depuis écran importer ";
    let mut noms: Vec<&str> = racine
        .parcourir()
        .iter()
        .map(|(_, p)| p.modele.genre)
        .collect();
    let ancienne = source.lines().find(|l| {
        l.strip_prefix(DEBUT)
            .is_some_and(|s| !s.contains(['(', '\\', '#']) && !s.contains(" comme "))
    });
    let reste = ancienne.map_or(source.to_string(), |a| source.replacen(a, "", 1));
    let employe = |nom: &str| {
        reste.match_indices(nom).any(|(i, _)| {
            let lettre = |c: Option<char>| c.is_some_and(|c| c.is_alphanumeric() || c == '_');
            !lettre(reste[..i].chars().next_back())
                && !lettre(reste[i + nom.len()..].chars().next())
        })
    };
    let anciens: Vec<&str> = ancienne
        .and_then(|l| l.strip_prefix(DEBUT))
        .map(|s| {
            s.split(',')
                .map(str::trim)
                .filter(|n| !n.is_empty())
                .collect()
        })
        .unwrap_or_default();
    noms.extend(anciens.iter().filter(|n| modele(n).is_some() && employe(n)));
    noms.sort_unstable();
    noms.dedup();
    noms.extend(anciens.iter().filter(|n| modele(n).is_none()));
    let neuve = format!("{DEBUT}{}", noms.join(", "));
    match ancienne {
        Some(a) => source.replacen(a, &neuve, 1),
        None => {
            // Après les commentaires du début.
            let tete: usize = source
                .split_inclusive('\n')
                .take_while(|l| l.starts_with('#') || l.trim().is_empty())
                .map(str::len)
                .sum();
            format!("{}{neuve}\n{}", &source[..tete], &source[tete..])
        }
    }
}

struct Lecteur<'a> {
    source: &'a str,
    place: usize,
}

impl Lecteur<'_> {
    fn refus(&self, raison: impl Into<String>) -> Refus {
        Refus {
            ligne: Some(self.source[..self.place].matches('\n').count()),
            raison: raison.into(),
        }
    }

    fn reste(&self) -> &str {
        &self.source[self.place..]
    }

    fn avancer(&mut self) {
        self.place += self.reste().len() - self.reste().trim_start().len();
    }

    fn passer(&mut self, signe: &str) -> bool {
        self.avancer();
        let oui = self.reste().starts_with(signe);
        if oui {
            self.place += signe.len();
        }
        oui
    }

    fn exiger(&mut self, signe: &str) -> Result<(), Refus> {
        match self.passer(signe) {
            true => Ok(()),
            false if self.reste().starts_with('#') => {
                Err(self.refus("un commentaire placé dans la vue serait perdu"))
            }
            false => Err(self.refus(format!("« {signe} » attendu"))),
        }
    }

    fn mot(&mut self) -> String {
        self.avancer();
        let mot: String = self
            .reste()
            .chars()
            .take_while(|c| c.is_alphanumeric() || *c == '_')
            .collect();
        self.place += mot.len();
        mot
    }

    /// Une valeur, telle qu'elle est écrite, jusqu'à la virgule ou la
    /// parenthèse qui la suit.
    fn valeur(&mut self) -> Result<String, Refus> {
        self.avancer();
        let debut = self.place;
        let mut ouvrants = 0usize;
        let mut guillemet: Option<char> = None;
        let mut echappe = false;
        for (i, c) in self.source[debut..].char_indices() {
            if let Some(g) = guillemet {
                match c {
                    '\n' => break,
                    _ if echappe => echappe = false,
                    '\\' => echappe = true,
                    c if c == g => guillemet = None,
                    _ => {}
                }
                continue;
            }
            match c {
                '"' | '\'' => guillemet = Some(c),
                '(' | '[' | '{' => ouvrants += 1,
                '#' => {
                    self.place = debut + i;
                    return Err(self.refus("un commentaire placé dans la vue serait perdu"));
                }
                ',' | ')' | ']' | '}' if ouvrants == 0 => {
                    self.place = debut + i;
                    let lue = self.source[debut..debut + i].trim_end();
                    return match lue.is_empty() {
                        true => Err(self.refus("une valeur manque")),
                        false => Ok(lue.to_string()),
                    };
                }
                ')' | ']' | '}' => ouvrants -= 1,
                _ => {}
            }
        }
        Err(self.refus("la vue n'est pas terminée"))
    }

    fn piece(&mut self) -> Result<Piece, Refus> {
        let depart = self.place;
        let genre = self.mot();
        let Some(modele) = modele(&genre) else {
            self.place = depart;
            return Err(match self.reste().starts_with('#') {
                true => self.refus("un commentaire placé dans la vue serait perdu"),
                false => self.refus(format!("l'élément « {genre} » est inconnu du dessin")),
            });
        };
        let mut p = Piece {
            modele,
            options: Vec::new(),
            enfants: Vec::new(),
        };
        let mut liens = Vec::new();
        self.exiger("(")?;
        while !self.passer(")") {
            self.argument(&mut p, &mut liens)?;
            if !self.passer(",") {
                self.exiger(")")?;
                break;
            }
        }
        // Le dessin refait les liens à partir du nom : ils doivent s'y accorder.
        let nom = en_litteral(&p.nom());
        let attendus = match modele.lien {
            Lien::Aucun => vec![],
            Lien::Geste => vec![format!("gestes.obtenir({nom})")],
            Lien::Valeur(d) if modele.genre == "Progression" => {
                vec![format!("valeurs.obtenir({nom}, {d})")]
            }
            Lien::Valeur(d) => vec![
                format!("valeurs.obtenir({nom}, {d})"),
                format!("gestes.obtenir({nom})"),
            ],
        };
        if liens != attendus {
            self.place = depart;
            self.avancer();
            return Err(self.refus(format!(
                "les liens de {} avec le programme ont été changés à la main",
                p.modele.genre
            )));
        }
        Ok(p)
    }

    fn argument(&mut self, p: &mut Piece, liens: &mut Vec<String>) -> Result<(), Refus> {
        self.avancer();
        let depart = self.place;
        let mot = self.mot();
        if !mot.is_empty() && self.passer("=") && !self.reste().starts_with('=') {
            let valeur = self.valeur()?;
            if mot == "au_changement" && valeur.starts_with("gestes.obtenir(") {
                liens.push(valeur);
            } else {
                p.options.push((mot, valeur));
            }
            return Ok(());
        }
        self.place = depart;
        if modele(&mot).is_some() {
            if !p.modele.cadre {
                return Err(self.refus(format!(
                    "{} ne contient pas d'autre élément",
                    p.modele.genre
                )));
            }
            p.enfants.push(self.piece()?);
            return Ok(());
        }
        let valeur = self.valeur()?;
        if valeur.starts_with("gestes.obtenir(") || valeur.starts_with("valeurs.obtenir(") {
            liens.push(valeur);
            return Ok(());
        }
        self.place = depart;
        if p.modele.ecrit && p.brute("écrit").is_none() && en_clair(&valeur).is_some() {
            self.valeur()?;
            p.options.insert(0, ("écrit".into(), valeur));
            return Ok(());
        }
        Err(self.refus(format!(
            "« {} » n'est pas un élément du dessin",
            valeur.lines().next().unwrap_or("")
        )))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use ecran::depot::Place;

    #[test]
    fn le_dessin_se_relit_et_ne_touche_que_la_vue() {
        let source = modele_de_fichier() + "\n# À moi\nx = \"Colonne\"  # reste\n";
        let mut d = Dessin::lire(&source).unwrap();
        assert_eq!(d.poser(&source), source);
        for (i, m) in MODELES.iter().enumerate() {
            assert!(d.racine.inserer(&[i], Piece::creer(m.genre).unwrap()));
        }
        d.racine
            .sous_mut(&[5])
            .unwrap()
            .regler_texte("écrit", "Dis \"oui\"\\\n");
        let neuf = d.poser(&source);
        assert!(
            neuf.ends_with("\n# À moi\nx = \"Colonne\"  # reste\n"),
            "{neuf}"
        );
        assert!(neuf.contains("depuis écran importer Bouton, Carte, Case, Champ, Colonne, Curseur, Défilant, Grille, Ligne, Progression, Ressort, Séparateur, Texte, Titre, lancer\n"), "{neuf}");
        let relu = Dessin::lire(&neuf).unwrap();
        assert!(relu.racine == d.racine);
        assert_eq!(relu.poser(&neuf), neuf);
        feron::analyser(&neuf).unwrap();
    }

    #[test]
    fn une_option_inconnue_est_gardee_et_un_calcul_refuse() {
        let source = "fonction vue(valeurs, gestes):\n    renvoyer Colonne(Texte(\"a\", fond=choisir(1, [2, 3])), intérieur=(8, 12))\n";
        let mut d = Dessin::lire(source).unwrap();
        d.racine.inserer(&[1], Piece::creer("Ressort").unwrap());
        let neuf = d.poser(source);
        assert!(neuf.starts_with("depuis écran importer Colonne, Ressort, Texte\n"));
        assert!(
            neuf.contains("Texte(\"a\", fond=choisir(1, [2, 3])),"),
            "{neuf}"
        );
        assert!(neuf.contains("intérieur=(8, 12),"));
        let refuse = |vue: &str| {
            let source = format!("fonction vue(valeurs, gestes):\n    renvoyer {vue}\n");
            Dessin::lire(&source).err().unwrap()
        };
        assert_eq!(
            refuse("Colonne(\n        Texte(\"a\"),  # note\n    )").ligne,
            Some(2)
        );
        assert!(refuse("Colonne(*lignes)").raison.contains("*lignes"));
        assert!(refuse("Colonne(Tableau([]))").raison.contains("Tableau"));
        assert!(refuse("Texte(\"a\")").raison.contains("cadre"));
        assert!(refuse("Colonne(Bouton(\"a\", gestes.obtenir(\"b\")))")
            .raison
            .contains("liens"));
        assert!(
            refuse("Colonne(").raison.contains("inconnu")
                || refuse("Colonne(").raison.contains("terminée")
        );
        assert!(Dessin::lire("x = 1\n").is_err());
        assert!(Dessin::lire(
            "fonction vue(valeurs, gestes):\n    x = 1\n    renvoyer Colonne()\n"
        )
        .is_err());
    }

    #[test]
    fn une_piece_deplacee_garde_les_autres_en_ordre() {
        let mut r = Piece::creer("Colonne").unwrap();
        for g in ["Titre", "Ligne", "Bouton"] {
            r.inserer(&[r.enfants.len()], Piece::creer(g).unwrap());
        }
        let noms = |r: &Piece| -> Vec<String> {
            r.parcourir()
                .iter()
                .map(|(c, p)| format!("{}{}", c.len(), p.modele.genre))
                .collect()
        };
        let vers = r.arrivee(&[1], Place::Dans).unwrap();
        assert_eq!(r.deplacer(&[0], &vers), Some(vec![0, 0]));
        assert_eq!(noms(&r), ["0Colonne", "1Ligne", "2Titre", "1Bouton"]);
        let vers = r.arrivee(&[1], Place::Apres).unwrap();
        assert_eq!(r.deplacer(&[0, 0], &vers), Some(vec![2]));
        assert_eq!(noms(&r), ["0Colonne", "1Ligne", "1Bouton", "1Titre"]);
        // Ni dans soi-même, ni à la même place, ni la racine.
        assert_eq!(r.deplacer(&[0], &[0, 0]), None);
        assert_eq!(r.deplacer(&[0], &[1]), None);
        assert_eq!(r.deplacer(&[], &[0]), None);
        assert_eq!(noms(&r).len(), 4);
    }
}
