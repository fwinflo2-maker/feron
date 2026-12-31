//! Le magasin : les thèmes et les extraits publiés sur Open VSX.
//!
//! Une extension de VS Code est une archive. L'IDE en lit les couleurs et les
//! extraits, les écrit à sa façon dans `extension.json`, puis jette l'archive.
//! Aucun de ses programmes n'est gardé ni lancé.

use super::extensions::{placer, Extension, DESCRIPTION};
use super::{nom_de, Ide};
use ecran::theme::{Theme, THEMES};
use ecran::toile::Couleur;
use feron::dialogue::{champ, champ_liste, champ_nombre, champ_texte, comprendre, texte, J};
use feron::valeurs::Valeur;
use std::io::Read;
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::sync::mpsc::{channel, Receiver, TryRecvError};

const SITE: &str = "https://open-vsx.org";
/// Au plus, pour une réponse du site ou un fichier d'une archive.
const TEXTE_MAX: u64 = 8_000_000;
const EXTRAITS_MAX: usize = 2000;

/// Une extension du magasin, et l'archive où la prendre.
#[derive(Clone, PartialEq, Debug)]
pub struct Fiche {
    pub extension: Extension,
    archive: String,
    reprises: usize,
}

enum Reponse {
    Trouvees(Result<Vec<Fiche>, String>),
    /// Le nom du dossier installé.
    Prise(Result<String, String>),
}

/// Ce que montre la partie « Open VSX » du panneau des extensions.
#[derive(Default)]
pub struct Magasin {
    pub mot: String,
    pub fiches: Vec<Fiche>,
    pub message: String,
    /// L'extension en cours d'installation.
    pub prise: Option<String>,
    reponse: Option<Receiver<Reponse>>,
}

impl Magasin {
    pub fn attend(&self) -> bool {
        self.reponse.is_some()
    }
}

/// Un morceau de code à insérer.
#[derive(Clone, PartialEq, Debug)]
pub struct Extrait {
    pub nom: String,
    pub texte: String,
    /// Fins de nom des fichiers où il sert, comme `.html` ; toutes si vide.
    pub fichiers: Vec<String>,
    /// Où va le curseur, en lettres depuis le début.
    pub curseur: usize,
}

// ------------------------------------------------------------- Le réseau

fn curl(adresse: &str) -> Command {
    let mut c = Command::new("curl");
    c.args(["--fail", "--silent", "--show-error", "--location"])
        .args(["--proto", "=https", "--proto-redir", "=https"])
        .args(["--max-time", "60", "--max-filesize", "60000000"])
        .arg(adresse);
    c
}

/// Ce qu'un programme écrit, sans ouvrir de fenêtre.
fn ecoute(mut c: Command) -> Option<String> {
    #[cfg(windows)]
    {
        use std::os::windows::process::CommandExt;
        c.creation_flags(0x0800_0000);
    }
    c.stdin(Stdio::null()).stderr(Stdio::null());
    let mut enfant = c.stdout(Stdio::piped()).spawn().ok()?;
    let mut octets = Vec::new();
    let sortie = enfant.stdout.take()?;
    let lu = sortie.take(TEXTE_MAX + 1).read_to_end(&mut octets).is_ok();
    let court = octets.len() as u64 <= TEXTE_MAX;
    if !court {
        let _ = enfant.kill();
    }
    let bon = enfant.wait().is_ok_and(|s| s.success());
    (lu && court && bon).then(|| String::from_utf8_lossy(&octets).into_owned())
}

fn pour_une_adresse(mot: &str) -> String {
    let mut s = String::new();
    for o in mot.bytes() {
        match o.is_ascii_alphanumeric() || b"-_.".contains(&o) {
            true => s.push(o as char),
            false => s.push_str(&format!("%{o:02X}")),
        }
    }
    s
}

fn chercher(mot: &str) -> Result<Vec<Fiche>, String> {
    let mut fiches: Vec<Fiche> = Vec::new();
    for sorte in ["Themes", "Snippets"] {
        let adresse = format!(
            "{SITE}/api/-/search?category={sorte}&size=20&sortBy={}&query={}",
            if mot.is_empty() {
                "downloadCount"
            } else {
                "relevance"
            },
            pour_une_adresse(mot)
        );
        let recu = ecoute(curl(&adresse))
            .and_then(|t| comprendre(&t))
            .ok_or("Open VSX ne répond pas. Vérifiez la connexion.")?;
        for f in lire_les_fiches(&recu) {
            if fiches.iter().all(|g| g.extension.id != f.extension.id) {
                fiches.push(f);
            }
        }
    }
    fiches.sort_by_key(|f| std::cmp::Reverse(f.reprises));
    Ok(fiches)
}

fn lire_les_fiches(recu: &Valeur) -> Vec<Fiche> {
    let propre = |t: &str| {
        let bon = |c: char| c.is_ascii_alphanumeric() || "-_.".contains(c);
        !t.is_empty() && !t.starts_with('.') && t.chars().all(bon)
    };
    let fiches = champ_liste(recu, "extensions");
    let lire = |f: &Valeur| {
        let (auteur, nom) = (champ_texte(f, "namespace")?, champ_texte(f, "name")?);
        let archive = champ_texte(f, "files.download")?;
        // Ces noms font un dossier, et cette adresse part à un programme.
        if !propre(&auteur) || !propre(&nom) || !archive.starts_with(&format!("{SITE}/")) {
            return None;
        }
        Some(Fiche {
            extension: Extension {
                id: format!("{auteur}.{nom}").to_lowercase(),
                nom: champ_texte(f, "displayName").unwrap_or(nom),
                version: champ_texte(f, "version").unwrap_or_default(),
                description: champ_texte(f, "description").unwrap_or_default(),
                auteur,
                ..Extension::default()
            },
            archive,
            reprises: champ_nombre(f, "downloadCount").unwrap_or(0),
        })
    };
    fiches.iter().filter_map(lire).collect()
}

fn prendre(f: &Fiche, racine: &Path) -> Result<String, String> {
    let e = &f.extension;
    let archive = std::env::temp_dir().join(format!("feron-{}-{}.zip", std::process::id(), e.id));
    let mut c = curl(&f.archive);
    c.arg("--output").arg(&archive);
    let decrit = match ecoute(c) {
        None => Err("Le téléchargement a échoué. Vérifiez la connexion.".to_string()),
        Some(_) => convertir(e, &|chemin| {
            let mut c = Command::new(outil_d_archive());
            c.arg("-xOf").arg(&archive).arg("--").arg(chemin);
            ecoute(c)
        }),
    };
    let _ = std::fs::remove_file(&archive);
    let decrit = decrit?;
    placer(&e.id, racine, |vers| {
        std::fs::write(vers.join(DESCRIPTION), &decrit)
    })?;
    Ok(e.id.clone())
}

/// Le `tar` de Windows ouvre les archives ZIP ; celui de Git, non.
fn outil_d_archive() -> PathBuf {
    let windows = std::env::var_os("SystemRoot").map(PathBuf::from);
    windows
        .map(|w| w.join(r"System32\tar.exe"))
        .filter(|t| t.is_file())
        .unwrap_or_else(|| "tar".into())
}

// ---------------------------------------------------------- La conversion

/// Le chemin d'un fichier de l'archive, écrit depuis un dossier de celle-ci.
fn dans_l_archive(dossier: &str, chemin: &str) -> Option<String> {
    let mut suite: Vec<&str> = dossier.split('/').collect();
    for m in chemin.split(['/', '\\']) {
        match m {
            "" | "." => {}
            // Le dossier `extension` contient tout : on n'en sort pas.
            ".." if suite.len() > 1 => drop(suite.pop()),
            ".." => return None,
            m => suite.push(m),
        }
    }
    Some(suite.join("/"))
}

/// Écrit la description Feron d'une extension de VS Code.
fn convertir(e: &Extension, lire: &dyn Fn(&str) -> Option<String>) -> Result<String, String> {
    let objet = |chemin: &str| comprendre(&sans_commentaires(&lire(chemin)?));
    let paquet = objet("extension/package.json").ok_or("Cette archive ne se lit pas")?;
    let mots = objet("extension/package.nls.json");
    // « %theme.nom% » renvoie au fichier des textes traduits.
    let nommer = |v: &Valeur, cle: &str| {
        let t = champ_texte(v, cle)?;
        match t.strip_prefix('%').and_then(|t| t.strip_suffix('%')) {
            Some(cle) => champ_direct(mots.as_ref()?, cle),
            None => Some(t),
        }
    };
    let mut themes = Vec::new();
    for t in champ_liste(&paquet, "contributes.themes") {
        let Some(chemin) = champ_texte(&t, "path").and_then(|c| dans_l_archive("extension", &c))
        else {
            continue;
        };
        let couleurs = relever_les_couleurs(&chemin, &objet);
        if couleurs.iter().any(|(n, _)| n == "surface") {
            let nom = nommer(&t, "label").or_else(|| champ_texte(&t, "id"));
            themes.push(J::Table(vec![
                ("nom".into(), texte(nom.unwrap_or(e.nom.clone()))),
                (
                    "couleurs".into(),
                    J::Table(couleurs.into_iter().map(|(n, c)| (n, texte(c))).collect()),
                ),
            ]));
        }
    }
    let langages = champ_liste(&paquet, "contributes.languages");
    let mut extraits = Vec::new();
    for s in champ_liste(&paquet, "contributes.snippets") {
        let langage = champ_texte(&s, "language").unwrap_or_default();
        let mut fichiers: Vec<String> = fins_de(&langage).iter().map(|f| f.to_string()).collect();
        for l in &langages {
            if champ_texte(l, "id").is_some_and(|i| i == langage) {
                fichiers.extend(textes_de(champ(l, "extensions")));
            }
        }
        let contenu = champ_texte(&s, "path")
            .and_then(|c| dans_l_archive("extension", &c))
            .and_then(|c| objet(&c));
        // Un langage inconnu ne dit pas où proposer ses extraits.
        let Some(contenu) = contenu.filter(|_| !fichiers.is_empty()) else {
            continue;
        };
        for (nom, x) in paires(&contenu) {
            let corps = textes_de(champ(&x, "body")).join("\n");
            if corps.is_empty() || extraits.len() >= EXTRAITS_MAX {
                continue;
            }
            let appel = textes_de(champ(&x, "prefix")).into_iter().next();
            let nom = match appel {
                Some(a) if a != nom => format!("{a} : {nom}"),
                _ => nom,
            };
            let (corps, curseur) = deplier(&corps);
            extraits.push(J::Table(vec![
                ("nom".into(), texte(nom)),
                ("texte".into(), texte(corps)),
                ("curseur".into(), J::Nombre(curseur)),
                (
                    "fichiers".into(),
                    J::Liste(fichiers.iter().map(texte_de).collect()),
                ),
            ]));
        }
    }
    if themes.is_empty() && extraits.is_empty() {
        return Err(
            "Cette extension n'a ni thème ni extrait que l'édition légère sache lire. Elle s'installe dans Feron IDE."
                .into(),
        );
    }
    Ok(J::Table(vec![
        ("nom".into(), texte(&e.nom)),
        ("version".into(), texte(&e.version)),
        ("auteur".into(), texte(&e.auteur)),
        ("description".into(), texte(&e.description)),
        ("thèmes".into(), J::Liste(themes)),
        ("extraits".into(), J::Liste(extraits)),
    ])
    .en_texte())
}

fn texte_de(t: &String) -> J {
    texte(t)
}

/// VS Code admet des commentaires et une virgule de trop dans son JSON.
fn sans_commentaires(source: &str) -> String {
    let mut s = String::with_capacity(source.len());
    let mut l = source.trim_start_matches('\u{feff}').chars().peekable();
    let mut virgule = None;
    while let Some(c) = l.next() {
        match (c, l.peek()) {
            ('/', Some('/')) => while l.next_if(|c| *c != '\n').is_some() {},
            ('/', Some('*')) => {
                l.next();
                let mut avant = ' ';
                for c in l.by_ref() {
                    if avant == '*' && c == '/' {
                        break;
                    }
                    avant = c;
                }
            }
            (',', _) => {
                virgule = Some(s.len());
                s.push(c);
            }
            (c, _) if c.is_whitespace() => s.push(c),
            (c, _) => {
                if let (Some(i), ']' | '}') = (virgule, c) {
                    s.replace_range(i..=i, " ");
                }
                virgule = None;
                s.push(c);
                if c == '"' {
                    while let Some(c) = l.next() {
                        s.push(c);
                        match c {
                            '\\' => s.extend(l.next()),
                            '"' => break,
                            _ => {}
                        }
                    }
                }
            }
        }
    }
    s
}

fn paires(v: &Valeur) -> Vec<(String, Valeur)> {
    let Valeur::Dictionnaire(d) = v else {
        return Vec::new();
    };
    let d = d.0.borrow();
    let lire = d.paires().filter_map(|(cle, valeur)| match cle {
        Valeur::Texte(t) => Some((t.to_string(), valeur.clone())),
        _ => None,
    });
    lire.collect()
}

/// Un champ dont le nom contient des points.
fn champ_direct(v: &Valeur, nom: &str) -> Option<String> {
    paires(v).into_iter().find_map(|(n, v)| match v {
        Valeur::Texte(t) if n == nom => Some(t.to_string()),
        _ => None,
    })
}

/// Un texte seul, ou une liste de textes.
fn textes_de(v: Option<Valeur>) -> Vec<String> {
    match v {
        Some(Valeur::Texte(t)) => vec![t.to_string()],
        Some(Valeur::Liste(l)) => {
            let l = l.0.borrow();
            let textes = l.iter().filter_map(|v| match v {
                Valeur::Texte(t) => Some(t.to_string()),
                _ => None,
            });
            textes.collect()
        }
        _ => Vec::new(),
    }
}

/// Nos rôles, et où VS Code range la couleur de chacun, au mieux d'abord.
const ROLES: [(&str, &[&str]); 9] = [
    ("surface", &["editor.background"]),
    ("fond", &["sideBar.background", "activityBar.background"]),
    ("texte", &["editor.foreground", "foreground"]),
    (
        "accent",
        &[
            "button.background",
            "activityBarBadge.background",
            "badge.background",
            "focusBorder",
        ],
    ),
    ("bordure", &["panel.border", "sideBar.border"]),
    (
        "succès",
        &["terminal.ansiGreen", "terminal.ansiBrightGreen"],
    ),
    (
        "alerte",
        &["terminal.ansiYellow", "editorWarning.foreground"],
    ),
    (
        "danger",
        &[
            "errorForeground",
            "editorError.foreground",
            "terminal.ansiRed",
        ],
    ),
    ("info", &["terminal.ansiBlue", "terminal.ansiCyan"]),
];
/// Les morceaux d'un programme, et leurs noms dans VS Code.
const ENCRES: [(&str, &[&str]); 5] = [
    ("mot", &["keyword.control.flow", "storage.type.function"]),
    ("chaîne", &["string.quoted.double"]),
    ("nombre", &["constant.numeric.integer"]),
    ("commentaire", &["comment.line.number-sign"]),
    (
        "appel",
        &["entity.name.function.call", "support.function.builtin"],
    ),
];

fn relever_les_couleurs(
    chemin: &str,
    objet: &dyn Fn(&str) -> Option<Valeur>,
) -> Vec<(String, String)> {
    // Du fichier demandé à celui dont il part : le premier qui répond gagne.
    let mut fichiers = Vec::new();
    let mut suivant = Some(chemin.to_string());
    while let Some(c) = suivant.take().filter(|_| fichiers.len() < 5) {
        let Some(v) = objet(&c) else { break };
        let dossier = c.rsplit_once('/').map_or("extension", |d| d.0);
        suivant = champ_texte(&v, "include").and_then(|i| dans_l_archive(dossier, &i));
        fichiers.push(v);
    }
    let interface: Vec<_> = fichiers.iter().filter_map(|f| champ(f, "colors")).collect();
    let mut couleurs = Vec::new();
    for (role, noms) in ROLES {
        let trouve = noms.iter().find_map(|n| {
            let c = interface.iter().find_map(|i| champ_direct(i, n))?;
            couleur(&c).filter(|c| c.3 > 40).map(|_| c)
        });
        couleurs.extend(trouve.map(|c| (role.to_string(), c)));
    }
    for (role, noms) in ENCRES {
        let trouve = noms
            .iter()
            .find_map(|n| fichiers.iter().find_map(|f| encre_du_theme(f, n)));
        couleurs.extend(trouve.map(|c| (role.to_string(), c)));
    }
    couleurs
}

/// La règle la plus précise l'emporte ; à égalité, la dernière.
fn encre_du_theme(theme: &Valeur, vise: &str) -> Option<String> {
    let mut mieux: Option<(usize, String)> = None;
    for regle in champ_liste(theme, "tokenColors") {
        let Some(c) = champ_texte(&regle, "settings.foreground").filter(|c| couleur(c).is_some())
        else {
            continue;
        };
        for portee in textes_de(champ(&regle, "scope")) {
            for p in portee.split(',').map(str::trim) {
                let convient = !p.is_empty()
                    && vise
                        .strip_prefix(p)
                        .is_some_and(|r| r.is_empty() || r.starts_with('.'));
                if convient && mieux.as_ref().is_none_or(|m| m.0 <= p.len()) {
                    mieux = Some((p.len(), c.clone()));
                }
            }
        }
    }
    mieux.map(|m| m.1)
}

/// `#rgb`, `#rgba`, `#rrggbb` ou `#rrggbbaa`.
fn couleur(t: &str) -> Option<Couleur> {
    let chiffres = t.trim().strip_prefix('#')?;
    match chiffres.len() {
        3 | 4 => {
            let double: String = chiffres.chars().flat_map(|c| [c, c]).collect();
            Couleur::lire(&format!("#{double}"))
        }
        _ => Couleur::lire(t.trim()),
    }
}

/// Fins de nom des fichiers d'un langage, tel que VS Code le nomme.
fn fins_de(langage: &str) -> &'static [&'static str] {
    match langage {
        "feron" => &[".fe", ".feron"],
        "html" => &[".html", ".htm"],
        "css" => &[".css"],
        "scss" => &[".scss"],
        "javascript" => &[".js", ".mjs", ".cjs"],
        "javascriptreact" => &[".jsx"],
        "typescript" => &[".ts"],
        "typescriptreact" => &[".tsx"],
        "vue" => &[".vue"],
        "json" => &[".json"],
        "python" => &[".py"],
        "php" => &[".php"],
        "ruby" => &[".rb"],
        "java" => &[".java"],
        "csharp" => &[".cs"],
        "c" => &[".c", ".h"],
        "cpp" => &[".cpp", ".hpp", ".cc"],
        "go" => &[".go"],
        "rust" => &[".rs"],
        "sql" => &[".sql"],
        "markdown" => &[".md"],
        "yaml" => &[".yml", ".yaml"],
        "xml" => &[".xml"],
        "shellscript" => &[".sh"],
        "powershell" => &[".ps1"],
        "cobol" => &[".cbl", ".cob"],
        _ => &[],
    }
}

/// Remplit les trous d'un extrait par leur valeur proposée. Le curseur ira au
/// premier trou, ou à la fin.
fn deplier(corps: &str) -> (String, usize) {
    let lettres: Vec<char> = corps.chars().collect();
    let mut sortie = Vec::new();
    // Rang et place du premier trou ; le trou zéro passe après les autres.
    let mut trou: Option<(usize, usize)> = None;
    deplier_jusqu_a(&lettres, 0, false, &mut sortie, &mut trou);
    let place = trou.map_or(sortie.len(), |t| t.1);
    (sortie.into_iter().collect(), place)
}

fn deplier_jusqu_a(
    l: &[char],
    mut i: usize,
    dans_un_trou: bool,
    sortie: &mut Vec<char>,
    trou: &mut Option<(usize, usize)>,
) -> usize {
    while i < l.len() {
        match l[i] {
            '\\' if l.get(i + 1).is_some_and(|c| "$}\\".contains(*c)) => {
                sortie.push(l[i + 1]);
                i += 2;
            }
            '}' if dans_un_trou => return i + 1,
            '$' => {
                let accolade = l.get(i + 1) == Some(&'{');
                let debut = i + 1 + usize::from(accolade);
                let nom = |c: &char| c.is_ascii_alphanumeric() || *c == '_';
                let fin = debut
                    + l[debut.min(l.len())..]
                        .iter()
                        .take_while(|c| nom(c))
                        .count();
                if fin == debut {
                    sortie.push('$');
                    i += 1;
                    continue;
                }
                let nom: String = l[debut..fin].iter().collect();
                if let Ok(n) = nom.parse::<usize>() {
                    let rang = if n == 0 { usize::MAX } else { n };
                    if trou.is_none_or(|t| rang < t.0) {
                        *trou = Some((rang, sortie.len()));
                    }
                }
                i = fin;
                if !accolade {
                    continue;
                }
                i = match l.get(fin) {
                    Some(':') => deplier_jusqu_a(l, fin + 1, true, sortie, trou),
                    // `${1|un,deux|}` : le premier choix.
                    Some('|') => {
                        let choix = &l[fin + 1..];
                        sortie.extend(choix.iter().take_while(|c| !",|".contains(**c)));
                        apres_l_accolade(l, fin)
                    }
                    _ => apres_l_accolade(l, fin),
                };
            }
            c => {
                sortie.push(c);
                i += 1;
            }
        }
    }
    i
}

fn apres_l_accolade(l: &[char], mut i: usize) -> usize {
    let mut ouvertes = 1;
    while i < l.len() {
        match l[i] {
            '\\' => i += 1,
            '{' => ouvertes += 1,
            '}' => ouvertes -= 1,
            _ => {}
        }
        i += 1;
        if ouvertes == 0 {
            break;
        }
    }
    i.min(l.len())
}

// ------------------------------------------- Lire ce qu'une extension apporte

const NOIR: Couleur = Couleur::rvb(0);
const BLANC: Couleur = Couleur::rvb(0xffffff);

/// Un thème complet et lisible à partir des couleurs données. Ce qui manque se
/// déduit du reste ; une couleur trop proche du fond s'en éloigne.
pub(super) fn lire_un_habit(v: &Valeur) -> Result<Theme, String> {
    let nom = champ_texte(v, "nom").ok_or("un thème n'a pas de « nom »")?;
    let donnees = paires(&champ(v, "couleurs").ok_or("un thème n'a pas de « couleurs »")?);
    let brute = |role: &str| {
        let (_, v) = donnees.iter().find(|(n, _)| n == role)?;
        match v {
            Valeur::Texte(t) => couleur(t),
            _ => None,
        }
    };
    let opaque = |c: Couleur| Couleur(c.0, c.1, c.2, 255);
    let surface = opaque(brute("surface").ok_or(format!("« {nom} » n'a pas de « surface »"))?);
    // Une couleur transparente se voit à travers la surface.
    let lire = |role: &str| brute(role).map(|c| surface.meler(opaque(c), f32::from(c.3) / 255.0));
    let sombre = BLANC.contraste(surface) > NOIR.contraste(surface);
    let vers = if sombre { BLANC } else { NOIR };
    let relief = surface.meler(vers, 0.09);
    // Un côté clair près d'un éditeur sombre demanderait deux encres.
    let fond = lire("fond")
        .filter(|f| (BLANC.contraste(*f) > NOIR.contraste(*f)) == sombre)
        .unwrap_or(surface.meler(NOIR, 0.06));
    let lisible = |c: Couleur, fonds: &[Couleur]| {
        let essais = (0..=20).map(|k| c.meler(vers, k as f32 / 20.0));
        let bon = |c: &Couleur| fonds.iter().all(|f| c.contraste(*f) >= 4.5);
        essais.clone().find(bon).unwrap_or(vers)
    };
    let partout = [fond, surface, relief];
    let defaut = &THEMES[usize::from(sombre)];
    let role = |nom: &str, sinon: Couleur| lisible(lire(nom).unwrap_or(sinon), &partout);
    let texte = role("texte", surface.meler(vers, 0.9));
    let accent = role("accent", defaut.accent);
    let sur_accent = match BLANC.contraste(accent) > NOIR.contraste(accent) {
        true => BLANC,
        false => NOIR,
    };
    let (succes, alerte) = (role("succès", defaut.succes), role("alerte", defaut.alerte));
    let (danger, info) = (role("danger", defaut.danger), role("info", defaut.info));
    let discret = lisible(texte.meler(surface, 0.35), &partout);
    Ok(Theme {
        nom: nom.into(),
        fond,
        surface,
        relief,
        bordure: lire("bordure")
            .filter(|b| b.contraste(surface) >= 1.2)
            .unwrap_or(surface.meler(vers, 0.24)),
        texte,
        discret,
        accent,
        sur_accent,
        succes,
        alerte,
        danger,
        info,
        rayon: 6.0,
        syntaxe: Some([
            role("mot", accent),
            role("chaîne", succes),
            role("nombre", alerte),
            role("commentaire", discret),
            role("appel", info),
        ]),
    })
}

pub(super) fn lire_un_extrait(v: &Valeur) -> Result<Extrait, String> {
    let nom = champ_texte(v, "nom").ok_or("un extrait n'a pas de « nom »")?;
    let contenu = champ_texte(v, "texte").ok_or(format!("« {nom} » n'a pas de « texte »"))?;
    let longueur = contenu.chars().count();
    Ok(Extrait {
        curseur: champ_nombre(v, "curseur").map_or(longueur, |c| c.min(longueur)),
        fichiers: textes_de(champ(v, "fichiers")),
        texte: contenu.replace("\r\n", "\n"),
        nom,
    })
}

// --------------------------------------------------------------- Dans l'IDE

impl Ide {
    /// Les thèmes de l'IDE, puis ceux des extensions.
    pub fn habits(&self) -> impl Iterator<Item = &Theme> {
        THEMES
            .iter()
            .chain(self.extensions.iter().flat_map(|e| &e.themes))
    }

    pub fn habit(&self) -> &Theme {
        self.habits()
            .nth(self.theme)
            .unwrap_or(&THEMES[super::SOMBRE])
    }

    /// Vrai si ce thème existe : il devient celui de l'IDE.
    pub(super) fn porter(&mut self, nom: &str) -> bool {
        let rang = self.habits().position(|t| t.nom == nom);
        self.theme = rang.unwrap_or(self.theme);
        rang.is_some()
    }

    /// Les extraits qui conviennent au fichier ouvert.
    pub(super) fn extraits_du_fichier(&self) -> Vec<Extrait> {
        let Some(o) = self.onglet() else {
            return Vec::new();
        };
        let nom = nom_de(&o.chemin).to_lowercase();
        let tous = self.extensions.iter().flat_map(|e| &e.extraits);
        tous.filter(|x| x.fichiers.is_empty() || x.fichiers.iter().any(|f| nom.ends_with(f)))
            .cloned()
            .collect()
    }

    /// Écrit un extrait à la place du texte choisi, au retrait de sa ligne.
    pub(super) fn poser_un_extrait(&mut self, m: &mut ecran::Moteur, x: &Extrait) {
        self.ecrire(m, self.actif, |d| {
            let (a, b) = d.choix();
            let debut = a.min(b);
            let ligne = d.ligne(debut.0);
            let retrait: String = ligne
                .chars()
                .take(debut.1)
                .take_while(|c| c.is_whitespace())
                .collect();
            let suite = format!("\n{retrait}");
            d.ecrire(&x.texte.replace('\n', &suite));
            let avant: String = x.texte.chars().take(x.curseur).collect();
            let derniere = avant
                .rsplit('\n')
                .next()
                .unwrap_or_default()
                .chars()
                .count();
            let place = match avant.matches('\n').count() {
                0 => (debut.0, debut.1 + derniere),
                n => (debut.0 + n, retrait.chars().count() + derniere),
            };
            d.choisir(place, place);
        });
        self.revenir_au_code();
    }

    pub(super) fn chercher_au_magasin(&mut self) {
        if self.magasin.prise.is_some() {
            return;
        }
        let mot = self.magasin.mot.trim().to_string();
        self.magasin.message = "Recherche en cours…".into();
        self.demander_au_magasin(move || Reponse::Trouvees(chercher(&mot)));
    }

    pub(super) fn prendre_au_magasin(&mut self, id: &str) {
        let Some(racine) = self.greffes.clone() else {
            return self.dire("Aucun dossier où garder les extensions");
        };
        let fiche = self.magasin.fiches.iter().find(|f| f.extension.id == id);
        if let (Some(f), false) = (fiche.cloned(), self.magasin.attend()) {
            self.magasin.prise = Some(id.into());
            self.demander_au_magasin(move || Reponse::Prise(prendre(&f, &racine)));
        }
    }

    fn demander_au_magasin(&mut self, faire: impl FnOnce() -> Reponse + Send + 'static) {
        let (envoi, reponse) = channel();
        std::thread::spawn(move || {
            // Sans personne pour la lire, la réponse se perd.
            let _ = envoi.send(faire());
        });
        self.magasin.reponse = Some(reponse);
    }

    pub(super) fn vivre_avec_le_magasin(&mut self) -> bool {
        let recu = match self.magasin.reponse.as_ref().map(Receiver::try_recv) {
            None | Some(Err(TryRecvError::Empty)) => return false,
            Some(Ok(r)) => Some(r),
            Some(Err(TryRecvError::Disconnected)) => None,
        };
        self.magasin.reponse = None;
        self.magasin.prise = None;
        match recu {
            Some(Reponse::Trouvees(Ok(fiches))) => {
                self.magasin.message = match fiches.is_empty() {
                    true => "Aucun thème ni extrait de ce nom".into(),
                    false => String::new(),
                };
                self.magasin.fiches = fiches;
            }
            Some(Reponse::Trouvees(Err(raison))) => self.magasin.message = raison,
            Some(Reponse::Prise(Ok(id))) => {
                self.relire_les_extensions();
                let e = self.extensions.iter().find(|e| e.id == id);
                let (nom, theme, extraits) = match e {
                    Some(e) => (
                        e.nom.clone(),
                        e.themes.first().map(|t| t.nom.to_string()),
                        e.extraits.len(),
                    ),
                    None => return true,
                };
                self.dire(match (&theme, extraits) {
                    (Some(t), _) => format!("Le thème « {t} » est installé"),
                    (None, n) => format!("« {nom} » est installée, avec {n} extraits"),
                });
                if let Some(t) = theme {
                    self.porter(&t);
                }
            }
            Some(Reponse::Prise(Err(raison))) => self.dire(raison),
            None => self.magasin.message = "La recherche s'est arrêtée. Relancez-la.".into(),
        }
        true
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const PAQUET: &str = r##"{
        // Un commentaire, comme VS Code l'admet.
        "contributes": {
            "themes": [{ "label": "%nom%", "path": "./theme/nuit.json", }],
            "snippets": [{ "language": "html", "path": "./extraits.json" }],
        },
    }"##;
    const NUIT: &str = r##"{ "include": "./base.json",
        "colors": { "button.background": "#f0f", "sideBar.background": "#101020" },
        "tokenColors": [
            { "scope": ["comment", "string"], "settings": { "foreground": "#303040" } },
            { "scope": "string.quoted, string.regexp", "settings": { "foreground": "#a0ffa0" } }
        ] }"##;
    const BASE: &str =
        r##"{ "colors": { "editor.background": "#181828", "button.background": "#111" } }"##;
    const EXTRAITS: &str = r##"{ "Lien": { "prefix": ["a", "lien"],
        "body": ["<a href=\"${2:#}\">", "\t${1:un \\$ ${3:mot}}", "</a>$0"] } }"##;

    fn archive(chemin: &str) -> Option<String> {
        let contenu = match chemin {
            "extension/package.json" => PAQUET,
            "extension/package.nls.json" => r#"{ "nom": "Nuit d'essai" }"#,
            "extension/theme/nuit.json" => NUIT,
            "extension/theme/base.json" => BASE,
            "extension/extraits.json" => EXTRAITS,
            _ => return None,
        };
        Some(contenu.into())
    }

    fn essai() -> Extension {
        Extension {
            id: "essai.nuit".into(),
            nom: "Nuit".into(),
            ..Extension::default()
        }
    }

    #[test]
    fn un_theme_et_des_extraits_passent_dans_l_ide() {
        let decrit = convertir(&essai(), &archive).unwrap();
        let e = Extension::comprendre("essai.nuit", Path::new(""), &decrit).unwrap();
        let t = &e.themes[0];
        assert_eq!(t.nom, "Nuit d'essai");
        assert_eq!(t.surface, Couleur::rvb(0x181828));
        assert_eq!(t.fond, Couleur::rvb(0x101020));
        // Le magenta d'origine, 0xff00ff, éclairci juste assez pour se lire.
        assert_eq!(t.accent, Couleur::rvb(0xff33ff));
        let encres = t.syntaxe.unwrap();
        assert_eq!(encres[1], Couleur::rvb(0xa0ffa0));
        // Le commentaire, illisible à l'origine, s'est éclairci.
        for c in encres.iter().chain([&t.texte, &t.discret, &t.accent]) {
            assert!(c.contraste(t.surface) >= 4.5, "{c:?}");
        }
        let x = &e.extraits[0];
        assert_eq!(x.nom, "a : Lien");
        assert_eq!(x.texte, "<a href=\"#\">\n\tun $ mot\n</a>");
        assert_eq!(x.curseur, 13);
        assert_eq!(x.fichiers, [".html", ".htm"]);
    }

    #[test]
    fn une_extension_de_programme_est_refusee() {
        let seul = |c: &str| (c == "extension/package.json").then(|| "{}".to_string());
        assert!(convertir(&essai(), &seul).unwrap_err().contains("ni thème"));
        assert!(convertir(&essai(), &|_| None).is_err());
    }

    #[test]
    fn un_chemin_ne_sort_pas_de_l_archive() {
        let c = |c| dans_l_archive("extension/theme", c);
        assert_eq!(c("../a.json").as_deref(), Some("extension/a.json"));
        assert_eq!(c("../../a.json"), None);
    }

    #[test]
    fn seules_les_archives_du_magasin_se_prennent() {
        let fiche = |auteur: &str, adresse: &str| {
            let t = format!(
                r#"{{"extensions":[{{"namespace":"{auteur}","name":"n","version":"1","downloadCount":3,"files":{{"download":"{adresse}"}}}}]}}"#
            );
            lire_les_fiches(&comprendre(&t).unwrap()).len()
        };
        assert_eq!(fiche("a", "https://open-vsx.org/x.vsix"), 1);
        assert_eq!(fiche("a", "https://open-vsx.org.ailleurs.test/x"), 0);
        assert_eq!(fiche("..", "https://open-vsx.org/x.vsix"), 0);
        assert_eq!(fiche("a/b", "https://open-vsx.org/x.vsix"), 0);
    }

    #[test]
    fn rien_ne_fait_tomber_les_extraits() {
        let lettres: Vec<char> = "$${}|:\\1a,/é\n".chars().collect();
        let mut g: u64 = 7;
        for _ in 0..20_000 {
            let mut t = String::new();
            for _ in 0..14 {
                g = g.wrapping_mul(6364136223846793005).wrapping_add(1);
                t.push(lettres[(g >> 33) as usize % lettres.len()]);
            }
            let (sortie, place) = deplier(&t);
            assert!(place <= sortie.chars().count(), "{t:?}");
            sans_commentaires(&t);
        }
    }

    /// Demande le réseau : lancé par GitHub seulement.
    #[test]
    #[ignore]
    fn un_vrai_theme_d_open_vsx_s_installe() {
        let racine = std::env::temp_dir().join(format!("feron-magasin-{}", std::process::id()));
        let fiches = chercher("dracula").unwrap();
        let f = fiches
            .iter()
            .find(|f| f.extension.id == "dracula-theme.theme-dracula")
            .expect("Dracula");
        let id = prendre(f, &racine).unwrap();
        let e = Extension::lire(&racine.join(id)).unwrap();
        let _ = std::fs::remove_dir_all(&racine);
        assert_eq!(e.themes[0].surface, Couleur::rvb(0x282a36));
    }
}
