//! Commandes d'un projet : `nouveau`, `python`, et celles qui gèrent ses
//! bibliothèques Python, dont `installer`.

use crate::bibliotheques_langages as langages;
use crate::paquets;
use crate::python::{self, Python};
use feron::bibliotheques;
use feron::commande::{signaler, ECHEC, SUCCES, USAGE};
use feron::monde::LISTE_DES_PAQUETS;
use std::fs;
use std::io;
use std::path::{Path, PathBuf};

/// Écrit une ligne ; une sortie fermée n'arrête pas la commande.
macro_rules! dire {
    ($($texte:tt)*) => {{
        use std::io::Write;
        let _ = writeln!(io::stdout(), $($texte)*);
    }};
}

/// Liste des bibliothèques du projet, au format que `pip` sait lire.
const DEPENDANCES: &str = "dependances.txt";
/// Liste des bibliothèques écrites pour d'autres langages.
pub const DEPENDANCES_LANGAGES: &str = "langages.txt";
const ENVIRONNEMENT: &str = ".venv";

const PRINCIPAL: &str = r#"fonction saluer(nom: texte):
    retourner f"Bonjour, {nom} !"


afficher(saluer("tout le monde"))
"#;

/// Crée le dossier d'un nouveau projet.
pub fn nouveau(nom: &str) -> i32 {
    let dossier = Path::new(nom);
    let occupe = match fs::read_dir(dossier) {
        Ok(mut contenu) => contenu.next().is_some(),
        Err(e) => e.kind() != io::ErrorKind::NotFound,
    };
    if occupe {
        return signaler(&format!(
            "Erreur de fichier : « {nom} » existe déjà\n   = aide : choisissez un autre nom"
        ));
    }
    let titre = dossier
        .file_name()
        .map_or(nom.into(), |n| n.to_string_lossy().into_owned());
    let presentation = format!(
        "# {titre}\n\nProjet écrit en Feron.\n\n```\nferon installer\nferon principal.fe\n```\n"
    );
    let ecrire = || -> io::Result<()> {
        fs::create_dir_all(dossier)?;
        fs::write(dossier.join("principal.fe"), PRINCIPAL)?;
        fs::write(dossier.join(DEPENDANCES), "")?;
        fs::write(dossier.join("LISEZMOI.md"), presentation)?;
        fs::write(
            dossier.join(".gitignore"),
            ".venv/\n__pycache__/\nnode_modules/\nvendor/\nbibliotheques/\n",
        )
    };
    if let Err(cause) = ecrire() {
        return signaler(&format!(
            "Erreur de fichier : impossible de créer « {nom} » ({cause})"
        ));
    }
    dire!("Projet « {titre} » créé. Pour l'exécuter :");
    dire!("  cd {}", entre_guillemets(nom));
    dire!("  feron principal.fe");
    SUCCES
}

fn entre_guillemets(nom: &str) -> String {
    if nom.contains(' ') {
        format!("\"{nom}\"")
    } else {
        nom.into()
    }
}

/// Installe des bibliothèques Python dans le projet et les note.
pub fn installer(paquets: &[&str]) -> i32 {
    if let Err(code) = sans_option(paquets, "installer") {
        return code;
    }
    rendre(installer_dans(&racine_du_projet(), paquets, false))
}

/// Prend la dernière version de ces bibliothèques, ou de toutes.
pub fn actualiser(paquets: &[&str]) -> i32 {
    if let Err(code) = sans_option(paquets, "actualiser") {
        return code;
    }
    rendre(installer_dans(&racine_du_projet(), paquets, true))
}

/// Retire des bibliothèques du projet et de sa liste.
pub fn desinstaller(paquets: &[&str]) -> i32 {
    if let Err(code) = sans_option(paquets, "désinstaller") {
        return code;
    }
    if paquets.is_empty() {
        signaler("quelle bibliothèque retirer ?\n   = aide : feron désinstaller flask");
        return USAGE;
    }
    rendre(desinstaller_de(&racine_du_projet(), paquets))
}

/// Montre les bibliothèques notées dans le projet, puis les autres.
pub fn lister() -> i32 {
    rendre(lister_dans(&racine_du_projet()))
}

/// Transmet tout à pip, dans l'environnement du projet, et rend son code.
pub fn pip(arguments: &[&str]) -> i32 {
    let executable = match preparer_python(&racine_du_projet()) {
        Ok(executable) => executable,
        Err(message) => return signaler(&message),
    };
    let mut pip = std::process::Command::new(executable);
    pip.args(["-m", "pip"]).args(arguments);
    match pip.status() {
        Ok(statut) => statut.code().unwrap_or(ECHEC),
        Err(_) => signaler("Erreur de Python : pip n'a pas pu être lancé"),
    }
}

fn rendre(resultat: Result<(), String>) -> i32 {
    match resultat {
        Ok(()) => SUCCES,
        Err(message) => signaler(&message),
    }
}

fn sans_option(paquets: &[&str], commande: &str) -> Result<(), i32> {
    let Some(option) = paquets.iter().find(|p| p.starts_with('-')) else {
        return Ok(());
    };
    signaler(&format!(
        "« {option} » n'est pas un nom de bibliothèque\n   = aide : feron {commande} flask requests"
    ));
    Err(USAGE)
}

/// Le dossier en cours, ou le dossier parent qui contient déjà le projet.
pub fn racine_du_projet() -> PathBuf {
    let ici = std::env::current_dir().unwrap_or_else(|_| ".".into());
    let projet = ici.ancestors().find(|d| {
        d.join(DEPENDANCES).is_file()
            || d.join(LISTE_DES_PAQUETS).is_file()
            || d.join(DEPENDANCES_LANGAGES).is_file()
            || d.join(ENVIRONNEMENT).is_dir()
    });
    projet.unwrap_or(&ici).to_path_buf()
}

/// La liste des bibliothèques du projet, vide s'il n'en a pas.
fn lire_la_liste(racine: &Path) -> Result<String, String> {
    match fs::read_to_string(racine.join(DEPENDANCES)) {
        Ok(texte) => Ok(texte),
        Err(e) if e.kind() == io::ErrorKind::NotFound => Ok(String::new()),
        Err(e) => Err(format!(
            "Erreur de fichier : impossible de lire « {DEPENDANCES} » ({e})"
        )),
    }
}

fn liste_non_ecrite(e: io::Error) -> String {
    format!("Erreur de fichier : impossible d'écrire dans « {DEPENDANCES} » ({e})")
}

/// Le Python du projet, s'il a déjà été créé.
fn python_du_projet(racine: &Path) -> Option<PathBuf> {
    let executable = python::dans_environnement(&racine.join(ENVIRONNEMENT));
    executable.is_file().then_some(executable)
}

fn desinstaller_de(racine: &Path, paquets: &[&str]) -> Result<(), String> {
    let (autres, python) = separer(paquets);
    if !autres.is_empty() {
        langages::retirer(racine, &autres)?;
        if python.is_empty() {
            return Ok(());
        }
    }
    let paquets = python.as_slice();
    let connus = lire_la_liste(racine)?;
    let Some(executable) = python_du_projet(racine) else {
        return Err("ce projet n'a aucune bibliothèque installée".into());
    };
    let presentes = installees(&executable)?;
    for paquet in paquets {
        let nom = nom_seul(paquet);
        let notee = connus.lines().any(|l| nom_seul(l) == nom);
        if !notee && !presentes.iter().any(|(n, _)| normaliser(n) == nom) {
            return Err(format!(
                "« {paquet} » n'est pas dans ce projet\n   = aide : feron lister montre ses bibliothèques"
            ));
        }
    }
    let mut pip = std::process::Command::new(&executable);
    pip.args(["-m", "pip", "--disable-pip-version-check"]);
    pip.args(["uninstall", "--yes"]).args(paquets);
    if !pip.status().is_ok_and(|s| s.success()) {
        return Err(
            "Erreur de Python : la bibliothèque n'a pas pu être retirée, le détail est affiché plus haut"
                .into(),
        );
    }
    if connus.is_empty() {
        return Ok(());
    }
    let mut gardees = String::new();
    for ligne in connus.lines() {
        let nom = nom_seul(ligne);
        if nom.is_empty() || !paquets.iter().any(|p| nom_seul(p) == nom) {
            gardees.push_str(ligne);
            gardees.push('\n');
        }
    }
    fs::write(racine.join(DEPENDANCES), gardees).map_err(liste_non_ecrite)
}

/// Nom et version de chaque bibliothèque installée.
fn installees(executable: &Path) -> Result<Vec<(String, String)>, String> {
    let echec = || String::from("Erreur de Python : la liste des bibliothèques est illisible");
    let mut pip = std::process::Command::new(executable);
    pip.args(["-m", "pip", "--disable-pip-version-check"]);
    let sortie = pip.args(["list", "--format=freeze"]).output();
    let sortie = sortie.map_err(|_| echec())?;
    if !sortie.status.success() {
        return Err(echec());
    }
    let texte = String::from_utf8_lossy(&sortie.stdout);
    let paires = texte.lines().filter_map(|l| l.trim().split_once("=="));
    Ok(paires.map(|(n, v)| (n.into(), v.into())).collect())
}

fn lister_dans(racine: &Path) -> Result<(), String> {
    let autres = langages::lister(racine)?;
    let connus = lire_la_liste(racine)?;
    let presentes = match python_du_projet(racine) {
        Some(executable) => installees(&executable)?,
        None => Vec::new(),
    };
    let voulues: Vec<String> = connus
        .lines()
        .map(nom_seul)
        .filter(|n| !n.is_empty())
        .collect();
    let mut vide = !autres;
    for nom in &voulues {
        vide = false;
        match presentes.iter().find(|(n, _)| normaliser(n) == *nom) {
            Some((n, version)) => dire!("{n} {version}"),
            None => dire!("{nom} : pas encore installé, lancez feron installer"),
        }
    }
    let autres: Vec<String> = presentes
        .iter()
        .filter(|(n, _)| normaliser(n) != "pip" && !voulues.contains(&normaliser(n)))
        .map(|(n, version)| format!("{n} {version}"))
        .collect();
    if !autres.is_empty() {
        dire!("Aussi installées : {}", autres.join(", "));
    } else if vide {
        dire!("Aucune bibliothèque dans ce projet.");
        dire!("Exemple : feron installer flask requests");
    }
    Ok(())
}

/// Le Python du projet, créé s'il manque.
fn preparer_python(racine: &Path) -> Result<PathBuf, String> {
    let environnement = racine.join(ENVIRONNEMENT);
    let executable = python::dans_environnement(&environnement);
    // Une création interrompue laisse un environnement sans pip.
    let pret = executable.is_file()
        && python::exact(executable.clone())
            .demander("import pip; print(1)")
            .is_some();
    if !pret {
        let base = base()?;
        dire!("Création de l'environnement du projet dans {ENVIRONNEMENT}, une minute environ...");
        let statut = base
            .commande()
            .args(["-m", "venv"])
            .arg(&environnement)
            .status();
        if !statut.is_ok_and(|s| s.success()) {
            return Err(
                "Erreur de Python : l'environnement du projet n'a pas pu être créé\n   = aide : sous Debian et Ubuntu, installez d'abord le paquet python3-venv"
                    .into(),
            );
        }
    }
    Ok(executable)
}

/// Les bibliothèques des autres langages, comme `npm:lodash`, et celles de
/// Python.
fn separer<'a>(paquets: &[&'a str]) -> (Vec<&'a str>, Vec<&'a str>) {
    paquets.iter().partition(|p| langages::demande(p).is_some())
}

fn installer_dans(racine: &Path, paquets: &[&str], dernieres: bool) -> Result<(), String> {
    let (autres, python) = separer(paquets);
    if !autres.is_empty() {
        langages::installer(racine, &autres)?;
        if python.is_empty() {
            return Ok(());
        }
    }
    let paquets = python.as_slice();
    let liste = racine.join(DEPENDANCES);
    let connus = lire_la_liste(racine)?;
    let mut installes = paquets.is_empty() && paquets::installer_la_liste(racine)?;
    if paquets.is_empty() {
        installes |= langages::installer(racine, &[])?;
    }
    if paquets.is_empty() && connus.trim().is_empty() {
        if installes {
            return Ok(());
        }
        dire!("Aucune bibliothèque à installer.");
        dire!("Exemple : feron installer flask requests");
        return Ok(());
    }
    let executable = preparer_python(racine)?;
    let mut pip = std::process::Command::new(&executable);
    pip.args(["-m", "pip", "install", "--disable-pip-version-check"]);
    if dernieres {
        pip.arg("--upgrade");
    }
    if paquets.is_empty() {
        pip.arg("-r").arg(&liste);
    } else {
        pip.args(paquets);
    }
    if !pip.status().is_ok_and(|s| s.success()) {
        let mut message = String::from(
            "Erreur de Python : l'installation a échoué, le détail est affiché plus haut",
        );
        // « PIL » est le nom à importer ; celui à installer est « pillow ».
        for paquet in paquets {
            let nom = bibliotheques::a_installer(paquet);
            if nom != *paquet {
                message += &format!("\n   = aide : pour importer {paquet}, feron installer {nom}");
            }
        }
        return Err(message);
    }
    for paquet in paquets {
        if let Some(module) = bibliotheques::a_importer(&nom_seul(paquet)) {
            dire!("Dans un programme, {paquet} s'écrit : importer {module}");
        }
    }
    let connus = if dernieres {
        suivre(&connus, paquets, &installees(&executable)?)
    } else {
        connus
    };
    noter(&liste, connus, paquets).map_err(liste_non_ecrite)
}

fn base() -> Result<Python, String> {
    python::choisi()
        .or_else(python::installe)
        .ok_or_else(sans_python)
}

fn sans_python() -> String {
    format!(
        "Erreur de Python : Python est introuvable\n   = aide : installez Python {} ou plus récent depuis https://www.python.org/downloads/",
        python::VERSION_MINIMALE
    )
}

/// La liste, où une version qui empêcherait de garder celle qui vient d'être
/// installée par son nom est remplacée : le projet partagé reviendrait sinon à
/// l'ancienne.
fn suivre(connus: &str, paquets: &[&str], presentes: &[(String, String)]) -> String {
    let mut lignes = Vec::new();
    for ligne in connus.lines() {
        let nom = nom_seul(ligne);
        let demandee = !nom.is_empty() && paquets.iter().any(|p| normaliser(p) == nom);
        let version = presentes.iter().find(|(n, _)| normaliser(n) == nom);
        // Une condition ou une remarque peut suivre : « ; sys_platform ... ».
        let fin = ligne.find([';', '#']).unwrap_or(ligne.len());
        let (voulue, suite) = ligne.split_at(fin);
        let bloque = ["==", "~=", "<"].iter().any(|signe| voulue.contains(signe));
        lignes.push(match version {
            Some((_, version)) if demandee && bloque => {
                let debut = voulue.split(['=', '~', '<', '>', '!']).next().unwrap_or("");
                format!("{}=={version} {suite}", debut.trim())
                    .trim()
                    .to_string()
            }
            _ => ligne.to_string(),
        });
    }
    lignes.join("\n")
}

/// Ajoute à la liste les bibliothèques qui n'y sont pas ; une version précisée
/// remplace l'ancienne.
fn noter(liste: &Path, connus: String, paquets: &[&str]) -> io::Result<()> {
    if paquets.is_empty() {
        return Ok(());
    }
    let mut lignes: Vec<&str> = connus.lines().collect();
    for paquet in paquets {
        match lignes.iter_mut().find(|l| nom_seul(l) == nom_seul(paquet)) {
            Some(ligne) if nom_seul(paquet) != normaliser(paquet) => *ligne = paquet,
            Some(_) => {}
            None => lignes.push(paquet),
        }
    }
    fs::write(liste, lignes.join("\n") + "\n")
}

/// Nom d'une bibliothèque, sans la version ni les options qui le suivent.
fn nom_seul(ligne: &str) -> String {
    let fin = ligne
        .find(|c: char| !(c.is_alphanumeric() || "-_.".contains(c)))
        .unwrap_or(ligne.len());
    normaliser(&ligne[..fin])
}

fn normaliser(nom: &str) -> String {
    nom.trim().to_lowercase().replace(['_', '.'], "-")
}

/// Dit quel Python sera employé et s'il sait charger le pont.
pub fn diagnostic() -> i32 {
    let ici = std::env::current_dir().unwrap_or_else(|_| ".".into());
    let Some(p) = python::trouver(&ici) else {
        dire!("Python : introuvable");
        dire!("Feron exécute vos programmes, sans les bibliothèques Python.");
        return signaler(&sans_python());
    };
    dire!("Python : {}", p.executable.display());
    dire!("Origine : {}", p.origine);
    match p.demander("import platform; print(platform.python_version(), platform.machine())") {
        Some(version) => dire!("Version : {version}"),
        None => return signaler("Erreur de Python : ce programme ne répond pas"),
    }
    let Some(pont) = python::pont() else {
        return signaler(&sans_pont());
    };
    dire!("Pont : {}", pont.display());
    let essai = python::preparer(&p, &pont, &["-c", ""]).status();
    if !essai.is_ok_and(|s| s.success()) {
        return ECHEC;
    }
    dire!("Tout est prêt : les bibliothèques Python peuvent être importées.");
    SUCCES
}

/// `feron diagnostic` : examine l'installation, sans rien changer.
pub fn installation() -> i32 {
    let mut fautes = 0;
    let mut noter = |bien: Option<bool>, texte: String| {
        let signe = match bien {
            Some(true) => "bon   ",
            None => "note  ",
            Some(false) => {
                fautes += 1;
                "FAUTE "
            }
        };
        dire!("{signe} {}", texte.replace('\n', "\n       "));
    };
    noter(
        Some(true),
        format!(
            "Feron {} pour {} ({})",
            env!("CARGO_PKG_VERSION"),
            std::env::consts::OS,
            std::env::consts::ARCH
        ),
    );
    let ici = std::env::current_exe().and_then(|e| e.canonicalize());
    match &ici {
        Ok(chemin) => noter(
            Some(true),
            format!("commande : {}", python::ordinaire(chemin.clone()).display()),
        ),
        Err(cause) => noter(
            None,
            format!("emplacement de la commande inconnu ({cause})"),
        ),
    }

    // La première commande « feron » du PATH est celle que lance un terminal.
    let nom = if cfg!(windows) { "feron.exe" } else { "feron" };
    let path = std::env::var_os("PATH").unwrap_or_default();
    let mut trouvees: Vec<PathBuf> = std::env::split_paths(&path)
        .filter_map(|d| d.join(nom).canonicalize().ok())
        .collect();
    trouvees.dedup();
    match (trouvees.first(), &ici) {
        (None, _) => noter(
            None,
            "« feron » n'est pas dans la variable PATH : il faut écrire son chemin complet".into(),
        ),
        (Some(premiere), Ok(ici)) if premiere != ici => noter(
            None,
            format!(
                "un terminal lancera une autre installation : {}",
                python::ordinaire(premiere.clone()).display()
            ),
        ),
        _ => noter(
            Some(true),
            "« feron » est accessible depuis un terminal".into(),
        ),
    }

    // Un petit programme prouve que l'interpréteur fonctionne ici.
    let mut sortie = Vec::new();
    let essai = "importer maths\nafficher(\"é\", maths.racine(16), somme([n * n pour n dans intervalle(10)]))";
    let juste = feron::executer(essai, &mut sortie).is_ok()
        && String::from_utf8_lossy(&sortie).trim() == "é 4.0 285";
    noter(
        Some(juste),
        "un programme d'essai s'exécute correctement".into(),
    );

    match python::trouver(Path::new(".")) {
        None => noter(
            None,
            "Python est absent : tout fonctionne, sauf les bibliothèques Python".into(),
        ),
        Some(p) => match p.demander("import platform; print(platform.python_version())") {
            None => noter(
                Some(false),
                format!(
                    "ce Python ne répond pas : {} ({})",
                    p.executable.display(),
                    p.origine
                ),
            ),
            Some(version) => {
                noter(
                    Some(true),
                    format!(
                        "Python {version}, {} : {}",
                        p.origine,
                        p.executable.display()
                    ),
                );
                match python::pont() {
                    None => noter(Some(false), sans_pont()),
                    Some(pont) => {
                        let essai = python::preparer(&p, &pont, &["-c", "importer json"]).output();
                        match essai {
                            Ok(s) if s.status.success() => {
                                noter(
                                    Some(true),
                                    "le pont se charge : les bibliothèques Python s'importent"
                                        .into(),
                                );
                                if manque_visual_cpp(&pont) {
                                    noter(
                                        None,
                                        "« msvcp140_1.dll » est absente : TensorFlow et quelques autres ne se chargeront pas\ninstallez Microsoft Visual C++ Redistributable, ou Feron avec son installateur, qui la fournit".into(),
                                    );
                                }
                            }
                            Ok(s) => noter(
                                Some(false),
                                format!(
                                    "le pont ne se charge pas\n{}",
                                    String::from_utf8_lossy(&s.stderr).trim()
                                ),
                            ),
                            Err(cause) => {
                                noter(Some(false), format!("Python ne se lance pas ({cause})"))
                            }
                        }
                    }
                }
            }
        },
    }

    let racine = racine_du_projet();
    if racine.join(DEPENDANCES).is_file() || racine.join(LISTE_DES_PAQUETS).is_file() {
        noter(Some(true), format!("projet : {}", racine.display()));
        let attendues = fs::read_to_string(racine.join(DEPENDANCES)).unwrap_or_default();
        let demandees = attendues
            .lines()
            .any(|l| !l.trim().is_empty() && !l.trim_start().starts_with('#'));
        if demandees && !racine.join(ENVIRONNEMENT).is_dir() {
            noter(
                None,
                "des bibliothèques sont à installer : tapez « feron installer »".into(),
            );
        }
    }
    dire!();
    match fautes {
        0 => {
            dire!("Aucune faute trouvée.");
            SUCCES
        }
        1 => signaler("1 faute à corriger."),
        n => signaler(&format!("{n} fautes à corriger.")),
    }
}

/// Vrai si le composant de Microsoft que demandent certaines bibliothèques n'est
/// ni à côté du pont, où l'installateur le place, ni dans Windows.
fn manque_visual_cpp(pont: &Path) -> bool {
    let systeme = std::env::var_os("SystemRoot").map(|r| Path::new(&r).join("System32"));
    cfg!(windows)
        && ![pont.parent().map(Path::to_path_buf), systeme]
            .iter()
            .flatten()
            .any(|d| d.join("msvcp140_1.dll").is_file())
}

pub fn sans_pont() -> String {
    let nom = if cfg!(windows) {
        "_feron.pyd"
    } else {
        "_feron.abi3.so"
    };
    format!(
        "Erreur de Python : le fichier « {nom} » manque\n   = aide : placez-le dans le même dossier que la commande feron"
    )
}

#[cfg(test)]
mod tests {
    use super::{nom_seul, suivre};

    #[test]
    fn actualiser_suit_la_version_ecrite() {
        let presentes = [
            ("Flask".into(), "3.1".into()),
            ("requests".into(), "2.9".into()),
        ];
        for (ligne, attendue) in [
            ("flask==3.0", "flask==3.1"),
            (
                "flask[async] >=2,<3 ; python_version > '3.8'",
                "flask[async]==3.1 ; python_version > '3.8'",
            ),
            ("flask~=3.0 # essayée", "flask==3.1 # essayée"),
            ("flask>=2", "flask>=2"),
            ("flask", "flask"),
            ("requests==2.0", "requests==2.0"),
            ("# flask==3.0", "# flask==3.0"),
        ] {
            assert_eq!(suivre(ligne, &["Flask"], &presentes), attendue);
        }
    }

    #[test]
    fn nom_des_bibliotheques() {
        for (ligne, nom) in [
            ("flask", "flask"),
            ("Flask==3.1", "flask"),
            ("ruamel.yaml >= 0.18", "ruamel-yaml"),
            ("uvicorn[standard]", "uvicorn"),
            ("# note", ""),
        ] {
            assert_eq!(nom_seul(ligne), nom, "{ligne}");
        }
    }
}
