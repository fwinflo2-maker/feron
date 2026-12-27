//! Le moteur sans fenêtre : on décrit, on agit, on regarde les pixels.

use ecran::arbre::{Aligner, Repartir, CHANGEMENT, CLIC, FERMETURE, VALIDATION};
use ecran::moteur::Action;
use ecran::toile::Rect;
use ecran::*;

fn moteur(l: usize, h: usize) -> Moteur {
    let mut m =
        Moteur::nouveau(l, h, 1.0, theme::THEMES[0].clone()).expect("une police du système");
    m.calme = true;
    m
}

fn boite(l: f32, h: f32) -> Noeud {
    Noeud::nouveau(Genre::Colonne).style(|s| {
        s.largeur = Taille::Points(l);
        s.hauteur = Taille::Points(h);
        s.fond = Some("accent".into());
    })
}

fn souple(poids: f32) -> Noeud {
    Noeud::nouveau(Genre::Colonne).style(|s| {
        s.grandir = poids;
        s.hauteur = Taille::Points(10.0);
    })
}

fn rects(m: &Moteur) -> Vec<(f32, f32, f32, f32)> {
    m.elements
        .iter()
        .map(|e| (e.rect.x, e.rect.y, e.rect.l, e.rect.h))
        .collect()
}

fn cliquer(m: &mut Moteur, i: usize) -> Vec<Sortie> {
    let r = m.elements[i].rect;
    let (x, y) = (r.x + r.l / 2.0, r.y + r.h / 2.0);
    m.recevoir(Entree::Souris(x, y));
    m.recevoir(Entree::Bas(x, y));
    m.recevoir(Entree::Haut(x, y))
}

fn touche(m: &mut Moteur, touche: Touche) -> Vec<Sortie> {
    m.recevoir(Entree::Touche {
        touche,
        maj: false,
        ctrl: false,
    })
}

#[test]
fn une_ligne_partage_l_espace() {
    let mut m = moteur(400, 100);
    let ligne =
        Noeud::nouveau(Genre::Ligne).avec(vec![boite(100.0, 20.0), souple(1.0), souple(2.0)]);
    m.montrer(ligne.style(|s| {
        s.espace = 10.0;
        s.interieur = [0.0, 10.0, 0.0, 10.0];
        s.aligner = Some(Aligner::Debut);
    }));
    let r = rects(&m);
    // 400 - 20 de marges - 20 d'espaces - 100 = 260, à partager en 1 et 2.
    assert_eq!(r[1], (10.0, 0.0, 100.0, 20.0));
    assert_eq!((r[2].0, r[2].2), (120.0, 87.0));
    assert_eq!((r[3].0, r[3].2), (217.0, 173.0));
}

#[test]
fn une_colonne_aligne_et_repartit() {
    let mut m = moteur(200, 200);
    let c = Noeud::nouveau(Genre::Colonne).avec(vec![boite(50.0, 20.0), boite(100.0, 20.0)]);
    m.montrer(c.style(|s| {
        s.aligner = Some(Aligner::Centre);
        s.repartir = Repartir::Entre;
    }));
    let r = rects(&m);
    assert_eq!(r[1], (75.0, 0.0, 50.0, 20.0));
    assert_eq!(r[2], (50.0, 180.0, 100.0, 20.0));
}

#[test]
fn une_grille_change_de_colonnes_avec_la_largeur() {
    let grille = || {
        let cases = (0..6).map(|_| boite(10.0, 30.0)).collect();
        Noeud::nouveau(Genre::Grille).avec(cases).style(|s| {
            s.colonne_min = 100.0;
            s.espace = 10.0;
        })
    };
    for (largeur, colonnes) in [(700, 6), (430, 4), (310, 2), (90, 1)] {
        let mut m = moteur(largeur, 400);
        m.montrer(Noeud::nouveau(Genre::Colonne).avec(vec![grille()]));
        let premiere = rects(&m)[2].1;
        let nombre = rects(&m)[2..].iter().filter(|r| r.1 == premiere).count();
        assert_eq!(nombre, colonnes, "{largeur}");
    }
}

#[test]
fn un_texte_revient_a_la_ligne_et_pousse_la_suite() {
    let mut m = moteur(120, 400);
    let long = "Une phrase assez longue pour prendre plusieurs lignes";
    m.montrer(Noeud::nouveau(Genre::Colonne).avec(vec![Noeud::texte(long), boite(10.0, 10.0)]));
    let r = rects(&m);
    assert!(r[1].3 > 60.0, "{r:?}");
    assert_eq!(r[2].1, r[1].3);
}

#[test]
fn une_zone_defile_et_cache_le_reste() {
    let mut m = moteur(200, 100);
    let mut lignes: Vec<Noeud> = (0..20).map(|_| boite(50.0, 20.0)).collect();
    lignes[19] = Noeud::bouton("fin");
    let zone = Noeud::nouveau(Genre::Colonne).avec(lignes).style(|s| {
        s.defiler = true;
        s.grandir = 1.0;
    });
    m.montrer(Noeud::nouveau(Genre::Colonne).avec(vec![boite(10.0, 20.0), zone]));
    assert_eq!(rects(&m)[3], (0.0, 20.0, 50.0, 20.0));
    // La boîte du haut ne laisse pas peindre la zone sur elle.
    m.recevoir(Entree::Molette(50.0, 50.0, 1.0));
    assert_eq!(rects(&m)[3].1, -40.0);
    m.recevoir(Entree::Molette(50.0, 50.0, 100.0));
    let dernier = rects(&m)[22];
    assert_eq!(dernier.1 + dernier.3, 100.0);
    m.recevoir(Entree::Molette(50.0, 50.0, -100.0));
    // Au clavier, l'élément visé vient à l'écran.
    touche(&mut m, Touche::Tab);
    let r = rects(&m)[22];
    assert!(r.1 >= 20.0 && r.1 + r.3 <= 100.0, "{r:?}");
}

#[test]
fn seul_le_bouton_vise_repond() {
    let mut m = moteur(200, 200);
    let mut inactif = Noeud::bouton("non");
    inactif.desactive = true;
    m.montrer(Noeud::nouveau(Genre::Colonne).avec(vec![Noeud::bouton("oui"), inactif]));
    let s = cliquer(&mut m, 1);
    assert_eq!(
        s,
        [Sortie {
            noeud: Some(1),
            action: Action::Clic,
            valeur: Valeur::Rien
        }]
    );
    assert_eq!(cliquer(&mut m, 2), []);
    // Appuyer sur l'un et relâcher sur l'autre ne fait rien.
    m.recevoir(Entree::Bas(20.0, 10.0));
    assert_eq!(m.recevoir(Entree::Haut(20.0, 150.0)), []);
    touche(&mut m, Touche::Tab);
    assert_eq!(touche(&mut m, Touche::Espace).len(), 1);
}

fn champ(texte: &str) -> Noeud {
    let mut n = Noeud::nouveau(Genre::Champ);
    n.valeur = Valeur::Texte(texte.into());
    n.actions = CHANGEMENT | VALIDATION;
    n
}

#[test]
fn un_champ_se_remplit_au_clavier() {
    let mut m = moteur(300, 100);
    m.montrer(champ("né"));
    touche(&mut m, Touche::Tab);
    touche(&mut m, Touche::Fin);
    let ecrire = |m: &mut Moteur, c| match m.recevoir(Entree::Lettre(c)).remove(0).valeur {
        Valeur::Texte(t) => t,
        autre => panic!("{autre:?}"),
    };
    assert_eq!(ecrire(&mut m, 'e'), "née");
    touche(&mut m, Touche::Gauche);
    assert_eq!(ecrire(&mut m, 'œ'), "néœe");
    // La description suivante garde le curseur à sa place.
    m.montrer(champ("néœe"));
    assert_eq!(ecrire(&mut m, '!'), "néœ!e");
    touche(&mut m, Touche::Retour);
    m.recevoir(Entree::Touche {
        touche: Touche::Lettre('a'),
        maj: false,
        ctrl: true,
    });
    m.recevoir(Entree::Touche {
        touche: Touche::Lettre('c'),
        maj: false,
        ctrl: true,
    });
    assert_eq!(m.copie.take().as_deref(), Some("néœe"));
    let s = m.recevoir(Entree::Coller("a\nb".into()));
    assert_eq!(s[0].valeur, Valeur::Texte("a b".into()));
    let s = touche(&mut m, Touche::Entree);
    assert_eq!(
        (&s[0].action, &s[0].valeur),
        (&Action::Validation, &Valeur::Texte("a b".into()))
    );
}

#[test]
fn un_champ_de_plusieurs_lignes_grandit_et_valide() {
    let mut m = moteur(300, 400);
    let page = |t: &str| {
        let mut c = champ(t);
        c.plusieurs = true;
        c.actions |= arbre::VALIDATION;
        Noeud::nouveau(Genre::Colonne).avec(vec![c])
    };
    m.montrer(page(""));
    let basse = m.elements[1].rect.h;
    cliquer(&mut m, 1);
    for c in "un".chars() {
        m.recevoir(Entree::Lettre(c));
    }
    let maj = |t| Entree::Touche {
        touche: t,
        maj: true,
        ctrl: false,
    };
    m.recevoir(maj(Touche::Entree));
    for c in "deux".chars() {
        m.recevoir(Entree::Lettre(c));
    }
    assert_eq!(m.texte_montre(1), "un\ndeux");
    assert!(m.elements[1].rect.h > basse);
    // Les flèches changent de ligne, les bouts sont ceux de la ligne.
    touche(&mut m, Touche::Debut);
    m.recevoir(Entree::Lettre('à'));
    touche(&mut m, Touche::Haut);
    touche(&mut m, Touche::Fin);
    m.recevoir(Entree::Lettre('!'));
    assert_eq!(m.texte_montre(1), "un!\nàdeux");
    m.peindre();
    // Un long texte collé garde ses lignes, sans grandir sans fin.
    let long = "mot ".repeat(400) + "\r\nfin";
    m.recevoir(Entree::Coller(long));
    assert!(m.texte_montre(1).contains("\nfin"));
    assert!(m.elements[1].rect.h < 200.0);
    m.peindre();
    // Un clic tout en bas vise la dernière ligne visible, pas la première.
    let r = m.elements[1].montre;
    m.recevoir(Entree::Bas(r.x + 12.0, r.y + r.h - 12.0));
    m.recevoir(Entree::Haut(r.x + 12.0, r.y + r.h - 12.0));
    m.recevoir(Entree::Lettre('#'));
    let place = m.texte_montre(1).find('#').unwrap();
    assert!(place > 1000, "{place}");
    let s = touche(&mut m, Touche::Entree);
    assert!(s.iter().any(|s| s.action == Action::Validation));
}

#[test]
fn un_secret_ne_se_copie_pas() {
    let mut m = moteur(300, 100);
    let mut n = champ("motdepasse");
    n.secret = true;
    m.montrer(n);
    touche(&mut m, Touche::Tab);
    m.recevoir(Entree::Touche {
        touche: Touche::Lettre('c'),
        maj: false,
        ctrl: true,
    });
    assert_eq!(m.copie, None);
    assert!(m
        .accessibilite()
        .iter()
        .all(|l| !format!("{l:?}").contains("motdepasse")));
}

#[test]
fn un_dialogue_retient_le_clavier_et_la_souris() {
    let mut m = moteur(600, 400);
    let page = |ouvert: bool| {
        let mut enfants = vec![Noeud::bouton("dessous")];
        if ouvert {
            let mut d =
                Noeud::nouveau(Genre::Dialogue).avec(vec![Noeud::bouton("a"), Noeud::bouton("b")]);
            d.actions = FERMETURE;
            enfants.push(d);
        }
        Noeud::nouveau(Genre::Colonne).avec(enfants)
    };
    m.montrer(page(false));
    m.montrer(page(true));
    assert_eq!(m.focus, Some(m.elements[3].id));
    touche(&mut m, Touche::Tab);
    touche(&mut m, Touche::Tab);
    assert_eq!(m.focus, Some(m.elements[3].id));
    assert_eq!(cliquer(&mut m, 1), []);
    let s = touche(&mut m, Touche::Echap);
    assert_eq!((s[0].noeud, &s[0].action), (Some(2), &Action::Fermeture));
}

#[test]
fn seul_ce_qui_change_est_repeint() {
    let mut m = moteur(800, 600);
    let page = |n: i32| {
        let lignes = (0..20).map(|k| Noeud::texte(&format!("{}", if k == 7 { n } else { k })));
        Noeud::nouveau(Genre::Colonne).avec(lignes.collect())
    };
    m.montrer(page(1));
    assert_eq!(m.peindre(), [Rect::new(0.0, 0.0, 800.0, 600.0)]);
    m.montrer(page(1));
    assert_eq!(m.peindre(), []);
    m.montrer(page(2));
    let zones = m.peindre();
    assert!(zones.len() == 1 && zones[0].h < 40.0, "{zones:?}");
}

/// Repeindre par morceaux donne exactement la même image que tout repeindre.
#[test]
fn une_image_partielle_vaut_une_image_entiere() {
    for (rang, theme) in theme::THEMES.iter().enumerate() {
        let echelle = [1.0, 1.25, 1.5, 2.0][rang];
        let (l, h) = ((700.0 * echelle) as usize, (500.0 * echelle) as usize);
        let page = |n: usize| {
            let cartes = (0..n % 5 + 1).map(|k| {
                let mut b = Noeud::bouton(&format!("Bouton {}", k * n));
                b.cle = Some(format!("b{}", (k + n) % 7));
                Noeud::nouveau(Genre::Colonne)
                    .avec(vec![Noeud::texte(&"mot ".repeat(n * 3 + k)), b])
                    .style(|s| {
                        s.fond = Some("surface".into());
                        s.ombre = true;
                        s.bordure = true;
                        s.interieur = [12.0; 4];
                    })
            });
            let mut barre = Noeud::nouveau(Genre::Progression);
            barre.valeur = Valeur::Nombre(n as f32 * 13.0 % 100.0);
            let mut enfants = vec![
                barre,
                Noeud::nouveau(Genre::Grille)
                    .avec(cartes.collect())
                    .style(|s| s.espace = 14.0),
            ];
            if n % 3 == 2 {
                enfants.push(Noeud::nouveau(Genre::Dialogue).avec(vec![Noeud::texte("Sûr ?")]));
            }
            Noeud::nouveau(Genre::Colonne)
                .avec(enfants)
                .style(|s| s.interieur = [20.0; 4])
        };
        let mut suivi = Moteur::nouveau(l, h, echelle, theme.clone()).unwrap();
        suivi.calme = true;
        for n in 0..12 {
            suivi.montrer(page(n));
            suivi.recevoir(Entree::Souris(n as f32 * 50.0, 90.0));
            suivi.peindre();
            let mut neuf = Moteur::nouveau(l, h, echelle, theme.clone()).unwrap();
            neuf.calme = true;
            neuf.montrer(page(n));
            neuf.recevoir(Entree::Souris(n as f32 * 50.0, 90.0));
            (neuf.focus, neuf.focus_visible) = (suivi.focus, suivi.focus_visible);
            neuf.peindre();
            let ecarts = suivi
                .toile
                .pixels
                .iter()
                .zip(&neuf.toile.pixels)
                .filter(|(a, b)| a != b)
                .count();
            assert_eq!(ecarts, 0, "thème {}, image {n}", theme.nom);
        }
    }
}

#[test]
fn les_animations_finissent() {
    let mut m = moteur(300, 300);
    m.calme = false;
    let page = |h: f32| {
        let mobile = boite(20.0, 20.0).style(|s| s.animer = 200.0);
        Noeud::nouveau(Genre::Colonne).avec(vec![boite(10.0, h), mobile])
    };
    m.montrer(page(0.0));
    m.avancer(1000.0);
    m.montrer(page(100.0));
    assert!(m.anime());
    assert_eq!(m.elements[2].montre.y, 0.0);
    m.avancer(1100.0);
    let milieu = m.elements[2].montre.y;
    assert!(milieu > 50.0 && milieu < 100.0, "{milieu}");
    m.avancer(1201.0);
    assert_eq!(m.elements[2].montre.y, 100.0);
    assert!(!m.anime());
    // Au calme, tout arrive d'un coup.
    m.calme = true;
    m.montrer(page(0.0));
    assert!(!m.anime());
    assert_eq!(m.elements[2].montre.y, 0.0);
}

#[test]
fn le_curseur_et_la_case() {
    let mut m = moteur(300, 100);
    let mut c = Noeud::nouveau(Genre::Curseur);
    (c.bornes, c.pas, c.actions, c.valeur) = ((0.0, 10.0), 2.0, CHANGEMENT, Valeur::Nombre(0.0));
    let mut k = Noeud::nouveau(Genre::Case);
    (k.texte, k.actions, k.valeur) = ("Oui".into(), CHANGEMENT, Valeur::Oui(false));
    m.montrer(Noeud::nouveau(Genre::Colonne).avec(vec![c, k]));
    let s = m.recevoir(Entree::Bas(151.0, 10.0));
    assert!(
        matches!(s[0].valeur, Valeur::Nombre(v) if v == 4.0 || v == 6.0),
        "{s:?}"
    );
    m.recevoir(Entree::Haut(151.0, 10.0));
    assert!(matches!(touche(&mut m, Touche::Droite)[0].valeur, Valeur::Nombre(v) if v >= 6.0));
    assert_eq!(cliquer(&mut m, 2)[0].valeur, Valeur::Oui(true));
    let lignes = m.accessibilite();
    assert_eq!(
        (lignes[1].1, lignes[1].2.as_str(), lignes[1].3.as_str()),
        ("case à cocher", "Oui", "non cochée (focus)")
    );
}

#[test]
fn le_texte_francais_est_trace() {
    let mut m = moteur(400, 60);
    for texte in ["é", "œ", "ç", "Ÿ", "«", "€", "→", "…"] {
        m.montrer(Noeud::texte(texte).style(|s| s.taille = Some(30.0)));
        m.peindre();
        let fond = m.theme.fond;
        let encre = m
            .toile
            .pixels
            .iter()
            .filter(|p| Couleur::rvb(**p) != fond)
            .count();
        assert!(encre > 20, "{texte} : {encre}");
    }
}

#[test]
fn rien_ne_fait_tomber_le_moteur() {
    let mut graine = 7u64;
    let mut hasard = |n: u64| {
        graine = graine
            .wrapping_mul(6364136223846793005)
            .wrapping_add(1442695040888963407);
        (graine >> 33) % n
    };
    let mut m = moteur(300, 200);
    fn noeud(h: &mut dyn FnMut(u64) -> u64, profondeur: usize) -> Noeud {
        let mut n = Noeud::nouveau(Genre::TOUS[h(14) as usize].1);
        n.texte =
            ["", "a", "é à", "mot très très long", "\n\n", "🙂 \u{202e}x"][h(6) as usize].into();
        n.valeur = [
            Valeur::Rien,
            Valeur::Nombre(f32::NAN),
            Valeur::Nombre(1e30),
            Valeur::Texte("né".into()),
            Valeur::Oui(true),
        ][h(5) as usize]
            .clone();
        n.points = [vec![], vec![1.0], vec![-5.0, 0.0, 3.0], vec![7.0; 40]][h(4) as usize].clone();
        n.bornes = [(0.0, 100.0), (5.0, 5.0), (9.0, -9.0)][h(3) as usize];
        n.actions = h(16) as u8;
        let s = std::rc::Rc::make_mut(&mut n.style);
        s.largeur = [
            Taille::Auto,
            Taille::Auto,
            Taille::Points(0.0),
            Taille::Points(900.0),
            Taille::Part(1.0),
        ][h(5) as usize];
        s.hauteur = [
            Taille::Auto,
            Taille::Auto,
            Taille::Part(0.5),
            Taille::Points(1.0),
        ][h(4) as usize];
        s.grandir = h(3) as f32;
        s.espace = h(30) as f32;
        s.interieur = [h(60) as f32; 4];
        (s.defiler, s.retour, s.ombre, s.abreger, s.bordure) =
            (h(3) == 0, h(2) == 0, h(3) == 0, h(3) == 0, h(2) == 0);
        s.colonne_min = h(2) as f32 * 50.0;
        s.animer = h(2) as f32 * 100.0;
        if h(6) == 0 {
            s.absolu = Some([Some(3.0), None, Some(2.0), None]);
        }
        if profondeur < 4 {
            n.enfants = (0..h(4)).map(|_| noeud(h, profondeur + 1)).collect();
        }
        n
    }
    for tour in 0..600 {
        m.calme = tour % 3 == 0;
        m.montrer(noeud(&mut hasard, 0));
        for _ in 0..8 {
            let (x, y) = (hasard(320) as f32 - 10.0, hasard(220) as f32 - 10.0);
            let t = [
                Touche::Tab,
                Touche::Entree,
                Touche::Bas,
                Touche::Fin,
                Touche::Retour,
                Touche::Suppr,
                Touche::Gauche,
                Touche::Fonction(12),
            ][hasard(8) as usize];
            m.recevoir(match hasard(6) {
                0 => Entree::Souris(x, y),
                1 => Entree::Bas(x, y),
                2 => Entree::Haut(x, y),
                3 => Entree::Molette(x, y, 2.0),
                4 => Entree::Lettre('é'),
                _ => Entree::Touche {
                    touche: t,
                    maj: hasard(2) == 0,
                    ctrl: hasard(2) == 0,
                },
            });
            m.avancer(tour as f64 * 100.0 + 1.0);
            m.peindre();
        }
    }
    let _ = CLIC;
}

#[test]
fn glisser_deposer() {
    use ecran::arbre::{Depot, DEPOT};
    use ecran::depot::Place;
    let mut m = moteur(300, 300);
    m.calme = true;
    let element = |cle: &str| {
        let mut n = Noeud::nouveau(Genre::Bouton);
        n.cle = Some(cle.into());
        n.texte = cle.into();
        n.deplacable = Some(cle.into());
        (n.actions, n.depot) = (CLIC | DEPOT, Depot::Autour);
        n
    };
    let vue = || Noeud::nouveau(Genre::Colonne).avec(["a", "b", "c"].map(element).to_vec());
    m.montrer(vue());
    m.peindre();
    let centre = |m: &Moteur, i: usize| {
        let r = m.elements[i].rect;
        (r.x + 40.0, r.y + r.h / 2.0)
    };
    let (a, c) = (centre(&m, 1), centre(&m, 3));
    // Un clic qui tremble reste un clic.
    m.recevoir(Entree::Bas(a.0, a.1));
    m.recevoir(Entree::Souris(a.0 + 3.0, a.1));
    let sorties = m.recevoir(Entree::Haut(a.0 + 3.0, a.1));
    assert_eq!(sorties[0].action, Action::Clic);
    // Un vrai trajet dépose, sans clic ; la vue peut être décrite en chemin.
    m.recevoir(Entree::Bas(a.0, a.1));
    m.recevoir(Entree::Souris(c.0, c.1 + 8.0));
    assert!(!m.peindre().is_empty(), "le trait d'arrivée se voit");
    m.montrer(vue());
    let sorties = m.recevoir(Entree::Haut(c.0, c.1 + 8.0));
    assert_eq!(sorties.len(), 1);
    assert_eq!(sorties[0].noeud, Some(3));
    assert_eq!(sorties[0].action, Action::Depot(Place::Apres));
    assert_eq!(sorties[0].valeur, Valeur::Texte("a".into()));
    assert!(!m.peindre().is_empty(), "le trait s'efface");
    // Ni sur soi-même, ni après Échap.
    m.recevoir(Entree::Bas(a.0, a.1));
    m.recevoir(Entree::Souris(a.0 + 30.0, a.1));
    assert!(m.recevoir(Entree::Haut(a.0 + 30.0, a.1)).is_empty());
    m.recevoir(Entree::Bas(a.0, a.1));
    m.recevoir(Entree::Souris(c.0, c.1));
    m.recevoir(Entree::Touche {
        touche: Touche::Echap,
        maj: false,
        ctrl: false,
    });
    assert!(m.recevoir(Entree::Haut(c.0, c.1)).is_empty());
}

#[test]
fn un_contenu_fige_laisse_passer_le_clic() {
    let mut m = moteur(300, 200);
    let mut cadre = Noeud::nouveau(Genre::Colonne);
    (cadre.fige, cadre.actions) = (true, CLIC);
    cadre.nom = "cadre".into();
    let mut bouton = Noeud::nouveau(Genre::Bouton);
    (bouton.texte, bouton.actions) = ("dedans".into(), CLIC);
    m.montrer(cadre.avec(vec![bouton]));
    let (x, y) = (m.elements[1].rect.x + 10.0, m.elements[1].rect.y + 10.0);
    m.recevoir(Entree::Bas(x, y));
    let sorties = m.recevoir(Entree::Haut(x, y));
    assert_eq!(sorties[0].noeud, Some(0));
    assert_eq!(m.focusables(), [0]);
    assert_eq!(m.accessibilite().len(), 1);
}

#[test]
fn un_trait_se_tire_entre_ses_bornes() {
    let mut m = moteur(300, 100);
    let mut trait_ = Noeud::nouveau(Genre::Separateur).style(|s| s.largeur = Taille::Points(1.0));
    trait_.actions = CHANGEMENT;
    trait_.valeur = Valeur::Nombre(100.0);
    trait_.bornes = (50.0, 160.0);
    let gauche = boite(100.0, 100.0);
    let page = |trait_: Noeud| {
        Noeud::nouveau(Genre::Ligne)
            .avec(vec![gauche.clone(), trait_, Noeud::bouton("Voisin")])
            .style(|s| s.aligner = Some(Aligner::Etirer))
    };
    m.montrer(page(trait_.clone()));
    let valeur = |s: Vec<Sortie>| s.last().map(|s| (s.noeud, s.valeur.clone()));
    // Deux points à côté du trait suffisent, même sur le bouton voisin.
    m.recevoir(Entree::Bas(102.0, 50.0));
    let s = m.recevoir(Entree::Souris(122.0, 50.0));
    assert_eq!(valeur(s), Some((Some(2), Valeur::Nombre(120.0))));
    let s = m.recevoir(Entree::Souris(290.0, 50.0));
    assert_eq!(valeur(s), Some((Some(2), Valeur::Nombre(160.0))));
    assert!(m.recevoir(Entree::Haut(290.0, 50.0)).is_empty());
    assert!(m.recevoir(Entree::Souris(80.0, 50.0)).is_empty());
    // À l'envers, tirer vers la gauche agrandit.
    trait_.variante = "inverse".into();
    m.montrer(page(trait_));
    m.recevoir(Entree::Bas(100.0, 50.0));
    let s = m.recevoir(Entree::Souris(80.0, 50.0));
    assert_eq!(valeur(s), Some((Some(2), Valeur::Nombre(120.0))));
}

#[test]
fn un_bouton_sans_texte_dit_son_nom() {
    let mut m = moteur(200, 120);
    let mut b = Noeud::bouton("");
    (b.icone, b.nom) = (Some("exécuter"), "Exécuter".into());
    let page = Noeud::nouveau(Genre::Colonne)
        .avec(vec![b.clone()])
        .style(|s| (s.aligner, s.interieur) = (Some(Aligner::Debut), [12.0; 4]));
    m.montrer(page);
    assert_eq!(m.accessibilite()[0].2, "Exécuter");
    // L'icône se voit.
    m.peindre();
    let r = m.elements[1].rect;
    let encre = |m: &Moteur| {
        let (a, b) = (r.x as usize + 1, (r.x + r.l) as usize - 1);
        let (c, d) = (r.y as usize + 1, (r.y + r.h) as usize - 1);
        let surface = m.theme.surface;
        (c..d)
            .flat_map(|y| (a..b).map(move |x| (x, y)))
            .filter(|(x, y)| m.toile.lire(*x, *y) != surface)
            .count()
    };
    assert!(encre(&m) > 20);
    // Son nom arrive après un instant, et repart avec la souris.
    m.recevoir(Entree::Souris(r.x + 5.0, r.y + 5.0));
    assert!(m.avancer(200.0));
    m.peindre();
    let sous = |m: &Moteur| m.toile.pixels[200 * (r.h as usize + 15)..].to_vec();
    let sans = sous(&m);
    m.avancer(600.0);
    m.peindre();
    assert!(sous(&m) != sans);
    m.recevoir(Entree::Parti);
    m.peindre();
    assert!(sous(&m) == sans);
    // Contre le bord gauche, il se met à droite, sans cacher ce qui suit.
    let mut m = moteur(200, 120);
    let page = Noeud::nouveau(Genre::Colonne)
        .avec(vec![b])
        .style(|s| s.aligner = Some(Aligner::Debut));
    m.montrer(page);
    m.recevoir(Entree::Souris(5.0, 5.0));
    m.avancer(200.0);
    m.peindre();
    let avant = m.toile.pixels.clone();
    m.avancer(600.0);
    m.peindre();
    let (l, h) = (m.elements[1].rect.l as usize, m.elements[1].rect.h as usize);
    let change = |x: usize, y: usize| m.toile.pixels[y * 200 + x] != avant[y * 200 + x];
    assert!((l + 6..200).any(|x| change(x, h / 2)));
    assert!((0..200).all(|x| (h + 6..120).all(|y| !change(x, y))));
}

#[test]
fn la_miniature_mene_partout() {
    use ecran::editeur::{Document, Editeur};
    let mut m = moteur(800, 300);
    let texte = "ligne\n".repeat(900);
    m.documents.insert("d".into(), Document::nouveau(&texte));
    let mut e = Noeud::nouveau(Genre::Editeur).style(|s| s.grandir = 1.0);
    e.cle = Some("d".into());
    e.valeur = Valeur::Texte(texte);
    e.editeur = Some(std::rc::Rc::new(Editeur {
        miniature: true,
        ..Editeur::default()
    }));
    m.montrer(Noeud::nouveau(Genre::Colonne).avec(vec![e]));
    let haut = |m: &Moteur| m.documents["d"].haut;
    m.recevoir(Entree::Bas(740.0, 290.0));
    m.recevoir(Entree::Haut(740.0, 290.0));
    let milieu = haut(&m);
    assert!(milieu > 1000.0, "{milieu}");
    m.recevoir(Entree::Bas(740.0, 295.0));
    m.recevoir(Entree::Haut(740.0, 295.0));
    assert!(haut(&m) > milieu);
    // Cliquer dans le texte ne fait pas défiler.
    let avant = haut(&m);
    m.recevoir(Entree::Bas(200.0, 150.0));
    assert_eq!(haut(&m), avant);
    m.peindre();
}

/// Une page où « a » est choisi, au-dessus de « b », large de 120 points.
fn page_reglable(genre: Genre, axes: (bool, bool)) -> Noeud {
    use ecran::arbre::{Depot, DEPOT};
    let element = |cle: &str, l: f32| {
        let mut n = boite(l, 40.0);
        n.cle = Some(cle.into());
        n.deplacable = Some(cle.into());
        (n.actions, n.depot) = (CLIC | DEPOT, Depot::Autour);
        n
    };
    let mut a = element("a", 60.0);
    a.redimensionnable = axes;
    let mut page = Noeud::nouveau(genre)
        .avec(vec![a, element("b", 120.0)])
        .style(|s| {
            (s.espace, s.interieur) = (20.0, [10.0; 4]);
            s.aligner = Some(Aligner::Debut);
        });
    page.actions = DEPOT;
    page
}

#[test]
fn un_element_change_de_taille_par_ses_poignees() {
    let mut m = moteur(400, 300);
    m.montrer(page_reglable(Genre::Colonne, (true, true)));
    m.peindre();
    // Le coin en bas à droite règle les deux côtés, au pas de 4 points.
    assert_eq!(m.bord_sous(70.0, 50.0), Some((1, (1, 1))));
    assert_eq!(m.bord_sous(40.0, 30.0), None);
    m.recevoir(Entree::Bas(70.0, 50.0));
    m.recevoir(Entree::Souris(91.0, 73.0));
    assert_eq!(rects(&m)[1], (10.0, 10.0, 80.0, 64.0));
    assert!(
        !m.peindre().is_empty(),
        "la taille se voit pendant le geste"
    );
    // Une description qui arrive en chemin ne change rien au geste.
    m.montrer(page_reglable(Genre::Colonne, (true, true)));
    assert_eq!(rects(&m)[1], (10.0, 10.0, 80.0, 64.0));
    let s = m.recevoir(Entree::Haut(91.0, 73.0));
    assert_eq!(s.len(), 1);
    assert_eq!(s[0].noeud, Some(1));
    let taille = Action::Taille(Some(Taille::Points(80.0)), Some(Taille::Points(64.0)));
    assert_eq!(s[0].action, taille);
}

#[test]
fn une_taille_s_aligne_sur_un_voisin_et_echap_la_rend() {
    let mut m = moteur(400, 300);
    m.montrer(page_reglable(Genre::Colonne, (true, true)));
    // À trois points de la largeur du voisin, elle la prend.
    m.recevoir(Entree::Bas(71.0, 30.0));
    m.recevoir(Entree::Souris(128.0, 30.0));
    assert_eq!(rects(&m)[1].2, 120.0);
    // Jamais plus large que la page.
    m.recevoir(Entree::Souris(900.0, 30.0));
    assert_eq!(rects(&m)[1].2, 380.0);
    m.recevoir(Entree::Touche {
        touche: Touche::Echap,
        maj: false,
        ctrl: false,
    });
    assert_eq!(rects(&m)[1].2, 60.0);
    assert!(m.recevoir(Entree::Haut(900.0, 30.0)).is_empty());
}

#[test]
fn deux_clics_sur_un_bord_rendent_la_taille_naturelle() {
    let mut m = moteur(400, 300);
    m.montrer(page_reglable(Genre::Ligne, (true, false)));
    let clic = |m: &mut Moteur| {
        m.recevoir(Entree::Bas(71.0, 30.0));
        m.recevoir(Entree::Haut(71.0, 30.0))
    };
    assert!(clic(&mut m).is_empty());
    m.avancer(2000.0);
    // Trop tard pour un double-clic.
    assert!(clic(&mut m).is_empty());
    let s = clic(&mut m);
    assert_eq!(s[0].action, Action::Taille(Some(Taille::Auto), None));
    // Sans hauteur à régler, le bord du bas ne se prend pas.
    assert_eq!(m.bord_sous(40.0, 51.0), None);
}

#[test]
fn un_element_de_grille_garde_sa_taille() {
    let mut m = moteur(420, 200);
    let mut libre = boite(0.0, 30.0);
    libre = libre.style(|s| s.largeur = Taille::Auto);
    m.montrer(
        Noeud::nouveau(Genre::Grille)
            .avec(vec![boite(50.0, 60.0), libre])
            .style(|s| s.espace = 20.0),
    );
    assert_eq!(rects(&m)[1], (0.0, 0.0, 50.0, 60.0));
    // Sans largeur à lui, un élément remplit sa colonne.
    assert_eq!(rects(&m)[2], (220.0, 0.0, 200.0, 30.0));
}

/// Un PNG compressé par un autre outil : filtres, codes propres, opacité.
#[test]
fn une_image_png_se_lit() {
    let lue = ecran::Image::lire(include_bytes!("../../src/ide/icone-64.png")).unwrap();
    assert_eq!((lue.largeur, lue.hauteur), (64, 64));
    assert!(lue.pixels.iter().any(|c| c.3 == 0) && lue.pixels.iter().any(|c| c.3 == 255));
    // Écrite puis relue, elle est la même.
    let copie = ecran::Image::lire(&ecran::png::encoder_image(&lue)).unwrap();
    assert_eq!(copie, lue);
    let mut coupee = include_bytes!("../../src/ide/icone-64.png").to_vec();
    coupee.truncate(900);
    assert!(ecran::Image::lire(&coupee).is_err());
    assert!(ecran::Image::lire(b"GIF89a").is_err());
}

/// Nom, fichier et pixels attendus, quatre octets chacun. Écrits par un script à
/// part, avec la compression de zlib.
const FORMES: &[(&str, &[u8], &[u8])] = &[
    (
        "gris-1",
        include_bytes!("images/gris-1.png"),
        include_bytes!("images/gris-1.rvbo"),
    ),
    (
        "gris-4-percee",
        include_bytes!("images/gris-4-percee.png"),
        include_bytes!("images/gris-4-percee.rvbo"),
    ),
    (
        "gris-16",
        include_bytes!("images/gris-16.png"),
        include_bytes!("images/gris-16.rvbo"),
    ),
    (
        "couleurs-8",
        include_bytes!("images/couleurs-8.png"),
        include_bytes!("images/couleurs-8.rvbo"),
    ),
    (
        "couleurs-16-percee",
        include_bytes!("images/couleurs-16-percee.png"),
        include_bytes!("images/couleurs-16-percee.rvbo"),
    ),
    (
        "palette-2",
        include_bytes!("images/palette-2.png"),
        include_bytes!("images/palette-2.rvbo"),
    ),
    (
        "palette-8",
        include_bytes!("images/palette-8.png"),
        include_bytes!("images/palette-8.rvbo"),
    ),
    (
        "gris-opacite",
        include_bytes!("images/gris-opacite.png"),
        include_bytes!("images/gris-opacite.rvbo"),
    ),
    (
        "opacite-16",
        include_bytes!("images/opacite-16.png"),
        include_bytes!("images/opacite-16.rvbo"),
    ),
    (
        "opacite-8",
        include_bytes!("images/opacite-8.png"),
        include_bytes!("images/opacite-8.rvbo"),
    ),
];

#[test]
fn les_formes_de_png_donnent_les_memes_pixels() {
    for (nom, octets, attendus) in FORMES {
        let lue = ecran::Image::lire(octets).unwrap_or_else(|e| panic!("{nom} : {e}"));
        let mut pixels = Vec::new();
        lue.pixels
            .iter()
            .for_each(|c| pixels.extend([c.0, c.1, c.2, c.3]));
        assert_eq!((lue.largeur, lue.hauteur), (11, 9), "{nom}");
        assert!(pixels == *attendus, "{nom}");
    }
}

#[test]
fn une_image_etroite_reste_au_milieu_de_son_carre() {
    let rouge = ecran::Couleur(200, 0, 0, 255);
    let image = ecran::Image {
        largeur: 20,
        hauteur: 10,
        pixels: vec![rouge; 200],
    };
    let c = image.carree(8);
    assert_eq!((c.largeur, c.hauteur), (8, 8));
    assert_eq!(c.pixels[0].3, 0);
    assert_eq!(c.pixels[3 * 8 + 4], rouge);
    assert_eq!(image.carree(40).pixels[20 * 40 + 20], rouge);
}

/// Une page où l'on pose librement : « a », étiré par la colonne, puis « b ».
fn page_ou_poser(place: Option<(f32, f32)>) -> Noeud {
    use ecran::arbre::{Depot, DEPOT};
    let element = |cle: &str| {
        let mut n = Noeud::nouveau(Genre::Colonne).avec(vec![boite(60.0, 40.0)]);
        (n.cle, n.deplacable) = (Some(cle.into()), Some(cle.into()));
        (n.actions, n.fige) = (CLIC, true);
        n
    };
    let mut a = element("a");
    if let Some((x, y)) = place {
        a = a.style(|s| s.absolu = Some([Some(y), None, None, Some(x)]));
    }
    let mut page = Noeud::nouveau(Genre::Colonne)
        .avec(vec![a, element("b")])
        .style(|s| (s.espace, s.interieur) = (20.0, [10.0; 4]));
    (page.actions, page.depot) = (DEPOT, Depot::Libre);
    page
}

#[test]
fn un_element_suit_la_souris_et_se_pose_sous_elle() {
    let mut m = moteur(400, 300);
    m.montrer(page_ou_poser(None));
    m.peindre();
    let montre = |m: &Moteur, i: usize| {
        let r = m.elements[i].montre;
        (r.x, r.y, r.l, r.h)
    };
    assert_eq!(montre(&m, 1), (10.0, 10.0, 380.0, 40.0));
    m.recevoir(Entree::Bas(20.0, 20.0));
    m.recevoir(Entree::Souris(97.0, 127.0));
    // Soulevé, il reprend sa largeur ; son contenu le suit, l'autre reste.
    assert_eq!(montre(&m, 1), (87.0, 117.0, 60.0, 40.0));
    assert_eq!(montre(&m, 2), (87.0, 117.0, 60.0, 40.0));
    assert_eq!(montre(&m, 3), (10.0, 70.0, 380.0, 40.0));
    assert!(!m.peindre().is_empty());
    // Près d'un bord de son voisin, il s'y aligne.
    m.recevoir(Entree::Souris(23.0, 127.0));
    assert_eq!(montre(&m, 1).0, 10.0);
    // La page l'arrête.
    m.recevoir(Entree::Souris(395.0, 295.0));
    assert_eq!(montre(&m, 1), (340.0, 260.0, 60.0, 40.0));
    m.recevoir(Entree::Souris(97.0, 127.0));
    let s = m.recevoir(Entree::Haut(97.0, 127.0));
    assert_eq!((s.len(), s[0].noeud), (1, Some(0)));
    assert_eq!(s[0].action, Action::Pose(87.0, 117.0));
    assert_eq!(s[0].valeur, Valeur::Texte("a".into()));
}

#[test]
fn echap_rend_sa_place_et_les_fleches_poussent() {
    let mut m = moteur(400, 300);
    m.montrer(page_ou_poser(None));
    let touche = |t| Entree::Touche {
        touche: t,
        maj: false,
        ctrl: false,
    };
    m.recevoir(Entree::Bas(20.0, 20.0));
    m.recevoir(Entree::Souris(97.0, 127.0));
    m.recevoir(touche(Touche::Echap));
    let r = m.elements[1].montre;
    assert_eq!((r.x, r.y, r.l), (10.0, 10.0, 380.0));
    assert!(m.recevoir(Entree::Haut(97.0, 127.0)).is_empty());
    // Rangé à la suite, il ne se pousse pas.
    m.recevoir(Entree::Bas(20.0, 20.0));
    m.recevoir(Entree::Haut(20.0, 20.0));
    assert!(m.recevoir(touche(Touche::Droite)).is_empty());
    m.montrer(page_ou_poser(Some((50.0, 120.0))));
    m.recevoir(Entree::Bas(60.0, 130.0));
    m.recevoir(Entree::Haut(60.0, 130.0));
    let s = m.recevoir(touche(Touche::Droite));
    assert_eq!(s[0].action, Action::Raccourci("pousser droite".into()));
}

#[test]
fn une_zone_defile_aussi_de_gauche_a_droite() {
    let mut m = moteur(400, 300);
    let zone = Noeud::nouveau(Genre::Colonne)
        .avec(vec![boite(960.0, 40.0)])
        .style(|s| (s.defiler, s.defiler_large) = (true, true));
    m.montrer(zone);
    assert_eq!(m.elements[1].montre.x, 0.0);
    m.recevoir(Entree::MoletteLarge(50.0, 50.0, 1.0));
    assert_eq!(m.elements[1].montre.x, -60.0);
    m.recevoir(Entree::MoletteLarge(50.0, 50.0, 100.0));
    assert_eq!(m.elements[1].montre.x, -560.0);
    m.peindre();
}

#[test]
fn la_page_avance_quand_un_element_tenu_touche_le_bord() {
    let mut m = moteur(300, 200);
    let page = page_ou_poser(None).style(|s| {
        (s.largeur, s.hauteur) = (Taille::Points(700.0), Taille::Points(500.0));
    });
    let zone = Noeud::nouveau(Genre::Colonne)
        .avec(vec![page])
        .style(|s| (s.defiler, s.defiler_large) = (true, true));
    m.montrer(zone);
    m.recevoir(Entree::Bas(20.0, 20.0));
    m.recevoir(Entree::Souris(150.0, 100.0));
    let sous = |m: &Moteur| (m.elements[2].montre.x, m.elements[2].montre.y);
    assert_eq!(sous(&m), (140.0, 90.0));
    // Au milieu, rien ne défile ; à la molette, il reste sous la souris.
    m.avancer(100.0);
    assert_eq!(m.elements[1].montre.x, 0.0);
    m.recevoir(Entree::Molette(150.0, 100.0, 1.0));
    assert_eq!(m.elements[1].montre.y, -60.0);
    assert_eq!(sous(&m), (140.0, 90.0));
    // Contre le bord droit, la page avance jusqu'au bout.
    m.recevoir(Entree::Souris(290.0, 100.0));
    let mut heure = 100.0;
    while m.avancer(heure) || heure < 150.0 {
        heure += 16.0;
        assert!(heure < 5000.0, "la page s'arrête à son bord");
    }
    assert_eq!(m.elements[1].montre.x, -400.0);
    let s = m.recevoir(Entree::Haut(290.0, 100.0));
    let Action::Pose(x, y) = s[0].action else {
        panic!("une place attendue : {:?}", s[0].action)
    };
    assert_eq!((x, y), (640.0, 150.0));
}
