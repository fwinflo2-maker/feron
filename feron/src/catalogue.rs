//! Le catalogue des paquets écrits en Feron : un nom, au lieu d'une adresse.
//!
//! C'est un dossier `catalogue/` dans un dépôt Git, avec un fichier par paquet.
//! Il ne contient pas le code, seulement où le trouver et l'empreinte Git de la
//! version relue : un auteur qui change son dépôt ne change pas ce qui
//! s'installe.

use crate::paquets::{adresse_git, reglages, verifier_nom};
use std::fs;
use std::path::Path;
use std::process::Command;

const DEPOT: &str = "https://github.com/fwinflo2-maker/feron";
const DOSSIER: &str = "catalogue";

/// Un paquet du catalogue.
#[derive(Debug, PartialEq)]
pub struct Entree {
    pub nom: String,
    pub adresse: String,
    pub version: String,
    /// Commit Git relu : c'est lui qui est installé.
    pub empreinte: String,
    pub description: String,
}

impl Entree {
    fn lire(fichier: &str, texte: &str) -> Result<Self, String> {
        let champ = |cle: &str| {
            let trouve = reglages(texte).find(|(c, _)| *c == cle);
            trouve.map(|(_, valeur)| valeur.to_string())
        };
        let lue = Self {
            nom: champ("nom").unwrap_or_default(),
            adresse: champ("adresse").unwrap_or_default(),
            version: champ("version").unwrap_or_default(),
            empreinte: champ("empreinte").unwrap_or_default(),
            description: champ("description").unwrap_or_default(),
        };
        let refus = |raison: &str| Err(format!("Erreur de catalogue : {fichier}, {raison}"));
        verifier_nom(&lue.nom)?;
        if fichier != format!("{}.txt", lue.nom) {
            return refus("le fichier doit porter le nom du paquet");
        }
        if !adresse_git(&lue.adresse) {
            return refus("l'adresse n'est pas celle d'un dépôt Git");
        }
        // Une étiquette peut être déplacée ; une empreinte complète, non.
        let complete = matches!(lue.empreinte.len(), 40 | 64);
        if !complete || !lue.empreinte.bytes().all(|c| c.is_ascii_hexdigit()) {
            return refus("l'empreinte n'est pas celle d'un commit Git complet");
        }
        Ok(lue)
    }

    fn contient(&self, mot: &str) -> bool {
        let mot = mot.to_lowercase();
        [&self.nom, &self.description]
            .iter()
            .any(|t| t.to_lowercase().contains(&mot))
    }
}

/// Télécharge le catalogue dans `travail`, puis le lit.
pub fn charger(travail: &Path) -> Result<Vec<Entree>, String> {
    let depot = std::env::var("FERON_CATALOGUE").unwrap_or_else(|_| DEPOT.into());
    let clone = travail.join("catalogue");
    let git = |arguments: &[&str]| {
        let mut git = Command::new("git");
        git.env("GIT_TERMINAL_PROMPT", "0");
        // Comme pour les paquets : ni commande dans une adresse, ni crochet.
        git.args(["-c", "protocol.ext.allow=never"]);
        git.args(["-c", "core.hooksPath=/dev/null"]);
        // Les mêmes octets partout : sous Windows, Git changerait les fins de ligne.
        git.args(["-c", "core.autocrlf=false", "-c", "core.eol=lf"]);
        git.args(arguments);
        git
    };
    // Seul le dossier du catalogue est pris, pas tout le dépôt.
    let mut cloner = git(&["clone", "--quiet", "--depth", "1"]);
    cloner.args([
        "--filter=blob:none",
        "--sparse",
        "--no-recurse-submodules",
        "--",
    ]);
    let statut = cloner.arg(&depot).arg(&clone).status().map_err(|_| {
        "Erreur de paquet : Git est introuvable\n   = aide : installez-le depuis https://git-scm.com"
    })?;
    let choisi = statut.success() && {
        let mut choisir = git(&["-C"]);
        choisir
            .arg(&clone)
            .args(["sparse-checkout", "set", DOSSIER]);
        choisir.status().is_ok_and(|s| s.success())
    };
    if !choisi {
        return Err(
            "Erreur de catalogue : il n'a pas pu être téléchargé\n   = aide : vérifiez la connexion, ou donnez l'adresse du paquet"
                .into(),
        );
    }
    lire(&clone.join(DOSSIER))
}

fn lire(dossier: &Path) -> Result<Vec<Entree>, String> {
    let illisible = |_| String::from("Erreur de catalogue : il est vide ou illisible");
    let mut entrees = Vec::new();
    for fichier in fs::read_dir(dossier).map_err(illisible)? {
        let chemin = fichier.map_err(illisible)?.path();
        if chemin.extension().is_some_and(|e| e == "txt") {
            let nom = chemin.file_name().unwrap_or_default().to_string_lossy();
            let texte = fs::read_to_string(&chemin).map_err(illisible)?;
            entrees.push(Entree::lire(&nom, &texte)?);
        }
    }
    entrees.sort_by(|a, b| a.nom.cmp(&b.nom));
    Ok(entrees)
}

/// Les paquets dont le nom ou la description contient ces mots.
pub fn chercher<'a>(entrees: &'a [Entree], mots: &[&str]) -> Vec<&'a Entree> {
    let convient = |e: &&Entree| mots.iter().all(|mot| e.contient(mot));
    entrees.iter().filter(convient).collect()
}

#[cfg(test)]
mod essais {
    use super::*;

    const GEO: &str = "nom = geo\nadresse = https://a.org/geo\nversion = 1.0\n\
        empreinte = 0123456789012345678901234567890123456789\n\
        description = Distances sur la Terre\n";

    #[test]
    fn une_entree_est_controlee() {
        let geo = Entree::lire("geo.txt", GEO).unwrap();
        assert_eq!((geo.nom.as_str(), geo.version.as_str()), ("geo", "1.0"));
        for (fichier, texte) in [
            ("autre.txt", GEO.to_string()),
            ("geo.txt", GEO.replace("https://a.org/geo", "../geo")),
            ("geo.txt", GEO.replace("0123456789012", "")),
            ("geo.txt", GEO.replace("01234567890123", "--upload-pack=")),
            ("json.txt", GEO.replace("nom = geo", "nom = ../geo")),
        ] {
            assert!(Entree::lire(fichier, &texte).is_err(), "{fichier} {texte}");
        }
        let toutes = [geo];
        assert_eq!(chercher(&toutes, &["terre"]).len(), 1);
        assert_eq!(chercher(&toutes, &["terre", "lune"]).len(), 0);
        assert_eq!(chercher(&toutes, &[]).len(), 1);
    }
}
