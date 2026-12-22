//! Analyse syntaxique des expressions, par descente récursive avec niveaux
//! de priorité. La grammaire est décrite dans `docs/GRAMMAIRE.md`.

use crate::ast::{Expression, Noeud, OpBinaire, OpComparaison, OpUnaire};
use crate::erreurs::{Erreur, Etendue, Genre};
use crate::lexer::{Jeton, MotCle, TypeJeton};

/// Imbrication maximale (parenthèses, `non`, signes, puissances).
pub const IMBRICATION_MAX: usize = 200;
/// Hauteur maximale de l'arbre, par exemple le nombre de `+` d'une somme.
pub const HAUTEUR_MAX: usize = 1000;

// Priorités, de la plus faible à la plus forte.
const OU: u8 = 1;
const ET: u8 = 2;
const NON: u8 = 3;
const COMPARAISON: u8 = 4;
const SOMME: u8 = 5;
const PRODUIT: u8 = 6;
const SIGNE: u8 = 7;
const PUISSANCE: u8 = 8;

pub fn analyser(jetons: &[Jeton]) -> Result<Vec<Expression>, Erreur> {
    let mut parser = Parser {
        jetons,
        pos: 0,
        imbrication: 0,
    };
    let mut programme = Vec::new();
    while parser.genre() != Some(&TypeJeton::Fin) && parser.pos < jetons.len() {
        programme.push(parser.expression(OU)?);
        match parser.genre() {
            Some(TypeJeton::NouvelleLigne) => parser.pos += 1,
            Some(TypeJeton::Fin) | None => break,
            Some(_) => return Err(parser.suite_inattendue()),
        }
    }
    Ok(programme)
}

struct Parser<'a> {
    jetons: &'a [Jeton],
    pos: usize,
    imbrication: usize,
}

impl<'a> Parser<'a> {
    fn genre(&self) -> Option<&'a TypeJeton> {
        self.jetons.get(self.pos).map(|j| &j.genre)
    }

    fn etendue(&self) -> Etendue {
        self.jetons
            .get(self.pos)
            .or(self.jetons.last())
            .map_or(Etendue::nouvelle(1, 1, 1), |j| j.etendue)
    }

    fn est_symbole(&self, symbole: &str) -> bool {
        matches!(self.genre(), Some(TypeJeton::Symbole(s)) if *s == symbole)
    }

    fn expression(&mut self, minimum: u8) -> Result<Expression, Erreur> {
        if self.imbrication >= IMBRICATION_MAX {
            return Err(Erreur::nouvelle(
                Genre::Syntaxe,
                format!("expression trop imbriquée (plus de {IMBRICATION_MAX} niveaux)"),
                self.etendue(),
            )
            .avec_aide("découpez-la en plusieurs expressions"));
        }
        self.imbrication += 1;
        let resultat = self.operation(minimum);
        self.imbrication -= 1;
        resultat
    }

    fn operation(&mut self, minimum: u8) -> Result<Expression, Erreur> {
        let mut gauche = self.prefixe(minimum)?;
        loop {
            if let Some((op, priorite)) = self.operateur_binaire() {
                if priorite < minimum {
                    return Ok(gauche);
                }
                let etendue = self.etendue();
                self.pos += 1;
                // `**` est associatif à droite et accepte un signe : 2 ** -1.
                let droite = self.expression(if op == OpBinaire::Puissance {
                    SIGNE
                } else {
                    priorite + 1
                })?;
                gauche = noeud(
                    Noeud::Binaire(op, Box::new(gauche), Box::new(droite)),
                    etendue,
                )?;
            } else if self.operateur_comparaison().is_some() && COMPARAISON >= minimum {
                let etendue = self.etendue();
                let mut suites = Vec::new();
                while let Some(op) = self.operateur_comparaison() {
                    let e = self.etendue();
                    self.pos += 1;
                    suites.push((op, e, self.expression(SOMME)?));
                }
                gauche = noeud(Noeud::Comparaison(Box::new(gauche), suites), etendue)?;
            } else {
                return Ok(gauche);
            }
        }
    }

    fn operateur_binaire(&self) -> Option<(OpBinaire, u8)> {
        Some(match self.genre()? {
            TypeJeton::Mot(MotCle::Ou) => (OpBinaire::Ou, OU),
            TypeJeton::Mot(MotCle::Et) => (OpBinaire::Et, ET),
            TypeJeton::Symbole("+") => (OpBinaire::Plus, SOMME),
            TypeJeton::Symbole("-") => (OpBinaire::Moins, SOMME),
            TypeJeton::Symbole("*") => (OpBinaire::Fois, PRODUIT),
            TypeJeton::Symbole("/") => (OpBinaire::Divise, PRODUIT),
            TypeJeton::Symbole("//") => (OpBinaire::DiviseEntier, PRODUIT),
            TypeJeton::Symbole("%") => (OpBinaire::Reste, PRODUIT),
            TypeJeton::Symbole("**") => (OpBinaire::Puissance, PUISSANCE),
            _ => return None,
        })
    }

    fn operateur_comparaison(&self) -> Option<OpComparaison> {
        Some(match self.genre()? {
            TypeJeton::Symbole("==") => OpComparaison::Egal,
            TypeJeton::Symbole("!=") => OpComparaison::Different,
            TypeJeton::Symbole("<") => OpComparaison::Inferieur,
            TypeJeton::Symbole("<=") => OpComparaison::InferieurEgal,
            TypeJeton::Symbole(">") => OpComparaison::Superieur,
            TypeJeton::Symbole(">=") => OpComparaison::SuperieurEgal,
            _ => return None,
        })
    }

    fn prefixe(&mut self, minimum: u8) -> Result<Expression, Erreur> {
        let (op, priorite) = match self.genre() {
            Some(TypeJeton::Mot(MotCle::Non)) if minimum <= NON => (OpUnaire::Non, NON),
            Some(TypeJeton::Mot(MotCle::Non)) => {
                return Err(self
                    .erreur("« non » doit être entre parenthèses ici")
                    .avec_aide("écrivez (non ...)"))
            }
            Some(TypeJeton::Symbole("+")) => (OpUnaire::Plus, SIGNE),
            Some(TypeJeton::Symbole("-")) => (OpUnaire::Moins, SIGNE),
            _ => return self.primaire(),
        };
        let etendue = self.etendue();
        self.pos += 1;
        let operande = self.expression(priorite)?;
        noeud(Noeud::Unaire(op, Box::new(operande)), etendue)
    }

    fn primaire(&mut self) -> Result<Expression, Erreur> {
        let etendue = self.etendue();
        let feuille = match self.genre() {
            Some(TypeJeton::Entier(n)) => Noeud::Entier(*n),
            Some(TypeJeton::Decimal(d)) => Noeud::Decimal(*d),
            Some(TypeJeton::Texte(t)) => Noeud::Texte(t.clone()),
            Some(TypeJeton::Mot(MotCle::Vrai)) => Noeud::Booleen(true),
            Some(TypeJeton::Mot(MotCle::Faux)) => Noeud::Booleen(false),
            Some(TypeJeton::Mot(MotCle::Rien)) => Noeud::Rien,
            Some(TypeJeton::Nom(nom)) => {
                self.pos += 1;
                if !self.est_symbole("(") {
                    return noeud(Noeud::Nom(nom.clone()), etendue);
                }
                self.pos += 1;
                let arguments = self.arguments()?;
                return noeud(Noeud::Appel(nom.clone(), arguments), etendue);
            }
            Some(TypeJeton::Symbole("(")) => {
                self.pos += 1;
                if self.est_symbole(")") {
                    return Err(self
                        .erreur("parenthèses vides")
                        .avec_aide("placez une expression entre les parenthèses"));
                }
                let interieur = self.expression(OU)?;
                if self.est_symbole(",") {
                    return Err(self
                        .erreur("les tuples ne sont pas encore disponibles")
                        .avec_aide("ils arrivent en phase 2"));
                }
                self.fermer_parenthese()?;
                return Ok(interieur);
            }
            _ => return Err(self.expression_attendue()),
        };
        self.pos += 1;
        noeud(feuille, etendue)
    }

    fn arguments(&mut self) -> Result<Vec<Expression>, Erreur> {
        let mut arguments = Vec::new();
        while !self.est_symbole(")") {
            arguments.push(self.expression(OU)?);
            if !self.est_symbole(",") {
                break;
            }
            self.pos += 1;
        }
        self.fermer_parenthese()?;
        Ok(arguments)
    }

    fn fermer_parenthese(&mut self) -> Result<(), Erreur> {
        if !self.est_symbole(")") {
            return Err(self.suite_inattendue());
        }
        self.pos += 1;
        Ok(())
    }

    fn erreur(&self, message: impl Into<String>) -> Erreur {
        Erreur::nouvelle(Genre::Syntaxe, message, self.etendue())
    }

    /// Une expression devait commencer ici.
    fn expression_attendue(&self) -> Erreur {
        match self.genre() {
            Some(TypeJeton::Indentation) => self
                .erreur("indentation inattendue")
                .avec_aide("supprimez les espaces en début de ligne"),
            Some(TypeJeton::Mot(MotCle::Importer | MotCle::Depuis)) => self
                .erreur("l'import de modules n'est pas encore disponible")
                .avec_aide("il arrive en phase 3, avec le pont Python"),
            Some(TypeJeton::Mot(m)) if !matches!(m, MotCle::Et | MotCle::Ou) => self
                .erreur(format!("« {} » n'est pas encore disponible", m.texte()))
                .avec_aide("la phase 1 évalue des expressions ; ce mot-clé arrive en phase 2"),
            Some(TypeJeton::Symbole(s @ ("[" | "{"))) => self
                .erreur(format!("« {s} » n'est pas encore disponible"))
                .avec_aide("les listes et les dictionnaires arrivent en phase 2"),
            Some(TypeJeton::NouvelleLigne | TypeJeton::Fin) | None => {
                self.erreur("expression incomplète : il manque une valeur à la fin")
            }
            Some(autre) => self.erreur(format!("valeur attendue, « {autre} » trouvé")),
        }
    }

    /// L'expression est terminée mais la ligne continue.
    fn suite_inattendue(&self) -> Erreur {
        match self.genre() {
            Some(TypeJeton::Symbole("=")) => self
                .erreur("l'affectation n'est pas encore disponible")
                .avec_aide("les variables arrivent en phase 2 ; pour comparer, écrivez =="),
            Some(TypeJeton::Symbole(";")) => self
                .erreur("« ; » n'existe pas en Feron")
                .avec_aide("écrivez une expression par ligne"),
            Some(TypeJeton::Symbole("!")) => self
                .erreur("« ! » n'existe pas en Feron")
                .avec_aide("la négation s'écrit non, la différence s'écrit !="),
            Some(TypeJeton::Symbole(s @ ("." | "["))) => self
                .erreur(format!("« {s} » n'est pas encore disponible ici"))
                .avec_aide("l'accès aux éléments arrive dans une phase suivante"),
            Some(autre) => self
                .erreur(format!("« {autre} » inattendu après une expression"))
                .avec_aide("il manque peut-être un opérateur ou une virgule"),
            None => self.erreur("fin du programme inattendue"),
        }
    }
}

/// Construit un nœud en vérifiant la hauteur de l'arbre.
fn noeud(noeud: Noeud, etendue: Etendue) -> Result<Expression, Erreur> {
    let mut expression = Expression {
        noeud,
        etendue,
        hauteur: 1,
    };
    let enfants = expression.enfants();
    let hauteur = 1 + enfants.iter().map(|e| e.hauteur).max().unwrap_or(0);
    if hauteur > HAUTEUR_MAX {
        return Err(Erreur::nouvelle(
            Genre::Syntaxe,
            format!("expression trop longue (plus de {HAUTEUR_MAX} opérations enchaînées)"),
            etendue,
        )
        .avec_aide("découpez-la en plusieurs expressions"));
    }
    expression.hauteur = hauteur;
    Ok(expression)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::lexer::decouper;

    fn analyse(source: &str) -> Result<Vec<Expression>, Erreur> {
        analyser(&decouper(source)?)
    }

    /// Écriture préfixée de l'arbre : `1 + 2` devient `(+ 1 2)`.
    fn forme(e: &Expression) -> String {
        let enfants: Vec<_> = e.enfants().into_iter().map(forme).collect();
        if enfants.is_empty() {
            e.libelle()
        } else {
            format!("({} {})", e.libelle(), enfants.join(" "))
        }
    }

    fn arbre(source: &str) -> String {
        forme(&analyse(source).unwrap()[0])
    }

    #[test]
    fn priorites() {
        for (source, attendu) in [
            ("1 + 2 * 3", "(+ 1 (* 2 3))"),
            ("(1 + 2) * 3", "(* (+ 1 2) 3)"),
            ("1 - 2 - 3", "(- (- 1 2) 3)"),
            ("2 ** 3 ** 2", "(** 2 (** 3 2))"),
            ("-2 ** 2", "(- (** 2 2))"),
            ("2 ** -1", "(** 2 (- 1))"),
            ("2 ** -1 * 3", "(* (** 2 (- 1)) 3)"),
            ("-1 + 2", "(+ (- 1) 2)"),
            ("a ou b et c", "(ou a (et b c))"),
            ("non a et b", "(et (non a) b)"),
            ("non a == b", "(non (== a b))"),
            ("1 < 2 + 3 <= 4", "(< <= 1 (+ 2 3) 4)"),
            ("1 < 2 et 3 > 2", "(et (< 1 2) (> 3 2))"),
            ("7 // 2 % 3", "(% (// 7 2) 3)"),
        ] {
            assert_eq!(arbre(source), attendu, "{source}");
        }
    }

    #[test]
    fn appels() {
        assert_eq!(arbre("afficher(1, 2 + 3,)"), "(afficher() 1 (+ 2 3))");
        assert_eq!(arbre("afficher()"), "afficher()");
    }

    #[test]
    fn plusieurs_lignes() {
        assert_eq!(analyse("1\n\n2 # deux\n(3 +\n 4)\n").unwrap().len(), 3);
        assert_eq!(analyse("").unwrap().len(), 0);
    }

    #[test]
    fn erreurs_situees() {
        for (source, ligne, colonne, extrait) in [
            ("1 +", 1, 4, "incomplète"),
            ("1 2", 1, 3, "inattendu"),
            ("1\n  2", 2, 1, "indentation"),
            ("x = 3", 1, 3, "affectation"),
            ("si vrai:", 1, 1, "pas encore"),
            ("importer numpy comme np", 1, 1, "import"),
            ("[1, 2]", 1, 1, "pas encore"),
            ("()", 1, 2, "vides"),
            ("(1, 2)", 1, 3, "tuples"),
            ("1 + non vrai", 1, 5, "parenthèses"),
            ("* 3", 1, 1, "valeur attendue"),
            ("et 3", 1, 1, "valeur attendue"),
            ("afficher(1 2)", 1, 12, "inattendu"),
            ("afficher(,)", 1, 10, "valeur attendue"),
            ("1;", 1, 2, "n'existe pas"),
        ] {
            let e = analyse(source).unwrap_err();
            assert_eq!(
                (e.etendue.ligne, e.etendue.colonne),
                (ligne, colonne),
                "{source}"
            );
            assert!(e.message.contains(extrait), "{source} : {}", e.message);
        }
    }
}
