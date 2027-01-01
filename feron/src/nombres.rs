//! Exécute les fonctions qui ne font que des calculs sur des nombres.
//!
//! Une telle fonction ne lit et ne change rien d'autre que ses variables : ses
//! nombres peuvent rester bruts, sans étiquette ni compteur de références. Le
//! type de chacun est connu d'avance, d'après les valeurs du premier appel.
//!
//! Tout ce qui sort de l'ordinaire, comme un résultat trop grand, une division
//! par zéro ou trop d'appels, arrête l'exécution sans rien dire. Comme rien n'a
//! été changé, [`crate::machine`] reprend alors l'appel depuis le début, avec
//! les règles et les erreurs habituelles. La fonction ne revient plus ici :
//! cela n'arrive donc qu'une fois.

use crate::ast::{Definition, OpBinaire, OpComparaison, OpUnaire};
use crate::code::{Code, Lieu, Op as Generale, NOMMES_MAX};
use crate::eval::{Evaluateur, PLACE_MAX};
use crate::internes::Interne;
use crate::machine::rangs_des_noms;
use crate::monde::Module;
use crate::parallele::Tache;
use crate::valeurs::Valeur::{self, Booleen, Decimal, Entier};
use crate::valeurs::{Fonction, Intervalle};
use std::cell::{Cell, OnceCell};
use std::collections::HashMap;
use std::rc::{Rc, Weak};

/// Nombre de registres que voit une fonction : un rang d'un octet ne peut pas
/// en sortir.
const FENETRE: usize = 256;
const PARAMETRES_MAX: usize = 16;
/// Registres d'une boucle `pour` : entier suivant, nombre de ceux qui restent
/// et pas.
const BOUCLE: usize = 3;
/// Registres pour les nombres écrits dans le programme, les résultats inutiles
/// et les arguments nommés en train de changer de place.
const APPOINT: usize = 3 + NOMMES_MAX;

#[derive(Clone, Copy, PartialEq, Debug)]
enum Type {
    Entier,
    Decimal,
    Booleen,
    /// Une valeur quelconque, que la fonction ne fait que transmettre.
    Opaque,
    /// La fonction ou `intervalle`, à ce rang des variables du module.
    Appelable(u16),
    /// Un intervalle, dont les registres commencent là.
    Suite(u8),
    Vide,
    /// Un type différent selon le chemin suivi.
    Melange,
}

impl Type {
    /// Numéro d'un type qu'un appel peut donner ou rendre.
    fn numero(self) -> Option<u64> {
        match self {
            Type::Entier => Some(0),
            Type::Decimal => Some(1),
            Type::Booleen => Some(2),
            Type::Opaque => Some(3),
            _ => None,
        }
    }
}

/// Types des arguments, du résultat et nombre d'arguments, en un seul nombre.
fn signature(arguments: u64, nombre: usize, retour: Type) -> Option<u64> {
    Some(arguments | (nombre as u64) << 32 | retour.numero()? << 40)
}

fn types_des_arguments(types: &[Type]) -> Option<u64> {
    let mut arguments = 0;
    for (rang, t) in types.iter().enumerate() {
        arguments |= t.numero()? << (2 * rang);
    }
    (types.len() <= PARAMETRES_MAX).then_some(arguments)
}

/// Les opérandes sont des registres ; `n` est un nombre écrit dans le
/// programme. Un saut a lieu quand la comparaison est fausse.
#[derive(Clone, Copy, Debug)]
enum Op {
    Ecrire {
        vers: u8,
        n: i32,
    },
    Constante {
        vers: u8,
        rang: u16,
    },
    /// Un nombre du module, si son type n'a pas changé.
    Globale {
        vers: u8,
        decimal: bool,
        rang: u16,
    },
    Copier {
        a: u8,
        vers: u8,
    },
    PlusE {
        a: u8,
        vers: u8,
        n: i32,
    },
    FoisE {
        a: u8,
        vers: u8,
        n: i32,
    },
    ResteE {
        a: u8,
        vers: u8,
        n: i32,
    },
    DiviseE {
        a: u8,
        vers: u8,
        n: i32,
    },
    Plus {
        a: u8,
        b: u8,
        vers: u8,
    },
    Moins {
        a: u8,
        b: u8,
        vers: u8,
    },
    Fois {
        a: u8,
        b: u8,
        vers: u8,
    },
    Reste {
        a: u8,
        b: u8,
        vers: u8,
    },
    Divise {
        a: u8,
        b: u8,
        vers: u8,
    },
    Oppose {
        a: u8,
        vers: u8,
    },
    OpposeD {
        a: u8,
        vers: u8,
    },
    Non {
        a: u8,
        vers: u8,
    },
    /// L'entier devient décimal, s'il a un équivalent exact.
    EnDecimal {
        a: u8,
        vers: u8,
    },
    Decimaux {
        op: OpBinaire,
        a: u8,
        b: u8,
        vers: u8,
    },
    Comparer {
        op: OpComparaison,
        a: u8,
        b: u8,
        vers: u8,
    },
    ComparerD {
        op: OpComparaison,
        a: u8,
        b: u8,
        vers: u8,
    },
    SiEgal {
        a: u8,
        b: u8,
        sinon: u16,
    },
    SiDifferent {
        a: u8,
        b: u8,
        sinon: u16,
    },
    SiInferieur {
        a: u8,
        b: u8,
        sinon: u16,
    },
    SiInferieurEgal {
        a: u8,
        b: u8,
        sinon: u16,
    },
    SiEgalE {
        a: u8,
        sinon: u16,
        n: i32,
    },
    SiDifferentE {
        a: u8,
        sinon: u16,
        n: i32,
    },
    SiInferieurE {
        a: u8,
        sinon: u16,
        n: i32,
    },
    SiSuperieurEgalE {
        a: u8,
        sinon: u16,
        n: i32,
    },
    SiDecimaux {
        op: OpComparaison,
        a: u8,
        b: u8,
        sinon: u16,
    },
    Aller(u16),
    Tour,
    /// `intervalle(...)`, si ce nom désigne toujours la même chose.
    Intervalle {
        place: u8,
        nombre: u8,
        vers: u8,
        rang: u16,
    },
    Suivant {
        boucle: u8,
        vers: u8,
        fin: u16,
    },
    /// Les arguments commencent à `place`, qui devient le premier registre de
    /// la fonction appelée. `site` est le rang de la signature attendue.
    Appeler {
        place: u8,
        vers: u8,
        rang: u16,
        site: u16,
    },
    Retourner(u8),
    /// Arrête si ce nom ne désigne plus la même fonction.
    Verifier {
        rang: u16,
        connue: u16,
    },
}

/// Une fonction traduite pour les types de son premier appel.
struct Nombres {
    ops: Vec<Op>,
    constantes: Vec<i64>,
    sites: Vec<u64>,
    /// Fonctions dont les noms ou les valeurs de départ ont servi à traduire un
    /// appel. Tant que ce lien existe, aucune autre ne prend leur adresse.
    connues: Vec<Weak<Fonction>>,
    signature: u64,
    /// Les mêmes types d'arguments, seuls.
    arguments: u64,
    retour: Type,
    place: usize,
    hauteur: usize,
}

/// La traduction d'une fonction, faite à son premier appel.
#[derive(Default)]
pub(crate) struct Specialisation {
    /// Vrai si la fonction ne se traduit pas, ou a rencontré un cas rare.
    refusee: Cell<bool>,
    /// Appels qui ont donné d'autres types que le premier.
    etrangers: Cell<u8>,
    faite: OnceCell<Option<Box<Nombres>>>,
}

impl Specialisation {
    #[inline(always)]
    pub(crate) fn possible(&self) -> bool {
        !self.refusee.get()
    }

    fn lire(&self) -> Option<&Nombres> {
        self.faite.get()?.as_deref()
    }
}

/// Ce que l'on sait des registres avant une opération.
#[derive(Clone, PartialEq)]
struct Etat {
    types: Vec<Type>,
    /// Boucles en cours, désignées par leur premier registre.
    boucles: Vec<u8>,
}

impl Etat {
    /// Réunit ce que deux chemins savent. Dit si cela change quelque chose, et
    /// `None` s'ils ne sont pas dans les mêmes boucles.
    fn joindre(&mut self, autre: &Etat) -> Option<bool> {
        if self.boucles != autre.boucles {
            return None;
        }
        let mut change = false;
        for (a, b) in self.types.iter_mut().zip(&autre.types) {
            if a != b && *a != Type::Melange {
                *a = Type::Melange;
                change = true;
            }
        }
        Some(change)
    }
}

/// Traduit une fonction et celles qu'elle appelle.
struct Chantier<'a> {
    module: &'a Rc<Module>,
    globales: &'a [Option<Valeur>],
    /// Fonctions en cours de traduction.
    en_cours: Vec<*const Definition>,
}

impl Chantier<'_> {
    /// Le type que rend cette fonction quand elle reçoit ces types.
    fn preparer(&mut self, f: &Fonction, arguments: u64) -> Option<Type> {
        let d = &*f.definition;
        if self.en_cours.contains(&std::ptr::from_ref(d)) {
            // Deux fonctions qui s'appellent l'une l'autre : l'exécution
            // vérifie cette supposition.
            return Some(Type::Entier);
        }
        let code = d.code.corps(d)?;
        let faite = &code.nombres;
        if faite.refusee.get() {
            return None;
        }
        if faite.faite.get().is_none() {
            self.en_cours.push(d);
            let nombres = self.traduire(d, code, arguments);
            self.en_cours.pop();
            faite.refusee.set(nombres.is_none());
            // Déjà rempli, il le serait par la même traduction.
            let _ = faite.faite.set(nombres.map(Box::new));
        }
        let nombres = faite.lire()?;
        (nombres.arguments == arguments).then_some(nombres.retour)
    }

    fn traduire(&mut self, d: &Definition, code: &Code, arguments: u64) -> Option<Nombres> {
        if !code.direct || d.captures.len() + d.partagees > 0 {
            return None;
        }
        [Type::Entier, Type::Decimal, Type::Booleen]
            .into_iter()
            .find_map(|retour| Traducteur::nouveau(self, d, code, arguments, retour)?.finir())
    }
}

struct Traducteur<'a, 'b> {
    chantier: &'a mut Chantier<'b>,
    d: &'a Definition,
    code: &'a Code,
    arguments: u64,
    /// Type rendu que l'on suppose, et que chaque `retourner` doit donner.
    retour: Type,
    /// Premier registre des boucles, d'appoint et de travail.
    boucles: usize,
    appoint: usize,
    travail: usize,
    /// Premier registre de l'intervalle que crée chaque opération.
    suites: HashMap<usize, u8>,
    ecrire: bool,
    ops: Vec<Op>,
    constantes: Vec<i64>,
    sites: Vec<u64>,
    connues: Vec<Weak<Fonction>>,
}

fn octet(n: usize) -> Option<u8> {
    u8::try_from(n).ok()
}

impl<'a, 'b> Traducteur<'a, 'b> {
    fn nouveau(
        chantier: &'a mut Chantier<'b>,
        d: &'a Definition,
        code: &'a Code,
        arguments: u64,
        retour: Type,
    ) -> Option<Self> {
        let est_boucle = |op: &&Generale| matches!(op, Generale::Parcourir { .. });
        let boucles = code.ops.iter().filter(est_boucle).count();
        let appoint = code.locales + boucles * BOUCLE;
        let travail = appoint + APPOINT;
        let possible = travail + code.temporaires + PARAMETRES_MAX < FENETRE
            && d.parametres.len() <= PARAMETRES_MAX
            && u16::try_from(code.ops.len() * 4).is_ok();
        possible.then(|| Self {
            chantier,
            d,
            code,
            arguments,
            retour,
            boucles: code.locales,
            appoint,
            travail,
            suites: HashMap::new(),
            ecrire: false,
            ops: Vec::new(),
            constantes: Vec::new(),
            sites: Vec::new(),
            connues: Vec::new(),
        })
    }

    fn finir(mut self) -> Option<Nombres> {
        let code = self.code;
        let mut types = vec![Type::Vide; self.travail + code.temporaires];
        for (rang, t) in types.iter_mut().enumerate().take(self.d.parametres.len()) {
            *t = match self.arguments >> (2 * rang) & 3 {
                0 => Type::Entier,
                1 => Type::Decimal,
                2 => Type::Booleen,
                _ => Type::Opaque,
            };
        }
        let depart = Etat {
            types,
            boucles: Vec::new(),
        };
        // Les types d'abord, jusqu'à ce que plus rien ne change. Chacun ne peut
        // que devenir `Melange` : cela se termine.
        let mut etats: Vec<Option<Etat>> = vec![None; code.ops.len()];
        etats[0] = Some(depart);
        let mut attente = vec![0];
        while let Some(rang) = attente.pop() {
            let etat = etats[rang].clone()?;
            for (suite, etat) in self.passer(rang, etat)? {
                let place = etats.get_mut(suite)?;
                let change = match place {
                    Some(connu) => connu.joindre(&etat)?,
                    None => {
                        *place = Some(etat);
                        true
                    }
                };
                if change {
                    attente.push(suite);
                }
            }
        }
        // Les opérations ensuite. Un saut garde son ancienne destination
        // jusqu'à la fin.
        self.ecrire = true;
        self.sites.clear();
        self.connues.clear();
        let mut debuts = vec![0; code.ops.len()];
        for (rang, etat) in etats.into_iter().enumerate() {
            debuts[rang] = u16::try_from(self.ops.len()).ok()?;
            if let Some(etat) = etat {
                self.passer(rang, etat)?;
            }
        }
        for op in &mut self.ops {
            if let Op::SiEgal { sinon, .. }
            | Op::SiDifferent { sinon, .. }
            | Op::SiInferieur { sinon, .. }
            | Op::SiInferieurEgal { sinon, .. }
            | Op::SiEgalE { sinon, .. }
            | Op::SiDifferentE { sinon, .. }
            | Op::SiInferieurE { sinon, .. }
            | Op::SiSuperieurEgalE { sinon, .. }
            | Op::SiDecimaux { sinon, .. }
            | Op::Suivant { fin: sinon, .. }
            | Op::Aller(sinon) = op
            {
                *sinon = debuts[usize::from(*sinon)];
            }
        }
        Some(Nombres {
            signature: signature(self.arguments, self.d.parametres.len(), self.retour)?,
            arguments: self.arguments,
            retour: self.retour,
            ops: self.ops,
            constantes: self.constantes,
            sites: self.sites,
            connues: self.connues,
            place: code.place,
            hauteur: code.hauteur,
        })
    }

    fn emettre(&mut self, op: Op) {
        if self.ecrire {
            self.ops.push(op);
        }
    }

    /// Le registre où se trouve cette variable ou cette place de travail.
    fn registre(&self, lieu: Lieu) -> Option<u8> {
        match lieu {
            Lieu::Locale(rang, _) => octet(usize::from(rang)),
            Lieu::Temporaire(rang) => octet(self.travail + usize::from(rang)),
            _ => None,
        }
    }

    /// Le registre d'une destination ; un résultat inutile va à l'appoint.
    fn destination(&self, lieu: Lieu) -> Option<u8> {
        match lieu {
            Lieu::NullePart => octet(self.appoint + 2),
            _ => self.registre(lieu),
        }
    }

    /// Met dans un registre une valeur connue d'avance.
    fn ecrire(&mut self, valeur: &Valeur, vers: u8) -> Option<Type> {
        let (t, bits) = match valeur {
            Entier(n) => (Type::Entier, *n),
            Decimal(d) if d.is_finite() => (Type::Decimal, d.to_bits() as i64),
            Booleen(b) => (Type::Booleen, i64::from(*b)),
            _ => return Some(Type::Opaque),
        };
        let rang = u16::try_from(self.constantes.len()).ok()?;
        if self.ecrire {
            self.constantes.push(bits);
        }
        self.emettre(Op::Constante { vers, rang });
        Some(t)
    }

    /// Met dans un registre une valeur qui n'y est pas encore.
    fn charger(&mut self, lieu: Lieu, vers: u8) -> Option<Type> {
        match lieu {
            Lieu::Entier(n) => {
                self.emettre(Op::Ecrire { vers, n });
                Some(Type::Entier)
            }
            Lieu::Constante(rang) => {
                let code = self.code;
                self.ecrire(&code.constantes[usize::from(rang)], vers)
            }
            Lieu::Globale(rang, _) => {
                let (t, decimal) = match self.chantier.globales.get(usize::from(rang))? {
                    Some(Entier(_)) => (Type::Entier, false),
                    Some(Decimal(d)) if d.is_finite() => (Type::Decimal, true),
                    _ => return None,
                };
                self.emettre(Op::Globale {
                    vers,
                    decimal,
                    rang,
                });
                Some(t)
            }
            _ => None,
        }
    }

    /// Le registre et le type d'un opérande, `rang` le distinguant de l'autre.
    fn operande(&mut self, etat: &Etat, lieu: Lieu, rang: usize) -> Option<(u8, Type)> {
        let (place, t) = match self.registre(lieu) {
            Some(place) => (place, etat.types[usize::from(place)]),
            None => {
                let place = octet(self.appoint + rang)?;
                (place, self.charger(lieu, place)?)
            }
        };
        t.numero()?;
        Some((place, t))
    }

    /// Le même opérande, en décimal.
    fn en_decimal(&mut self, (a, t): (u8, Type), rang: usize) -> Option<u8> {
        match t {
            Type::Decimal => Some(a),
            Type::Entier => {
                let vers = octet(self.appoint + rang)?;
                self.emettre(Op::EnDecimal { a, vers });
                Some(vers)
            }
            _ => None,
        }
    }

    fn copier(&mut self, etat: &mut Etat, a: Lieu, vers: Lieu) -> Option<()> {
        let vers = self.destination(vers)?;
        if let Lieu::Globale(rang, _) = a {
            // La fonction d'un appel dont des arguments sont nommés.
            let valeur = self.chantier.globales.get(usize::from(rang))?;
            if let Some(Valeur::Fonction(_)) = valeur {
                etat.types[usize::from(vers)] = Type::Appelable(rang);
                return Some(());
            }
        }
        let t = match self.registre(a) {
            Some(a) => {
                let t = etat.types[usize::from(a)];
                t.numero()?;
                self.emettre(Op::Copier { a, vers });
                t
            }
            None => self.charger(a, vers)?,
        };
        etat.types[usize::from(vers)] = t;
        Some(())
    }

    fn calculer(
        &mut self,
        etat: &mut Etat,
        op: OpBinaire,
        (a, b, vers): (Lieu, Lieu, Lieu),
    ) -> Option<()> {
        let vers = self.destination(vers)?;
        let premier = self.operande(etat, a, 0)?;
        // Un petit nombre écrit à droite tient dans l'opération.
        if let (Lieu::Entier(n), (a, Type::Entier)) = (b, premier) {
            let courte = match op {
                OpBinaire::Plus => Some(Op::PlusE { a, vers, n }),
                OpBinaire::Moins => n.checked_neg().map(|n| Op::PlusE { a, vers, n }),
                OpBinaire::Fois => Some(Op::FoisE { a, vers, n }),
                OpBinaire::Reste if n > 0 => Some(Op::ResteE { a, vers, n }),
                OpBinaire::DiviseEntier if n > 0 => Some(Op::DiviseE { a, vers, n }),
                _ => None,
            };
            if let Some(courte) = courte {
                self.emettre(courte);
                etat.types[usize::from(vers)] = Type::Entier;
                return Some(());
            }
        }
        let second = self.operande(etat, b, 1)?;
        if let ((a, Type::Entier), (b, Type::Entier)) = (premier, second) {
            self.emettre(match op {
                OpBinaire::Plus => Op::Plus { a, b, vers },
                OpBinaire::Moins => Op::Moins { a, b, vers },
                OpBinaire::Fois => Op::Fois { a, b, vers },
                OpBinaire::Reste => Op::Reste { a, b, vers },
                OpBinaire::DiviseEntier => Op::Divise { a, b, vers },
                _ => return None,
            });
            etat.types[usize::from(vers)] = Type::Entier;
            return Some(());
        }
        if !matches!(
            op,
            OpBinaire::Plus | OpBinaire::Moins | OpBinaire::Fois | OpBinaire::Divise
        ) {
            return None;
        }
        let a = self.en_decimal(premier, 0)?;
        let b = self.en_decimal(second, 1)?;
        self.emettre(Op::Decimaux { op, a, b, vers });
        etat.types[usize::from(vers)] = Type::Decimal;
        Some(())
    }

    /// Va à `sinon` si la comparaison est fausse.
    fn sauter(
        &mut self,
        etat: &Etat,
        op: OpComparaison,
        (a, b): (Lieu, Lieu),
        sinon: u16,
    ) -> Option<()> {
        use OpComparaison::{
            Dans, Different, Egal, Inferieur, InferieurEgal, Superieur, SuperieurEgal,
        };
        let premier = self.operande(etat, a, 0)?;
        if let (Lieu::Entier(n), (a, Type::Entier)) = (b, premier) {
            let suivant = n.checked_add(1);
            let courte = match op {
                Egal => Some(Op::SiEgalE { a, sinon, n }),
                Different => Some(Op::SiDifferentE { a, sinon, n }),
                Inferieur => Some(Op::SiInferieurE { a, sinon, n }),
                SuperieurEgal => Some(Op::SiSuperieurEgalE { a, sinon, n }),
                InferieurEgal => suivant.map(|n| Op::SiInferieurE { a, sinon, n }),
                Superieur => suivant.map(|n| Op::SiSuperieurEgalE { a, sinon, n }),
                Dans => return None,
            };
            if let Some(courte) = courte {
                self.emettre(courte);
                return Some(());
            }
        }
        let second = self.operande(etat, b, 1)?;
        if let ((a, Type::Entier), (b, Type::Entier)) = (premier, second) {
            self.emettre(match op {
                Egal => Op::SiEgal { a, b, sinon },
                Different => Op::SiDifferent { a, b, sinon },
                Inferieur => Op::SiInferieur { a, b, sinon },
                InferieurEgal => Op::SiInferieurEgal { a, b, sinon },
                Superieur => Op::SiInferieur { a: b, b: a, sinon },
                SuperieurEgal => Op::SiInferieurEgal { a: b, b: a, sinon },
                Dans => return None,
            });
            return Some(());
        }
        if op == Dans {
            return None;
        }
        let a = self.en_decimal(premier, 0)?;
        let b = self.en_decimal(second, 1)?;
        self.emettre(Op::SiDecimaux { op, a, b, sinon });
        Some(())
    }

    /// Range les arguments dans l'ordre des paramètres, avec les valeurs de
    /// départ de ceux qui manquent, et rend les types de tous.
    fn completer(
        &mut self,
        f: &Rc<Fonction>,
        globale: u16,
        types: &[Type],
        nombre: usize,
        noms: &[Rc<str>],
    ) -> Option<u64> {
        let total = f.definition.parametres.len();
        if total > PARAMETRES_MAX {
            return None;
        }
        let (rangs, donnes) = rangs_des_noms(f, nombre, noms)?;
        // Une autre fonction du même nom aurait d'autres valeurs.
        let connue = u16::try_from(self.connues.len()).ok()?;
        self.connues.push(Rc::downgrade(f));
        self.emettre(Op::Verifier {
            rang: globale,
            connue,
        });
        // `types` va jusqu'au dernier registre connu : ce qui précède est donc
        // le nombre de registres avant les arguments.
        let debut = self.travail + self.code.temporaires - types.len();
        let premiers = nombre - noms.len();
        let mut finals = [Type::Vide; PARAMETRES_MAX];
        finals[..premiers].copy_from_slice(&types[..premiers]);
        let transit = self.appoint + APPOINT - NOMMES_MAX;
        for i in 0..noms.len() {
            self.emettre(Op::Copier {
                a: octet(debut + premiers + i)?,
                vers: octet(transit + i)?,
            });
        }
        for (i, rang) in rangs[..noms.len()].iter().enumerate() {
            finals[*rang] = types[premiers + i];
            self.emettre(Op::Copier {
                a: octet(transit + i)?,
                vers: octet(debut + rang)?,
            });
        }
        for (rang, defaut) in f.defauts.iter().enumerate().skip(premiers) {
            if donnes >> rang & 1 == 0 {
                finals[rang] = self.ecrire(defaut.as_ref()?, octet(debut + rang)?)?;
            }
        }
        types_des_arguments(&finals[..total])
    }

    /// Un appel, dont la fonction est à `place` et les arguments derrière.
    fn appeler(
        &mut self,
        etat: &mut Etat,
        rang: usize,
        (place, nombre, vers): (u16, u16, Lieu),
        noms: &[Rc<str>],
    ) -> Option<()> {
        let place = self.travail + usize::from(place);
        let nombre = usize::from(nombre);
        let Type::Appelable(globale) = etat.types[place] else {
            return None;
        };
        let premier = octet(place + 1)?;
        let types = &etat.types[place + 1..place + 1 + nombre];
        let mut arguments = types_des_arguments(types)?;
        let f = match self.chantier.globales.get(usize::from(globale))? {
            Some(Valeur::Fonction(f)) => f.clone(),
            Some(Valeur::Interne(Interne::Intervalle)) => {
                if arguments != 0 || !noms.is_empty() || !(1..=BOUCLE).contains(&nombre) {
                    return None;
                }
                let suivante = self.boucles + self.suites.len() * BOUCLE;
                let debut = *self.suites.entry(rang).or_insert(octet(suivante)?);
                if usize::from(debut) >= self.appoint {
                    return None;
                }
                // Une variable pourrait le parcourir plusieurs fois.
                let Lieu::Temporaire(_) = vers else {
                    return None;
                };
                let vers = self.registre(vers)?;
                self.emettre(Op::Intervalle {
                    place: premier,
                    nombre: octet(nombre)?,
                    vers: debut,
                    rang: globale,
                });
                etat.types[usize::from(vers)] = Type::Suite(debut);
                return Some(());
            }
            _ => return None,
        };
        let d = &*f.definition;
        if !Rc::ptr_eq(&f.module, self.chantier.module) {
            return None;
        }
        if !noms.is_empty() || d.parametres.len() != nombre {
            arguments = self.completer(&f, globale, &etat.types[place + 1..], nombre, noms)?;
        }
        let nombre = d.parametres.len();
        let retour = if std::ptr::eq(d, self.d) {
            (arguments == self.arguments).then_some(self.retour)?
        } else {
            self.chantier.preparer(&f, arguments)?
        };
        let vers = self.destination(vers)?;
        let site = u16::try_from(self.sites.len()).ok()?;
        self.sites.push(signature(arguments, nombre, retour)?);
        self.emettre(Op::Appeler {
            place: premier,
            vers,
            rang: globale,
            site,
        });
        etat.types[usize::from(vers)] = retour;
        Some(())
    }

    /// Ce que fait une opération aux types, et où elle mène. `None` si elle ne
    /// se traduit pas. L'écrit aussi, au second passage.
    fn passer(&mut self, rang: usize, mut etat: Etat) -> Option<Vec<(usize, Etat)>> {
        use Generale as G;
        let suite = rang + 1;
        let saut = |cible: u32| u16::try_from(cible).ok();
        match self.code.ops[rang] {
            // La forme générale du même calcul suit.
            G::CalculPP { .. }
            | G::CalculPG { .. }
            | G::CalculPE { .. }
            | G::CalculPC { .. }
            | G::CalculGP { .. }
            | G::CalculGG { .. }
            | G::CalculGE { .. }
            | G::CalculGC { .. }
            | G::SiPP { .. }
            | G::SiPG { .. }
            | G::SiPE { .. }
            | G::SiPC { .. }
            | G::SiGP { .. }
            | G::SiGG { .. }
            | G::SiGE { .. }
            | G::SiGC { .. } => {}
            G::Copier { a, vers } | G::Prendre { a, vers } => self.copier(&mut etat, a, vers)?,
            G::Binaire { op, a, b, vers, .. } | G::EnPlace { op, a, b, vers, .. } => {
                self.calculer(&mut etat, op, (a, b, vers))?;
            }
            G::Unaire { op, a, vers, .. } => {
                let vers = self.destination(vers)?;
                let (a, t) = self.operande(&etat, a, 0)?;
                self.emettre(match (op, t) {
                    (OpUnaire::Moins, Type::Entier) => Op::Oppose { a, vers },
                    (OpUnaire::Moins, Type::Decimal) => Op::OpposeD { a, vers },
                    (OpUnaire::Non, Type::Booleen) => Op::Non { a, vers },
                    _ => return None,
                });
                etat.types[usize::from(vers)] = t;
            }
            G::Comparer { op, a, b, vers, .. } => {
                if op == OpComparaison::Dans {
                    return None;
                }
                let vers = self.destination(vers)?;
                let premier = self.operande(&etat, a, 0)?;
                let second = self.operande(&etat, b, 1)?;
                if let ((a, Type::Entier), (b, Type::Entier)) = (premier, second) {
                    self.emettre(Op::Comparer { op, a, b, vers });
                } else {
                    let a = self.en_decimal(premier, 0)?;
                    let b = self.en_decimal(second, 1)?;
                    self.emettre(Op::ComparerD { op, a, b, vers });
                }
                etat.types[usize::from(vers)] = Type::Booleen;
            }
            G::SiCompare {
                op, a, b, sinon, ..
            } => {
                self.sauter(&etat, op, (a, b), saut(sinon)?)?;
                return Some(vec![(suite, etat.clone()), (sinon as usize, etat)]);
            }
            G::SiVrai { a, sinon, .. } => {
                let (a, t) = self.operande(&etat, a, 0)?;
                if !matches!(t, Type::Entier | Type::Booleen) {
                    return None;
                }
                let cible = saut(sinon)?;
                self.emettre(Op::SiDifferentE {
                    a,
                    sinon: cible,
                    n: 0,
                });
                return Some(vec![(suite, etat.clone()), (sinon as usize, etat)]);
            }
            G::Garder {
                a, attendu, cible, ..
            } => {
                let a = octet(self.travail + usize::from(a))?;
                if !matches!(etat.types[usize::from(a)], Type::Entier | Type::Booleen) {
                    return None;
                }
                let sinon = saut(cible)?;
                self.emettre(match attendu {
                    true => Op::SiEgalE { a, sinon, n: 0 },
                    false => Op::SiDifferentE { a, sinon, n: 0 },
                });
                return Some(vec![(suite, etat.clone()), (cible as usize, etat)]);
            }
            G::Aller(cible) => {
                self.emettre(Op::Aller(saut(cible)?));
                return Some(vec![(cible as usize, etat)]);
            }
            G::Tour(_) => self.emettre(Op::Tour),
            G::Preparer { f, place, .. } => {
                let Lieu::Globale(globale, _) = f else {
                    return None;
                };
                etat.types[self.travail + usize::from(place)] = Type::Appelable(globale);
            }
            G::Appeler {
                place,
                nombre,
                vers,
                ..
            } => self.appeler(&mut etat, rang, (place, nombre, vers), &[])?,
            G::AppelerNomme {
                place,
                nombre,
                noms,
                vers,
                ..
            } => {
                let noms = &self.code.etiquettes[usize::from(noms)];
                self.appeler(&mut etat, rang, (place, nombre, vers), noms)?;
            }
            G::Parcourir { a, .. } => {
                let Type::Suite(debut) = etat.types[usize::from(self.registre(a)?)] else {
                    return None;
                };
                etat.boucles.push(debut);
            }
            G::Suivant { vers, fin, .. } => {
                let boucle = *etat.boucles.last()?;
                let vers = self.registre(vers)?;
                self.emettre(Op::Suivant {
                    boucle,
                    vers,
                    fin: saut(fin)?,
                });
                let mut finie = etat.clone();
                finie.boucles.pop();
                etat.types[usize::from(vers)] = Type::Entier;
                return Some(vec![(suite, etat), (fin as usize, finie)]);
            }
            G::Quitter => {
                etat.boucles.pop()?;
            }
            G::Retourner(a) => {
                let (a, t) = self.operande(&etat, a, 0)?;
                if t != self.retour {
                    return None;
                }
                self.emettre(Op::Retourner(a));
                return Some(Vec::new());
            }
            _ => return None,
        }
        Some(vec![(suite, etat)])
    }
}

/// Ce qu'il faut remettre à l'appelant.
struct Cadre<'a> {
    code: &'a Nombres,
    i: u32,
    base: u32,
    /// Rang de la fonction dans les variables du module.
    rang: u32,
    vers: u8,
}

/// Une fonction appelée par son nom, déjà traduite pour ces types.
#[inline]
fn trouver<'a>(
    globales: &'a [Option<Valeur>],
    module: &Rc<Module>,
    rang: u16,
    hauteur_max: usize,
) -> Option<&'a Nombres> {
    let Some(Valeur::Fonction(f)) = globales.get(usize::from(rang))? else {
        return None;
    };
    let code = f.definition.code.traduit()?;
    if !code.nombres.possible() || !Rc::ptr_eq(&f.module, module) {
        return None;
    }
    code.nombres.lire().filter(|n| n.hauteur <= hauteur_max)
}

#[inline(always)]
fn decimal(bits: i64) -> f64 {
    f64::from_bits(bits as u64)
}

#[inline(always)]
fn vraie<T: PartialOrd>(op: OpComparaison, a: T, b: T) -> bool {
    match op {
        OpComparaison::Egal => a == b,
        OpComparaison::Different => a != b,
        OpComparaison::Inferieur => a < b,
        OpComparaison::InferieurEgal => a <= b,
        OpComparaison::Superieur => a > b,
        OpComparaison::SuperieurEgal => a >= b,
        OpComparaison::Dans => false,
    }
}

/// Ce que l'exécution consulte sans le changer.
struct Contexte<'a> {
    globales: &'a [Option<Valeur>],
    module: &'a Rc<Module>,
    tache: Option<&'a Tache>,
    /// Hauteur que peut avoir une fonction.
    marge: usize,
}

impl Contexte<'_> {
    /// Vrai si l'exécution peut continuer. Les mêmes tours sont comptés que
    /// dans [`Evaluateur::tour`].
    #[cold]
    #[inline(never)]
    fn respirer(&self, tours: u64) -> bool {
        tours != 0 && !self.tache.is_some_and(Tache::annulee)
    }
}

/// Exécute une fonction dont les arguments sont dans les premiers registres.
/// `None` si un cas rare se présente : rien n'a alors été changé.
fn derouler<'a>(
    depart: &'a Nombres,
    contexte: &Contexte<'a>,
    registres: &mut Vec<i64>,
    tours: &mut u64,
    mut place: usize,
) -> Option<i64> {
    let mut code = depart;
    let mut cadres: Vec<Cadre<'a>> = Vec::new();
    let (mut base, mut i, mut courant) = (0, 0, u32::MAX);
    let mut reste = *tours;
    macro_rules! tour {
        () => {
            if reste & 1023 == 0 && !contexte.respirer(reste) {
                return None;
            }
            reste = reste.wrapping_sub(1);
        };
    }
    'fenetre: loop {
        if registres.len() < base + FENETRE {
            registres.resize(base + 16 * FENETRE, 0);
        }
        let r = registres.get_mut(base..)?.first_chunk_mut::<FENETRE>()?;
        let ops = &code.ops[..];
        macro_rules! r {
            ($rang:expr) => {
                r[usize::from($rang)]
            };
        }
        macro_rules! si {
            ($condition:expr, $sinon:expr) => {
                if !$condition {
                    i = usize::from($sinon);
                }
            };
        }
        loop {
            let op = ops.get(i)?;
            i += 1;
            match *op {
                Op::Ecrire { vers, n } => r!(vers) = i64::from(n),
                Op::Constante { vers, rang } => {
                    r!(vers) = *code.constantes.get(usize::from(rang))?;
                }
                Op::Globale {
                    vers,
                    decimal,
                    rang,
                } => {
                    r!(vers) = match contexte.globales.get(usize::from(rang))? {
                        Some(Entier(n)) if !decimal => *n,
                        Some(Decimal(d)) if decimal && d.is_finite() => d.to_bits() as i64,
                        _ => return None,
                    };
                }
                Op::Copier { a, vers } => r!(vers) = r!(a),
                Op::PlusE { a, vers, n } => r!(vers) = r!(a).checked_add(i64::from(n))?,
                Op::FoisE { a, vers, n } => r!(vers) = r!(a).checked_mul(i64::from(n))?,
                Op::ResteE { a, vers, n } => r!(vers) = r!(a).checked_rem_euclid(i64::from(n))?,
                Op::DiviseE { a, vers, n } => r!(vers) = r!(a).checked_div_euclid(i64::from(n))?,
                Op::Plus { a, b, vers } => r!(vers) = r!(a).checked_add(r!(b))?,
                Op::Moins { a, b, vers } => r!(vers) = r!(a).checked_sub(r!(b))?,
                Op::Fois { a, b, vers } => r!(vers) = r!(a).checked_mul(r!(b))?,
                Op::Reste { a, b, vers } => {
                    let b = Some(r!(b)).filter(|b| *b > 0)?;
                    r!(vers) = r!(a).checked_rem_euclid(b)?;
                }
                Op::Divise { a, b, vers } => {
                    let b = Some(r!(b)).filter(|b| *b > 0)?;
                    r!(vers) = r!(a).checked_div_euclid(b)?;
                }
                Op::Oppose { a, vers } => r!(vers) = r!(a).checked_neg()?,
                Op::OpposeD { a, vers } => r!(vers) = (-decimal(r!(a))).to_bits() as i64,
                Op::Non { a, vers } => r!(vers) = i64::from(r!(a) == 0),
                Op::EnDecimal { a, vers } => {
                    let n = r!(a);
                    // Au-delà, un entier n'a pas toujours d'équivalent exact.
                    if n.unsigned_abs() >= 1 << 53 {
                        return None;
                    }
                    r!(vers) = (n as f64).to_bits() as i64;
                }
                Op::Decimaux { op, a, b, vers } => {
                    let (a, b) = (decimal(r!(a)), decimal(r!(b)));
                    let resultat = match op {
                        OpBinaire::Plus => a + b,
                        OpBinaire::Moins => a - b,
                        OpBinaire::Fois => a * b,
                        _ => a / b,
                    };
                    if !resultat.is_finite() {
                        return None;
                    }
                    r!(vers) = resultat.to_bits() as i64;
                }
                Op::Comparer { op, a, b, vers } => {
                    r!(vers) = i64::from(vraie(op, r!(a), r!(b)));
                }
                Op::ComparerD { op, a, b, vers } => {
                    r!(vers) = i64::from(vraie(op, decimal(r!(a)), decimal(r!(b))));
                }
                Op::SiEgal { a, b, sinon } => si!(r!(a) == r!(b), sinon),
                Op::SiDifferent { a, b, sinon } => si!(r!(a) != r!(b), sinon),
                Op::SiInferieur { a, b, sinon } => si!(r!(a) < r!(b), sinon),
                Op::SiInferieurEgal { a, b, sinon } => si!(r!(a) <= r!(b), sinon),
                Op::SiEgalE { a, sinon, n } => si!(r!(a) == i64::from(n), sinon),
                Op::SiDifferentE { a, sinon, n } => si!(r!(a) != i64::from(n), sinon),
                Op::SiInferieurE { a, sinon, n } => si!(r!(a) < i64::from(n), sinon),
                Op::SiSuperieurEgalE { a, sinon, n } => si!(r!(a) >= i64::from(n), sinon),
                Op::SiDecimaux { op, a, b, sinon } => {
                    si!(vraie(op, decimal(r!(a)), decimal(r!(b))), sinon);
                }
                Op::Aller(cible) => i = usize::from(cible),
                Op::Verifier { rang, connue } => {
                    let connue = code.connues.get(usize::from(connue))?;
                    match contexte.globales.get(usize::from(rang))? {
                        Some(Valeur::Fonction(f)) if Rc::as_ptr(f) == connue.as_ptr() => {}
                        _ => return None,
                    }
                }
                Op::Tour => {
                    tour!();
                }
                Op::Intervalle {
                    place,
                    nombre,
                    vers,
                    rang,
                } => {
                    let connu = contexte.globales.get(usize::from(rang))?;
                    if !matches!(connu, Some(Valeur::Interne(Interne::Intervalle))) {
                        return None;
                    }
                    let place = usize::from(place);
                    let mut bornes = [0, 0, 1];
                    let nombre = usize::from(nombre);
                    bornes
                        .get_mut(..nombre)?
                        .copy_from_slice(r.get(place..place + nombre)?);
                    let [debut, fin, pas] = match (nombre, bornes) {
                        (1, [fin, ..]) => [0, fin, 1],
                        (_, bornes) => bornes,
                    };
                    if pas == 0 {
                        return None;
                    }
                    let nombre = Intervalle { debut, fin, pas }.longueur();
                    let vers = usize::from(vers);
                    let boucle = r.get_mut(vers..vers + BOUCLE)?;
                    boucle.copy_from_slice(&[debut, i64::try_from(nombre).ok()?, pas]);
                }
                Op::Suivant { boucle, vers, fin } => {
                    let boucle = usize::from(boucle);
                    let [suivant, combien, pas] = r.get_mut(boucle..)?.first_chunk_mut()?;
                    if *combien == 0 {
                        i = usize::from(fin);
                        continue;
                    }
                    let n = *suivant;
                    *suivant = n.wrapping_add(*pas);
                    *combien -= 1;
                    tour!();
                    r!(vers) = n;
                }
                Op::Appeler {
                    place: premier,
                    vers,
                    rang,
                    site,
                } => {
                    tour!();
                    let appelee = if u32::from(rang) == courant {
                        code
                    } else {
                        trouver(contexte.globales, contexte.module, rang, contexte.marge)?
                    };
                    place += appelee.place;
                    if appelee.signature != *code.sites.get(usize::from(site))? || place > PLACE_MAX
                    {
                        return None;
                    }
                    // Une place est bornée par `PLACE_MAX`, bien en dessous de
                    // `u32`.
                    cadres.push(Cadre {
                        code,
                        i: i as u32,
                        base: base as u32,
                        rang: courant,
                        vers,
                    });
                    code = appelee;
                    base += usize::from(premier);
                    courant = u32::from(rang);
                    i = 0;
                    continue 'fenetre;
                }
                Op::Retourner(a) => {
                    let resultat = r!(a);
                    let Some(cadre) = cadres.pop() else {
                        *tours = reste;
                        return Some(resultat);
                    };
                    place -= code.place;
                    code = cadre.code;
                    base = cadre.base as usize;
                    i = cadre.i as usize;
                    courant = cadre.rang;
                    *registres.get_mut(base + usize::from(cadre.vers))? = resultat;
                    continue 'fenetre;
                }
            }
        }
    }
}

impl Evaluateur {
    /// Exécute ici un appel dont les arguments sont calculés, si la fonction ne
    /// fait que des calculs. `None` sans avoir rien changé dans les autres cas.
    #[inline(never)]
    pub(crate) fn appel_en_nombres(
        &mut self,
        f: &Fonction,
        code: &Code,
        places: std::ops::Range<usize>,
        marge: usize,
    ) -> Option<Valeur> {
        // Python et une mémoire limitée demandent plus qu'un compte à chaque
        // tour.
        let nombre = places.len();
        if self.monde.pont.is_some() || self.monde.memoire.is_some() || nombre > PARAMETRES_MAX {
            return None;
        }
        if self.registres.len() < FENETRE {
            self.registres.resize(FENETRE, 0);
        }
        let mut arguments = 0;
        for (rang, valeur) in self.locales[places.clone()].iter().enumerate() {
            let (t, bits) = match valeur.as_ref()? {
                Entier(n) => (0, *n),
                Decimal(d) if d.is_finite() => (1, d.to_bits() as i64),
                Booleen(b) => (2, i64::from(*b)),
                _ => (3, 0),
            };
            arguments |= t << (2 * rang);
            self.registres[rang] = bits;
        }
        let globales = f.module.globales.borrow();
        let globales = &globales.valeurs[..];
        if code.nombres.faite.get().is_none() {
            let mut chantier = Chantier {
                module: &f.module,
                globales,
                en_cours: Vec::new(),
            };
            chantier.preparer(f, arguments)?;
        }
        let nombres = code.nombres.lire()?;
        if nombres.arguments != arguments {
            // Une fonction appelée avec toutes sortes de valeurs perdrait ici
            // son temps à chaque fois.
            let etrangers = code.nombres.etrangers.get().saturating_add(1);
            code.nombres.etrangers.set(etrangers);
            code.nombres.refusee.set(etrangers > 100);
            return None;
        }
        let contexte = Contexte {
            globales,
            module: &f.module,
            tache: self.monde.tache.as_ref(),
            marge,
        };
        let mut tours = self.monde.tours.get();
        // L'appel lui-même compte pour un tour.
        let place = self.place + nombres.place;
        let permis = (tours & 1023 != 0 || contexte.respirer(tours)) && place <= PLACE_MAX;
        tours = tours.wrapping_sub(1);
        let resultat = permis
            .then(|| derouler(nombres, &contexte, &mut self.registres, &mut tours, place))
            .flatten();
        let Some(resultat) = resultat else {
            code.nombres.refusee.set(true);
            return None;
        };
        #[cfg(test)]
        essais::REUSSIS.with(|n| n.set(n.get() + 1));
        self.monde.tours.set(tours);
        for place in &mut self.locales[places] {
            if !matches!(place, None | Some(Entier(_))) {
                *place = None;
            }
        }
        Some(match nombres.retour {
            Type::Decimal => Decimal(decimal(resultat)),
            Type::Booleen => Booleen(resultat != 0),
            _ => Entier(resultat),
        })
    }
}

#[cfg(test)]
mod essais {
    use crate::monde::Memoire;
    use crate::{Contexte, Session};
    use std::cell::Cell;

    thread_local! {
        /// Appels qui ont abouti ici, pour savoir qu'un essai en parle bien.
        pub(super) static REUSSIS: Cell<usize> = const { Cell::new(0) };
    }

    /// Ce que le programme affiche, et le nombre d'appels faits ici.
    fn executer(source: &str) -> (String, usize) {
        let memoire = Memoire::default();
        let contexte = Contexte {
            isole: true,
            ..Contexte::nouveau(memoire.clone())
        };
        REUSSIS.with(|n| n.set(0));
        let fin = match Session::nouvelle(contexte).executer(source) {
            Ok(_) => String::new(),
            Err(e) => e.message.clone(),
        };
        let texte = format!("{}{fin}", String::from_utf8_lossy(&memoire.octets()));
        (texte, REUSSIS.with(Cell::get))
    }

    #[test]
    fn les_calculs_se_font_ici() {
        let (texte, appels) = executer(
            "fonction fib(n):\n    si n < 2:\n        retourner n\n\
             \x20   retourner fib(n - 1) + fib(n - 2)\nafficher(fib(20))\n",
        );
        assert_eq!((texte.trim(), appels), ("6765", 1));
        let (texte, appels) = executer(
            "fonction somme(n, pas):\n    total = 0.5\n    pour i dans intervalle(0, n, pas):\n\
             \x20       pour j dans intervalle(i):\n            si j % 3 == 1:\n\
             \x20               total += i * 0.25\n    retourner total\n\
             afficher(somme(10, 2), somme(6, 1))\n",
        );
        assert_eq!((texte.trim(), appels), ("11.0 5.25", 2));
    }

    #[test]
    fn un_cas_rare_passe_ailleurs() {
        let (texte, appels) = executer(
            "fonction f(n):\n    r = 1\n    pour i dans intervalle(1, n + 1):\n        r = r * i\n\
             \x20   retourner r\nafficher(f(5))\nafficher(f(25))\nafficher(f(6))\n",
        );
        assert_eq!(texte, "120\n15511210043330985984000000\n720\n");
        assert_eq!(appels, 1);
        // Des noms, et des valeurs de départ.
        let (texte, appels) = executer(
            "fonction p(a, b, c=2):\n    retourner a * 100 + b * 10 + c\nfonction q(n):\n\
             \x20   retourner p(n, 1) + p(b=2, a=n) + p(n, c=0, b=3)\nafficher(q(1))\n",
        );
        assert_eq!((texte.trim(), appels), ("364", 1));
    }
}
