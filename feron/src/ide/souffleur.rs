//! La suite du programme, soufflée par un assistant dès que la frappe s'arrête.
//!
//! Rien n'est envoyé tant que la personne ne l'a pas demandé. Ensuite, chaque
//! pause envoie ce qui entoure le curseur dans le programme Feron ouvert, et
//! rien d'autre du projet. Une réponse ne vaut que pour le texte et l'endroit
//! d'où elle est partie : tout autre geste l'efface.

use super::extensions::{dossier_neutre, trouver, Assistant, Extension, Promesse};
use super::service::Commande;
use super::{Cote, Dialogue, Ide};
use ecran::editeur::Place;
use ecran::Moteur;
use feron::monde::est_un_programme;
use std::path::Path;
use std::time::{Duration, Instant};

/// La pause dans la frappe qui vaut une demande.
pub(super) const PAUSE: Duration = Duration::from_millis(600);
/// Au-delà, la personne est passée à autre chose.
const PATIENCE: Duration = Duration::from_secs(30);
/// Lettres envoyées avant et après le curseur.
pub(super) const AVANT: usize = 6000;
pub(super) const APRES: usize = 2000;
const LIGNES_MAX: usize = 12;
/// Échecs de suite au bout desquels il se tait.
const ECHECS_MAX: usize = 3;

/// Feron est peu connu des assistants : sans ces règles, ils écrivent du Python.
const REGLES: &str = r#"Le langage est Feron : des mots français, des blocs indentés de 4 espaces. Ce n'est pas Python.
Mots : si, sinon si, sinon, pour x dans liste, tant que, arrêter, continuer, fonction, retourner,
essayer, sauf Erreur comme e, finalement, importer, depuis m importer f comme g, classe, soi,
vrai, faux, rien, et, ou, non. Constructeur : fonction __créer__(soi, nom).
Propres à Feron : « toujours total = somme(lignes) » garde une formule à jour ;
« tout ou rien: » annule un bloc qui échoue ; « exige x > 0, "message" » ; « pourquoi total ».
Fonctions : afficher, demander, longueur, somme, intervalle, arrondir(x, 2), trier, entier, décimal,
texte, exact("19.90") pour l'argent, échouer("message"). Texte formaté : f"Bonjour {nom}".
Listes : l.ajouter(x). Dictionnaires : d.éléments(), d.valeurs().

Voici un programme. Écris seulement le texte à insérer à la place de <CURSEUR>, avec son
indentation, sans explication, sans guillemets de code et sans répéter ce qui est déjà écrit.
Reste court : la fin de la ligne, ou un petit bloc. Si rien ne s'impose, ne réponds rien.

"#;

/// Un onglet, la version de son texte et le curseur.
type Endroit = (String, usize, Place);

struct Demande {
    ou: Endroit,
    depuis: Instant,
    commande: Commande,
    recu: String,
}

#[derive(Default)]
pub struct Souffleur {
    pub actif: bool,
    /// Où la frappe s'est arrêtée, et quand.
    attente: Option<(Endroit, Instant)>,
    demande: Option<Demande>,
    suite: Option<(Endroit, String)>,
    echecs: usize,
}

impl Souffleur {
    pub fn travaille(&self) -> bool {
        self.attente.is_some() || self.demande.is_some()
    }

    pub fn cherche(&self) -> bool {
        self.demande.is_some()
    }

    /// Oublie ce qui est proposé, et arrête ce qui se prépare.
    pub fn oublier(&mut self) {
        (self.attente, self.demande, self.suite) = (None, None, None);
    }
}

/// L'extension qui sait compléter, et comment.
fn assistant(extensions: &[Extension]) -> Option<(&Extension, &Assistant)> {
    extensions
        .iter()
        .find_map(|e| Some((e, e.completion.as_ref()?)))
}

/// Ce qui est envoyé : les règles, puis le texte autour du curseur.
pub(super) fn question(texte: &str, (l, c): Place) -> String {
    let debut: usize = texte
        .split('\n')
        .take(l)
        .map(|t| t.chars().count() + 1)
        .sum();
    let lettres: Vec<char> = texte.chars().collect();
    let ici = (debut + c).min(lettres.len());
    let avant: String = lettres[ici.saturating_sub(AVANT)..ici].iter().collect();
    let apres: String = lettres[ici..].iter().take(APRES).collect();
    format!("{REGLES}{avant}<CURSEUR>{apres}")
}

/// Vrai pour une ligne qui ouvre ou ferme un bloc de code.
fn marque(ligne: &str) -> bool {
    ligne.trim_start().starts_with("```")
}

/// Garde d'une réponse ce qui s'insère : ni guillemets de code, ni ce qui
/// précède déjà le curseur, ni ce qui le suit.
pub(super) fn nettoyer(reponse: &str, avant: &str, apres: &str) -> Option<String> {
    let propre = reponse.replace("\r\n", "\n").replace('\t', "    ");
    let mut lignes: Vec<&str> = propre.split('\n').collect();
    if let Some(debut) = lignes.iter().position(|l| marque(l)) {
        let dedans = lignes.split_off(debut + 1);
        let fin = dedans.iter().position(|l| marque(l));
        lignes = dedans[..fin.unwrap_or(dedans.len())].to_vec();
    }
    let mut suite = lignes.join("\n");
    suite.retain(|c| c == '\n' || !c.is_control());
    let mut suite = suite.replace("<CURSEUR>", "");
    // Il recopie parfois le début de la ligne.
    if !avant.trim().is_empty() {
        if let Some(reste) = suite.trim_start().strip_prefix(avant.trim_start()) {
            suite = reste.to_string();
        }
    } else if !avant.is_empty() {
        // Le retrait est déjà là.
        if let Some(reste) = suite.strip_prefix(avant) {
            suite = reste.to_string();
        }
    }
    let suite: Vec<&str> = suite.trim_end().split('\n').take(LIGNES_MAX).collect();
    let suite = suite.join("\n");
    let deja = !apres.trim().is_empty() && apres.trim_start().starts_with(suite.trim());
    (!suite.trim().is_empty() && !deja).then_some(suite)
}

impl Ide {
    /// Vrai si une extension installée sait compléter, avec son logiciel.
    fn peut_souffler(&self) -> bool {
        assistant(&self.extensions).is_some_and(|(e, _)| !self.absents.contains(&e.id))
    }

    /// Met en route la complétion, après accord, ou l'arrête.
    pub(super) fn basculer_le_souffleur(&mut self) {
        if self.souffleur.actif {
            self.souffleur = Souffleur::default();
            return self.dire("La complétion par l'assistant est arrêtée");
        }
        if !self.peut_souffler() {
            self.voir_cote(Cote::Extensions);
            let ancienne = |e: &Extension| e.a_mettre_a_jour();
            return self.dire(match (assistant(&self.extensions), &self.extensions) {
                (Some((e, _)), _) => format!("Installez d'abord le logiciel de « {} »", e.nom),
                (None, l) if l.iter().any(ancienne) => {
                    "Mettez à jour l'extension Claude Code pour compléter pendant la frappe".into()
                }
                _ => "Installez l'extension Claude Code pour compléter pendant la frappe".into(),
            });
        }
        let Some((e, _)) = assistant(&self.extensions) else {
            return;
        };
        let averti = e.logiciel.as_ref().map_or("", |l| &l.avertissement);
        self.dialogue = Some(Dialogue::Promettre {
            titre: "Compléter pendant la frappe ?".into(),
            detail: format!(
                "Dès que vous cessez de taper dans un programme Feron, l'IDE envoie à « {} » le \
                 texte autour du curseur : {AVANT} lettres avant et {APRES} après, au plus. Aucun \
                 autre fichier n'est envoyé. Chaque demande compte dans l'usage de votre compte. \
                 {averti}",
                e.nom
            ),
            commande: String::new(),
            oui: "Activer".into(),
            quoi: Promesse::Souffler,
        });
    }

    pub(super) fn activer_le_souffleur(&mut self) {
        self.souffleur = Souffleur {
            actif: true,
            ..Souffleur::default()
        };
        self.dire("À chaque pause, l'assistant propose une suite : Tab l'accepte, Échap la refuse");
    }

    /// Remet en route ce qui l'était à la dernière fermeture.
    pub(super) fn reprendre_le_souffleur(&mut self) {
        self.souffleur.actif = self.peut_souffler();
    }

    fn ou_souffler(&self, m: &Moteur) -> Option<Endroit> {
        let o = self.onglet().filter(|o| o.feron)?;
        let d = m.documents.get(&o.cle)?;
        let (a, b) = d.choix();
        (self.code_visible() && a == b && !d.plusieurs()).then(|| (o.cle.clone(), o.version, a))
    }

    /// Ce qui entoure le curseur sur sa ligne.
    fn autour(&self, m: &Moteur, ou: &Endroit) -> (String, String) {
        let ligne = m.documents.get(&ou.0).map(|d| d.ligne(ou.2 .0));
        let ligne: Vec<char> = ligne.unwrap_or_default().chars().collect();
        let (avant, apres) = ligne.split_at(ou.2 .1.min(ligne.len()));
        (avant.iter().collect(), apres.iter().collect())
    }

    /// La personne vient d'écrire : elle suit la proposition, ou en veut une autre.
    pub(super) fn souffler_apres_la_frappe(&mut self, m: &Moteur) {
        if !self.souffleur.actif {
            return;
        }
        let proposee = self.souffleur.suite.take();
        self.souffleur.oublier();
        let Some(ou) = self.ou_souffler(m) else {
            return;
        };
        let (avant, apres) = self.autour(m, &ou);
        // Au milieu d'une ligne, la suite recouvrirait ce qui est écrit.
        if !apres.trim().is_empty() {
            return;
        }
        if let (Some(((cle, version, p), suite)), Some(lettre)) = (proposee, avant.chars().last()) {
            let suivie = cle == ou.0 && version + 1 == ou.1 && (p.0, p.1 + 1) == ou.2;
            match suite.strip_prefix(lettre) {
                Some(reste) if suivie && !reste.trim().is_empty() => {
                    self.souffleur.suite = Some((ou, reste.to_string()));
                    // Elle continue sous les doigts : pas de liste par-dessus.
                    self.completion = None;
                    return;
                }
                _ => {}
            }
        }
        self.souffleur.attente = Some((ou, Instant::now()));
    }

    /// La suite à montrer, si elle vaut encore pour ce texte et ce curseur.
    pub fn suite_soufflee(&self) -> Option<(Place, String)> {
        let ((cle, version, place), suite) = self.souffleur.suite.as_ref()?;
        let o = self.onglet()?;
        let ici = o.cle == *cle && o.version == *version && self.completion.is_none();
        ici.then(|| (*place, suite.clone()))
    }

    /// Écrit la suite proposée. Elle s'annule d'un seul geste.
    pub(super) fn accepter_la_suite(&mut self, m: &mut Moteur) -> bool {
        let vaut = self.suite_soufflee().filter(|(p, _)| {
            let ici = self.ou_souffler(m);
            ici.is_some_and(|e| e.2 == *p)
        });
        self.souffleur.oublier();
        let Some((place, suite)) = vaut else {
            return false;
        };
        self.ecrire(m, self.actif, |d| {
            d.choisir(place, place);
            d.ecrire(&suite);
            // La frappe suivante ne rejoint pas ce geste.
            let fin = d.curseur;
            d.choisir(fin, fin);
        });
        true
    }

    pub(super) fn vivre_avec_le_souffleur(&mut self, m: &Moteur) -> bool {
        if !self.souffleur.actif {
            return false;
        }
        let ici = self.ou_souffler(m);
        let vaut = |ou: &Endroit| ici.as_ref() == Some(ou);
        let s = &mut self.souffleur;
        let mut change = false;
        if s.suite.as_ref().is_some_and(|(ou, _)| !vaut(ou)) {
            s.suite = None;
            change = true;
        }
        if s.attente.as_ref().is_some_and(|(ou, _)| !vaut(ou)) {
            s.attente = None;
        }
        // L'abandonner arrête aussi son programme.
        let perdue = |d: &Demande| !vaut(&d.ou) || d.depuis.elapsed() > PATIENCE;
        if s.demande.as_ref().is_some_and(perdue) {
            s.demande = None;
            change = true;
        }
        if let Some(d) = &mut s.demande {
            let (recu, code) = d.commande.recevoir();
            d.recu.push_str(&recu);
            if let Some(code) = code {
                let fautes = d.commande.fautes();
                let (ou, recu) = (d.ou.clone(), std::mem::take(&mut d.recu));
                s.demande = None;
                self.recevoir_la_suite(m, ou, &recu, &fautes, code);
                change = true;
            }
        }
        // Une liste ouverte, ou une question, passe d'abord.
        let libre = self.completion.is_none() && self.dialogue.is_none();
        let prete = self.souffleur.attente.as_ref();
        if libre && prete.is_some_and(|(_, depuis)| depuis.elapsed() >= PAUSE) {
            if let Some((ou, _)) = self.souffleur.attente.take() {
                match self.demander_la_suite(&ou) {
                    Ok(commande) => {
                        self.souffleur.demande = Some(Demande {
                            ou,
                            depuis: Instant::now(),
                            commande,
                            recu: String::new(),
                        });
                    }
                    Err(raison) => self.rater_la_suite(&raison),
                }
                change = true;
            }
        }
        change
    }

    fn demander_la_suite(&self, ou: &Endroit) -> Result<Commande, String> {
        let (e, a) = assistant(&self.extensions).ok_or("son extension n'est plus là")?;
        let o = self.onglet().ok_or("aucun fichier ouvert")?;
        let mut mots = a.arguments.clone();
        let programme = match est_un_programme(Path::new(&a.programme)) {
            true => {
                let f = e.dossier.join(&a.programme);
                mots.insert(0, f.display().to_string());
                self.feron.clone()
            }
            false => {
                trouver(&a.programme).ok_or(format!("« {} » n'est pas installé", a.programme))?
            }
        };
        let mots: Vec<&str> = mots.iter().map(String::as_str).collect();
        // Hors du projet : ses réglages et ses fichiers n'y sont pour rien.
        Commande::demander(
            &programme,
            &mots,
            &dossier_neutre(),
            question(&o.texte, ou.2),
        )
        .map_err(|e| format!("impossible de lancer « {} » ({e})", a.programme))
    }

    fn recevoir_la_suite(&mut self, m: &Moteur, ou: Endroit, recu: &str, fautes: &str, code: i32) {
        if code != 0 {
            let dit = [fautes, recu].into_iter().flat_map(str::lines);
            let raison = dit.map(str::trim).find(|l| !l.is_empty());
            return self.rater_la_suite(raison.unwrap_or("il s'est arrêté sans rien dire"));
        }
        self.souffleur.echecs = 0;
        let (avant, _) = self.autour(m, &ou);
        let apres = m.documents.get(&ou.0).map(|d| d.ligne(ou.2 .0 + 1));
        let suite = nettoyer(recu, &avant, &apres.unwrap_or_default());
        // Une liste ouverte entre-temps garde Tab.
        let libre = self.completion.is_none();
        self.souffleur.suite = suite.filter(|_| libre).map(|s| (ou, s));
    }

    #[cfg(test)]
    pub(super) fn poser_une_suite(&mut self, m: &Moteur, suite: &str) {
        self.souffleur.actif = true;
        self.souffleur.suite = self.ou_souffler(m).map(|ou| (ou, suite.into()));
    }

    fn rater_la_suite(&mut self, raison: &str) {
        let raison: String = raison.chars().take(160).collect();
        self.souffleur.echecs += 1;
        if self.souffleur.echecs < ECHECS_MAX {
            return self.dire(format!("L'assistant n'a pas pu compléter : {raison}"));
        }
        self.souffleur = Souffleur::default();
        self.dire(format!(
            "Complétion arrêtée après plusieurs échecs : {raison}"
        ));
    }
}
