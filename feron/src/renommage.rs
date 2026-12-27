//! Renomme un nom dans tous les fichiers d'un projet.
//!
//! Dans le doute, rien n'est changé et la raison est donnée : un renommage
//! incomplet casserait un programme sans que l'auteur le voie.

use crate::erreurs::Etendue;
use crate::fournis;
use crate::monde::{racine_des_tests, trouver};
use crate::symboles::{contient, Import, Membre, Occurrence, Sorte, Symboles};
use crate::verification::{fichiers_de, meme_programme};
use crate::vocabulaire;
use std::collections::{BTreeMap, HashMap, HashSet};
use std::path::{Path, PathBuf};
use std::rc::Rc;

mod membres;

pub struct Demande<'a> {
    pub chemin: &'a Path,
    pub ligne: usize,
    pub colonne: usize,
    pub nouveau: &'a str,
    /// Dossier ouvert dans l'éditeur.
    pub racine: Option<&'a Path>,
    /// Textes en cours d'écriture : ils comptent à la place du disque.
    pub ouverts: &'a HashMap<PathBuf, String>,
}

/// Places à changer dans un fichier.
pub struct Changement {
    pub chemin: PathBuf,
    pub texte: String,
    pub places: Vec<Etendue>,
}

pub fn renommer(d: &Demande) -> Result<Vec<Changement>, String> {
    let mot = d.nouveau.trim();
    let valable = mot.starts_with(|c: char| c.is_alphabetic() || c == '_')
        && mot.chars().all(|c| c.is_alphanumeric() || c == '_')
        && vocabulaire::chercher(mot).is_none();
    if !valable {
        return Err(format!("« {mot} » ne peut pas être un nom"));
    }
    let mut projet = Projet::nouveau(d);
    let cible = projet.designer(d)?;
    if let Some(famille) = cible.famille {
        projet.membre_libre(famille, mot)?;
    }
    let changements = projet.changer(&cible)?;
    for c in &changements {
        if let Err(e) = crate::analyser(&c.texte) {
            let (nom, ligne) = (nom_court(&c.chemin), e.etendue.ligne);
            return Err(format!(
                "corrigez d'abord {nom}, ligne {ligne} : {}",
                e.message
            ));
        }
        let essai = remplacer(&c.texte, &c.places, mot);
        if !meme_programme(&c.texte, &essai, &cible.nom, mot) {
            return Err(format!(
                "ce changement modifierait le programme : « {mot} » a peut-être déjà un sens \
                 dans {}",
                nom_court(&c.chemin)
            ));
        }
    }
    Ok(changements)
}

/// Toutes les places du nom sous le curseur, sans rien changer. `nouveau` n'est
/// pas lu.
pub fn emplois(d: &Demande) -> Result<Vec<Changement>, String> {
    let mut projet = Projet::nouveau(d);
    let cible = projet.designer(d)?;
    projet.changer(&cible)
}

/// Un membre d'un objet, tel qu'un éditeur le propose.
pub struct MembreVu {
    pub nom: String,
    pub methode: bool,
    /// La ligne qui le définit ; vide s'il vient de Feron.
    pub ecrit: String,
}

/// Les membres de l'objet écrit avant un point : `livre`, `soi.livre`,
/// `Livre()` ou `livres[]`. Rien si sa classe n'est pas connue. `colonne` et
/// `nouveau` ne sont pas lus.
pub fn membres_de(d: &Demande, objet: &str) -> Option<Vec<MembreVu>> {
    Projet::nouveau(d).membres_visibles(d.ligne, objet)
}

/// Vrai si les deux chemins mènent au même fichier.
pub fn meme_fichier(a: &Path, b: &Path) -> bool {
    let reel = |p: &Path| std::fs::canonicalize(p).ok();
    a == b || a.file_name() == b.file_name() && reel(a).is_some_and(|a| Some(a) == reel(b))
}

/// Vrai pour un module contenu dans l'exécutable.
fn module_fourni(chemin: &Path) -> bool {
    fournis::module(chemin).is_some()
}

fn nom_court(chemin: &Path) -> String {
    let nom = chemin.file_name().unwrap_or(chemin.as_os_str());
    format!("« {} »", nom.to_string_lossy())
}

/// Nom par lequel un programme importe ce fichier.
fn nom_du_module(chemin: &Path) -> Option<String> {
    let nom = chemin.file_stem()?;
    let nom = match nom == "__init__" {
        true => chemin.parent()?.file_name()?,
        false => nom,
    };
    Some(nom.to_string_lossy().into_owned())
}

/// Sans dossier donné par l'éditeur, le projet remonte jusqu'aux programmes qui
/// parlent de ce dossier : `importer outils.nombres` se lit au-dessus
/// d'`outils`. Un programme sans rapport ne l'agrandit pas.
fn racine_probable(chemin: &Path) -> PathBuf {
    let depart = racine_des_tests(chemin);
    let en_parle = |dossier: &&Path| {
        let suite = depart.strip_prefix(dossier).ok();
        let Some(nom) = suite.and_then(|s| s.iter().next()) else {
            return false;
        };
        let nom = nom.to_string_lossy();
        let entrees = std::fs::read_dir(dossier).into_iter().flatten().flatten();
        let chemins = entrees.map(|e| e.path());
        let mut programmes = chemins.filter(|p| p.extension() == chemin.extension());
        programmes.any(|p| std::fs::read_to_string(p).is_ok_and(|t| t.contains(&*nom)))
    };
    let dossiers = depart.ancestors().skip(1).take(4);
    let dernier = dossiers.filter(en_parle).last();
    dernier.unwrap_or(depart).to_path_buf()
}

/// Le nom choisi et le fichier où il reçoit sa valeur.
struct Cible {
    chemin: PathBuf,
    nom: String,
    /// Occurrence d'un nom propre à une fonction ; les autres se voient dans
    /// tout le projet.
    local: Option<Occurrence>,
    /// Pour un membre, ses classes : voir [`membres`].
    famille: Option<usize>,
}

impl Cible {
    fn membre(chemin: &Path, nom: &str, famille: usize) -> Self {
        Self {
            chemin: chemin.to_path_buf(),
            nom: nom.to_string(),
            local: None,
            famille: Some(famille),
        }
    }
}

struct Lu {
    texte: String,
    symboles: Symboles,
}

struct Projet<'a> {
    racine: PathBuf,
    ouverts: &'a HashMap<PathBuf, String>,
    fichiers: Option<Vec<PathBuf>>,
    lus: HashMap<PathBuf, Rc<Lu>>,
    depart: &'a Path,
    classes: Option<Rc<membres::Classes>>,
    piste: membres::Piste,
}

impl<'a> Projet<'a> {
    fn nouveau(d: &Demande<'a>) -> Self {
        let donnee = d.racine.filter(|r| d.chemin.starts_with(r));
        Self {
            racine: donnee.map_or_else(|| racine_probable(d.chemin), Path::to_path_buf),
            ouverts: d.ouverts,
            fichiers: None,
            lus: HashMap::new(),
            depart: d.chemin,
            classes: None,
            piste: membres::Piste::default(),
        }
    }

    /// Fichiers Feron du projet, sans ceux des paquets installés.
    fn fichiers(&mut self) -> Result<Vec<PathBuf>, String> {
        if self.fichiers.is_none() {
            let mut fichiers = fichiers_de(&self.racine)?;
            if !fichiers.iter().any(|f| meme_fichier(f, self.depart)) {
                fichiers.push(self.depart.to_path_buf());
            }
            self.fichiers = Some(fichiers);
        }
        Ok(self.fichiers.clone().unwrap_or_default())
    }

    /// Le fichier tel que le projet le nomme.
    fn du_projet(&mut self, chemin: &Path) -> Result<Option<PathBuf>, String> {
        let mut fichiers = self.fichiers()?.into_iter();
        Ok(fichiers.find(|f| meme_fichier(f, chemin)))
    }

    fn texte(&self, chemin: &Path) -> Result<String, String> {
        if module_fourni(chemin) {
            let octets = fournis::lire(chemin).map_err(|e| e.to_string())?;
            return Ok(String::from_utf8_lossy(&octets).into_owned());
        }
        let ouvert = self.ouverts.get(chemin).or_else(|| {
            let mut ouverts = self.ouverts.iter();
            let trouve = ouverts.find(|(c, _)| meme_fichier(c, chemin));
            trouve.map(|(_, texte)| texte)
        });
        let texte = match ouvert {
            Some(texte) => texte.clone(),
            None => std::fs::read_to_string(chemin)
                .map_err(|e| format!("impossible de lire {} ({e})", nom_court(chemin)))?,
        };
        // L'éditeur ne compte pas la marque placée en tête du fichier.
        Ok(texte.strip_prefix('\u{feff}').unwrap_or(&texte).to_string())
    }

    fn contient(&self, chemin: &Path, mots: &[&str]) -> bool {
        let texte = self.texte(chemin);
        texte.is_ok_and(|t| mots.iter().all(|mot| t.contains(mot)))
    }

    fn lire(&mut self, chemin: &Path) -> Result<Rc<Lu>, String> {
        if let Some(lu) = self.lus.get(chemin) {
            return Ok(lu.clone());
        }
        let texte = self.texte(chemin)?;
        let symboles = Symboles::lire(&texte)
            .map_err(|e| format!("corrigez d'abord {} : {}", nom_court(chemin), e.message))?;
        let lu = Rc::new(Lu { texte, symboles });
        self.lus.insert(chemin.to_path_buf(), lu.clone());
        Ok(lu)
    }

    /// Fichiers que ce module peut désigner. Le programme lancé peut être dans
    /// n'importe quel dossier au-dessus de celui qui importe.
    fn modules(&self, depuis: &Path, module: &str) -> Vec<PathBuf> {
        let dossiers = depuis.ancestors().skip(1);
        let mut trouves: Vec<PathBuf> = Vec::new();
        for dossier in dossiers.take_while(|d| d.starts_with(&self.racine)) {
            if let Some(Some(fichier)) = trouver(Some(dossier), Some(depuis), module) {
                if !trouves.contains(&fichier) {
                    trouves.push(fichier);
                }
            }
        }
        // Un fichier du projet passe avant le module fourni du même nom.
        if trouves.iter().any(|f| fournis::module(f).is_none()) {
            trouves.retain(|f| fournis::module(f).is_none());
        }
        trouves
    }

    /// Vrai si ce module est le fichier donné ; une erreur s'il peut en être
    /// un autre.
    fn mene_a(&self, depuis: &Path, module: &str, cible: &Path) -> Result<bool, String> {
        let trouves = self.modules(depuis, module);
        let oui = trouves.iter().filter(|f| meme_fichier(f, cible)).count();
        if oui > 0 && oui < trouves.len() {
            return Err(format!(
                "dans {}, « {module} » peut désigner plusieurs fichiers",
                nom_court(depuis)
            ));
        }
        Ok(oui > 0)
    }

    /// Le nom sous le curseur.
    fn designer(&mut self, d: &Demande) -> Result<Cible, String> {
        let lu = self.lire(d.chemin)?;
        let s = &lu.symboles;
        let ici = |e: Etendue| contient(e, d.ligne, d.colonne);
        if let Some(m) = s.membres.iter().find(|m| ici(m.place)) {
            let mut imports = s.imports.iter();
            let voie = imports.find_map(|i| {
                let voie = voies(i).into_iter().find(|v| v.objet == m.objet)?;
                Some((voie.module, i.membre.is_some()))
            });
            return match voie {
                // `depuis m importer Compte` peut donner une classe.
                Some((module, pris)) if !pris || !self.modules(d.chemin, &module).is_empty() => {
                    self.definition(d.chemin, module, &m.nom)
                }
                _ => {
                    let famille = self.famille_du_membre(d.chemin, m)?;
                    Ok(Cible::membre(d.chemin, &m.nom, famille))
                }
            };
        }
        let pris = s.imports.iter().find(|i| i.place.is_some_and(ici));
        if let Some((i, nom)) = pris.and_then(|i| Some((i, i.membre.as_ref()?))) {
            return self.definition(d.chemin, i.module.clone(), nom);
        }
        let o = s
            .sous(d.ligne, d.colonne)
            .ok_or("seuls les noms de variables, de fonctions et de classes se renomment")?;
        let origine = s
            .origine(o)
            .ok_or(format!("« {} » est fourni par Feron", o.nom))?;
        let places = s.memes(o);
        let ecrit = |sorte| places.iter().any(|o| o.ecrite == Some(sorte));
        if ecrit(Sorte::Module) {
            return Err(
                "c'est le nom d'un module : renommez son fichier, ou écrivez \
                        « comme » dans l'import"
                    .into(),
            );
        }
        if ecrit(Sorte::Importe) {
            let i = importe(s, &o.nom).ok_or("import inconnu")?;
            return self.definition(d.chemin, i.module.clone(), &o.nom);
        }
        if s.portees[origine].classe {
            let famille = self.famille_de_la_classe(d.chemin, origine, &o.nom)?;
            return Ok(Cible::membre(d.chemin, &o.nom, famille));
        }
        if ecrit(Sorte::Parametre) {
            self.nomme_dans_un_appel(d.chemin, &o.nom)?;
        }
        Ok(Cible {
            chemin: d.chemin.to_path_buf(),
            nom: o.nom.clone(),
            local: (origine != 0).then(|| o.clone()),
            famille: None,
        })
    }

    /// Suit les imports jusqu'au fichier qui donne sa valeur au nom.
    fn definition(
        &mut self,
        depuis: &Path,
        mut module: String,
        nom: &str,
    ) -> Result<Cible, String> {
        let mut depuis = depuis.to_path_buf();
        let mut vus = HashSet::new();
        loop {
            let trouves = self.modules(&depuis, &module);
            let [fichier] = trouves.as_slice() else {
                return Err(match trouves.len() {
                    0 => format!("« {module} » n'est pas un fichier Feron de ce projet"),
                    _ => format!("« {module} » peut désigner plusieurs fichiers"),
                });
            };
            if fournis::module(fichier).is_some() {
                return Err(format!("« {nom} » est fourni par Feron"));
            }
            let fichier = self.du_projet(fichier)?.ok_or(format!(
                "« {module} » est hors de ce projet, ou vient d'un paquet installé"
            ))?;
            let lu = self.lire(&fichier)?;
            let s = &lu.symboles;
            let ecrit = |o: &Occurrence| o.portee == 0 && o.ecrite.is_some() && o.nom == nom;
            if !s.occurrences.iter().any(ecrit) {
                let ici = nom_court(&fichier);
                return Err(format!("« {nom} » n'a pas été trouvé dans {ici}"));
            }
            let Some(i) = importe(s, nom) else {
                return Ok(Cible {
                    chemin: fichier,
                    nom: nom.to_string(),
                    local: None,
                    famille: None,
                });
            };
            if !vus.insert(fichier.clone()) {
                return Err("ces fichiers s'importent en rond".into());
            }
            module.clone_from(&i.module);
            depuis = fichier;
        }
    }

    /// Refuse un paramètre dont un appel donne la valeur par son nom.
    fn nomme_dans_un_appel(&mut self, chemin: &Path, nom: &str) -> Result<(), String> {
        for fichier in self.fichiers()? {
            if !self.contient(&fichier, &[nom]) {
                continue;
            }
            let Ok(lu) = self.lire(&fichier) else {
                continue;
            };
            let nomme = lu.symboles.nommes.iter().any(|n| n == nom);
            if nomme
                && (meme_fichier(&fichier, chemin)
                    || self.importe_enfin(&fichier, chemin, &mut HashSet::new()))
            {
                return Err(format!(
                    "un appel donne sa valeur par son nom, dans {} : {nom}=... ; changez-le à \
                     la main",
                    nom_court(&fichier)
                ));
            }
        }
        Ok(())
    }

    /// Vrai si un fichier en importe un autre, même à travers d'autres modules.
    fn importe_enfin(&mut self, depuis: &Path, cible: &Path, vus: &mut HashSet<PathBuf>) -> bool {
        if !vus.insert(depuis.to_path_buf()) {
            return false;
        }
        let Ok(lu) = self.lire(depuis) else {
            return false;
        };
        let mut suite = Vec::new();
        for i in &lu.symboles.imports {
            suite.extend(self.modules(depuis, &i.module));
            for voie in voies(i) {
                suite.extend(self.modules(depuis, &voie.module));
            }
        }
        suite.retain(|f| fournis::module(f).is_none());
        suite.iter().any(|f| meme_fichier(f, cible))
            || suite.iter().any(|f| self.importe_enfin(f, cible, vus))
    }

    /// Toutes les places à changer, fichier par fichier.
    fn changer(&mut self, cible: &Cible) -> Result<Vec<Changement>, String> {
        let nom = cible.nom.as_str();
        if let Some(famille) = cible.famille {
            return self.changer_le_membre(nom, famille);
        }
        let lu = self.lire(&cible.chemin)?;
        let s = &lu.symboles;
        let globale = |o: &&Occurrence| o.nom == nom && s.origine(o) == Some(0);
        let o = match &cible.local {
            Some(o) => o,
            None => s.occurrences.iter().find(globale).ok_or("nom inconnu")?,
        };
        let ici: Vec<Etendue> = s.memes(o).into_iter().map(|o| o.etendue).collect();
        let mut places = BTreeMap::from([(cible.chemin.clone(), ici)]);
        if cible.local.is_none() {
            // Un fichier qui importe le nom le donne à son tour.
            let mut sources = vec![cible.chemin.clone()];
            let mut suivante = 0;
            while let Some(source) = sources.get(suivante).cloned() {
                suivante += 1;
                let module = nom_du_module(&source).unwrap_or_default();
                for fichier in self.fichiers()? {
                    if meme_fichier(&fichier, &source) || !self.contient(&fichier, &[nom, &module])
                    {
                        continue;
                    }
                    let (trouvees, donne) = self.emplois(&fichier, &source, nom)?;
                    places.entry(fichier.clone()).or_default().extend(trouvees);
                    if donne && !sources.contains(&fichier) {
                        sources.push(fichier);
                    }
                }
            }
            self.rien_d_oublie(nom, &places)?;
        }
        self.ranger(places)
    }

    /// Met les places dans l'ordre du texte, chacune une seule fois.
    fn ranger(
        &mut self,
        places: BTreeMap<PathBuf, Vec<Etendue>>,
    ) -> Result<Vec<Changement>, String> {
        let mut changements = Vec::new();
        for (chemin, mut places) in places {
            places.sort_by_key(|e: &Etendue| (e.ligne, e.colonne));
            places.dedup();
            if !places.is_empty() {
                let texte = self.lire(&chemin)?.texte.clone();
                changements.push(Changement {
                    chemin,
                    texte,
                    places,
                });
            }
        }
        Ok(changements)
    }

    /// Places où `fichier` emploie le nom de `source`, et s'il le donne à son
    /// tour à ceux qui l'importent.
    fn emplois(
        &mut self,
        fichier: &Path,
        source: &Path,
        nom: &str,
    ) -> Result<(Vec<Etendue>, bool), String> {
        let lu = self.lire(fichier)?;
        let s = &lu.symboles;
        let (mut places, mut donne) = (Vec::new(), false);
        let du_nom = |i: &Import| -> Result<bool, String> {
            Ok(i.membre.as_deref() == Some(nom) && self.mene_a(fichier, &i.module, source)?)
        };
        for i in &s.imports {
            for voie in voies(i) {
                if !self.mene_a(fichier, &voie.module, source)? {
                    continue;
                }
                let membres = s.membres.iter();
                let trouves = membres.filter(|m| m.objet == voie.objet && m.nom == nom);
                places.extend(trouves.map(|m| m.place));
                module_suivi(s, i, &voie.objet, fichier)?;
            }
            let Some(place) = i.place else {
                continue;
            };
            if !du_nom(i)? {
                continue;
            }
            places.push(place);
            let mut occurrences = s.occurrences.iter();
            let recu = occurrences.find(|o| o.etendue == place && o.ecrite.is_some());
            // `importer nom comme autre` : seul l'import change.
            let Some(o) = recu else {
                continue;
            };
            for autre in s.imports.iter().filter(|a| a.nom == nom) {
                if !du_nom(autre)? {
                    return Err(ambigu(nom, fichier));
                }
            }
            places.extend(s.memes(o).into_iter().map(|o| o.etendue));
            donne |= s.origine(o) == Some(0);
        }
        Ok((places, donne))
    }

    /// Refuse si le nom est atteint à travers un autre module :
    /// `a.outils.nom`, où `a` importe `outils`.
    fn rien_d_oublie(
        &mut self,
        nom: &str,
        places: &BTreeMap<PathBuf, Vec<Etendue>>,
    ) -> Result<(), String> {
        for fichier in self.fichiers()? {
            if !self.contient(&fichier, &[nom]) {
                continue;
            }
            let Ok(lu) = self.lire(&fichier) else {
                continue;
            };
            let faites = places.get(&fichier).map_or(&[][..], Vec::as_slice);
            for m in &lu.symboles.membres {
                if m.nom == nom
                    && !faites.contains(&m.place)
                    && self.par_un_autre(&fichier, &lu.symboles, &m.objet)
                {
                    return Err(format!(
                        "« {}.{nom} », dans {}, passe par un autre module ; changez-le à la main",
                        m.objet,
                        nom_court(&fichier)
                    ));
                }
            }
        }
        Ok(())
    }

    /// Vrai si `objet` est un module qu'un autre module a importé.
    fn par_un_autre(&mut self, fichier: &Path, s: &Symboles, objet: &str) -> bool {
        // Module lu, et premier nom cherché dedans.
        let mut lectures: Vec<(String, String)> = Vec::new();
        for i in &s.imports {
            if let Some(membre) = &i.membre {
                if objet.split('.').next() == Some(i.nom.as_str()) {
                    lectures.push((i.module.clone(), membre.clone()));
                }
            }
            for voie in voies(i) {
                let reste = objet.strip_prefix(voie.objet.as_str());
                if let Some(reste) = reste.and_then(|r| r.strip_prefix('.')) {
                    let premier = reste.split('.').next().unwrap_or_default();
                    lectures.push((voie.module, premier.to_string()));
                }
            }
        }
        for (module, premier) in lectures {
            for f in self.modules(fichier, &module) {
                if module_fourni(&f) {
                    continue;
                }
                let Ok(lu) = self.lire(&f) else {
                    continue;
                };
                let mut imports = lu.symboles.imports.iter();
                if imports.any(|i| i.nom == premier && i.membre.is_none()) {
                    return true;
                }
            }
        }
        false
    }
}

/// Import qui donne ce nom sans le changer.
fn importe<'s>(s: &'s Symboles, nom: &str) -> Option<&'s Import> {
    let mut imports = s.imports.iter();
    imports.find(|i| i.nom == nom && i.membre.as_deref() == Some(nom))
}

/// Un module, et ce que le programme écrit pour l'employer.
struct Voie {
    module: String,
    objet: String,
}

/// `importer a.b` donne `a` et `a.b` ; `depuis a importer b` donne `a.b` si
/// `b` est un fichier.
fn voies(i: &Import) -> Vec<Voie> {
    let voie = |module: &str, objet: &str| Voie {
        module: module.to_string(),
        objet: objet.to_string(),
    };
    if let Some(membre) = &i.membre {
        return vec![voie(&format!("{}.{membre}", i.module), &i.nom)];
    }
    if i.renomme {
        return vec![voie(&i.entier, &i.nom)];
    }
    let points = i.entier.match_indices('.').map(|(p, _)| p);
    let fins = points.chain([i.entier.len()]);
    fins.map(|p| voie(&i.entier[..p], &i.entier[..p])).collect()
}

fn ambigu(nom: &str, fichier: &Path) -> String {
    let ici = nom_court(fichier);
    format!("« {nom} » désigne plusieurs choses dans {ici} ; changez-le à la main")
}

/// Refuse un module dont le nom sert à autre chose, ou qui est donné comme une
/// valeur : ses membres seraient alors employés sous un nom inconnu.
fn module_suivi(s: &Symboles, i: &Import, objet: &str, fichier: &Path) -> Result<(), String> {
    let du_nom = |nom: &str, ecrite: bool| {
        let occurrences = s.occurrences.iter();
        occurrences
            .filter(|o| o.nom == nom && o.ecrite.is_some() == ecrite)
            .count()
    };
    let imports: Vec<&Import> = s.imports.iter().filter(|a| a.nom == i.nom).collect();
    // `importer a.b` et `importer a.c` donnent le même `a`.
    let entier = i.membre.is_none() && !i.renomme;
    let memes = imports.iter().all(|a| {
        a.membre == i.membre && a.renomme == i.renomme && (entier || a.entier == i.entier)
    });
    if !memes || du_nom(&i.nom, true) != imports.len() {
        return Err(ambigu(&i.nom, fichier));
    }
    let membres_de = |objet: &str, nom: Option<&str>| {
        let du_nom = |m: &&Membre| m.objet == objet && nom.is_none_or(|n| m.nom == n);
        s.membres.iter().filter(du_nom).count()
    };
    let lus = match objet.rsplit_once('.') {
        Some((parent, nom)) => membres_de(parent, Some(nom)),
        None => du_nom(objet, false),
    };
    if lus != membres_de(objet, None) {
        return Err(format!(
            "dans {}, le module « {objet} » est employé comme une valeur ; changez ce nom à la \
             main",
            nom_court(fichier)
        ));
    }
    Ok(())
}

/// Remplace des noms, en partant de la fin pour garder les places justes.
fn remplacer(source: &str, places: &[Etendue], mot: &str) -> String {
    let mut lignes: Vec<Vec<char>> = source.split('\n').map(|l| l.chars().collect()).collect();
    let mut places = places.to_vec();
    places.sort_by_key(|e| std::cmp::Reverse((e.ligne, e.colonne)));
    for e in places {
        if let Some(ligne) = lignes.get_mut(e.ligne - 1) {
            let debut = (e.colonne - 1).min(ligne.len());
            let fin = (debut + e.longueur).min(ligne.len());
            ligne.splice(debut..fin, mot.chars());
        }
    }
    let lignes: Vec<String> = lignes.into_iter().map(String::from_iter).collect();
    lignes.join("\n")
}

#[cfg(test)]
mod essais {
    use super::*;

    /// Écrit ces fichiers, renomme le nom placé après `¦`, et rend les
    /// fichiers changés.
    pub(super) fn essayer(
        dossier: &str,
        fichiers: &[(&str, &str)],
        nouveau: &str,
    ) -> Result<Vec<(String, String)>, String> {
        let racine = std::env::temp_dir()
            .join(format!("feron-renommage-{}", std::process::id()))
            .join(dossier);
        let _ = std::fs::remove_dir_all(&racine);
        let mut curseur = None;
        for (nom, texte) in fichiers {
            let chemin = racine.join(nom);
            std::fs::create_dir_all(chemin.parent().unwrap()).unwrap();
            if let Some((avant, _)) = texte.split_once('¦') {
                let ligne = avant.matches('\n').count() + 1;
                let debut = avant.rsplit('\n').next().unwrap_or_default();
                curseur = Some((chemin.clone(), ligne, debut.chars().count() + 1));
            }
            std::fs::write(chemin, texte.replace('¦', "")).unwrap();
        }
        let (chemin, ligne, colonne) = curseur.expect("un curseur");
        let resultat = renommer(&Demande {
            chemin: &chemin,
            ligne,
            colonne,
            nouveau,
            racine: Some(&racine),
            ouverts: &HashMap::new(),
        });
        let changes = resultat.map(|changements| {
            let changements = changements.into_iter();
            changements
                .map(|c| {
                    let nom = c.chemin.strip_prefix(&racine).unwrap();
                    let nom = nom.to_string_lossy().replace('\\', "/");
                    (nom, remplacer(&c.texte, &c.places, nouveau))
                })
                .collect()
        });
        let _ = std::fs::remove_dir_all(&racine);
        changes
    }

    pub(super) fn paires(attendus: &[(&str, &str)]) -> Vec<(String, String)> {
        let attendus = attendus.iter();
        attendus
            .map(|(n, t)| (n.to_string(), t.to_string()))
            .collect()
    }

    const OUTILS: &str = "fonction aider(x):\n    renvoyer x\n";
    const OUTILS_CHANGE: &str = "fonction soutenir(x):\n    renvoyer x\n";

    #[test]
    fn partout_quel_que_soit_l_import() {
        let attendu = paires(&[
            (
                "a.fe",
                "importer outils\nafficher(f\"{outils.soutenir(1)}\")\n",
            ),
            (
                "b.fe",
                "depuis outils importer soutenir\nafficher(soutenir(1))\n",
            ),
            (
                "c.fe",
                "importer soutenir comme aide depuis outils\nafficher(aide(1))\n",
            ),
            ("d.fe", "importer outils comme o\no.soutenir(1)\n"),
            ("outils.fe", OUTILS_CHANGE),
        ]);
        // Le curseur donne le même résultat depuis la définition, un membre,
        // un nom importé ou l'import lui-même.
        for ici in 0..5 {
            let curseur = |rang, avant: &str, apres: &str| {
                let marque = if rang == ici { "¦" } else { "" };
                format!("{avant}{marque}{apres}")
            };
            let a = curseur(1, "importer outils\nafficher(f\"{outils.", "aider(1)}\")\n");
            let b = curseur(2, "depuis outils importer aider\nafficher(", "aider(1))\n");
            let c = curseur(
                3,
                "importer ",
                "aider comme aide depuis outils\nafficher(aide(1))\n",
            );
            let d = curseur(4, "importer outils comme o\no.", "aider(1)\n");
            let outils = curseur(0, "fonction ", "aider(x):\n    renvoyer x\n");
            let fichiers = [
                ("a.fe", a.as_str()),
                ("b.fe", &b),
                ("c.fe", &c),
                ("d.fe", &d),
                // Un autre `aider`, sans rapport.
                ("e.fe", "fonction aider():\n    rien\nx = [1]\nx.aider\n"),
                ("outils.fe", &outils),
            ];
            assert_eq!(essayer("partout", &fichiers, "soutenir").unwrap(), attendu);
        }
    }

    #[test]
    fn a_travers_un_module_et_des_dossiers() {
        let changes = essayer(
            "chaine",
            &[
                ("outils/nombres.fe", "fonction ¦aider(x):\n    renvoyer x\n"),
                ("milieu.fe", "depuis outils.nombres importer aider\n"),
                ("fin.fe", "importer milieu\nmilieu.aider(1)\n"),
                (
                    "long.fe",
                    "importer outils.nombres\noutils.nombres.aider(1)\n",
                ),
                (
                    "court.fe",
                    "depuis outils importer nombres\nnombres.aider(1)\n",
                ),
                (
                    "tests/essai.fe",
                    "importer outils.nombres comme n\nn.aider(1)\n",
                ),
            ],
            "soutenir",
        );
        let attendu = paires(&[
            (
                "court.fe",
                "depuis outils importer nombres\nnombres.soutenir(1)\n",
            ),
            ("fin.fe", "importer milieu\nmilieu.soutenir(1)\n"),
            (
                "long.fe",
                "importer outils.nombres\noutils.nombres.soutenir(1)\n",
            ),
            ("milieu.fe", "depuis outils.nombres importer soutenir\n"),
            ("outils/nombres.fe", OUTILS_CHANGE),
            (
                "tests/essai.fe",
                "importer outils.nombres comme n\nn.soutenir(1)\n",
            ),
        ]);
        assert_eq!(changes.unwrap(), attendu);
    }

    #[test]
    fn le_projet_se_devine_sans_editeur() {
        let base = std::env::temp_dir()
            .join(format!("feron-renommage-{}", std::process::id()))
            .join("devine");
        let _ = std::fs::remove_dir_all(&base);
        let projet = base.join("projet");
        let nombres = projet.join("calculs/fins/nombres.fe");
        std::fs::create_dir_all(nombres.parent().unwrap()).unwrap();
        std::fs::write(&nombres, OUTILS).unwrap();
        assert_eq!(racine_probable(&nombres), nombres.parent().unwrap());
        std::fs::write(base.join("autre.fe"), "afficher(1)\n").unwrap();
        std::fs::write(projet.join("a.fe"), "importer calculs.fins.nombres\n").unwrap();
        assert_eq!(racine_probable(&nombres), projet);
        std::fs::remove_dir_all(&base).unwrap();
    }

    #[test]
    fn un_nom_local_reste_dans_son_fichier() {
        let changes = essayer(
            "local",
            &[
                (
                    "outils.fe",
                    "fonction aider(x):\n    ¦y = x\n    renvoyer y\ny = 2\n",
                ),
                ("a.fe", "importer outils\nafficher(outils.y)\n"),
            ],
            "z",
        );
        let attendu = "fonction aider(x):\n    z = x\n    renvoyer z\ny = 2\n";
        assert_eq!(changes.unwrap(), paires(&[("outils.fe", attendu)]));
        // Le nom donné par « comme » n'appartient qu'à ce fichier.
        let changes = essayer(
            "comme",
            &[
                ("outils.fe", OUTILS),
                (
                    "a.fe",
                    "depuis outils importer aider comme aide\n¦aide(1)\n",
                ),
            ],
            "appui",
        );
        let attendu = "depuis outils importer aider comme appui\nappui(1)\n";
        assert_eq!(changes.unwrap(), paires(&[("a.fe", attendu)]));
    }

    #[test]
    fn dans_le_doute_rien_ne_change() {
        let outils = ("outils.fe", "fonction ¦aider(x):\n    renvoyer x\n");
        for (rang, (programme, raison)) in [
            (
                "importer outils\nm = outils\nm.aider(1)\n",
                "comme une valeur",
            ),
            (
                "importer outils\noutils = 1\nafficher(outils, \"aider\")\n",
                "plusieurs choses",
            ),
            (
                "depuis outils importer aider\nsoutenir = 1\n",
                "déjà un sens",
            ),
            (
                "depuis outils importer aider\nsi (\n",
                "corrigez d'abord « a.fe »",
            ),
            (
                "depuis outils importer aider\nx = 1; y = aider(2)\n",
                "corrigez d'abord « a.fe », ligne 2 : « ; » n'existe pas",
            ),
            (
                "depuis outils importer aider\ndepuis autre importer aider\n",
                "plusieurs choses",
            ),
            (
                "importer milieu\nmilieu.outils.aider(1)\n",
                "passe par un autre module",
            ),
            (
                "depuis milieu importer outils\noutils.aider(1)\n",
                "passe par un autre module",
            ),
        ]
        .into_iter()
        .enumerate()
        {
            let fichiers = [
                outils,
                ("a.fe", programme),
                ("autre.fe", OUTILS),
                ("milieu.fe", "importer outils\n"),
            ];
            let refus = essayer(&format!("doute{rang}"), &fichiers, "soutenir");
            let refus = refus.expect_err(programme);
            assert!(refus.contains(raison), "{programme}\n{refus}");
        }
    }

    #[test]
    fn les_refus_sont_expliques() {
        for (rang, (programme, raison)) in [
            ("importer dates\ndates.¦aujourdhui()\n", "fourni par Feron"),
            ("importer ¦outils\noutils.aider(1)\n", "nom d'un module"),
            (
                "importer json_absent\njson_absent.¦aider()\n",
                "n'est pas un fichier Feron",
            ),
            ("importer outils\noutils.¦absent()\n", "n'a pas été trouvé"),
            (
                "depuis outils importer aider\naider.¦nom\n",
                "membres d'une classe",
            ),
            ("x = [1]\nx.¦compter(1)\n", "membres d'une classe"),
            ("¦afficher(1)\n", "fourni par Feron"),
        ]
        .into_iter()
        .enumerate()
        {
            let fichiers = [("a.fe", programme), ("outils.fe", OUTILS)];
            let refus = essayer(&format!("refus{rang}"), &fichiers, "soutenir");
            let refus = refus.expect_err(programme);
            assert!(refus.contains(raison), "{programme}\n{refus}");
        }
        // Un appel, dans un autre fichier, donne la valeur par le nom.
        let parametre = ("outils.fe", "fonction aider(¦x):\n    renvoyer x\n");
        let appel = ("a.fe", "importer outils\noutils.aider(x=1)\n");
        let refus = essayer("nomme", &[parametre, appel], "valeur").unwrap_err();
        assert!(refus.contains("« a.fe » : x=..."), "{refus}");
        let sans_rapport = ("a.fe", "fonction f(x):\n    rien\nf(x=1)\n");
        let changes = essayer("libre", &[parametre, sans_rapport], "valeur").unwrap();
        assert_eq!(changes.len(), 1);
    }
}
