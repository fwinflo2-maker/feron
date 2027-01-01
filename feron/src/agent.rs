//! `feron agent` : les outils de Feron, pour un assistant de programmation.
//!
//! Le serveur parle le protocole MCP sur l'entrée et la sortie : un message
//! JSON par ligne. Il connaît la révision 2026-07-28, sans poignée de main, et
//! les précédentes, qui commencent par « initialize ».
//!
//! Un programme confié par l'assistant s'exécute dans un autre processus, en
//! mode isolé, avec une durée, une mémoire et un affichage bornés. Ce mode
//! refuse les fichiers, le réseau et Python ; ce n'est pas une protection du
//! système d'exploitation.

mod execution;

use crate::commande::SUCCES;
use crate::depuis_python;
use crate::dialogue::{champ, champ_oui, champ_texte, comprendre, texte, J};
use crate::erreurs::Erreur;
use crate::formatage::formater;
use crate::valeurs::Valeur;
use crate::verification::{verifier_avec, ModulesPython, Reglages};
use crate::vocabulaire;
use execution::executer;
use std::io::{self, BufRead, Read, Write};
use std::path::{Path, PathBuf};

const ACTUELLE: &str = "2026-07-28";
/// Révisions qui s'ouvrent par « initialize », la plus récente d'abord.
const ANCIENNES: [&str; 4] = ["2025-11-25", "2025-06-18", "2025-03-26", "2024-11-05"];

const GUIDE: &str = include_str!("agent/guide.md");
const CONSIGNES: &str = "Feron est un langage de programmation en français (fichiers .fe). \
Appelez « guide » avant d'écrire du Feron, « verifier » après chaque changement, « executer » \
pour essayer, « expliquer » pour savoir d'où vient une valeur, et « traduire_python » pour \
partir d'un programme Python.";

const MESSAGE_MAX: u64 = 16 * 1024 * 1024;

/// Nom, description et paramètres de chaque outil. Les noms restent sans
/// accent : le protocole le demande.
const OUTILS: [(&str, &str, &str); 7] = [
    (
        "guide",
        "Ce qu'il faut savoir pour écrire du Feron quand on connaît Python : mots, fonctions, méthodes, différences de sens, et ce que seul Feron a (pourquoi, toujours, tout ou rien, contrats). À lire avant d'écrire du code.",
        r#"{"type":"object","properties":{},"additionalProperties":false}"#,
    ),
    (
        "verifier",
        "Cherche les erreurs d'un programme Feron sans l'exécuter : syntaxe, noms inconnus, appels faux, types. Donnez « code », ou « chemin » pour un fichier ou un dossier.",
        r#"{"type":"object","properties":{"code":{"type":"string","description":"Programme Feron"},"chemin":{"type":"string","description":"Fichier .fe ou dossier"},"types":{"type":"boolean","description":"Compare aussi les types écrits (oui par défaut)"}},"additionalProperties":false}"#,
    ),
    (
        "executer",
        "Exécute un programme Feron à part, sans accès aux fichiers, au réseau ni à Python, pendant dix secondes au plus. Rend ce qu'il affiche et son erreur éventuelle.",
        r#"{"type":"object","properties":{"code":{"type":"string","description":"Programme Feron"},"entree":{"type":"string","description":"Réponses à demander(), une par ligne"}},"required":["code"],"additionalProperties":false}"#,
    ),
    (
        "expliquer",
        "Exécute un programme Feron et dit d'où vient la valeur d'une variable à la fin : la ligne, le calcul et les valeurs qui l'ont donnée. Utile pour trouver pourquoi un résultat est faux.",
        r#"{"type":"object","properties":{"code":{"type":"string","description":"Programme Feron"},"variable":{"type":"string","description":"Nom d'une variable du programme"},"entree":{"type":"string","description":"Réponses à demander(), une par ligne"}},"required":["code","variable"],"additionalProperties":false}"#,
    ),
    (
        "formater",
        "Met en page un programme Feron, sans changer ce qu'il fait.",
        r#"{"type":"object","properties":{"code":{"type":"string","description":"Programme Feron"}},"required":["code"],"additionalProperties":false}"#,
    ),
    (
        "traduire_python",
        "Traduit un programme Python en Feron. Ce qui n'a pas d'équivalent n'est pas deviné : c'est laissé en commentaire sous « À REPRENDRE » et signalé, avec ce qui change de sens.",
        r#"{"type":"object","properties":{"code":{"type":"string","description":"Programme Python"}},"required":["code"],"additionalProperties":false}"#,
    ),
    (
        "vocabulaire",
        "Sens et forme d'un mot de Feron ; sans mot, tous les mots du langage.",
        r#"{"type":"object","properties":{"mot":{"type":"string"}},"additionalProperties":false}"#,
    ),
];

/// Ce qu'un outil répond : un texte à lire et, s'il y a lieu, des données.
struct Reponse {
    texte: String,
    donnees: Option<J>,
    /// Vrai si l'outil n'a pas pu faire son travail.
    echec: bool,
}

impl Reponse {
    fn nouvelle(texte: impl Into<String>, donnees: Option<J>) -> Self {
        Self {
            texte: texte.into(),
            donnees,
            echec: false,
        }
    }

    fn echec(texte: impl Into<String>) -> Self {
        Self {
            echec: true,
            ..Self::nouvelle(texte, None)
        }
    }
}

/// Erreur du protocole : son code, sa phrase et des précisions.
struct Faute(&'static str, String, Option<J>);

struct Serveur<'a> {
    python: ModulesPython<'a>,
    /// Vrai si le client a commencé par « initialize ».
    ancien: bool,
}

/// Répond jusqu'à la fin de l'entrée.
pub fn commander(python: ModulesPython) -> i32 {
    let mut serveur = Serveur {
        python,
        ancien: false,
    };
    servir(&mut serveur, &mut io::stdin().lock(), &mut io::stdout())
}

fn servir(serveur: &mut Serveur, entree: &mut impl BufRead, sortie: &mut impl Write) -> i32 {
    loop {
        let mut ligne = Vec::new();
        match entree
            .by_ref()
            .take(MESSAGE_MAX)
            .read_until(b'\n', &mut ligne)
        {
            Ok(0) | Err(_) => return SUCCES,
            Ok(_) => {}
        }
        let message = String::from_utf8_lossy(&ligne);
        if message.trim().is_empty() {
            continue;
        }
        if let Some(reponse) = serveur.traiter(&message) {
            // Le client a fermé la porte : il n'y a plus personne à servir.
            if writeln!(sortie, "{}", reponse.en_texte()).is_err() || sortie.flush().is_err() {
                return SUCCES;
            }
        }
    }
}

/// Valeur d'un champ dont le nom contient des points.
fn champ_exact(v: &Valeur, nom: &str) -> Option<Valeur> {
    let Valeur::Dictionnaire(d) = v else {
        return None;
    };
    let d = d.0.borrow();
    let trouve = d.paires().find_map(|(cle, valeur)| match cle {
        Valeur::Texte(t) if t.as_str() == nom => Some(valeur.clone()),
        _ => None,
    });
    trouve
}

fn capacites() -> J {
    J::Objet(vec![("tools", J::Objet(Vec::new()))])
}

fn identite() -> J {
    J::Objet(vec![
        ("name", texte("feron")),
        ("title", texte("Feron")),
        ("version", texte(env!("CARGO_PKG_VERSION"))),
    ])
}

fn objet(champs: Vec<(&'static str, J)>) -> J {
    J::Objet(champs)
}

impl Serveur<'_> {
    /// Traite un message ; une notification n'a pas de réponse.
    fn traiter(&mut self, message: &str) -> Option<J> {
        let repondre = |id: J, suite: (&'static str, J)| {
            Some(objet(vec![("jsonrpc", texte("2.0")), ("id", id), suite]))
        };
        let erreur = |Faute(code, phrase, donnees): Faute| {
            let mut champs = vec![("code", J::Brut(code.into())), ("message", texte(phrase))];
            champs.extend(donnees.map(|d| ("data", d)));
            ("error", objet(champs))
        };
        let Some(message) = comprendre(message) else {
            let faute = Faute("-32700", "message illisible".into(), None);
            return repondre(J::Nul, erreur(faute));
        };
        let methode = champ_texte(&message, "method");
        let id = match champ(&message, "id") {
            Some(Valeur::Entier(n)) => J::Brut(n.to_string()),
            Some(Valeur::Texte(t)) => texte(t.as_str()),
            // Une notification, ou la réponse à une question jamais posée.
            _ if matches!(message, Valeur::Dictionnaire(_)) => return None,
            _ => {
                let faute = Faute("-32600", "il faut un message à la fois".into(), None);
                return repondre(J::Nul, erreur(faute));
            }
        };
        let methode = methode?;
        let params = champ(&message, "params").unwrap_or(Valeur::Rien);
        let suite = match self.repondre(&methode, &params) {
            Ok(resultat) => ("result", resultat),
            Err(faute) => erreur(faute),
        };
        repondre(id, suite)
    }

    fn repondre(&mut self, methode: &str, params: &Valeur) -> Result<J, Faute> {
        match methode {
            "initialize" => {
                self.ancien = true;
                let voulue = champ_texte(params, "protocolVersion").unwrap_or_default();
                let choisie = ANCIENNES.iter().find(|v| **v == voulue);
                return Ok(objet(vec![
                    ("protocolVersion", texte(*choisie.unwrap_or(&ANCIENNES[0]))),
                    ("capabilities", capacites()),
                    ("serverInfo", identite()),
                    ("instructions", texte(CONSIGNES)),
                ]));
            }
            "ping" => return Ok(objet(Vec::new())),
            _ => {}
        }
        let moderne = self.epoque(params)?;
        // Ces réponses ne changent pas tant que le serveur tourne.
        let garder = vec![
            ("ttlMs", J::Nombre(3_600_000)),
            ("cacheScope", texte("public")),
        ];
        let (mut champs, a_garder) = match methode {
            "server/discover" => {
                let versions = std::iter::once(&ACTUELLE).chain(&ANCIENNES);
                let champs = vec![
                    (
                        "supportedVersions",
                        J::Liste(versions.map(|v| texte(*v)).collect()),
                    ),
                    ("capabilities", capacites()),
                    ("instructions", texte(CONSIGNES)),
                ];
                (champs, true)
            }
            "tools/list" => (vec![("tools", liste_des_outils())], true),
            "tools/call" => (self.appeler(params)?, false),
            _ => {
                let phrase = format!("« {methode} » n'existe pas dans ce serveur");
                return Err(Faute("-32601", phrase, None));
            }
        };
        if moderne {
            champs.insert(0, ("resultType", texte("complete")));
            if a_garder {
                champs.extend(garder);
            }
            let meta = vec![("io.modelcontextprotocol/serverInfo", identite())];
            champs.push(("_meta", objet(meta)));
        }
        Ok(objet(champs))
    }

    /// Vrai pour un message de la révision actuelle, qui dit lui-même laquelle.
    fn epoque(&self, params: &Valeur) -> Result<bool, Faute> {
        let meta = champ(params, "_meta").unwrap_or(Valeur::Rien);
        let version = champ_exact(&meta, "io.modelcontextprotocol/protocolVersion");
        let version = match version {
            Some(Valeur::Texte(v)) => v.to_string(),
            _ if self.ancien => return Ok(false),
            _ => {
                return Err(Faute(
                    "-32602",
                    "il manque _meta[\"io.modelcontextprotocol/protocolVersion\"], ou un appel à « initialize »".into(),
                    None,
                ))
            }
        };
        if version != ACTUELLE {
            let versions = std::iter::once(&ACTUELLE).chain(&ANCIENNES);
            let donnees = objet(vec![
                ("supported", J::Liste(versions.map(|v| texte(*v)).collect())),
                ("requested", texte(version)),
            ]);
            return Err(Faute(
                "-32022",
                "Unsupported protocol version".into(),
                Some(donnees),
            ));
        }
        if champ_exact(&meta, "io.modelcontextprotocol/clientCapabilities").is_none() {
            return Err(Faute(
                "-32602",
                "il manque _meta[\"io.modelcontextprotocol/clientCapabilities\"]".into(),
                None,
            ));
        }
        Ok(true)
    }

    fn appeler(&self, params: &Valeur) -> Result<Vec<(&'static str, J)>, Faute> {
        let nom = champ_texte(params, "name").unwrap_or_default();
        let arguments = champ(params, "arguments").unwrap_or(Valeur::Rien);
        let code = champ_texte(&arguments, "code");
        let entree = champ_texte(&arguments, "entree").unwrap_or_default();
        let sans_code = || Reponse::echec("il manque « code », le programme à lire");
        let reponse = match (nom.as_str(), code) {
            ("guide", _) => Reponse::nouvelle(GUIDE, None),
            ("vocabulaire", _) => mot_du_langage(champ_texte(&arguments, "mot")),
            ("verifier", code) => {
                let types = champ(&arguments, "types").is_none() || champ_oui(&arguments, "types");
                let chemin = champ_texte(&arguments, "chemin");
                self.verifier(code, chemin.as_deref(), types)
            }
            ("executer", Some(code)) => executer(&code, &entree, None),
            ("expliquer", Some(code)) => match champ_texte(&arguments, "variable") {
                Some(variable) => executer(&code, &entree, Some(&variable)),
                None => Reponse::echec("il manque « variable », le nom à expliquer"),
            },
            ("formater", Some(code)) => match formater(&code) {
                Ok(propre) => Reponse::nouvelle(propre, None),
                Err(erreur) => Reponse::echec(erreur.afficher(&code, "programme.fe")),
            },
            ("traduire_python", Some(code)) => traduire(&code),
            ("executer" | "expliquer" | "formater" | "traduire_python", None) => sans_code(),
            _ => {
                return Err(Faute("-32602", format!("Unknown tool: {nom}"), None));
            }
        };
        let contenu = objet(vec![
            ("type", texte("text")),
            ("text", texte(reponse.texte)),
        ]);
        let mut champs = vec![("content", J::Liste(vec![contenu]))];
        champs.extend(reponse.donnees.map(|d| ("structuredContent", d)));
        champs.push(("isError", J::Oui(reponse.echec)));
        Ok(champs)
    }

    fn verifier(&self, code: Option<String>, chemin: Option<&str>, types: bool) -> Reponse {
        let mut reglages = Reglages {
            types,
            ..Reglages::default()
        };
        let chemin = match (code, chemin) {
            (None, Some(chemin)) => {
                let chemin = PathBuf::from(chemin);
                // Un message d'erreur montre une ligne : pas celle d'un autre fichier.
                if chemin.is_file() && chemin.extension().is_none_or(|e| e != "fe") {
                    return Reponse::echec("« chemin » désigne un fichier .fe ou un dossier");
                }
                chemin
            }
            (Some(code), None) => {
                // Il n'existe pas sur le disque, mais ses modules, si.
                let ici = Path::new(".").join("programme.fe");
                reglages.textes.insert(ici.clone(), code);
                ici
            }
            _ => return Reponse::echec("donnez « code » ou « chemin », l'un des deux"),
        };
        let bilan = match verifier_avec(&chemin, &reglages, self.python) {
            Ok(bilan) => bilan,
            Err(message) => return Reponse::echec(message),
        };
        let liste = |parts: &[(PathBuf, Vec<Erreur>)]| {
            let toutes = parts
                .iter()
                .flat_map(|(fichier, erreurs)| erreurs.iter().map(move |e| en_donnees(fichier, e)));
            J::Liste(toutes.collect())
        };
        let mut champs = vec![
            ("valide", J::Oui(bilan.erreurs.is_empty())),
            ("erreurs", liste(&bilan.details)),
            ("avertissements", liste(&bilan.conseils)),
        ];
        if !bilan.ignores.is_empty() {
            let noms = bilan.ignores.iter().map(|n| texte(n.as_str())).collect();
            champs.push(("modules_non_cherches", J::Liste(noms)));
        }
        let phrases: Vec<&str> = bilan
            .erreurs
            .iter()
            .chain(&bilan.avertissements)
            .map(String::as_str)
            .collect();
        let lisible = match phrases.is_empty() {
            true => "Aucune erreur trouvée.".to_string(),
            false => phrases.join("\n\n"),
        };
        Reponse::nouvelle(lisible, Some(objet(champs)))
    }
}

fn en_donnees(fichier: &Path, e: &Erreur) -> J {
    let mut champs = vec![
        ("fichier", texte(fichier.display().to_string())),
        ("ligne", J::Nombre(e.etendue.ligne)),
        ("colonne", J::Nombre(e.etendue.colonne)),
        ("longueur", J::Nombre(e.etendue.longueur)),
        ("genre", texte(e.genre.to_string())),
        ("message", texte(e.message.to_string())),
    ];
    champs.extend(e.aide.as_ref().map(|a| ("aide", texte(a.to_string()))));
    objet(champs)
}

fn liste_des_outils() -> J {
    let outils = OUTILS.iter().map(|(nom, description, parametres)| {
        objet(vec![
            ("name", texte(*nom)),
            ("description", texte(*description)),
            ("inputSchema", J::Brut((*parametres).into())),
        ])
    });
    J::Liste(outils.collect())
}

fn traduire(code: &str) -> Reponse {
    match depuis_python::traduire(code) {
        Err(r) => Reponse::echec(format!("ligne {} : {}", r.ligne, r.message)),
        Ok(traduction) => {
            let remarques = traduction.remarques.iter().map(|r| {
                objet(vec![
                    ("ligne", J::Nombre(r.ligne)),
                    ("message", texte(r.message.as_str())),
                    ("a_reprendre", J::Oui(r.bloquante)),
                ])
            });
            let donnees = objet(vec![
                ("code", texte(traduction.texte.as_str())),
                ("complete", J::Oui(traduction.est_complete())),
                ("remarques", J::Liste(remarques.collect())),
            ]);
            let bilan = depuis_python::bilan(&traduction.remarques);
            let lisible = match bilan.is_empty() {
                true => traduction.texte,
                false => format!("{}\n{bilan}", traduction.texte),
            };
            Reponse::nouvelle(lisible, Some(donnees))
        }
    }
}

fn mot_du_langage(mot: Option<String>) -> Reponse {
    let Some(mot) = mot else {
        return Reponse::nouvelle(vocabulaire::tableau(), None);
    };
    match vocabulaire::chercher(mot.trim()) {
        None => Reponse::echec(format!("« {mot} » n'est pas un mot du langage")),
        Some(t) => {
            let conseil = t.prefere.map(|p| format!("\nMot conseillé : {p}"));
            Reponse::nouvelle(
                format!(
                    "{} : {}\nForme : {}\nStatut : {}{}",
                    t.mot,
                    t.sens,
                    t.syntaxe,
                    t.statut.nom(),
                    conseil.unwrap_or_default()
                ),
                None,
            )
        }
    }
}
