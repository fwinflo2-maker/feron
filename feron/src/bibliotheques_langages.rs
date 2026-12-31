//! `feron installer npm:lodash` : les bibliothèques des autres langages.
//!
//! npm, Composer et RubyGems installent les leurs. Une bibliothèque Java ou C#
//! est un fichier de Maven ou de NuGet, posé dans `bibliotheques/`. La liste du
//! projet est dans `langages.txt`.

use crate::projet::DEPENDANCES_LANGAGES;
use std::collections::BTreeSet;
use std::fs;
use std::io::{self, Write as _};
use std::path::{Path, PathBuf};
use std::process::Command;

macro_rules! dire {
    ($($texte:tt)*) => {{
        let _ = writeln!(io::stdout(), $($texte)*);
    }};
}

const ORIGINES: [&str; 5] = ["npm", "composer", "gem", "maven", "nuget"];

/// `npm:lodash@4`, coupé en `npm` et `lodash@4`.
pub fn demande(texte: &str) -> Option<(&str, &str)> {
    let (origine, nom) = texte.split_once(':')?;
    ORIGINES.contains(&origine).then_some((origine, nom))
}

/// Le nom part dans une commande : rien d'autre qu'un nom et une version.
fn verifier(origine: &str, nom: &str) -> Result<(), String> {
    let permis = |c: char| c.is_ascii_alphanumeric() || "@/._-:^~+".contains(c);
    let forme = match origine {
        "maven" => nom.split(':').count() == 3 && !nom.contains(['/', '@']),
        "composer" => nom.matches('/').count() == 1,
        _ => !nom.contains(':'),
    };
    let sur =
        !nom.starts_with(['-', '.', '/']) && !nom.contains("..") && !nom.ends_with([':', '@']);
    if nom.is_empty() || !nom.chars().all(permis) || !forme || !sur {
        let exemple = match origine {
            "npm" => "npm:lodash ou npm:lodash@4.17.21",
            "composer" => "composer:nesbot/carbon",
            "gem" => "gem:nokogiri",
            "maven" => "maven:com.google.code.gson:gson:2.11.0",
            _ => "nuget:Newtonsoft.Json ou nuget:Newtonsoft.Json@13.0.3",
        };
        return Err(format!(
            "« {origine}:{nom} » n'est pas un nom de bibliothèque\n   = aide : écrivez {exemple}"
        ));
    }
    Ok(())
}

/// Le nom sans sa version, pour reconnaître une bibliothèque déjà notée.
fn sans_version(demande: &str) -> &str {
    let debut = demande.find(':').map_or(0, |i| i + 1);
    match demande.starts_with("maven:") {
        // « maven:groupe:nom », que suit parfois une version.
        true => demande
            .match_indices(':')
            .nth(2)
            .map_or(demande, |(place, _)| &demande[..place]),
        // « @equipe/nom » commence par un « @ ».
        false => match demande[debut..].rfind('@') {
            Some(place) if place > 0 => &demande[..debut + place],
            _ => demande,
        },
    }
}

fn liste(racine: &Path) -> Result<BTreeSet<String>, String> {
    match fs::read_to_string(racine.join(DEPENDANCES_LANGAGES)) {
        Ok(texte) => {
            let lignes = texte.lines().map(str::trim);
            Ok(lignes
                .filter(|l| !l.is_empty() && !l.starts_with('#'))
                .map(String::from)
                .collect())
        }
        Err(e) if e.kind() == io::ErrorKind::NotFound => Ok(BTreeSet::new()),
        Err(e) => Err(format!(
            "impossible de lire « {DEPENDANCES_LANGAGES} » ({e})"
        )),
    }
}

fn noter(racine: &Path, demandes: &BTreeSet<String>) -> Result<(), String> {
    let fichier = racine.join(DEPENDANCES_LANGAGES);
    let texte: String = demandes.iter().map(|d| format!("{d}\n")).collect();
    let fait = match demandes.is_empty() {
        true if !fichier.exists() => Ok(()),
        true => fs::remove_file(&fichier),
        false => fs::write(&fichier, texte),
    };
    fait.map_err(|e| format!("impossible d'écrire « {DEPENDANCES_LANGAGES} » ({e})"))
}

/// Installe ces bibliothèques et les note ; toutes celles de la liste si
/// `demandes` est vide. Faux si rien n'était à installer.
pub fn installer(racine: &Path, demandes: &[&str]) -> Result<bool, String> {
    let mut notees = liste(racine)?;
    let toutes: Vec<String> = match demandes {
        [] => notees.iter().cloned().collect(),
        _ => demandes.iter().map(|d| d.to_string()).collect(),
    };
    for texte in &toutes {
        let Some((origine, nom)) = demande(texte) else {
            return Err(format!(
                "« {texte} » n'est pas une bibliothèque d'un autre langage\n   = aide : écrivez npm:, composer:, gem:, maven: ou nuget: devant son nom"
            ));
        };
        verifier(origine, nom)?;
        let posee = match origine {
            "npm" => npm(racine, nom)?,
            "composer" => composer(racine, nom)?,
            "gem" => gem(racine, nom)?,
            "maven" => maven(racine, nom)?,
            _ => nuget(racine, nom)?,
        };
        let posee = format!("{origine}:{posee}");
        notees.retain(|n| sans_version(n) != sans_version(&posee));
        notees.insert(posee.clone());
        noter(racine, &notees)?;
        dire!("Bibliothèque installée : {posee}");
    }
    Ok(!toutes.is_empty())
}

/// Retire ces bibliothèques de la liste et du projet.
pub fn retirer(racine: &Path, demandes: &[&str]) -> Result<(), String> {
    let mut notees = liste(racine)?;
    for texte in demandes {
        let connue = notees
            .iter()
            .find(|n| sans_version(n) == sans_version(texte));
        let Some(connue) = connue.cloned() else {
            return Err(format!(
                "« {texte} » n'est pas dans « {DEPENDANCES_LANGAGES} »"
            ));
        };
        let (origine, nom) = demande(&connue).unwrap_or(("", &connue));
        let seul = sans_version(&connue)
            .split_once(':')
            .map_or(nom, |(_, n)| n);
        match origine {
            "npm" => lancer(racine, "npm", &["uninstall", seul])?,
            "composer" => lancer(racine, "composer", &["remove", "--no-interaction", seul])?,
            "gem" => {
                let dossier = racine.join("bibliotheques/ruby");
                let dossier = dossier.to_string_lossy();
                let options = ["uninstall", seul, "--all", "--executables", "--install-dir"];
                lancer(racine, "gem", &[&options[..], &[&dossier]].concat())?;
            }
            "maven" => effacer(&fichier_maven(racine, nom))?,
            _ => {
                // Les autres bibliothèques peuvent partager les mêmes fichiers.
                effacer(
                    &racine
                        .join("bibliotheques/csharp")
                        .join(format!("{seul}.dll")),
                )?;
            }
        }
        notees.remove(&connue);
        noter(racine, &notees)?;
        dire!("Bibliothèque retirée : {connue}");
    }
    Ok(())
}

/// Montre les bibliothèques notées ; faux s'il n'y en a pas.
pub fn lister(racine: &Path) -> Result<bool, String> {
    let notees = liste(racine)?;
    for demande in &notees {
        dire!("{demande}");
    }
    Ok(!notees.is_empty())
}

fn effacer(fichier: &Path) -> Result<(), String> {
    match fs::remove_file(fichier) {
        Err(e) if e.kind() != io::ErrorKind::NotFound => Err(format!(
            "impossible d'effacer « {} » ({e})",
            fichier.display()
        )),
        _ => Ok(()),
    }
}

fn outil(nom: &str) -> Command {
    // Sous Windows, npm, composer et gem sont des fichiers de commandes.
    let essai = |fin: &str| {
        let chemins = std::env::var_os("PATH")?;
        let nom = format!("{nom}{fin}");
        std::env::split_paths(&chemins)
            .map(|d| d.join(&nom))
            .find(|f| f.is_file())
    };
    let trouve = match cfg!(windows) {
        true => [".exe", ".cmd", ".bat"].into_iter().find_map(essai),
        false => None,
    };
    Command::new(trouve.unwrap_or_else(|| nom.into()))
}

fn lancer(racine: &Path, nom: &str, arguments: &[&str]) -> Result<(), String> {
    let fait = outil(nom).args(arguments).current_dir(racine).status();
    match fait {
        Ok(statut) if statut.success() => Ok(()),
        Ok(_) => Err(format!("{nom} a échoué, le détail est affiché plus haut")),
        Err(e) if e.kind() == io::ErrorKind::NotFound => {
            let adresse = match nom {
                "npm" => "Node.js, qui le contient, depuis https://nodejs.org",
                "composer" => "Composer depuis https://getcomposer.org",
                "gem" => "Ruby, qui le contient, depuis https://www.ruby-lang.org",
                _ => "ce programme",
            };
            Err(format!(
                "{nom} est introuvable sur cet ordinateur\n   = aide : installez {adresse}"
            ))
        }
        Err(e) => Err(format!("impossible de lancer {nom} ({e})")),
    }
}

fn npm(racine: &Path, nom: &str) -> Result<String, String> {
    // Sans fiche, npm remonterait jusqu'à un dossier parent qui en a une.
    let fiche = racine.join("package.json");
    if !fiche.exists() {
        fs::write(&fiche, "{\n  \"private\": true\n}\n")
            .map_err(|e| format!("impossible d'écrire « package.json » ({e})"))?;
    }
    lancer(racine, "npm", &["install", "--no-fund", "--no-audit", nom])?;
    Ok(nom.into())
}

fn composer(racine: &Path, nom: &str) -> Result<String, String> {
    let nom = nom.replacen('@', ":", 1);
    lancer(racine, "composer", &["require", "--no-interaction", &nom])?;
    Ok(nom.replacen(':', "@", 1))
}

fn gem(racine: &Path, nom: &str) -> Result<String, String> {
    let dossier = racine.join("bibliotheques/ruby");
    let dossier = dossier.to_string_lossy();
    let (seul, version) = nom.split_once('@').unwrap_or((nom, ""));
    let mut arguments = vec!["install", seul, "--no-document", "--install-dir", &dossier];
    if !version.is_empty() {
        arguments.extend(["--version", version]);
    }
    lancer(racine, "gem", &arguments)?;
    Ok(nom.into())
}

/// Télécharge un fichier avec curl, présent sur les trois systèmes.
fn telecharger(adresse: &str, fichier: &Path) -> Result<(), String> {
    if let Some(dossier) = fichier.parent() {
        fs::create_dir_all(dossier)
            .map_err(|e| format!("impossible de créer « {} » ({e})", dossier.display()))?;
    }
    let partiel = fichier.with_extension("partiel");
    let fait = Command::new("curl")
        .args(["--fail", "--silent", "--show-error", "--location"])
        .args(["--proto", "=https", "--proto-redir", "=https"])
        .args(["--max-time", "300", "--output"])
        .arg(&partiel)
        .arg(adresse)
        .status();
    let fini = fait.is_ok_and(|s| s.success()) && fs::rename(&partiel, fichier).is_ok();
    if !fini {
        let _ = fs::remove_file(&partiel);
        return Err(format!(
            "impossible de télécharger {adresse}\n   = aide : vérifiez le nom, la version et la connexion"
        ));
    }
    Ok(())
}

fn fichier_maven(racine: &Path, nom: &str) -> PathBuf {
    let morceaux: Vec<&str> = nom.split(':').collect();
    let fichier = format!("{}-{}.jar", morceaux[1], morceaux[2]);
    racine.join("bibliotheques/java").join(fichier)
}

/// L'archive seule : ce dont elle a besoin s'installe de la même façon.
fn maven(racine: &Path, nom: &str) -> Result<String, String> {
    let morceaux: Vec<&str> = nom.split(':').collect();
    let (groupe, module, version) = (morceaux[0].replace('.', "/"), morceaux[1], morceaux[2]);
    let adresse = format!(
        "https://repo1.maven.org/maven2/{groupe}/{module}/{version}/{module}-{version}.jar"
    );
    telecharger(&adresse, &fichier_maven(racine, nom))?;
    Ok(nom.into())
}

/// PowerShell ouvre l'archive de NuGet et en sort les fichiers de la cible la
/// plus portable.
const EXTRAIRE: &str = r"$ErrorActionPreference = 'Stop'
Add-Type -AssemblyName System.IO.Compression.FileSystem
$archive = [IO.Compression.ZipFile]::OpenRead($env:FERON_ARCHIVE)
try {
  $fichiers = @($archive.Entries | Where-Object { $_.FullName -match '^lib/([^/]+)/[^/]+\.dll$' })
  $cibles = @($fichiers | ForEach-Object { $_.FullName.Split('/')[1] } | Select-Object -Unique)
  $ordre = 'netstandard2.0', 'netstandard1.6', 'netstandard1.3', 'netstandard1.0', 'net48', 'net472', 'net462', 'net461', 'net46', 'net45', 'net40'
  if ($PSVersionTable.PSVersion.Major -ge 6) { $ordre = @('net8.0', 'net6.0', 'netstandard2.1') + $ordre }
  $cible = $ordre | Where-Object { $cibles -contains $_ } | Select-Object -First 1
  if (-not $cible) { throw 'aucun fichier pour cette version de .NET' }
  foreach ($f in $fichiers) {
    if ($f.FullName.Split('/')[1] -eq $cible) {
      [IO.Compression.ZipFileExtensions]::ExtractToFile($f, (Join-Path $env:FERON_DOSSIER $f.Name), $true)
    }
  }
} finally { $archive.Dispose() }";

fn nuget(racine: &Path, nom: &str) -> Result<String, String> {
    let dossier = racine.join("bibliotheques/csharp");
    let (seul, version) = nom.split_once('@').unwrap_or((nom, ""));
    let bas = seul.to_lowercase();
    let version = match version {
        "" => derniere_nuget(&dossier, &bas)?,
        version => version.to_lowercase(),
    };
    let archive = dossier.join(format!("{bas}.{version}.nupkg"));
    let adresse =
        format!("https://api.nuget.org/v3-flatcontainer/{bas}/{version}/{bas}.{version}.nupkg");
    telecharger(&adresse, &archive)?;
    let programmes: &[&str] = match cfg!(windows) {
        true => &["pwsh", "powershell"],
        false => &["pwsh"],
    };
    let sorti = programmes.iter().find_map(|programme| {
        let mut commande = Command::new(programme);
        commande.args([
            "-NoLogo",
            "-NoProfile",
            "-NonInteractive",
            "-Command",
            EXTRAIRE,
        ]);
        commande.env("FERON_ARCHIVE", &archive);
        commande.env("FERON_DOSSIER", &dossier);
        commande.status().ok()
    });
    let _ = fs::remove_file(&archive);
    match sorti {
        Some(statut) if statut.success() => Ok(format!("{seul}@{version}")),
        Some(_) => Err(format!("{seul} n'a pas pu être ouvert, le détail est plus haut")),
        None => Err("PowerShell est introuvable sur cet ordinateur\n   = aide : installez-le depuis https://github.com/PowerShell/PowerShell".into()),
    }
}

/// La dernière version stable, lue dans la liste que NuGet publie.
fn derniere_nuget(dossier: &Path, nom: &str) -> Result<String, String> {
    let fichier = dossier.join(format!("{nom}.versions"));
    let adresse = format!("https://api.nuget.org/v3-flatcontainer/{nom}/index.json");
    telecharger(&adresse, &fichier)?;
    let texte = fs::read_to_string(&fichier).unwrap_or_default();
    let _ = fs::remove_file(&fichier);
    let stable = |v: &&str| {
        v.starts_with(|c: char| c.is_ascii_digit())
            && v.chars().all(|c| c.is_ascii_digit() || c == '.')
    };
    let derniere = texte.split('"').rfind(stable);
    derniere
        .map(String::from)
        .ok_or_else(|| format!("{nom} n'a pas de version stable sur NuGet"))
}

#[cfg(test)]
mod tests {
    use super::{demande, sans_version, verifier};

    #[test]
    fn noms_acceptes_et_refuses() {
        for bon in [
            "npm:lodash",
            "npm:@equipe/nom@^4.1",
            "composer:nesbot/carbon",
            "gem:nokogiri@1.16",
            "maven:com.google.code.gson:gson:2.11.0",
            "nuget:Newtonsoft.Json@13.0.3",
        ] {
            let (origine, nom) = demande(bon).unwrap();
            assert_eq!(verifier(origine, nom), Ok(()), "{bon}");
        }
        for mauvais in [
            "npm:",
            "npm:--global",
            "npm:a b",
            "npm:a&calc",
            "npm:../ailleurs",
            "npm:git:x",
            "composer:seul",
            "maven:gson",
            "maven:a:b:",
            "maven:a:../b:1",
            "gem:x;y",
        ] {
            let (origine, nom) = demande(mauvais).unwrap();
            assert!(verifier(origine, nom).is_err(), "{mauvais}");
        }
        assert_eq!(demande("flask"), None);
        assert_eq!(demande("https://exemple.fr/x"), None);
    }

    #[test]
    fn versions_ignorees_pour_comparer() {
        for (avec, sans) in [
            ("npm:lodash@4", "npm:lodash"),
            ("npm:@a/b@4", "npm:@a/b"),
            ("npm:@a/b", "npm:@a/b"),
            ("maven:g:m:1.0", "maven:g:m"),
            ("gem:x", "gem:x"),
        ] {
            assert_eq!(sans_version(avec), sans);
        }
    }
}
