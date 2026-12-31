//! `énumération Statut:` (expérimental) : une liste fermée de valeurs.
//!
//! Comme une fiche, elle est réécrite jeton par jeton en une classe ; chaque
//! jeton garde sa place dans le texte. Le moteur crée ensuite un objet, et un
//! seul, pour chaque membre : voir [`crate::modele`].

use crate::erreurs::{Erreur, Etendue};
use crate::fiches::{ecrire, fin, refus, signe};
use crate::lexer::{Jeton, MotCle, TypeJeton};

const AIDE: &str =
    "un membre par ligne : brouillon, ou avec sa valeur : payée = \"P\" ; puis, au besoin, des fonctions";

struct Membre<'a> {
    nom: &'a str,
    place: Etendue,
    /// Vide si l'auteur n'en a pas écrit : le nom sert alors de valeur.
    valeur: &'a [Jeton],
}

/// Vrai devant `énumération Nom:`. Ailleurs, « énumération » reste un nom.
pub fn commence(jetons: &[Jeton]) -> bool {
    matches!(
        jetons,
        [
            Jeton { genre: TypeJeton::Nom(mot), .. },
            Jeton { genre: TypeJeton::Nom(_), .. },
            Jeton { genre: TypeJeton::Symbole(":"), .. },
            Jeton { genre: TypeJeton::NouvelleLigne, .. },
            ..
        ] if mot == "énumération"
    )
}

fn membre(ligne: &[Jeton]) -> Option<Membre<'_>> {
    let (premier, reste) = ligne.split_first()?;
    let TypeJeton::Nom(nom) = &premier.genre else {
        return None;
    };
    let valeur = match reste {
        [] => reste,
        [Jeton {
            genre: TypeJeton::Symbole("="),
            ..
        }, valeur @ ..]
            if !valeur.is_empty() =>
        {
            valeur
        }
        _ => return None,
    };
    Some(Membre {
        nom,
        place: premier.etendue,
        valeur,
    })
}

/// La classe qui vaut l'énumération, et le nombre de jetons lus.
pub fn developper(jetons: &[Jeton]) -> Result<(Vec<Jeton>, usize), Erreur> {
    let ici = jetons[0].etendue;
    let (TypeJeton::Nom(nom), place) = (&jetons[1].genre, jetons[1].etendue) else {
        unreachable!("vérifié par `commence`")
    };
    let vide = || {
        refus(
            "une énumération contient au moins un membre".into(),
            format!("sous « énumération {nom}: », décalez de quatre espaces ; {AIDE}"),
            place,
        )
    };
    match jetons.get(4).map(|j| &j.genre) {
        Some(TypeJeton::Indentation) => {}
        Some(TypeJeton::Fin) | None => return Err(vide().incomplete()),
        _ => return Err(vide()),
    }
    let mut i = 5;
    let mut membres: Vec<Membre> = Vec::new();
    let mut fonctions = Vec::new();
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
            TypeJeton::Texte(_) if ligne.len() == 1 => continue,
            TypeJeton::Mot(MotCle::Fonction) | TypeJeton::Symbole("@") => {
                fonctions.extend_from_slice(tout);
                continue;
            }
            TypeJeton::Nom(n) if n == "propriété" && ligne.len() > 3 => {
                fonctions.extend_from_slice(tout);
                continue;
            }
            _ => {}
        }
        let Some(m) = membre(ligne) else {
            return Err(refus(
                "cette ligne n'a pas sa place dans une énumération".into(),
                AIDE.into(),
                tout[0].etendue,
            ));
        };
        if m.nom == "trouver" {
            return Err(refus(
                "« trouver » ne peut pas être le nom d'un membre".into(),
                format!("{nom}.trouver(valeur) rend le membre qui a cette valeur"),
                m.place,
            ));
        }
        membres.push(m);
    }
    if membres.is_empty() {
        return Err(vide());
    }

    let mut s = Vec::with_capacity(jetons.len() * 4);
    ecrire(&mut s, "classe", ici);
    s.pop(); // La fin de ligne ajoutée par le découpage.
    s.push(jetons[1].clone());
    signe(&mut s, TypeJeton::Symbole(":"), place);
    signe(&mut s, TypeJeton::NouvelleLigne, place);
    signe(&mut s, TypeJeton::Indentation, place);
    if let TypeJeton::Texte(_) = jetons[5].genre {
        s.extend_from_slice(&jetons[5..7]);
    }
    for m in &membres {
        ecrire(&mut s, "attribut partagé constant", m.place);
        s.pop();
        signe(&mut s, TypeJeton::Nom(m.nom.into()), m.place);
        signe(&mut s, TypeJeton::Symbole("="), m.place);
        match m.valeur {
            [] => signe(&mut s, TypeJeton::Texte(m.nom.into()), m.place),
            valeur => s.extend_from_slice(valeur),
        }
        signe(&mut s, TypeJeton::NouvelleLigne, m.place);
    }
    let ecrite = |n: &str| {
        fonctions.windows(2).any(|p: &[Jeton]| {
            p[0].genre == TypeJeton::Mot(MotCle::Fonction)
                && matches!(&p[1].genre, TypeJeton::Nom(m) if m == n)
        })
    };
    // Une fonction écrite par l'auteur remplace celle qui serait fournie.
    if !ecrite("__représentation__") {
        let texte = format!(
            "fonction __représentation__(soi):
    retourner \"{nom}.\" + soi.nom
"
        );
        ecrire(&mut s, &texte, place);
    }
    let trouver = format!(
        "fonction statique trouver(valeur):
    pour membre dans {nom}:
        si membre.valeur == valeur:
            retourner membre
    échouer(ErreurValeur(\"aucun membre de {nom} ne vaut \" + texte([valeur])[1:-1]))
"
    );
    ecrire(&mut s, &trouver, place);
    s.append(&mut fonctions);
    signe(&mut s, TypeJeton::Desindentation, place);
    signe(&mut s, TypeJeton::Fin, place);
    Ok((s, i + 1))
}
