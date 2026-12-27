//! `feron serveur` : renseigne un éditeur pendant qu'on écrit.
//!
//! Le dialogue suit le Language Server Protocol, sur l'entrée et la sortie
//! standard. Toutes les réponses viennent du lexer, du parser et de la
//! vérification du langage : l'éditeur et la ligne de commande ne peuvent pas
//! se contredire. Rien n'est exécuté.

use crate::commande::{ECHEC, SUCCES};
use crate::dialogue::{
    champ, champ_nombre, champ_texte, comprendre, ecrire_message, lire_message, texte, J,
};
use crate::erreurs::{Erreur, Etendue};
use crate::formatage::formater;
use crate::fournis;
use crate::internes::{Interne, Methode};
use crate::monde::{racine_des_tests, trouver};
use crate::renommage::{self, meme_fichier, Demande};
use crate::symboles::{contient, Import, Membre, Occurrence, Sorte, Symboles};
use crate::unicode::sans_accents;
use crate::valeurs::Valeur;
use crate::verification::{verifier_avec, ModulesPython, Reglages};
use crate::vocabulaire;
use std::cell::RefCell;
use std::collections::{BTreeMap, BTreeSet, HashMap, HashSet};
use std::fmt::Write as _;
use std::io::{self, Write};
use std::path::{Path, PathBuf};
use std::sync::mpsc::{channel, RecvTimeoutError};
use std::time::Duration;

/// Repos de l'auteur avant une nouvelle vérification.
const REPOS: Duration = Duration::from_millis(200);

/// Chemin d'une adresse `file:///d%3A/Projets/a.fe`.
pub fn vers_chemin(uri: &str) -> Option<PathBuf> {
    let reste = uri.strip_prefix("file://")?;
    let mut octets = Vec::new();
    let mut suite = reste.bytes();
    while let Some(o) = suite.next() {
        octets.push(if o == b'%' {
            let chiffre = |o: Option<u8>| (o? as char).to_digit(16);
            let (a, b) = (chiffre(suite.next())?, chiffre(suite.next())?);
            (a * 16 + b) as u8
        } else {
            o
        });
    }
    let chemin = String::from_utf8(octets).ok()?;
    if cfg!(windows) {
        return Some(match chemin.strip_prefix('/') {
            Some(local) => local.replace('/', "\\").into(),
            None => format!("\\\\{}", chemin.replace('/', "\\")).into(),
        });
    }
    Some(chemin.into())
}

pub fn vers_uri(chemin: &Path) -> String {
    let texte = chemin.to_string_lossy().replace('\\', "/");
    let mut uri = String::from("file://");
    if !texte.starts_with('/') {
        uri.push('/');
    }
    for o in texte.trim_start_matches("//").bytes() {
        match o {
            b'a'..=b'z' | b'A'..=b'Z' | b'0'..=b'9' | b'/' | b'-' | b'_' | b'.' | b'~' => {
                uri.push(o as char);
            }
            _ => {
                let _ = write!(uri, "%{o:02X}");
            }
        }
    }
    uri
}

struct Document {
    uri: String,
    chemin: PathBuf,
    texte: String,
    /// Derniers symboles lisibles : ils servent encore pendant une saisie.
    symboles: Symboles,
}

impl Document {
    fn ligne(&self, ligne: usize) -> &str {
        ligne_de(&self.texte, ligne)
    }

    /// Ligne et colonne de Feron à partir de celles de l'éditeur, qui
    /// commencent à 0 et comptent en unités UTF-16.
    fn place(&self, params: &Valeur) -> Option<(usize, usize)> {
        let ligne = champ_nombre(params, "position.line")? + 1;
        let unites = champ_nombre(params, "position.character")?;
        let (mut vues, mut colonne) = (0, 1);
        for c in self.ligne(ligne).chars() {
            if vues >= unites {
                break;
            }
            vues += c.len_utf16();
            colonne += 1;
        }
        Some((ligne, colonne))
    }

    fn zone(&self, e: Etendue) -> J {
        zone(&self.texte, e)
    }
}

fn ligne_de(texte: &str, ligne: usize) -> &str {
    let texte = texte.strip_prefix('\u{feff}').unwrap_or(texte);
    let ligne = texte.split('\n').nth(ligne.saturating_sub(1)).unwrap_or("");
    ligne.trim_end_matches('\r')
}

fn position(texte: &str, ligne: usize, colonne: usize) -> J {
    let avant = ligne_de(texte, ligne)
        .chars()
        .take(colonne.saturating_sub(1));
    J::Objet(vec![
        ("line", J::Nombre(ligne.saturating_sub(1))),
        ("character", J::Nombre(avant.map(char::len_utf16).sum())),
    ])
}

fn zone(texte: &str, e: Etendue) -> J {
    J::Objet(vec![
        ("start", position(texte, e.ligne, e.colonne)),
        (
            "end",
            position(texte, e.ligne, e.colonne + e.longueur.max(1)),
        ),
    ])
}

struct Serveur<'a> {
    documents: BTreeMap<String, Document>,
    a_verifier: HashSet<String>,
    types: bool,
    /// Dossier ouvert dans l'éditeur.
    racine: Option<PathBuf>,
    python: ModulesPython<'a>,
    /// Réponses de Python, demandées une seule fois par module.
    connus: RefCell<BTreeMap<String, bool>>,
    arret: bool,
    sortie: Box<dyn Write>,
}

/// Répond aux messages de l'éditeur jusqu'à ce qu'il termine.
pub fn commander(python: ModulesPython) -> i32 {
    let (envoi, messages) = channel();
    std::thread::spawn(move || {
        let mut entree = io::stdin().lock();
        while let Some(message) = lire_message(&mut entree) {
            if envoi.send(message).is_err() {
                break;
            }
        }
    });
    let mut serveur = Serveur {
        documents: BTreeMap::new(),
        a_verifier: HashSet::new(),
        types: true,
        racine: None,
        python,
        connus: RefCell::default(),
        arret: false,
        sortie: Box::new(io::stdout()),
    };
    loop {
        let message = if serveur.a_verifier.is_empty() {
            messages.recv().map_err(|_| RecvTimeoutError::Disconnected)
        } else {
            messages.recv_timeout(REPOS)
        };
        match message {
            Ok(message) => {
                if let Some(code) = serveur.traiter(&message) {
                    return code;
                }
            }
            Err(RecvTimeoutError::Timeout) => serveur.verifier(),
            Err(RecvTimeoutError::Disconnected) => return ECHEC,
        }
    }
}

impl Serveur<'_> {
    fn envoyer(&mut self, mut champs: Vec<(&'static str, J)>) {
        champs.insert(0, ("jsonrpc", texte("2.0")));
        // Un éditeur fermé se remarque à la lecture suivante.
        let _ = ecrire_message(&mut self.sortie, &J::Objet(champs).en_texte());
    }

    /// Traite un message ; `Some` donne le code de sortie du serveur.
    fn traiter(&mut self, message: &str) -> Option<i32> {
        let Some(message) = comprendre(message) else {
            let erreur = J::Objet(vec![
                ("code", J::Brut("-32700".into())),
                ("message", texte("message illisible")),
            ]);
            self.envoyer(vec![("id", J::Nul), ("error", erreur)]);
            return None;
        };
        let methode = champ_texte(&message, "method")?;
        let params = champ(&message, "params").unwrap_or(Valeur::Rien);
        let id = match champ(&message, "id") {
            Some(Valeur::Entier(n)) => J::Brut(n.to_string()),
            Some(Valeur::Texte(t)) => texte(t.as_str()),
            _ => return self.notification(&methode, &params),
        };
        let resultat = match methode.as_str() {
            "initialize" => Ok(self.initialiser(&params)),
            "shutdown" => {
                self.arret = true;
                Ok(J::Nul)
            }
            "textDocument/completion" => Ok(self.completer(&params).unwrap_or(J::Nul)),
            "textDocument/hover" => Ok(self.survoler(&params).unwrap_or(J::Nul)),
            "textDocument/definition" => Ok(self.definir(&params).unwrap_or(J::Nul)),
            "textDocument/references" => Ok(self.references(&params).unwrap_or(J::Nul)),
            "textDocument/documentSymbol" => Ok(self.plan(&params).unwrap_or(J::Nul)),
            "textDocument/formatting" => self.formater(&params),
            "textDocument/rename" => self.renommer(&params),
            _ => {
                let erreur = J::Objet(vec![
                    ("code", J::Brut("-32601".into())),
                    ("message", texte(format!("méthode inconnue : {methode}"))),
                ]);
                self.envoyer(vec![("id", id), ("error", erreur)]);
                return None;
            }
        };
        let reponse = match resultat {
            Ok(j) => ("result", j),
            Err(m) => {
                let code = ("code", J::Brut("-32803".into()));
                ("error", J::Objet(vec![code, ("message", texte(m))]))
            }
        };
        self.envoyer(vec![("id", id), reponse]);
        None
    }

    fn initialiser(&mut self, params: &Valeur) -> J {
        if let Some(Valeur::Booleen(types)) = champ(params, "initializationOptions.types") {
            self.types = types;
        }
        self.racine = champ_texte(params, "rootUri").and_then(|uri| vers_chemin(&uri));
        let oui = || J::Oui(true);
        let declencheurs = J::Liste(vec![texte(".")]);
        J::Objet(vec![
            (
                "capabilities",
                J::Objet(vec![
                    ("textDocumentSync", J::Nombre(1)),
                    (
                        "completionProvider",
                        J::Objet(vec![("triggerCharacters", declencheurs)]),
                    ),
                    ("hoverProvider", oui()),
                    ("definitionProvider", oui()),
                    ("referencesProvider", oui()),
                    ("documentSymbolProvider", oui()),
                    ("documentFormattingProvider", oui()),
                    ("renameProvider", oui()),
                ]),
            ),
            (
                "serverInfo",
                J::Objet(vec![
                    ("name", texte("feron")),
                    ("version", texte(env!("CARGO_PKG_VERSION"))),
                ]),
            ),
        ])
    }

    fn notification(&mut self, methode: &str, params: &Valeur) -> Option<i32> {
        match methode {
            "exit" => return Some(if self.arret { SUCCES } else { ECHEC }),
            "textDocument/didOpen" => {
                let uri = champ_texte(params, "textDocument.uri")?;
                let contenu = champ_texte(params, "textDocument.text")?;
                self.changer(uri, contenu);
            }
            "textDocument/didChange" => {
                let uri = champ_texte(params, "textDocument.uri")?;
                let Some(Valeur::Liste(changements)) = champ(params, "contentChanges") else {
                    return None;
                };
                let dernier = changements.0.borrow().last().cloned()?;
                self.changer(uri, champ_texte(&dernier, "text")?);
            }
            "textDocument/didSave" => {
                // Une bibliothèque a pu être installée entre-temps.
                self.connus.borrow_mut().clear();
                self.a_verifier.extend(self.documents.keys().cloned());
            }
            "textDocument/didClose" => {
                let uri = champ_texte(params, "textDocument.uri")?;
                self.documents.remove(&uri);
                self.a_verifier.remove(&uri);
                self.publier(uri, Vec::new());
            }
            _ => {}
        }
        None
    }

    fn changer(&mut self, uri: String, contenu: String) {
        let Some(chemin) = vers_chemin(&uri) else {
            return;
        };
        let symboles = Symboles::lire(&contenu);
        let ancien = self.documents.remove(&uri);
        let document = Document {
            symboles: symboles
                .ok()
                .or(ancien.map(|d| d.symboles))
                .unwrap_or_default(),
            uri: uri.clone(),
            chemin,
            texte: contenu,
        };
        self.documents.insert(uri, document);
        // Les autres fichiers ouverts peuvent importer celui-ci.
        self.a_verifier.extend(self.documents.keys().cloned());
    }

    fn publier(&mut self, uri: String, erreurs: Vec<J>) {
        let params = J::Objet(vec![
            ("uri", texte(uri)),
            ("diagnostics", J::Liste(erreurs)),
        ]);
        self.envoyer(vec![
            ("method", texte("textDocument/publishDiagnostics")),
            ("params", params),
        ]);
    }

    fn verifier(&mut self) {
        let reglages = Reglages {
            types: self.types,
            textes: self
                .documents
                .values()
                .map(|d| (d.chemin.clone(), d.texte.clone()))
                .collect(),
        };
        for uri in std::mem::take(&mut self.a_verifier) {
            let Some(document) = self.documents.get(&uri) else {
                continue;
            };
            let connus = |modules: &BTreeSet<String>| self.demander_a_python(modules);
            let erreurs: Vec<J> = verifier_avec(&document.chemin, &reglages, &connus)
                .map(|bilan| [bilan.details, bilan.conseils])
                .unwrap_or_default()
                .into_iter()
                .flatten()
                .filter(|(chemin, _)| *chemin == document.chemin)
                .flat_map(|(_, erreurs)| erreurs)
                .map(|e| diagnostic(&document.texte, &e))
                .collect();
            self.publier(uri, erreurs);
        }
    }

    fn demander_a_python(&self, modules: &BTreeSet<String>) -> Option<HashSet<String>> {
        let mut connus = self.connus.borrow_mut();
        let nouveaux: BTreeSet<String> = modules
            .iter()
            .filter(|m| !connus.contains_key(*m))
            .cloned()
            .collect();
        if !nouveaux.is_empty() {
            let trouves = (self.python)(&nouveaux)?;
            for module in nouveaux {
                let trouve = trouves.contains(&module);
                connus.insert(module, trouve);
            }
        }
        let trouves = modules.iter().filter(|m| connus.get(*m) == Some(&true));
        Some(trouves.cloned().collect())
    }

    fn document(&self, params: &Valeur) -> Option<&Document> {
        self.documents
            .get(&champ_texte(params, "textDocument.uri")?)
    }

    /// Nom sous le curseur.
    fn nom(&self, params: &Valeur) -> Option<(&Document, &Occurrence)> {
        let document = self.document(params)?;
        let (ligne, colonne) = document.place(params)?;
        Some((document, document.symboles.sous(ligne, colonne)?))
    }

    /// Texte et symboles d'un module écrit en Feron.
    fn module(&self, depuis: &Document, module: &str) -> Option<(PathBuf, String, Symboles)> {
        let voisin = depuis.chemin.parent();
        let projet = Some(racine_des_tests(&depuis.chemin));
        let trouves = [voisin, projet].map(|d| trouver(d, Some(&depuis.chemin), module));
        let chemin = trouves.into_iter().flatten().flatten().next()?;
        let ouvert = self.documents.values().find(|d| d.chemin == chemin);
        let contenu = match ouvert {
            Some(d) => d.texte.clone(),
            None => String::from_utf8(fournis::lire(&chemin).ok()?).ok()?,
        };
        let symboles = Symboles::lire(&contenu).ok()?;
        Some((chemin, contenu, symboles))
    }

    fn completer(&self, params: &Valeur) -> Option<J> {
        let document = self.document(params)?;
        let (ligne, colonne) = document.place(params)?;
        let avant: String = document.ligne(ligne).chars().take(colonne - 1).collect();
        let est_lettre = |c: char| c.is_alphanumeric() || c == '_';
        let debut = avant.trim_end_matches(est_lettre);
        let s = &document.symboles;
        if let Some(avant_point) = debut.strip_suffix('.') {
            let objet = avant_point;
            let objet = &objet[objet.trim_end_matches(est_lettre).len()..];
            let import = s
                .imports
                .iter()
                .find(|i| i.nom == objet && i.membre.is_none());
            return Some(J::Liste(match import {
                Some(import) => self.membres_du_module(document, import),
                None => self
                    .membres_de_sa_classe(document, ligne, avant_point)
                    .unwrap_or_else(|| membres_d_un_objet(s, objet)),
            }));
        }
        let mut choix: Vec<J> = s
            .visibles(s.portee_a(ligne))
            .into_iter()
            .map(|o| {
                let detail = match o.ecrite {
                    Some(Sorte::Fonction | Sorte::Classe) => {
                        entete(document.ligne(o.etendue.ligne))
                    }
                    _ => String::new(),
                };
                proposition(&o.nom, sorte_lsp(o.ecrite), detail, "")
            })
            .collect();
        for f in Interne::TOUTES
            .into_iter()
            .filter(|f| !f.nom().contains('.'))
        {
            let (signature, aide) = decrire(f.nom()).unwrap_or((f.nom(), ""));
            choix.push(proposition(f.nom(), 3, signature.into(), aide));
        }
        choix.extend(vocabulaire::mots().map(|t| proposition(t.mot, 14, t.syntaxe.into(), t.sens)));
        if avant.trim_start().starts_with("importer ") || avant.trim_start().starts_with("depuis ")
        {
            choix.extend(
                fournis::noms().map(|m| proposition(m, 9, "module fourni avec Feron".into(), "")),
            );
        }
        Some(J::Liste(choix))
    }

    /// Les membres de l'objet écrit avant le point, si l'on trouve sa classe.
    fn membres_de_sa_classe(
        &self,
        document: &Document,
        ligne: usize,
        avant_point: &str,
    ) -> Option<Vec<J>> {
        let objet = objet_ecrit(avant_point)?;
        let mut ouverts = self.ouverts();
        // Une parenthèse pas encore refermée : le reste du fichier suffit.
        if Symboles::lire(&document.texte).is_err() {
            let texte = sans_la_ligne(&document.texte, ligne);
            ouverts.insert(document.chemin.clone(), texte);
        }
        let demande = Demande {
            chemin: &document.chemin,
            ligne,
            colonne: 0,
            nouveau: "",
            racine: self.racine.as_deref(),
            ouverts: &ouverts,
        };
        let vus = renommage::membres_de(&demande, &objet)?;
        let vus = vus.into_iter().map(|m| {
            let sorte = if m.methode { 2 } else { 5 };
            proposition(&m.nom, sorte, m.ecrit, "")
        });
        Some(vus.collect())
    }

    fn membres_du_module(&self, document: &Document, import: &Import) -> Vec<J> {
        let mut choix: Vec<J> = fournis::natives(&import.module)
            .map(|(nom, _)| proposition(nom, 3, format!("{}.{nom}", import.module), ""))
            .collect();
        if let Some((_, contenu, s)) = self.module(document, &import.module) {
            choix.extend(s.visibles(0).into_iter().map(|o| {
                let detail = entete(ligne_de(&contenu, o.etendue.ligne));
                proposition(&o.nom, sorte_lsp(o.ecrite), detail, "")
            }));
        }
        choix
    }

    fn survoler(&self, params: &Valeur) -> Option<J> {
        let document = self.document(params)?;
        let (ligne, colonne) = document.place(params)?;
        let s = &document.symboles;
        let membre = s.membres.iter().find(|m| contient(m.place, ligne, colonne));
        let contenu = if let Some(Membre { voisin, nom, .. }) = membre {
            let import = s
                .imports
                .iter()
                .find(|i| i.nom == *voisin && i.membre.is_none());
            match import {
                Some(import) => self.presenter_membre(document, &import.module, nom)?,
                None => presenter(decrire_methode(nom)?),
            }
        } else {
            let Some(o) = s.sous(ligne, colonne) else {
                return Some(bulle(expliquer_mot(&document.texte, ligne, colonne)?));
            };
            let import = s.imports.iter().find(|i| i.nom == o.nom);
            match (s.definition(o), import) {
                (None, _) => presenter(decrire(&o.nom)?),
                (Some(_), Some(import)) => match &import.membre {
                    Some(membre) => self.presenter_membre(document, &import.module, membre)?,
                    None => format!("```feron\nimporter {}\n```", import.module),
                },
                (Some(d), None) => commentee(&document.texte, d),
            }
        };
        Some(bulle(contenu))
    }

    fn presenter_membre(&self, document: &Document, module: &str, nom: &str) -> Option<String> {
        if fournis::natives(module).any(|(n, _)| n == nom) {
            return Some(format!(
                "```feron\n{module}.{nom}(...)\n```\nFonction fournie avec Feron."
            ));
        }
        let (_, contenu, s) = self.module(document, module)?;
        let d = s
            .occurrences
            .iter()
            .find(|o| o.portee == 0 && o.ecrite.is_some() && o.nom == nom)?;
        Some(commentee(&contenu, d))
    }

    fn definir(&self, params: &Valeur) -> Option<J> {
        let document = self.document(params)?;
        let (ligne, colonne) = document.place(params)?;
        let s = &document.symboles;
        let membre = s.membres.iter().find(|m| contient(m.place, ligne, colonne));
        let (module, nom) = if let Some(Membre { voisin, nom, .. }) = membre {
            let i = s
                .imports
                .iter()
                .find(|i| i.nom == *voisin && i.membre.is_none())?;
            (&i.module, Some(nom.as_str()))
        } else {
            let o = s.sous(ligne, colonne)?;
            let d = s.definition(o)?;
            match s.imports.iter().find(|i| i.nom == o.nom) {
                Some(i) => (&i.module, i.membre.as_deref()),
                None => {
                    return Some(J::Objet(vec![
                        ("uri", texte(document.uri.as_str())),
                        ("range", document.zone(d.etendue)),
                    ]))
                }
            }
        };
        let (chemin, contenu, s) = self.module(document, module)?;
        // Un module fourni est dans l'exécutable : il n'y a rien à ouvrir.
        if fournis::module(&chemin).is_some() {
            return None;
        }
        let etendue = match nom {
            Some(nom) => {
                let trouve = |o: &&Occurrence| o.portee == 0 && o.ecrite.is_some() && o.nom == nom;
                s.occurrences.iter().find(trouve)?.etendue
            }
            None => Etendue::nouvelle(1, 1, 1),
        };
        Some(J::Objet(vec![
            ("uri", texte(vers_uri(&chemin))),
            ("range", zone(&contenu, etendue)),
        ]))
    }

    /// Les emplois dans tout le projet, ou dans ce seul fichier quand le nom
    /// ne se suit pas avec certitude.
    fn references(&self, params: &Valeur) -> Option<J> {
        let place = |uri: &str, zone: J| J::Objet(vec![("uri", texte(uri)), ("range", zone)]);
        let document = self.document(params)?;
        let (ligne, colonne) = document.place(params)?;
        let trouves = renommage::emplois(&Demande {
            chemin: &document.chemin,
            ligne,
            colonne,
            nouveau: "",
            racine: self.racine.as_deref(),
            ouverts: &self.ouverts(),
        });
        let Ok(mut trouves) = trouves else {
            let (_, o) = self.nom(params)?;
            let ici = document.symboles.memes(o).into_iter();
            let places = ici.map(|o| place(&document.uri, document.zone(o.etendue)));
            return Some(J::Liste(places.collect()));
        };
        // Le fichier regardé vient en premier.
        trouves.sort_by_key(|c| !meme_fichier(&c.chemin, &document.chemin));
        let places = trouves.iter().flat_map(|c| {
            let uri = self.uri_de(&c.chemin);
            let zones = c.places.iter().map(|e| zone(&c.texte, *e));
            zones.map(|z| place(&uri, z)).collect::<Vec<_>>()
        });
        Some(J::Liste(places.collect()))
    }

    /// Textes en cours d'écriture dans l'éditeur.
    fn ouverts(&self) -> HashMap<PathBuf, String> {
        let documents = self.documents.values();
        documents
            .map(|d| (d.chemin.clone(), d.texte.clone()))
            .collect()
    }

    /// Adresse d'un fichier, telle que l'éditeur l'a donnée s'il est ouvert.
    fn uri_de(&self, chemin: &Path) -> String {
        let mut documents = self.documents.values();
        let ouvert = documents.find(|d| meme_fichier(&d.chemin, chemin));
        ouvert.map_or_else(|| vers_uri(chemin), |d| d.uri.clone())
    }

    fn plan(&self, params: &Valeur) -> Option<J> {
        let document = self.document(params)?;
        let s = &document.symboles;
        let mut enfants = BTreeMap::<Option<usize>, Vec<usize>>::new();
        for (rang, portee) in s.portees.iter().enumerate() {
            if let Some(d) = portee.definition {
                let parent = Some(s.occurrences[d].portee).filter(|p| *p > 0);
                enfants.entry(parent).or_default().push(rang);
            }
        }
        Some(J::Liste(symboles(document, &enfants, None)))
    }

    fn formater(&self, params: &Valeur) -> Result<J, String> {
        let document = self.document(params).ok_or("document inconnu")?;
        let nouveau = formater(&document.texte).map_err(|e| e.message)?;
        if nouveau == document.texte {
            return Ok(J::Liste(Vec::new()));
        }
        let lignes = document.texte.split('\n').count();
        let tout = J::Objet(vec![
            ("start", position("", 1, 1)),
            (
                "end",
                J::Objet(vec![
                    ("line", J::Nombre(lignes)),
                    ("character", J::Nombre(0)),
                ]),
            ),
        ]);
        Ok(J::Liste(vec![J::Objet(vec![
            ("range", tout),
            ("newText", texte(nouveau)),
        ])]))
    }

    /// Renomme une variable, une fonction ou une classe dans tout le projet.
    fn renommer(&self, params: &Valeur) -> Result<J, String> {
        let nouveau = champ_texte(params, "newName").ok_or("nouveau nom manquant")?;
        let document = self.document(params).ok_or("document inconnu")?;
        let (ligne, colonne) = document.place(params).ok_or("place inconnue")?;
        let changements = renommage::renommer(&Demande {
            chemin: &document.chemin,
            ligne,
            colonne,
            nouveau: &nouveau,
            racine: self.racine.as_deref(),
            ouverts: &self.ouverts(),
        })?;
        let fichiers = changements.into_iter().map(|c| {
            let uri = self.uri_de(&c.chemin);
            let places = c.places.iter().map(|e| {
                J::Objet(vec![
                    ("range", zone(&c.texte, *e)),
                    ("newText", texte(nouveau.trim())),
                ])
            });
            (uri, J::Liste(places.collect()))
        });
        let fichiers = J::Table(fichiers.collect());
        Ok(J::Objet(vec![("changes", fichiers)]))
    }
}

fn diagnostic(contenu: &str, e: &Erreur) -> J {
    let message = match &e.aide {
        Some(aide) => format!("{}\naide : {aide}", e.message),
        None => e.message.clone(),
    };
    J::Objet(vec![
        ("range", zone(contenu, e.etendue)),
        (
            "severity",
            J::Nombre(match e.genre {
                crate::erreurs::Genre::Avertissement => 2,
                _ => 1,
            }),
        ),
        ("source", texte("feron")),
        ("code", texte(e.genre.to_string())),
        ("message", texte(message)),
    ])
}

fn symboles(
    d: &Document,
    enfants: &BTreeMap<Option<usize>, Vec<usize>>,
    de: Option<usize>,
) -> Vec<J> {
    let mut liste = Vec::new();
    for rang in enfants.get(&de).into_iter().flatten() {
        let portee = &d.symboles.portees[*rang];
        let Some(o) = portee.definition.map(|p| &d.symboles.occurrences[p]) else {
            continue;
        };
        let fin = portee.derniere_ligne.max(o.etendue.ligne);
        let longueur = d.ligne(fin).chars().count();
        let interieurs = symboles(d, enfants, Some(*rang));
        liste.push(J::Objet(vec![
            ("name", texte(o.nom.as_str())),
            ("detail", texte(entete(d.ligne(o.etendue.ligne)))),
            ("kind", J::Nombre(if portee.classe { 5 } else { 12 })),
            (
                "range",
                J::Objet(vec![
                    ("start", position(&d.texte, o.etendue.ligne, 1)),
                    ("end", position(&d.texte, fin, longueur + 1)),
                ]),
            ),
            ("selectionRange", d.zone(o.etendue)),
            ("children", J::Liste(interieurs)),
        ]));
    }
    liste
}

fn sorte_lsp(sorte: Option<Sorte>) -> usize {
    match sorte {
        Some(Sorte::Fonction) => 3,
        Some(Sorte::Classe) => 7,
        Some(Sorte::Module) => 9,
        _ => 6,
    }
}

fn proposition(nom: &str, sorte: usize, detail: String, aide: &str) -> J {
    let mut champs = vec![("label", texte(nom)), ("kind", J::Nombre(sorte))];
    if !detail.is_empty() {
        champs.push(("detail", texte(detail)));
    }
    if !aide.is_empty() {
        champs.push(("documentation", texte(aide)));
    }
    // « enumerer » trouve « énumérer » : l'éditeur cherche dans les deux.
    let simple = sans_accents(nom);
    if simple != nom {
        champs.push(("filterText", texte(format!("{nom} {simple}"))));
    }
    J::Objet(champs)
}

/// L'objet écrit juste avant un point : `a.b`, `Livre()` pour un appel,
/// `livres[]` pour un élément. Rien pour une autre expression.
fn objet_ecrit(avant: &str) -> Option<String> {
    let mut nom = avant;
    let mut suite = "";
    for (ouvrante, fermante, marque) in [('(', ')', "()"), ('[', ']', "[]")] {
        if avant.ends_with(fermante) {
            let mut profondeur = 0;
            let debut = avant.char_indices().rev().find(|(_, c)| {
                profondeur += i32::from(*c == fermante) - i32::from(*c == ouvrante);
                profondeur == 0
            });
            (nom, suite) = (&avant[..debut?.0], marque);
        }
    }
    let reste = nom.trim_end_matches(|c: char| c.is_alphanumeric() || c == '_' || c == '.');
    let nom = &nom[reste.len()..];
    let commence = |p: &str| p.starts_with(|c: char| c.is_alphabetic() || c == '_');
    nom.split('.')
        .all(commence)
        .then(|| format!("{nom}{suite}"))
}

/// Le même texte, avec une instruction vide à la place d'une ligne.
fn sans_la_ligne(source: &str, ligne: usize) -> String {
    let lignes = source.split('\n').enumerate().map(|(i, l)| {
        if i + 1 != ligne {
            return l.to_string();
        }
        let retrait = l.len() - l.trim_start().len();
        format!("{}rien", &l[..retrait])
    });
    lignes.collect::<Vec<_>>().join("\n")
}

/// Méthodes de Feron, et membres déjà employés avec cet objet.
fn membres_d_un_objet(s: &Symboles, objet: &str) -> Vec<J> {
    let mut noms: BTreeSet<&str> = BTreeSet::new();
    for m in &s.membres {
        if m.voisin == objet && Methode::depuis_nom(&m.nom).is_none() {
            noms.insert(&m.nom);
        }
    }
    if objet == "soi" {
        let membres = s.occurrences.iter();
        noms.extend(
            membres
                .filter(|o| o.ecrite.is_some() && s.portees[o.portee].classe)
                .map(|o| o.nom.as_str()),
        );
    }
    let mut choix: Vec<J> = noms
        .into_iter()
        .map(|n| proposition(n, 5, String::new(), ""))
        .collect();
    choix.extend(Methode::TOUTES.into_iter().map(|m| {
        let (signature, aide) = decrire_methode(m.nom()).unwrap_or((m.nom(), ""));
        proposition(m.nom(), 2, signature.into(), aide)
    }));
    choix
}

/// Première ligne d'une définition, sans son « : ».
fn entete(ligne: &str) -> String {
    ligne.trim().trim_end_matches(':').to_string()
}

fn presenter((signature, aide): (&str, &str)) -> String {
    format!("```feron\n{signature}\n```\n{aide}")
}

/// Ligne d'une définition, avec les commentaires qui la précèdent.
fn commentee(contenu: &str, d: &Occurrence) -> String {
    let mut commentaires = Vec::new();
    let mut ligne = d.etendue.ligne;
    while ligne > 1 {
        ligne -= 1;
        match ligne_de(contenu, ligne).trim().strip_prefix('#') {
            Some(suite) => commentaires.insert(0, suite.trim().to_string()),
            None => break,
        }
    }
    let extrait = entete(ligne_de(contenu, d.etendue.ligne));
    format!("```feron\n{extrait}\n```\n{}", commentaires.join("\n"))
}

/// Écriture et rôle d'une fonction fournie.
fn decrire(nom: &str) -> Option<(&'static str, &'static str)> {
    Some(match nom {
        "afficher" => (
            "afficher(valeurs..., séparateur=\" \", fin=\"\\n\")",
            "Écrit des valeurs sur une ligne.",
        ),
        "demander" => (
            "demander(question)",
            "Lit une réponse au clavier. Renvoie un texte.",
        ),
        "longueur" => (
            "longueur(collection)",
            "Nombre d'éléments, ou de caractères.",
        ),
        "type" => ("type(valeur)", "Nom du type de la valeur."),
        "entier" => ("entier(valeur)", "Convertit en nombre entier."),
        "décimal" => ("décimal(valeur)", "Convertit en nombre à virgule."),
        "exact" => (
            "exact(texte)",
            "Nombre décimal exact, pour l'argent : exact(\"12.50\").",
        ),
        "texte" => ("texte(valeur)", "Convertit en texte."),
        "booléen" => ("booléen(valeur)", "Convertit en vrai ou faux."),
        "liste" => (
            "liste(collection)",
            "Crée une liste, vide ou avec ces éléments.",
        ),
        "tuple" => ("tuple(collection)", "Crée une suite qui ne change plus."),
        "dictionnaire" => (
            "dictionnaire(paires)",
            "Crée un dictionnaire, vide ou à partir de paires.",
        ),
        "intervalle" => (
            "intervalle(début, fin, pas)",
            "Suite d'entiers ; la fin n'en fait pas partie.",
        ),
        "minimum" => ("minimum(valeurs, clé=fonction)", "La plus petite valeur."),
        "maximum" => ("maximum(valeurs, clé=fonction)", "La plus grande valeur."),
        "somme" => ("somme(nombres)", "Total des nombres."),
        "arrondir" => (
            "arrondir(nombre, chiffres, arrondi)",
            "Arrondit au nombre de décimales demandé.",
        ),
        "diviser" => (
            "diviser(a, b, décimales, arrondi)",
            "Quotient exact de deux nombres, arrondi au nombre de décimales demandé.",
        ),
        "absolu" => ("absolu(nombre)", "Le nombre sans son signe."),
        "échouer" => (
            "échouer(message)",
            "Signale une erreur, que « sauf » peut rattraper.",
        ),
        "trier" => (
            "trier(collection, clé=fonction, inverse=faux)",
            "Nouvelle liste, triée.",
        ),
        "énumérer" => ("énumérer(collection, départ)", "Paires (rang, élément)."),
        "associer" => ("associer(a, b, ...)", "Réunit les éléments de même rang."),
        "est_un" => ("est_un(valeur, type)", "Vrai si la valeur est de ce type."),
        "même_objet" => (
            "même_objet(a, b)",
            "Vrai si a et b sont un seul et même objet ; s'écrit aussi : a est b.",
        ),
        "copier" => (
            "copier(valeur)",
            "Nouvel objet, liste ou dictionnaire, avec le même contenu.",
        ),
        "propriété" => ("@propriété", "La méthode se lit comme un attribut."),
        "statique" => ("@statique", "La méthode ne reçoit pas l'objet."),
        "de_classe" => ("@de_classe", "La méthode reçoit la classe."),
        "attendre" => (
            "attendre tâche",
            "Attend le résultat d'une fonction asynchrone (avec Python).",
        ),
        "ouvrir" => (
            "ouvrir(chemin, mode)",
            "Ouvre un fichier (avec Python). Sans Python : importer fichiers.",
        ),
        "quitter" => ("quitter(code)", "Termine le programme."),
        _ => return None,
    })
}

fn decrire_methode(nom: &str) -> Option<(&'static str, &'static str)> {
    Some(match nom {
        "ajouter" => ("liste.ajouter(valeur)", "Ajoute la valeur à la fin."),
        "insérer" => ("liste.insérer(rang, valeur)", "Place la valeur à ce rang."),
        "retirer" => (
            "collection.retirer(rang ou clé)",
            "Retire un élément et le renvoie.",
        ),
        "position" => (
            "collection.position(valeur)",
            "Rang de la première place où elle se trouve.",
        ),
        "compter" => (
            "collection.compter(valeur)",
            "Nombre de fois où elle s'y trouve.",
        ),
        "copier" => (
            "collection.copier()",
            "Nouvelle collection avec les mêmes éléments.",
        ),
        "inverser" => ("liste.inverser()", "Retourne l'ordre de la liste."),
        "trier" => (
            "liste.trier(clé=fonction, inverse=faux)",
            "Trie la liste elle-même.",
        ),
        "clés" => ("dictionnaire.clés()", "Liste des clés."),
        "valeurs" => ("dictionnaire.valeurs()", "Liste des valeurs."),
        "éléments" => ("dictionnaire.éléments()", "Liste des paires (clé, valeur)."),
        "obtenir" => (
            "dictionnaire.obtenir(clé, défaut)",
            "La valeur, ou le défaut si la clé est absente.",
        ),
        "majuscules" => ("texte.majuscules()", "Le texte en majuscules."),
        "minuscules" => ("texte.minuscules()", "Le texte en minuscules."),
        "séparer" => ("texte.séparer(séparateur)", "Liste des morceaux."),
        "joindre" => (
            "séparateur.joindre(textes)",
            "Réunit des textes en un seul.",
        ),
        "remplacer" => ("texte.remplacer(ancien, nouveau)", "Remplace partout."),
        "nettoyer" => (
            "texte.nettoyer()",
            "Retire les espaces du début et de la fin.",
        ),
        "commence_par" => (
            "texte.commence_par(début)",
            "Vrai si le texte commence ainsi.",
        ),
        "finit_par" => ("texte.finit_par(fin)", "Vrai si le texte finit ainsi."),
        _ => return None,
    })
}

fn bulle(contenu: String) -> J {
    let contenu = J::Objet(vec![("kind", texte("markdown")), ("value", texte(contenu))]);
    J::Objet(vec![("contents", contenu)])
}

/// Sens d'un mot du langage, tiré du catalogue.
fn expliquer_mot(contenu: &str, ligne: usize, colonne: usize) -> Option<String> {
    let ligne: Vec<char> = contenu
        .lines()
        .nth(ligne.checked_sub(1)?)?
        .chars()
        .collect();
    let lettre = |c: &char| c.is_alphanumeric() || *c == '_';
    let ici = colonne.checked_sub(1)?.min(ligne.len());
    let debut = ici - ligne[..ici].iter().rev().take_while(|c| lettre(c)).count();
    let suite: String = ligne[debut..].iter().collect();
    let mot: String = suite.chars().take_while(lettre).collect();
    // « pas dans » passe avant « pas » : la forme la plus longue l'emporte.
    let t = vocabulaire::mots()
        .filter(|t| suite.starts_with(t.mot) && t.mot.split([' ', '\'']).next() == Some(&*mot))
        .max_by_key(|t| t.mot.len())?;
    Some(format!("```feron\n{}\n```\n{}", t.syntaxe, t.sens))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn adresses_des_fichiers() {
        let chemin = if cfg!(windows) {
            r"d:\Mes Projets\été.fe"
        } else {
            "/home/a b/été.fe"
        };
        let uri = vers_uri(Path::new(chemin));
        assert!(!uri.contains(' '), "{uri}");
        assert_eq!(vers_chemin(&uri), Some(chemin.into()));
        assert_eq!(vers_chemin("untitled:Sans-titre"), None);
    }

    #[test]
    fn l_objet_avant_un_point() {
        for (avant, objet) in [
            ("    livre", Some("livre")),
            ("afficher(soi.livre", Some("soi.livre")),
            ("x = Livre(\"a\", f(1))", Some("Livre()")),
            ("si livres[i + 1]", Some("livres[]")),
            ("\"texte\"", None),
            ("12", None),
            ("f(1)(2)", None),
            ("a[0].b", None),
            (")", None),
            ("", None),
        ] {
            assert_eq!(objet_ecrit(avant).as_deref(), objet, "{avant}");
        }
        assert_eq!(sans_la_ligne("a\n  b(\nc", 2), "a\n  rien\nc");
    }

    #[test]
    fn les_mots_du_langage_sont_expliques() {
        let texte = "si x pas dans y:\n    renvoyer 1\n";
        let mot = |ligne, colonne| expliquer_mot(texte, ligne, colonne).unwrap_or_default();
        assert!(mot(1, 1).starts_with("```feron\nsi "), "{}", mot(1, 1));
        assert!(mot(1, 7).contains("pas dans"), "{}", mot(1, 7));
        assert!(mot(2, 8).contains("renvoyer"), "{}", mot(2, 8));
        assert_eq!(mot(1, 4), "");
        assert_eq!(expliquer_mot(texte, 9, 9), None);
    }

    #[test]
    fn tout_ce_que_feron_fournit_est_decrit() {
        for f in Interne::TOUTES
            .into_iter()
            .filter(|f| !f.nom().contains('.'))
        {
            assert!(decrire(f.nom()).is_some(), "{}", f.nom());
        }
        for m in Methode::TOUTES {
            assert!(decrire_methode(m.nom()).is_some(), "{}", m.nom());
        }
    }
}
