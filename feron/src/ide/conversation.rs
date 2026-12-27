//! Parler avec l'assistant d'une extension, dans un panneau à droite du code.
//!
//! Chaque message lance le programme de l'extension, qui lit la demande sur son
//! entrée et répond par des lignes JSON, celles de `claude -p --output-format
//! stream-json`. Le numéro de conversation qu'il donne relie les messages.

use super::extensions::{trouver, Echange, Resultat};
use super::relecture::{Depart, Retouche};
use super::{est_un_programme, Apres, Commande, Ide};
use ecran::Moteur;
use feron::dialogue::{champ_liste, champ_oui, champ_texte, comprendre};
use feron::valeurs::Valeur;
use std::path::{Path, PathBuf};

/// Propos gardés dans le fil ; les plus anciens s'en vont.
const PROPOS_MAX: usize = 300;

#[derive(Clone, PartialEq, Debug)]
pub enum Propos {
    Moi(String),
    Lui(String),
    /// Ce que l'assistant fait, et le fichier concerné.
    Geste(String, Option<PathBuf>),
    Note(String),
    Faute(String),
}

pub struct Conversation {
    /// L'extension avec qui l'on parle.
    pub id: String,
    pub fil: Vec<Propos>,
    /// La réponse en train de s'écrire.
    pub en_cours: String,
    pub saisie: String,
    /// Rang du mode choisi : ce que l'assistant a le droit de faire.
    pub mode: usize,
    /// Dire quel fichier est ouvert.
    pub joindre: bool,
    session: Option<String>,
    commande: Option<Commande>,
    /// Début d'une ligne dont la fin n'est pas arrivée.
    reste: String,
    fautes: String,
    repondu: bool,
    /// Le projet avant la réponse en cours.
    depart: Option<Depart>,
    /// Fichiers changés, à garder ou à annuler.
    pub retouches: Vec<Retouche>,
}

impl Conversation {
    pub fn nouvelle(id: &str) -> Self {
        Self {
            id: id.into(),
            fil: Vec::new(),
            en_cours: String::new(),
            saisie: String::new(),
            mode: 0,
            joindre: true,
            session: None,
            commande: None,
            reste: String::new(),
            fautes: String::new(),
            repondu: false,
            depart: None,
            retouches: Vec::new(),
        }
    }

    pub fn attend(&self) -> bool {
        self.commande.is_some()
    }

    fn noter(&mut self, p: Propos) {
        self.fil.push(p);
        let trop = self.fil.len().saturating_sub(PROPOS_MAX);
        self.fil.drain(..trop);
    }

    /// Ce qui était en train de s'écrire devient un propos entier.
    fn poser_la_reponse(&mut self) {
        let dit = std::mem::take(&mut self.en_cours);
        if !dit.trim().is_empty() {
            self.noter(Propos::Lui(dit));
        }
    }

    fn compter_les_retouches(&mut self, dossier: &Path) {
        if let Some(d) = self.depart.take() {
            self.retouches = d.comparer(dossier);
        }
    }

    /// Relève ce que l'assistant a écrit. Vrai s'il y a du neuf.
    fn vivre(&mut self, dossier: &Path) -> bool {
        let Some(c) = &mut self.commande else {
            return false;
        };
        // La fin d'abord : tout ce qui la précède est alors déjà arrivé.
        let (ecrit, code) = c.recevoir();
        self.fautes.push_str(&c.fautes());
        self.reste.push_str(&ecrit);
        while let Some(fin) = self.reste.find('\n') {
            let ligne: String = self.reste.drain(..=fin).collect();
            self.entendre(&ligne, dossier);
        }
        let Some(code) = code else {
            return !ecrit.is_empty();
        };
        let ligne = std::mem::take(&mut self.reste);
        self.entendre(&ligne, dossier);
        self.commande = None;
        self.compter_les_retouches(dossier);
        self.poser_la_reponse();
        if !self.repondu {
            let dit = self.fautes.trim();
            self.noter(Propos::Faute(match dit.is_empty() {
                true => format!("L'assistant s'est arrêté sans répondre (code {code})."),
                false => dit.to_string(),
            }));
        }
        true
    }

    /// Comprend une ligne de l'assistant. Une ligne inconnue ne gêne pas : son
    /// format gagne des cas d'une version à l'autre.
    fn entendre(&mut self, ligne: &str, dossier: &Path) {
        let Some(v) = comprendre(ligne.trim()) else {
            return;
        };
        if let Some(s) = champ_texte(&v, "session_id") {
            self.session = Some(s);
        }
        // Un travail confié à un autre assistant ne se mêle pas au fil.
        if champ_texte(&v, "parent_tool_use_id").is_some() {
            return;
        }
        match champ_texte(&v, "type").as_deref() {
            Some("stream_event") => {
                if champ_texte(&v, "event.delta.type").as_deref() == Some("text_delta") {
                    let dit = champ_texte(&v, "event.delta.text").unwrap_or_default();
                    self.en_cours.push_str(&dit);
                }
            }
            Some("assistant") => {
                for b in champ_liste(&v, "message.content") {
                    match champ_texte(&b, "type").as_deref() {
                        Some("text") => {
                            // Le texte entier remplace ses morceaux.
                            self.en_cours = champ_texte(&b, "text").unwrap_or_default();
                            self.poser_la_reponse();
                        }
                        Some("tool_use") => {
                            self.poser_la_reponse();
                            self.noter(geste(&b, dossier));
                        }
                        _ => {}
                    }
                }
            }
            Some("result") => {
                self.repondu = true;
                self.poser_la_reponse();
                self.conclure(&v);
            }
            _ => {}
        }
    }

    fn conclure(&mut self, v: &Valeur) {
        let dit = champ_texte(v, "result").unwrap_or_default();
        let deja = matches!(self.fil.last(), Some(Propos::Lui(t)) if t.trim() == dit.trim());
        if champ_oui(v, "is_error") {
            if deja {
                self.fil.pop();
            }
            let raison = match champ_liste(v, "errors").first() {
                Some(Valeur::Texte(t)) if dit.is_empty() => t.to_string(),
                _ if dit.is_empty() => "L'assistant n'a pas pu finir.".into(),
                _ => dit,
            };
            self.noter(Propos::Faute(raison));
        } else if !dit.trim().is_empty() {
            // Une réponse arrivée sans ses morceaux.
            let depuis = self.fil.iter().rposition(|p| matches!(p, Propos::Moi(_)));
            let suite = &self.fil[depuis.map_or(0, |i| i + 1)..];
            if !suite.iter().any(|p| matches!(p, Propos::Lui(_))) {
                self.noter(Propos::Lui(dit));
            }
        }
        let mut refus: Vec<String> = champ_liste(v, "permission_denials")
            .iter()
            .filter_map(|r| champ_texte(r, "tool_name"))
            .collect();
        refus.sort_unstable();
        refus.dedup();
        if !refus.is_empty() {
            self.noter(Propos::Note(format!(
                "Non fait, faute d'accord : {}. Dans son terminal, l'assistant peut vous le demander.",
                refus.join(", ")
            )));
        }
    }
}

/// Dit en français ce que fait un outil de l'assistant.
fn geste(outil: &Valeur, dossier: &Path) -> Propos {
    let nom = champ_texte(outil, "name").unwrap_or_default();
    let avec = |c: &str| champ_texte(outil, &format!("input.{c}"));
    let chemin = avec("file_path")
        .or_else(|| avec("notebook_path"))
        .map(PathBuf::from);
    let court = chemin.as_ref().map(|c| {
        let c = c.strip_prefix(dossier).unwrap_or(c);
        c.display().to_string()
    });
    let vers = court.unwrap_or_default();
    let premier = |t: String| t.lines().next().unwrap_or_default().to_string();
    let dit = match nom.as_str() {
        "Read" => format!("Lit {vers}"),
        "Edit" | "MultiEdit" | "NotebookEdit" => format!("Modifie {vers}"),
        "Write" => format!("Écrit {vers}"),
        "Grep" | "WebSearch" => {
            let quoi = avec("pattern").or_else(|| avec("query"));
            format!("Cherche « {} »", premier(quoi.unwrap_or_default()))
        }
        "Glob" => format!(
            "Cherche les fichiers {}",
            avec("pattern").unwrap_or_default()
        ),
        "Bash" | "PowerShell" => {
            format!("Lance {}", premier(avec("command").unwrap_or_default()))
        }
        "WebFetch" => format!("Lit {}", avec("url").unwrap_or_default()),
        autre => format!("Se sert de {autre}"),
    };
    Propos::Geste(dit, chemin)
}

// --------------------------------------------------------------- Mise en page

/// Une partie d'une réponse, écrite en Markdown.
#[derive(PartialEq, Debug)]
pub enum Morceau {
    Texte(String),
    Titre(String),
    /// Retrait, signe, texte.
    Puce(usize, String, String),
    /// Langage, programme.
    Code(String, String),
}

/// Sépare une réponse en morceaux. Une partie de code encore ouverte est du
/// code : la réponse se lit pendant qu'elle s'écrit.
pub fn morceaux(t: &str) -> Vec<Morceau> {
    let mut b: Vec<Morceau> = Vec::new();
    let mut code: Option<(String, Vec<&str>)> = None;
    let mut suite = false;
    for ligne in t.lines() {
        let nu = ligne.trim();
        if let Some((langue, mut lignes)) = code.take() {
            if nu.starts_with("```") {
                b.push(Morceau::Code(langue, lignes.join("\n")));
            } else {
                lignes.push(ligne);
                code = Some((langue, lignes));
            }
            suite = false;
            continue;
        }
        if let Some(langue) = nu.strip_prefix("```") {
            code = Some((langue.trim().to_lowercase(), Vec::new()));
            continue;
        }
        if nu.is_empty() {
            suite = false;
            continue;
        }
        // Un tableau garde ses colonnes, en lettres de même largeur.
        if nu.starts_with('|') {
            match b.last_mut() {
                Some(Morceau::Code(l, t)) if l == "|" && suite => {
                    t.push('\n');
                    t.push_str(nu);
                }
                _ => b.push(Morceau::Code("|".into(), nu.into())),
            }
            suite = true;
            continue;
        }
        let dieses = nu.chars().take_while(|c| *c == '#').count();
        if (1..=6).contains(&dieses) && nu[dieses..].starts_with(' ') {
            b.push(Morceau::Titre(sans_signes(&nu[dieses..])));
            suite = false;
            continue;
        }
        let retrait = (ligne.len() - ligne.trim_start().len()) / 2;
        if let Some(t) = ["- ", "* ", "+ "].iter().find_map(|s| nu.strip_prefix(s)) {
            b.push(Morceau::Puce(retrait, "•".into(), sans_signes(t)));
            suite = true;
            continue;
        }
        let chiffres = nu.chars().take_while(char::is_ascii_digit).count();
        if let (1..=3, Some(t)) = (chiffres, nu[chiffres..].strip_prefix(". ")) {
            let numero = nu[..=chiffres].to_string();
            b.push(Morceau::Puce(retrait, numero, sans_signes(t)));
            suite = true;
            continue;
        }
        match b.last_mut() {
            Some(Morceau::Texte(t) | Morceau::Puce(_, _, t)) if suite => {
                t.push('\n');
                t.push_str(&sans_signes(nu));
            }
            _ => b.push(Morceau::Texte(sans_signes(nu))),
        }
        suite = true;
    }
    if let Some((langue, lignes)) = code {
        b.push(Morceau::Code(langue, lignes.join("\n")));
    }
    b
}

/// Retire les signes de mise en forme, sauf dans un extrait de code :
/// `a ** b` y garde ses étoiles.
fn sans_signes(t: &str) -> String {
    let t = t.trim();
    if t.matches('`').count() % 2 == 1 {
        return t.into();
    }
    let parts = t.split('`').enumerate();
    parts
        .map(|(i, p)| match i % 2 {
            0 => p.replace("**", ""),
            _ => p.to_string(),
        })
        .collect()
}

// ---------------------------------------------------------------- Dans l'IDE

impl Ide {
    /// L'extension avec qui l'on parle, et ce qu'elle décrit.
    pub fn interlocuteur(&self) -> Option<(&super::Extension, &Echange)> {
        let id = &self.causerie.as_ref()?.id;
        let e = self.extensions.iter().find(|e| e.id == *id)?;
        Some((e, e.conversation.as_ref()?))
    }

    /// Vrai si une extension installée sait parler.
    pub fn peut_causer(&self) -> bool {
        self.extensions.iter().any(|e| e.conversation.is_some())
    }

    /// Montre la conversation avec une extension, ou avec la première qui parle.
    pub(super) fn causer(&mut self, id: Option<&str>) {
        let parle =
            |e: &&super::Extension| e.conversation.is_some() && id.is_none_or(|id| e.id == id);
        let Some(vers) = self.extensions.iter().find(parle).map(|e| e.id.clone()) else {
            self.voir_cote(super::Cote::Extensions);
            return self.dire("Installez une extension qui converse, comme Claude Code");
        };
        let garde = self
            .causerie
            .as_ref()
            .is_some_and(|c| id.is_none() && self.interlocuteur().is_some() || c.id == vers);
        if !garde {
            self.causerie = Some(Conversation::nouvelle(&vers));
        }
        self.causerie_visible = true;
        self.apres.push(Apres::Champ("demande"));
        self.apres.push(Apres::FinDuFil);
    }

    pub(super) fn nouvelle_conversation(&mut self) {
        if let Some(c) = &mut self.causerie {
            // L'ancienne s'arrête avec le programme qui y répondait ; ce qu'il a
            // changé reste à relire.
            c.commande = None;
            c.compter_les_retouches(&self.dossier);
            *c = Conversation {
                retouches: std::mem::take(&mut c.retouches),
                mode: c.mode,
                joindre: c.joindre,
                saisie: std::mem::take(&mut c.saisie),
                ..Conversation::nouvelle(&c.id)
            };
            self.apres.push(Apres::Champ("demande"));
        }
    }

    pub(super) fn se_taire(&mut self) {
        if let Some(c) = self.causerie.as_mut().filter(|c| c.attend()) {
            c.commande = None;
            c.compter_les_retouches(&self.dossier);
            c.reste.clear();
            c.poser_la_reponse();
            c.noter(Propos::Note("Arrêté".into()));
            self.apres.push(Apres::Champ("demande"));
        }
    }

    /// Envoie ce qui est écrit dans le champ.
    pub(super) fn envoyer(&mut self) {
        let Some(c) = &self.causerie else { return };
        let demande = c.saisie.trim().to_string();
        if demande.is_empty() || c.attend() {
            return;
        }
        // L'assistant lit et change les fichiers d'un projet, pas ceux de toute
        // une session.
        if !self.ouvert {
            return self.dire("Ouvrez d'abord le dossier du projet");
        }
        // L'assistant lit les fichiers sur le disque.
        if !self.enregistrer_tout() {
            return self.dire("Un fichier ne s'enregistre pas : rien n'est envoyé");
        }
        // Ce qui n'a pas été jugé avant une nouvelle demande est gardé.
        let depart = Depart::retenir(&self.dossier);
        let lance = self.lancer_l_assistant(&demande);
        let Some(c) = &mut self.causerie else { return };
        match lance {
            Ok(commande) => {
                c.commande = Some(commande);
                c.saisie.clear();
                c.fautes.clear();
                c.repondu = false;
                c.noter(Propos::Moi(demande));
                c.retouches.clear();
                if depart.is_none() {
                    c.noter(Propos::Note(
                        "Ce projet est trop grand pour montrer ici ce que l'assistant change : le panneau des versions le montre.".into(),
                    ));
                }
                c.depart = depart;
            }
            // Ce qui est écrit reste dans le champ.
            Err(raison) => c.noter(Propos::Faute(raison)),
        }
        self.apres.push(Apres::FinDuFil);
    }

    fn lancer_l_assistant(&self, demande: &str) -> Result<Commande, String> {
        let (e, echange) = self
            .interlocuteur()
            .ok_or("cette extension n'est plus là")?;
        let c = self.causerie.as_ref().ok_or("aucune conversation")?;
        let mut mots = echange.arguments.clone();
        if let Some(m) = echange.modes.get(c.mode) {
            mots.extend(m.arguments.iter().cloned());
        }
        if let Some(s) = &c.session {
            mots.extend(echange.reprise.iter().map(|a| a.replace("{session}", s)));
        }
        let programme = match est_un_programme(Path::new(&echange.programme)) {
            true => {
                let f = e.dossier.join(&echange.programme);
                mots.insert(0, f.display().to_string());
                self.feron.clone()
            }
            false => trouver(&echange.programme)
                .ok_or(format!("« {} » n'est pas installé", echange.programme))?,
        };
        let texte = match self.piece_jointe().filter(|_| c.joindre) {
            Some((chemin, lignes)) => {
                let lignes = match lignes {
                    Some((a, b)) => format!(", lignes {a} à {b} choisies"),
                    None => String::new(),
                };
                format!(
                    "{demande}\n\n[Ouvert dans l'éditeur : {}{lignes}]",
                    chemin.display()
                )
            }
            None => demande.to_string(),
        };
        let mots: Vec<&str> = mots.iter().map(String::as_str).collect();
        Commande::demander(&programme, &mots, &self.dossier, texte)
            .map_err(|e| format!("impossible de lancer « {} » ({e})", echange.programme))
    }

    /// Le fichier ouvert, et les lignes choisies, à dire à l'assistant.
    pub fn piece_jointe(&self) -> Option<(PathBuf, Option<(usize, usize)>)> {
        let o = self.onglet()?;
        Some((o.chemin.clone(), self.choisies))
    }

    /// Ouvre l'assistant dans un terminal, si l'extension le prévoit.
    pub fn terminal_de_l_assistant(&self) -> Option<(String, usize)> {
        let (e, _) = self.interlocuteur()?;
        let n = e
            .ordres
            .iter()
            .position(|o| o.resultat == Resultat::Terminal)?;
        Some((e.id.clone(), n))
    }

    pub(super) fn vivre_avec_l_assistant(&mut self, m: &Moteur) -> bool {
        let Some(c) = &mut self.causerie else {
            return false;
        };
        let neuf = c.vivre(&self.dossier);
        if neuf {
            // Relire une réponse plus haut n'est pas dérangé par la suite.
            if m.a_la_fin("fil") {
                self.apres.push(Apres::FinDuFil);
            }
            if !c.attend() {
                self.relire_le_dossier();
            }
        }
        neuf
    }
}
