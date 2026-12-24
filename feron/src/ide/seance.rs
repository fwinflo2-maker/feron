//! Une exécution, avec ou sans arrêts : la conversation avec `feron deboguer`.

use super::service::Service;
use super::{nom_de, Ide};
use ecran::Moteur;
use feron::dialogue::{champ, champ_liste, champ_nombre, champ_oui, champ_texte, texte, J};
use feron::valeurs::Valeur;
use std::collections::{BTreeMap, BTreeSet};
use std::path::{Path, PathBuf};

pub struct Cadre {
    id: usize,
    pub nom: String,
    pub chemin: Option<PathBuf>,
    /// À partir de zéro, comme dans l'éditeur.
    pub ligne: usize,
}

pub struct Variable {
    pub nom: String,
    pub valeur: String,
    /// Numéro à donner pour voir son contenu ; zéro s'il n'y en a pas.
    pub numero: usize,
    pub ouverte: bool,
    pub enfants: Vec<Variable>,
}

enum Demande {
    Lancer,
    Pile,
    Portees,
    Variables(Vec<usize>),
    Calcul,
}

pub struct Seance {
    service: Service,
    demandes: BTreeMap<usize, Demande>,
    programme: PathBuf,
    pub deboguer: bool,
    pub au_debut: bool,
    pub arrete: bool,
    pub raison: String,
    pub cadres: Vec<Cadre>,
    pub choisi: usize,
    pub variables: Vec<Variable>,
    termine: bool,
}

impl Seance {
    pub fn ouvrir(feron: &Path, programme: &Path, deboguer: bool) -> std::io::Result<Self> {
        let dossier = programme.parent().unwrap_or(Path::new("."));
        let mut s = Self {
            service: Service::lancer(feron, "deboguer", dossier)?,
            demandes: BTreeMap::new(),
            programme: programme.into(),
            deboguer,
            au_debut: false,
            arrete: false,
            raison: String::new(),
            cadres: Vec::new(),
            choisi: 0,
            variables: Vec::new(),
            termine: false,
        };
        // Le lancement attend la réponse : « au_debut » se règle d'ici là.
        s.demander(
            "initialize",
            vec![("adapterID", texte("feron"))],
            Some(Demande::Lancer),
        );
        Ok(s)
    }

    fn demander(
        &mut self,
        commande: &str,
        arguments: Vec<(&'static str, J)>,
        suite: Option<Demande>,
    ) {
        let seq = self.service.numero();
        self.service.envoyer(&J::Objet(vec![
            ("seq", J::Nombre(seq)),
            ("type", texte("request")),
            ("command", texte(commande)),
            ("arguments", J::Objet(arguments)),
        ]));
        if let Some(suite) = suite {
            self.demandes.insert(seq, suite);
        }
    }

    fn lancer(&mut self) {
        let arguments = vec![
            ("program", texte(self.programme.to_string_lossy())),
            ("noDebug", J::Oui(!self.deboguer)),
            ("stopOnEntry", J::Oui(self.au_debut)),
        ];
        self.demander("launch", arguments, None);
    }

    pub fn placer(&mut self, chemin: &Path, points: &BTreeSet<usize>) {
        let points = points
            .iter()
            .map(|l| J::Objet(vec![("line", J::Nombre(l + 1))]));
        let source = J::Objet(vec![("path", texte(chemin.to_string_lossy()))]);
        self.demander(
            "setBreakpoints",
            vec![
                ("source", source),
                ("breakpoints", J::Liste(points.collect())),
            ],
            None,
        );
    }

    /// Continue, ou avance d'un pas.
    pub fn avancer(&mut self, commande: &str) {
        self.demander(commande, vec![("threadId", J::Nombre(1))], None);
        self.arrete = false;
        self.oublier();
    }

    fn oublier(&mut self) {
        self.cadres.clear();
        self.variables.clear();
        self.raison.clear();
        self.choisi = 0;
        // Les numéros d'un arrêt ne valent plus au suivant.
        self.demandes
            .retain(|_, d| matches!(d, Demande::Calcul | Demande::Lancer));
    }

    pub fn pause(&mut self) {
        self.demander("pause", vec![("threadId", J::Nombre(1))], None);
    }

    /// Demande la fin. Faux si elle avait déjà été demandée.
    pub fn terminer(&mut self) -> bool {
        if std::mem::replace(&mut self.termine, true) {
            return false;
        }
        self.demander("terminate", Vec::new(), None);
        true
    }

    /// À l'arrêt, calcule une expression ; sinon, répond au programme.
    pub fn calculer(&mut self, ecrit: &str) {
        let mut arguments = vec![("expression", texte(ecrit)), ("context", texte("repl"))];
        if let Some(c) = self.cadre_choisi() {
            arguments.push(("frameId", J::Nombre(c.id)));
        }
        let suite = Some(Demande::Calcul);
        self.demander("evaluate", arguments, suite);
    }

    pub fn cadre_choisi(&self) -> Option<&Cadre> {
        self.cadres.get(self.choisi)
    }

    pub fn choisir_cadre(&mut self, i: usize) {
        self.choisi = i.min(self.cadres.len().saturating_sub(1));
        self.variables.clear();
        if let Some(c) = self.cadre_choisi() {
            let id = J::Nombre(c.id);
            self.demander("scopes", vec![("frameId", id)], Some(Demande::Portees));
        }
    }

    fn variable(&mut self, chemin: &[usize]) -> Option<&mut Variable> {
        let (premier, suite) = chemin.split_first()?;
        let depart = self.variables.get_mut(*premier);
        suite.iter().fold(depart, |v, i| v?.enfants.get_mut(*i))
    }

    pub fn deplier(&mut self, chemin: &[usize]) {
        let Some(v) = self.variable(chemin).filter(|v| v.numero > 0) else {
            return;
        };
        v.ouverte = !v.ouverte;
        let (numero, vide) = (v.numero, v.enfants.is_empty());
        if v.ouverte && vide {
            self.demander(
                "variables",
                vec![("variablesReference", J::Nombre(numero))],
                Some(Demande::Variables(chemin.into())),
            );
        }
    }
}

fn lire_les_variables(v: &Valeur, liste: &str) -> Vec<Variable> {
    let lire = |v: &Valeur| {
        Some(Variable {
            nom: champ_texte(v, "name")?,
            valeur: champ_texte(v, "value").unwrap_or_default(),
            numero: champ_nombre(v, "variablesReference").unwrap_or(0),
            ouverte: false,
            enfants: Vec::new(),
        })
    };
    champ_liste(v, liste).iter().filter_map(lire).collect()
}

impl Ide {
    pub(super) fn vivre_avec_le_programme(&mut self, m: &mut Moteur) -> bool {
        let Some(s) = &mut self.seance else {
            return false;
        };
        let recus = s.service.recevoir();
        let vivant = s.service.vivant;
        let change = !recus.is_empty() || !vivant;
        for v in &recus {
            match champ_texte(v, "type").as_deref() {
                Some("event") => self.apprendre(v),
                Some("response") => self.ranger_la_reponse(m, v),
                _ => {}
            }
        }
        if !vivant && self.seance.take().is_some() {
            self.noter("\n[Le programme est arrêté]\n");
        }
        change
    }

    fn apprendre(&mut self, v: &Valeur) {
        let evenement = champ_texte(v, "event").unwrap_or_default();
        let points = match evenement.as_str() {
            "initialized" => self.points.clone(),
            _ => BTreeMap::new(),
        };
        let Some(s) = &mut self.seance else { return };
        match evenement.as_str() {
            "initialized" => {
                if s.deboguer {
                    for (chemin, lignes) in points.iter().filter(|(_, l)| !l.is_empty()) {
                        s.placer(chemin, lignes);
                    }
                    let filtres = J::Liste(vec![texte("non_rattrapees")]);
                    s.demander("setExceptionBreakpoints", vec![("filters", filtres)], None);
                }
                s.demander("configurationDone", Vec::new(), None);
            }
            "output" => {
                let ecrit = champ_texte(v, "body.output").unwrap_or_default();
                self.noter(&ecrit);
            }
            "stopped" => {
                s.oublier();
                s.arrete = true;
                let raison = champ_texte(v, "body.reason").unwrap_or_default();
                s.raison = match champ_texte(v, "body.text") {
                    Some(t) => t,
                    None => match raison.as_str() {
                        "breakpoint" => "Point d'arrêt".into(),
                        "entry" => "Début du programme".into(),
                        "pause" => "En pause".into(),
                        "exception" => "Erreur".into(),
                        _ => "Pas suivant".into(),
                    },
                };
                s.demander(
                    "stackTrace",
                    vec![("threadId", J::Nombre(1))],
                    Some(Demande::Pile),
                );
                self.bas.get_or_insert(super::Bas::Sortie);
                if self.cote != Some(super::Cote::Debogueur) {
                    self.cote_avant = Some(self.cote);
                    self.cote = Some(super::Cote::Debogueur);
                }
            }
            "exited" => {
                let code = match champ(v, "body.exitCode") {
                    Some(Valeur::Entier(n)) => n.to_string(),
                    _ => "inconnu".into(),
                };
                let voulue = s.termine;
                let nom = nom_de(&s.programme);
                self.seance = None;
                self.noter(&match (voulue, code.as_str()) {
                    (true, _) => format!("\n[{nom} : arrêté]\n"),
                    (_, "0") => format!("\n[{nom} : terminé]\n"),
                    (_, code) => format!("\n[{nom} : terminé, code {code}]\n"),
                });
                // Le panneau d'avant revient, sauf si un autre a été choisi.
                if let Some(avant) = self.cote_avant.take() {
                    if self.cote == Some(super::Cote::Debogueur) {
                        self.cote = avant;
                    }
                }
            }
            _ => {}
        }
    }

    fn ranger_la_reponse(&mut self, m: &mut Moteur, v: &Valeur) {
        let Some(s) = &mut self.seance else { return };
        let demande = champ_nombre(v, "request_seq").and_then(|n| s.demandes.remove(&n));
        if !champ_oui(v, "success") {
            let raison = champ_texte(v, "message").unwrap_or_default();
            let lancement = champ_texte(v, "command")
                .is_some_and(|c| c == "launch" || c == "configurationDone");
            if lancement {
                self.seance = None;
            }
            if lancement || matches!(demande, Some(Demande::Calcul)) {
                self.noter(&format!("{raison}\n"));
            }
            return;
        }
        match demande {
            Some(Demande::Lancer) => s.lancer(),
            Some(Demande::Pile) => {
                let lire = |c: &Valeur| {
                    Some(Cadre {
                        id: champ_nombre(c, "id")?,
                        nom: champ_texte(c, "name")?,
                        chemin: champ_texte(c, "source.path").map(PathBuf::from),
                        ligne: champ_nombre(c, "line")?.saturating_sub(1),
                    })
                };
                s.cadres = champ_liste(v, "body.stackFrames")
                    .iter()
                    .filter_map(lire)
                    .collect();
                // Le premier appel qui a un fichier : le reste vient de Feron.
                let vu = s
                    .cadres
                    .iter()
                    .position(|c| c.chemin.as_ref().is_some_and(|c| c.is_file()));
                self.voir_cadre(m, vu.unwrap_or(0));
            }
            Some(Demande::Portees) => {
                s.variables = lire_les_variables(v, "body.scopes");
                if !s.variables.is_empty() {
                    s.deplier(&[0]);
                }
            }
            Some(Demande::Variables(chemin)) => {
                let lues = lire_les_variables(v, "body.variables");
                if let Some(v) = s.variable(&chemin) {
                    v.enfants = lues;
                }
            }
            Some(Demande::Calcul) => {
                let resultat = champ_texte(v, "body.result").unwrap_or_default();
                if !resultat.is_empty() {
                    self.noter(&format!("{resultat}\n"));
                }
            }
            None => {}
        }
    }
}
