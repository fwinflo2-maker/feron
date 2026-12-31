//! Le débogueur, côté programme.
//!
//! `feron deboguer` ([`crate::adaptateur`]) lance le programme avec l'adresse
//! d'une porte locale ; ce fichier s'y connecte, suit les appels et répond aux
//! questions quand le programme est arrêté. Sans débogueur, rien d'ici ne
//! s'exécute : les crochets de `pourquoi`, déjà présents, servent aux deux.

use crate::ast::{
    Action, Adresse, Definition, Instruction, Parametre, Place, Sorte, Source, Variable,
};
use crate::commande::ECHEC;
use crate::dialogue::{
    champ, champ_liste, champ_nombre, champ_oui, champ_texte, comprendre, ecrire_message,
    lire_message, texte, J,
};
use crate::erreurs::{Erreur, Etendue, Genre};
use crate::eval::{Donnees, Evaluateur};
use crate::fournis;
use crate::modele::Modele;
use crate::monde::Module;
use crate::parser::nom_affiche;
use crate::raisons::{resumer, Membre};
use crate::valeurs::{Case, Fonction, Resultat, Valeur};
use std::cell::{Cell, RefCell};
use std::collections::HashMap;
use std::io::BufReader;
use std::net::TcpStream;
use std::path::{Path, PathBuf};
use std::rc::Rc;
use std::sync::mpsc::{channel, Receiver};

/// Porte et mot de passe de l'adaptateur, séparés par une espace.
pub(crate) const VARIABLE: &str = "FERON_DEBOGUEUR";
/// Éléments montrés d'une collection quand l'éditeur n'en demande pas moins.
const MONTRES: usize = 1_000;
/// Au-delà, l'éditeur demande les éléments par tranches.
const TRANCHE: usize = 100;
const LARGEUR: usize = 400;

/// Jusqu'où le programme continue seul.
#[derive(Clone, Copy, PartialEq)]
enum Marche {
    Libre,
    /// S'arrêter à la prochaine instruction, pour cette raison.
    Prochaine(&'static str),
    /// S'arrêter quand il ne reste pas plus que ce nombre d'appels.
    Jusqua(usize),
}

#[derive(Clone, Copy, PartialEq)]
enum Erreurs {
    Aucune,
    NonRattrapees,
    Toutes,
}

struct Point {
    ligne: usize,
    condition: Option<String>,
}

/// Fichier d'un programme ou d'un module, avec ses points d'arrêt.
struct Fichier {
    chemin: String,
    points: RefCell<Vec<Point>>,
}

/// Un appel en cours.
#[derive(Clone)]
struct Cadre {
    /// Absente au niveau d'un programme ou d'un module.
    definition: Option<Rc<Definition>>,
    module: Rc<Module>,
    modele: Option<Rc<Modele>>,
    source: Rc<Source>,
    /// Absent pour un module fourni et pour un texte donné à `-c`.
    fichier: Option<Rc<Fichier>>,
    base: usize,
    cases: Vec<Case>,
    /// Évaluateur qui tient les variables locales. Un appel qui passe par
    /// Python en crée un autre.
    evaluateur: usize,
    ici: Etendue,
    /// Vrai si le pas à pas ne s'y arrête pas.
    muet: bool,
}

/// Ce que désigne un numéro donné à l'éditeur.
#[derive(Clone)]
enum Vue {
    Locales(usize),
    Globales(usize),
    /// Le contenu d'une valeur, et l'appel où elle a été montrée.
    Valeur(usize, Valeur),
}

struct Etat {
    marche: Marche,
    erreurs: Erreurs,
    fichiers: HashMap<String, Rc<Fichier>>,
    vues: Vec<Vue>,
    /// Dernière erreur montrée : elle traverse ensuite chaque appel.
    montree: Option<(String, Etendue)>,
    /// Blocs `essayer` en cours.
    essais: usize,
}

pub(crate) struct Debogueur {
    messages: Receiver<String>,
    sortie: RefCell<TcpStream>,
    cadres: RefCell<Vec<Cadre>>,
    etat: RefCell<Etat>,
    /// Vrai pendant un calcul demandé par l'éditeur : il ne s'arrête nulle part.
    occupe: Cell<bool>,
}

/// Chemin complet, sans le préfixe `\\?\` de Windows.
pub(crate) fn complet(chemin: &Path) -> String {
    let complet = std::fs::canonicalize(chemin)
        .or_else(|_| std::path::absolute(chemin))
        .unwrap_or_else(|_| PathBuf::from(chemin));
    let complet = complet.to_string_lossy();
    match complet.strip_prefix(r"\\?\UNC\") {
        Some(reseau) => format!(r"\\{reseau}"),
        None => complet.strip_prefix(r"\\?\").unwrap_or(&complet).into(),
    }
}

/// Forme sous laquelle deux chemins du même fichier sont égaux.
fn identite(chemin: &str) -> String {
    match cfg!(windows) {
        true => chemin.to_lowercase(),
        false => chemin.to_string(),
    }
}

fn muette(sorte: Sorte) -> bool {
    matches!(sorte, Sorte::Comprehension { .. } | Sorte::Formule)
}

impl Debogueur {
    /// Rejoint l'adaptateur s'il a lancé ce programme, puis attend ses ordres.
    pub fn ouvrir() -> Option<Rc<Self>> {
        // Le navigateur n'a ni processus ni porte.
        if cfg!(target_arch = "wasm32") {
            return None;
        }
        let adresse = std::env::var(VARIABLE).ok()?;
        let (porte, jeton) = adresse.split_once(' ')?;
        // L'adaptateur n'accepte qu'un programme. Celui que lancerait ce
        // programme trouve la porte fermée et s'exécute sans débogueur.
        let mut lien = TcpStream::connect(("127.0.0.1", porte.parse().ok()?)).ok()?;
        let _ = lien.set_nodelay(true);
        ecrire_message(&mut lien, jeton).ok()?;
        let (envoi, messages) = channel();
        let mut entree = BufReader::new(lien.try_clone().ok()?);
        std::thread::spawn(move || {
            while let Some(message) = lire_message(&mut entree) {
                if envoi.send(message).is_err() {
                    return;
                }
            }
            // L'éditeur a mis fin à la séance, peut-être pendant une boucle
            // sans fin : personne d'autre n'arrêterait ce programme.
            std::process::exit(ECHEC);
        });
        let debogueur = Self {
            messages,
            sortie: RefCell::new(lien),
            cadres: RefCell::default(),
            etat: RefCell::new(Etat {
                marche: Marche::Libre,
                erreurs: Erreurs::Aucune,
                fichiers: HashMap::new(),
                vues: Vec::new(),
                montree: None,
                essais: 0,
            }),
            occupe: Cell::new(false),
        };
        while let Ok(message) = debogueur.messages.recv() {
            let Some(message) = comprendre(&message) else {
                continue;
            };
            if champ_texte(&message, "command").as_deref() == Some("demarrer") {
                if champ_oui(&message, "arguments.entree") {
                    debogueur.etat.borrow_mut().marche = Marche::Prochaine("entry");
                }
                return Some(Rc::new(debogueur));
            }
            debogueur.noter(&message);
        }
        None
    }

    /// Un ordre qui se suit à tout moment et n'attend pas de réponse.
    fn noter(&self, message: &Valeur) {
        let etat = &mut *self.etat.borrow_mut();
        match champ_texte(message, "command").as_deref() {
            Some("pause") => etat.marche = Marche::Prochaine("pause"),
            Some("erreurs") => {
                etat.erreurs = match champ_texte(message, "arguments.mode").as_deref() {
                    Some("toutes") => Erreurs::Toutes,
                    Some("non_rattrapees") => Erreurs::NonRattrapees,
                    _ => Erreurs::Aucune,
                }
            }
            Some("points") => {
                let Some(chemin) = champ_texte(message, "arguments.chemin") else {
                    return;
                };
                let points = champ_liste(message, "arguments.points");
                let points = points.iter().filter_map(|p| {
                    Some(Point {
                        ligne: champ_nombre(p, "ligne")?,
                        condition: champ_texte(p, "condition"),
                    })
                });
                etat.fichier(chemin).points.replace(points.collect());
            }
            _ => {}
        }
    }

    fn envoyer(&self, json: &J) {
        // Si l'adaptateur a disparu, l'autre fil termine le programme.
        let _ = ecrire_message(&mut *self.sortie.borrow_mut(), &json.en_texte());
    }

    fn repondre(&self, demande: &Valeur, corps: Result<J, String>) {
        let mut champs = vec![
            ("type", texte("response")),
            (
                "request_seq",
                J::Nombre(champ_nombre(demande, "seq").unwrap_or(0)),
            ),
            (
                "command",
                texte(champ_texte(demande, "command").unwrap_or_default()),
            ),
            ("success", J::Oui(corps.is_ok())),
        ];
        match corps {
            Ok(corps) => champs.push(("body", corps)),
            Err(message) => champs.push(("message", texte(message))),
        }
        self.envoyer(&J::Objet(champs));
    }

    fn cadre(&self, rang: Option<usize>) -> Option<(usize, Cadre)> {
        let cadres = self.cadres.borrow();
        let rang = rang.or_else(|| cadres.len().checked_sub(1))?;
        cadres.get(rang).map(|c| (rang, c.clone()))
    }

    /// Ce que désigne le numéro donné par l'éditeur.
    fn vue(&self, demande: &Valeur) -> Result<Vue, String> {
        champ_nombre(demande, "arguments.variablesReference")
            .and_then(|n| self.etat.borrow().vues.get(n.checked_sub(1)?).cloned())
            .ok_or_else(|| "cette valeur n'est plus visible : le programme a continué".into())
    }

    /// Numéro que l'éditeur emploiera pour voir le contenu ; 0 s'il n'y en a
    /// pas.
    fn numeroter(&self, vue: Vue) -> usize {
        let vues = &mut self.etat.borrow_mut().vues;
        vues.push(vue);
        vues.len()
    }

    fn pile(&self, demande: &Valeur) -> J {
        let cadres = self.cadres.borrow();
        let debut = champ_nombre(demande, "arguments.startFrame").unwrap_or(0);
        let nombre = champ_nombre(demande, "arguments.levels")
            .filter(|n| *n > 0)
            .unwrap_or(usize::MAX);
        let montres = cadres.iter().enumerate().rev().skip(debut).take(nombre);
        let montres = montres.map(|(rang, c)| {
            let mut champs = vec![
                ("id", J::Nombre(rang + 1)),
                ("name", texte(c.nom())),
                ("line", J::Nombre(c.ici.ligne)),
                ("column", J::Nombre(c.ici.colonne)),
            ];
            if let Some(fichier) = &c.fichier {
                let nom = Path::new(&fichier.chemin).file_name();
                let nom = nom.map_or_else(String::new, |n| n.to_string_lossy().into());
                let source = vec![("name", texte(nom)), ("path", texte(&*fichier.chemin))];
                champs.push(("source", J::Objet(source)));
            }
            if c.muet {
                champs.push(("presentationHint", texte("subtle")));
            }
            J::Objet(champs)
        });
        J::Objet(vec![
            ("stackFrames", J::Liste(montres.collect())),
            ("totalFrames", J::Nombre(cadres.len())),
        ])
    }
}

impl Etat {
    fn fichier(&mut self, chemin: String) -> Rc<Fichier> {
        let fichier = self.fichiers.entry(identite(&chemin));
        let fichier = fichier.or_insert_with(|| {
            Rc::new(Fichier {
                chemin,
                points: RefCell::default(),
            })
        });
        fichier.clone()
    }
}

impl Cadre {
    fn nom(&self) -> String {
        let Some(d) = &self.definition else {
            return match &*self.module.nom {
                "__main__" => "programme".into(),
                nom => format!("module {nom}"),
            };
        };
        match d.sorte {
            Sorte::Comprehension { .. } => "(compréhension)".into(),
            Sorte::Formule => format!("toujours {}", d.nom),
            Sorte::Classe => format!("classe {}", d.nom),
            _ if d.nom.is_empty() => "(fonction sans nom)".into(),
            _ => format!("{}()", nom_affiche(&d.nom)),
        }
    }

    /// Variables de cet appel, avec l'endroit où elles se trouvent.
    fn adresses(&self) -> HashMap<Rc<str>, Adresse> {
        let Some(d) = &self.definition else {
            return HashMap::new();
        };
        let locales = d.locales.iter().enumerate();
        let mut adresses: HashMap<_, _> = locales
            .map(|(rang, nom)| (nom.clone(), Adresse::Locale(rang)))
            .collect();
        for (case, nom) in d.noms_partages.iter().enumerate() {
            adresses.insert(nom.clone(), Adresse::Partagee(case));
        }
        adresses
    }
}

impl Evaluateur {
    fn moi(&self) -> usize {
        std::ptr::from_ref(self) as usize
    }

    /// Un appel, un programme ou un module commence. `definition` manque pour
    /// les deux derniers.
    pub(crate) fn entrer_cadre(&mut self, definition: Option<&Rc<Definition>>) {
        let Some(d) = self.monde.debogueur.clone() else {
            return;
        };
        let source = match definition {
            Some(d) => d.source.clone(),
            None => self.source_suivie(),
        };
        let chemin = match self.module.globales.borrow().obtenir("__file__") {
            Some(Valeur::Texte(t)) => Some(PathBuf::from(t.as_str())),
            _ => None,
        };
        let fourni = chemin
            .as_deref()
            .is_some_and(|c| fournis::module(c).is_some());
        // Demander le chemin complet au système à chaque appel serait lent.
        let connu = d.cadres.borrow().iter().rev().take(8).find_map(|c| {
            let meme = Rc::ptr_eq(&c.module, &self.module);
            meme.then(|| c.fichier.clone())
        });
        let fichier = connu.unwrap_or_else(|| {
            let chemin = chemin.filter(|_| !fourni)?;
            Some(d.etat.borrow_mut().fichier(complet(&chemin)))
        });
        let cadre = Cadre {
            muet: fourni || definition.is_some_and(|d| muette(d.sorte)),
            definition: definition.cloned(),
            module: self.module.clone(),
            modele: self.modele.clone(),
            source,
            fichier,
            base: self.base,
            cases: self.cases.clone(),
            evaluateur: self.moi(),
            ici: Etendue::nouvelle(0, 0, 0),
        };
        d.cadres.borrow_mut().push(cadre);
    }

    pub(crate) fn sortir_cadre(&mut self) {
        if let Some(d) = &self.monde.debogueur {
            let cadre = d.cadres.borrow_mut().pop();
            drop(cadre);
        }
    }

    /// Une instruction va commencer.
    pub(crate) fn etape(&mut self, d: &Rc<Debogueur>, e: Etendue) {
        if d.occupe.get() {
            return;
        }
        while let Ok(message) = d.messages.try_recv() {
            if let Some(message) = comprendre(&message) {
                d.noter(&message);
            }
        }
        let (appels, avant, fichier) = {
            let mut cadres = d.cadres.borrow_mut();
            let appels = cadres.len();
            let Some(cadre) = cadres.last_mut() else {
                return;
            };
            let avant = std::mem::replace(&mut cadre.ici, e);
            if cadre.muet {
                return;
            }
            (appels, avant, cadre.fichier.clone())
        };
        let marche = d.etat.borrow().marche;
        // `si a: b` commence deux instructions sur une seule ligne.
        let meme_ligne = avant.ligne == e.ligne && avant.colonne < e.colonne;
        match marche {
            Marche::Prochaine(raison) if raison == "pause" || !meme_ligne => {
                return self.arreter(d, raison, None);
            }
            _ if meme_ligne => return,
            Marche::Jusqua(n) if appels <= n => return self.arreter(d, "step", None),
            _ => {}
        }
        let Some(fichier) = fichier else { return };
        let conditions: Vec<Option<String>> = fichier
            .points
            .borrow()
            .iter()
            .filter(|p| p.ligne == e.ligne)
            .map(|p| p.condition.clone())
            .collect();
        for condition in conditions {
            let Some(condition) = condition else {
                return self.arreter(d, "breakpoint", None);
            };
            let vraie = self.demander_au_cadre(d, None, &condition, |moi, v| {
                moi.vrai(v, Etendue::nouvelle(1, 1, 1))
            });
            match vraie {
                Ok(false) => {}
                Ok(true) => return self.arreter(d, "breakpoint", None),
                Err(message) => {
                    let message = format!("la condition « {condition} » échoue : {message}");
                    return self.arreter(d, "breakpoint", Some(message));
                }
            }
        }
    }

    /// Une erreur traverse un bloc : le premier est celui qui l'a causée.
    #[cold]
    #[inline(never)]
    pub(crate) fn erreur_traverse(&mut self, erreur: &Erreur) {
        let Some(d) = self.monde.debogueur.clone() else {
            return;
        };
        if d.occupe.get() || matches!(erreur.genre, Genre::Interruption | Genre::Sortie) {
            return;
        }
        let cle = (erreur.message.clone(), erreur.etendue);
        {
            let mut etat = d.etat.borrow_mut();
            let voulue = match etat.erreurs {
                Erreurs::Aucune => false,
                Erreurs::NonRattrapees => etat.essais == 0,
                Erreurs::Toutes => true,
            };
            if !voulue || etat.montree.as_ref() == Some(&cle) {
                return;
            }
            etat.montree = Some(cle);
        }
        let message = format!("{} : {}", erreur.genre, erreur.message);
        self.arreter(&d, "exception", Some(message));
    }

    /// Entre dans un bloc `essayer`, ou en sort.
    pub(crate) fn compter_essai(&self, entre: bool) {
        if let Some(d) = &self.monde.debogueur {
            let essais = &mut d.etat.borrow_mut().essais;
            *essais = match entre {
                true => *essais + 1,
                false => essais.saturating_sub(1),
            };
        }
    }

    /// La même erreur peut revenir au tour suivant.
    pub(crate) fn erreur_rattrapee(&self) {
        if let Some(d) = &self.monde.debogueur {
            d.etat.borrow_mut().montree = None;
        }
    }

    fn arreter(&mut self, d: &Rc<Debogueur>, raison: &str, message: Option<String>) {
        // Ce que le programme a déjà affiché doit se voir.
        let _ = match self.pont() {
            Some(pont) => pont.vider().is_ok(),
            None => self.monde.sortie.borrow_mut().flush().is_ok(),
        };
        {
            let mut etat = d.etat.borrow_mut();
            etat.marche = Marche::Libre;
            etat.vues.clear();
        }
        let mut corps = vec![
            ("reason", texte(raison)),
            ("threadId", J::Nombre(1)),
            ("allThreadsStopped", J::Oui(true)),
        ];
        if let Some(message) = message {
            corps.push(("description", texte(message.as_str())));
            corps.push(("text", texte(message)));
        }
        d.envoyer(&J::Objet(vec![
            ("type", texte("event")),
            ("event", texte("stopped")),
            ("body", J::Objet(corps)),
        ]));
        while let Ok(message) = d.messages.recv() {
            let Some(message) = comprendre(&message) else {
                continue;
            };
            if self.servir(d, &message) {
                return;
            }
        }
    }

    /// Répond à une demande ; vrai si le programme doit repartir.
    fn servir(&mut self, d: &Rc<Debogueur>, demande: &Valeur) -> bool {
        let commande = champ_texte(demande, "command").unwrap_or_default();
        let appels = d.cadres.borrow().len();
        let marche = match commande.as_str() {
            "continue" => Marche::Libre,
            "next" => Marche::Jusqua(appels),
            "stepIn" => Marche::Prochaine("step"),
            // Au niveau du programme, il n'y a plus rien à attendre.
            "stepOut" => match appels {
                0 | 1 => Marche::Libre,
                n => Marche::Jusqua(n - 1),
            },
            _ => {
                let corps = match commande.as_str() {
                    "stackTrace" => Ok(d.pile(demande)),
                    "scopes" => self.portees(d, demande),
                    "variables" => self.variables(d, demande),
                    "evaluate" => self.calculer_pour_l_editeur(d, demande),
                    "setVariable" => self.changer_pour_l_editeur(d, demande),
                    "points" | "erreurs" => {
                        d.noter(demande);
                        return false;
                    }
                    "pause" => return false,
                    autre => Err(format!("demande inconnue : {autre}")),
                };
                d.repondre(demande, corps);
                return false;
            }
        };
        d.etat.borrow_mut().marche = marche;
        d.repondre(
            demande,
            Ok(J::Objet(vec![("allThreadsContinued", J::Oui(true))])),
        );
        true
    }

    fn portees(&mut self, d: &Debogueur, demande: &Valeur) -> Result<J, String> {
        let rang = champ_nombre(demande, "arguments.frameId").and_then(|n| n.checked_sub(1));
        let (rang, cadre) = d.cadre(rang).ok_or("cet appel est terminé")?;
        let mut portees = Vec::new();
        let mut ajouter = |nom: &str, genre: Option<&str>, vue: Vue| {
            let mut champs = vec![
                ("name", texte(nom)),
                ("variablesReference", J::Nombre(d.numeroter(vue))),
                ("expensive", J::Oui(false)),
            ];
            if let Some(genre) = genre {
                champs.push(("presentationHint", texte(genre)));
            }
            portees.push(J::Objet(champs));
        };
        if cadre.definition.is_some() {
            ajouter("Variables locales", Some("locals"), Vue::Locales(rang));
        }
        let nom = match &*cadre.module.nom {
            "__main__" => "Variables du programme",
            _ => "Variables du module",
        };
        ajouter(nom, None, Vue::Globales(rang));
        Ok(J::Objet(vec![("scopes", J::Liste(portees))]))
    }

    /// Variables d'un appel qui ont une valeur. Le second résultat est faux si
    /// certaines ne se lisent pas d'ici.
    fn locales_de(&self, cadre: &Cadre) -> (Vec<(Rc<str>, Valeur)>, bool) {
        let ici = cadre.evaluateur == self.moi();
        let mut adresses: Vec<_> = cadre.adresses().into_iter().collect();
        let ordre = |nom: &str| {
            let d = cadre.definition.as_ref();
            d.and_then(|d| d.locales.iter().position(|l| &**l == nom))
                .unwrap_or(usize::MAX)
        };
        adresses.sort_by_cached_key(|(nom, _)| (ordre(nom), nom.clone()));
        let mut toutes = true;
        let mut variables = Vec::new();
        for (nom, adresse) in adresses {
            if nom.starts_with('·') {
                continue;
            }
            let valeur = match adresse {
                Adresse::Partagee(case) => cadre.cases.get(case).and_then(|c| c.borrow().clone()),
                Adresse::Locale(rang) if ici => {
                    self.locales.get(cadre.base + rang).cloned().flatten()
                }
                _ => {
                    toutes = false;
                    None
                }
            };
            variables.extend(valeur.map(|v| (nom, v)));
        }
        (variables, toutes)
    }

    fn variables(&mut self, d: &Rc<Debogueur>, demande: &Valeur) -> Result<J, String> {
        let vue = d.vue(demande)?;
        let debut = champ_nombre(demande, "arguments.start").unwrap_or(0);
        let nombre = champ_nombre(demande, "arguments.count")
            .filter(|n| *n > 0)
            .unwrap_or(MONTRES);
        let mut note = None;
        let (Vue::Locales(appel) | Vue::Globales(appel) | Vue::Valeur(appel, _)) = vue;
        let (contenu, total): (Vec<(String, Valeur)>, usize) = match vue {
            Vue::Locales(rang) => {
                let (_, cadre) = d.cadre(Some(rang)).ok_or("cet appel est terminé")?;
                let (locales, toutes) = self.locales_de(&cadre);
                if !toutes {
                    note = Some("cet appel est passé par Python : ses autres variables ne se lisent pas d'ici");
                }
                let n = locales.len();
                let nommees = locales.into_iter().map(|(nom, v)| (nom.to_string(), v));
                (nommees.skip(debut).take(nombre).collect(), n)
            }
            Vue::Globales(rang) => {
                let (_, cadre) = d.cadre(Some(rang)).ok_or("cet appel est terminé")?;
                let globales = cadre.module.globales.borrow();
                let mut noms: Vec<&str> = globales
                    .propres()
                    .filter(|nom| !nom.starts_with("__") && !nom.starts_with('·'))
                    .collect();
                noms.sort_unstable();
                let valeurs = noms.iter().filter_map(|nom| {
                    let v = globales.obtenir(nom)?;
                    (!v.est_definition()).then(|| (nom.to_string(), v.clone()))
                });
                let valeurs: Vec<_> = valeurs.collect();
                let n = valeurs.len();
                (valeurs.into_iter().skip(debut).take(nombre).collect(), n)
            }
            Vue::Valeur(_, v) => contenu(&v, debut, nombre),
        };
        let reste = total.saturating_sub(debut + contenu.len());
        let mut montrees: Vec<J> = Vec::new();
        for (nom, v) in contenu {
            let mut champs = vec![("name", texte(nom))];
            champs.extend(self.decrire(d, appel, &v, "value"));
            montrees.push(J::Objet(champs));
        }
        if reste > 0 && champ(demande, "arguments.count").is_none() {
            note = Some("la suite n'est pas montrée");
        }
        if let Some(note) = note {
            montrees.push(J::Objet(vec![
                ("name", texte("…")),
                ("value", texte(note)),
                ("variablesReference", J::Nombre(0)),
            ]));
        }
        Ok(J::Objet(vec![("variables", J::Liste(montrees))]))
    }

    /// Valeur, type et numéro à donner à l'éditeur.
    fn decrire(
        &mut self,
        d: &Rc<Debogueur>,
        appel: usize,
        v: &Valeur,
        nom: &'static str,
    ) -> Vec<(&'static str, J)> {
        let mut ecrite = match v {
            _ if v.est_ailleurs() => self.ecrire_sans_arret(d, v),
            Valeur::Objet(_) => self.ecrire_sans_arret(d, v),
            Valeur::Texte(t) if t.chars().count() <= LARGEUR => v.representation(),
            _ => resumer(v, true),
        };
        if ecrite.chars().count() > LARGEUR {
            ecrite = ecrite.chars().take(LARGEUR).collect();
            ecrite.push('…');
        }
        let (_, total) = contenu(v, 0, 0);
        let mut champs = vec![
            (nom, texte(ecrite)),
            ("type", texte(v.nom_type())),
            (
                "variablesReference",
                J::Nombre(match total {
                    0 => 0,
                    _ => d.numeroter(Vue::Valeur(appel, v.clone())),
                }),
            ),
        ];
        if total > TRANCHE {
            champs.push(("indexedVariables", J::Nombre(total)));
        }
        champs
    }

    /// Un objet s'écrit comme son programme l'a voulu.
    fn ecrire_sans_arret(&mut self, d: &Debogueur, v: &Valeur) -> String {
        d.occupe.set(true);
        let ecrite = self.representation(v);
        d.occupe.set(false);
        ecrite.unwrap_or_else(|e| format!("{} (ne s'écrit pas : {})", v.article(), e.message))
    }

    fn calculer_pour_l_editeur(
        &mut self,
        d: &Rc<Debogueur>,
        demande: &Valeur,
    ) -> Result<J, String> {
        let ecrit = champ_texte(demande, "arguments.expression").unwrap_or_default();
        let ecrit = ecrit.trim();
        let rang = champ_nombre(demande, "arguments.frameId").and_then(|n| n.checked_sub(1));
        if let Some(question) = ecrit.strip_prefix("pourquoi ") {
            let reponse = self.expliquer_au_cadre(d, rang, question)?;
            return Ok(J::Objet(vec![
                ("result", texte(reponse.trim_end())),
                ("variablesReference", J::Nombre(0)),
            ]));
        }
        let valeur = self.demander_au_cadre(d, rang, ecrit, |_, v| Ok(v.clone()))?;
        let (appel, _) = d.cadre(rang).ok_or("cet appel est terminé")?;
        Ok(J::Objet(self.decrire(d, appel, &valeur, "result")))
    }

    /// L'utilisateur a tapé une autre valeur dans la liste des variables. Elle
    /// est rangée comme par une affectation : ce que le programme refuserait
    /// est refusé ici aussi.
    fn changer_pour_l_editeur(&mut self, d: &Rc<Debogueur>, demande: &Valeur) -> Result<J, String> {
        let vue = d.vue(demande)?;
        let nom = champ_texte(demande, "arguments.name").unwrap_or_default();
        let ecrit = champ_texte(demande, "arguments.value").unwrap_or_default();
        let ecrit = ecrit.trim();
        let (Vue::Locales(appel) | Vue::Globales(appel) | Vue::Valeur(appel, _)) = vue;
        let (_, cadre) = d.cadre(Some(appel)).ok_or("cet appel est terminé")?;
        // Le nom est cherché avant le calcul : une erreur ne change rien.
        let ou = match vue {
            Vue::Locales(_) => {
                let (visibles, _) = self.locales_de(&cadre);
                let adresse = cadre.adresses().remove(nom.as_str());
                Ou::Variable(adresse.filter(|_| visibles.iter().any(|(n, _)| **n == *nom)))
            }
            Vue::Globales(_) => {
                let globales = cadre.module.globales.borrow();
                let visible = globales
                    .propre(&nom)
                    .is_some_and(|v| !v.est_definition() && !nom.starts_with('·'));
                if visible && globales.constantes.contains(nom.as_str()) {
                    return Err(format!("« {nom} » est une constante"));
                }
                Ou::Variable(globales.adresse(&nom).filter(|_| visible))
            }
            Vue::Valeur(_, objet) => {
                let rang = rang_de(&objet, &nom)?;
                Ou::Membre(objet, rang)
            }
        };
        let valeur = self.demander_au_cadre(d, Some(appel), ecrit, |_, v| Ok(v.clone()))?;
        let ici = cadre.ici;
        let avant = (
            std::mem::replace(&mut self.base, cadre.base),
            std::mem::replace(&mut self.cases, cadre.cases),
            std::mem::replace(&mut self.module, cadre.module),
            std::mem::replace(&mut self.modele, cadre.modele),
        );
        d.occupe.set(true);
        let montre = match &ou {
            Ou::Variable(_) => format!("{nom} = {ecrit}"),
            Ou::Membre(Valeur::Objet(_), _) => format!("….{nom} = {ecrit}"),
            Ou::Membre(..) => format!("…{nom} = {ecrit}"),
        };
        self.imposer_le_debogueur(montre.clone());
        let fait = match ou {
            Ou::Variable(None) => Err(format!("« {nom} » n'a pas de valeur ici")),
            Ou::Variable(Some(adresse)) => {
                let variable = Variable {
                    nom: nom.as_str().into(),
                    adresse,
                    constante: false,
                };
                let garde = match adresse {
                    Adresse::Locale(_) => Ok(()),
                    _ => self.garder_variable(&variable, ici),
                };
                garde
                    .and_then(|()| self.donner(&variable, valeur.clone(), ici))
                    .map_err(|e| e.message)
            }
            Ou::Membre(objet, None) => {
                let nom: Rc<str> = nom.as_str().into();
                self.changer_attribut(&objet, &nom, Some(valeur.clone()), ici)
                    .map(|()| self.noter_membre_change(&objet, Membre::Attribut(&nom), montre))
                    .map_err(|e| e.message)
            }
            Ou::Membre(objet, Some(rang)) => self
                .changer_element(&objet, &rang, valeur.clone(), ici)
                .map(|()| self.noter_membre_change(&objet, Membre::Element(&rang), montre))
                .map_err(|e| e.message),
        };
        self.fin_imposee();
        d.occupe.set(false);
        (self.base, self.cases, self.module, self.modele) = avant;
        fait?;
        Ok(J::Objet(self.decrire(d, appel, &valeur, "value")))
    }

    /// Analyse une expression tapée dans l'éditeur.
    fn lire_expression(&self, ecrit: &str) -> Result<Instruction, String> {
        let mut lue = None;
        let mut lire = || lue = Some(crate::analyser(ecrit));
        match self.pont() {
            Some(pont) => pont.relayer(&mut lire),
            None => lire(),
        }
        let mut programme = lue
            .ok_or("la mémoire manque pour lire cette expression")?
            .map_err(|e| e.message)?;
        match (programme.pop(), programme.is_empty()) {
            (Some(seule), true) if matches!(seule.action, Action::Expression(_)) => Ok(seule),
            _ => Err(
                "écrivez une seule expression ; pour changer une variable, passez par la liste des variables"
                    .into(),
            ),
        }
    }

    /// Calcule une expression avec les variables d'un appel. Elle devient le
    /// corps d'une fonction dont ces variables sont les paramètres.
    fn demander_au_cadre<T>(
        &mut self,
        d: &Rc<Debogueur>,
        rang: Option<usize>,
        ecrit: &str,
        suite: impl FnOnce(&mut Self, &Valeur) -> Resultat<T>,
    ) -> Result<T, String> {
        let (_, cadre) = d.cadre(rang).ok_or("cet appel est terminé")?;
        let mut instruction = self.lire_expression(ecrit)?;
        let (variables, _) = self.locales_de(&cadre);
        if let Action::Expression(e) = instruction.action {
            instruction.action = Action::Retourner(Some(e));
        }
        let source = Rc::new(Source {
            nom: "débogueur".into(),
            texte: ecrit.into(),
        });
        let (noms, positions): (Vec<_>, Vec<_>) = variables.into_iter().unzip();
        let mut definition = Definition {
            nom: "calcul".into(),
            simple: true,
            parametres: noms
                .into_iter()
                .map(|nom| Parametre {
                    nom,
                    place: Place::Normale,
                    defaut: None,
                    annotation: None,
                })
                .collect(),
            corps: vec![instruction],
            ..Definition::default()
        };
        let globales = &cadre.module.globales;
        crate::portee::resoudre_seule(&mut definition, &source, &mut globales.borrow_mut());
        let fonction = Valeur::Fonction(Rc::new(Fonction {
            definition: Rc::new(definition),
            captures: Vec::new(),
            defauts: Vec::new(),
            annotations: Vec::new(),
            module: cadre.module.clone(),
            modele: cadre.modele.clone(),
            jumelle: RefCell::default(),
            memoire: Default::default(),
        }));
        let ici = Etendue::nouvelle(1, 1, 1);
        d.occupe.set(true);
        let resultat = self
            .appeler(&fonction, Donnees::simples(positions), ici)
            .and_then(|v| suite(self, &v));
        d.occupe.set(false);
        resultat.map_err(|e| e.message)
    }

    /// `pourquoi x`, tapé pendant un arrêt.
    fn expliquer_au_cadre(
        &mut self,
        d: &Rc<Debogueur>,
        rang: Option<usize>,
        question: &str,
    ) -> Result<String, String> {
        let (_, cadre) = d.cadre(rang).ok_or("cet appel est terminé")?;
        if cadre.evaluateur != self.moi() {
            return Err("cet appel est passé par Python : son histoire ne se lit pas d'ici".into());
        }
        let mut programme = vec![self.lire_expression(question)?];
        let connues = cadre.definition.is_some().then(|| cadre.adresses());
        crate::portee::resoudre_dans(
            &mut programme,
            &cadre.source,
            connues,
            &mut cadre.module.globales.borrow_mut(),
        );
        let Some(Action::Expression(e)) = programme.first().map(|i| &i.action) else {
            return Err("écrivez une expression après « pourquoi »".into());
        };
        let avant = (
            std::mem::replace(&mut self.base, cadre.base),
            std::mem::replace(&mut self.cases, cadre.cases),
            std::mem::replace(&mut self.module, cadre.module),
            std::mem::replace(&mut self.modele, cadre.modele),
        );
        d.occupe.set(true);
        let reponse = self.expliquer(e, &cadre.source, question);
        d.occupe.set(false);
        (self.base, self.cases, self.module, self.modele) = avant;
        reponse.map_err(|e| e.message)
    }
}

/// Ce que l'éditeur demande de changer.
enum Ou {
    /// Sans adresse, la variable ne se change pas d'ici.
    Variable(Option<Adresse>),
    /// Un élément, ou sans rang l'attribut d'un objet.
    Membre(Valeur, Option<Valeur>),
}

/// Rang ou clé de l'élément que [`contenu`] a montré sous ce nom.
fn rang_de(objet: &Valeur, nom: &str) -> Result<Option<Valeur>, String> {
    let perdu = || format!("« {nom} » n'est plus dans cette valeur");
    match objet {
        Valeur::Objet(o) => {
            let attributs = o.attributs.borrow();
            let connu = attributs.0.iter().any(|(n, _)| **n == *nom);
            connu.then_some(None).ok_or_else(perdu)
        }
        Valeur::Liste(_) => {
            let rang = nom.strip_prefix('[').and_then(|n| n.strip_suffix(']'));
            let rang = rang.and_then(|n| n.parse().ok()).ok_or_else(perdu)?;
            Ok(Some(Valeur::Entier(rang)))
        }
        Valeur::Dictionnaire(d) => {
            let d = d.0.borrow();
            let mut memes = d
                .paires()
                .map(|(c, _)| c)
                .filter(|c| format!("[{}]", resumer(c, false)) == nom);
            match (memes.next(), memes.next()) {
                (Some(seule), None) => Ok(Some(seule.clone())),
                (None, _) => Err(perdu()),
                // Deux longues clés s'écrivent pareil une fois coupées.
                _ => Err(format!("plusieurs clés s'écrivent « {nom} »")),
            }
        }
        autre => Err(format!("{} ne se modifie pas", autre.article())),
    }
}

/// Une tranche du contenu d'une valeur, et le nombre total d'éléments.
fn contenu(v: &Valeur, debut: usize, nombre: usize) -> (Vec<(String, Valeur)>, usize) {
    fn ranger<'a>(
        elements: impl Iterator<Item = &'a Valeur>,
        debut: usize,
        nombre: usize,
    ) -> Vec<(String, Valeur)> {
        let montres = elements.enumerate().skip(debut).take(nombre);
        montres
            .map(|(i, v)| (format!("[{i}]"), v.clone()))
            .collect()
    }
    if v.est_ailleurs() {
        return (Vec::new(), 0);
    }
    match v {
        Valeur::Liste(l) => {
            let l = l.0.borrow();
            (ranger(l.iter(), debut, nombre), l.len())
        }
        Valeur::Tuple(t) => (ranger(t.0.iter(), debut, nombre), t.0.len()),
        Valeur::Dictionnaire(d) => {
            let d = d.0.borrow();
            let paires = d.paires().skip(debut).take(nombre);
            let paires = paires.map(|(c, v)| (format!("[{}]", resumer(c, false)), v.clone()));
            (paires.collect(), d.longueur())
        }
        Valeur::Objet(o) => {
            let attributs = o.attributs.borrow();
            let montres = attributs.0.iter().skip(debut).take(nombre);
            let montres = montres.map(|(nom, v)| (nom.to_string(), v.clone()));
            (montres.collect(), attributs.0.len())
        }
        _ => (Vec::new(), 0),
    }
}
