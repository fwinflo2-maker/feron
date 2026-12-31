//! `feron suivre` : un programme prend ses modifications sans perdre son état.
//!
//! Quand un fichier change, ses fonctions, ses classes, ses constantes et ses
//! imports sont définis à nouveau dans le module en place. Une variable qui a
//! déjà une valeur la garde. Un objet existant suit sa classe tant qu'elle
//! déclare les mêmes membres et a les mêmes ancêtres ; sinon les objets neufs
//! seuls prennent la nouvelle.

use crate::ast::{Action, Cible, Source};
use crate::commande::signaler;
use crate::erreurs::Erreur;
use crate::eval::{Donnees, Evaluateur};
use crate::fournis;
use crate::modele::Modele;
use crate::monde::Module;
use crate::valeurs::{Classe, Valeur};
use std::path::{Path, PathBuf};
use std::rc::Rc;
use std::time::SystemTime;

/// Ce qui distingue une version d'un fichier de la suivante.
pub(crate) type Version = Option<(SystemTime, u64)>;

pub(crate) fn version(fichier: &Path) -> Version {
    let infos = std::fs::metadata(fichier).ok()?;
    Some((infos.modified().ok()?, infos.len()))
}

impl Evaluateur {
    /// Recharge ce qui a changé et renvoie les noms des fichiers relus.
    /// `None` si le programme n'est pas lancé par `feron suivre`.
    pub(crate) fn recharger(&mut self) -> Option<Vec<String>> {
        if !self.monde.suivre {
            return None;
        }
        // Dans une fenêtre, le programme ne finit pas : son texte paraît ici.
        let _ = std::io::Write::flush(&mut *self.monde.sortie.borrow_mut());
        let modules = self.modules_du_projet();
        let mut changes = Vec::new();
        for (module, fichier) in &modules {
            let vue = version(fichier);
            let avant = (self.monde.versions.borrow_mut()).insert(fichier.clone(), vue);
            // Un fichier absent est peut-être en train d'être enregistré.
            if avant.is_some_and(|a| a != vue) && vue.is_some() {
                changes.push((module, fichier));
            }
        }
        if changes.is_empty() {
            return Some(Vec::new());
        }
        self.monde.recharge.set(true);
        let mut relus = Vec::new();
        for (module, fichier) in &changes {
            let nom = fichier.file_name().unwrap_or_default();
            let nom = nom.to_string_lossy().into_owned();
            match relire(module, fichier, false) {
                Ok(()) => relus.push(nom),
                Err(message) => {
                    signaler(&format!("{message}\n(l'ancienne version continue)"));
                }
            }
        }
        // `depuis modèles importer total` a copié l'ancienne fonction.
        for (module, fichier) in &modules {
            let _ = relire(module, fichier, true);
        }
        self.monde.recharge.set(false);
        Some(relus)
    }

    fn modules_du_projet(&self) -> Vec<(Rc<Module>, PathBuf)> {
        let monde = &self.monde;
        let mut trouves = Vec::new();
        for (nom, module) in monde.modules.borrow().iter() {
            let fichier = match module.globales.borrow().propre("__file__") {
                Some(Valeur::Texte(chemin)) => PathBuf::from(chemin.as_str()),
                _ => continue,
            };
            if fournis::module(&fichier).is_none() && !nom.is_empty() {
                trouves.push((module.clone(), fichier));
            }
        }
        if let (Some(module), Some(fichier)) =
            (monde.principal.borrow().upgrade(), monde.programme.get())
        {
            trouves.push((module, fichier.clone()));
        }
        trouves
    }

    /// La fonction qui porte aujourd'hui le nom de celle-ci dans son module.
    pub(crate) fn actuelle(&self, v: &Valeur) -> Valeur {
        if let (Valeur::Fonction(f), true) = (v, self.monde.suivre) {
            let globales = f.module.globales.borrow();
            if let Some(neuve @ Valeur::Fonction(n)) = globales.propre(&f.definition.nom) {
                if n.definition.captures.is_empty() && f.definition.captures.is_empty() {
                    return neuve.clone();
                }
            }
        }
        v.clone()
    }

    /// La classe déjà en place que cette nouvelle version peut remplacer.
    pub(crate) fn classe_en_place(
        &self,
        nom: &str,
        modele: Option<&Rc<Modele>>,
        bases: &Donnees,
    ) -> Option<Rc<Classe>> {
        if !self.monde.recharge.get() {
            return None;
        }
        let globales = self.module.globales.borrow();
        let Some(Valeur::Classe(c)) = globales.propre(nom) else {
            return None;
        };
        let memes_bases = c.bases.len() == bases.positions.len()
            && (c.bases.iter().zip(&bases.positions))
                .all(|(a, b)| matches!(b, Valeur::Classe(b) if Rc::ptr_eq(a, b)));
        let meme_modele = match (&c.modele, modele) {
            (None, None) => true,
            (Some(a), Some(b)) => a.declare_comme(b),
            _ => false,
        };
        (memes_bases && meme_modele && c.ailleurs.get().is_none()).then(|| c.clone())
    }
}

/// Définit à nouveau ce que le fichier déclare. `imports` se limite aux noms
/// pris dans d'autres modules.
fn relire(module: &Rc<Module>, fichier: &Path, imports: bool) -> Result<(), String> {
    let nom = fichier.display().to_string();
    let texte = crate::commande::lire(&nom)?;
    let source = Rc::new(Source {
        nom: nom.clone(),
        texte,
    });
    let montrer = |e: Erreur| e.afficher(&source.texte, &nom);
    let mut programme = crate::analyser(&source.texte).map_err(montrer)?;
    crate::portee::resoudre(&mut programme, &source, &mut module.globales.borrow_mut());
    let lignes: Vec<&str> = source.texte.lines().collect();
    // Une justification ne change pas ce qu'une instruction définit.
    fn nue(action: &Action) -> &Action {
        match action {
            Action::Justifier(corps, _) => corps.first().map_or(action, |i| &i.action),
            _ => action,
        }
    }
    programme.retain(|i| match nue(&i.action) {
        Action::Importer(_) | Action::Depuis(..) => true,
        _ if imports => false,
        Action::Fonction(..) | Action::Classe(..) | Action::Toujours(..) => true,
        Action::Affectation(Cible::Nom(v), _) | Action::Annotation(v, _, Some(_)) => {
            let ligne = lignes.get(i.etendue.ligne.saturating_sub(1));
            let constante = ligne.is_some_and(|l| l.trim_start().starts_with("constante "));
            constante || module.globales.borrow().propre(&v.nom).is_none()
        }
        _ => false,
    });
    let Some(monde) = module.monde.upgrade() else {
        return Ok(());
    };
    let mut evaluateur = Evaluateur::nouveau(monde, module.clone());
    evaluateur.suivre(&source);
    evaluateur.programme(&programme).map(drop).map_err(montrer)
}

/// `feron suivre programme.fe` : relance le programme quand un fichier du
/// projet change. Un programme à fenêtres se recharge lui-même et garde ce
/// qu'il montrait.
pub fn commander(chemin: &str, suite: &[&str], preparer: crate::essais::Preparer) -> i32 {
    let programme = Path::new(chemin);
    let source = match crate::commande::lire(chemin) {
        Ok(source) => source,
        Err(message) => return signaler(&message),
    };
    let dossier = match programme.parent() {
        Some(p) if !p.as_os_str().is_empty() => p,
        _ => Path::new("."),
    };
    let etat = || -> Vec<(PathBuf, Version)> {
        let fichiers = crate::verification::fichiers_de(dossier).unwrap_or_default();
        fichiers
            .into_iter()
            .map(|f| (version(&f), f))
            .map(|(v, f)| (f, v))
            .collect()
    };
    let mut arguments = vec![chemin];
    arguments.extend(suite);
    let lancer = || {
        let mut commande = preparer(programme, &source, &arguments);
        commande.env("FERON_SUIVRE", "1").spawn()
    };
    let mut connu = etat();
    let mut enfant = match lancer() {
        Ok(enfant) => enfant,
        Err(cause) => return signaler(&format!("le programme ne se lance pas ({cause})")),
    };
    let mut vivant = true;
    signaler("— je suis les fichiers du dossier ; Ctrl+C pour arrêter");
    loop {
        std::thread::sleep(std::time::Duration::from_millis(250));
        if vivant && matches!(enfant.try_wait(), Ok(Some(_)) | Err(_)) {
            vivant = false;
            signaler("— terminé ; j'attends une modification");
        }
        let vu = etat();
        if vu == connu {
            continue;
        }
        let mut neufs = vu.iter().filter(|f| !connu.contains(f)).map(|f| &f.0);
        let nom = neufs
            .next()
            .map_or(String::new(), |f| f.display().to_string());
        connu.clone_from(&vu);
        if vivant && a_des_fenetres(&vu) {
            continue;
        }
        if vivant {
            let _ = enfant.kill();
            let _ = enfant.wait();
        }
        signaler(&format!("— relancé : {nom} a changé"));
        enfant = match lancer() {
            Ok(enfant) => enfant,
            Err(cause) => return signaler(&format!("le programme ne se lance pas ({cause})")),
        };
        vivant = true;
    }
}

fn a_des_fenetres(fichiers: &[(PathBuf, Version)]) -> bool {
    fichiers.iter().any(|(f, _)| {
        let texte = std::fs::read_to_string(f).unwrap_or_default();
        let mut lignes = texte.lines().map(str::trim_start);
        lignes.any(|l| l.starts_with("depuis écran ") || l.starts_with("importer écran"))
    })
}
