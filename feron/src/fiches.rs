//! `fiche Client:` (prototype) : des données et leurs règles.
//!
//! Une fiche n'ajoute rien au moteur. Elle est réécrite, jeton par jeton, en
//! une classe finale ordinaire ; chaque jeton garde sa place dans le texte, et
//! les erreurs montrent donc ce que l'auteur a écrit.

use crate::erreurs::{Erreur, Etendue, Genre};
use crate::lexer::{decouper, Fragment, Jeton, MotCle, TypeJeton};

const AIDE: &str = "une fiche contient des champs (nom: texte), des règles (exige nom != \"\"), des valeurs calculées (toujours total = ...) et des fonctions";

struct Champ<'a> {
    nom: &'a str,
    place: Etendue,
    type_: &'a [Jeton],
    defaut: Option<&'a [Jeton]>,
}

/// Vrai devant `fiche Nom:`. Ailleurs, « fiche » reste un nom ordinaire.
pub fn commence(jetons: &[Jeton]) -> bool {
    matches!(
        jetons,
        [
            Jeton { genre: TypeJeton::Nom(mot), .. },
            Jeton { genre: TypeJeton::Nom(_), .. },
            Jeton { genre: TypeJeton::Symbole(":"), .. },
            Jeton { genre: TypeJeton::NouvelleLigne, .. },
            ..
        ] if mot == "fiche"
    )
}

/// Écrit des jetons de Feron, tous placés au même endroit.
pub(crate) fn ecrire(sortie: &mut Vec<Jeton>, texte: &str, etendue: Etendue) {
    let lus = decouper(texte).expect("texte écrit par ce module");
    sortie.extend(
        lus.into_iter()
            .filter(|j| j.genre != TypeJeton::Fin)
            .map(|j| Jeton { etendue, ..j }),
    );
}

pub(crate) fn signe(sortie: &mut Vec<Jeton>, genre: TypeJeton, etendue: Etendue) {
    sortie.push(Jeton { genre, etendue });
}

/// Rang du symbole, hors des parenthèses.
fn chercher(jetons: &[Jeton], symbole: &str) -> Option<usize> {
    let mut profondeur = 0;
    for (i, j) in jetons.iter().enumerate() {
        match &j.genre {
            TypeJeton::Symbole(s) if profondeur == 0 && *s == symbole => return Some(i),
            TypeJeton::Symbole("(" | "[" | "{") => profondeur += 1,
            TypeJeton::Symbole(")" | "]" | "}") => profondeur -= 1,
            _ => {}
        }
    }
    None
}

fn emploie(jetons: &[Jeton], nom: &str) -> bool {
    jetons.iter().any(|j| match &j.genre {
        TypeJeton::Nom(n) => n == nom,
        TypeJeton::Format(fragments) => fragments
            .iter()
            .any(|f| matches!(f, Fragment::Valeur(dedans, _) if emploie(dedans, nom))),
        _ => false,
    })
}

/// Fin de l'instruction qui commence au début : sa ligne, et son bloc.
pub(crate) fn fin(jetons: &[Jeton]) -> usize {
    let mut i = 0;
    while !matches!(
        jetons.get(i).map(|j| &j.genre),
        Some(TypeJeton::NouvelleLigne | TypeJeton::Fin) | None
    ) {
        i += 1;
    }
    i += 1;
    let mut blocs = 0;
    while let Some(j) = jetons.get(i) {
        match j.genre {
            TypeJeton::Indentation => blocs += 1,
            TypeJeton::Desindentation if blocs > 0 => blocs -= 1,
            _ if blocs == 0 => break,
            _ => {}
        }
        i += 1;
    }
    i.min(jetons.len())
}

pub(crate) fn refus(message: String, aide: String, place: Etendue) -> Erreur {
    Erreur::nouvelle(Genre::Syntaxe, message, place).avec_aide(aide)
}

fn champ(ligne: &[Jeton]) -> Option<Champ<'_>> {
    let [Jeton {
        genre: TypeJeton::Nom(nom),
        etendue,
    }, Jeton {
        genre: TypeJeton::Symbole(":"),
        ..
    }, reste @ ..] = ligne
    else {
        return None;
    };
    let egal = chercher(reste, "=");
    Some(Champ {
        nom,
        place: *etendue,
        type_: &reste[..egal.unwrap_or(reste.len())],
        defaut: egal.map(|e| &reste[e + 1..]),
    })
}

/// La classe qui vaut la fiche, et le nombre de jetons lus.
pub fn developper(jetons: &[Jeton]) -> Result<(Vec<Jeton>, usize), Erreur> {
    let ici = jetons[0].etendue;
    let (TypeJeton::Nom(nom), place) = (&jetons[1].genre, jetons[1].etendue) else {
        unreachable!("vérifié par `commence`")
    };
    if !matches!(
        jetons.get(4).map(|j| &j.genre),
        Some(TypeJeton::Indentation)
    ) {
        let erreur = refus(
            "une fiche contient au moins un champ".into(),
            format!("sous « fiche {nom}: », décalez de quatre espaces : nom: texte"),
            place,
        );
        return Err(match jetons.get(4).map(|j| &j.genre) {
            Some(TypeJeton::Fin) | None => erreur.incomplete(),
            _ => erreur,
        });
    }
    let mut i = 5;
    let mut champs: Vec<Champ> = Vec::new();
    let mut calcules: Vec<(&str, Etendue, &[Jeton])> = Vec::new();
    let (mut regles, mut fonctions) = (Vec::new(), Vec::new());
    while !matches!(
        jetons.get(i).map(|j| &j.genre),
        Some(TypeJeton::Desindentation | TypeJeton::Fin) | None
    ) {
        let long = fin(&jetons[i..]);
        let tout = &jetons[i..i + long];
        let ligne = match tout.last().map(|j| &j.genre) {
            Some(TypeJeton::NouvelleLigne) => &tout[..long - 1],
            _ => tout,
        };
        i += long;
        match &tout[0].genre {
            TypeJeton::Texte(_) if ligne.len() == 1 => {}
            TypeJeton::Mot(MotCle::Fonction) | TypeJeton::Symbole("@") => {
                fonctions.extend_from_slice(tout)
            }
            TypeJeton::Nom(n) if n == "propriété" && ligne.len() > 3 => {
                fonctions.extend_from_slice(tout)
            }
            TypeJeton::Nom(n)
                if n == "exige"
                    && !matches!(
                        ligne[1..],
                        [
                            Jeton {
                                genre: TypeJeton::Symbole(":"),
                                ..
                            },
                            ..
                        ]
                    ) =>
            {
                regles.push(tout)
            }
            TypeJeton::Nom(n) if n == "toujours" => match ligne {
                [_, Jeton {
                    genre: TypeJeton::Nom(nom),
                    etendue,
                }, Jeton {
                    genre: TypeJeton::Symbole("="),
                    ..
                }, valeur @ ..] => calcules.push((nom, *etendue, valeur)),
                _ => {
                    return Err(refus(
                        "valeur calculée mal écrite".into(),
                        "écrivez : toujours total = quantité * prix".into(),
                        tout[0].etendue,
                    ))
                }
            },
            _ => match champ(ligne) {
                Some(c) => {
                    if c.defaut.is_none() && champs.iter().any(|c| c.defaut.is_some()) {
                        return Err(refus(
                            format!("le champ « {} » n'a pas de valeur ordinaire, mais un champ placé avant en a une", c.nom),
                            "placez d'abord les champs à remplir".into(),
                            c.place,
                        ));
                    }
                    champs.push(c);
                }
                None => {
                    return Err(refus(
                        "cette ligne n'a pas sa place dans une fiche".into(),
                        AIDE.into(),
                        tout[0].etendue,
                    ))
                }
            },
        }
    }
    if champs.is_empty() {
        return Err(refus(
            "une fiche contient au moins un champ".into(),
            AIDE.into(),
            place,
        ));
    }

    let mut s = Vec::with_capacity(jetons.len() * 3);
    ecrire(&mut s, "classe finale", ici);
    s.pop(); // La fin de ligne ajoutée par le découpage.
    s.push(jetons[1].clone());
    signe(&mut s, TypeJeton::Symbole(":"), place);
    signe(&mut s, TypeJeton::NouvelleLigne, place);
    signe(&mut s, TypeJeton::Indentation, place);
    if let TypeJeton::Texte(_) = jetons[5].genre {
        s.extend_from_slice(&jetons[5..7]);
    }
    for c in &champs {
        ecrire(&mut s, &format!("attribut constant {}:", c.nom), c.place);
        s.pop();
        s.extend_from_slice(c.type_);
        // Un champ facultatif s'écrit « = rien », sans répéter « ou rien ».
        if matches!(
            c.defaut,
            Some([Jeton {
                genre: TypeJeton::Mot(MotCle::Rien),
                ..
            }])
        ) {
            ecrire(&mut s, "ou rien", c.place);
            s.pop();
        }
        signe(&mut s, TypeJeton::NouvelleLigne, c.place);
    }
    constructeur(&mut s, &champs, &regles, place);
    for (nom, ici, valeur) in &calcules {
        ecrire(&mut s, &format!("propriété {nom}(soi):"), *ici);
        signe(&mut s, TypeJeton::Indentation, *ici);
        let noms = champs.iter().map(|c| c.nom);
        for lu in noms.chain(calcules.iter().map(|c| c.0)) {
            if emploie(valeur, lu) {
                ecrire(&mut s, &format!("{lu} = soi.{lu}"), *ici);
            }
        }
        ecrire(&mut s, "retourner", *ici);
        s.pop();
        signe(&mut s, TypeJeton::Symbole("("), *ici);
        s.extend_from_slice(valeur);
        signe(&mut s, TypeJeton::Symbole(")"), *ici);
        signe(&mut s, TypeJeton::NouvelleLigne, *ici);
        signe(&mut s, TypeJeton::Desindentation, *ici);
    }
    let liste = |objet: &str| -> String {
        champs
            .iter()
            .map(|c| format!("{objet}.{}, ", c.nom))
            .collect()
    };
    let montre: Vec<String> = champs
        .iter()
        .map(|c| format!("\"{0}=\" + texte([soi.{0}])[1:-1]", c.nom))
        .collect();
    let paires: String = champs
        .iter()
        .map(|c| format!("\"{0}\": soi.{0}, ", c.nom))
        .collect();
    let communes = format!(
        "fonction __égal__(soi, autre):
    retourner autre est un {nom} et ({}) == ({})
fonction __représentation__(soi):
    retourner \"{nom}(\" + \", \".joindre([{}]) + \")\"
fonction avec(soi, **changements):
    valeurs = {{{paires}}}
    pour champ, valeur dans changements.éléments():
        valeurs[champ] = valeur
    retourner {nom}(**valeurs)
",
        liste("soi"),
        liste("autre"),
        montre.join(", "),
    );
    let ecrites = |n: &str| {
        fonctions.windows(2).any(|p: &[Jeton]| {
            p[0].genre == TypeJeton::Mot(MotCle::Fonction)
                && matches!(&p[1].genre, TypeJeton::Nom(m) if m == n)
        })
    };
    // Une fonction écrite par l'auteur remplace celle qui serait fournie.
    for f in communes
        .split_inclusive("\nfonction ")
        .scan("", |avant, f| {
            let texte = format!("{avant}{}", f.strip_suffix("fonction ").unwrap_or(f));
            *avant = "fonction ";
            Some(texte)
        })
    {
        let nom = f["fonction ".len()..].split('(').next().unwrap_or("");
        if !ecrites(nom) {
            ecrire(&mut s, &f, place);
        }
    }
    s.append(&mut fonctions);
    signe(&mut s, TypeJeton::Desindentation, place);
    signe(&mut s, TypeJeton::Fin, place);
    Ok((s, i + 1))
}

/// Range chaque valeur, puis vérifie les règles, qui lisent les champs par
/// leur nom.
fn constructeur(s: &mut Vec<Jeton>, champs: &[Champ], regles: &[&[Jeton]], place: Etendue) {
    ecrire(s, "constructeur(soi):", place);
    let fin = s.split_off(s.len() - 3); // « ): » et la fin de ligne
    for c in champs {
        signe(s, TypeJeton::Symbole(","), c.place);
        signe(s, TypeJeton::Nom(c.nom.into()), c.place);
        if let Some(defaut) = c.defaut {
            signe(s, TypeJeton::Symbole("="), c.place);
            match defaut {
                [seul] => s.push(seul.clone()),
                _ => signe(s, TypeJeton::Symbole("..."), c.place),
            }
        }
    }
    s.extend(fin);
    signe(s, TypeJeton::Indentation, place);
    for c in champs {
        // Une liste ordinaire est refaite pour chaque fiche.
        if let Some(defaut) = c.defaut.filter(|d| d.len() > 1) {
            ecrire(s, &format!("si {} est ...:", c.nom), c.place);
            signe(s, TypeJeton::Indentation, c.place);
            ecrire(s, &format!("{} =", c.nom), c.place);
            s.pop();
            s.extend_from_slice(defaut);
            signe(s, TypeJeton::NouvelleLigne, c.place);
            signe(s, TypeJeton::Desindentation, c.place);
        }
        ecrire(s, &format!("soi.{0} = {0}", c.nom), c.place);
    }
    for regle in regles {
        s.extend_from_slice(regle);
    }
    signe(s, TypeJeton::Desindentation, place);
}
