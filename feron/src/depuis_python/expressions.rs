//! Expressions : elles gardent leur ordre et leur mise en page ; seuls changent
//! les mots, les fonctions et quelques écritures.

use super::lecture::Genre;
use super::noms::{est_un_ensemble, Vue};
use super::tables::{
    est_mot_python, est_reserve, membre, methode, module, valeur, DE_TEXTE, ERREURS_VAGUES,
    METHODES_ABSENTES, SANS_EQUIVALENT,
};
use super::Traducteur;
use crate::internes::FONCTIONS_PYTHON;

/// Ce que devient un argument nommé : un autre nom, rien, ou un argument placé.
#[derive(Clone, Copy)]
pub(super) enum Cle {
    Nom(&'static str),
    Oter,
    Placer,
}

type Cles = &'static [(&'static str, Cle)];

const TRI: Cles = &[("key", Cle::Nom("clé")), ("reverse", Cle::Nom("inverse"))];
const AFFICHAGE: Cles = &[
    ("sep", Cle::Nom("séparateur")),
    ("end", Cle::Nom("fin")),
    ("flush", Cle::Oter),
];
const JSON: Cles = &[("indent", Cle::Nom("retrait")), ("ensure_ascii", Cle::Oter)];

/// Entoure de parenthèses ce qui n'est pas d'un seul tenant.
pub(super) fn serre(ecrit: &str) -> String {
    let simple = ecrit
        .chars()
        .all(|c| c.is_alphanumeric() || c == '_' || c == '.');
    let entier = simple || ecrit.ends_with(')') && ferme_le_premier(ecrit);
    match entier {
        true => ecrit.into(),
        false => format!("({ecrit})"),
    }
}

/// Vrai pour `nom(...)` ou `(...)` : la dernière parenthèse ferme la première.
fn ferme_le_premier(ecrit: &str) -> bool {
    let Some(debut) = ecrit.find('(') else {
        return false;
    };
    if !ecrit[..debut]
        .chars()
        .all(|c| c.is_alphanumeric() || c == '_' || c == '.')
        || ecrit.contains(['"', '\''])
    {
        return false;
    }
    let mut ouverts = 0;
    for (i, c) in ecrit.char_indices() {
        ouverts += i32::from(c == '(') - i32::from(c == ')');
        if ouverts == 0 && i > debut {
            return i == ecrit.len() - 1;
        }
    }
    false
}

impl Traducteur<'_> {
    /// Traduit `a..b`, sans ce qui précède le premier jeton.
    pub(super) fn expr(&mut self, v: &Vue, a: usize, b: usize) -> String {
        let mut s = String::new();
        // Place, dans `s`, du début de la valeur en cours.
        let mut depart = 0;
        let mut k = a;
        while k < b {
            let jeton = &v.jetons[k];
            if k > a {
                s.push_str(&jeton.avant);
            }
            let suite = k > a && v.finit_une_valeur(k - 1);
            let mot = jeton.genre == Genre::Nom && est_mot_python(&jeton.texte);
            if !(suite && (v.est(k, ".") || v.est(k, "(") || v.est(k, "["))) {
                depart = s.len();
            }
            k = match jeton.genre {
                Genre::Texte => self.texte_et_suite(v, a, b, k, &mut s),
                Genre::Nombre => {
                    s.push_str(&self.nombre(&jeton.texte));
                    k + 1
                }
                Genre::Nom if mot => self.mot(v, b, k, &mut s),
                Genre::Nom => self.nom(v, b, k, &mut s),
                Genre::Signe => self.signe(v, a, b, k, &mut s, depart),
            };
        }
        s
    }

    /// Ce qui est entre deux parenthèses, espaces et commentaires compris.
    fn dedans(&mut self, v: &Vue, ouvre: usize) -> String {
        let fin = v.paires[ouvre];
        let mut s = String::new();
        if ouvre + 1 < fin {
            s.push_str(&v.jetons[ouvre + 1].avant);
            s.push_str(&self.expr(v, ouvre + 1, fin));
        }
        s.push_str(&v.jetons[fin].avant);
        s
    }

    fn texte_et_suite(&mut self, v: &Vue, a: usize, b: usize, k: usize, s: &mut String) -> usize {
        let seul = v.genre(k + 1) != Some(Genre::Texte) || k + 1 >= b;
        if seul && v.suit(k, b, ".") && v.est(k + 2, "format") && v.est(k + 3, "(") {
            if let Some(ecrit) = self.par_modele(v, k, k + 3) {
                s.push_str(&ecrit);
                return v.paires[k + 3] + 1;
            }
        }
        if seul && v.suit(k, b, "%") && k + 2 < b {
            let fin = self.fin_de_valeur(v, k + 2, b);
            if let Some(ecrit) = self.par_pourcent(v, k, (k + 2, fin)) {
                s.push_str(&ecrit);
                return fin;
            }
            s.push_str(&self.bloquer("mise en forme par % : écrivez un texte f\"…{valeur}…\""));
            return fin;
        }
        self.textes(v, a, b, k, s)
    }

    /// Fin de la valeur qui commence en `k`, avec ses appels et ses membres.
    fn fin_de_valeur(&self, v: &Vue, k: usize, b: usize) -> usize {
        let mut fin = if v.ouvre(k) { v.paires[k] + 1 } else { k + 1 };
        while fin < b {
            if v.est(fin, ".") {
                fin += 2;
            } else if v.est(fin, "(") || v.est(fin, "[") {
                fin = v.paires[fin] + 1;
            } else {
                break;
            }
        }
        fin.min(b)
    }

    fn signe(
        &mut self,
        v: &Vue,
        a: usize,
        b: usize,
        k: usize,
        s: &mut String,
        depart: usize,
    ) -> usize {
        let suite = k > a && v.finit_une_valeur(k - 1);
        match v.texte(k) {
            "." if suite => return self.membre(v, a, b, k, s, depart),
            "(" if suite => {
                s.push('(');
                s.push_str(&self.arguments(v, k, &[]));
                s.push(')');
                return v.paires[k] + 1;
            }
            "{" if est_un_ensemble(v, k, v.paires[k] + 1) => {
                self.ensemble = true;
                s.push_str("Ensemble([");
                s.push_str(&self.dedans(v, k));
                s.push_str("])");
                return v.paires[k] + 1;
            }
            ouvre @ ("(" | "[" | "{") => {
                s.push_str(ouvre);
                s.push_str(&self.dedans(v, k));
                s.push_str(v.texte(v.paires[k]));
                return v.paires[k] + 1;
            }
            "..." => s.push_str("rien"),
            ":=" => s.push_str(&self.bloquer(
                "« := » donne une valeur au milieu d'un calcul : donnez-la sur une ligne à part",
            )),
            "@" => s.push_str(&self.bloquer("Feron n'a pas de produit de matrices « @ »")),
            autre => s.push_str(autre),
        }
        k + 1
    }

    fn mot(&mut self, v: &Vue, b: usize, k: usize, s: &mut String) -> usize {
        let ecrit = match v.texte(k) {
            "not" if v.suit(k, b, "in") => {
                s.push_str("pas dans");
                return k + 2;
            }
            "is" if v.suit(k, b, "not") => {
                // L'apostrophe droite fermerait un texte écrit entre apostrophes.
                let droite = !self.interdits.contains(&'\'');
                s.push_str(if droite { "n'est pas" } else { "n’est pas" });
                return k + 2;
            }
            "lambda" => {
                let points = v.deux_points(k + 1, b).unwrap_or(b);
                s.push_str("fonction(");
                s.push_str(&self.parametres(v, k + 1, points));
                s.push_str("):");
                return points + 1;
            }
            "await" => {
                let fin = self.fin_de_valeur(v, k + 1, b);
                s.push_str("attendre(");
                s.push_str(&self.expr(v, k + 1, fin));
                s.push(')');
                return fin;
            }
            "yield" => {
                let _ = self.bloquer(
                    "Feron n'a pas de générateur (yield) : remplissez une liste et renvoyez-la",
                );
                return b;
            }
            "None" => "rien",
            "True" => "vrai",
            "False" => "faux",
            "not" => "non",
            "is" => "est",
            "in" => "dans",
            "and" => "et",
            "or" => "ou",
            "if" => "si",
            "else" => "sinon",
            "for" => "pour",
            "as" => "comme",
            autre => {
                let message = format!("« {autre} » n'a pas de sens ici en Feron");
                let _ = self.bloquer(&message);
                return b;
            }
        };
        s.push_str(ecrit);
        k + 1
    }

    fn nom(&mut self, v: &Vue, b: usize, k: usize, s: &mut String) -> usize {
        let nom = v.texte(k);
        if self.noms.est_du_programme(v, k) {
            match self.noms.modules.get(nom) {
                Some(python) => s.push_str(&self.noms.nom_de_module(python, nom)),
                None => s.push_str(self.noms.ecrire(nom)),
            }
            return k + 1;
        }
        if v.suit(k, b, "(") {
            return self.appel(v, b, k, s);
        }
        s.push_str(&self.nom_seul(nom));
        k + 1
    }

    /// Un nom que le programme ne définit pas, employé comme valeur.
    fn nom_seul(&mut self, nom: &str) -> String {
        if let Some(feron) = valeur(nom) {
            return feron.into();
        }
        match nom {
            "set" | "frozenset" => {
                self.ensemble = true;
                "Ensemble".into()
            }
            "chr" | "ord" => {
                self.de_builtins
                    .insert(if nom == "chr" { "chr" } else { "ord" });
                nom.into()
            }
            "repr" => "texte".into(),
            _ if ERREURS_VAGUES.contains(&nom) => {
                self.noter(&format!(
                    "{nom} devient Erreur, qui attrape aussi toutes les autres erreurs"
                ));
                "Erreur".into()
            }
            _ if SANS_EQUIVALENT.contains(&nom) || FONCTIONS_PYTHON.contains(&nom) => {
                self.bloquer(&format!("{nom} n'a pas d'équivalent en Feron"))
            }
            _ => self.noms.ecrire(nom).into(),
        }
    }

    /// Ce qui suit la parenthèse `o`, avec des arguments nommés en français.
    pub(super) fn arguments(&mut self, v: &Vue, o: usize, cles: Cles) -> String {
        let mut s = String::new();
        let mut ecrits = 0;
        for (a, b) in v.morceaux(o + 1, v.paires[o], ",") {
            let nommee = v.genre(a) == Some(Genre::Nom) && v.suit(a, b, "=");
            let cle = cles
                .iter()
                .find(|(p, _)| nommee && v.est(a, p))
                .map(|(_, c)| *c);
            if matches!(cle, Some(Cle::Oter)) {
                continue;
            }
            if ecrits > 0 {
                s.push(',');
            }
            ecrits += 1;
            s.push_str(&v.jetons[a].avant);
            if !nommee {
                s.push_str(&self.expr(v, a, b));
                continue;
            }
            let nom = v.texte(a);
            match cle {
                Some(Cle::Nom(feron)) => {
                    s.push_str(feron);
                    s.push('=');
                }
                Some(_) => {}
                None if self.noms.parametres.contains(nom) => {
                    s.push_str(self.noms.ecrire(nom));
                    s.push('=');
                }
                None => {
                    s.push_str(&self.noms.ecrire_un_membre(nom));
                    s.push('=');
                }
            }
            s.push_str(&self.expr(v, a + 2, b));
        }
        let fin = &v.jetons[v.paires[o]].avant;
        // Un commentaire avant la parenthèse qui ferme reste à sa place.
        if fin.contains('\n') || ecrits == 0 {
            s.push_str(fin);
        }
        s
    }

    fn a_la_cle(&self, v: &Vue, args: &[(usize, usize)], cle: &str) -> Option<(usize, usize)> {
        args.iter()
            .find(|(a, b)| v.est(*a, cle) && v.suit(*a, *b, "="))
            .map(|(a, b)| (a + 2, *b))
    }

    /// Appel d'une fonction de Python, par son nom.
    fn appel(&mut self, v: &Vue, b: usize, k: usize, s: &mut String) -> usize {
        let nom = v.texte(k);
        let o = k + 1;
        let fin = v.paires[o] + 1;
        let args = v.morceaux(o + 1, fin - 1, ",");
        let simple =
            |t: &mut Self, feron: &str, cles: Cles| format!("{feron}({})", t.arguments(v, o, cles));
        let ecrit = match (nom, args.as_slice()) {
            ("print", _) => match self.a_la_cle(v, &args, "file") {
                None => simple(self, "afficher", AFFICHAGE),
                Some((c, d)) => self.signaler(v, &args, (c, d)),
            },
            ("sorted", _) => simple(self, "trier", TRI),
            ("min" | "max", _) => {
                let feron = valeur(nom).unwrap_or(nom);
                let cle = self.a_la_cle(v, &args, "key");
                match (self.a_la_cle(v, &args, "default"), args.first()) {
                    (Some((c, d)), Some((x, y))) => {
                        let liste = self.expr(v, *x, *y);
                        let defaut = self.expr(v, c, d);
                        let cle = cle.map(|(c, d)| format!(", {}", self.expr(v, c, d)));
                        let aide = self.aide_de_methode(nom, 2).unwrap_or_default();
                        format!("{aide}({liste}, {defaut}{})", cle.unwrap_or_default())
                    }
                    _ => simple(self, feron, TRI),
                }
            }
            ("enumerate", _) => simple(self, "énumérer", &[("start", Cle::Placer)]),
            ("sum", [(c, d), suivant]) => {
                let liste = self.expr(v, *c, *d);
                let debut = usize::from(v.est(suivant.0, "start")) * 2;
                let depart = self.expr(v, suivant.0 + debut, suivant.1);
                format!("({} + somme({liste}))", serre(&depart))
            }
            ("int", [_, _]) => self
                .bloquer("entier() ne lit que la base dix : convertissez les chiffres vous-même"),
            ("float", [(c, d)])
                if d - c == 1
                    && ["inf", "nan", "infinity"]
                        .iter()
                        .any(|t| v.texte(*c).to_lowercase().contains(t)) =>
            {
                self.bloquer(
                    "Feron n'a pas d'infini : partez de rien, ou d'une valeur que rien ne dépasse",
                )
            }
            ("round", _) => {
                self.noter(
                    "arrondir() éloigne une moitié de zéro (2,5 donne 3) ; round() va au chiffre pair (2)",
                );
                simple(self, "arrondir", &[("ndigits", Cle::Placer)])
            }
            ("super", _) => "parent()".into(),
            // Une méthode __iter__ de Feron rend la collection elle-même.
            ("iter", [(c, d)]) if k > 0 && v.est(k - 1, "return") => self.expr(v, *c, *d),
            ("any" | "all" | "hex" | "oct" | "bin", [_]) => {
                let dedans = self.arguments(v, o, &[]);
                format!("{}({dedans})", self.aide(nom))
            }
            ("reversed", [(c, d)]) => format!("liste({})[::-1]", self.expr(v, *c, *d)),
            ("map" | "filter", [f, xs]) => self.parcours(v, nom == "map", *f, *xs),
            ("list" | "tuple", [(c, d)])
                if (v.est(*c, "map") || v.est(*c, "filter"))
                    && !self.noms.est_du_programme(v, *c)
                    && v.suit(*c, *d, "(")
                    && v.paires[c + 1] + 1 == *d =>
            {
                let liste = self.expr(v, *c, *d);
                match nom {
                    "list" => liste,
                    _ => format!("tuple({liste})"),
                }
            }
            ("set" | "frozenset", _) => {
                self.ensemble = true;
                simple(self, "Ensemble", &[])
            }
            ("repr", _) => {
                self.noter("repr() : texte() montre un texte sans guillemets");
                simple(self, "texte", &[])
            }
            ("pow", [(c, d), (e, f)]) => {
                let base = serre(&self.expr(v, *c, *d));
                format!("{base} ** {}", serre(&self.expr(v, *e, *f)))
            }
            ("divmod", [_, _]) => {
                let dedans = self.arguments(v, o, &[]);
                let aide = self.aide_de_methode(nom, 2).unwrap_or_default();
                format!("{aide}({dedans})")
            }
            ("open", _) => {
                self.noter(
                    "ouvrir() demande Python ; « fichiers.lire(chemin) » et « fichiers.écrire(chemin, texte) » s'en passent",
                );
                simple(self, "ouvrir", &[])
            }
            ("type", [_]) => return self.type_de(v, b, k, s),
            _ => {
                let feron = self.nom_seul(nom);
                simple(self, &feron, &[])
            }
        };
        s.push_str(&ecrit);
        fin
    }

    /// `print(x, file=sys.stderr)`.
    fn signaler(&mut self, v: &Vue, args: &[(usize, usize)], (c, d): (usize, usize)) -> String {
        let erreurs = d == c + 3 && v.est(c, "sys") && v.est(c + 2, "stderr");
        let simples = args.iter().all(|(a, b)| {
            !v.est(*a, "*") && (v.est(*a, "file") || v.chercher(*a, *b, "=").is_none())
        });
        if !erreurs || !simples || args.len() < 2 {
            return self.bloquer(
                "afficher() écrit sur la sortie ordinaire : « programme.signaler(texte) » écrit sur celle des erreurs",
            );
        }
        let mut textes = Vec::new();
        for (a, b) in args
            .iter()
            .filter(|(a, b)| v.chercher(*a, *b, "=").is_none())
        {
            let valeur = self.expr(v, *a, *b);
            textes.push(match v.genre(*a) {
                Some(Genre::Texte) if a + 1 == *b => valeur,
                _ => format!("texte({valeur})"),
            });
        }
        let nom = self.noms.libre("signaler");
        self.signaler = Some(nom.clone());
        format!("{nom}({})", textes.join(" + \" \" + "))
    }

    /// `type(x)` est un texte en Feron : il se compare au nom d'un type.
    fn type_de(&mut self, v: &Vue, b: usize, k: usize, s: &mut String) -> usize {
        let fin = v.paires[k + 1] + 1;
        s.push_str("type(");
        s.push_str(&self.arguments(v, k + 1, &[]));
        s.push(')');
        if fin + 1 < b && v.est(fin, ".") && v.est(fin + 1, "__name__") {
            self.noter("type() rend le nom français du type : « entier », « texte »…");
            return fin + 2;
        }
        let compare = match (v.texte(fin), v.texte(fin + 1)) {
            _ if fin >= b => return fin,
            ("is", "not") => Some((" != ", fin + 2)),
            ("is" | "==", _) => Some((" == ", fin + 1)),
            ("!=", _) => Some((" != ", fin + 1)),
            _ => None,
        };
        if let Some((signe, t)) = compare {
            let seul = t < b && v.est_nom(t) && !v.suit(t, b, "(") && !v.suit(t, b, ".");
            if seul {
                let nom = self.nom_seul(v.texte(t));
                s.push_str(signe);
                s.push_str(&self.cite(&nom));
                return t + 1;
            }
        }
        fin
    }

    /// `map` et `filter` deviennent des listes écrites en clair.
    fn parcours(
        &mut self,
        v: &Vue,
        applique: bool,
        f: (usize, usize),
        xs: (usize, usize),
    ) -> String {
        let liste = self.expr(v, xs.0, xs.1);
        let liste = if liste.contains(" si ") {
            serre(&liste)
        } else {
            liste
        };
        let (a, b) = f;
        let un_parametre = v.est(a, "lambda") && v.est_nom(a + 1) && v.est(a + 2, ":");
        let (variable, corps) = if un_parametre {
            let variable = self.noms.ecrire(v.texte(a + 1)).to_string();
            (variable, self.expr(v, a + 3, b))
        } else {
            let variable = self.noms.libre("élément");
            let corps = match v.texte(a) {
                "None" => variable.clone(),
                "str" if v.suit(a, b, ".") && a + 3 == b && methode(v.texte(a + 2)).is_some() => {
                    let nom = methode(v.texte(a + 2)).map_or("", |m| m.nom);
                    format!("{variable}.{nom}()")
                }
                _ => format!("{}({variable})", serre(&self.expr(v, a, b))),
            };
            (variable, corps)
        };
        match applique {
            true => format!("[{corps} pour {variable} dans {liste}]"),
            false => format!("[{variable} pour {variable} dans {liste} si {corps}]"),
        }
    }

    /// Un membre : `.nom`, appelé ou non. `depart` est le début, dans `s`, de
    /// la valeur à qui il appartient.
    fn membre(
        &mut self,
        v: &Vue,
        a: usize,
        b: usize,
        k: usize,
        s: &mut String,
        depart: usize,
    ) -> usize {
        let nom = v.texte(k + 1);
        let appele = v.suit(k + 1, b, "(");
        let racine = v.racine(a, k);
        let tete = v.texte(racine);
        let direct = racine + 1 == k;
        if direct && v.est_nom(racine) {
            if let Some(python) = self.noms.modules.get(tete) {
                return self.membre_de_module(v, k, python, s, appele);
            }
            if tete == "sys" && self.noms.sys_pour_quitter && appele {
                s.truncate(depart);
                s.push_str(&format!("quitter({})", self.arguments(v, k + 2, &[])));
                return v.paires[k + 2] + 1;
            }
            let un_type = ["str", "list", "dict", "set", "int", "float"].contains(&tete);
            if un_type && !self.noms.est_du_programme(v, racine) {
                s.truncate(depart);
                return self.membre_de_type(v, k, s, appele);
            }
        }
        let garder = |s: &mut String| {
            s.push('.');
            s.push_str(nom);
            k + 2
        };
        let de_python = v.est_nom(racine) && self.noms.de_python.contains(tete);
        if de_python
            && !(appele
                && self.noms.rend_une_valeur(
                    v,
                    racine,
                    k,
                    DE_TEXTE.contains(&nom) && nom != "replace",
                ))
        {
            return garder(s);
        }
        let natif = v.genre(k - 1) == Some(Genre::Texte)
            || v.est_nom(k - 1) && self.noms.natifs.contains(v.texte(k - 1));
        let connu = !natif
            && (self.noms.methodes.contains(nom)
                || !appele && (self.noms.changes.contains(nom) || self.noms.champs.contains(nom)));
        if connu {
            s.push('.');
            s.push_str(&self.noms.ecrire_un_membre(nom));
            return k + 2;
        }
        if !self.noms.enums.is_empty() && !appele && (nom == "value" || nom == "name") {
            s.push_str(if nom == "value" { ".valeur" } else { ".nom" });
            return k + 2;
        }
        if nom == "__dict__" || nom == "__doc__" {
            s.truncate(depart);
            s.push_str(&self.bloquer(&format!("Feron n'a pas .{nom}")));
            return k + 2;
        }
        if !appele {
            // `key=d.get` : une méthode de Feron s'appelle toujours.
            if let Some(m) = methode(nom).filter(|m| m.max >= 1 && !v.suit(k + 1, b, "=")) {
                let valeur = s.split_off(depart);
                let x = self.noms.libre("élément");
                s.push_str(&format!("fonction({x}): {valeur}.{}({x})", m.nom));
                return k + 2;
            }
            s.push('.');
            s.push_str(&self.noms.ecrire_un_membre(nom));
            return k + 2;
        }
        self.methode(v, k, s, depart)
    }

    fn membre_de_module(
        &mut self,
        v: &Vue,
        k: usize,
        python: &str,
        s: &mut String,
        appele: bool,
    ) -> usize {
        let nom = v.texte(k + 1);
        let membres = module(python).map_or(&[][..], |(_, membres)| membres);
        s.push('.');
        s.push_str(membre(membres, nom).unwrap_or(nom));
        if python == "random" && nom == "seed" {
            self.noter("avec la même graine, Feron ne tire pas les mêmes nombres que Python");
        }
        if !appele {
            return k + 2;
        }
        let args = v.morceaux(k + 3, v.paires[k + 2], ",");
        if self.a_la_cle(v, &args, "sort_keys").is_some()
            || self.a_la_cle(v, &args, "default").is_some()
        {
            let _ = self.bloquer("écrire_json() ne connaît que l'option retrait");
        }
        let cles = if python == "json" { JSON } else { &[] };
        s.push_str(&format!("({})", self.arguments(v, k + 2, cles)));
        v.paires[k + 2] + 1
    }

    /// `str.lower`, `dict.fromkeys(...)` : un membre pris à un type.
    fn membre_de_type(&mut self, v: &Vue, k: usize, s: &mut String, appele: bool) -> usize {
        let nom = v.texte(k + 1);
        let args = match appele {
            true => v.morceaux(k + 3, v.paires[k + 2], ","),
            false => Vec::new(),
        };
        let fin = if appele { v.paires[k + 2] + 1 } else { k + 2 };
        let ecrit = match (nom, args.as_slice(), methode(nom)) {
            ("fromkeys", [cles, reste @ ..], _) if reste.len() <= 1 => {
                let x = self.noms.libre("clé");
                let valeur = match reste {
                    [(a, b)] => self.expr(v, *a, *b),
                    _ => "rien".into(),
                };
                let cles = self.expr(v, cles.0, cles.1);
                format!("{{{x}: {valeur} pour {x} dans {cles}}}")
            }
            (_, [], Some(m)) if !appele && m.min == 0 => {
                let x = self.noms.libre("élément");
                format!("fonction({x}): {x}.{}()", m.nom)
            }
            _ => self.bloquer(&format!(
                "« {}.{nom} » s'écrit sur la valeur elle-même : valeur.méthode()",
                v.texte(k - 1)
            )),
        };
        s.push_str(&ecrit);
        fin
    }

    /// Appel d'une méthode des textes, des listes, des dictionnaires ou des
    /// ensembles.
    fn methode(&mut self, v: &Vue, k: usize, s: &mut String, depart: usize) -> usize {
        let nom = v.texte(k + 1);
        let o = k + 2;
        let fin = v.paires[o] + 1;
        let args = v.morceaux(o + 1, fin - 1, ",");
        let nommes = args
            .iter()
            .any(|(a, b)| v.genre(*a) == Some(Genre::Nom) && v.suit(*a, *b, "="));
        // `t.endswith((".py", ".fe"))` : l'un de ces textes.
        let plusieurs = match args.as_slice() {
            [(a, b)] if v.est(*a, "(") && v.paires[*a] + 1 == *b => match nom {
                "startswith" => Some("startswith()"),
                "endswith" => Some("endswith()"),
                _ => None,
            },
            _ => None,
        };
        if let Some(aide) = self.aide_de_methode(plusieurs.unwrap_or(nom), args.len()) {
            let valeur = s.split_off(depart);
            let reste = self.arguments(v, o, &[]);
            let virgule = if args.is_empty() { "" } else { ", " };
            s.push_str(&format!("{aide}({valeur}{virgule}{reste})"));
            return fin;
        }
        let ensemble = v.est_nom(k - 1) && self.noms.ensembles.contains(v.texte(k - 1));
        match (nom, args.as_slice()) {
            ("pop", [cle, defaut]) => {
                let valeur = s.split_off(depart);
                let cle = self.expr(v, cle.0, cle.1);
                let defaut = self.expr(v, defaut.0, defaut.1);
                if valeur.contains('(') || cle.contains('(') {
                    s.push_str(&self.bloquer(
                        "retirer() n'a pas de valeur par défaut : vérifiez d'abord que la clé est là",
                    ));
                } else {
                    s.push_str(&format!(
                        "({valeur}.retirer({cle}) si {cle} dans {valeur} sinon {defaut})"
                    ));
                }
                return fin;
            }
            ("remove" | "discard", [_]) if !ensemble => {
                s.truncate(depart);
                s.push_str(&self.bloquer(
                    "retirer() attend un rang : liste.retirer(liste.position(valeur)), sur une ligne à part",
                ));
                return fin;
            }
            _ => {}
        }
        let connue = methode(nom).filter(|m| (m.min..=m.max).contains(&args.len()));
        match connue {
            Some(m) if !nommes || nom == "sort" => {
                s.push('.');
                s.push_str(m.nom);
                s.push_str(&format!("({})", self.arguments(v, o, TRI)));
                fin
            }
            _ if methode(nom).is_some() || METHODES_ABSENTES.contains(&nom) => {
                s.truncate(depart);
                s.push_str(&self.bloquer(&format!(
                    "« .{nom}(…) », écrit ainsi, n'a pas d'équivalent en Feron"
                )));
                fin
            }
            _ => {
                s.push('.');
                s.push_str(&self.noms.ecrire_un_membre(nom));
                k + 2
            }
        }
    }

    /// Paramètres d'une fonction, séparés par des virgules entre `a` et `b`.
    pub(super) fn parametres(&mut self, v: &Vue, a: usize, b: usize) -> String {
        let mut s = String::new();
        for (rang, (a, b)) in v.morceaux(a, b, ",").into_iter().enumerate() {
            if rang > 0 {
                s.push(',');
            }
            if rang > 0 || v.jetons[a].avant.contains('\n') {
                s.push_str(&v.jetons[a].avant);
            }
            let mut k = a;
            if v.est(k, "/") {
                let _ = self.bloquer("« / » entre les paramètres n'existe pas en Feron : ôtez-le");
                continue;
            }
            while v.est(k, "*") || v.est(k, "**") {
                s.push_str(v.texte(k));
                k += 1;
            }
            if k >= b {
                continue;
            }
            s.push_str(self.noms.ecrire(v.texte(k)));
            let egal = v.chercher(k, b, "=");
            if v.suit(k, b, ":") {
                if let Some(t) = self.annotation(v, k + 2, egal.unwrap_or(b)) {
                    s.push_str(": ");
                    s.push_str(&t);
                }
            }
            if let Some(egal) = egal {
                let annoncee = v.suit(k, b, ":");
                s.push_str(if annoncee { " = " } else { "=" });
                s.push_str(&self.expr(v, egal + 1, b));
            }
        }
        s
    }

    /// Un type annoncé. `None` si Feron ne sait pas le vérifier : mieux vaut
    /// alors ne rien annoncer.
    pub(super) fn annotation(&mut self, v: &Vue, a: usize, b: usize) -> Option<String> {
        if a >= b {
            return None;
        }
        let choix = v.morceaux(a, b, "|");
        if choix.len() > 1 {
            let types: Option<Vec<String>> = choix
                .into_iter()
                .map(|(a, b)| self.annotation(v, a, b))
                .collect();
            return Some(types?.join(" | "));
        }
        if v.genre(a) == Some(Genre::Texte) && a + 1 == b {
            let dedans = v.texte(a).trim_matches(['"', '\'']);
            let p = super::lecture::lire(dedans, v.jetons[a].ligne).ok()?;
            let portee = Some(self.noms.portee(v, a));
            let v = Vue {
                jetons: &p.jetons,
                paires: &p.paires,
                portee,
            };
            return self.annotation(&v, 0, p.jetons.len());
        }
        if v.est(a, "typing") && v.suit(a, b, ".") {
            return self.annotation(v, a + 2, b);
        }
        let nom = v.texte(a);
        if a + 1 == b {
            return Some(match nom {
                "None" => "rien".into(),
                "int" | "float" | "str" | "bool" | "list" | "dict" | "tuple" => valeur(nom)?.into(),
                "List" => "liste".into(),
                "Dict" => "dictionnaire".into(),
                "Tuple" => "tuple".into(),
                "set" | "Set" | "frozenset" | "FrozenSet" => {
                    self.ensemble = true;
                    "Ensemble".into()
                }
                _ if self.noms.classes.contains(nom) => self.noms.ecrire(nom).into(),
                _ => return None,
            });
        }
        if !v.suit(a, b, "[") || v.paires[a + 1] + 1 != b {
            return None;
        }
        let dedans: Vec<Option<String>> = v
            .morceaux(a + 2, b - 1, ",")
            .into_iter()
            .map(|(a, b)| self.annotation(v, a, b))
            .collect();
        let tous: Option<Vec<String>> = dedans.iter().cloned().collect();
        match nom {
            "Optional" => Some(format!("{} | rien", tous?.first()?)),
            "Union" => Some(tous?.join(" | ")),
            "Final" | "ClassVar" | "Annotated" => dedans.into_iter().next()?,
            "list" | "List" | "dict" | "Dict" | "tuple" | "Tuple" => {
                let feron = valeur(&nom.to_lowercase())?;
                Some(match tous {
                    Some(t) if !t.is_empty() => format!("{feron}[{}]", t.join(", ")),
                    _ => feron.into(),
                })
            }
            "set" | "Set" | "frozenset" | "FrozenSet" => {
                self.ensemble = true;
                Some("Ensemble".into())
            }
            _ => None,
        }
    }
}

/// Un nom réservé par Feron, utilisable comme membre une fois allongé.
pub(super) fn allonger(nom: &str) -> String {
    match est_reserve(nom) {
        true => format!("{nom}_"),
        false => nom.into(),
    }
}
