//! Bibliothèque fournie avec Feron : `fichiers`, `données`, `dates`, `hasard`,
//! `maths`, `chemins`, `textes`, `ensembles`, `attentes`, `programme`, `motifs`,
//! `métier`, `cobol`, `transactions`, `explications`, `parallèle`, `réseau`, `écran` et `atlas`. Aucun de ces modules n'a besoin de Python.
//!
//! Un module réunit des fonctions écrites en Feron, dans `fournis/`, et des
//! fonctions écrites ici. Les secondes sont des [`Interne`] dont le nom porte
//! celui du module, comme « fichiers.lire ».

use crate::cobol::{Page, Sorte, Zone};
use crate::erreurs::{Erreur, Etendue, Genre};
use crate::eval::{refus_isole, Evaluateur, Resultat};
use crate::exact::{Arrondi, Exact, Faute};
use crate::grand::Grand;
use crate::internes::{
    attendu, erreur_de_valeur, extrait, option, texte_produit, tronquer, Interne,
};
use crate::internes::{decimales, mode_d_arrondi};
use crate::monde::Nommee;
use crate::motifs::Motif;
use crate::operations::faute_exacte;
use crate::operations::{approcher, cle, trop_d_elements, trop_grand};
use crate::unicode;
use crate::valeurs::{Dico, Valeur, ELEMENTS_MAX, TEXTE_MAX};
use crate::zoneinfo;
use std::hash::{BuildHasher, Hasher};
use std::io::{self, BufRead, Read, Seek, Write};
use std::path::{Path, PathBuf};
use std::rc::Rc;
use Valeur::{Booleen, Decimal, Entier, Rien, Texte};

/// Nom de chaque module et sa partie écrite en Feron.
const MODULES: &[(&str, &str)] = &[
    ("fichiers", include_str!("fournis/fichiers.fe")),
    ("chemins", include_str!("fournis/chemins.fe")),
    ("textes", include_str!("fournis/textes.fe")),
    ("ensembles", include_str!("fournis/ensembles.fe")),
    ("données", include_str!("fournis/vide.fe")),
    ("dates", include_str!("fournis/dates.fe")),
    ("hasard", include_str!("fournis/hasard.fe")),
    ("maths", include_str!("fournis/maths.fe")),
    ("attentes", include_str!("fournis/attentes.fe")),
    ("programme", include_str!("fournis/vide.fe")),
    ("motifs", include_str!("fournis/motifs.fe")),
    ("métier", include_str!("fournis/métier.fe")),
    ("cobol", include_str!("fournis/cobol.fe")),
    ("transactions", include_str!("fournis/transactions.fe")),
    ("explications", include_str!("fournis/explications.fe")),
    ("parallèle", include_str!("fournis/parallèle.fe")),
    ("réseau", include_str!("fournis/réseau.fe")),
    ("écran", include_str!("fournis/écran.fe")),
    #[cfg(feature = "atlas")]
    ("atlas", ::atlas::MODULE),
];

/// Dossier imaginaire de ces modules : ils sont dans l'exécutable.
const DOSSIER: &str = "<feron>";

/// Longueur maximale d'un entier lu dans du JSON, la même que pour Python.
const ENTIER_JSON_MAX: usize = 4300;
/// Imbrication maximale d'un texte JSON.
const JSON_MAX: usize = 100;

pub fn noms() -> impl Iterator<Item = &'static str> {
    MODULES.iter().map(|(nom, _)| *nom)
}

/// Chemin imaginaire du module fourni qui porte ce nom.
pub fn chemin(module: &str) -> Option<PathBuf> {
    noms()
        .find(|nom| *nom == module)
        .map(|nom| Path::new(DOSSIER).join(format!("{nom}.fe")))
}

/// Nom du module fourni que désigne un chemin donné par [`chemin`].
pub fn module(chemin: &Path) -> Option<&'static str> {
    let nom = chemin.strip_prefix(DOSSIER).ok()?.file_stem()?.to_str()?;
    noms().find(|n| *n == nom)
}

/// Contenu d'un module, fourni ou non.
pub fn lire(chemin: &Path) -> io::Result<Vec<u8>> {
    match module(chemin).and_then(|m| MODULES.iter().find(|(nom, _)| *nom == m)) {
        Some((_, texte)) => Ok(texte.as_bytes().to_vec()),
        None => std::fs::read(chemin),
    }
}

/// Fonctions du module écrites en Rust, avec leur nom court.
pub fn natives(module: &str) -> impl Iterator<Item = (&'static str, Interne)> + '_ {
    Interne::TOUTES.into_iter().filter_map(move |i| {
        let (m, nom) = i.nom().split_once('.')?;
        (m == module).then_some((nom, i))
    })
}

fn erreur_de_fichier(message: String, e: Etendue) -> Erreur {
    Erreur::nouvelle(Genre::Fichier, message, e)
}

fn refus(action: &str, chemin: &str, cause: &io::Error, e: Etendue) -> Box<Erreur> {
    let cause = match cause.kind() {
        io::ErrorKind::NotFound => "il n'existe pas".to_string(),
        io::ErrorKind::PermissionDenied => "l'accès est refusé".into(),
        io::ErrorKind::AlreadyExists => "ce nom est déjà pris".into(),
        io::ErrorKind::DirectoryNotEmpty => "le dossier n'est pas vide".into(),
        _ => cause.to_string(),
    };
    erreur_de_fichier(format!("impossible {action} « {chemin} » : {cause}"), e).into()
}

fn chaine(f: Interne, v: &Valeur, e: Etendue) -> Result<&str, Erreur> {
    match v {
        Texte(t) => Ok(t),
        _ => Err(attendu(f.nom(), "un texte", v, e)),
    }
}

fn nombre(f: Interne, v: &Valeur, e: Etendue) -> Result<f64, Erreur> {
    match v {
        Entier(n) => Ok(*n as f64),
        Valeur::Grand(n) => approcher(n, e),
        Decimal(d) => Ok(*d),
        _ => Err(attendu(f.nom(), "un nombre", v, e)),
    }
}

fn entier(f: Interne, v: &Valeur, e: Etendue) -> Result<i64, Erreur> {
    match v {
        Entier(n) => Ok(*n),
        _ => Err(attendu(f.nom(), "un entier", v, e)),
    }
}

/// Un décimal de Feron n'est jamais infini ni indéfini.
fn fini(f: Interne, d: f64, e: Etendue) -> Resultat<Valeur> {
    if d.is_finite() {
        return Ok(Decimal(d));
    }
    let message = format!("{}() n'a pas de résultat pour cette valeur", f.nom());
    Err(Erreur::nouvelle(Genre::Calcul, message, e).into())
}

/// Écrit tout le texte à côté, puis prend la place du fichier : une coupure
/// laisse l'ancien contenu ou le nouveau, jamais un mélange.
pub fn remplacer(chemin: &Path, texte: &str) -> io::Result<()> {
    // Un raccourci garde sa cible.
    let chemin = std::fs::canonicalize(chemin).unwrap_or_else(|_| chemin.to_path_buf());
    let mut provisoire = chemin.clone().into_os_string();
    provisoire.push(format!(".{}.provisoire", std::process::id()));
    let provisoire = PathBuf::from(provisoire);
    let mut fichier = std::fs::File::create_new(&provisoire)?;
    let resultat = fichier
        .write_all(texte.as_bytes())
        .and_then(|()| fichier.sync_all())
        .and_then(|()| match std::fs::metadata(&chemin) {
            Ok(ancien) => std::fs::set_permissions(&provisoire, ancien.permissions()),
            Err(_) => Ok(()),
        });
    drop(fichier);
    let resultat = resultat.and_then(|()| std::fs::rename(&provisoire, &chemin));
    if resultat.is_err() {
        let _ = std::fs::remove_file(&provisoire);
    }
    resultat
}

fn lire_exact(f: Interne, v: &Valeur, e: Etendue) -> Result<Exact, Erreur> {
    match v {
        Entier(n) => Ok(Exact::from(*n)),
        Valeur::Grand(n) => n.exact().ok_or_else(|| faute_exacte(Faute::TropGrand, e)),
        Valeur::Exact(x) => Ok(**x),
        _ => Err(attendu(f.nom(), "un entier ou un exact", v, e)),
    }
}

/// Une zone de `cobol.fe` : (nom, sorte, signée, taille, décimales, page).
fn zone_cobol(f: Interne, v: &Valeur, e: Etendue) -> Result<(Rc<String>, Zone), Erreur> {
    let refus = || attendu(f.nom(), "une zone possible", v, e);
    let Valeur::Tuple(parties) = v else {
        return Err(refus());
    };
    let [Texte(nom), Texte(sorte), Booleen(signe), Entier(taille), Entier(decimales), Texte(page)] =
        &parties.0[..]
    else {
        return Err(refus());
    };
    let Some(page) = Page::lire(page) else {
        let connues = Page::NOMS.map(|(nom, _)| nom).join(", ");
        let message = format!("la page de codes « {page} » est inconnue");
        return Err(erreur_de_valeur(message, e).avec_aide(format!("choisissez parmi {connues}")));
    };
    let zone = Zone {
        sorte: Zone::SORTES
            .iter()
            .find(|(nom, _)| **nom == **sorte)
            .map(|(_, s)| *s)
            .ok_or_else(refus)?,
        signe: *signe,
        taille: usize::try_from(*taille).map_err(|_| refus())?,
        decimales: u8::try_from(*decimales).map_err(|_| refus())?,
        page,
    };
    if !zone.possible() {
        let message = format!("« {nom} » a une taille que Feron ne sait pas lire : {taille}");
        return Err(erreur_de_valeur(message, e));
    }
    Ok((nom.clone(), zone))
}

/// Une rubrique de `cobol.fe` : (nom, fois, contenu). Le contenu est une zone,
/// ou la liste des rubriques d'un groupe.
struct Rubrique {
    /// `None` pour FILLER : ses rubriques sont celles du groupe autour.
    nom: Option<Rc<String>>,
    fois: Option<usize>,
    /// Octets d'un seul exemplaire.
    largeur: usize,
    contenu: Contenu,
}

enum Contenu {
    Zone(Zone),
    Groupe(Vec<Rubrique>),
}

impl Rubrique {
    /// `niveaux` : groupes l'un dans l'autre encore permis. COBOL en a 49.
    fn lire(f: Interne, v: &Valeur, niveaux: usize, e: Etendue) -> Result<Self, Erreur> {
        let refus = || attendu(f.nom(), "la forme d'un enregistrement", v, e);
        let dessous = niveaux.checked_sub(1).ok_or_else(refus)?;
        let Valeur::Tuple(parties) = v else {
            return Err(refus());
        };
        let [Texte(nom), fois, contenu] = &parties.0[..] else {
            return Err(refus());
        };
        let fois = match fois {
            Rien => None,
            Entier(n) => Some(usize::try_from(*n).map_err(|_| refus())?),
            _ => return Err(refus()),
        };
        let contenu = match contenu {
            Valeur::Liste(enfants) => Contenu::Groupe(
                enfants
                    .0
                    .borrow()
                    .iter()
                    .map(|enfant| Self::lire(f, enfant, dessous, e))
                    .collect::<Result<_, _>>()?,
            ),
            zone => Contenu::Zone(zone_cobol(f, zone, e)?.1),
        };
        let largeur = match &contenu {
            Contenu::Zone(zone) => zone.largeur(),
            Contenu::Groupe(enfants) => enfants
                .iter()
                .try_fold(0_usize, |total, enfant| total.checked_add(enfant.place()?))
                .ok_or_else(refus)?,
        };
        if largeur == 0 {
            return Err(refus());
        }
        Ok(Self {
            nom: (**nom != "FILLER").then(|| nom.clone()),
            fois,
            largeur,
            contenu,
        })
    }

    /// Octets de tous les exemplaires.
    fn place(&self) -> Option<usize> {
        self.largeur.checked_mul(self.fois.unwrap_or(1))
    }
}

/// `lire_lot(chemin, position, combien)` : au plus `combien` lignes à partir
/// d'un octet du fichier, et l'octet où commence la suivante. Un fichier de
/// toute taille se lit ainsi sans tenir en mémoire.
fn lire_lot(f: Interne, arguments: &[Valeur], e: Etendue) -> Resultat<Valeur> {
    let chemin = chaine(f, &arguments[0], e)?;
    let depart = entier(f, &arguments[1], e)?;
    let combien = entier(f, &arguments[2], e)?;
    let (Ok(mut position), 1..=1_000_000) = (u64::try_from(depart), combien) else {
        let message = "lire_lot() attend une position positive et de 1 à 1000000 lignes";
        return Err(erreur_de_valeur(message, e).into());
    };
    let illisible = |cause: io::Error| refus("de lire", chemin, &cause, e);
    let mut fichier = std::fs::File::open(chemin).map_err(illisible)?;
    fichier
        .seek(io::SeekFrom::Start(position))
        .map_err(illisible)?;
    let mut lecteur = io::BufReader::with_capacity(1 << 16, fichier);
    let (mut lignes, mut lus) = (Vec::new(), 0);
    while (lignes.len() as i64) < combien && lus < TEXTE_MAX {
        let mut octets = Vec::new();
        let limite = TEXTE_MAX as u64 + 1;
        let n = lecteur
            .by_ref()
            .take(limite)
            .read_until(b'\n', &mut octets)
            .map_err(illisible)?;
        if n == 0 {
            break;
        }
        if n > TEXTE_MAX {
            let message = format!("une ligne de « {chemin} » dépasse 16 Mio");
            return Err(Erreur::nouvelle(Genre::Limite, message, e).into());
        }
        let debut = position;
        position += n as u64;
        lus += n;
        let ligne = String::from_utf8(octets).map_err(|_| {
            let message = format!("« {chemin} » n'est pas un texte en UTF-8, à l'octet {debut}");
            erreur_de_fichier(message, e)
        })?;
        let ligne = ligne.strip_suffix('\n').unwrap_or(&ligne);
        let ligne = ligne.strip_suffix('\r').unwrap_or(ligne);
        let ligne = match debut {
            0 => ligne.strip_prefix('\u{feff}').unwrap_or(ligne),
            _ => ligne,
        };
        lignes.push(Valeur::texte(ligne));
    }
    let suite = Entier(i64::try_from(position).map_err(|_| trop_grand(e))?);
    Ok(Valeur::tuple(vec![Valeur::liste(lignes), suite]))
}

/// Lit un fichier de texte, sans la marque que Windows place parfois au début.
fn lire_texte(chemin: &str, e: Etendue) -> Resultat<String> {
    let illisible = |cause: &io::Error| refus("de lire", chemin, cause, e);
    if Path::new(chemin).is_dir() {
        return Err(erreur_de_fichier(format!("« {chemin} » est un dossier"), e).into());
    }
    let mut octets = Vec::new();
    std::fs::File::open(chemin)
        .and_then(|f| f.take(TEXTE_MAX as u64 + 1).read_to_end(&mut octets))
        .map_err(|cause| illisible(&cause))?;
    if octets.len() > TEXTE_MAX {
        let message = format!("« {chemin} » dépasse 16 Mio");
        return Err(Erreur::nouvelle(Genre::Limite, message, e).into());
    }
    let texte = String::from_utf8(octets)
        .map_err(|_| erreur_de_fichier(format!("« {chemin} » n'est pas un texte en UTF-8"), e))?;
    Ok(match texte.strip_prefix('\u{feff}') {
        Some(suite) => suite.into(),
        None => texte,
    })
}

/// Date et heure d'un nombre de secondes depuis 1970.
fn calendrier(secondes: i64) -> [i64; 6] {
    let (rang, reste) = (secondes.div_euclid(86400), secondes.rem_euclid(86400));
    let rang = rang + 719_468;
    let siecle = rang.div_euclid(146_097);
    let r = rang.rem_euclid(146_097);
    let annees = (r - r / 1460 + r / 36524 - r / 146_096) / 365;
    let jour_annee = r - (365 * annees + annees / 4 - annees / 100);
    let m = (5 * jour_annee + 2) / 153;
    let jour = jour_annee - (153 * m + 2) / 5 + 1;
    let mois = if m < 10 { m + 3 } else { m - 9 };
    let annee = annees + siecle * 400 + i64::from(mois <= 2);
    [annee, mois, jour, reste / 3600, reste / 60 % 60, reste % 60]
}

impl Evaluateur {
    /// Exécute une fonction d'un module fourni.
    pub(crate) fn native(
        &mut self,
        f: Interne,
        arguments: &[Valeur],
        mut nommes: Vec<Nommee>,
        e: Etendue,
    ) -> Resultat<Valeur> {
        let premier = arguments.first().unwrap_or(&Rien);
        let second = arguments.get(1).unwrap_or(&Rien);
        if f.nom().starts_with("fichiers.") {
            if cfg!(target_family = "wasm") {
                return Err(erreur_de_fichier(
                    "le navigateur ne donne pas accès à vos fichiers".into(),
                    e,
                )
                .avec_aide("exécutez ce programme avec Feron installé sur votre ordinateur")
                .into());
            }
            if self.monde.isole {
                return Err(refus_isole(&format!("{}()", f.nom()), e));
            }
            if f == Interne::LireLot {
                return lire_lot(f, arguments, e);
            }
            if f == Interne::LireOctets {
                return self.lire_octets(f, arguments, e);
            }
            if f == Interne::DossierCourant {
                let ici = std::env::current_dir()
                    .map_err(|cause| refus("de trouver", "le dossier courant", &cause, e))?;
                return Ok(Valeur::texte(ici.to_string_lossy()));
            }
            return self.native_fichier(f, chaine(f, premier, e)?, second, e);
        }
        if f.nom().starts_with("réseau.") {
            if cfg!(target_family = "wasm") {
                return Err(erreur_de_fichier(
                    "le navigateur ne donne pas accès au réseau".into(),
                    e,
                )
                .avec_aide("exécutez ce programme avec Feron installé sur votre ordinateur")
                .into());
            }
            if self.monde.isole {
                return Err(refus_isole("le réseau", e));
            }
            return self.native_reseau(f, arguments, e);
        }
        if f.nom().starts_with("atlas.") {
            #[cfg(feature = "atlas")]
            return self.native_atlas(f, arguments, e);
        }
        match f {
            Interne::Moteur => {
                let action = chaine(f, premier, e)?;
                // L'écran sait écrire une image : c'est aussi un accès au disque.
                if self.monde.isole {
                    return Err(refus_isole("l'écran", e));
                }
                match (action, arguments.get(1)) {
                    ("recharger", _) => {
                        return Ok(match self.recharger() {
                            Some(noms) => {
                                Valeur::liste(noms.into_iter().map(Valeur::texte).collect())
                            }
                            None => Rien,
                        })
                    }
                    ("actuelle", Some(v)) => return Ok(self.actuelle(v)),
                    _ => {}
                }
                let Some(bureau) = self.monde.bureau.clone() else {
                    let message = "ce Feron n'a pas de moteur graphique";
                    return Err(Erreur::nouvelle(Genre::Import, message, e)
                        .avec_aide("le module « écran » est expérimental : construisez Feron avec « cargo build --release --features bureau », sans --enregistrer ni --rejouer")
                        .into());
                };
                match bureau.agir(action, &arguments[1..]) {
                    Ok(v) => Ok(v),
                    Err(message) => Err(erreur_de_valeur(message, e).into()),
                }
            }
            Interne::LireJson => Json::nouveau(chaine(f, premier, e)?, e).document(),
            Interne::EcrireJson => {
                let retrait = match option(&mut nommes, "retrait") {
                    None | Some(Rien) => None,
                    Some(Entier(n @ 0..=16)) => Some(n as usize),
                    Some(v) => return Err(attendu(f.nom(), "un retrait de 0 à 16", &v, e).into()),
                };
                let mut sortie = String::new();
                self.ecrire_json(&mut sortie, premier, retrait, 0, e)?;
                texte_produit(sortie, e)
            }
            Interne::LireCsv => {
                let separateur = separateur(f, &mut nommes, e)?;
                self.lire_csv(chaine(f, premier, e)?, separateur, e)
            }
            Interne::EcrireCsv => {
                let separateur = separateur(f, &mut nommes, e)?;
                self.ecrire_csv(premier, separateur, e)
            }
            Interne::Horloge => {
                let (ms, decalage) = (self.monde.horloge)();
                let parties = calendrier(ms.div_euclid(1000) + decalage * 60);
                Ok(Valeur::tuple(parties.map(Entier).to_vec()))
            }
            Interne::Arguments => {
                let arguments = self.monde.arguments.iter();
                Ok(Valeur::liste(
                    arguments.map(|a| Valeur::texte(a.clone())).collect(),
                ))
            }
            Interne::Variable => {
                let nom = chaine(f, premier, e)?;
                if self.monde.isole {
                    return Err(refus_isole(&format!("{}()", f.nom()), e));
                }
                // Ces noms feraient paniquer la bibliothèque de Rust.
                let lue = match nom.is_empty() || nom.contains(['=', '\0']) {
                    true => None,
                    false => std::env::var_os(nom),
                };
                match lue.map(std::ffi::OsString::into_string) {
                    None => Ok(second.clone()),
                    Some(Ok(valeur)) => texte_produit(valeur, e),
                    Some(Err(_)) => {
                        let message = format!("la variable « {nom} » n'est pas un texte en UTF-8");
                        Err(erreur_de_valeur(message, e).into())
                    }
                }
            }
            Interne::Signaler => {
                let message = format!("{}\n", chaine(f, premier, e)?);
                let mut sortie = self.monde.sortie.borrow_mut();
                // Le navigateur n'a qu'un écran.
                if cfg!(target_family = "wasm") {
                    let _ = sortie.write_all(message.as_bytes());
                } else {
                    let _ = sortie.flush();
                    let _ = io::stderr().write_all(message.as_bytes());
                }
                Ok(Rien)
            }
            Interne::Systeme => Ok(Valeur::texte(match std::env::consts::OS {
                "" | "unknown" => "navigateur",
                nom => nom,
            })),
            Interne::Normaliser => texte_produit(unicode::composer(chaine(f, premier, e)?), e),
            Interne::Decomposer => texte_produit(unicode::decomposer(chaine(f, premier, e)?), e),
            Interne::SansAccents => texte_produit(unicode::sans_accents(chaine(f, premier, e)?), e),
            Interne::Liberer => Ok(Entier(self.monde.ramasser() as i64)),
            Interne::EnTransaction => Ok(Booleen(!self.monde.blocs.borrow().is_empty())),
            Interne::Participer | Interne::ApresValidation | Interne::Compenser => {
                self.transaction(f, premier, e)
            }
            Interne::AppliquerATous => self.appliquer_a_tous(premier, second, &mut nommes, e),
            Interne::Coeurs => Ok(Entier(crate::parallele::coeurs() as i64)),
            Interne::EcartFuseau => {
                let (nom, instant) = (chaine(f, premier, e)?, entier(f, second, e)?);
                if cfg!(target_family = "wasm") {
                    let message = "les fuseaux horaires ne sont pas disponibles dans le navigateur";
                    return Err(erreur_de_valeur(message, e)
                        .avec_aide("exécutez ce programme avec Feron installé sur votre ordinateur")
                        .into());
                }
                let ecart = zoneinfo::nom_valide(nom)
                    .then(|| (self.monde.fuseaux)(nom, instant))
                    .flatten();
                ecart.map(Entier).ok_or_else(|| {
                    let message = format!("le fuseau « {nom} » est inconnu de cet ordinateur");
                    erreur_de_valeur(message, e)
                        .avec_aide("écrivez son nom international : « Africa/Douala », « Europe/Paris », « UTC »")
                        .into()
                })
            }
            Interne::Secondes => Ok(Decimal((self.monde.horloge)().0 as f64 / 1000.0)),
            Interne::Graine => {
                self.monde.hasard.set(Some(entier(f, premier, e)? as u64));
                Ok(Rien)
            }
            Interne::Fraction => Ok(Decimal((self.hasard() >> 11) as f64 / (1_u64 << 53) as f64)),
            Interne::Nombre => {
                let (debut, fin) = (entier(f, premier, e)?, entier(f, second, e)?);
                if debut > fin {
                    let message = format!("{}() attend d'abord le plus petit nombre", f.nom());
                    return Err(erreur_de_valeur(message, e).into());
                }
                let etendue = (i128::from(fin) - i128::from(debut) + 1) as u128;
                // Refuser les derniers tirages garde toutes les valeurs aussi
                // probables les unes que les autres.
                let limite = (1_u128 << 64) / etendue * etendue;
                let tirage = loop {
                    let tirage = u128::from(self.hasard());
                    if tirage < limite {
                        break tirage % etendue;
                    }
                };
                Ok(Entier((i128::from(debut) + tirage as i128) as i64))
            }
            Interne::Racine => {
                let d = nombre(f, premier, e)?;
                if d < 0.0 {
                    let message = "un nombre négatif n'a pas de racine carrée";
                    return Err(Erreur::nouvelle(Genre::Calcul, message, e).into());
                }
                Ok(Decimal(d.sqrt()))
            }
            Interne::Sinus => fini(f, nombre(f, premier, e)?.sin(), e),
            Interne::Cosinus => fini(f, nombre(f, premier, e)?.cos(), e),
            Interne::Tangente => fini(f, nombre(f, premier, e)?.tan(), e),
            Interne::Exponentielle => fini(f, nombre(f, premier, e)?.exp(), e),
            Interne::Logarithme => {
                let d = nombre(f, premier, e)?;
                let resultat = match arguments.get(1) {
                    None => d.ln(),
                    // Ces deux bases ont un calcul exact.
                    Some(Entier(10)) => d.log10(),
                    Some(Entier(2)) => d.log2(),
                    Some(base) => d.ln() / nombre(f, base, e)?.ln(),
                };
                fini(f, resultat, e)
            }
            Interne::Plancher | Interne::Plafond => Ok(match premier {
                Entier(_) | Valeur::Grand(_) => premier.clone(),
                Valeur::Exact(x) => {
                    let sens = match f {
                        Interne::Plancher => Arrondi::Inferieur,
                        _ => Arrondi::Superieur,
                    };
                    let entier = x.arrondi(0, sens).map_err(|f| faute_exacte(f, e))?;
                    Grand::from(entier.unites()).en_valeur()
                }
                _ => {
                    let d = nombre(f, premier, e)?;
                    let d = if f == Interne::Plancher {
                        d.floor()
                    } else {
                        d.ceil()
                    };
                    tronquer(d, e)?
                }
            }),
            Interne::Reperer => self.reperer(f, arguments, e),
            Interne::DiviserExact => {
                let (a, b) = (lire_exact(f, premier, e)?, lire_exact(f, second, e)?);
                let decimales = decimales(f.nom(), &arguments[2], e)?;
                let arrondi = mode_d_arrondi(arguments.get(3), e)?;
                let quotient = a.divise_a(b, decimales, arrondi);
                Ok(Valeur::exact(quotient.map_err(|f| faute_exacte(f, e))?))
            }
            Interne::Mesurer => {
                let x = lire_exact(f, premier, e)?;
                let mesures = [x.chiffres() as i64, i64::from(x.decimales())];
                Ok(Valeur::tuple(mesures.map(Entier).to_vec()))
            }
            Interne::VerifierZone => {
                let (_, zone) = zone_cobol(f, premier, e)?;
                Ok(Entier(zone.largeur() as i64))
            }
            Interne::LireEnregistrements => {
                let forme = Rubrique::lire(f, second, 51, e)?;
                let octets = self.octets(f, premier, e)?;
                if !octets.len().is_multiple_of(forme.largeur) {
                    let message = format!(
                        "{} octets ne font pas un nombre juste d'enregistrements de {}",
                        octets.len(),
                        forme.largeur
                    );
                    return Err(erreur_de_valeur(message, e).into());
                }
                let mut numero = match &arguments[2] {
                    Rien => None,
                    v => Some(entier(f, v, e)?),
                };
                let mut lus = Vec::with_capacity(octets.len() / forme.largeur);
                for un in octets.chunks_exact(forme.largeur) {
                    lus.push(self.lire_rubrique(&forme, un, numero, e)?);
                    numero = numero.map(|n| n.saturating_add(1));
                }
                Ok(Valeur::liste(lus))
            }
            Interne::EcrireZone => {
                let (nom, zone) = zone_cobol(f, second, e)?;
                let octets = match (zone.sorte, premier) {
                    (Sorte::Texte, Texte(t)) => zone.ecrire_texte(t),
                    (Sorte::Texte, v) => Err(format!("un texte est attendu, pas {}", v.nom_type())),
                    (_, Entier(n)) => zone.ecrire_nombre(Exact::from(*n)),
                    (_, Valeur::Grand(n)) => match n.exact() {
                        Some(x) => zone.ecrire_nombre(x),
                        None => Err("ce nombre a trop de chiffres".into()),
                    },
                    (_, Valeur::Exact(x)) => zone.ecrire_nombre(**x),
                    (_, v) => Err(format!(
                        "un entier ou un exact est attendu, pas {}",
                        v.nom_type()
                    )),
                };
                let octets =
                    octets.map_err(|cause| erreur_de_valeur(format!("« {nom} » : {cause}"), e))?;
                Ok(Valeur::liste(
                    octets.into_iter().map(|o| Entier(o.into())).collect(),
                ))
            }
            Interne::Pgcd => {
                let lire = |v: &Valeur| match v {
                    Valeur::Grand(n) => Ok(n.absolu()),
                    _ => entier(f, v, e).map(|n| Grand::from(n).absolu()),
                };
                let (mut a, mut b) = (lire(premier)?, lire(second)?);
                loop {
                    // Les grands nombres demandent beaucoup d'étapes : on peut
                    // les interrompre.
                    self.tour(e)?;
                    if let (Some(x), Some(y)) = (a.petit(), b.petit()) {
                        let (mut x, mut y) = (x, y);
                        while y > 0 {
                            (x, y) = (y, x % y);
                        }
                        return Ok(Entier(x));
                    }
                    match a.quotient_et_reste(&b) {
                        Some((_, reste)) => (a, b) = (b, reste),
                        None => return Ok(a.en_valeur()),
                    }
                }
            }
            _ => Ok(Rien),
        }
    }

    /// `repérer(motif, texte, départ, combien, entier)` : pour chaque passage, son
    /// début et sa fin en caractères, le texte de ses groupes, ceux qui ont un nom, et
    /// le texte qui le sépare du passage précédent.
    fn reperer(&mut self, f: Interne, arguments: &[Valeur], e: Etendue) -> Resultat<Valeur> {
        let ecrit = chaine(f, &arguments[0], e)?;
        let texte = chaine(f, &arguments[1], e)?;
        let depart = usize::try_from(entier(f, &arguments[2], e)?).unwrap_or(0);
        let combien = match &arguments[3] {
            Rien => usize::MAX,
            v => usize::try_from(entier(f, v, e)?).unwrap_or(0),
        };
        let motif = Motif::nouveau(ecrit, matches!(arguments[4], Booleen(true)))
            .map_err(|m| erreur_de_valeur(format!("motif « {} » : {m}", extrait(ecrit)), e))?;
        let Some(mut octet) = texte
            .char_indices()
            .map(|(o, _)| o)
            .chain([texte.len()])
            .nth(depart)
        else {
            return Ok(Valeur::liste(Vec::new()));
        };
        // Position déjà convertie en caractères : le texte n'est compté qu'une fois.
        let (mut compte, mut caracteres) = (octet, depart);
        let mut rang = |o: usize| {
            caracteres += texte[compte..o].chars().count();
            compte = o;
            Entier(caracteres as i64)
        };
        let mut trouves = Vec::new();
        let mut precedent = octet;
        while trouves.len() < combien {
            self.tour(e)?;
            let Some(passage) = motif.chercher(texte, octet) else {
                break;
            };
            let Some((debut, fin)) = passage[0] else {
                break;
            };
            let groupes: Vec<Valeur> = passage
                .iter()
                .map(|p| p.map_or(Rien, |(a, b)| Valeur::texte(texte[a..b].to_string())))
                .collect();
            let mut noms = Dico::default();
            for (nom, valeur) in motif.groupes.iter().zip(&groupes[1..]) {
                if let Some(nom) = nom {
                    let nom = Valeur::texte(nom.clone());
                    noms.inserer(cle(&nom, e)?, nom, valeur.clone());
                }
            }
            trouves.push(Valeur::tuple(vec![
                rang(debut),
                rang(fin),
                Valeur::tuple(groupes),
                Valeur::dictionnaire(noms),
                Valeur::texte(texte[precedent..debut].to_string()),
            ]));
            precedent = fin;
            if trouves.len() > ELEMENTS_MAX {
                return Err(trop_d_elements(e).into());
            }
            // Un passage vide ne se trouve pas deux fois au même endroit.
            octet = match texte[fin..].chars().next() {
                _ if fin > debut => fin,
                Some(c) => fin + c.len_utf8(),
                None => break,
            };
        }
        Ok(Valeur::liste(trouves))
    }

    fn native_fichier(
        &mut self,
        f: Interne,
        nom: &str,
        second: &Valeur,
        e: Etendue,
    ) -> Resultat<Valeur> {
        let chemin = Path::new(nom);
        let fait = |action: &str, resultat: io::Result<()>| match resultat {
            Ok(()) => Ok(Rien),
            Err(cause) => Err(refus(action, nom, &cause, e)),
        };
        match f {
            Interne::LireFichier => lire_texte(nom, e).map(Valeur::texte),
            Interne::Lignes => {
                let texte = lire_texte(nom, e)?;
                let lignes: Vec<Valeur> = texte.lines().map(Valeur::texte).collect();
                if lignes.len() > ELEMENTS_MAX {
                    return Err(trop_d_elements(e).into());
                }
                Ok(Valeur::liste(lignes))
            }
            Interne::EcrireFichier => {
                let contenu = chaine(f, second, e)
                    .map_err(|x| x.avec_aide("convertissez le contenu avec texte(...)"))?;
                fait("d'écrire", std::fs::write(chemin, contenu))
            }
            Interne::RemplacerFichier => {
                let contenu = chaine(f, second, e)
                    .map_err(|x| x.avec_aide("convertissez le contenu avec texte(...)"))?;
                fait("de remplacer", remplacer(chemin, contenu))
            }
            Interne::AjouterFichier => {
                let contenu = chaine(f, second, e)
                    .map_err(|x| x.avec_aide("convertissez le contenu avec texte(...)"))?;
                let ouvert = std::fs::OpenOptions::new()
                    .create(true)
                    .append(true)
                    .open(chemin);
                fait(
                    "d'écrire",
                    ouvert.and_then(|mut x| x.write_all(contenu.as_bytes())),
                )
            }
            Interne::EcrireOctets | Interne::AjouterOctets => {
                // Tout est vérifié avant d'ouvrir : une faute ne vide pas le fichier.
                let octets = self.octets(f, second, e)?;
                let ajouter = f == Interne::AjouterOctets;
                let ouvert = std::fs::OpenOptions::new()
                    .create(true)
                    .write(true)
                    .append(ajouter)
                    .truncate(!ajouter)
                    .open(chemin);
                fait("d'écrire", ouvert.and_then(|mut x| x.write_all(&octets)))
            }
            Interne::Existe => Ok(Booleen(chemin.exists())),
            Interne::EstRaccourci => Ok(Booleen(chemin.is_symlink())),
            // Secondes depuis 1970, en temps universel.
            Interne::Modifie => {
                let date = std::fs::metadata(chemin)
                    .and_then(|m| m.modified())
                    .map_err(|cause| refus("de dater", nom, &cause, e))?;
                Ok(Decimal(match date.duration_since(std::time::UNIX_EPOCH) {
                    Ok(apres) => apres.as_secs_f64(),
                    Err(avant) => -avant.duration().as_secs_f64(),
                }))
            }
            Interne::EstDossier => Ok(Booleen(chemin.is_dir())),
            Interne::Taille => match std::fs::metadata(chemin) {
                Ok(m) => Ok(Entier(i64::try_from(m.len()).unwrap_or(i64::MAX))),
                Err(cause) => Err(refus("de mesurer", nom, &cause, e)),
            },
            Interne::Lister => {
                let mut noms: Vec<String> = std::fs::read_dir(chemin)
                    .and_then(|entrees| {
                        entrees
                            .map(|x| Ok(x?.file_name().to_string_lossy().into_owned()))
                            .collect()
                    })
                    .map_err(|cause| refus("de lister", nom, &cause, e))?;
                noms.sort();
                Ok(Valeur::liste(noms.into_iter().map(Valeur::texte).collect()))
            }
            Interne::CreerDossier => fait("de créer", std::fs::create_dir_all(chemin)),
            // Un dossier plein demande un choix : rien n'est effacé en cascade.
            Interne::Effacer => fait(
                "d'effacer",
                if chemin.is_dir() && !chemin.is_symlink() {
                    std::fs::remove_dir(chemin)
                } else {
                    std::fs::remove_file(chemin)
                },
            ),
            Interne::CopierFichier | Interne::Renommer => {
                let but = chaine(f, second, e)?;
                if Path::new(but).exists() {
                    return Err(erreur_de_fichier(format!("« {but} » existe déjà"), e)
                        .avec_aide("effacez-le d'abord avec fichiers.effacer(...)")
                        .into());
                }
                if f == Interne::CopierFichier {
                    fait("de copier", std::fs::copy(chemin, but).map(drop))
                } else {
                    fait("de renommer", std::fs::rename(chemin, but))
                }
            }
            _ => Ok(Rien),
        }
    }

    /// `lire_octets(chemin, position, combien)` : une liste d'entiers de 0 à 255.
    /// Une position après la fin donne une liste vide, comme à la fin d'une lecture
    /// par morceaux.
    fn lire_octets(&mut self, f: Interne, arguments: &[Valeur], e: Etendue) -> Resultat<Valeur> {
        let chemin = chaine(f, &arguments[0], e)?;
        let position = arguments.get(1).map_or(Ok(0), |v| entier(f, v, e))?;
        let combien = match arguments.get(2) {
            None | Some(Rien) => None,
            Some(v) => Some(entier(f, v, e)?),
        };
        let (Ok(position), Ok(combien)) = (
            u64::try_from(position),
            combien.map(usize::try_from).transpose(),
        ) else {
            let message = "lire_octets() attend une position et un nombre d'octets positifs";
            return Err(erreur_de_valeur(message, e).into());
        };
        if Path::new(chemin).is_dir() {
            return Err(erreur_de_fichier(format!("« {chemin} » est un dossier"), e).into());
        }
        let limite = combien.unwrap_or(usize::MAX).min(ELEMENTS_MAX + 1) as u64;
        let mut octets = Vec::new();
        std::fs::File::open(chemin)
            .and_then(|mut x| {
                x.seek(io::SeekFrom::Start(position))?;
                x.take(limite).read_to_end(&mut octets)
            })
            .map_err(|cause| refus("de lire", chemin, &cause, e))?;
        if octets.len() > ELEMENTS_MAX {
            return Err(trop_d_elements(e)
                .avec_aide("lisez par morceaux : fichiers.lire_octets(chemin, position, combien)")
                .into());
        }
        let mut valeurs = Vec::with_capacity(octets.len());
        for octet in octets {
            // Une liste tient seize fois plus de place que le fichier : `--mémoire`
            // et `--tours` s'appliquent pendant qu'elle se remplit.
            self.tour(e)?;
            valeurs.push(Entier(octet.into()));
        }
        Ok(Valeur::liste(valeurs))
    }

    /// Un exemplaire d'une rubrique. `octets` a exactement sa largeur.
    fn lire_rubrique(
        &mut self,
        rubrique: &Rubrique,
        octets: &[u8],
        numero: Option<i64>,
        e: Etendue,
    ) -> Resultat<Valeur> {
        self.tour(e)?;
        let zone = match &rubrique.contenu {
            Contenu::Zone(zone) => zone,
            Contenu::Groupe(enfants) => {
                let mut dico = Dico::default();
                self.lire_groupe(&mut dico, enfants, octets, numero, e)?;
                return Ok(Valeur::dictionnaire(dico));
            }
        };
        let lu = match zone.sorte {
            Sorte::Texte => zone.lire_texte(octets).map(Valeur::texte),
            _ => zone.lire_nombre(octets).map(Valeur::exact),
        };
        lu.map_err(|cause| {
            let nom = rubrique.nom.as_ref().map_or("FILLER", |nom| nom);
            let message = match numero {
                Some(n) => format!("enregistrement {n} : « {nom} » : {cause}"),
                None => format!("« {nom} » : {cause}"),
            };
            erreur_de_valeur(message, e).into()
        })
    }

    fn lire_groupe(
        &mut self,
        dico: &mut Dico,
        enfants: &[Rubrique],
        octets: &[u8],
        numero: Option<i64>,
        e: Etendue,
    ) -> Resultat<()> {
        let mut reste = octets;
        for enfant in enfants {
            let (ici, suite) = reste.split_at(enfant.largeur * enfant.fois.unwrap_or(1));
            reste = suite;
            let Some(nom) = &enfant.nom else {
                if let (Contenu::Groupe(petits), None) = (&enfant.contenu, enfant.fois) {
                    self.lire_groupe(dico, petits, ici, numero, e)?;
                }
                continue;
            };
            let valeur = match enfant.fois {
                None => self.lire_rubrique(enfant, ici, numero, e)?,
                Some(_) => {
                    let mut lues = Vec::new();
                    for un in ici.chunks_exact(enfant.largeur) {
                        lues.push(self.lire_rubrique(enfant, un, numero, e)?);
                    }
                    Valeur::liste(lues)
                }
            };
            let nom = Texte(nom.clone());
            dico.inserer(cle(&nom, e)?, nom, valeur);
        }
        Ok(())
    }

    /// Les octets d'une suite d'entiers de 0 à 255.
    fn octets(&mut self, f: Interne, v: &Valeur, e: Etendue) -> Resultat<Vec<u8>> {
        if matches!(v, Texte(_)) {
            let aide = "pour un texte, employez fichiers.écrire(...) ou fichiers.ajouter(...)";
            return Err(attendu(f.nom(), "une liste d'octets", v, e)
                .avec_aide(aide)
                .into());
        }
        let elements = self.elements(v, f.nom(), e)?;
        let mut octets = Vec::with_capacity(elements.len());
        for (rang, x) in elements.iter().enumerate() {
            let Entier(n @ 0..=255) = x else {
                let message = format!(
                    "{}() attend des entiers de 0 à 255 ; l'élément {rang} ne convient pas",
                    f.nom()
                );
                return Err(erreur_de_valeur(message, e).into());
            };
            octets.push(*n as u8);
        }
        Ok(octets)
    }

    /// Nombre suivant de la suite SplitMix64.
    pub(crate) fn hasard(&self) -> u64 {
        let etat = self.monde.hasard.get().unwrap_or_else(|| {
            let mut melange = std::hash::RandomState::new().build_hasher();
            melange.write_i64((self.monde.horloge)().0);
            melange.finish()
        });
        let etat = etat.wrapping_add(0x9E37_79B9_7F4A_7C15);
        self.monde.hasard.set(Some(etat));
        let mut z = etat;
        z = (z ^ (z >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
        z = (z ^ (z >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
        z ^ (z >> 31)
    }

    /// Clés et valeurs, ou `None` si ce n'est pas un dictionnaire.
    fn paires_de(&mut self, v: &Valeur, e: Etendue) -> Resultat<Option<Vec<(Valeur, Valeur)>>> {
        match v.nom_type().as_str() {
            "dictionnaire" => self.paires(v, e).map(Some),
            _ => Ok(None),
        }
    }

    /// La valeur en JSON, avec un retrait de tant d'espaces s'il est donné.
    pub(crate) fn json(
        &mut self,
        v: &Valeur,
        retrait: Option<usize>,
        e: Etendue,
    ) -> Resultat<String> {
        let mut sortie = String::new();
        self.ecrire_json(&mut sortie, v, retrait, 0, e)?;
        Ok(sortie)
    }

    fn ecrire_json(
        &mut self,
        sortie: &mut String,
        v: &Valeur,
        retrait: Option<usize>,
        niveau: usize,
        e: Etendue,
    ) -> Resultat<()> {
        self.tour(e)?;
        if niveau > JSON_MAX || sortie.len() > TEXTE_MAX {
            let message = "ces données sont trop grandes ou trop imbriquées pour du JSON";
            return Err(Erreur::nouvelle(Genre::Limite, message, e).into());
        }
        let ligne = |sortie: &mut String, niveau: usize| {
            if let Some(n) = retrait {
                sortie.push('\n');
                sortie.push_str(&" ".repeat(n * niveau));
            }
        };
        match v {
            Rien => sortie.push_str("null"),
            Booleen(b) => sortie.push_str(if *b { "true" } else { "false" }),
            Entier(n) => sortie.push_str(&n.to_string()),
            Valeur::Grand(n) => sortie.push_str(&n.to_string()),
            Decimal(d) => sortie.push_str(&format!("{d:?}")),
            Valeur::Exact(x) => sortie.push_str(&x.to_string()),
            Texte(t) => texte_json(sortie, t),
            _ => {
                if let Some(paires) = self.paires_de(v, e)? {
                    sortie.push('{');
                    for (i, (cle, valeur)) in paires.iter().enumerate() {
                        if i > 0 {
                            sortie.push_str(if retrait.is_some() { "," } else { ", " });
                        }
                        ligne(sortie, niveau + 1);
                        match cle {
                            Texte(t) => texte_json(sortie, t),
                            Entier(n) => texte_json(sortie, &n.to_string()),
                            Valeur::Grand(n) => texte_json(sortie, &n.to_string()),
                            _ => {
                                let message =
                                    format!("une clé JSON est un texte, pas {}", cle.article());
                                return Err(Erreur::nouvelle(Genre::Type, message, e).into());
                            }
                        }
                        sortie.push_str(": ");
                        self.ecrire_json(sortie, valeur, retrait, niveau + 1, e)?;
                    }
                    if !paires.is_empty() {
                        ligne(sortie, niveau);
                    }
                    sortie.push('}');
                } else if matches!(v.nom_type().as_str(), "liste" | "tuple") {
                    let elements = self.elements(v, "données", e)?;
                    sortie.push('[');
                    for (i, element) in elements.iter().enumerate() {
                        if i > 0 {
                            sortie.push_str(if retrait.is_some() { "," } else { ", " });
                        }
                        ligne(sortie, niveau + 1);
                        self.ecrire_json(sortie, element, retrait, niveau + 1, e)?;
                    }
                    if !elements.is_empty() {
                        ligne(sortie, niveau);
                    }
                    sortie.push(']');
                } else {
                    let message = format!("{} ne s'écrit pas en JSON", v.article());
                    return Err(Erreur::nouvelle(Genre::Type, message, e)
                        .avec_aide(
                            "donnez des textes, des nombres, des listes ou des dictionnaires",
                        )
                        .into());
                }
            }
        }
        Ok(())
    }

    /// Un dictionnaire par ligne ; la première ligne donne les noms.
    fn lire_csv(&mut self, texte: &str, separateur: char, e: Etendue) -> Resultat<Valeur> {
        let mut lignes = lignes_csv(texte, separateur, e)?.into_iter();
        let Some((_, noms)) = lignes.next() else {
            return Ok(Valeur::liste(Vec::new()));
        };
        let mut resultat = Vec::new();
        for (numero, champs) in lignes {
            self.tour(e)?;
            if champs.len() != noms.len() {
                let message = format!(
                    "ligne {numero} du CSV : {} valeurs pour {} colonnes",
                    champs.len(),
                    noms.len()
                );
                return Err(erreur_de_valeur(message, e)
                    .avec_aide("vérifiez le séparateur : lire_csv(t, séparateur=\";\")")
                    .into());
            }
            let mut dico = Dico::default();
            for (nom, champ) in noms.iter().zip(champs) {
                let nom = Valeur::texte(nom.as_str());
                dico.inserer(cle(&nom, e)?, nom, Valeur::texte(champ));
            }
            if resultat.len() >= ELEMENTS_MAX {
                return Err(trop_d_elements(e).into());
            }
            resultat.push(Valeur::dictionnaire(dico));
        }
        Ok(Valeur::liste(resultat))
    }

    fn ecrire_csv(&mut self, v: &Valeur, separateur: char, e: Etendue) -> Resultat<Valeur> {
        let champ = |t: String| {
            if t.contains([separateur, '"', '\n', '\r']) {
                format!("\"{}\"", t.replace('"', "\"\""))
            } else {
                t
            }
        };
        let mut sortie = String::new();
        let mut noms: Vec<Valeur> = Vec::new();
        for (i, ligne) in self
            .elements(v, "données.écrire_csv", e)?
            .iter()
            .enumerate()
        {
            self.tour(e)?;
            let Some(paires) = self.paires_de(ligne, e)? else {
                return Err(attendu("données.écrire_csv", "des dictionnaires", ligne, e).into());
            };
            let mut champs = Vec::new();
            if i == 0 {
                noms = paires.iter().map(|(c, _)| c.clone()).collect();
                for nom in &noms {
                    champs.push(champ(self.en_texte(nom, e)?));
                }
                sortie.push_str(&champs.join(&separateur.to_string()));
                sortie.push('\n');
                champs.clear();
            }
            for nom in &noms {
                let mut trouvee = None;
                for (c, v) in &paires {
                    if self.egaux(c, nom, e)? {
                        trouvee = Some(v);
                    }
                }
                let Some(valeur) = trouvee.filter(|_| paires.len() == noms.len()) else {
                    let message = format!("la ligne {} n'a pas les mêmes colonnes", i + 1);
                    return Err(erreur_de_valeur(message, e).into());
                };
                champs.push(champ(match valeur {
                    Rien => String::new(),
                    v => self.en_texte(v, e)?,
                }));
            }
            sortie.push_str(&champs.join(&separateur.to_string()));
            sortie.push('\n');
            if sortie.len() > TEXTE_MAX {
                break;
            }
        }
        texte_produit(sortie, e)
    }
}

fn separateur(f: Interne, nommes: &mut Vec<Nommee>, e: Etendue) -> Resultat<char> {
    match option(nommes, "séparateur") {
        None => Ok(','),
        Some(Texte(t)) if t.chars().count() == 1 && !t.contains(['"', '\n', '\r']) => {
            Ok(t.chars().next().unwrap_or(','))
        }
        Some(v) => Err(attendu(f.nom(), "un séparateur d'un caractère", &v, e).into()),
    }
}

/// Valeurs de chaque ligne, avec son numéro. Les lignes vides sont ignorées.
fn lignes_csv(texte: &str, separateur: char, e: Etendue) -> Resultat<Vec<(usize, Vec<String>)>> {
    let mut lignes = Vec::new();
    let mut champs: Vec<String> = Vec::new();
    let mut champ = String::new();
    let (mut numero, mut debut) = (1, 1);
    let mut entre_guillemets = false;
    let mut suite = texte
        .strip_prefix('\u{feff}')
        .unwrap_or(texte)
        .chars()
        .peekable();
    let mut cite = false;
    while let Some(c) = suite.next() {
        numero += usize::from(c == '\n');
        if entre_guillemets {
            match c {
                '"' if suite.next_if_eq(&'"').is_some() => champ.push('"'),
                '"' => entre_guillemets = false,
                c => champ.push(c),
            }
            continue;
        }
        match c {
            '"' if champ.is_empty() && !cite => {
                entre_guillemets = true;
                cite = true;
            }
            c if c == separateur => {
                champs.push(std::mem::take(&mut champ));
                cite = false;
            }
            '\r' if suite.peek() == Some(&'\n') => {}
            '\n' => {
                if cite || !champ.is_empty() || !champs.is_empty() {
                    champs.push(std::mem::take(&mut champ));
                    lignes.push((debut, std::mem::take(&mut champs)));
                }
                cite = false;
                debut = numero;
            }
            c => champ.push(c),
        }
    }
    if entre_guillemets {
        let message = format!("ligne {debut} du CSV : un guillemet n'est pas refermé");
        return Err(erreur_de_valeur(message, e).into());
    }
    if cite || !champ.is_empty() || !champs.is_empty() {
        champs.push(champ);
        lignes.push((debut, champs));
    }
    Ok(lignes)
}

pub(crate) fn texte_json(sortie: &mut String, t: &str) {
    sortie.push('"');
    for c in t.chars() {
        match c {
            '"' => sortie.push_str("\\\""),
            '\\' => sortie.push_str("\\\\"),
            '\n' => sortie.push_str("\\n"),
            '\r' => sortie.push_str("\\r"),
            '\t' => sortie.push_str("\\t"),
            c if c < ' ' => sortie.push_str(&format!("\\u{:04x}", c as u32)),
            c => sortie.push(c),
        }
    }
    sortie.push('"');
}

/// Lecteur de JSON.
pub(crate) struct Json<'a> {
    texte: &'a str,
    /// Position en octets.
    ici: usize,
    elements: usize,
    e: Etendue,
}

impl<'a> Json<'a> {
    pub(crate) fn nouveau(texte: &'a str, e: Etendue) -> Self {
        Self {
            texte,
            ici: 0,
            elements: 0,
            e,
        }
    }

    pub(crate) fn document(mut self) -> Resultat<Valeur> {
        let valeur = self.valeur(0)?;
        self.espaces();
        match self.suivant() {
            None => Ok(valeur),
            Some(_) => Err(self.erreur("la fin du texte")),
        }
    }

    fn suivant(&self) -> Option<char> {
        self.texte[self.ici..].chars().next()
    }

    fn espaces(&mut self) {
        let reste = &self.texte[self.ici..];
        self.ici += reste.len() - reste.trim_start_matches([' ', '\n', '\r', '\t']).len();
    }

    fn erreur(&self, attendu: &str) -> Box<Erreur> {
        let avant = &self.texte[..self.ici];
        let ligne = avant.matches('\n').count() + 1;
        let trouve = match self.suivant() {
            Some(c) => format!("« {c} »"),
            None => "la fin du texte".into(),
        };
        let message = format!("JSON illisible, ligne {ligne} : {trouve} à la place de {attendu}");
        erreur_de_valeur(message, self.e).into()
    }

    /// Avance si le texte continue par `mot`.
    fn prendre(&mut self, mot: &str) -> bool {
        let oui = self.texte[self.ici..].starts_with(mot);
        self.ici += if oui { mot.len() } else { 0 };
        oui
    }

    fn valeur(&mut self, niveau: usize) -> Resultat<Valeur> {
        self.espaces();
        self.elements += 1;
        if niveau > JSON_MAX || self.elements > ELEMENTS_MAX {
            let message = "ce JSON est trop grand ou trop imbriqué";
            return Err(Erreur::nouvelle(Genre::Limite, message, self.e).into());
        }
        for (mot, valeur) in [
            ("null", Rien),
            ("true", Booleen(true)),
            ("false", Booleen(false)),
        ] {
            if self.prendre(mot) {
                return Ok(valeur);
            }
        }
        match self.suivant() {
            Some('"') => self.chaine().map(Valeur::texte),
            Some('-' | '0'..='9') => self.nombre(),
            Some('[') => {
                self.ici += 1;
                let mut elements = Vec::new();
                self.espaces();
                if self.prendre("]") {
                    return Ok(Valeur::liste(elements));
                }
                loop {
                    elements.push(self.valeur(niveau + 1)?);
                    self.espaces();
                    if self.prendre("]") {
                        return Ok(Valeur::liste(elements));
                    }
                    if !self.prendre(",") {
                        return Err(self.erreur("« , » ou « ] »"));
                    }
                }
            }
            Some('{') => {
                self.ici += 1;
                let mut dico = Dico::default();
                self.espaces();
                if self.prendre("}") {
                    return Ok(Valeur::dictionnaire(dico));
                }
                loop {
                    self.espaces();
                    if self.suivant() != Some('"') {
                        return Err(self.erreur("une clé entre guillemets"));
                    }
                    let nom = Valeur::texte(self.chaine()?);
                    self.espaces();
                    if !self.prendre(":") {
                        return Err(self.erreur("« : »"));
                    }
                    let valeur = self.valeur(niveau + 1)?;
                    dico.inserer(cle(&nom, self.e)?, nom, valeur);
                    self.espaces();
                    if self.prendre("}") {
                        return Ok(Valeur::dictionnaire(dico));
                    }
                    if !self.prendre(",") {
                        return Err(self.erreur("« , » ou « } »"));
                    }
                }
            }
            _ => Err(self.erreur("une valeur")),
        }
    }

    fn chiffres(&mut self) -> Resultat<()> {
        let reste = &self.texte[self.ici..];
        let n = reste.len() - reste.trim_start_matches(|c: char| c.is_ascii_digit()).len();
        if n == 0 {
            return Err(self.erreur("un chiffre"));
        }
        self.ici += n;
        Ok(())
    }

    fn nombre(&mut self) -> Resultat<Valeur> {
        let debut = self.ici;
        self.prendre("-");
        if !self.prendre("0") {
            self.chiffres()?;
        }
        let mut entier = true;
        if self.prendre(".") {
            entier = false;
            self.chiffres()?;
        }
        if self.prendre("e") || self.prendre("E") {
            entier = false;
            let _ = self.prendre("+") || self.prendre("-");
            self.chiffres()?;
        }
        let ecrit = &self.texte[debut..self.ici];
        let lu = if entier {
            let petit = ecrit.parse().ok().map(Entier);
            petit.or_else(|| {
                // Un JSON reçu d'ailleurs ne doit pas coûter un long calcul.
                let court = ecrit.len() <= ENTIER_JSON_MAX;
                let lu = court.then(|| Grand::lire(ecrit))??;
                lu.ok().map(Grand::en_valeur)
            })
        } else {
            let decimal = ecrit.parse::<f64>().ok();
            decimal.filter(|d| d.is_finite()).map(Decimal)
        };
        lu.ok_or_else(|| {
            let message = format!("le nombre « {} » du JSON est trop grand", extrait(ecrit));
            Erreur::nouvelle(Genre::Calcul, message, self.e).into()
        })
    }

    fn quatre(&mut self) -> Resultat<u32> {
        let code = self.texte.as_bytes().get(self.ici..self.ici + 4);
        let code = code
            .filter(|c| c.iter().all(u8::is_ascii_hexdigit))
            .and_then(|c| std::str::from_utf8(c).ok())
            .and_then(|c| u32::from_str_radix(c, 16).ok());
        let Some(code) = code else {
            return Err(self.erreur("quatre chiffres après « \\u »"));
        };
        self.ici += 4;
        Ok(code)
    }

    fn chaine(&mut self) -> Resultat<String> {
        self.ici += 1;
        let mut lu = String::new();
        loop {
            let Some(c) = self.suivant() else {
                return Err(self.erreur("un guillemet"));
            };
            if c < ' ' {
                return Err(self.erreur("un caractère visible"));
            }
            self.ici += c.len_utf8();
            match c {
                '"' => return Ok(lu),
                '\\' => {
                    let Some(c) = self.suivant() else {
                        return Err(self.erreur("un caractère"));
                    };
                    let traduit = match c {
                        '"' | '\\' | '/' => c,
                        'n' => '\n',
                        't' => '\t',
                        'r' => '\r',
                        'b' => '\u{8}',
                        'f' => '\u{c}',
                        'u' => {
                            self.ici += 1;
                            let mut code = self.quatre()?;
                            // Un caractère rare s'écrit en deux moitiés.
                            if (0xD800..0xDC00).contains(&code) && self.prendre("\\u") {
                                let bas = self.quatre()?;
                                if (0xDC00..0xE000).contains(&bas) {
                                    code = 0x10000 + ((code - 0xD800) << 10) + (bas - 0xDC00);
                                }
                            }
                            lu.push(char::from_u32(code).unwrap_or('\u{fffd}'));
                            continue;
                        }
                        _ => return Err(self.erreur("« n », « t », « \" », « \\ » ou « u »")),
                    };
                    self.ici += 1;
                    lu.push(traduit);
                }
                c => lu.push(c),
            }
        }
    }
}
