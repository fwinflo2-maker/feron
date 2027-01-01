//! Instructions : une ligne de Python en donne une ou plusieurs de Feron.

use super::expressions::{allonger, serre};
use super::lecture::{Genre, Ligne, Programme};
use super::noms::{Vue, ABSORBES};
use super::tables::{membre, module, ANNOTATIONS, ERREURS_VAGUES, VALEURS};
use super::Traducteur;

/// Un bloc ouvert, dont on écrit le contenu.
pub(super) struct Bloc {
    niveau: usize,
    mot: String,
    /// Vrai dès qu'une instruction y est écrite.
    rempli: bool,
    /// Ajouté en quittant le bloc.
    fermeture: Vec<(usize, String)>,
    /// Variable qui note comment le bloc s'est fini, si un `else` la lit.
    drapeau: Option<String>,
}

/// Ce que `@property` et les siens changent à la fonction qui suit.
#[derive(Clone, Copy, PartialEq)]
pub(super) enum Decor {
    Lue,
    Modifiee,
}

/// Un champ de `@dataclass` : sa ligne, son nom, son type, sa valeur.
struct Champ {
    ligne: usize,
    commentaire: String,
    nom: String,
    annotation: Option<String>,
    defaut: Option<String>,
}

const REPRISE: &str = "À REPRENDRE";

/// Retire les parenthèses qui entourent tout le morceau.
fn sans_parentheses(v: &Vue, a: usize, b: usize) -> (usize, usize) {
    match a < b && v.est(a, "(") && v.paires[a] + 1 == b {
        true => (a + 1, b - 1),
        false => (a, b),
    }
}

fn est_augmentee(signe: &str) -> bool {
    signe.len() > 1 && signe.ends_with('=') && !matches!(signe, "==" | "!=" | "<=" | ">=" | ":=")
}

impl Traducteur<'_> {
    pub(super) fn programme(&mut self, p: &Programme) {
        let v = Vue {
            jetons: &p.jetons,
            paires: &p.paires,
            portee: None,
        };
        let mut sautees: Vec<usize> = Vec::new();
        for (rang, ligne) in p.lignes.iter().enumerate() {
            let precedent = self.fermer(ligne.niveau);
            self.ligne = v.jetons[ligne.debut].ligne;
            for (niveau, texte) in &ligne.avant {
                if self.ligne <= 3 && (texte.starts_with("#!") || texte.contains("coding")) {
                    continue;
                }
                self.sorties.push(match texte.is_empty() {
                    true => (self.ligne, String::new()),
                    false => (self.ligne, format!("{}{texte}", self.marge(*niveau))),
                });
            }
            if sautees.contains(&rang) {
                continue;
            }
            self.portee = self.noms.portee(&v, ligne.debut);
            let avant = self.sorties.len();
            if v.est(ligne.debut, "@") {
                self.decorateur(&v, p, rang);
            } else if let Some(mot) = v.en_tete(ligne.debut, ligne.fin) {
                self.en_tete(&v, p, rang, mot, precedent.as_deref(), &mut sautees);
            } else {
                self.simples(&v, ligne, ligne.debut, ligne.niveau);
            }
            self.commenter(ligne, avant);
        }
        self.fermer(0);
        for (niveau, texte) in &p.fin {
            self.sorties
                .push((self.ligne, format!("{}{texte}", self.marge(*niveau))));
        }
    }

    /// Remet le commentaire de fin de ligne.
    fn commenter(&mut self, ligne: &Ligne, avant: usize) {
        if ligne.commentaire.is_empty() {
            return;
        }
        match self.sorties[avant..].last_mut() {
            Some((_, derniere)) => {
                derniere.push_str("  ");
                derniere.push_str(&ligne.commentaire);
            }
            None => self.sorties.push((
                self.ligne,
                format!("{}{}", self.marge(ligne.niveau), ligne.commentaire),
            )),
        }
    }

    /// Le retrait d'une ligne. Un `try` écrit en deux décale ce qu'il contient.
    fn marge(&self, niveau: usize) -> String {
        " ".repeat((niveau + self.doubles.len()) * 4)
    }

    pub(super) fn ecrire(&mut self, niveau: usize, texte: &str) {
        for bloc in &mut self.blocs {
            bloc.rempli |= bloc.niveau < niveau;
        }
        self.sorties
            .push((self.ligne, format!("{}{texte}", self.marge(niveau))));
    }

    /// Quitte les blocs qui ne contiennent plus ce niveau. Rend le mot du
    /// dernier bloc du même niveau : celui auquel un « else » répondrait.
    fn fermer(&mut self, niveau: usize) -> Option<String> {
        let mut dernier = None;
        self.drapeau = None;
        while self.blocs.last().is_some_and(|b| b.niveau >= niveau) {
            let Some(bloc) = self.blocs.pop() else { break };
            if !bloc.rempli {
                self.ecrire(bloc.niveau + 1, "rien");
            }
            for (niveau, texte) in &bloc.fermeture {
                self.ecrire(*niveau, texte);
            }
            self.drapeau = bloc.drapeau.filter(|_| bloc.niveau == niveau);
            dernier = (bloc.niveau == niveau).then_some(bloc.mot);
        }
        dernier
    }

    fn ouvrir(&mut self, niveau: usize, mot: &str) {
        self.blocs.push(Bloc {
            niveau,
            mot: mot.into(),
            rempli: false,
            fermeture: Vec::new(),
            drapeau: None,
        });
    }

    /// Dit ce qui reste à faire à la main, avec la ligne d'origine, et arrête
    /// le programme s'il passe par là : rien n'est sauté en silence.
    fn reprendre(&mut self, v: &Vue, niveau: usize, a: usize, b: usize, arreter: bool) {
        let mut messages = std::mem::take(&mut self.blocages);
        messages.dedup();
        for message in &messages {
            self.remarquer(message, true);
            self.ecrire_un_commentaire(niveau, &format!("# {REPRISE} : {message}"));
        }
        let mut origine = String::new();
        for (rang, jeton) in v.jetons[a..b].iter().enumerate() {
            if rang > 0 {
                origine.push_str(&jeton.avant);
            }
            origine.push_str(&jeton.texte);
        }
        for ligne in origine.lines() {
            self.ecrire_un_commentaire(niveau, &format!("#     {}", ligne.trim_end()));
        }
        if arreter {
            self.ecrire(niveau, &self.arret());
        }
    }

    fn arret(&self) -> String {
        format!(
            "échouer(\"à reprendre à la main : ligne {} du programme Python\")",
            self.ligne
        )
    }

    fn ecrire_un_commentaire(&mut self, niveau: usize, texte: &str) {
        self.sorties
            .push((self.ligne, format!("{}{texte}", self.marge(niveau))));
    }

    /// Les instructions simples de la ligne, depuis le jeton `debut`.
    fn simples(&mut self, v: &Vue, ligne: &Ligne, debut: usize, niveau: usize) {
        for (a, b) in v.morceaux(debut, ligne.fin, ";") {
            if a == b {
                continue;
            }
            self.ligne = v.jetons[a].ligne;
            self.portee = self.noms.portee(v, a);
            let lignes = self.instruction(v, a, b);
            if self.blocages.is_empty() {
                for texte in lignes {
                    self.ecrire(niveau, &texte);
                }
            } else {
                self.reprendre(v, niveau, a, b, true);
            }
        }
    }

    fn decorateur(&mut self, v: &Vue, p: &Programme, rang: usize) {
        let ligne = &p.lignes[rang];
        let (a, b) = (ligne.debut + 1, ligne.fin);
        let appel = v.chercher(a, b, "(");
        let nom = v.texte(appel.unwrap_or(b) - 1).to_string();
        match nom.as_str() {
            _ if self.decor.is_some() => {
                let _ = self.bloquer("une propriété de Feron n'a pas d'autre décorateur");
                self.perdre(v, ligne);
            }
            "property" | "cached_property" => self.decor = Some(Decor::Lue),
            "setter" => self.decor = Some(Decor::Modifiee),
            "staticmethod" => self.ecrire(ligne.niveau, "@statique"),
            "classmethod" => self.ecrire(ligne.niveau, "@de_classe"),
            "dataclass" => {
                self.fiche = true;
                let ordre = appel.and_then(|o| v.chercher(o + 1, v.paires[o], "order"));
                if ordre.is_some_and(|k| v.est(k + 2, "True")) {
                    let _ = self.bloquer(
                        "@dataclass(order=True) : écrivez __lt__ pour dire quel objet passe avant",
                    );
                    self.perdre(v, ligne);
                }
            }
            "abstractmethod" => self.noter(
                "@abstractmethod est retiré : Feron n'empêche pas de créer un objet incomplet",
            ),
            "deleter" => {
                let _ = self.bloquer("une propriété de Feron ne se supprime pas");
                self.perdre(v, ligne);
            }
            // Ne fait que recopier le nom et l'explication de la fonction.
            "wraps" => {}
            _ => {
                let decoree = p.lignes[rang..].iter().find(|l| !v.est(l.debut, "@"));
                let enumeration = decoree.is_some_and(|l| {
                    v.est(l.debut, "class") && self.noms.enums.contains(v.texte(l.debut + 1))
                });
                let ecrit = match enumeration {
                    true => self.bloquer("une énumération de Feron n'a pas de décorateur"),
                    false => self.expr(v, a, b),
                };
                match self.blocages.is_empty() {
                    true => self.ecrire(ligne.niveau, &format!("@{ecrit}")),
                    false => self.perdre(v, ligne),
                }
            }
        }
    }

    /// Décorateur à reprendre : ce qu'il décore s'arrêtera dès qu'on l'emploie.
    fn perdre(&mut self, v: &Vue, ligne: &Ligne) {
        self.decor_perdu = true;
        self.reprendre(v, ligne.niveau, ligne.debut, ligne.fin, false);
    }

    /// Une variable que les blocs en cours n'emploient pas déjà.
    fn nouveau_drapeau(&self, base: &str) -> String {
        let mut nom = self.noms.libre(base);
        while self.blocs.iter().any(|b| b.drapeau.as_ref() == Some(&nom)) {
            nom.push('_');
        }
        nom
    }

    /// Ligne qui ouvre un bloc, et ce qui la suit après les deux-points.
    fn en_tete(
        &mut self,
        v: &Vue,
        p: &Programme,
        rang: usize,
        mot: &str,
        precedent: Option<&str>,
        sautees: &mut Vec<usize>,
    ) {
        let ligne = &p.lignes[rang];
        let (debut, niveau) = (ligne.debut, ligne.niveau);
        let points = v.deux_points(debut, ligne.fin).unwrap_or(ligne.fin);
        let (a, b) = (debut + 1, points);
        let mut fiche = Vec::new();
        let suites = suites_de(v, p, rang);
        let mut drapeau = None;
        let ecrit = match mot {
            "if" | "while" | "elif" => {
                let condition = self.expr(v, a, b);
                let feron = match mot {
                    "if" => "si",
                    "while" => "tant que",
                    _ => "sinon si",
                };
                format!("{feron} {condition}:")
            }
            "else" if matches!(precedent, Some("if" | "elif")) => "sinon:".into(),
            "else" => match (self.drapeau.take(), precedent) {
                (Some(nom), Some("except")) => format!("si {nom}:"),
                (Some(nom), _) => format!("si non {nom}:"),
                (None, _) => self.bloquer("ce « else » n'a pas d'équivalent en Feron"),
            },
            "for" => {
                let dans = v.chercher(a, b, "in").unwrap_or(b);
                let cible = self.expr(v, a, dans);
                let valeurs = self.expr(v, dans + 1, b);
                format!("pour {cible} dans {valeurs}:")
            }
            "try" => "essayer:".into(),
            "finally" => {
                self.doubles.pop_if(|n| *n == niveau);
                "enfin:".into()
            }
            "except" => {
                let ecrit = self.rattraper(v, a, b);
                let toutes = ecrit.starts_with("rattraper Erreur:")
                    || ecrit.starts_with("rattraper Erreur comme ");
                let voulu = (a..b).any(|k| v.est(k, "Exception") || v.est(k, "BaseException"));
                // « Erreur » prendrait aussi ce qu'attendent les blocs suivants.
                match toutes && !voulu && suites.first() == Some(&"except") {
                    true => self.bloquer(
                        "Feron n'a pas cette erreur précise : ce bloc prendrait aussi celles des suivants",
                    ),
                    false => ecrit,
                }
            }
            "with" => {
                let dedans = sans_parentheses(v, a, b);
                let (a, b) = match v.chercher(dedans.0, dedans.1, "as") {
                    Some(_) => dedans,
                    None => (a, b),
                };
                format!("avec {}:", self.expr(v, a, b))
            }
            "async" if v.est(a, "def") => self.fonction(v, a, b, "asynchrone "),
            "async" => self.bloquer("« async for » et « async with » n'existent pas en Feron"),
            "def" => self.fonction(v, debut, b, ""),
            "class" => {
                let (ecrit, lignes) = self.classe(v, p, rang, b, sautees);
                fiche = lignes;
                ecrit
            }
            "match" => {
                self.choix_sans_reste = !self.a_un_reste(v, p, rang);
                format!("selon {}:", self.expr(v, a, b))
            }
            "case" => self.cas(v, a, b),
            _ => self.bloquer("cette ligne n'a pas d'équivalent en Feron"),
        };
        match mot {
            "for" | "while" if suites.first() == Some(&"else") => {
                let nom = self.nouveau_drapeau("arrêtée");
                self.ecrire(niveau, &format!("{nom} = faux"));
                drapeau = Some(nom);
            }
            "try" if suites.contains(&"else") => {
                // Ce que suit un « else » puis un « finally » s'écrit en deux :
                // un « essayer » pour les erreurs, dans un autre pour « enfin ».
                if suites.contains(&"finally") {
                    self.ecrire(niveau, "essayer:");
                    self.doubles.push(niveau);
                }
                let nom = self.nouveau_drapeau("réussi");
                self.ecrire(niveau, &format!("{nom} = faux"));
                drapeau = Some(nom);
            }
            "except" => drapeau = self.drapeau.take(),
            _ => {}
        }
        let bloque = !self.blocages.is_empty();
        // Un bloc qui reste à écrire garde sa forme : ce qu'il contient est
        // traduit, et le programme s'arrête s'il y arrive.
        let defini = ["def", "async"].contains(&mot);
        let perdu = (defini || mot == "class") && std::mem::take(&mut self.decor_perdu);
        let arret_dedans = bloque && (defini || mot == "except") || perdu && defini;
        if perdu && mot == "class" && !bloque {
            self.ecrire(niveau, &self.arret());
        }
        if bloque {
            let remplace = match mot {
                "if" => format!("si {}:", self.arret()),
                "elif" => format!("sinon si {}:", self.arret()),
                "while" => format!("tant que {}:", self.arret()),
                "for" | "async" if !v.est(a, "def") => {
                    format!("pour {} dans {}:", self.noms.libre("élément"), self.arret())
                }
                "match" => format!("selon {}:", self.arret()),
                "case" => format!("cas {}:", self.arret()),
                "except" => format!("rattraper {}:", self.sans_equivalent()),
                "def" | "async" => {
                    let nom = v.texte(if mot == "def" { a } else { a + 1 });
                    format!("fonction {}(*valeurs, **nommées):", allonger(nom))
                }
                "class" => format!("classe {}:", self.noms.ecrire(v.texte(a))),
                _ => format!("si {}:", self.arret()),
            };
            // Un décorateur ne peut pas précéder la ligne qui arrête le programme.
            for (_, ligne) in self.sorties.iter_mut().rev() {
                if mot != "class" || !ligne.trim_start().starts_with('@') {
                    break;
                }
                let marge = ligne.len() - ligne.trim_start().len();
                ligne.insert_str(marge, "#     ");
            }
            self.reprendre(v, niveau, debut, points, mot == "class");
            self.ecrire(niveau, &remplace);
        } else {
            self.ecrire(niveau, &ecrit);
        }
        self.ouvrir(niveau, mot);
        if let Some(bloc) = self.blocs.last_mut() {
            if let (Some(nom), "try") = (&drapeau, mot) {
                bloc.fermeture = vec![(niveau + 1, format!("{nom} = vrai"))];
            }
            bloc.drapeau = drapeau;
        }
        if defini {
            for noms in self.noms_du_dehors(v, p, rang) {
                self.ecrire(niveau + 1, &format!("modifie {noms}"));
            }
        }
        if mot == "match" && self.choix_sans_reste {
            if let Some(bloc) = self.blocs.last_mut() {
                bloc.fermeture = vec![(niveau + 1, "sinon:".into()), (niveau + 2, "rien".into())];
                bloc.rempli = true;
            }
        }
        if arret_dedans {
            self.ecrire(niveau + 1, &self.arret());
        }
        for (plus, texte) in fiche {
            self.ecrire(niveau + 1 + plus, &texte);
        }
        if points + 1 < ligne.fin {
            self.simples(v, ligne, points + 1, niveau + 1);
        }
    }

    fn rattraper(&mut self, v: &Vue, a: usize, b: usize) -> String {
        if a == b {
            return "rattraper:".into();
        }
        if v.est(a, "*") {
            return self.bloquer("« except* » n'existe pas en Feron");
        }
        let comme = v.chercher(a, b, "as");
        let (c, d) = sans_parentheses(v, a, comme.unwrap_or(b));
        let mut noms: Vec<String> = Vec::new();
        for (a, b) in v.morceaux(c, d, ",") {
            if v.est(a, "KeyboardInterrupt") || v.est(a, "SystemExit") {
                self.noter(
                    "Ctrl+C et quitter() arrêtent un programme Feron sans passer par ce bloc ; « enfin » s'exécute quand même",
                );
                continue;
            }
            let nom = self.expr(v, a, b);
            if !noms.contains(&nom) {
                noms.push(nom);
            }
        }
        if noms.is_empty() {
            noms.push(self.sans_equivalent());
        }
        // Erreur les attrape déjà toutes.
        if noms.iter().any(|n| n == "Erreur") {
            noms = vec!["Erreur".into()];
        }
        let mut s = match noms.as_slice() {
            [seul] => format!("rattraper {seul}"),
            plusieurs => format!("rattraper ({})", plusieurs.join(", ")),
        };
        if let Some(comme) = comme {
            s.push_str(" comme ");
            s.push_str(self.noms.ecrire(v.texte(comme + 1)));
        }
        s.push(':');
        s
    }

    fn sans_equivalent(&mut self) -> String {
        let nom = self.noms.libre("ErreurSansÉquivalent");
        self.sans_equivalent = Some(nom.clone());
        nom
    }

    /// Les `global` et `nonlocal` rangés dans un bloc de cette fonction : en
    /// Feron, « modifie » s'écrit à son début.
    fn noms_du_dehors(&self, v: &Vue, p: &Programme, rang: usize) -> Vec<String> {
        let niveau = p.lignes[rang].niveau;
        let corps = corps_de(p, rang);
        let mut noms = Vec::new();
        let mut i = corps.start;
        while i < corps.end {
            let ligne = &p.lignes[i];
            let mot = v.texte(ligne.debut);
            if ["def", "class", "async"].contains(&mot) {
                i = corps_de(p, i).end;
                continue;
            }
            if ["global", "nonlocal"].contains(&mot) && ligne.niveau > niveau + 1 {
                for (a, _) in v.morceaux(ligne.debut + 1, ligne.fin, ",") {
                    noms.push(self.noms.ecrire(v.texte(a)).to_string());
                }
            }
            i += 1;
        }
        noms.sort();
        noms.dedup();
        noms
    }

    fn fonction(&mut self, v: &Vue, def: usize, b: usize, tete: &str) -> String {
        let nom = v.texte(def + 1);
        let o = def + 2;
        if !v.est(o, "(") {
            return self.bloquer("les paramètres de type « def f[T] » n'existent pas en Feron");
        }
        let decor = self.decor.take();
        // Les types annoncés se lisent dans la portée qui entoure la fonction.
        let parametres = self.parametres(v, o + 1, v.paires[o]);
        let f = v.paires[o];
        let retour = match v.suit(f, b, "->") {
            true => self.annotation(v, f + 2, b),
            false => None,
        };
        let retour = retour.map_or(String::new(), |t| format!(" -> {t}"));
        let nom = match self.noms.dans_une_classe(v, def) {
            true => self.noms.ecrire_un_membre(nom),
            false => self.noms.ecrire(nom).into(),
        };
        let genre = match decor {
            Some(Decor::Lue) => "propriété",
            Some(Decor::Modifiee) => "propriété modifiée",
            None => "fonction",
        };
        format!("{tete}{genre} {nom}({parametres}){retour}:")
    }

    /// Une classe, et ce qu'il faut écrire au début de son corps.
    fn classe(
        &mut self,
        v: &Vue,
        p: &Programme,
        rang: usize,
        b: usize,
        sautees: &mut Vec<usize>,
    ) -> (String, Vec<(usize, String)>) {
        let mot = p.lignes[rang].debut;
        let fiche = std::mem::take(&mut self.fiche);
        let origine = v.texte(mot + 1);
        let nom = self.noms.ecrire(origine).to_string();
        if self.noms.enums.contains(origine) {
            let membre = |i: usize| v.suit(p.lignes[i].debut, p.lignes[i].fin, "=");
            let ecrit = match corps_de(p, rang).any(membre) {
                true => format!("énumération {nom}:"),
                false => self.bloquer("une énumération de Feron a au moins un membre"),
            };
            return (ecrit, Vec::new());
        }
        let mut bases = Vec::new();
        if v.suit(mot + 1, b, "(") {
            for (a, b) in v.morceaux(mot + 3, v.paires[mot + 2], ",") {
                if v.suit(a, b, "=") {
                    if v.est(a + 2, "ABCMeta") {
                        continue;
                    }
                    let ecrit = self.bloquer("Feron n'a pas de métaclasse");
                    return (ecrit, Vec::new());
                }
                let base = v.texte(b - 1);
                if ["object", "ABC", "Generic", "Protocol"].contains(&base) || v.est(b - 1, "]") {
                    continue;
                }
                if [
                    "Enum",
                    "IntEnum",
                    "StrEnum",
                    "Flag",
                    "NamedTuple",
                    "TypedDict",
                ]
                .contains(&base)
                {
                    let message = format!("une classe ne peut pas descendre de {base} en Feron");
                    return (self.bloquer(&message), Vec::new());
                }
                bases.push(self.expr(v, a, b));
            }
        } else if v.suit(mot + 1, b, "[") {
            let ecrit = self.bloquer("les paramètres de type « class C[T] » n'existent pas");
            return (ecrit, Vec::new());
        }
        if bases.len() > 1 {
            let ecrit = self.bloquer(
                "une classe Feron n'a qu'un parent : gardez-en un, et rangez les autres dans un attribut",
            );
            return (ecrit, Vec::new());
        }
        let parent = bases
            .pop()
            .map_or(String::new(), |base| format!("({base})"));
        if !fiche {
            return (format!("classe {nom}{parent}:"), Vec::new());
        }
        let champs = self.champs(v, p, rang);
        let corps = corps_de(p, rang);
        let prepare = corps
            .clone()
            .any(|i| v.est(p.lignes[i].debut + 1, "__post_init__"));
        let fixe = parent.is_empty()
            && !prepare
            && champs
                .iter()
                .all(|c| c.annotation.is_some() && !self.noms.changes.contains(&c.nom))
            // Une fiche n'accepte pas non plus d'attribut ajouté après coup.
            && !(p.lignes[rang].fin..corps.clone().last().map_or(0, |i| p.lignes[i].fin)).any(
                |k| {
                    v.est(k, ".")
                        && v.est(k - 1, "self")
                        && self.noms.changes.contains(v.texte(k + 1))
                },
            );
        // Les champs d'une fiche restent à leur place, traduits un par un.
        if fixe {
            return (format!("fiche {nom}:"), Vec::new());
        }
        if !parent.is_empty() {
            let ecrit =
                self.bloquer("une @dataclass qui descend d'une autre : écrivez son __init__");
            return (ecrit, Vec::new());
        }
        sautees.extend(champs.iter().map(|c| c.ligne));
        self.noter("@dataclass modifiable : la classe obtenue montre ses textes sans guillemets");
        let mut lignes = self.corps_modifiable(&nom, &champs, prepare);
        // L'explication de la classe reste devant.
        let premiere = &p.lignes[rang + 1..][..1];
        if let [l] = premiere {
            if v.genre(l.debut) == Some(Genre::Texte) && l.debut + 1 == l.fin {
                let explication = self.expr(v, l.debut, l.fin);
                lignes.splice(0..0, [(0, explication), (0, String::new())]);
                sautees.push(rang + 1);
            }
        }
        (format!("classe {nom}:"), lignes)
    }

    /// Ce que `@dataclass` ajoute à une classe dont les objets changent.
    fn corps_modifiable(
        &mut self,
        nom: &str,
        champs: &[Champ],
        prepare: bool,
    ) -> Vec<(usize, String)> {
        let mut lignes = Vec::new();
        let noms: Vec<String> = champs
            .iter()
            .map(|c| self.noms.ecrire_un_membre(&c.nom))
            .collect();
        let mut parametres = vec!["soi".to_string()];
        for (c, nom) in champs.iter().zip(&noms) {
            let annotation = c.annotation.as_ref().map(|t| format!(": {t}"));
            let defaut = c.defaut.as_ref().map(|d| format!(" = {d}"));
            parametres.push(format!(
                "{nom}{}{}",
                annotation.unwrap_or_default(),
                defaut.unwrap_or_default()
            ));
        }
        lignes.push((0, format!("fonction __init__({}):", parametres.join(", "))));
        for (c, nom) in champs.iter().zip(&noms) {
            lignes.push((1, format!("soi.{nom} = {nom}  {}", c.commentaire)));
        }
        if prepare {
            lignes.push((1, "soi.__post_init__()".into()));
        } else if noms.is_empty() {
            lignes.push((1, "rien".into()));
        }
        let egaux: Vec<String> = noms
            .iter()
            .map(|n| format!("soi.{n} == autre.{n}"))
            .collect();
        let montres: Vec<String> = noms.iter().map(|n| format!("{n}={{soi.{n}}}")).collect();
        lignes.push((0, String::new()));
        lignes.push((0, "fonction __eq__(soi, autre):".into()));
        let suite = egaux.iter().map(|e| format!(" et {e}")).collect::<String>();
        lignes.push((1, format!("renvoyer est_un(autre, {nom}){suite}")));
        lignes.push((0, String::new()));
        lignes.push((0, "fonction __repr__(soi):".into()));
        lignes.push((1, format!("renvoyer f\"{nom}({})\"", montres.join(", "))));
        lignes
    }

    fn champs(&mut self, v: &Vue, p: &Programme, rang: usize) -> Vec<Champ> {
        let niveau = p.lignes[rang].niveau + 1;
        let mut champs = Vec::new();
        for i in corps_de(p, rang) {
            let ligne = &p.lignes[i];
            let (a, b) = (ligne.debut, ligne.fin);
            if ligne.niveau != niveau || !v.est_nom(a) || !v.suit(a, b, ":") {
                continue;
            }
            if v.est(a + 2, "ClassVar") {
                continue;
            }
            let egal = v.chercher(a, b, "=");
            let annotation = self.annotation(v, a + 2, egal.unwrap_or(b));
            let defaut = egal.map(|egal| self.defaut_de_champ(v, egal + 1, b));
            champs.push(Champ {
                ligne: i,
                commentaire: ligne.commentaire.clone(),
                nom: v.texte(a).into(),
                annotation,
                defaut,
            });
        }
        champs
    }

    /// Valeur de départ d'un champ : Feron la refait pour chaque objet.
    fn defaut_de_champ(&mut self, v: &Vue, a: usize, b: usize) -> String {
        if !(v.est(a, "field") && v.suit(a, b, "(")) {
            return self.expr(v, a, b);
        }
        for (a, b) in v.morceaux(a + 2, b - 1, ",") {
            if v.est(a, "default") {
                return self.expr(v, a + 2, b);
            }
            if v.est(a, "default_factory") {
                return match v.texte(a + 2) {
                    "list" => "[]".into(),
                    "dict" => "{}".into(),
                    "lambda" if v.est(a + 3, ":") => self.expr(v, a + 4, b),
                    _ => format!("{}()", serre(&self.expr(v, a + 2, b))),
                };
            }
        }
        self.bloquer("ce champ de @dataclass a des réglages que Feron n'a pas")
    }

    fn a_un_reste(&self, v: &Vue, p: &Programme, rang: usize) -> bool {
        corps_de(p, rang).any(|i| {
            let ligne = &p.lignes[i];
            ligne.niveau == p.lignes[rang].niveau + 1
                && v.est(ligne.debut, "case")
                && v.est(ligne.debut + 1, "_")
                && v.est(ligne.debut + 2, ":")
        })
    }

    /// Un motif de `match` : des valeurs écrites, ou « _ ».
    fn cas(&mut self, v: &Vue, a: usize, b: usize) -> String {
        if v.est(a, "_") && a + 1 == b {
            return "sinon:".into();
        }
        let mut valeurs = Vec::new();
        for (a, b) in v.morceaux(a, b, "|") {
            let signe = usize::from(v.est(a, "-"));
            let simple = match v.genre(a + signe) {
                Some(Genre::Nombre | Genre::Texte) => a + signe + 1 == b,
                _ if b - a == 1 => ["None", "True", "False"].contains(&v.texte(a)),
                _ => (a..b).all(|k| v.est_nom(k) || v.est(k, ".")),
            };
            if !simple {
                return self.bloquer(
                    "ce « case » décrit la forme d'une valeur : Feron ne compare que des valeurs, écrivez des « si »",
                );
            }
            valeurs.push(self.expr(v, a, b));
        }
        format!("cas {}:", valeurs.join(", "))
    }

    /// Une instruction simple ; elle peut en donner plusieurs, ou aucune.
    fn instruction(&mut self, v: &Vue, a: usize, b: usize) -> Vec<String> {
        let un = |s: String| vec![s];
        if v.genre(a) == Some(Genre::Nom) {
            match v.texte(a) {
                "import" => return self.importer(v, a + 1, b),
                "from" => return self.importer_de(v, a + 1, b),
                "pass" => return un("rien".into()),
                "break" => {
                    let boucle = |b: &&Bloc| ["for", "while"].contains(&b.mot.as_str());
                    let drapeau = self.blocs.iter().rev().find(boucle);
                    let note = drapeau.and_then(|b| b.drapeau.as_ref());
                    let note = note.map(|nom| format!("{nom} = vrai"));
                    return note.into_iter().chain(["arrêter".into()]).collect();
                }
                "continue" => return un("continuer".into()),
                "type" if a + 2 < b && v.est_nom(a + 1) => {
                    return un(self.bloquer(
                        "« type X = … » n'existe pas en Feron : écrivez le type là où il sert",
                    ));
                }
                "return" if a + 1 == b => return un("renvoyer".into()),
                "return" => return un(format!("renvoyer {}", self.expr(v, a + 1, b))),
                "raise" => return un(self.echouer(v, a + 1, b)),
                "assert" => {
                    // `exige (a), b` se lirait comme un tuple.
                    let virgule = v.chercher(a + 1, b, ",").unwrap_or(b);
                    let (c, d) = sans_parentheses(v, a + 1, virgule);
                    let mut condition = self.expr(v, c, d);
                    if condition.contains('\n') {
                        condition =
                            match condition.contains(['#', '\\']) || condition.contains("\"\"\"") {
                                true => format!("non non ({condition})"),
                                false => condition
                                    .lines()
                                    .map(str::trim)
                                    .collect::<Vec<_>>()
                                    .join(" "),
                            };
                    }
                    let mut s = format!("exige {condition}");
                    if virgule < b {
                        s = format!("{s}, {}", self.expr(v, virgule + 1, b));
                    }
                    return un(s);
                }
                "del" => {
                    let (a, b) = sans_parentheses(v, a + 1, b);
                    return un(format!("supprimer {}", self.expr(v, a, b)));
                }
                "global" | "nonlocal" => {
                    let bloc = self.blocs.last().map_or("", |b| b.mot.as_str());
                    if self.noms.au_dehors(v, a) || !["def", "async"].contains(&bloc) {
                        return Vec::new();
                    }
                    return un(format!("modifie {}", self.expr(v, a + 1, b)));
                }
                "print" if v.genre(a + 1) == Some(Genre::Texte) => {
                    return un(self.bloquer("c'est du Python 2 : passez-le d'abord en Python 3"));
                }
                _ => {}
            }
        }
        if v.est(a, "...") && a + 1 == b {
            return un("rien".into());
        }
        if let Some(k) = (a..b).find(|k| {
            v.genre(*k) == Some(Genre::Signe)
                && est_augmentee(v.texte(*k))
                && v.chercher(a, b, v.texte(*k)) == Some(*k)
        }) {
            let cible = self.expr(v, a, k);
            let valeur = self.expr(v, k + 1, b);
            if v.est(k, "@=") {
                return un(self.bloquer("Feron n'a pas de produit de matrices « @ »"));
            }
            return un(format!("{cible} {} {valeur}", v.texte(k)));
        }
        if v.chercher(a, b, "=").is_some() {
            return self.donner(v, a, b);
        }
        if let Some(points) = v.deux_points(a, b) {
            return self.annoncer(v, a, points, b);
        }
        if let Some(lignes) = self.sur_place(v, a, b) {
            return lignes;
        }
        let ecrit = self.expr(v, a, b);
        match v.morceaux(a, b, ",").len() {
            1 => un(ecrit),
            _ => un(format!("({ecrit})")),
        }
    }

    /// `a = b = valeur` : Feron donne une valeur par ligne.
    fn donner(&mut self, v: &Vue, a: usize, b: usize) -> Vec<String> {
        let mut morceaux = v.morceaux(a, b, "=");
        let Some((c, d)) = morceaux.pop() else {
            return Vec::new();
        };
        let champ = v.est(c, "field") && self.noms.dans_une_classe(v, a);
        let valeur = match champ {
            true => self.defaut_de_champ(v, c, d),
            false => self.expr(v, c, d),
        };
        let mut lignes: Vec<String> = Vec::new();
        let mut premiere = String::new();
        // La valeur n'est calculée qu'une fois, puis recopiée depuis un nom.
        if let Some(seul) = morceaux.iter().position(|(a, b)| b - a == 1) {
            let cible = morceaux.remove(seul);
            morceaux.insert(0, cible);
        }
        let mut a_recopier = None;
        if morceaux.len() > 1 && morceaux[0].1 - morceaux[0].0 > 1 {
            let recopiable =
                d - c == 1 && (v.est_nom(c) || matches!(v.genre(c), Some(Genre::Nombre)));
            a_recopier = Some(match recopiable {
                true => valeur.clone(),
                false => {
                    let nom = self.noms.libre("valeur");
                    lignes.push(format!("{nom} = {valeur}"));
                    nom
                }
            });
        }
        for (rang, (a, b)) in morceaux.into_iter().enumerate() {
            let points = v.deux_points(a, b);
            // `[a, b] = c` : Feron écrit `a, b = c`.
            let crochets = v.est(a, "[") && v.paires[a] + 1 == b;
            let cible = match crochets {
                true => match v.chercher(a + 1, b - 1, ",") {
                    None => format!("({},)", self.expr(v, a + 1, b - 1)),
                    Some(_) => self.expr(v, a + 1, b - 1),
                },
                false => self.expr(v, a, points.unwrap_or(b)),
            };
            let annotation = points
                .filter(|p| *p == a + 1)
                .and_then(|p| self.annotation(v, p + 1, b));
            let annotation = annotation.map_or(String::new(), |t| format!(": {t}"));
            if let Some(nom) = &a_recopier {
                lignes.push(format!("{cible} = {nom}"));
            } else if rang == 0 {
                lignes.push(format!("{cible}{annotation} = {valeur}"));
                premiere = cible;
            } else {
                lignes.push(format!("{cible}{annotation} = {premiere}"));
            }
        }
        lignes
    }

    /// `x: int` sans valeur : utile dans une classe, sans effet ailleurs.
    fn annoncer(&mut self, v: &Vue, a: usize, points: usize, b: usize) -> Vec<String> {
        if !self.noms.dans_une_classe(v, a) || points != a + 1 {
            return Vec::new();
        }
        let nom = self.noms.ecrire_un_membre(v.texte(a));
        let annotation = self.annotation(v, points + 1, b);
        annotation.map_or(Vec::new(), |t| vec![format!("{nom}: {t}")])
    }

    /// Méthodes qui changent une collection sans rien rendre, seules sur leur
    /// ligne. `None` si l'instruction n'en est pas une.
    fn sur_place(&mut self, v: &Vue, a: usize, b: usize) -> Option<Vec<String>> {
        if !v.est(b - 1, ")") {
            return None;
        }
        let o = v.paires[b - 1];
        if o < a + 3 || !v.est(o - 2, ".") || v.racine(a, o - 2) != a {
            return None;
        }
        let nom = v.texte(o - 1);
        let objet = v.texte(o - 3);
        let natif = v.est_nom(o - 3) && self.noms.natifs.contains(objet);
        if self.noms.de_python.contains(v.texte(a)) || self.noms.methodes.contains(nom) && !natif {
            return None;
        }
        let args = v.morceaux(o + 1, b - 1, ",");
        // `d.setdefault(cle, []).append(x)`
        if (nom == "append" || nom == "add") && v.est(o - 3, ")") {
            let interne = v.paires[o - 3];
            if interne >= a + 3 && v.est(interne - 1, "setdefault") {
                let args = v.morceaux(interne + 1, o - 3, ",");
                if let [cle, defaut] = args.as_slice() {
                    let valeur = self.expr(v, a, interne - 2);
                    let cle = self.expr(v, cle.0, cle.1);
                    let defaut = self.expr(v, defaut.0, defaut.1);
                    let ajoute = self.arguments(v, o, &[]);
                    return Some(vec![
                        format!("si {cle} pas dans {valeur}:"),
                        format!("    {valeur}[{cle}] = {defaut}"),
                        format!("{valeur}[{cle}].ajouter({ajoute})"),
                    ]);
                }
            }
        }
        let ensemble = self.noms.ensembles.contains(objet);
        let utile = matches!(
            (nom, args.len()),
            ("remove" | "discard" | "extend" | "update", 1)
                | ("clear", 0)
                | ("setdefault" | "pop", 2)
        );
        if !utile {
            return None;
        }
        let valeur = self.expr(v, a, o - 2);
        if args.iter().any(|(a, b)| v.suit(*a, *b, "=")) {
            return None;
        }
        let args: Vec<String> = args.iter().map(|(a, b)| self.expr(v, *a, *b)).collect();
        let x = self.noms.libre("élément");
        Some(match (nom, args.as_slice()) {
            ("remove", [y]) if ensemble => vec![format!("{valeur}.retirer({y})")],
            ("remove", [y]) => vec![format!("{valeur}.retirer({valeur}.position({y}))")],
            ("discard", [y]) => vec![
                format!("si {y} dans {valeur}:"),
                format!("    {valeur}.retirer({y})"),
            ],
            ("extend", [y]) => vec![
                format!("pour {x} dans liste({y}):"),
                format!("    {valeur}.ajouter({x})"),
            ],
            ("update", [y]) if ensemble => vec![
                format!("pour {x} dans {y}:"),
                format!("    {valeur}.ajouter({x})"),
            ],
            ("update", [y]) => {
                let c = self.noms.libre("clé");
                vec![
                    format!("pour {c}, {x} dans {}.éléments():", serre(y)),
                    format!("    {valeur}[{c}] = {x}"),
                ]
            }
            ("clear", []) if ensemble => {
                self.ensemble = true;
                vec![format!("{valeur} = Ensemble()")]
            }
            ("clear", []) if self.noms.dictionnaires.contains(objet) => vec![
                format!("pour {x} dans liste({valeur}):"),
                format!("    {valeur}.retirer({x})"),
            ],
            ("clear", []) if natif => vec![format!("supprimer {valeur}[:]")],
            ("setdefault", [cle, defaut]) => vec![
                format!("si {cle} pas dans {valeur}:"),
                format!("    {valeur}[{cle}] = {defaut}"),
            ],
            ("pop", [cle, _]) => vec![
                format!("si {cle} dans {valeur}:"),
                format!("    {valeur}.retirer({cle})"),
            ],
            _ => return None,
        })
    }

    fn echouer(&mut self, v: &Vue, a: usize, b: usize) -> String {
        if a == b {
            return "échouer()".into();
        }
        let cause = v.chercher(a, b, "from");
        let b = cause.unwrap_or(b);
        if cause.is_some_and(|k| !v.est(k + 1, "None")) {
            self.noter("« raise … from … » : Feron ne garde pas l'erreur d'origine");
        }
        // `raise ValueError` crée l'erreur, `raise e` renvoie celle qu'on tient.
        let nom = v.texte(a);
        let erreur = self.noms.classes.contains(nom)
            || !self.noms.est_du_programme(v, a)
                && (ERREURS_VAGUES.contains(&nom) || VALEURS.iter().any(|(p, _)| *p == nom));
        let appel = if a + 1 == b && erreur { "()" } else { "" };
        format!("échouer({}{appel})", self.expr(v, a, b))
    }

    fn importer(&mut self, v: &Vue, a: usize, b: usize) -> Vec<String> {
        let mut lignes = Vec::new();
        for (a, b) in v.morceaux(a, b, ",") {
            let comme = v.chercher(a, b, "as");
            let fin = comme.unwrap_or(b);
            let source: String = (a..fin).map(|k| v.texte(k)).collect();
            let local = v.texte(comme.map_or(a, |k| k + 1));
            if let Some(python) = self.noms.modules.get(local) {
                let nom = self.noms.nom_de_module(python, local);
                let feron = module(python).map_or(*python, |(feron, _)| feron);
                lignes.push(match nom == feron {
                    true => format!("importer {feron}"),
                    false => format!("importer {feron} comme {nom}"),
                });
                continue;
            }
            let ailleurs = || {
                (2..v.jetons.len()).any(|k| {
                    v.est(k - 2, local) && v.est(k - 1, ".") && !absorbe(&source, v.texte(k))
                })
            };
            if ABSORBES.contains(&source.as_str()) && !ailleurs()
                || source == "sys" && self.noms.sys_pour_quitter
            {
                continue;
            }
            self.noter_la_bibliotheque(&source);
            let comme = comme.map_or(String::new(), |_| {
                format!(" comme {}", self.noms.ecrire(local))
            });
            lignes.push(format!("importer {source}{comme}"));
        }
        lignes
    }

    fn noter_la_bibliotheque(&mut self, source: &str) {
        let racine = source.split('.').next().unwrap_or(source);
        self.noter(&format!(
            "« {racine} » reste une bibliothèque Python : Feron l'emploie telle quelle, si Python est installé"
        ));
    }

    fn importer_de(&mut self, v: &Vue, a: usize, b: usize) -> Vec<String> {
        let Some(mot) = v.chercher(a, b, "import") else {
            return vec![self.bloquer("cet import ne se lit pas")];
        };
        let source: String = (a..mot).map(|k| v.texte(k)).collect();
        let voisin = source.starts_with('.');
        let source = source.trim_start_matches('.').to_string();
        let (c, d) = sans_parentheses(v, mot + 1, b);
        if v.est(c, "*") {
            return vec![self.bloquer("« import * » : nommez ce que vous prenez à ce module")];
        }
        if source.is_empty() {
            return vec![self.bloquer("« from . import … » : écrivez « importer module »")];
        }
        let fournie = module(&source);
        let mut de_feron = Vec::new();
        let mut de_python = Vec::new();
        for (a, b) in v.morceaux(c, d, ",") {
            let nom = v.texte(a);
            if absorbe(&source, nom) {
                continue;
            }
            let local = v.texte(b - 1);
            let ecrit = self.noms.ecrire(local);
            match fournie.and_then(|(_, membres)| membre(membres, nom)) {
                Some(feron) if feron == ecrit => de_feron.push(feron.to_string()),
                Some(feron) => de_feron.push(format!("{feron} comme {ecrit}")),
                None if ecrit == nom => de_python.push(nom.to_string()),
                None => de_python.push(format!("{nom} comme {ecrit}")),
            }
        }
        let mut lignes = Vec::new();
        if let (Some((feron, _)), false) = (fournie, de_feron.is_empty()) {
            lignes.push(format!("depuis {feron} importer {}", de_feron.join(", ")));
        }
        if !de_python.is_empty() {
            if ["dataclasses", "abc", "enum"].contains(&source.as_str()) {
                return vec![self.bloquer(&format!(
                    "{} de « {source} » n'a pas d'équivalent en Feron",
                    de_python.join(", ")
                ))];
            }
            if !voisin {
                self.noter_la_bibliotheque(&source);
            }
            lignes.push(format!("depuis {source} importer {}", de_python.join(", ")));
        }
        lignes
    }
}

/// Lignes du bloc que la ligne `rang` ouvre.
/// Les mots qui continuent cette instruction : « except », « else »…
fn suites_de<'a>(v: &'a Vue, p: &Programme, rang: usize) -> Vec<&'a str> {
    let mut mots = Vec::new();
    let mut i = corps_de(p, rang).end;
    while let Some(ligne) = p.lignes.get(i) {
        let mot = v.texte(ligne.debut);
        let suite = ["except", "else", "elif", "finally"].contains(&mot);
        if !suite || ligne.niveau != p.lignes[rang].niveau {
            break;
        }
        mots.push(mot);
        i = corps_de(p, i).end;
    }
    mots
}

/// Vrai pour ce que la traduction remplace : l'import ne sert plus.
fn absorbe(source: &str, nom: &str) -> bool {
    match source {
        "__future__" => true,
        "typing" => ANNOTATIONS.contains(&nom),
        "dataclasses" => ["dataclass", "field"].contains(&nom),
        "abc" => ["ABC", "ABCMeta", "abstractmethod"].contains(&nom),
        "enum" => nom == "Enum",
        "functools" => nom == "wraps",
        "sys" => nom == "exit",
        _ => false,
    }
}

fn corps_de(p: &Programme, rang: usize) -> std::ops::Range<usize> {
    let niveau = p.lignes[rang].niveau;
    let suite = &p.lignes[rang + 1..];
    let fin = suite.iter().position(|l| l.niveau <= niveau);
    rang + 1..rang + 1 + fin.unwrap_or(suite.len())
}
