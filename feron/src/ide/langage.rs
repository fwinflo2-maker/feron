//! Ce que le serveur de langage apprend à l'IDE : erreurs, suites possibles,
//! explications, définitions.

use super::fichiers;
use super::service::Service;
use super::{nom_de, Apres, Bulle, Cmd, Completion, Cote, Faute, Ide, Proposition, Trouve};
use ecran::editeur::{Document, Place};
use ecran::Moteur;
use feron::dialogue::{champ, champ_liste, champ_nombre, champ_texte, texte, J};
use feron::serveur::{vers_chemin, vers_uri};
use feron::valeurs::Valeur;
use std::collections::BTreeMap;
use std::path::{Path, PathBuf};

#[derive(Clone, Copy, PartialEq, Debug)]
enum Demande {
    Completer(Place),
    Aide,
    Definition,
    References,
    Plan,
    Formater,
    Renommer,
}

#[derive(Default)]
pub struct Langage {
    service: Option<Service>,
    /// Demandes sans réponse : le fichier et sa version d'alors.
    demandes: BTreeMap<usize, (Demande, String, usize)>,
    ouverts: Vec<PathBuf>,
    /// Relances après un arrêt imprévu.
    chutes: usize,
}

impl Langage {
    pub fn attend(&self) -> bool {
        !self.demandes.is_empty()
    }

    /// La liste de mots attendue n'a plus lieu d'être.
    pub(super) fn ne_plus_completer(&mut self) {
        self.demandes
            .retain(|_, (d, ..)| !matches!(d, Demande::Completer(_)));
    }

    fn dire(&mut self, methode: &str, params: Vec<(&'static str, J)>) {
        if let Some(s) = &mut self.service {
            s.envoyer(&J::Objet(vec![
                ("jsonrpc", texte("2.0")),
                ("method", texte(methode)),
                ("params", J::Objet(params)),
            ]));
        }
    }

    fn demander(&mut self, methode: &str, params: Vec<(&'static str, J)>) -> usize {
        let Some(s) = &mut self.service else { return 0 };
        let id = s.numero();
        s.envoyer(&J::Objet(vec![
            ("jsonrpc", texte("2.0")),
            ("id", J::Nombre(id)),
            ("method", texte(methode)),
            ("params", J::Objet(params)),
        ]));
        id
    }

    pub fn fermer(&mut self, chemin: &Path) {
        if let Some(i) = self.ouverts.iter().position(|c| c == chemin) {
            self.ouverts.remove(i);
            self.dire("textDocument/didClose", vec![document(chemin)]);
        }
    }

    pub fn enregistre(&mut self, chemin: &Path) {
        self.dire("textDocument/didSave", vec![document(chemin)]);
    }

    fn accorder(&mut self, chemin: &Path, contenu: &str, version: usize) {
        if self.ouverts.iter().any(|c| c == chemin) {
            let changement = J::Objet(vec![("text", texte(contenu))]);
            let vise = J::Objet(vec![
                ("uri", texte(vers_uri(chemin))),
                ("version", J::Nombre(version)),
            ]);
            self.dire(
                "textDocument/didChange",
                vec![
                    ("textDocument", vise),
                    ("contentChanges", J::Liste(vec![changement])),
                ],
            );
        } else {
            self.ouverts.push(chemin.into());
            let vise = J::Objet(vec![
                ("uri", texte(vers_uri(chemin))),
                ("languageId", texte("feron")),
                ("version", J::Nombre(version)),
                ("text", texte(contenu)),
            ]);
            self.dire("textDocument/didOpen", vec![("textDocument", vise)]);
        }
    }
}

fn document(chemin: &Path) -> (&'static str, J) {
    (
        "textDocument",
        J::Objet(vec![("uri", texte(vers_uri(chemin)))]),
    )
}

/// Le protocole compte en unités UTF-16, l'éditeur en caractères.
fn vers_place(d: &Document, v: &Valeur, chemin: &str) -> Option<Place> {
    let l = champ_nombre(v, &format!("{chemin}.line"))?;
    let voulues = champ_nombre(v, &format!("{chemin}.character"))?;
    if l >= d.nombre_de_lignes() {
        return Some((l, 0));
    }
    let mut vues = 0;
    let passe = |c: &char| {
        let avant = vues;
        vues += c.len_utf16();
        avant < voulues
    };
    Some((l, d.ligne(l).chars().take_while(passe).count()))
}

fn position(d: &Document, (l, c): Place) -> J {
    let unites = d.ligne(l).chars().take(c).map(char::len_utf16).sum();
    J::Objet(vec![
        ("line", J::Nombre(l)),
        ("character", J::Nombre(unites)),
    ])
}

/// Les changements demandés, du dernier au premier.
fn changer(d: &mut Document, changements: &[Valeur]) {
    let lire = |c: &Valeur| {
        Some((
            vers_place(d, c, "range.start")?,
            vers_place(d, c, "range.end")?,
            champ_texte(c, "newText")?,
        ))
    };
    let mut tous: Vec<_> = changements.iter().filter_map(lire).collect();
    tous.sort_by_key(|(debut, ..)| std::cmp::Reverse(*debut));
    let place = d.curseur;
    let mut essai = Document::nouveau(&d.texte());
    for (debut, fin, neuf) in tous {
        essai.remplacer(debut, fin, &neuf);
    }
    // Un seul geste : Ctrl+Z annule tout.
    d.recevoir(&essai.texte());
    d.choisir(place, place);
}

impl Ide {
    /// Lance le serveur s'il le faut. Faux s'il n'y en a pas.
    fn preparer_le_langage(&mut self) -> bool {
        if self.langage.service.as_ref().is_some_and(|s| !s.vivant) {
            let chutes = self.langage.chutes + 1;
            self.langage = Langage {
                chutes,
                ..Langage::default()
            };
            self.onglets.iter_mut().for_each(|o| o.a_dire = o.feron);
        }
        let voulu = self.onglets.iter().any(|o| o.feron);
        if voulu && self.langage.service.is_none() && self.langage.chutes < 4 {
            match Service::lancer(&self.feron, "serveur", &self.dossier) {
                Ok(s) => {
                    self.langage.service = Some(s);
                    self.langage.demander(
                        "initialize",
                        vec![
                            ("capabilities", J::Objet(Vec::new())),
                            ("rootUri", texte(vers_uri(&self.dossier))),
                        ],
                    );
                    self.langage.dire("initialized", Vec::new());
                }
                Err(e) => {
                    self.langage.chutes = 4;
                    self.dire(format!("L'aide à l'écriture ne démarre pas ({e})"));
                }
            }
        }
        self.langage.service.is_some()
    }

    /// Transmet les textes changés et range les réponses.
    pub(super) fn vivre_avec_le_langage(&mut self, m: &mut Moteur) -> bool {
        if !self.preparer_le_langage() {
            return false;
        }
        let mut dits = false;
        for o in &mut self.onglets {
            if !std::mem::take(&mut o.a_dire) {
                continue;
            }
            self.langage.accorder(&o.chemin, &o.texte, o.version);
            dits = true;
        }
        if dits {
            self.demander_le_plan();
        }
        let recus = self
            .langage
            .service
            .as_mut()
            .map(Service::recevoir)
            .unwrap_or_default();
        let mut change = false;
        for v in &recus {
            change |= match champ_texte(v, "method").as_deref() {
                Some("textDocument/publishDiagnostics") => self.ranger_les_fautes(v),
                Some(_) => false,
                None => self.repondre(m, v),
            };
        }
        change
    }

    fn ranger_les_fautes(&mut self, v: &Valeur) -> bool {
        let chemin = champ_texte(v, "params.uri").and_then(|u| vers_chemin(&u));
        let Some(o) = self
            .onglets
            .iter_mut()
            .find(|o| Some(&o.chemin) == chemin.as_ref())
        else {
            return false;
        };
        let d = Document::nouveau(&o.texte);
        let mut fautes: Vec<Faute> = champ_liste(v, "params.diagnostics")
            .iter()
            .filter_map(|e| {
                let place = vers_place(&d, e, "range.start")?;
                let fin = vers_place(&d, e, "range.end")?;
                let longueur = if fin.0 == place.0 {
                    fin.1.saturating_sub(place.1)
                } else {
                    1
                };
                Some(Faute {
                    place,
                    longueur: longueur.max(1),
                    message: champ_texte(e, "message")?,
                })
            })
            .collect();
        fautes.sort_by_key(|f| f.place);
        let change = fautes != o.fautes;
        o.fautes = fautes;
        change
    }

    pub(super) fn demander_le_plan(&mut self) {
        let Some(o) = self
            .onglets
            .get(self.actif)
            .filter(|o| o.feron && !o.a_dire)
        else {
            return;
        };
        if self.cote != Some(Cote::Plan) {
            return;
        }
        let (cle, version) = (o.cle.clone(), o.version);
        let id = self
            .langage
            .demander("textDocument/documentSymbol", vec![document(&o.chemin)]);
        if id > 0 {
            self.langage
                .demandes
                .insert(id, (Demande::Plan, cle, version));
        }
    }

    /// Demande au serveur ce qui concerne la place du curseur.
    pub(super) fn interroger(&mut self, commande: Cmd) {
        if !self.code_visible() {
            return;
        }
        if !self.preparer_le_langage() {
            return;
        }
        let Some(o) = self.onglets.get_mut(self.actif).filter(|o| o.feron) else {
            return self.dire("Seul un programme Feron a cette aide");
        };
        if std::mem::take(&mut o.a_dire) {
            self.langage.accorder(&o.chemin, &o.texte, o.version);
        }
        let d = Document::nouveau(&o.texte);
        let (l, c) = self.place;
        let mut params = vec![document(&o.chemin), ("position", position(&d, (l, c)))];
        let (methode, demande) = match commande {
            Cmd::Completer => {
                let avant: Vec<char> = d.ligne(l).chars().take(c).collect();
                let mot = avant
                    .iter()
                    .rev()
                    .take_while(|c| c.is_alphanumeric() || **c == '_')
                    .count();
                ("completion", Demande::Completer((l, c - mot.min(c))))
            }
            Cmd::Aide => ("hover", Demande::Aide),
            Cmd::Definition => ("definition", Demande::Definition),
            Cmd::References => ("references", Demande::References),
            _ => ("formatting", Demande::Formater),
        };
        params.push((
            "context",
            J::Objet(vec![("includeDeclaration", J::Oui(true))]),
        ));
        let (cle, version) = (o.cle.clone(), o.version);
        let id = self
            .langage
            .demander(&format!("textDocument/{methode}"), params);
        if matches!(demande, Demande::Completer(_)) {
            // Une seule liste à la fois.
            self.langage.ne_plus_completer();
        }
        self.langage.demandes.insert(id, (demande, cle, version));
    }

    pub(super) fn demander_le_renommage(&mut self, nouveau: &str) {
        // Un autre onglet a pu changer sans que le serveur le sache.
        for o in self.onglets.iter_mut().filter(|o| o.feron) {
            if std::mem::take(&mut o.a_dire) {
                self.langage.accorder(&o.chemin, &o.texte, o.version);
            }
        }
        let Some(o) = self.onglets.get(self.actif) else {
            return;
        };
        let d = Document::nouveau(&o.texte);
        let params = vec![
            document(&o.chemin),
            ("position", position(&d, self.place)),
            ("newName", texte(nouveau)),
        ];
        let (cle, version) = (o.cle.clone(), o.version);
        let id = self.langage.demander("textDocument/rename", params);
        self.langage
            .demandes
            .insert(id, (Demande::Renommer, cle, version));
    }

    fn repondre(&mut self, m: &mut Moteur, v: &Valeur) -> bool {
        let Some((demande, cle, version)) =
            champ_nombre(v, "id").and_then(|id| self.langage.demandes.remove(&id))
        else {
            return false;
        };
        let Some(i) = self.onglets.iter().position(|o| o.cle == cle) else {
            return false;
        };
        if let Some(raison) = champ_texte(v, "error.message") {
            self.dire(raison);
            return true;
        }
        // Une place ne vaut que pour le texte d'alors. Une liste de suites se
        // filtre avec ce qui a été tapé depuis.
        let perime = self.onglets[i].version != version;
        if perime && !matches!(demande, Demande::Completer(_)) || i != self.actif {
            return false;
        }
        match demande {
            Demande::Completer(debut) => return self.proposer(m, debut, v),
            Demande::Aide => {
                self.bulle = champ_texte(v, "result.contents.value")
                    .or_else(|| champ_texte(v, "result.contents"))
                    .map(|t| Bulle {
                        texte: sans_marques(&t),
                    });
                if self.bulle.is_none() {
                    self.dire("Rien à expliquer ici");
                }
            }
            Demande::Definition => {
                let vise = champ_texte(v, "result.uri").and_then(|u| vers_chemin(&u));
                match vise {
                    Some(c) => {
                        self.aller_a_la_zone(m, &c, v);
                    }
                    None => self.dire("Ce nom n'a pas de définition dans le projet"),
                }
            }
            Demande::References => {
                let mut lus: Vec<(PathBuf, Document)> = Vec::new();
                let trouves: Vec<Trouve> = champ_liste(v, "result")
                    .iter()
                    .filter_map(|r| {
                        let chemin = vers_chemin(&champ_texte(r, "uri")?)?;
                        if !lus.iter().any(|l| l.0 == chemin) {
                            let ouvert = self.onglets.iter().find(|o| o.chemin == chemin);
                            let contenu = match ouvert {
                                Some(o) => o.texte.clone(),
                                None => fichiers::lire(&chemin).ok()?.texte,
                            };
                            lus.push((chemin.clone(), Document::nouveau(&contenu)));
                        }
                        let d = &lus.iter().find(|l| l.0 == chemin)?.1;
                        let place = vers_place(d, r, "range.start")?;
                        let fin = vers_place(d, r, "range.end")?;
                        Some(Trouve {
                            chemin,
                            place,
                            longueur: fin.1.saturating_sub(place.1),
                            extrait: d.ligne(place.0).trim().to_string(),
                        })
                    })
                    .collect();
                match trouves.first() {
                    None => self.dire("Aucun emploi trouvé"),
                    Some(t) => {
                        let mot: String = lus[0]
                            .1
                            .ligne(t.place.0)
                            .chars()
                            .skip(t.place.1)
                            .take(t.longueur)
                            .collect();
                        self.projet.mot = mot;
                        self.projet.flux = None;
                        self.projet.trouves = trouves;
                        self.cote = Some(Cote::Recherche);
                    }
                }
            }
            Demande::Plan => {
                let d = Document::nouveau(&self.onglets[i].texte);
                let mut plan = Vec::new();
                lire_le_plan(&d, &champ_liste(v, "result"), 0, &mut plan);
                let change = plan != self.plan;
                self.plan = plan;
                return change;
            }
            Demande::Formater => {
                let changements = champ_liste(v, "result");
                match changements.is_empty() {
                    true => self.dire("Le fichier est déjà en page"),
                    false => self.ecrire(m, i, |d| changer(d, &changements)),
                }
            }
            Demande::Renommer => {
                let mut fichiers = Vec::new();
                if let Some(Valeur::Dictionnaire(d)) = champ(v, "result.changes") {
                    for (c, v) in d.0.borrow().paires() {
                        if let (Valeur::Texte(uri), Valeur::Liste(l)) = (c, v) {
                            if let Some(chemin) = vers_chemin(uri.as_str()) {
                                fichiers.push((chemin, l.0.borrow().clone()));
                            }
                        }
                    }
                }
                match self.changer_les_fichiers(m, &fichiers) {
                    Err(e) => self.dire(format!("Rien n'est renommé : {e}")),
                    Ok(0) => self.dire("Rien à renommer"),
                    Ok(n) => {
                        let s = if n > 1 { "s" } else { "" };
                        let ou = match fichiers.len() {
                            1 => String::new(),
                            f => format!(" dans {f} fichiers"),
                        };
                        self.dire(format!("{n} place{s} renommée{s}{ou}"));
                    }
                }
            }
        }
        true
    }

    /// Change plusieurs fichiers, tous ou aucun. Un onglet se change comme par une
    /// frappe ; un fichier fermé s'écrit sur le disque.
    fn changer_les_fichiers(
        &mut self,
        m: &mut Moteur,
        fichiers: &[(PathBuf, Vec<Valeur>)],
    ) -> Result<usize, String> {
        let mut fermes = Vec::new();
        for (chemin, changements) in fichiers {
            if self.onglets.iter().any(|o| o.chemin == *chemin) {
                continue;
            }
            let lu = fichiers::lire(chemin)?;
            let mut d = Document::nouveau(&lu.texte);
            changer(&mut d, changements);
            fermes.push((chemin, d.texte(), lu));
        }
        for (rang, (chemin, neuf, lu)) in fermes.iter().enumerate() {
            if let Err(e) = fichiers::ecrire(chemin, neuf, lu.crlf, lu.bom) {
                for (chemin, _, lu) in &fermes[..rang] {
                    fichiers::ecrire(chemin, &lu.texte, lu.crlf, lu.bom)?;
                }
                return Err(e);
            }
        }
        for (chemin, changements) in fichiers {
            if let Some(i) = self.onglets.iter().position(|o| o.chemin == *chemin) {
                let propre = !self.onglets[i].modifie();
                self.ecrire(m, i, |d| changer(d, changements));
                // Les fichiers fermés sont déjà sur le disque : celui-ci les suit.
                if propre && fichiers.len() > 1 {
                    self.enregistrer(i);
                }
            }
        }
        Ok(fichiers.iter().map(|f| f.1.len()).sum())
    }

    fn aller_a_la_zone(&mut self, m: &mut Moteur, chemin: &Path, v: &Valeur) {
        let ouvert = self
            .onglets
            .iter()
            .find(|o| o.chemin == chemin)
            .map(|o| o.texte.clone());
        let contenu = ouvert
            .map(Ok)
            .unwrap_or_else(|| fichiers::lire(chemin).map(|lu| lu.texte));
        let Ok(contenu) = contenu else {
            return self.dire(format!("« {} » ne s'ouvre pas", nom_de(chemin)));
        };
        let d = Document::nouveau(&contenu);
        let debut = vers_place(&d, v, "result.range.start").unwrap_or((0, 0));
        let fin = vers_place(&d, v, "result.range.end").unwrap_or(debut);
        let longueur = if fin.0 == debut.0 {
            fin.1.saturating_sub(debut.1)
        } else {
            0
        };
        self.aller(m, chemin, debut, longueur);
    }

    fn proposer(&mut self, m: &Moteur, debut: Place, v: &Valeur) -> bool {
        // La suite soufflée est sous les yeux : la liste prendrait sa place.
        if self.suite_soufflee().is_some() {
            return false;
        }
        let Some(d) = self
            .onglets
            .get(self.actif)
            .and_then(|o| m.documents.get(&o.cle))
        else {
            return false;
        };
        // Le curseur est parti ailleurs entre-temps.
        if d.curseur.0 != debut.0 || d.curseur.1 < debut.1 {
            return false;
        }
        let mot: String = d
            .ligne(debut.0)
            .chars()
            .take(d.curseur.1)
            .skip(debut.1)
            .collect();
        if !mot.chars().all(|c| c.is_alphanumeric() || c == '_') {
            return false;
        }
        let mut tous: Vec<Proposition> = champ_liste(v, "result")
            .iter()
            .filter_map(|p| {
                Some(Proposition {
                    mot: champ_texte(p, "label")?,
                    sorte: champ_nombre(p, "kind").unwrap_or(0),
                    detail: champ_texte(p, "detail").unwrap_or_default(),
                    aide: champ_texte(p, "documentation").unwrap_or_default(),
                })
            })
            .collect();
        tous.sort_by(|a, b| a.mot.cmp(&b.mot));
        tous.dedup_by(|a, b| a.mot == b.mot);
        // Le mot en cours de frappe est déjà, à lui seul, un nom du fichier.
        let mut c = Completion {
            debut,
            tous,
            choix: Vec::new(),
            rang: 0,
        };
        c.filtrer(&mot);
        self.completion = (!c.choix.is_empty()).then_some(c);
        self.apres.retain(|a| !matches!(a, Apres::Champ(_)));
        true
    }
}

fn lire_le_plan(
    d: &Document,
    symboles: &[Valeur],
    profondeur: usize,
    plan: &mut Vec<(String, usize, usize, bool)>,
) {
    for s in symboles {
        let (Some(nom), Some(place)) = (
            champ_texte(s, "name"),
            vers_place(d, s, "selectionRange.start"),
        ) else {
            continue;
        };
        plan.push((nom, profondeur, place.0, champ_nombre(s, "kind") == Some(5)));
        lire_le_plan(d, &champ_liste(s, "children"), profondeur + 1, plan);
    }
}

/// Une explication sans ses marques de mise en forme.
fn sans_marques(t: &str) -> String {
    let lignes = t.lines().filter(|l| !l.starts_with("```"));
    lignes.collect::<Vec<_>>().join("\n").trim().to_string()
}
