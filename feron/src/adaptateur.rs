//! `feron deboguer` : relie un éditeur à un programme en cours.
//!
//! Le dialogue suit le Debug Adapter Protocol, sur l'entrée et la sortie
//! standard. Le programme s'exécute dans un autre processus : il peut boucler,
//! échouer ou passer dans Python sans que l'éditeur perde son interlocuteur.
//! Il se connecte à une porte locale, avec un mot de passe à usage unique, et
//! répond lui-même aux questions posées pendant un arrêt
//! ([`crate::debogueur`]).

use crate::ast::{Action, Bloc};
use crate::commande::SUCCES;
use crate::debogueur::{complet, VARIABLE};
use crate::dialogue::{
    champ_liste, champ_nombre, champ_oui, champ_texte, comprendre, ecrire_message, lire_message,
    texte, J,
};
use crate::valeurs::Valeur;
use std::collections::{BTreeMap, BTreeSet};
use std::hash::{BuildHasher, Hasher, RandomState};
use std::io::{self, BufReader, Read, Write};
use std::net::{Shutdown, TcpListener, TcpStream};
use std::path::Path;
use std::process::{Child, ChildStdin, Command, Stdio};
use std::sync::mpsc::{channel, Sender};
use std::sync::{Arc, Mutex, PoisonError};
use std::time::Duration;

/// Temps laissé aux derniers textes d'un programme terminé.
const RESTE: Duration = Duration::from_millis(500);

enum Avis {
    Editeur(String),
    EditeurParti,
    Connecte(TcpStream),
    Programme(String),
    Ecrit(&'static str, String),
    Fini(i32),
}

struct Point {
    ligne: usize,
    condition: Option<String>,
}

struct Lancement {
    programme: String,
    arguments: Vec<String>,
    dossier: Option<String>,
    arret_au_debut: bool,
    sans_arret: bool,
}

struct Programme {
    enfant: Arc<Mutex<Child>>,
    clavier: Option<ChildStdin>,
}

struct Adaptateur {
    numero: usize,
    envoi: Sender<Avis>,
    points: BTreeMap<String, Vec<Point>>,
    erreurs: &'static str,
    lancement: Option<Lancement>,
    programme: Option<Programme>,
    lien: Option<TcpStream>,
    /// Vrai pendant un arrêt : le programme écoute les questions.
    arrete: bool,
    /// Pause demandée avant que le programme soit joignable.
    pause: bool,
}

/// Répond à l'éditeur jusqu'à la fin de la séance.
pub fn commander() -> i32 {
    let (envoi, avis) = channel();
    let editeur = envoi.clone();
    std::thread::spawn(move || {
        let mut entree = io::stdin().lock();
        while let Some(message) = lire_message(&mut entree) {
            if editeur.send(Avis::Editeur(message)).is_err() {
                return;
            }
        }
        let _ = editeur.send(Avis::EditeurParti);
    });
    let mut adaptateur = Adaptateur {
        numero: 0,
        envoi,
        points: BTreeMap::new(),
        erreurs: "aucune",
        lancement: None,
        programme: None,
        lien: None,
        arrete: false,
        pause: false,
    };
    while let Ok(avis) = avis.recv() {
        match avis {
            Avis::Editeur(message) => {
                if adaptateur.traiter(&message) {
                    return SUCCES;
                }
            }
            Avis::EditeurParti => {
                adaptateur.terminer();
                return SUCCES;
            }
            Avis::Connecte(lien) => adaptateur.connecter(lien),
            Avis::Programme(message) => adaptateur.relayer(&message),
            Avis::Ecrit(ou, ecrit) => adaptateur.evenement(
                "output",
                vec![("category", texte(ou)), ("output", texte(ecrit))],
            ),
            Avis::Fini(code) => {
                adaptateur.arrete = false;
                adaptateur.lien = None;
                adaptateur.programme = None;
                adaptateur.evenement("exited", vec![("exitCode", J::Brut(code.to_string()))]);
                adaptateur.evenement("terminated", Vec::new());
            }
        }
    }
    SUCCES
}

impl Adaptateur {
    fn envoyer(&mut self, json: &str) {
        self.numero += 1;
        // Un message du programme n'a pas de numéro : il en reçoit un ici.
        let suite = json.strip_prefix('{').unwrap_or(json);
        let json = format!("{{\"seq\":{},{suite}", self.numero);
        // Un éditeur fermé se remarque à la lecture suivante.
        let _ = ecrire_message(&mut io::stdout(), &json);
    }

    fn evenement(&mut self, nom: &str, corps: Vec<(&'static str, J)>) {
        let json = J::Objet(vec![
            ("type", texte("event")),
            ("event", texte(nom)),
            ("body", J::Objet(corps)),
        ]);
        self.envoyer(&json.en_texte());
    }

    fn repondre(&mut self, demande: &Valeur, resultat: Result<J, String>) {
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
            ("success", J::Oui(resultat.is_ok())),
        ];
        match resultat {
            Ok(corps) => champs.push(("body", corps)),
            Err(message) => champs.push(("message", texte(message))),
        }
        self.envoyer(&J::Objet(champs).en_texte());
    }

    /// Traite une demande de l'éditeur ; vrai si la séance est finie.
    fn traiter(&mut self, message: &str) -> bool {
        let Some(demande) = comprendre(message) else {
            return false;
        };
        let commande = champ_texte(&demande, "command").unwrap_or_default();
        let rien = || Ok(J::Objet(Vec::new()));
        let resultat = match commande.as_str() {
            "initialize" => Ok(capacites()),
            "launch" => {
                let resultat = self.preparer(&demande);
                let prete = resultat.is_ok();
                self.repondre(&demande, resultat.and_then(|()| rien()));
                if prete {
                    self.evenement("initialized", Vec::new());
                }
                return false;
            }
            "attach" => {
                Err("feron deboguer lance le programme lui-même : employez « launch »".into())
            }
            "setBreakpoints" => self.placer(&demande),
            "setExceptionBreakpoints" => {
                let filtres = champ_liste(&demande, "arguments.filters");
                let coche = |nom: &str| {
                    let est = |f: &Valeur| matches!(f, Valeur::Texte(t) if t.as_str() == nom);
                    filtres.iter().any(est)
                };
                self.erreurs = match () {
                    () if coche("toutes") => "toutes",
                    () if coche("non_rattrapees") => "non_rattrapees",
                    () => "aucune",
                };
                self.dire_les_erreurs();
                rien()
            }
            "configurationDone" => self.demarrer().and_then(|()| rien()),
            "threads" => Ok(J::Objet(vec![(
                "threads",
                J::Liste(vec![J::Objet(vec![
                    ("id", J::Nombre(1)),
                    ("name", texte("programme")),
                ])]),
            )])),
            "pause" => {
                if self.lien.is_none() {
                    self.pause = true;
                } else if !self.arrete {
                    self.ordonner("pause", Vec::new());
                }
                rien()
            }
            "terminate" => {
                self.terminer();
                rien()
            }
            "disconnect" => {
                self.terminer();
                self.repondre(&demande, rien());
                return true;
            }
            "continue" | "next" | "stepIn" | "stepOut" | "stackTrace" | "scopes" | "variables"
            | "evaluate" | "setVariable"
                if self.arrete =>
            {
                // Le programme répondra lui-même.
                if matches!(
                    commande.as_str(),
                    "continue" | "next" | "stepIn" | "stepOut"
                ) {
                    self.arrete = false;
                }
                self.transmettre(message);
                return false;
            }
            "evaluate" => self.saisir(&demande),
            "continue" | "next" | "stepIn" | "stepOut" | "stackTrace" | "scopes" | "variables"
            | "setVariable" => Err("le programme n'est pas arrêté".into()),
            autre => Err(format!("demande inconnue : {autre}")),
        };
        self.repondre(&demande, resultat);
        false
    }

    fn preparer(&mut self, demande: &Valeur) -> Result<(), String> {
        let programme = champ_texte(demande, "arguments.program")
            .ok_or("il manque « program » : le fichier à exécuter")?;
        let dossier = champ_texte(demande, "arguments.cwd");
        let chemin = match &dossier {
            Some(dossier) => Path::new(dossier).join(&programme),
            None => programme.clone().into(),
        };
        if !chemin.is_file() {
            return Err(format!("« {programme} » est introuvable"));
        }
        let arguments = champ_liste(demande, "arguments.args");
        self.lancement = Some(Lancement {
            programme: complet(&chemin),
            arguments: arguments.iter().map(en_mot).collect(),
            dossier,
            arret_au_debut: champ_oui(demande, "arguments.stopOnEntry"),
            sans_arret: champ_oui(demande, "arguments.noDebug"),
        });
        Ok(())
    }

    /// Range les points d'arrêt d'un fichier, chacun devant une instruction.
    fn placer(&mut self, demande: &Valeur) -> Result<J, String> {
        let chemin =
            champ_texte(demande, "arguments.source.path").ok_or("ce fichier n'a pas de chemin")?;
        let chemin = complet(Path::new(&chemin));
        let lignes = instructions_de(&chemin);
        let mut points = Vec::new();
        let mut reponses = Vec::new();
        for demande in champ_liste(demande, "arguments.breakpoints") {
            let voulue = champ_nombre(&demande, "line").unwrap_or(0);
            let place = match &lignes {
                Ok(lignes) => lignes
                    .range(voulue..)
                    .next()
                    .copied()
                    .ok_or("aucune instruction ne commence après cette ligne"),
                Err(raison) => Err(raison.as_str()),
            };
            reponses.push(J::Objet(match place {
                Ok(ligne) => {
                    let condition = champ_texte(&demande, "condition");
                    points.push(Point {
                        ligne,
                        condition: condition.filter(|c| !c.trim().is_empty()),
                    });
                    vec![("verified", J::Oui(true)), ("line", J::Nombre(ligne))]
                }
                Err(raison) => vec![
                    ("verified", J::Oui(false)),
                    ("line", J::Nombre(voulue)),
                    ("message", texte(raison)),
                ],
            }));
        }
        self.points.insert(chemin.clone(), points);
        self.dire_les_points(&chemin);
        Ok(J::Objet(vec![("breakpoints", J::Liste(reponses))]))
    }

    fn dire_les_points(&mut self, chemin: &str) {
        let points = self.points.get(chemin).into_iter().flatten();
        let points = points.map(|p| {
            let mut champs = vec![("ligne", J::Nombre(p.ligne))];
            if let Some(condition) = &p.condition {
                champs.push(("condition", texte(condition.as_str())));
            }
            J::Objet(champs)
        });
        let points = J::Liste(points.collect());
        self.ordonner(
            "points",
            vec![("chemin", texte(chemin)), ("points", points)],
        );
    }

    fn dire_les_erreurs(&mut self) {
        self.ordonner("erreurs", vec![("mode", texte(self.erreurs))]);
    }

    /// Envoie au programme un ordre qui n'attend pas de réponse.
    fn ordonner(&mut self, commande: &str, arguments: Vec<(&'static str, J)>) {
        let json = J::Objet(vec![
            ("command", texte(commande)),
            ("arguments", J::Objet(arguments)),
        ]);
        self.transmettre(&json.en_texte());
    }

    fn transmettre(&mut self, json: &str) {
        if let Some(lien) = &mut self.lien {
            // Un programme terminé s'annonce par ailleurs.
            let _ = ecrire_message(lien, json);
        }
    }

    fn demarrer(&mut self) -> Result<(), String> {
        let lancement = self
            .lancement
            .as_ref()
            .ok_or("« launch » vient avant « configurationDone »")?;
        if self.programme.is_some() {
            return Err("le programme est déjà lancé".into());
        }
        let impossible = |cause: io::Error| format!("impossible de lancer le programme ({cause})");
        let feron = std::env::current_exe().map_err(impossible)?;
        let mut commande = Command::new(feron);
        commande
            .arg(&lancement.programme)
            .args(&lancement.arguments)
            .env("PYTHONUNBUFFERED", "1")
            .env("PYTHONUTF8", "1")
            .env("FERON_SORTIE_DIRECTE", "1")
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .stderr(Stdio::piped());
        let dossier = match &lancement.dossier {
            Some(dossier) => Some(Path::new(dossier)),
            None => Path::new(&lancement.programme).parent(),
        };
        if let Some(dossier) = dossier {
            commande.current_dir(dossier);
        }
        if !lancement.sans_arret {
            let porte = TcpListener::bind(("127.0.0.1", 0)).map_err(impossible)?;
            let numero = porte.local_addr().map_err(impossible)?.port();
            let jeton = jeton();
            commande.env(VARIABLE, format!("{numero} {jeton}"));
            let envoi = self.envoi.clone();
            std::thread::spawn(move || attendre(&porte, &jeton, &envoi));
        }
        let mut enfant = commande.spawn().map_err(impossible)?;
        let (fini, textes) = channel();
        for (ou, flux) in [
            (
                "stdout",
                enfant
                    .stdout
                    .take()
                    .map(|f| Box::new(f) as Box<dyn Read + Send>),
            ),
            (
                "stderr",
                enfant
                    .stderr
                    .take()
                    .map(|f| Box::new(f) as Box<dyn Read + Send>),
            ),
        ] {
            let (envoi, fini) = (self.envoi.clone(), fini.clone());
            std::thread::spawn(move || {
                if let Some(mut flux) = flux {
                    recopier(&mut *flux, ou, &envoi);
                }
                let _ = fini.send(());
            });
        }
        let clavier = enfant.stdin.take();
        let enfant = Arc::new(Mutex::new(enfant));
        self.programme = Some(Programme {
            enfant: enfant.clone(),
            clavier,
        });
        let envoi = self.envoi.clone();
        std::thread::spawn(move || {
            let code = loop {
                let etat = verrou(&enfant).try_wait();
                match etat {
                    Ok(Some(etat)) => break etat.code().unwrap_or(crate::commande::ECHEC),
                    Ok(None) => std::thread::sleep(Duration::from_millis(20)),
                    Err(_) => break crate::commande::ECHEC,
                }
            };
            // Un service lancé par le programme peut garder ces flux ouverts.
            for _ in 0..2 {
                let _ = textes.recv_timeout(RESTE);
            }
            let _ = envoi.send(Avis::Fini(code));
        });
        Ok(())
    }

    /// Le programme attend ses ordres avant sa première instruction.
    fn connecter(&mut self, lien: TcpStream) {
        self.lien = Some(lien);
        let chemins: Vec<String> = self.points.keys().cloned().collect();
        for chemin in chemins {
            self.dire_les_points(&chemin);
        }
        self.dire_les_erreurs();
        if std::mem::take(&mut self.pause) {
            self.ordonner("pause", Vec::new());
        }
        let entree = self.lancement.as_ref().is_some_and(|l| l.arret_au_debut);
        self.ordonner("demarrer", vec![("entree", J::Oui(entree))]);
    }

    /// Passe à l'éditeur un message du programme.
    fn relayer(&mut self, message: &str) {
        let arret = comprendre(message)
            .and_then(|m| champ_texte(&m, "event"))
            .is_some_and(|e| e == "stopped");
        self.arrete |= arret;
        self.envoyer(message);
    }

    /// Hors d'un arrêt, ce qui est tapé dans la console va au programme.
    fn saisir(&mut self, demande: &Valeur) -> Result<J, String> {
        let console = champ_texte(demande, "arguments.context").as_deref() == Some("repl");
        let ecrit = champ_texte(demande, "arguments.expression").unwrap_or_default();
        let clavier = self.programme.as_mut().and_then(|p| p.clavier.as_mut());
        let Some(clavier) = clavier.filter(|_| console) else {
            return Err("le programme n'est pas arrêté".into());
        };
        writeln!(clavier, "{ecrit}")
            .and_then(|()| clavier.flush())
            .map_err(|_| "le programme ne lit plus le clavier")?;
        Ok(J::Objet(vec![
            ("result", texte("")),
            ("variablesReference", J::Nombre(0)),
        ]))
    }

    /// Arrête le programme. Fermer le lien suffit d'ordinaire, même s'il est
    /// passé dans Python ; sinon le processus est arrêté de force.
    fn terminer(&mut self) {
        self.arrete = false;
        if let Some(lien) = self.lien.take() {
            let _ = lien.shutdown(Shutdown::Both);
        }
        let Some(programme) = &mut self.programme else {
            return;
        };
        programme.clavier = None;
        for _ in 0..15 {
            if matches!(verrou(&programme.enfant).try_wait(), Ok(Some(_))) {
                return;
            }
            std::thread::sleep(Duration::from_millis(20));
        }
        let _ = verrou(&programme.enfant).kill();
    }
}

fn verrou(enfant: &Mutex<Child>) -> std::sync::MutexGuard<'_, Child> {
    enfant.lock().unwrap_or_else(PoisonError::into_inner)
}

/// Mot de passe imprévisible : les clés de hachage viennent du système.
fn jeton() -> String {
    let tirage = || RandomState::new().build_hasher().finish();
    format!("{:016x}{:016x}", tirage(), tirage())
}

/// Attend le programme ; un autre visiteur est renvoyé.
fn attendre(porte: &TcpListener, jeton: &str, envoi: &Sender<Avis>) {
    for visiteur in porte.incoming() {
        let Ok(lien) = visiteur else { continue };
        let _ = lien.set_nodelay(true);
        let _ = lien.set_read_timeout(Some(Duration::from_secs(5)));
        let Ok(copie) = lien.try_clone() else {
            continue;
        };
        let mut entree = BufReader::new(copie);
        if lire_message(&mut entree).as_deref() != Some(jeton) {
            continue;
        }
        let _ = lien.set_read_timeout(None);
        if envoi.send(Avis::Connecte(lien)).is_err() {
            return;
        }
        while let Some(message) = lire_message(&mut entree) {
            if envoi.send(Avis::Programme(message)).is_err() {
                return;
            }
        }
        return;
    }
}

/// Recopie ce que le programme écrit, sans couper un caractère en deux.
fn recopier(flux: &mut dyn Read, ou: &'static str, envoi: &Sender<Avis>) {
    let mut place = [0; 8192];
    let mut attente: Vec<u8> = Vec::new();
    loop {
        let n = match flux.read(&mut place) {
            Ok(0) => break,
            Ok(n) => n,
            Err(e) if e.kind() == io::ErrorKind::Interrupted => continue,
            Err(_) => break,
        };
        attente.extend_from_slice(&place[..n]);
        let entier = match std::str::from_utf8(&attente) {
            Err(e) if e.error_len().is_none() => e.valid_up_to(),
            _ => attente.len(),
        };
        let suite = attente.split_off(entier);
        let ecrit = String::from_utf8_lossy(&attente).into_owned();
        attente = suite;
        if !ecrit.is_empty() && envoi.send(Avis::Ecrit(ou, ecrit)).is_err() {
            return;
        }
    }
    if !attente.is_empty() {
        let ecrit = String::from_utf8_lossy(&attente).into_owned();
        let _ = envoi.send(Avis::Ecrit(ou, ecrit));
    }
}

fn en_mot(v: &Valeur) -> String {
    match v {
        Valeur::Texte(t) => t.to_string(),
        autre => autre.representation(),
    }
}

fn capacites() -> J {
    let filtre = |nom: &str, libelle: &str, defaut: bool| {
        J::Objet(vec![
            ("filter", texte(nom)),
            ("label", texte(libelle)),
            ("default", J::Oui(defaut)),
        ])
    };
    J::Objet(vec![
        ("supportsConfigurationDoneRequest", J::Oui(true)),
        ("supportsConditionalBreakpoints", J::Oui(true)),
        ("supportsEvaluateForHovers", J::Oui(true)),
        ("supportsSetVariable", J::Oui(true)),
        ("supportsTerminateRequest", J::Oui(true)),
        (
            "exceptionBreakpointFilters",
            J::Liste(vec![
                filtre("non_rattrapees", "Erreurs hors d'un bloc essayer", true),
                filtre("toutes", "Toutes les erreurs", false),
            ]),
        ),
    ])
}

/// Lignes où commence une instruction, ou la raison de ne pas les connaître.
fn instructions_de(chemin: &str) -> Result<BTreeSet<usize>, String> {
    let source = crate::commande::lire(chemin)?;
    let programme = crate::analyser(&source)
        .map_err(|e| format!("ligne {} : {}", e.etendue.ligne, e.message))?;
    let mut lignes = BTreeSet::new();
    relever(&programme, &mut lignes);
    Ok(lignes)
}

fn relever(bloc: &Bloc, lignes: &mut BTreeSet<usize>) {
    for instruction in bloc {
        lignes.insert(instruction.etendue.ligne);
        match &instruction.action {
            Action::Si(branches, sinon) => {
                for corps in branches.iter().map(|(_, corps)| corps).chain(sinon) {
                    relever(corps, lignes);
                }
            }
            Action::TantQue(_, corps) | Action::Pour(_, _, corps) | Action::Avec(_, corps) => {
                relever(corps, lignes);
            }
            Action::Fonction(_, d) => relever(&d.corps, lignes),
            Action::Classe(_, d) => relever(&d.definition.corps, lignes),
            Action::Garantir(g) => relever(&g.corps, lignes),
            Action::Choix(c) => relever(&c.corps, lignes),
            Action::Essayer(essai) => {
                let saufs = essai.saufs.iter().map(|s| &s.corps);
                for corps in std::iter::once(&essai.corps)
                    .chain(saufs)
                    .chain(&essai.finalement)
                {
                    relever(corps, lignes);
                }
            }
            _ => {}
        }
    }
}
