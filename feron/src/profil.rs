//! `feron profiler` : où passe le temps d'un programme.
//!
//! Chaque appel d'une fonction écrite en Feron est chronométré. Ce que font
//! les fonctions fournies et Python compte dans la fonction qui les appelle.
//! Lire l'heure deux fois par appel ralentit surtout les très petites
//! fonctions : comparez-les entre elles, pas avec une exécution ordinaire.

use crate::ast::{Definition, Sorte};
use crate::parser::nom_affiche;
use std::collections::HashMap;
use std::fmt::Write;
use std::rc::Rc;
use std::time::{Duration, Instant};

const MONTREES: usize = 25;

struct Mesure {
    definition: Rc<Definition>,
    appels: u64,
    total: Duration,
    propre: Duration,
    /// Appels en cours : le total d'une fonction récursive ne compte qu'une
    /// fois.
    actifs: u32,
}

pub(crate) struct Profil {
    debut: Instant,
    mesures: HashMap<*const Definition, Mesure>,
    /// Appels en cours : début, et temps pris par ceux qu'ils ont faits.
    pile: Vec<(Instant, Duration)>,
}

impl Profil {
    pub fn nouveau() -> Self {
        Self {
            debut: Instant::now(),
            mesures: HashMap::new(),
            pile: Vec::new(),
        }
    }

    pub fn entrer(&mut self, d: &Rc<Definition>) {
        let mesure = self.mesures.entry(Rc::as_ptr(d)).or_insert_with(|| Mesure {
            definition: d.clone(),
            appels: 0,
            total: Duration::ZERO,
            propre: Duration::ZERO,
            actifs: 0,
        });
        mesure.appels += 1;
        mesure.actifs += 1;
        self.pile.push((Instant::now(), Duration::ZERO));
    }

    pub fn sortir(&mut self, d: &Rc<Definition>) {
        let Some((debut, dedans)) = self.pile.pop() else {
            return;
        };
        let duree = debut.elapsed();
        if let Some(mesure) = self.mesures.get_mut(&Rc::as_ptr(d)) {
            mesure.actifs -= 1;
            mesure.propre += duree.saturating_sub(dedans);
            if mesure.actifs == 0 {
                mesure.total += duree;
            }
        }
        if let Some((_, dedans)) = self.pile.last_mut() {
            *dedans += duree;
        }
    }

    pub fn bilan(&self) -> String {
        let duree = self.debut.elapsed();
        let ms = |d: Duration| format!("{:.1}", d.as_secs_f64() * 1000.0).replace('.', ",");
        let mut mesures: Vec<&Mesure> = self.mesures.values().collect();
        mesures.sort_by_key(|m| std::cmp::Reverse(m.propre));
        let mut texte = format!("\nDurée : {} ms\n", ms(duree));
        let _ = writeln!(
            texte,
            "{:>10} {:>6} {:>10} {:>10}  fonction",
            "propre ms", "part", "total ms", "appels"
        );
        for m in mesures.iter().take(MONTREES) {
            let d = &m.definition;
            let part = m.propre.as_secs_f64() / duree.as_secs_f64().max(1e-9) * 100.0;
            let nom = match d.sorte {
                Sorte::Comprehension { .. } => "(compréhension)".to_string(),
                Sorte::Formule => format!("toujours {}", d.nom),
                Sorte::Classe => format!("classe {}", d.nom),
                _ if d.nom.is_empty() => "(fonction sans nom)".to_string(),
                _ => format!("{}()", nom_affiche(&d.nom)),
            };
            let ligne = d.corps.first().map_or(0, |i| i.etendue.ligne);
            let fichier = match d.source.nom.as_str() {
                "" => "programme",
                nom => nom,
            };
            let _ = writeln!(
                texte,
                "{:>10} {:>5.0}% {:>10} {:>10}  {nom}  {fichier}:{ligne}",
                ms(m.propre),
                part,
                ms(m.total),
                m.appels
            );
        }
        if mesures.len() > MONTREES {
            let _ = writeln!(texte, "… et {} autres", mesures.len() - MONTREES);
        }
        texte.push_str(
            "« propre » : sans les fonctions Feron appelées ; la ligne est la première du corps",
        );
        texte
    }
}
