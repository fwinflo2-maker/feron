//! Feron pour Atlas, son cadre web, qui a son propre dépôt :
//! <https://github.com/fwinflo2-maker/atlas>.
//! `atlas/` en est une copie, prise par `outils/prendre_atlas.sh`.
//!
//! Atlas tient le réseau et décide des pages. Ici, un interpréteur se prête à
//! chacun de ses ouvriers, et les fonctions natives du module `atlas`.

use crate::commande;
use crate::erreurs::{Erreur, Etendue, Genre};
use crate::eval::{refus_isole, Donnees, Evaluateur, Resultat};
use crate::internes::{attendu, erreur_de_valeur, Interne};
use crate::monde::{a_besoin_de_python, Contexte};
use crate::valeurs::{Table, Valeur};
use crate::Session;
use ::atlas::{Garde, Hote, Interprete, Neuf, Recue, Reponse, Souffle};
use std::path::PathBuf;

pub use ::atlas::Fabrique;

/// Étapes permises à une seule demande : une boucle sans fin s'arrête là, et
/// son ouvrier reprend le travail.
const TOURS_MAX: u64 = 300_000_000;

/// Rend l'interpréteur d'un ouvrier à partir de son contexte.
pub fn ouvrier(contexte: Contexte) -> Neuf {
    Box::new(Ouvrier(Session::nouvelle(contexte)))
}

/// Dossier du site si l'un de ses programmes a besoin de Python.
pub fn projet_python(arguments: &[&str]) -> Option<PathBuf> {
    ::atlas::projet_avec(arguments, &|source, projet| {
        a_besoin_de_python(source, Some(projet), None)
    })
}

/// Commandes `feron atlas …`. `contexte` sert à celles qui n'ouvrent pas de port.
pub fn commander(arguments: &[&str], fabrique: Fabrique, contexte: &dyn Fn() -> Contexte) -> i32 {
    let executer = |source: &str| commande::executer(contexte(), source, "atlas", None, false);
    let hote = Hote {
        fabrique,
        executer: &executer,
        pile: crate::PILE,
    };
    ::atlas::commander(arguments, hote)
}

struct Ouvrier(Session);

impl Interprete for Ouvrier {
    fn preparer(&mut self) -> Result<(), String> {
        let resultat = self
            .0
            .preparer(None)
            .and_then(|()| self.0.executer("importer atlas\natlas.préparer()\n"));
        let _ = self.0.vider_la_sortie();
        resultat.map(drop).map_err(|e| e.afficher("", "atlas"))
    }

    fn repondre(&mut self, recue: &Recue) -> Result<Reponse, String> {
        let paires = |entetes: &[(String, String)]| {
            let paire = |(nom, contenu): &(String, String)| {
                Valeur::tuple(vec![Valeur::texte(nom), Valeur::texte(contenu)])
            };
            Valeur::liste(entetes.iter().map(paire).collect())
        };
        let donnees = vec![
            Valeur::texte(&recue.methode),
            Valeur::texte(&recue.chemin),
            paires(&recue.parametres),
            paires(&recue.entetes),
            recue.corps.as_ref().map_or(Valeur::Rien, Valeur::texte),
            Valeur::texte(&recue.origine),
        ];
        self.appeler("répondre", donnees)
    }

    fn en_panne(&mut self, chemin: &str) -> Result<Reponse, String> {
        self.appeler("en_panne", vec![Valeur::texte(chemin)])
    }

    fn souffler(&self) -> Souffle {
        match self.0.monde().pont.as_ref().map(|p| p.respirer()) {
            None => Souffle::Libre,
            Some(Ok(_)) => Souffle::Continue,
            Some(Err(_)) => Souffle::Arret,
        }
    }
}

impl Ouvrier {
    /// Appelle une fonction du module `atlas`, qui rend une réponse.
    fn appeler(&mut self, nom: &str, donnees: Vec<Valeur>) -> Result<Reponse, String> {
        self.0.monde().permettre_tours(TOURS_MAX);
        let resultat = appeler(&self.0, nom, donnees);
        let _ = self.0.vider_la_sortie();
        resultat.map_err(|e| e.afficher("", "atlas"))
    }
}

fn appeler(session: &Session, nom: &str, donnees: Vec<Valeur>) -> Result<Reponse, Box<Erreur>> {
    let monde = session.monde().clone();
    let module = monde.modules.borrow().get("atlas").cloned();
    let fonction = module.as_ref().and_then(|m| {
        let globales = m.globales.borrow();
        globales.propre(nom).cloned()
    });
    let (Some(module), Some(fonction)) = (module, fonction) else {
        return Err(Erreur::ailleurs(Genre::Nom, "le module atlas n'est pas prêt").into());
    };
    let rendue = Evaluateur::rappeler(&fonction, &module, Donnees::simples(donnees))?;
    lire_reponse(&rendue).ok_or_else(|| Erreur::ailleurs(Genre::Type, "réponse mal formée").into())
}

/// `(code, entêtes, corps, garde, oubliés)`
fn lire_reponse(valeur: &Valeur) -> Option<Reponse> {
    let Valeur::Tuple(t) = valeur else {
        return None;
    };
    let [Valeur::Entier(code), Valeur::Liste(entetes), Valeur::Texte(corps), garde, Valeur::Liste(oublies)] =
        t.0.as_slice()
    else {
        return None;
    };
    let mut lus = Vec::new();
    for paire in entetes.0.borrow().iter() {
        let Valeur::Tuple(paire) = paire else {
            return None;
        };
        let [Valeur::Texte(nom), Valeur::Texte(contenu)] = paire.0.as_slice() else {
            return None;
        };
        lus.push((nom.to_string(), contenu.to_string()));
    }
    let oublies = oublies.0.borrow();
    let oublies = oublies.iter().filter_map(|v| match v {
        Valeur::Texte(t) => Some(t.to_string()),
        _ => None,
    });
    Some(Reponse {
        code: u16::try_from(*code)
            .ok()
            .filter(|c| (200..600).contains(c))?,
        entetes: lus,
        corps: corps.as_bytes().into(),
        garde: match garde {
            Valeur::Booleen(true) => Garde::Toujours,
            Valeur::Entier(n @ 1..) => Garde::Secondes(*n as u64),
            _ => Garde::Non,
        },
        oublies: oublies.collect(),
    })
}

impl Evaluateur {
    /// Fonctions du module `atlas` écrites en Rust.
    pub(crate) fn native_atlas(
        &mut self,
        f: Interne,
        arguments: &[Valeur],
        e: Etendue,
    ) -> Resultat<Valeur> {
        let texte = |rang: usize| match &arguments[rang] {
            Valeur::Texte(t) => Ok(t.as_str()),
            v => Err(attendu(f.nom(), "un texte", v, e)),
        };
        let libre = [Interne::EchapperHtml, Interne::MembreDe, Interne::EnAtelier];
        if self.monde.isole && !libre.contains(&f) {
            return Err(refus_isole(&format!("{}()", f.nom()), e));
        }
        let monde = self.monde.clone();
        let racine = monde.racine.as_deref();
        let dossier = |nom: &str| racine.map_or_else(|| nom.into(), |r| r.join(nom));
        Ok(match f {
            Interne::VersionPublique => {
                Valeur::texte(::atlas::version_publique(&dossier(""), texte(0)?))
            }
            Interne::EchapperHtml => Valeur::texte(::atlas::echapper(texte(0)?)),
            Interne::EnAtelier => Valeur::Booleen(::atlas::en_atelier()),
            Interne::Sceller => Valeur::texte(::atlas::sceller(racine, texte(0)?)),
            Interne::SceauJuste => Valeur::Booleen(::atlas::juste(racine, texte(0)?, texte(1)?)),
            Interne::Jeton => Valeur::texte(::atlas::jeton()),
            Interne::DecoderAdresse => {
                let plus = matches!(arguments[1], Valeur::Booleen(true));
                Valeur::texte(::atlas::decoder(texte(0)?, plus))
            }
            Interne::Parcourir => {
                let trouves = ::atlas::fichiers(&dossier(texte(0)?));
                Valeur::liste(trouves.into_iter().map(Valeur::texte).collect())
            }
            Interne::ChargerPage => self.charger_page(texte(0)?, e)?,
            Interne::MembreDe => self.membre_de(&arguments[0], texte(1)?, e)?,
            Interne::EtatDe => {
                let Valeur::Objet(objet) = &arguments[0] else {
                    return Err(attendu(f.nom(), "un objet", &arguments[0], e).into());
                };
                let mut dico = crate::valeurs::Dico::default();
                for (nom, v) in &objet.attributs.borrow().0 {
                    let nom = Valeur::texte(&**nom);
                    dico.inserer(crate::operations::cle(&nom, e)?, nom, v.clone());
                }
                Valeur::dictionnaire(dico)
            }
            Interne::OrigineDe => {
                let Valeur::Objet(objet) = &arguments[0] else {
                    return Err(attendu(f.nom(), "un objet", &arguments[0], e).into());
                };
                // Le module d'une classe est celui de ses fonctions.
                let membres = objet.classe.membres.borrow();
                let module = membres.0.iter().find_map(|(_, v)| match v {
                    Valeur::Fonction(f) => Some(f.module.nom.clone()),
                    _ => None,
                });
                let Some(module) = module else {
                    return Err(erreur_de_valeur(
                        format!("la classe « {} » n'a aucune méthode", objet.classe.nom),
                        e,
                    )
                    .into());
                };
                Valeur::texte(format!("{module}|{}", objet.classe.nom))
            }
            Interne::Refaire => {
                let origine = texte(0)?;
                let etat = self.paires(&arguments[1], e)?;
                let introuvable = || {
                    let message = format!("le composant « {origine} » n'existe plus");
                    Box::new(erreur_de_valeur(message, e))
                };
                let (module, nom) = origine.split_once('|').ok_or_else(introuvable)?;
                let module = match module.starts_with("pages/") {
                    true => self.charger_page(&format!("{module}.fe"), e)?,
                    false => self.importer(module, true, e)?,
                };
                let classe = self.membre_de(&module, nom, e)?;
                let Valeur::Classe(classe) = &classe else {
                    return Err(introuvable());
                };
                let mut attributs = Table::default();
                for (nom, v) in etat {
                    if let Valeur::Texte(nom) = nom {
                        attributs.ranger(&nom.as_str().into(), v);
                    }
                }
                self.monde.objet(classe, attributs)
            }
            Interne::LireCommun => match ::atlas::lire_commun(texte(0)?) {
                Some((version, contenu)) => {
                    Valeur::tuple(vec![Valeur::Entier(version as i64), Valeur::texte(contenu)])
                }
                None => Valeur::tuple(vec![Valeur::Entier(0), Valeur::Rien]),
            },
            Interne::EcrireCommun => {
                let Valeur::Entier(vue) = arguments[1] else {
                    return Err(attendu(f.nom(), "un numéro de version", &arguments[1], e).into());
                };
                Valeur::Booleen(::atlas::ecrire_commun(texte(0)?, vue as u64, texte(2)?))
            }
            _ => return Err(erreur_de_valeur("fonction inconnue d'Atlas", e).into()),
        })
    }

    /// Module d'un fichier de `pages/`, dont le nom peut avoir des crochets.
    fn charger_page(&mut self, chemin: &str, e: Etendue) -> Resultat<Valeur> {
        let nom = chemin.strip_suffix(".fe").unwrap_or(chemin);
        if let Some(module) = self.monde.modules.borrow().get(nom) {
            return Ok(Valeur::Module(module.clone()));
        }
        let fichier = match self.monde.racine.as_deref() {
            Some(racine) => racine.join(chemin),
            None => chemin.into(),
        };
        let module = self.monde.module(nom);
        let modules = &self.monde.clone().modules;
        modules.borrow_mut().insert(nom.into(), module.clone());
        if let Err(erreur) = self.executer_module(&module, &fichier, e) {
            modules.borrow_mut().remove(nom);
            return Err(erreur);
        }
        Ok(Valeur::Module(module))
    }

    /// Ce qu'un module, une classe ou un objet a sous ce nom, ou `rien`.
    fn membre_de(&mut self, porteur: &Valeur, nom: &str, e: Etendue) -> Resultat<Valeur> {
        let existe = match porteur {
            Valeur::Module(m) => {
                let globales = m.globales.borrow();
                return Ok(globales.propre(nom).cloned().unwrap_or(Valeur::Rien));
            }
            Valeur::Classe(c) => return Ok(c.membre(nom).unwrap_or(Valeur::Rien)),
            Valeur::Objet(o) => {
                o.attributs.borrow().obtenir(nom).is_some() || o.classe.membre(nom).is_some()
            }
            _ => false,
        };
        match existe {
            true => self.attribut(porteur, nom, e),
            false => Ok(Valeur::Rien),
        }
    }
}
