//! Petites fonctions ajoutées en tête de la traduction quand Python a une
//! méthode que Feron n'a pas. Elles donnent exactement le même résultat.

pub struct Aide {
    python: &'static str,
    min: usize,
    max: usize,
    pub nom: &'static str,
    /// Paramètres et corps ; le nom est mis devant, au besoin allongé.
    pub suite: &'static str,
}

const fn aide(
    python: &'static str,
    (min, max): (usize, usize),
    nom: &'static str,
    suite: &'static str,
) -> Aide {
    Aide {
        python,
        min,
        max,
        nom,
        suite,
    }
}

const CHIFFRES: &str = "(t):
    pour c dans t:
        si c pas dans \"0123456789\":
            renvoyer faux
    renvoyer t != \"\"";

pub const AIDES: [Aide; 26] = [
    aide("all", (1, 1), "tous", "(valeurs):
    pour v dans valeurs:
        si non v:
            renvoyer faux
    renvoyer vrai"),
    aide("any", (1, 1), "au_moins_un", "(valeurs):
    pour v dans valeurs:
        si v:
            renvoyer vrai
    renvoyer faux"),
    aide("find", (1, 1), "rang_ou_moins_un", "(t, cherché):
    rang = t.position(cherché)
    renvoyer -1 si rang est rien sinon rang"),
    aide("index", (1, 1), "rang_de", "(valeurs, cherchée):
    rang = valeurs.position(cherchée)
    si rang est rien:
        échouer(ErreurValeur(\"cette valeur n'y est pas\"))
    renvoyer rang"),
    aide("zfill", (1, 1), "zéros_devant", "(t, largeur):
    signe = t[:1] si t[:1] dans (\"+\", \"-\") sinon \"\"
    renvoyer signe + \"0\" * (largeur - longueur(t)) + t[longueur(signe):]"),
    aide("ljust", (1, 2), "caler_à_gauche", "(t, largeur, signe=\" \"):
    renvoyer t + signe * (largeur - longueur(t))"),
    aide("rjust", (1, 2), "caler_à_droite", "(t, largeur, signe=\" \"):
    renvoyer signe * (largeur - longueur(t)) + t"),
    aide("center", (1, 2), "centrer", "(t, largeur, signe=\" \"):
    reste = largeur - longueur(t)
    si reste <= 0:
        renvoyer t
    avant = reste // 2 + (reste % 2) * (largeur % 2)
    renvoyer signe * avant + t + signe * (reste - avant)"),
    aide("lstrip", (0, 1), "sans_début", "(t, signes=rien):
    début = 0
    tant que début < longueur(t) et (t[début].nettoyer() == \"\" si signes est rien sinon t[début] dans signes):
        début += 1
    renvoyer t[début:]"),
    aide("rstrip", (0, 1), "sans_fin", "(t, signes=rien):
    fin = longueur(t)
    tant que fin > 0 et (t[fin - 1].nettoyer() == \"\" si signes est rien sinon t[fin - 1] dans signes):
        fin -= 1
    renvoyer t[:fin]"),
    aide("strip", (1, 1), "sans_bords", "(t, signes):
    tant que t != \"\" et t[0] dans signes:
        t = t[1:]
    tant que t != \"\" et t[-1] dans signes:
        t = t[:-1]
    renvoyer t"),
    aide("isdigit", (0, 0), "est_en_chiffres", CHIFFRES),
    aide("isdecimal", (0, 0), "est_en_chiffres", CHIFFRES),
    aide("isnumeric", (0, 0), "est_en_chiffres", CHIFFRES),
    aide("isalpha", (0, 0), "est_en_lettres", "(t):
    pour c dans t:
        si c.majuscules() == c.minuscules():
            renvoyer faux
    renvoyer t != \"\""),
    aide("isalnum", (0, 0), "est_alphanumérique", "(t):
    pour c dans t:
        si c pas dans \"0123456789\" et c.majuscules() == c.minuscules():
            renvoyer faux
    renvoyer t != \"\""),
    aide("isspace", (0, 0), "est_blanc", "(t):
    renvoyer t != \"\" et t.nettoyer() == \"\""),
    aide("isupper", (0, 0), "est_en_majuscules", "(t):
    renvoyer t == t.majuscules() et t != t.minuscules()"),
    aide("islower", (0, 0), "est_en_minuscules", "(t):
    renvoyer t == t.minuscules() et t != t.majuscules()"),
    aide("capitalize", (0, 0), "capitale_au_début", "(t):
    renvoyer t[:1].majuscules() + t[1:].minuscules()"),
    aide("title", (0, 0), "capitales_aux_mots", "(t):
    résultat = \"\"
    dans_un_mot = faux
    pour c dans t:
        résultat += c.minuscules() si dans_un_mot sinon c.majuscules()
        dans_un_mot = c.majuscules() != c.minuscules()
    renvoyer résultat"),
    aide("splitlines", (0, 0), "en_lignes", "(t):
    t = t.remplacer(\"\\r\\n\", \"\\n\").remplacer(\"\\r\", \"\\n\")
    si t == \"\":
        renvoyer []
    renvoyer (t[:-1] si t.finit_par(\"\\n\") sinon t).séparer(\"\\n\")"),
    aide("split", (2, 2), "séparer_au_plus", "(t, signe, fois):
    morceaux = []
    tant que signe dans t et (fois < 0 ou longueur(morceaux) < fois):
        rang = t.position(signe)
        morceaux.ajouter(t[:rang])
        t = t[rang + longueur(signe):]
    morceaux.ajouter(t)
    renvoyer morceaux"),
    aide("partition", (1, 1), "couper_à", "(t, signe):
    rang = t.position(signe)
    si rang est rien:
        renvoyer (t, \"\", \"\")
    renvoyer (t[:rang], signe, t[rang + longueur(signe):])"),
    aide("removeprefix", (1, 1), "sans_préfixe", "(t, préfixe):
    renvoyer t[longueur(préfixe):] si t.commence_par(préfixe) sinon t"),
    aide("setdefault", (2, 2), "obtenir_ou_ajouter", "(d, clé, valeur):
    si clé pas dans d:
        d[clé] = valeur
    renvoyer d[clé]"),
];

pub fn chercher(python: &str, arguments: usize) -> Option<&'static Aide> {
    AIDES
        .iter()
        .find(|a| a.python == python && (a.min..=a.max).contains(&arguments))
}

/// Vrai si une aide peut être écrite pour ce mot de Python.
pub fn connait(python: &str) -> bool {
    AIDES.iter().any(|a| a.python == python)
}
