//! Essais de l'IDE, sans fenêtre : le moteur reçoit de vrais gestes, et l'IDE
//! interroge le vrai `feron`.

use super::*;
use ecran::depot::Place as Lieu;
use ecran::moteur::Element;
use ecran::{Entree, Touche};
use std::sync::atomic::{AtomicUsize, Ordering};

static NUMERO: AtomicUsize = AtomicUsize::new(0);

struct Banc {
    ide: Ide,
    m: Moteur,
    dossier: PathBuf,
}

impl Drop for Banc {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.dossier);
    }
}

/// Le `feron` compilé est dans un des dossiers au-dessus de ce programme.
fn feron() -> PathBuf {
    let ici = std::env::current_exe().unwrap();
    let nom = format!("feron{}", std::env::consts::EXE_SUFFIX);
    let trouve = ici.ancestors().map(|d| d.join(&nom)).find(|f| f.is_file());
    trouve.expect("compilez d'abord feron : cargo build --features bureau")
}

impl Banc {
    fn nouveau(fichiers: &[(&str, &str)]) -> Self {
        let n = NUMERO.fetch_add(1, Ordering::Relaxed);
        let dossier = std::env::temp_dir().join(format!("feron-ide-{}-{n}", std::process::id()));
        std::fs::create_dir_all(&dossier).unwrap();
        let dossier = PathBuf::from(
            dossier
                .canonicalize()
                .unwrap()
                .to_string_lossy()
                .trim_start_matches(r"\\?\"),
        );
        for (nom, contenu) in fichiers {
            std::fs::write(dossier.join(nom), contenu).unwrap();
        }
        let mut b = Self {
            ide: Ide::nouveau(feron(), dossier.clone(), None),
            m: Moteur::nouveau(1280, 800, 1.0, THEMES[0].clone()).unwrap(),
            dossier,
        };
        b.m.f12_libre = true;
        b.montrer();
        b
    }

    fn montrer(&mut self) {
        let vue = self.ide.vue();
        self.m.montrer(vue);
        self.ide.appliquer(&mut self.m);
    }

    fn donner(&mut self, e: Entree) {
        for s in self.m.recevoir(e) {
            self.ide.recevoir(&mut self.m, s);
        }
        self.ide.vivre(&mut self.m);
        self.montrer();
    }

    fn touche(&mut self, touche: Touche) {
        self.donner(Entree::Touche {
            touche,
            maj: false,
            ctrl: false,
        });
    }

    fn ecrire(&mut self, t: &str) {
        for c in t.chars() {
            match c {
                '\n' => self.touche(Touche::Entree),
                c => self.donner(Entree::Lettre(c)),
            }
        }
    }

    fn faire(&mut self, c: Cmd) {
        self.ide.faire(&mut self.m, c);
        self.montrer();
    }

    fn trouver(&self, convient: impl Fn(&Element) -> bool) -> usize {
        self.m
            .elements
            .iter()
            .position(convient)
            .expect("cet élément devrait être montré")
    }

    fn centre(&self, i: usize) -> (f32, f32) {
        let r = self.m.elements[i].montre;
        (r.x + r.l / 2.0, r.y + r.h / 2.0)
    }

    fn cliquer(&mut self, i: usize) {
        let (x, y) = self.centre(i);
        self.donner(Entree::Bas(x, y));
        self.donner(Entree::Haut(x, y));
    }

    /// Clique sur l'élément qui porte ce nom.
    fn appuyer(&mut self, nom: &str) {
        let i = self.trouver(|e| e.noeud.texte == nom || e.noeud.nom == nom);
        self.cliquer(i);
    }

    fn tirer(&mut self, de: usize, vers: usize, lieu: Lieu) {
        let (x, y) = self.centre(de);
        self.m.recevoir(Entree::Souris(x, y));
        self.m.recevoir(Entree::Bas(x, y));
        self.m.recevoir(Entree::Souris(x + 10.0, y + 10.0));
        let (x, y) = self
            .m
            .point_de_depot(vers, lieu)
            .expect("un point où lâcher");
        self.m.recevoir(Entree::Souris(x, y));
        self.donner(Entree::Haut(x, y));
    }

    fn attendre(&mut self, quoi: &str, pret: impl Fn(&Self) -> bool) {
        let debut = Instant::now();
        while !pret(self) {
            assert!(
                debut.elapsed() < Duration::from_secs(40),
                "{quoi} n'arrive pas ; message : {} ; sortie : {}",
                self.ide.message,
                self.ide.sortie
            );
            std::thread::sleep(Duration::from_millis(10));
            if self.ide.vivre(&mut self.m) {
                self.montrer();
            }
        }
    }

    fn ouvrir(&mut self, nom: &str) {
        let chemin = self.dossier.join(nom);
        assert!(
            self.ide.ouvrir(&mut self.m, &chemin),
            "{}",
            self.ide.message
        );
        self.montrer();
    }

    fn placer(&mut self, l: usize, c: usize) {
        let chemin = self.ide.onglet().unwrap().chemin.clone();
        self.ide.aller(&mut self.m, &chemin, (l, c), 0);
        self.montrer();
    }

    fn texte(&self) -> &str {
        &self.ide.onglet().unwrap().texte
    }

    fn lire(&self, nom: &str) -> String {
        std::fs::read_to_string(self.dossier.join(nom)).unwrap()
    }
}

#[test]
fn chaque_commande_a_son_raccourci() {
    let mut vus = BTreeSet::new();
    for (c, nom, raccourci) in &COMMANDES {
        assert!(
            raccourci.is_empty() || vus.insert(*raccourci),
            "{raccourci} sert deux fois"
        );
        let mut b = Ide::nouveau(PathBuf::new(), std::env::temp_dir(), None);
        let mut m = Moteur::nouveau(900, 600, 1.0, THEMES[0].clone()).unwrap();
        // Sans fichier ouvert, aucune commande ne doit tomber.
        if *c != Cmd::OuvrirFichier {
            b.faire(&mut m, *c);
            let vue = b.vue();
            m.montrer(vue);
            b.appliquer(&mut m);
        }
        assert!(!nom.is_empty());
    }
}

#[test]
fn ecrire_enregistrer_et_annuler() {
    let mut b = Banc::nouveau(&[("essai.fe", "afficher(1)\r\n")]);
    b.appuyer("essai.fe");
    assert_eq!(b.texte(), "afficher(1)\n");
    b.ecrire("x = 2\n");
    assert_eq!(b.texte(), "x = 2\nafficher(1)\n");
    assert!(b.ide.onglet().unwrap().modifie());
    b.faire(Cmd::Enregistrer);
    // Les fins de ligne de Windows sont gardées.
    assert_eq!(b.lire("essai.fe"), "x = 2\r\nafficher(1)\r\n");
    assert!(!b.ide.onglet().unwrap().modifie());
    b.faire(Cmd::Annuler);
    b.faire(Cmd::Retablir);
    assert_eq!(b.texte(), "x = 2\nafficher(1)\n");
}

#[test]
fn fermer_un_onglet_modifie_demande_d_abord() {
    let mut b = Banc::nouveau(&[("a.fe", "a = 1\n"), ("b.fe", "b = 1\n")]);
    b.ouvrir("a.fe");
    b.ouvrir("b.fe");
    b.ecrire("# ");
    b.faire(Cmd::FermerOnglet);
    assert_eq!(b.ide.dialogue, Some(Dialogue::Fermer(1)));
    b.appuyer("Annuler");
    assert_eq!(b.ide.onglets.len(), 2);
    b.faire(Cmd::FermerOnglet);
    b.appuyer("Ne pas enregistrer");
    assert_eq!(b.ide.onglets.len(), 1);
    assert_eq!(b.lire("b.fe"), "b = 1\n");
    // Quitter pose la même question.
    b.ecrire("# ");
    b.donner(Entree::Fermer);
    assert!(!b.ide.fini);
    b.appuyer("Enregistrer");
    // Le premier bouton de ce nom est dans la barre, sous le dialogue.
    if !b.ide.fini {
        let i =
            b.m.elements
                .iter()
                .rposition(|e| e.noeud.texte == "Enregistrer")
                .unwrap();
        b.cliquer(i);
    }
    assert!(b.ide.fini);
    assert_eq!(b.lire("a.fe"), "# a = 1\n");
}

#[test]
fn creer_et_renommer_un_fichier() {
    let mut b = Banc::nouveau(&[]);
    b.faire(Cmd::NouveauFichier);
    b.ecrire("a/b");
    b.touche(Touche::Entree);
    assert!(matches!(&b.ide.dialogue, Some(Dialogue::Saisie { erreur, .. }) if !erreur.is_empty()));
    b.touche(Touche::Echap);
    assert_eq!(b.ide.dialogue, None);
    b.faire(Cmd::NouveauFichier);
    b.ecrire("bonjour");
    b.touche(Touche::Entree);
    assert_eq!(b.ide.onglet().unwrap().nom(), "bonjour.fe");
    b.ide
        .demander(Saisie::Nom(b.dossier.join("bonjour.fe")), "salut.fe");
    b.montrer();
    b.touche(Touche::Entree);
    assert_eq!(b.ide.onglet().unwrap().chemin, b.dossier.join("salut.fe"));
    assert!(b.dossier.join("salut.fe").is_file() && !b.dossier.join("bonjour.fe").exists());
}

#[test]
fn un_fichier_change_ailleurs() {
    let mut b = Banc::nouveau(&[("a.fe", "a = 1\n")]);
    b.ouvrir("a.fe");
    let dater = |b: &mut Banc, contenu: &str| {
        std::thread::sleep(Duration::from_millis(30));
        std::fs::write(b.dossier.join("a.fe"), contenu).unwrap();
        b.ide.regarder_le_disque(&mut b.m);
        b.montrer();
    };
    dater(&mut b, "a = 2\n");
    assert_eq!(b.texte(), "a = 2\n");
    b.ecrire("# ");
    dater(&mut b, "a = 3\n");
    // Rien n'est écrasé sans demander.
    assert!(b.ide.onglet().unwrap().conflit);
    b.faire(Cmd::Enregistrer);
    assert_eq!(b.lire("a.fe"), "a = 3\n");
    b.appuyer("Garder la mienne");
    b.faire(Cmd::Enregistrer);
    assert_eq!(b.lire("a.fe"), "# a = 2\n");
}

#[test]
fn chercher_et_remplacer() {
    let mut b = Banc::nouveau(&[
        ("a.fe", "un = 1\nafficher(un)\n"),
        ("b.fe", "deux = 2\nun = 3\n"),
    ]);
    b.ouvrir("a.fe");
    b.faire(Cmd::Chercher);
    b.ecrire("un");
    assert_eq!(b.ide.cherche.as_ref().unwrap().nombre, 2);
    b.ide.cherche.as_mut().unwrap().neuf = "total".into();
    b.montrer();
    b.appuyer("Tout remplacer");
    assert_eq!(b.texte(), "total = 1\nafficher(total)\n");
    b.faire(Cmd::Annuler);
    assert_eq!(b.texte(), "un = 1\nafficher(un)\n");
    b.touche(Touche::Echap);
    b.faire(Cmd::ChercherProjet);
    b.ide.projet.mot.clear();
    b.montrer();
    b.ecrire("deux");
    b.attendre("la recherche", |b| b.ide.projet.flux.is_none());
    assert_eq!(b.ide.projet.trouves.len(), 1);
    b.appuyer("deux = 2");
    assert_eq!(b.ide.onglet().unwrap().nom(), "b.fe");
}

#[test]
fn erreurs_suites_et_definitions() {
    let source = "fonction doubler(x):\n    renvoyer x * 2\n\n\nafficher(doubler(4))\n";
    let mut b = Banc::nouveau(&[("a.fe", source)]);
    b.ouvrir("a.fe");
    // Une suite proposée pendant la frappe, acceptée par Entrée.
    b.placer(5, 0);
    b.ecrire("doub");
    b.attendre("la liste", |b| b.ide.completion.is_some());
    assert_eq!(b.ide.completion.as_ref().unwrap().choix[0].mot, "doubler");
    b.touche(Touche::Entree);
    assert!(b.texte().ends_with("\ndoubler"), "{:?}", b.texte());
    // Une erreur, montrée puis corrigée.
    b.ecrire("(");
    b.attendre("l'erreur", |b| !b.ide.onglet().unwrap().fautes.is_empty());
    b.ecrire("1)");
    b.attendre("la correction", |b| {
        b.ide.onglet().unwrap().fautes.is_empty()
    });
    // La définition, l'explication, les emplois, le nouveau nom.
    b.placer(4, 11);
    b.faire(Cmd::Definition);
    b.attendre("la définition", |b| b.ide.place.0 == 0);
    b.faire(Cmd::Aide);
    b.attendre("l'explication", |b| b.ide.bulle.is_some());
    assert!(b
        .ide
        .bulle
        .as_ref()
        .unwrap()
        .texte
        .contains("fonction doubler(x)"));
    b.faire(Cmd::References);
    b.attendre("les emplois", |b| b.ide.projet.trouves.len() == 3);
    b.placer(0, 11);
    b.faire(Cmd::Renommer);
    b.ide.ecrire_dans_le_dialogue("double".into());
    b.montrer();
    b.touche(Touche::Entree);
    b.attendre("le nouveau nom", |b| {
        b.texte().contains("fonction double(x)")
    });
    assert_eq!(b.texte().matches("doubler").count(), 0);
    b.faire(Cmd::Plan);
    b.attendre("le plan", |b| b.ide.plan.len() == 1);
    assert_eq!(b.ide.plan[0].0, "double");
}

#[test]
fn renommer_dans_tout_le_projet() {
    let mut b = Banc::nouveau(&[
        ("outils.fe", "fonction total(x):\n    renvoyer x\n"),
        ("a.fe", "importer outils\n\nafficher(outils.total(1))\n"),
        (
            "b.fe",
            "depuis outils importer total\n\nafficher(total(2))\n",
        ),
        ("c.fe", "total = 3\nafficher(total)\n"),
    ]);
    b.ouvrir("b.fe");
    b.ouvrir("outils.fe");
    b.placer(0, 11);
    b.faire(Cmd::References);
    b.attendre("les emplois", |b| b.ide.projet.trouves.len() == 4);
    b.faire(Cmd::Renommer);
    b.ide.ecrire_dans_le_dialogue("somme_due".into());
    b.montrer();
    b.touche(Touche::Entree);
    b.attendre("le nouveau nom", |b| b.texte().contains("somme_due"));
    assert_eq!(b.ide.message, "4 places renommées dans 3 fichiers");
    assert_eq!(
        b.lire("a.fe"),
        "importer outils\n\nafficher(outils.somme_due(1))\n"
    );
    assert_eq!(
        b.lire("b.fe"),
        "depuis outils importer somme_due\n\nafficher(somme_due(2))\n"
    );
    assert_eq!(
        b.lire("outils.fe"),
        "fonction somme_due(x):\n    renvoyer x\n"
    );
    // Le même mot, sans rapport, ne bouge pas.
    assert_eq!(b.lire("c.fe"), "total = 3\nafficher(total)\n");
}

#[test]
fn renommer_une_methode_dans_tout_le_projet() {
    let livres = "classe Livre:\n    fonction lire(soi):\n        rien\n";
    let mut b = Banc::nouveau(&[
        ("livres.fe", livres),
        (
            "a.fe",
            "depuis livres importer Livre\n\nlivre = Livre()\nlivre.lire()\n",
        ),
        ("b.fe", "fonction lire():\n    rien\nlire()\n"),
    ]);
    b.ouvrir("a.fe");
    b.placer(3, 7);
    b.faire(Cmd::References);
    b.attendre("les emplois", |b| b.ide.projet.trouves.len() == 2);
    b.faire(Cmd::Renommer);
    b.ide.ecrire_dans_le_dialogue("feuilleter".into());
    b.montrer();
    b.touche(Touche::Entree);
    b.attendre("le nouveau nom", |b| b.texte().contains("feuilleter"));
    assert_eq!(b.ide.message, "2 places renommées dans 2 fichiers");
    assert_eq!(b.lire("livres.fe"), livres.replace("lire", "feuilleter"));
    // Une fonction du même nom, sans rapport, ne bouge pas.
    assert_eq!(b.lire("b.fe"), "fonction lire():\n    rien\nlire()\n");
}

#[test]
fn les_menus_du_haut() {
    let mut b = Banc::nouveau(&[("a.fe", "x = 1\n")]);
    b.ouvrir("a.fe");
    b.appuyer("Modifier");
    assert_eq!(b.ide.menu, Some(1));
    b.appuyer("Affichage");
    b.appuyer("Fermer le menu");
    assert_eq!(b.ide.menu, None);
    b.appuyer("Modifier");
    b.touche(Touche::Echap);
    assert_eq!(b.ide.menu, None);
    b.appuyer("Modifier");
    b.appuyer("Mettre en commentaire, ou l'enlever");
    assert_eq!((b.texte(), b.ide.menu), ("# x = 1\n", None));
    // Chaque commande n'est rangée qu'à un endroit.
    let mut vues = Vec::new();
    for c in MENUS.iter().flat_map(|m| m.1.iter().flat_map(|g| g.iter())) {
        assert!(!vues.contains(c), "{c:?}");
        vues.push(*c);
    }
}

#[test]
fn revenir_a_l_endroit_precedent() {
    let mut b = Banc::nouveau(&[
        ("a.fe", "fonction f():\n    rien\n\n\nf()\n"),
        ("b.fe", "y = 1\n"),
    ]);
    b.ouvrir("a.fe");
    b.placer(4, 0);
    b.faire(Cmd::Definition);
    b.attendre("la définition", |b| b.ide.place.0 == 0);
    b.faire(Cmd::Revenir);
    b.montrer();
    assert_eq!(b.ide.place, (4, 0));
    b.faire(Cmd::Repartir);
    b.montrer();
    assert_eq!(b.ide.place.0, 0);
    b.faire(Cmd::Repartir);
    assert!(b.ide.message.contains("pas d'autre endroit"));
}

#[test]
fn ecrire_a_plusieurs_endroits() {
    let mut b = Banc::nouveau(&[("a.fe", "prix = 1\nafficher(prix)\n")]);
    b.ouvrir("a.fe");
    b.placer(0, 2);
    b.faire(Cmd::MotSuivant);
    b.faire(Cmd::MotSuivant);
    b.ecrire("coût");
    assert_eq!(b.texte(), "coût = 1\nafficher(coût)\n");
    b.faire(Cmd::MotsPareils);
    b.touche(Touche::Suppr);
    assert_eq!(b.texte(), " = 1\nafficher()\n");
    b.faire(Cmd::Annuler);
    assert_eq!(b.texte(), "coût = 1\nafficher(coût)\n");
}

#[test]
fn installer_une_bibliotheque_refuse_autre_chose_qu_un_nom() {
    let mut b = Banc::nouveau(&[]);
    for faux in ["", "a; calc", "-r liste.txt", "a|b", "$(x)", "a'b"] {
        b.faire(Cmd::Bibliotheque);
        b.ide.ecrire_dans_le_dialogue(faux.into());
        b.montrer();
        b.touche(Touche::Entree);
        assert!(
            b.ide.dialogue.is_some() && b.ide.terminaux.is_empty(),
            "{faux}"
        );
    }
}

#[test]
fn mettre_en_page() {
    let mut b = Banc::nouveau(&[("a.fe", "x=1\nafficher( x )\n")]);
    b.ouvrir("a.fe");
    b.faire(Cmd::Formater);
    b.attendre("la mise en page", |b| b.texte() == "x = 1\nafficher(x)\n");
    b.faire(Cmd::Annuler);
    assert_eq!(b.texte(), "x=1\nafficher( x )\n");
}

#[test]
fn executer_et_repondre_au_programme() {
    let source = "nom = demander(\"Nom ? \")\nafficher(f\"Bonjour {nom}\")\n";
    let mut b = Banc::nouveau(&[("a.fe", source)]);
    b.ouvrir("a.fe");
    b.faire(Cmd::Executer);
    b.attendre("la question", |b| b.ide.sortie.contains("Nom ?"));
    let i = b.trouver(|e| e.noeud.nom == "Répondre au programme");
    b.cliquer(i);
    b.ecrire("Awa");
    b.touche(Touche::Entree);
    b.attendre("la fin", |b| b.ide.seance.is_none());
    assert!(b.ide.sortie.contains("Bonjour Awa"), "{}", b.ide.sortie);
    assert!(
        b.ide.sortie.contains("[a.fe : terminé]"),
        "{}",
        b.ide.sortie
    );
}

#[test]
fn une_erreur_dans_la_sortie_mene_a_sa_ligne() {
    let mut b = Banc::nouveau(&[("a.fe", "x = 1\n\nafficher(x / 0)\n")]);
    b.ouvrir("a.fe");
    b.faire(Cmd::Executer);
    b.attendre("la fin", |b| b.ide.seance.is_none());
    let l = b
        .ide
        .sortie
        .lines()
        .position(|l| l.contains("--> "))
        .expect("une place dans la sortie");
    b.m.documents
        .get_mut("sortie")
        .unwrap()
        .choisir((l, 4), (l, 4));
    b.ide.suivre_la_sortie(&mut b.m, "sortie");
    b.montrer();
    assert_eq!(b.ide.place.0, 2);
}

#[test]
fn arreter_un_programme_sans_fin() {
    let mut b = Banc::nouveau(&[("a.fe", "afficher(\"début\")\ntant que vrai:\n    x = 1\n")]);
    b.ouvrir("a.fe");
    b.faire(Cmd::Executer);
    b.attendre("le début", |b| b.ide.sortie.contains("début"));
    b.faire(Cmd::Arreter);
    b.attendre("l'arrêt", |b| b.ide.seance.is_none());
    assert!(b.ide.sortie.contains("arrêté"), "{}", b.ide.sortie);
}

#[test]
fn deboguer_pas_a_pas() {
    let source = "fonction carré(n):\n    résultat = n * n\n    renvoyer résultat\n\n\nliste_de_nombres = [1, 2, 3]\nafficher(carré(7))\nafficher(\"fin\")\n";
    let mut b = Banc::nouveau(&[("a.fe", source)]);
    b.ouvrir("a.fe");
    b.placer(1, 0);
    b.faire(Cmd::PointArret);
    b.faire(Cmd::Deboguer);
    let arrete = |b: &Banc| {
        b.ide.seance.as_ref().is_some_and(|s| {
            s.arrete && !s.variables.is_empty() && !s.variables[0].enfants.is_empty()
        })
    };
    b.attendre("l'arrêt", arrete);
    let chemin = b.dossier.join("a.fe");
    assert_eq!(b.ide.arret_dans(&chemin), Some(1));
    let s = b.ide.seance.as_ref().unwrap();
    assert_eq!(s.cadres[0].nom, "carré()");
    let n = &s.variables[0].enfants[0];
    assert_eq!((n.nom.as_str(), n.valeur.as_str()), ("n", "7"));
    // Calculer dans l'appel, puis avancer d'un pas.
    b.ide.clavier = "n + 100".into();
    b.ide.repondre_au_programme();
    b.attendre("le calcul", |b| b.ide.sortie.contains("107"));
    b.faire(Cmd::PasSuivant);
    b.attendre("le pas", |b| b.ide.arret_dans(&chemin) == Some(2));
    b.faire(Cmd::Deboguer);
    b.attendre("la fin", |b| b.ide.seance.is_none());
    assert!(
        b.ide.sortie.contains("49") && b.ide.sortie.contains("fin"),
        "{}",
        b.ide.sortie
    );
}

#[test]
fn les_points_d_arret_suivent_leur_ligne() {
    let mut points = BTreeSet::from([0, 2, 4]);
    suivre_les_points(&mut points, "a\nb\nc\nd\ne", "a\nnouvelle\nb\nc\nd\ne");
    assert_eq!(points, BTreeSet::from([0, 3, 5]));
    suivre_les_points(
        &mut points,
        "a\nnouvelle\nb\nc\nd\ne",
        "a\nnouvelle\nb\nd\ne",
    );
    assert_eq!(points, BTreeSet::from([0, 4]));
}

#[test]
fn les_essais_du_projet() {
    let mut b = Banc::nouveau(&[(
        "test_calculs.fe",
        "importer attentes\n\n\nfonction test_juste():\n    attentes.égal(1 + 1, 2)\n",
    )]);
    b.faire(Cmd::Tester);
    b.attendre("les essais", |b| b.ide.commande.is_none());
    assert!(
        b.ide.sortie.contains("[Essais du projet : terminé]"),
        "{}",
        b.ide.sortie
    );
}

#[test]
fn dessiner_ecrit_le_programme() {
    let mut b = Banc::nouveau(&[]);
    b.faire(Cmd::NouveauDessin);
    b.ecrire("fenêtre");
    b.touche(Touche::Entree);
    let o = b.ide.onglet().unwrap();
    assert_eq!((o.nom().as_str(), o.mode), ("fenêtre.fe", Mode::Dessin));
    // De la palette vers la page, les éléments rangés à la suite.
    b.appuyer("Placement libre");
    assert!(!b.ide.placement_libre);
    let page = |b: &Banc| {
        b.trouver(|e| e.noeud.nom == "Colonne" && e.noeud.actions & ecran::arbre::DEPOT != 0)
    };
    let outil = |b: &Banc, nom: &str| {
        b.trouver(|e| e.noeud.cle.as_deref() == Some(nom) && e.noeud.genre == Genre::Bouton)
    };
    let (de, vers) = (outil(&b, "Titre"), page(&b));
    b.tirer(de, vers, Lieu::Dans);
    assert!(b.texte().contains("Titre(\"Titre\")"), "{}", b.texte());
    // Un bouton lâché avant le titre passe au-dessus de lui.
    let titre = b.trouver(|e| e.noeud.nom == "Titre Titre");
    let de = outil(&b, "Bouton");
    b.tirer(de, titre, Lieu::Avant);
    let (t, n) = (
        b.texte().find("Titre(").unwrap(),
        b.texte().find("Bouton(").unwrap(),
    );
    assert!(n < t, "{}", b.texte());
    // Déplacer un élément déjà posé.
    let bouton = b.trouver(|e| e.noeud.nom == "Bouton Bouton");
    let titre = b.trouver(|e| e.noeud.nom == "Titre Titre");
    b.tirer(bouton, titre, Lieu::Apres);
    let (t, n) = (
        b.texte().find("Titre(").unwrap(),
        b.texte().find("Bouton(").unwrap(),
    );
    assert!(t < n, "{}", b.texte());
    // Régler le texte du bouton choisi.
    assert_eq!(b.ide.onglet().unwrap().choisi, vec![1]);
    let i = b.trouver(|e| e.noeud.genre == Genre::Champ && e.noeud.nom == "Texte et nom");
    b.cliquer(i);
    b.touche(Touche::Fin);
    b.ecrire(" vert");
    assert!(
        b.texte()
            .contains("Bouton(\"Bouton vert\", gestes.obtenir(\"Bouton vert\"))"),
        "{}",
        b.texte()
    );
    b.appuyer("Apparence : principal");
    assert!(
        b.texte().contains("variante=\"principal\""),
        "{}",
        b.texte()
    );
    // Retirer, puis annuler.
    b.appuyer("Retirer");
    assert!(!b.texte().contains("Bouton("), "{}", b.texte());
    b.faire(Cmd::Annuler);
    assert!(
        b.texte().contains("Bouton(\"Bouton vert\""),
        "{}",
        b.texte()
    );
    // Le programme obtenu ne contient pas d'erreur.
    b.faire(Cmd::Verifier);
    b.attendre("la vérification", |b| b.ide.commande.is_none());
    assert!(b.ide.sortie.contains("terminé]"), "{}", b.ide.sortie);
}

#[test]
fn le_code_et_le_dessin_restent_d_accord() {
    let source = "depuis écran importer Colonne, Texte\n\n# à garder\nfonction calcul():\n    renvoyer 3\n\n\nfonction vue(valeurs, gestes):\n    renvoyer Colonne(Texte(\"un\"))\n";
    let mut b = Banc::nouveau(&[("a.fe", source)]);
    b.ouvrir("a.fe");
    b.ide.changer_mode(Mode::Deux);
    b.montrer();
    // Écrire dans le code change le dessin.
    b.placer(8, 28);
    b.ecrire("X");
    assert!(b.texte().contains("Texte(\"Xun\")"), "{}", b.texte());
    b.trouver(|e| e.noeud.nom == "Texte Xun");
    // Dessiner ne touche pas au reste du programme.
    b.ide.cliquer(&mut b.m, Msg::Palette("Séparateur"));
    b.montrer();
    assert!(
        b.texte()
            .contains("# à garder\nfonction calcul():\n    renvoyer 3\n"),
        "{}",
        b.texte()
    );
    assert!(b.texte().contains("Séparateur()"), "{}", b.texte());
}

impl Banc {
    /// Un dessin neuf, avec ces éléments.
    fn dessin(genres: &[&'static str]) -> Self {
        let mut b = Self::nouveau(&[]);
        b.faire(Cmd::NouveauDessin);
        b.ecrire("fenêtre");
        b.touche(Touche::Entree);
        for g in genres {
            b.ide.cliquer(&mut b.m, Msg::Palette(g));
            b.montrer();
        }
        b
    }

    /// L'élément choisi du dessin, celui qui porte les poignées.
    fn reglable(&self) -> usize {
        self.trouver(|e| e.noeud.redimensionnable != (false, false))
    }

    /// Tire le coin en bas à droite de l'élément choisi, sans le lâcher.
    fn etirer(&mut self, dx: f32, dy: f32) -> (f32, f32) {
        let r = self.m.elements[self.reglable()].montre;
        let (x, y) = (r.x + r.l, r.y + r.h);
        self.donner(Entree::Bas(x, y));
        self.donner(Entree::Souris(x + dx, y + dy));
        (x + dx, y + dy)
    }
}

/// Les options écrites dans le programme pour cet élément.
fn option_ecrite(b: &Banc, chemin: &[usize], option: &str) -> Option<String> {
    let d = b.ide.onglet().unwrap().dessin.as_ref();
    let d = d.unwrap_or_else(|_| panic!("un dessin : {}", b.texte()));
    d.racine.sous(chemin)?.brute(option).map(Into::into)
}

impl Banc {
    /// Tire un élément de tant de points, sans le lâcher.
    fn emporter(&mut self, nom: &str, dx: f32, dy: f32) -> (f32, f32) {
        let i = self.trouver(|e| e.noeud.nom == nom && e.noeud.deplacable.is_some());
        let r = self.m.elements[i].montre;
        let (x, y) = (r.x + 20.0, r.y + r.h / 2.0);
        self.donner(Entree::Bas(x, y));
        self.donner(Entree::Souris(x + dx / 2.0, y + dy / 2.0));
        self.donner(Entree::Souris(x + dx, y + dy));
        (x + dx, y + dy)
    }

    /// Place d'un élément de la page, depuis le coin de celle-ci.
    fn dans_la_page(&self, nom: &str) -> (f32, f32, f32, f32) {
        let page = self
            .trouver(|e| e.noeud.nom == "Colonne" && e.noeud.actions & ecran::arbre::DEPOT != 0);
        let i = self.trouver(|e| e.noeud.nom == nom && e.noeud.deplacable.is_some());
        let (p, r) = (self.m.elements[page].montre, self.m.elements[i].montre);
        (r.x - p.x, r.y - p.y, r.l, r.h)
    }
}

fn nombre_ecrit(b: &Banc, chemin: &[usize], option: &str) -> f32 {
    let ecrit = option_ecrite(b, chemin, option);
    let ecrit = ecrit.unwrap_or_else(|| panic!("{option} manque : {}", b.texte()));
    ecrit.parse().unwrap()
}

#[test]
fn un_element_reste_ou_la_souris_le_lache() {
    let mut b = Banc::dessin(&["Titre", "Bouton", "Case"]);
    let source = b.texte().to_string();
    let (titre, case) = (b.dans_la_page("Titre Titre"), b.dans_la_page("Case Case"));
    let depart = b.dans_la_page("Bouton Bouton");
    let (x, y) = b.emporter("Bouton Bouton", 210.0, 170.0);
    // Il suit la souris, et le code attend qu'on le lâche.
    let pendant = b.dans_la_page("Bouton Bouton");
    assert_eq!((pendant.0, pendant.1), (depart.0 + 210.0, depart.1 + 170.0));
    assert!(pendant.2 < depart.2, "il reprend sa propre largeur");
    assert_eq!(b.texte(), source);
    b.donner(Entree::Haut(x, y));
    let apres = b.dans_la_page("Bouton Bouton");
    assert_eq!((apres.0, apres.1), (pendant.0, pendant.1), "{}", b.texte());
    assert_eq!(nombre_ecrit(&b, &[1], "gauche"), apres.0);
    assert_eq!(nombre_ecrit(&b, &[1], "haut"), apres.1);
    // Les autres n'ont pas bougé.
    let coin = |r: (f32, f32, f32, f32)| (r.0, r.1);
    assert_eq!(coin(b.dans_la_page("Titre Titre")), coin(titre));
    assert_eq!(coin(b.dans_la_page("Case Case")), coin(case));
    // Un seul Ctrl+Z défait tout le geste.
    let pose = b.texte().to_string();
    b.faire(Cmd::Annuler);
    assert_eq!(b.texte(), source);
    b.faire(Cmd::Retablir);
    assert_eq!(b.texte(), pose);
    // Une seconde fois, d'un point près, par-dessus un autre élément.
    let (dx, dy) = (titre.0 - apres.0 + 7.0, titre.1 - apres.1 + 9.0);
    let (x, y) = b.emporter("Bouton Bouton", dx, dy);
    let vu = b.dans_la_page("Bouton Bouton");
    b.donner(Entree::Haut(x, y));
    assert_eq!(nombre_ecrit(&b, &[1], "gauche"), vu.0);
    assert_eq!(nombre_ecrit(&b, &[1], "haut"), vu.1);
    // Échap rend sa place à l'élément tenu.
    let avant = b.texte().to_string();
    let (x, y) = b.emporter("Case Case", 60.0, 80.0);
    b.touche(Touche::Echap);
    assert_eq!(coin(b.dans_la_page("Case Case")), coin(case));
    b.donner(Entree::Haut(x, y));
    assert_eq!(b.texte(), avant);
    // Le programme obtenu ne contient pas d'erreur.
    b.faire(Cmd::Verifier);
    b.attendre("la vérification", |b| b.ide.commande.is_none());
    assert!(b.ide.sortie.contains("terminé]"), "{}", b.ide.sortie);
}

#[test]
fn les_fleches_et_les_reglages_deplacent_un_element_libre() {
    let mut b = Banc::dessin(&["Bouton"]);
    let (x, y) = b.emporter("Bouton Bouton", 100.0, 90.0);
    b.donner(Entree::Haut(x, y));
    b.appuyer("Bouton Bouton");
    let (gauche, haut) = (
        nombre_ecrit(&b, &[0], "gauche"),
        nombre_ecrit(&b, &[0], "haut"),
    );
    b.touche(Touche::Droite);
    b.touche(Touche::Droite);
    b.donner(Entree::Touche {
        touche: Touche::Bas,
        maj: true,
        ctrl: false,
    });
    assert_eq!(nombre_ecrit(&b, &[0], "gauche"), gauche + 2.0);
    assert_eq!(nombre_ecrit(&b, &[0], "haut"), haut + 10.0);
    // La copie se pose à côté, sans cacher l'original.
    b.faire(Cmd::Dupliquer);
    assert_eq!(nombre_ecrit(&b, &[1], "gauche"), gauche + 18.0);
    // Remis à la suite, plus rien n'a de place à lui.
    b.ide.cliquer(&mut b.m, Msg::Piece(Vec::new()));
    b.montrer();
    b.appuyer("Ranger les éléments à la suite");
    assert!(!b.texte().contains("gauche="), "{}", b.texte());
}

#[test]
fn un_element_se_pose_dans_une_carte_et_la_quitte() {
    let mut b = Banc::dessin(&["Carte", "Bouton"]);
    b.ide.cliquer(&mut b.m, Msg::Piece(vec![0]));
    b.ide
        .cliquer(&mut b.m, Msg::Tailler(false, Taille::Points(200.0)));
    b.montrer();
    // Le bouton est né dans la carte, encore choisie à ce moment-là.
    assert!(
        option_ecrite(&b, &[0, 0], "écrit").is_some(),
        "{}",
        b.texte()
    );
    let (x, y) = b.emporter("Bouton Bouton", 80.0, 70.0);
    b.donner(Entree::Haut(x, y));
    assert!(
        option_ecrite(&b, &[0, 0], "gauche").is_some(),
        "{}",
        b.texte()
    );
    let carte = b.dans_la_page("Carte");
    let (x, y) = b.emporter("Bouton Bouton", 20.0, 240.0);
    b.donner(Entree::Haut(x, y));
    assert!(option_ecrite(&b, &[1], "gauche").is_some(), "{}", b.texte());
    assert_eq!(b.dans_la_page("Carte"), carte, "la carte garde sa place");
}

#[test]
fn le_code_du_dessin_se_voit_d_un_clic() {
    let mut b = Banc::dessin(&["Titre", "Bouton"]);
    assert!(!b.ide.code_visible());
    b.appuyer("Voir le code du dessin");
    assert_eq!(b.ide.onglet().unwrap().mode, Mode::Deux);
    let i = b.trouver(|e| e.noeud.genre == Genre::Editeur);
    assert!(b.m.elements[i].montre.l > 100.0);
    // L'élément choisi est montré dans le code, et le dessin garde le clavier.
    let i = b.trouver(|e| e.noeud.nom == "Titre Titre");
    let r = b.m.elements[i].montre;
    b.donner(Entree::Bas(r.x + 20.0, r.y + 10.0));
    b.donner(Entree::Haut(r.x + 20.0, r.y + 10.0));
    let cle = b.ide.onglet().unwrap().cle.clone();
    let d = &b.m.documents[&cle];
    let (de, a) = d.choix();
    assert_eq!(d.extrait(de, a), "Titre");
    let vise = b.m.focus.unwrap();
    let vise = b.trouver(|e| e.id == vise);
    assert_eq!(b.m.elements[vise].noeud.nom, "Titre Titre");
    // Ce qu'on déplace s'écrit sous les yeux.
    let (x, y) = b.emporter("Titre Titre", 40.0, 120.0);
    b.donner(Entree::Haut(x, y));
    assert!(b.m.documents[&cle].texte().contains("gauche="));
    b.appuyer("Masquer le code du dessin");
    assert!(!b.ide.code_visible());
}

#[test]
fn la_page_a_la_taille_de_la_fenetre() {
    let mut b = Banc::dessin(&[]);
    let taille = |b: &Banc| {
        let r =
            b.trouver(|e| e.noeud.nom == "Colonne" && e.noeud.actions & ecran::arbre::DEPOT != 0);
        (b.m.elements[r].montre.l, b.m.elements[r].montre.h)
    };
    assert_eq!(taille(&b), (960.0, 640.0));
    let i = b.trouver(|e| e.noeud.genre == Genre::Champ && e.noeud.nom == "Largeur de la fenêtre");
    b.cliquer(i);
    b.donner(Entree::Touche {
        touche: Touche::Lettre('a'),
        maj: false,
        ctrl: true,
    });
    // « 4 » et « 48 » ne sont pas encore des largeurs.
    b.ecrire("480");
    assert!(b.texte().contains("largeur=480"), "{}", b.texte());
    assert_eq!(taille(&b), (480.0, 640.0));
}

#[test]
fn chaque_element_change_de_taille_a_la_souris() {
    for genre in ["Bouton", "Champ", "Grille", "Carte", "Défilant", "Texte"] {
        let mut b = Banc::dessin(&[genre]);
        // Assez haute pour que le coin d'un élément qui remplit la page se voie.
        b.donner(Entree::Redimension(1280, 1000, 1.0));
        // Une largeur de départ : sinon l'élément remplit déjà la page.
        b.ide
            .cliquer(&mut b.m, Msg::Tailler(true, Taille::Points(120.0)));
        b.montrer();
        let avant = b.m.elements[b.reglable()].rect;
        assert_eq!(avant.l, 120.0, "{genre}");
        let (x, y) = b.etirer(80.0, 60.0);
        // La taille se voit avant que la souris se relève, le code attend.
        let pendant = b.m.elements[b.reglable()].rect;
        assert_eq!(pendant.l, 200.0, "{genre}");
        assert!(pendant.h > avant.h, "{genre}");
        assert_eq!(option_ecrite(&b, &[0], "largeur").as_deref(), Some("120"));
        b.donner(Entree::Haut(x, y));
        assert_eq!(option_ecrite(&b, &[0], "largeur").as_deref(), Some("200"));
        let h: f32 = option_ecrite(&b, &[0], "hauteur").unwrap().parse().unwrap();
        let apres = b.m.elements[b.reglable()].rect;
        assert_eq!((apres.l, apres.h), (200.0, h), "{genre} : {}", b.texte());
        // Un seul Ctrl+Z défait tout le geste.
        b.faire(Cmd::Annuler);
        assert_eq!(option_ecrite(&b, &[0], "largeur").as_deref(), Some("120"));
        assert_eq!(option_ecrite(&b, &[0], "hauteur"), None, "{genre}");
    }
}

#[test]
fn les_tailles_se_reglent_aussi_a_droite() {
    let mut b = Banc::dessin(&["Ligne", "Bouton"]);
    assert_eq!(b.ide.onglet().unwrap().choisi, vec![0, 0]);
    // Dans l'axe d'une ligne, remplir la place se dit « grandir ».
    b.appuyer("Largeur : Remplir");
    assert_eq!(option_ecrite(&b, &[0, 0], "grandir").as_deref(), Some("1"));
    b.appuyer("Hauteur : Remplir");
    assert_eq!(
        option_ecrite(&b, &[0, 0], "hauteur").as_deref(),
        Some("\"100%\"")
    );
    b.appuyer("Hauteur : Auto");
    assert_eq!(option_ecrite(&b, &[0, 0], "hauteur"), None);
    // Une mesure remplace la part de la place.
    b.appuyer("Largeur : Fixe");
    assert_eq!(option_ecrite(&b, &[0, 0], "grandir"), None);
    assert!(option_ecrite(&b, &[0, 0], "largeur").is_some());
    let i = b.trouver(|e| e.noeud.genre == Genre::Champ && e.noeud.nom == "Largeur");
    b.cliquer(i);
    b.donner(Entree::Touche {
        touche: Touche::Lettre('a'),
        maj: false,
        ctrl: true,
    });
    b.ecrire("50%");
    assert_eq!(
        option_ecrite(&b, &[0, 0], "largeur").as_deref(),
        Some("\"50%\"")
    );
    // Deux clics sur un bord rendent la taille automatique.
    let r = b.m.elements[b.reglable()].montre;
    let (x, y) = (r.x + r.l, r.y + r.h / 2.0);
    for _ in 0..2 {
        b.donner(Entree::Bas(x, y));
        b.donner(Entree::Haut(x, y));
    }
    assert_eq!(option_ecrite(&b, &[0, 0], "largeur"), None, "{}", b.texte());
}

#[test]
fn le_dessin_a_sa_boite_a_outils_et_ses_reglages() {
    let mut b = Banc::dessin(&["Carte", "Bouton"]);
    assert_eq!(b.ide.cote, Some(Cote::Elements));
    let place = |b: &Banc, cle: &str| {
        let i = b.trouver(|e| e.noeud.cle.as_deref() == Some(cle));
        b.m.elements[i].rect
    };
    let (boite, page, reglages) = (
        place(&b, "elements"),
        place(&b, "page"),
        place(&b, "reglages"),
    );
    assert!(boite.x + boite.l <= page.x && page.x + page.l <= reglages.x);
    for m in &dessin::MODELES {
        b.trouver(|e| e.noeud.cle.as_deref() == Some(m.genre) && e.noeud.genre == Genre::Bouton);
    }
    // Le chemin au-dessus de la page choisit le cadre autour.
    b.appuyer("Choisir Carte");
    assert_eq!(b.ide.onglet().unwrap().choisi, vec![0]);
    // Le panneau suit l'onglet : les fichiers à côté du code.
    b.ide.changer_mode(Mode::Code);
    assert_eq!(b.ide.cote, Some(Cote::Fichiers));
    b.ide.changer_mode(Mode::Dessin);
    b.montrer();
    let i = b.trouver(|e| e.noeud.nom == "Largeur des réglages");
    let (x, y) = b.centre(i);
    b.donner(Entree::Bas(x, y));
    b.donner(Entree::Souris(x - 30.0, y));
    b.donner(Entree::Haut(x - 30.0, y));
    assert_eq!(b.ide.largeur_reglages, 330.0);
}

/// Une image pleine, d'une seule couleur.
fn image_png(l: usize, h: usize, c: ecran::Couleur) -> Vec<u8> {
    ecran::png::encoder_image(&ecran::Image {
        largeur: l,
        hauteur: h,
        pixels: vec![c; l * h],
    })
}

#[test]
fn le_logo_se_pose_au_coin_de_la_fenetre() {
    let vert = ecran::Couleur(10, 200, 40, 255);
    let mut b = Banc::dessin(&["Titre"]);
    std::fs::write(b.dossier.join("logo.png"), image_png(48, 48, vert)).unwrap();
    std::fs::write(b.dossier.join("faux.png"), "pas une image").unwrap();
    // Au-dessus de la page, contre son bord gauche.
    let coin = b.trouver(|e| e.noeud.nom == "Choisir le logo de la fenêtre");
    let titre = b.trouver(|e| e.noeud.nom == "Titre Titre");
    let (coin, titre) = (b.m.elements[coin].montre, b.m.elements[titre].montre);
    assert!(coin.y + coin.h <= titre.y && coin.x <= titre.x);
    b.appuyer("Choisir le logo de la fenêtre");
    // Une image illisible est refusée, et la liste reste ouverte.
    b.appuyer("faux.png");
    let Some(Dialogue::Dossier { erreur, .. }) = &b.ide.dialogue else {
        panic!("la liste devrait rester");
    };
    assert!(erreur.contains("pas une image PNG"), "{erreur}");
    b.appuyer("logo.png");
    assert!(b.ide.dialogue.is_none());
    let attendu = "titre=\"Aperçu\", logo=\"logo.png\")";
    assert!(b.texte().contains(attendu), "{}", b.texte());
    // L'image est vraiment peinte.
    b.m.peindre();
    let (x, y) = b.centre(b.trouver(|e| e.noeud.nom == "Changer le logo de la fenêtre"));
    assert_eq!(b.m.toile.lire(x as usize, y as usize), vert);
    // Une image rangée ailleurs est copiée à côté du programme.
    let loin = b.dossier.join("ailleurs");
    std::fs::create_dir_all(&loin).unwrap();
    let programme = b.ide.onglet().unwrap().chemin.clone();
    let rouge = image_png(20, 10, ecran::Couleur(200, 0, 0, 255));
    std::fs::write(loin.join("logo.png"), &rouge).unwrap();
    assert_eq!(
        super::cadre::a_cote(&loin, &loin.join("logo.png"), &rouge),
        Ok("logo.png".into())
    );
    let chez = programme.parent().unwrap();
    std::fs::write(chez.join("logo.png"), image_png(4, 4, vert)).unwrap();
    let hors = std::env::temp_dir().join(format!("feron-logo-{}", std::process::id()));
    std::fs::create_dir_all(&hors).unwrap();
    std::fs::write(hors.join("logo.png"), &rouge).unwrap();
    b.ide.cliquer(&mut b.m, Msg::Logo(hors.join("logo.png")));
    b.montrer();
    assert!(b.texte().contains("logo=\"logo 2.png\""), "{}", b.texte());
    assert_eq!(std::fs::read(chez.join("logo 2.png")).unwrap(), rouge);
    std::fs::remove_dir_all(&hors).unwrap();
    // Le titre de la fenêtre, puis le retrait du logo.
    b.appuyer("Titre de la fenêtre");
    let i = b.trouver(|e| e.noeud.genre == Genre::Champ && e.noeud.nom == "Titre de la fenêtre");
    b.cliquer(i);
    b.touche(Touche::Fin);
    b.ecrire(" vert");
    assert!(b.texte().contains("titre=\"Aperçu vert\""), "{}", b.texte());
    b.appuyer("Retirer le logo");
    assert!(!b.texte().contains("logo="), "{}", b.texte());
    b.trouver(|e| e.noeud.nom == "Choisir le logo de la fenêtre");
    b.faire(Cmd::Annuler);
    assert!(b.texte().contains("logo=\"logo 2.png\""), "{}", b.texte());
    b.faire(Cmd::Verifier);
    b.attendre("la vérification", |b| b.ide.commande.is_none());
    assert!(b.ide.sortie.contains("terminé]"), "{}", b.ide.sortie);
}

#[test]
fn sans_dossier_l_ide_propose_d_en_ouvrir_un() {
    let b = Banc::nouveau(&[("a.fe", "a = 1\n")]);
    let mut m = Moteur::nouveau(1280, 800, 1.0, THEMES[0].clone()).unwrap();
    let mut ide = Ide::sans_dossier(feron(), std::env::temp_dir(), None);
    ide.retrouver(&mut m, &format!("recent={}\n", b.dossier.display()));
    let montrer = |ide: &mut Ide, m: &mut Moteur| {
        let vue = ide.vue();
        m.montrer(vue);
        ide.appliquer(m);
    };
    montrer(&mut ide, &mut m);
    assert!(!ide.ouvert && ide.entrees.is_empty());
    let montre = |m: &Moteur, nom: &str| {
        let mut tous = m.elements.iter();
        tous.any(|e| e.noeud.nom == nom || e.noeud.texte == nom)
    };
    assert!(montre(&m, "Créer un projet") && montre(&m, "Projets récents"));
    // Un dessin a besoin d'un dossier : il est demandé, puis le geste reprend.
    ide.faire(&mut m, Cmd::NouveauDessin);
    assert!(matches!(ide.dialogue, Some(Dialogue::Dossier { .. })));
    ide.dialogue = None;
    ide.cliquer(&mut m, Msg::Rouvrir(b.dossier.clone()));
    montrer(&mut ide, &mut m);
    assert!(ide.ouvert && montre(&m, "a.fe"));
    ide.faire(&mut m, Cmd::FermerDossier);
    montrer(&mut ide, &mut m);
    assert!(!ide.ouvert && !montre(&m, "a.fe"));
    assert_eq!(ide.recents, vec![b.dossier.clone()]);
}

#[test]
fn le_dossier_de_la_personne_n_est_pas_un_projet() {
    let maison = std::env::temp_dir().join("maison");
    for (d, attendu) in [
        (maison.clone(), true),
        (maison.join("Documents"), true),
        (maison.join("Documents").join("caisse"), false),
        (maison.join("caisse"), false),
    ] {
        assert_eq!(est_personnel(&d, Some(&maison)), attendu, "{d:?}");
    }
    let t = [
        ("", Some(Taille::Auto)),
        ("120", Some(Taille::Points(120.0))),
        ("50 %", Some(Taille::Part(0.5))),
        ("12.", None),
        ("abc", None),
    ];
    for (ecrit, attendu) in t {
        assert_eq!(taille_ecrite(ecrit), attendu, "{ecrit}");
    }
}

#[test]
fn ajouter_une_interface_a_un_programme() {
    let mut b = Banc::nouveau(&[("a.fe", "afficher(1)\n")]);
    b.ouvrir("a.fe");
    b.faire(Cmd::ModeSuivant);
    b.appuyer("Ajouter une interface");
    assert!(
        b.texte().starts_with("afficher(1)\n") || b.texte().contains("\nafficher(1)\n"),
        "{}",
        b.texte()
    );
    assert!(b.ide.onglet().unwrap().dessin.is_ok(), "{}", b.texte());
}

#[test]
fn les_onglets_reviennent() {
    let b = Banc::nouveau(&[("a.fe", "a = 1\n"), ("b.fe", "b = 1\n")]);
    let memoire = b.dossier.join("souvenir.txt");
    let mut m = Moteur::nouveau(900, 600, 1.0, THEMES[0].clone()).unwrap();
    let mut ide = Ide::nouveau(feron(), b.dossier.clone(), Some(memoire.clone()));
    ide.ouvrir(&mut m, &b.dossier.join("a.fe"));
    ide.ouvrir(&mut m, &b.dossier.join("b.fe"));
    ide.montrer_onglet(0);
    ide.theme = 2;
    ide.quitter();
    let souvenir = std::fs::read_to_string(memoire).unwrap();
    let mut neuf = Ide::nouveau(feron(), b.dossier.clone(), None);
    neuf.retrouver(&mut m, &souvenir);
    assert_eq!((neuf.onglets.len(), neuf.actif, neuf.theme), (2, 0, 2));
}

#[test]
fn les_blocs_replies_reviennent() {
    let texte = "si vrai:\n    x = 1\n    y = 2\nz = 3\nsi vrai:\n    t = 4\n";
    let mut b = Banc::nouveau(&[("a.fe", texte), ("b.fe", "si vrai:\n    x = 1\n")]);
    b.ouvrir("a.fe");
    b.placer(5, 0);
    b.faire(Cmd::Replier);
    b.ouvrir("b.fe");
    b.ide.vivre(&mut b.m);
    let memoire = b.dossier.join("souvenir.txt");
    b.ide.memoire = Some(memoire.clone());
    b.ide.retenir();
    let souvenir = std::fs::read_to_string(&memoire).unwrap();

    let rouvrir = |dossier: &Path| {
        let mut m = Moteur::nouveau(900, 600, 1.0, THEMES[0].clone()).unwrap();
        let mut ide = Ide::nouveau(feron(), dossier.to_path_buf(), None);
        ide.retrouver(&mut m, &souvenir);
        let plis = |o: &Onglet| m.documents[&o.cle].lignes_repliees();
        ide.onglets.iter().map(plis).collect::<Vec<_>>()
    };
    assert_eq!(rouvrir(&b.dossier), [vec![4], vec![]]);
    // Le fichier a changé entre-temps : ce qui n'est plus un bloc reste ouvert.
    std::fs::write(b.dossier.join("a.fe"), "x = 1\n").unwrap();
    assert_eq!(rouvrir(&b.dossier), [vec![], vec![]] as [Vec<usize>; 2]);
}

#[test]
fn la_palette_trouve_sans_accent() {
    let mut b = Banc::nouveau(&[("a.fe", "")]);
    b.faire(Cmd::Palette);
    b.ecrire("theme suivant");
    assert_eq!(b.ide.choix().len(), 1);
    b.touche(Touche::Entree);
    assert_eq!(b.ide.theme, SOMBRE + 1);
    // Depuis la recherche de fichiers, « > » mène aux commandes.
    b.faire(Cmd::OuvrirFichier);
    b.ecrire(">theme suivant");
    assert_eq!(b.ide.choix().len(), 1);
    b.touche(Touche::Echap);
    b.faire(Cmd::OuvrirFichier);
    b.ecrire("a.f");
    b.touche(Touche::Entree);
    assert_eq!(b.ide.onglet().unwrap().nom(), "a.fe");
}

#[test]
fn les_panneaux_se_reglent_a_la_souris() {
    let mut b = Banc::nouveau(&[("a.fe", "a = 1\n")]);
    b.ouvrir("a.fe");
    b.faire(Cmd::Bas);
    let mut tirer = |nom: &str, dx: f32, dy: f32| {
        let i = b.trouver(|e| e.noeud.nom == nom);
        let (x, y) = b.centre(i);
        b.donner(Entree::Bas(x, y));
        b.donner(Entree::Souris(x + dx, y + dy));
        b.donner(Entree::Haut(x + dx, y + dy));
        // Lâché, le trait ne suit plus.
        b.donner(Entree::Souris(x, y));
        (b.ide.largeur, b.ide.hauteur)
    };
    assert_eq!(tirer("Largeur du panneau", 60.0, 0.0).0, 320.0);
    assert_eq!(tirer("Largeur du panneau", -900.0, 0.0).0, LARGEUR.0);
    // Vers le haut, le panneau du bas grandit.
    assert_eq!(tirer("Hauteur du panneau", 0.0, -40.0).1, Some(280.0));
    // Un second clic sur une icône referme son panneau.
    b.appuyer("Fichiers");
    assert_eq!(b.ide.cote, None);
    b.appuyer("Débogueur");
    assert_eq!(b.ide.cote, Some(Cote::Debogueur));
}

#[test]
fn chaque_icone_demandee_existe() {
    let connue = |nom: &str| ecran::icones::ICONES.iter().any(|(n, _)| *n == nom);
    for m in dessin::MODELES {
        assert!(connue(m.genre), "{}", m.genre);
    }
    let mut b = Banc::nouveau(&[("a.fe", "fonction f():\n    renvoyer 1\n")]);
    b.ouvrir("a.fe");
    b.ide.bas = Some(Bas::Sortie);
    for c in [
        Cote::Fichiers,
        Cote::Elements,
        Cote::Recherche,
        Cote::Plan,
        Cote::Debogueur,
        Cote::Extensions,
    ] {
        b.ide.cote = Some(c);
        b.montrer();
        for e in &b.m.elements {
            assert!(e.noeud.icone.is_none_or(connue), "{:?}", e.noeud.icone);
            // Une icône seule ne se comprend pas sans son nom.
            let seule = e.noeud.genre == Genre::Bouton && e.noeud.texte.is_empty();
            assert!(!seule || !e.noeud.nom.is_empty(), "{:?}", e.noeud.icone);
        }
    }
}

#[test]
fn les_onglets_tiennent_sur_une_rangee() {
    let noms = ["a.fe", "b.fe", "c.fe"];
    let mut b = Banc::nouveau(&noms.map(|n| (n, "a = 1\n")));
    for n in noms {
        b.ouvrir(n);
    }
    b.montrer();
    let i = b.trouver(|e| e.noeud.cle.as_deref() == Some("onglets"));
    assert_eq!(b.m.elements[i].rect.h, 35.0);
}

#[test]
fn la_branche_se_lit_sans_git() {
    let b = Banc::nouveau(&[]);
    let git = b.dossier.join(".git");
    std::fs::create_dir_all(b.dossier.join("sous")).unwrap();
    std::fs::create_dir_all(&git).unwrap();
    std::fs::write(git.join("HEAD"), "ref: refs/heads/essai/un\n").unwrap();
    let lue = |d: &str| fichiers::branche(&b.dossier.join(d));
    assert_eq!(lue("sous").as_deref(), Some("essai/un"));
    // Une copie de travail renvoie ailleurs.
    std::fs::write(b.dossier.join("sous/.git"), "gitdir: ../.git\n").unwrap();
    std::fs::write(git.join("HEAD"), "0123456789abcdef\n").unwrap();
    assert_eq!(lue("sous").as_deref(), Some("0123456"));
}

#[test]
fn un_fichier_qui_n_est_pas_du_texte_reste_intact() {
    let mut b = Banc::nouveau(&[]);
    let chemin = b.dossier.join("image.bin");
    std::fs::write(&chemin, [0xff, 0xfe, 0, 1]).unwrap();
    assert!(!b.ide.ouvrir(&mut b.m, &chemin));
    assert!(b.ide.onglets.is_empty() && b.ide.message.contains("UTF-8"));
}

#[test]
fn le_terminal_execute_de_vraies_commandes() {
    let mut b = Banc::nouveau(&[("somme.fe", "afficher(40 + 2)\nafficher(1 / 0)\n")]);
    let ecrit = |b: &Banc| b.ide.terminaux.first().map_or("", |t| &t.texte).to_string();
    b.faire(Cmd::Terminal);
    b.attendre("l'invite", |b| ecrit(b).contains("PS "));
    // Le clavier est déjà dans le terminal, et `feron` y est toujours trouvé.
    b.ecrire("feron somme.fe\n");
    b.attendre("le résultat", |b| {
        ecrit(b).contains("\n42\n") && ecrit(b).contains("ligne 2")
    });
    // Une touche de la fenêtre reste à la fenêtre.
    b.ecrire("$x = 'abc'");
    b.touche(Touche::Retour);
    b.touche(Touche::Retour);
    b.ecrire("d'; \"[$x]\"\n");
    b.attendre("la correction", |b| ecrit(b).contains("[abd]"));
    // Un second terminal ne se mélange pas au premier.
    b.faire(Cmd::NouveauTerminal);
    assert_eq!((b.ide.terminaux.len(), b.ide.terminal), (2, 1));
    b.faire(Cmd::Terminal);
    assert_eq!(b.ide.bas, None);
    b.faire(Cmd::Terminal);
    b.appuyer("Fermer ce terminal et ce qu'il exécute");
    assert_eq!((b.ide.terminaux.len(), b.ide.terminal), (1, 0));
    // « exit » ferme le dernier, et le panneau avec lui.
    b.ecrire("exit\n");
    b.attendre("la fermeture", |b| b.ide.terminaux.is_empty());
    assert_eq!(b.ide.bas, None);
}

/// Un projet sous Git, avec une première version. L'auteur est donné ici :
/// l'essai ne dépend pas des réglages de la machine.
fn sous_git(fichiers: &[(&str, &str)]) -> Banc {
    let mut b = Banc::nouveau(fichiers);
    for a in [
        &["init", "-q", "-b", "principale"][..],
        &["config", "user.name", "Essai"],
        &["config", "user.email", "essai@exemple.test"],
        &["config", "core.autocrlf", "false"],
        &["config", "commit.gpgsign", "false"],
        &["add", "-A"],
        &["commit", "-q", "-m", "départ"],
    ] {
        lire_git(&b, a);
    }
    // L'IDE relit le dossier de temps en temps ; ici, sans attendre.
    b.ide.relire_le_dossier();
    b.montrer();
    b
}

fn lire_git(b: &Banc, a: &[&str]) -> String {
    let s = std::process::Command::new("git")
        .args(a)
        .current_dir(&b.dossier)
        .output()
        .unwrap();
    assert!(
        s.status.success(),
        "{a:?} : {}",
        String::from_utf8_lossy(&s.stderr)
    );
    String::from_utf8_lossy(&s.stdout).trim().to_string()
}

fn changes(b: &Banc) -> Vec<(String, char, bool)> {
    match &b.ide.depot {
        git::Depot::Pret(e) => (e.changes.iter())
            .map(|c| (c.chemin.clone(), c.sorte, c.prepare))
            .collect(),
        _ => Vec::new(),
    }
}

#[test]
fn garder_une_version_avec_git() {
    let mut b = sous_git(&[("a.fe", "x = 1\ny = 2\n"), ("b.fe", "z = 3\n")]);
    b.ouvrir("a.fe");
    b.attendre("la version gardée", |b| {
        b.ide.onglet().unwrap().base.is_some()
    });
    assert!(b.ide.onglet().unwrap().touchees.is_empty());
    // Une ligne changée se marque pendant la frappe, avant d'enregistrer.
    b.placer(1, 0);
    b.ecrire("neuf = 5\n");
    assert_eq!(b.ide.onglet().unwrap().touchees, [1]);
    b.faire(Cmd::Enregistrer);
    std::fs::write(b.dossier.join("été [1].fe"), "e = 1\n").unwrap();
    b.faire(Cmd::Git);
    b.attendre("les changements", |b| changes(b).len() == 2);
    // La différence, puis le retour au code.
    b.appuyer("Voir ce qui a changé dans a.fe, modifié");
    b.attendre("la différence", |b| b.ide.difference.is_some());
    let d = b.ide.difference.clone().unwrap();
    assert_eq!(
        (d.texte.as_str(), &d.lignes[..]),
        ("x = 1\nneuf = 5\ny = 2", &[(1, true)][..])
    );
    b.touche(Touche::Echap);
    assert_eq!(b.ide.difference, None);
    // Seul ce qui est préparé entre dans la version, même avec un nom à crochets.
    b.appuyer("Préparer « été [1].fe »");
    b.attendre("la préparation", |b| changes(b).iter().any(|c| c.2));
    b.faire(Cmd::GarderVersion);
    assert!(b.ide.message.contains("en une ligne"), "{}", b.ide.message);
    let i = b.trouver(|e| e.noeud.cle.as_deref() == Some("message-de-version"));
    b.cliquer(i);
    b.ecrire("L'été arrive");
    b.touche(Touche::Entree);
    b.attendre("la version", |b| {
        b.ide.message.starts_with("Version gardée")
    });
    assert_eq!(lire_git(&b, &["log", "-1", "--format=%s"]), "L'été arrive");
    b.attendre("le reste", |b| changes(b) == [("a.fe".into(), 'M', false)]);
    assert_eq!(b.ide.message_de_version, "");
    // Sans rien de préparé, tout entre dans la version.
    let i = b.trouver(|e| e.noeud.cle.as_deref() == Some("message-de-version"));
    b.cliquer(i);
    b.ecrire("le reste");
    b.appuyer("Tout garder dans une version");
    b.attendre("la seconde version", |b| {
        matches!(b.ide.depot, git::Depot::Pret(_)) && changes(b).is_empty()
    });
    assert_eq!(lire_git(&b, &["status", "--porcelain"]), "");
    assert_eq!(lire_git(&b, &["rev-list", "--count", "HEAD"]), "3");
}

#[test]
fn changer_de_branche() {
    let mut b = sous_git(&[("a.fe", "x = 1\n"), ("b.fe", "y = 2\n")]);
    let sur = |b: &Banc, nom: &str| b.ide.branche.as_deref() == Some(nom);
    b.ouvrir("b.fe");
    b.ecrire("# ");
    // Créer une branche depuis la barre du bas ; un onglet pas enregistré reste.
    b.appuyer("Branche principale : en changer");
    b.attendre("les branches", |b| b.ide.choix().len() == 2);
    b.ecrire("Ma nouveauté");
    assert_eq!(b.ide.choix()[0].0, "Créer la branche « Ma-nouveauté »");
    b.touche(Touche::Entree);
    b.attendre("la branche", |b| b.ide.message.contains("nouvelle branche"));
    assert!(sur(&b, "Ma-nouveauté"));
    assert_eq!((b.texte(), b.lire("b.fe")), ("# y = 2\n", "y = 2\n".into()));
    b.faire(Cmd::Annuler);
    b.faire(Cmd::Annuler);
    assert!(!b.ide.onglet().unwrap().modifie());
    // Un nom déjà pris se dit, sans rien changer.
    b.faire(Cmd::NouvelleBranche);
    b.ecrire("principale\n");
    b.attendre("le refus", |b| b.ide.message.contains("existe déjà"));
    std::fs::write(b.dossier.join("a.fe"), "x = 10\n").unwrap();
    std::fs::write(b.dossier.join("neuf.fe"), "n = 1\n").unwrap();
    lire_git(&b, &["add", "-A"]);
    lire_git(&b, &["commit", "-q", "-m", "suite"]);
    b.ouvrir("neuf.fe");
    b.ouvrir("a.fe");
    b.ecrire("z = 0\n");
    // Revenir : l'IDE enregistre d'abord, puis Git protège le changement.
    let revenir = |b: &mut Banc| {
        b.faire(Cmd::Branches);
        b.attendre("les branches", |b| b.ide.choix().len() == 3);
        b.ecrire("princ");
        b.touche(Touche::Entree);
    };
    revenir(&mut b);
    assert!(matches!(
        b.ide.dialogue,
        Some(Dialogue::ChangerDeBranche(_))
    ));
    b.appuyer("Enregistrer et changer");
    b.attendre("la protection", |b| {
        b.ide.message.starts_with("Branche inchangée")
    });
    assert!(b.ide.sortie.contains("  a.fe\n"), "{}", b.ide.sortie);
    assert!(sur(&b, "Ma-nouveauté"));
    assert_eq!(b.lire("a.fe"), "z = 0\nx = 10\n");
    // Une fois gardé, tout suit : le texte ouvert, et l'onglet qui n'existe plus.
    lire_git(&b, &["commit", "-q", "-a", "-m", "gardé"]);
    revenir(&mut b);
    b.attendre("le retour", |b| b.ide.message.starts_with("Vous êtes sur"));
    assert!(sur(&b, "principale"));
    let noms: Vec<String> = b.ide.onglets.iter().map(Onglet::nom).collect();
    assert_eq!(noms, ["b.fe", "a.fe"]);
    assert_eq!(b.texte(), "x = 1\n");
    assert!(b.ide.onglets.iter().all(|o| !o.modifie() && !o.conflit));
    assert!(b.ide.message.contains("principale"), "{}", b.ide.message);
}

#[test]
fn l_arbre_montre_ce_qui_a_change() {
    let mut b = sous_git(&[("a.fe", "x = 1\n"), ("b.fe", "y = 2\n")]);
    let projet = b.dossier.join("projet");
    std::fs::create_dir_all(projet.join("été")).unwrap();
    std::fs::write(projet.join("c.fe"), "z = 3\n").unwrap();
    std::fs::write(projet.join("été/d.fe"), "t = 4\n").unwrap();
    lire_git(&b, &["add", "-A"]);
    lire_git(&b, &["commit", "-q", "-m", "suite"]);
    std::fs::write(projet.join("été/d.fe"), "t = 5\n").unwrap();
    std::fs::write(projet.join("neuf.fe"), "").unwrap();
    std::fs::write(b.dossier.join("b.fe"), "y = 3\n").unwrap();
    b.faire(Cmd::Git);
    b.attendre("les changements", |b| changes(b).len() == 3);
    let signe = |b: &Banc, nom: &str| b.ide.signe(&b.dossier.join(nom));
    assert_eq!(signe(&b, "a.fe"), None);
    assert_eq!(signe(&b, "b.fe"), Some('M'));
    // Un changement l'emporte sur un ajout dans la couleur d'un dossier.
    assert_eq!(signe(&b, "projet"), Some('M'));
    assert_eq!(signe(&b, "projet/neuf.fe"), Some('?'));
    b.ide.cote = Some(Cote::Fichiers);
    b.ide.relire_le_dossier();
    b.montrer();
    b.trouver(|e| e.noeud.texte == "M");
    b.trouver(|e| e.noeud.texte == "•");
    // Un dossier au milieu du dépôt garde les bons noms.
    b.ide.changer_dossier(projet.clone());
    b.faire(Cmd::Git);
    b.attendre("les changements du sous-dossier", |b| {
        b.ide.signe(&projet.join("neuf.fe")) == Some('?')
    });
    assert_eq!(b.ide.signe(&projet.join("été")), Some('M'));
    assert_eq!(b.ide.signe(&projet.join("c.fe")), None);
}

#[test]
fn replier_les_blocs() {
    let texte = "si vrai:\n    x = 1\n    y = 2\nz = 3\n";
    let mut b = Banc::nouveau(&[("a.fe", texte)]);
    b.ouvrir("a.fe");
    let plis = |b: &Banc| b.m.documents[&b.ide.onglet().unwrap().cle].plis();
    b.placer(2, 4);
    b.faire(Cmd::Replier);
    assert_eq!((plis(&b), b.ide.place), (1, (0, 8)));
    // Bas saute le bloc ; écrire ailleurs le laisse replié et le texte entier.
    b.touche(Touche::Bas);
    assert_eq!(b.ide.place.0, 3);
    b.touche(Touche::Fin);
    b.ecrire("0");
    assert_eq!(b.texte(), texte.replace("z = 3", "z = 30"));
    assert_eq!(plis(&b), 1);
    // Aller à une ligne cachée la montre.
    b.placer(1, 0);
    assert_eq!((plis(&b), b.ide.place), (0, (1, 0)));
    b.faire(Cmd::ToutReplier);
    assert_eq!(plis(&b), 1);
    b.faire(Cmd::ToutDeplier);
    assert_eq!(plis(&b), 0);
    // Le chevron, juste avant le texte ; un clic plus à gauche pose un point.
    b.placer(0, 0);
    let (bord, y, h) = b.ide.curseur;
    let y = y + h / 2.0;
    for (x, attendu) in [
        (bord - 10.0, (1, 0)),
        (bord - 10.0, (0, 0)),
        (bord - 50.0, (0, 1)),
    ] {
        b.donner(Entree::Bas(x, y));
        b.donner(Entree::Haut(x, y));
        let points: usize = b.ide.points.values().map(BTreeSet::len).sum();
        assert_eq!((plis(&b), points), attendu);
    }
}

#[test]
fn un_projet_sans_versions_peut_en_garder() {
    let mut b = Banc::nouveau(&[("a.fe", "x = 1\n")]);
    b.faire(Cmd::Git);
    b.attendre("la réponse de Git", |b| {
        matches!(b.ide.depot, git::Depot::Aucun(_))
    });
    b.appuyer("Garder les versions de ce projet");
    b.attendre("le dépôt", |b| {
        changes(b) == [("a.fe".into(), '?', false)]
    });
}

/// Images de l'IDE, pour la regarder sans l'ouvrir :
/// `FERON_IMAGES=dossier cargo test --features bureau --bin feron images`.
#[test]
fn images() {
    let Some(sortie) = std::env::var_os("FERON_IMAGES").map(PathBuf::from) else {
        return;
    };
    let source = "# Une facture, au centime près.\nfonction total(prix, nombre):\n    renvoyer prix * nombre\n\n\npour chaque n dans intervalle(1, 4):\n    afficher(f\"{n} : {total(12.5, n)}\")\n";
    let vue = "depuis écran importer Bouton, Carte, Champ, Colonne, Ligne, Titre, lancer\n\n\nfonction vue(valeurs, gestes):\n    renvoyer Colonne(\n        Titre(\"Nouveau client\"),\n        Carte(\n            Champ(\"Nom\", valeurs.obtenir(\"Nom\", \"\"), gestes.obtenir(\"Nom\")),\n            Ligne(\n                Bouton(\"Enregistrer\", gestes.obtenir(\"Enregistrer\"), variante=\"principal\"),\n                Bouton(\"Annuler\", gestes.obtenir(\"Annuler\")),\n                espace=12,\n            ),\n        ),\n        espace=12,\n        intérieur=24,\n    )\n\n\nsi __name__ == \"__main__\":\n    lancer(fonction(): vue({}, {}), titre=\"Clients\")\n";
    let mut b = Banc::nouveau(&[
        ("facture.fe", source),
        ("client.fe", vue),
        ("lisez-moi.txt", "Bonjour\n"),
    ]);
    let mut heure = 1e7;
    let mut garder = |b: &mut Banc, nom: &str| {
        for _ in 0..2 {
            heure += 1e6;
            b.m.avancer(heure);
            b.montrer();
        }
        b.m.peindre();
        std::fs::write(
            sortie.join(format!("{nom}.png")),
            ecran::png::encoder(&b.m.toile),
        )
        .unwrap();
    };
    garder(&mut b, "1-accueil");
    let (dossier, recents) = (b.dossier.clone(), b.ide.recents.clone());
    b.ide.recents.push(dossier.join("caisse"));
    b.faire(Cmd::FermerDossier);
    garder(&mut b, "1-sans-dossier");
    b.ide.cliquer(&mut b.m, Msg::Rouvrir(dossier));
    b.ide.recents = recents;
    b.montrer();
    b.faire(Cmd::Terminal);
    b.attendre("l'invite", |b| b.ide.terminaux[0].texte.contains("PS "));
    b.ecrire("feron facture.fe\n");
    b.attendre("la facture", |b| b.ide.terminaux[0].texte.contains("37"));
    b.ecrire("Write-Host 'Bon' -ForegroundColor Green; feron absent.fe\n");
    b.attendre("l'erreur", |b| {
        b.ide.terminaux[0].texte.matches("PS ").count() > 2
    });
    b.ouvrir("facture.fe");
    garder(&mut b, "0-terminal");
    b.faire(Cmd::FermerOnglet);
    b.faire(Cmd::Terminal);
    let mut g = sous_git(&[("facture.fe", source), ("client.fe", vue)]);
    g.ouvrir("facture.fe");
    g.attendre("la version gardée", |b| {
        b.ide.onglet().unwrap().base.is_some()
    });
    g.placer(2, 0);
    g.ecrire("    exige prix >= 0\n");
    g.faire(Cmd::Enregistrer);
    std::fs::write(g.dossier.join("notes.txt"), "à faire\n").unwrap();
    g.faire(Cmd::Git);
    g.attendre("les changements", |b| changes(b).len() == 2);
    garder(&mut g, "0-versions");
    g.faire(Cmd::Cote);
    g.faire(Cmd::Cote);
    garder(&mut g, "0-arbre");
    lire_git(&g, &["branch", "calcul-de-la-tva"]);
    lire_git(&g, &["branch", "essais/remise"]);
    g.faire(Cmd::Branches);
    g.attendre("les branches", |b| b.ide.choix().len() == 4);
    garder(&mut g, "0-branches");
    g.touche(Touche::Echap);
    g.faire(Cmd::Git);
    let long: String = (1..30)
        .map(|n| format!("        x{n} = [n, (n, {n})]\n"))
        .collect();
    let mut t = Banc::nouveau(&[
        (
            "long.fe",
            &format!("classe Facture:\n    fonction total(soi, n):\n{long}"),
        ),
        ("facture.fe", source),
        ("client.json", "{}"),
        ("ventes.csv", "a;b\n"),
        ("logo.png", ""),
        ("lisez.md", "# A\n"),
    ]);
    t.ouvrir("long.fe");
    t.placer(26, 13);
    t.faire(Cmd::Bas);
    t.placer(26, 13);
    for _ in 0..4 {
        t.faire(Cmd::MotSuivant);
    }
    garder(&mut t, "0-blocs");
    t.ouvrir("facture.fe");
    t.faire(Cmd::ToutReplier);
    let i = t.trouver(|e| e.noeud.genre == Genre::Editeur);
    let (x, y) = t.centre(i);
    t.donner(Entree::Souris(x, y));
    garder(&mut t, "0-plis");
    g.appuyer("Modifier");
    garder(&mut g, "0-menu");
    g.touche(Touche::Echap);
    g.appuyer("Voir ce qui a changé dans facture.fe, modifié");
    g.attendre("la différence", |b| b.ide.difference.is_some());
    garder(&mut g, "0-difference");
    b.ouvrir("facture.fe");
    b.placer(7, 0);
    b.ecrire("tot");
    b.attendre("la liste", |b| b.ide.completion.is_some());
    garder(&mut b, "2-suites");
    b.touche(Touche::Echap);
    b.faire(Cmd::Annuler);
    b.faire(Cmd::Annuler);
    b.faire(Cmd::Annuler);
    b.placer(2, 0);
    b.faire(Cmd::PointArret);
    b.faire(Cmd::Deboguer);
    b.attendre("l'arrêt", |b| {
        b.ide.seance.as_ref().is_some_and(|s| {
            s.arrete && !s.variables.is_empty() && !s.variables[0].enfants.is_empty()
        })
    });
    garder(&mut b, "3-debogueur");
    b.faire(Cmd::Arreter);
    b.attendre("la fin", |b| b.ide.seance.is_none());
    garder(&mut b, "4-sortie");
    b.faire(Cmd::Palette);
    garder(&mut b, "5-palette");
    b.touche(Touche::Echap);
    b.ide.bas = None;
    b.ouvrir("client.fe");
    b.ide.changer_mode(Mode::Dessin);
    b.ide.onglets[1].choisi = vec![1, 1, 0];
    garder(&mut b, "6-dessin");
    std::fs::write(b.dossier.join("logo.png"), include_bytes!("icone-64.png")).unwrap();
    b.appuyer("Choisir le logo de la fenêtre");
    garder(&mut b, "6-choix-du-logo");
    b.appuyer("logo.png");
    b.appuyer("Titre de la fenêtre");
    garder(&mut b, "6-logo");
    // Les images suivantes restent comme avant.
    b.faire(Cmd::Annuler);
    b.ide.onglets[1].choisi = vec![1, 1, 1];
    b.montrer();
    let (x, y) = b.etirer(38.0, 0.0);
    garder(&mut b, "6-tailler");
    b.touche(Touche::Echap);
    b.donner(Entree::Haut(x, y));
    b.ide.onglets[1].choisi = vec![1, 1, 0];
    b.ide.changer_mode(Mode::Deux);
    garder(&mut b, "7-les-deux");
    // Un élément suit la souris, puis reste où elle le lâche.
    b.ide.changer_mode(Mode::Dessin);
    b.montrer();
    let (x, y) = b.emporter("Bouton Annuler", 150.0, 190.0);
    garder(&mut b, "7-libre-pendant");
    b.donner(Entree::Haut(x, y));
    let (x, y) = b.emporter("Bouton Enregistrer", 260.0, 150.0);
    b.donner(Entree::Haut(x, y));
    garder(&mut b, "7-libre");
    b.ide.changer_mode(Mode::Deux);
    b.ide.cliquer(&mut b.m, Msg::Piece(vec![2]));
    b.montrer();
    garder(&mut b, "7-libre-code");
    b.faire(Cmd::Annuler);
    b.faire(Cmd::Annuler);
    b.ide.onglets[1].choisi = vec![1, 1, 0];
    b.ouvrir("facture.fe");
    b.ide.bas = Some(Bas::Problemes);
    for (i, t) in THEMES.iter().enumerate() {
        b.ide.theme = i;
        garder(&mut b, &format!("8-{}", t.nom));
    }
    b.ide.bas = None;
    b.ide.theme = SOMBRE;
    b.placer(7, 0);
    b.ide.poser_une_suite(
        &b.m,
        "toujours à_payer = total(12.5, 3)\nsi à_payer > 30:\n    pourquoi à_payer",
    );
    garder(&mut b, "4-suite");
    b.placer(2, 0);
    b.ide
        .poser_une_suite(&b.m, "    exige prix >= 0\n    exige nombre >= 0");
    b.ide.basculer_le_souffleur();
    b.ide.greffes = Some(b.dossier.join(".extensions"));
    b.ide.theme = SOMBRE;
    b.faire(Cmd::Extensions);
    b.appuyer("Installer l'extension Compter les mots");
    garder(&mut b, "9-extensions");
    b.appuyer("Installer l'extension Claude Code");
    garder(&mut b, "9-installer");
    b.ide.absents.clear();
    garder(&mut b, "9-converser");
    use conversation::Propos;
    let c = b.ide.causerie.as_mut().unwrap();
    c.fil = vec![
        Propos::Moi("Ajoute la TVA à ce programme.".into()),
        Propos::Geste("Lit facture.fe".into(), Some("facture.fe".into())),
        Propos::Lui("La fonction `total` donne un prix **sans taxe**. En voici une qui l'ajoute :\n\n```feron\nfonction ttc(prix, nombre, taux=0.2):\n    renvoyer total(prix, nombre) * (1 + taux)\n```\n\nTrois choses à savoir :\n\n- le taux se change à l'appel ;\n- `total` reste comme avant ;\n- la boucle peut appeler `ttc`.".into()),
        Propos::Moi("Vas-y".into()),
        Propos::Geste("Modifie facture.fe".into(), Some("facture.fe".into())),
    ];
    c.mode = 1;
    c.saisie = "Puis montre le total de la facture,\nsur une dernière ligne.".into();
    garder(&mut b, "9-conversation");
    b.ide.causerie_visible = false;
    b.ide.cote = Some(Cote::Fichiers);
    b.ouvrir("client.fe");
    b.appuyer("Bouton Annuler");
    garder(&mut b, "7-proposer");
    b.appuyer("Vider « Nom »");
    b.appuyer("Bouton Enregistrer");
    b.appuyer("Montrer « Nom » dans « Nouveau client »");
    garder(&mut b, "7-agir");
    b.ide.causerie_visible = true;
    b.ide.bas = Some(Bas::Sortie);
    b.m.recevoir(Entree::Redimension(1280, 681, 1.0));
    b.donner(Entree::Souris(1.0, 1.0));
    garder(&mut b, "7-tout");
}

/// Le dessin, la sortie et la conversation ouverts dans une petite fenêtre.
#[test]
fn rien_ne_deborde_dans_une_petite_fenetre() {
    let mut b = Banc::avec_un_assistant();
    b.ouvrir("a.fe");
    b.faire(Cmd::ModeSuivant);
    b.appuyer("Ajouter une interface");
    b.ide.cliquer(&mut b.m, Msg::Palette("Bouton"));
    b.ide.changer_mode(Mode::Deux);
    b.ide.bas = Some(Bas::Sortie);
    b.faire(Cmd::Conversation);
    assert!(b.ide.causerie_visible);
    for haut in [681, 560] {
        b.m.recevoir(Entree::Redimension(1100, haut, 1.0));
        b.donner(Entree::Souris(1.0, 1.0));
        let zones = b.trouver(|e| e.noeud.cle.as_deref() == Some("zones"));
        let fin = |r: ecran::toile::Rect| r.y + r.h;
        let limite = fin(b.m.elements[zones].rect);
        let mut reste = vec![zones];
        while let Some(i) = reste.pop() {
            let e = &b.m.elements[i];
            let vu = e.rect.commun(&e.coupe);
            assert!(
                vu.vide() || fin(vu) <= limite + 0.5,
                "« {} {} » descend à {}, au lieu de {limite}",
                e.noeud.nom,
                e.noeud.texte,
                fin(vu)
            );
            reste.extend(&e.enfants);
        }
        let liste = b.trouver(|e| e.noeud.texte == "Quand on clique");
        assert!(!b.m.elements[liste].coupe.vide());
    }
}

// -------------------------------------------------------------- Extensions

impl Banc {
    /// Un banc dont l'IDE garde ses extensions dans son dossier d'essai.
    fn avec_extensions(fichiers: &[(&str, &str)]) -> Self {
        let mut b = Self::nouveau(fichiers);
        b.ide.greffes = Some(b.dossier.join("mes-extensions"));
        b.faire(Cmd::Extensions);
        b
    }

    /// Écrit une extension dont le programme Feron est donné.
    fn poser_une_extension(&self, nom: &str, description: &str, programme: &str) -> PathBuf {
        let d = self.dossier.join(nom);
        std::fs::create_dir_all(&d).unwrap();
        std::fs::write(d.join("extension.json"), description).unwrap();
        std::fs::write(d.join("p.fe"), programme).unwrap();
        d
    }

    /// Clique sur une commande d'extension : son titre porte parfois son nom.
    fn lancer(&mut self, nom: &str) {
        let i = self.trouver(|e| e.noeud.nom == nom && e.noeud.actions != 0);
        self.cliquer(i);
    }

    /// Donne l'accord que demande une question.
    fn accorder(&mut self) {
        let accord = |e: &Element| e.noeud.variante == "principal" && e.noeud.nom != "Exécuter";
        let i = self.m.elements.iter().rposition(accord).unwrap();
        self.cliquer(i);
    }
}

#[test]
fn le_catalogue_se_lit_et_ses_programmes_existent() {
    let c = extensions::catalogue();
    assert_eq!(c.len(), 3);
    let b = Banc::avec_extensions(&[]);
    let racine = b.ide.greffes.clone().unwrap();
    for e in &c {
        extensions::installer(&e.id, &racine).unwrap();
        // Une seconde fois : déjà là, et rien n'est écrasé.
        assert!(extensions::installer(&e.id, &racine).is_err());
    }
    let (bonnes, refus) = extensions::installees(&racine);
    assert_eq!((bonnes.len(), refus.len()), (3, 0), "{refus:?}");
    let claude = &bonnes[0];
    assert_eq!(claude.nom, "Claude Code");
    // On lui parle dans un panneau ; au départ, il ne fait que lire.
    let c = claude.conversation.as_ref().unwrap();
    assert_eq!((c.modes.len(), c.modes[0].nom.as_str()), (2, "Lire"));
    assert_eq!(c.modes[0].arguments, ["--tools", "Read,Grep,Glob"]);
    assert!(claude.ordres.iter().all(|o| o.demande.is_none()));
}

#[test]
fn une_extension_remplace_le_texte_choisi() {
    let mut b = Banc::avec_extensions(&[("a.txt", "titre\npomme\nécole\nabri\nfin\n")]);
    b.ouvrir("a.txt");
    b.appuyer("Installer l'extension Trier les lignes");
    let cle = b.ide.onglets[0].cle.clone();
    b.m.modifier(&cle, |d| d.choisir((1, 0), (3, 4)));
    b.lancer("Trier les lignes");
    let prete = b.ide.deposes[0].0 .0.clone();
    b.attendre("le tri", |b| b.ide.commande.is_none());
    // Le texte prêté à l'extension ne reste pas sur le disque.
    b.ide.vivre(&mut b.m);
    assert!(b.ide.deposes.is_empty() && !prete.exists());
    assert_eq!(b.texte(), "titre\nabri\nécole\npomme\nfin\n");
    // Le geste s'annule comme une frappe.
    b.faire(Cmd::Annuler);
    assert_eq!(b.texte(), "titre\npomme\nécole\nabri\nfin\n");
}

#[test]
fn une_extension_ecrit_dans_la_sortie() {
    let mut b = Banc::avec_extensions(&[("a.txt", "un deux\ntrois\n")]);
    b.ouvrir("a.txt");
    b.appuyer("Installer l'extension Compter les mots");
    // Ses commandes sont aussi dans la palette, après celles de l'IDE.
    b.faire(Cmd::Palette);
    b.ecrire("compter les mots");
    assert_eq!(b.ide.choix().len(), 1);
    b.touche(Touche::Entree);
    b.attendre("le compte", |b| b.ide.commande.is_none());
    for t in ["Lignes : 2", "Mots : 3", "Lettres : 11"] {
        assert!(b.ide.sortie.contains(t), "{}", b.ide.sortie);
    }
}

#[test]
fn une_extension_demande_puis_transmet_sans_rien_interpreter() {
    let mut b = Banc::avec_extensions(&[("a.fe", "a = 1\n")]);
    let d = b.poser_une_extension(
        "Echo",
        r#"{"nom": "Écho", "commandes": [{"nom": "Répéter", "programme": "p.fe",
            "arguments": ["Demande : {question}", "{dossier}"], "demande": "Quoi ?"}]}"#,
        "importer programme\npour a dans programme.arguments():\n    afficher(\"<\" + a + \">\")\n",
    );
    b.ouvrir("a.fe");
    b.ide.proposer_le_dossier(&d).unwrap();
    b.montrer();
    // Rien n'est copié avant l'accord.
    assert!(b.ide.extensions.is_empty());
    b.accorder();
    assert_eq!(b.ide.extensions[0].id, "echo");
    b.lancer("Répéter");
    // Une demande vide ne part pas.
    b.touche(Touche::Entree);
    assert!(b.ide.commande.is_none() && b.ide.dialogue.is_some());
    b.ecrire("\"x\" & {dossier} --aide");
    b.touche(Touche::Entree);
    b.attendre("la réponse", |b| b.ide.commande.is_none());
    assert!(
        b.ide
            .sortie
            .contains("<Demande : \"x\" & {dossier} --aide>"),
        "{}",
        b.ide.sortie
    );
    assert!(b.ide.sortie.contains(&format!("<{}>", b.dossier.display())));
}

#[test]
fn un_script_en_fenetre_ne_recoit_aucun_ordre_cache() {
    let essayer = |programme: &str, argument: &str| {
        extensions::sans_danger_pour_un_script(Path::new(programme), &[argument.into()])
    };
    for signe in ["&", "|", "<", ">", "^", "%", "!", "\"", "\n"] {
        let nom = format!("a{signe}calc.fe");
        assert!(essayer("outil.cmd", &nom).is_err(), "{nom}");
        assert!(essayer("OUTIL.BAT", &nom).is_err(), "{nom}");
        // Un vrai programme reçoit ses arguments tels quels.
        assert!(essayer("outil.exe", &nom).is_ok(), "{nom}");
    }
    assert!(essayer("outil.cmd", "D:\\Mes Projets\\été.fe").is_ok());
}

#[test]
fn un_echec_ne_touche_pas_au_texte() {
    let mut b = Banc::avec_extensions(&[("a.txt", "un\n")]);
    let d = b.poser_une_extension(
        "casse",
        r#"{"nom": "Casse", "commandes": [{"nom": "Casser", "programme": "p.fe",
            "arguments": ["{texte}"], "résultat": "remplacer"}]}"#,
        "afficher(\"à moitié\")\nafficher(1 / 0)\n",
    );
    b.ouvrir("a.txt");
    extensions::copier(&d, b.ide.greffes.as_ref().unwrap()).unwrap();
    b.ide.relire_les_extensions();
    b.montrer();
    b.lancer("Casser");
    b.attendre("l'échec", |b| b.ide.commande.is_none());
    assert_eq!(b.texte(), "un\n");
    assert!(b.ide.sortie.contains("division"), "{}", b.ide.sortie);
}

#[test]
fn une_extension_incomplete_est_refusee() {
    let b = Banc::avec_extensions(&[]);
    let racine = b.ide.greffes.clone().unwrap();
    let refus = |nom: &str, texte: &str| {
        let d = b.poser_une_extension(nom, texte, "");
        extensions::copier(&d, &racine).unwrap_err()
    };
    let avec = |programme: &str| {
        format!(r#"{{"nom": "X", "commandes": [{{"nom": "a", "programme": "{programme}"}}]}}"#)
    };
    assert!(refus("a", "pas du JSON").contains("JSON"));
    assert!(refus("b", "{}").contains("nom"));
    assert!(refus("c", r#"{"nom": "X"}"#).contains("commandes"));
    assert!(refus("d", &avec("absent.fe")).contains("absent.fe"));
    // Une extension ne lance rien hors de son dossier.
    for p in ["../p.fe", "C:/p.fe", "sous/p.fe", ".."] {
        assert!(refus("e", &avec(p)).contains("sans dossier"), "{p}");
    }
    // Ces mots passeraient par l'invite de commandes.
    let piege = r#"{"nom": "X", "commandes": [{"nom": "a", "programme": "p.fe"}],
        "logiciel": {"nom": "Y", "programme": "y", "installer": ["y", "&", "del"]}}"#;
    assert!(refus("f", piege).contains("interdit"));
    assert!(!racine.join("a").exists());
}

#[test]
fn un_logiciel_absent_se_propose_avec_sa_commande() {
    let mut b = Banc::avec_extensions(&[("a.fe", "a = 1\n")]);
    let d = b.poser_une_extension(
        "robot",
        r#"{"nom": "Robot", "commandes": [{"nom": "Appeler le robot", "programme": "feron-robot-absent"}],
            "logiciel": {"nom": "Robot", "programme": "feron-robot-absent",
                "installer": ["winget", "install", "Robot"], "avertissement": "Un compte est demandé."}}"#,
        "",
    );
    extensions::copier(&d, b.ide.greffes.as_ref().unwrap()).unwrap();
    b.ide.relire_les_extensions();
    b.montrer();
    assert_eq!(b.ide.absents, ["robot"]);
    // Depuis la palette aussi, la commande mène à la même question.
    b.faire(Cmd::Palette);
    b.ecrire("appeler le robot");
    b.touche(Touche::Entree);
    let Some(Dialogue::Promettre { commande, .. }) = &b.ide.dialogue else {
        panic!("{:?}", b.ide.dialogue);
    };
    assert_eq!(commande, "winget install Robot");
    b.touche(Touche::Echap);
    assert!(b.ide.dialogue.is_none() && b.ide.commande.is_none());
}

/// Un script lance un autre programme : arrêter le premier arrête les deux.
#[cfg(windows)]
#[test]
fn arreter_une_commande_arrete_ce_qu_elle_a_lance() {
    let b = Banc::avec_extensions(&[(
        "p.fe",
        "importer fichiers\npour chaque n dans intervalle(1000000):\n    fichiers.écrire(\"compte\", texte(n))\n",
    )]);
    let script = b.dossier.join("s.cmd");
    std::fs::write(&script, format!("@\"{}\" p.fe\r\n", feron().display())).unwrap();
    let mut c = Commande::lancer(&script, &[], &b.dossier).unwrap();
    let limite = Instant::now() + Duration::from_secs(30);
    while !b.dossier.join("compte").exists() {
        assert!(Instant::now() < limite, "le programme n'a pas commencé");
        std::thread::sleep(Duration::from_millis(50));
    }
    c.arreter();
    let compte = b.lire("compte");
    assert_ne!(compte, "999999");
    std::thread::sleep(Duration::from_millis(1500));
    assert_eq!(b.lire("compte"), compte);
}

// ------------------------------------------------------------- Actions du dessin

#[test]
fn un_bouton_agit_sur_ce_que_le_dessin_contient() {
    let mut b = Banc::nouveau(&[]);
    b.faire(Cmd::NouveauDessin);
    b.ecrire("bonjour");
    b.touche(Touche::Entree);
    let poser = |b: &mut Banc, genre: &'static str| {
        b.ide.cliquer(&mut b.m, Msg::Palette(genre));
        b.montrer();
    };
    // Un bouton seul n'a rien à changer.
    poser(&mut b, "Bouton");
    b.trouver(|e| e.noeud.texte.starts_with("Ajoutez un champ"));
    poser(&mut b, "Champ");
    poser(&mut b, "Curseur");
    poser(&mut b, "Progression");
    poser(&mut b, "Texte");
    // Un second élément reçoit un autre nom : ils ne se confondent pas.
    poser(&mut b, "Champ");
    assert!(b.texte().contains("Champ(\"Champ 2\""), "{}", b.texte());
    // Cliquer sur le bouton montre la liste, faite des éléments présents.
    b.appuyer("Bouton Bouton");
    for n in [
        "Vider « Champ »",
        "Vider « Champ 2 »",
        "Augmenter « Progression »",
    ] {
        let i = b.trouver(|e| e.noeud.nom == n);
        let h = b.m.elements[i].rect.h;
        assert!(
            (20.0..40.0).contains(&h),
            "« {n} » prend {h} points de haut"
        );
    }
    b.appuyer("Montrer « Champ » dans « Texte »");
    let attendu =
        "fonction au_clic_bouton():\n    valeurs[\"Texte\"] = valeurs.obtenir(\"Champ\", \"\")\n";
    assert!(b.texte().contains(attendu), "{}", b.texte());
    assert!(b
        .texte()
        .contains("Texte(valeurs.obtenir(\"Texte\", \"Texte\"))"));
    assert!(b
        .texte()
        .contains("lancer(fonction(): vue(valeurs, gestes)"));
    // Compléter la phrase.
    let i = b.trouver(|e| e.noeud.genre == Genre::Champ && e.noeud.nom == "Écrire dans « Texte »");
    b.cliquer(i);
    b.touche(Touche::Debut);
    b.ecrire("Bonjour ");
    assert!(
        b.texte()
            .contains("valeurs[\"Texte\"] = \"Bonjour \" + valeurs.obtenir(\"Champ\", \"\")\n"),
        "{}",
        b.texte()
    );
    // Une seconde action, sur le même clic.
    b.appuyer("Ajouter une action");
    b.appuyer("Vider « Champ »");
    // Renommer un élément renomme ce qui parle de lui.
    b.appuyer("Champ Champ");
    let i = b.trouver(|e| e.noeud.genre == Genre::Champ && e.noeud.nom == "Étiquette et nom");
    b.cliquer(i);
    b.touche(Touche::Fin);
    b.ecrire(" libre");
    assert!(b
        .texte()
        .contains("\"Bonjour \" + valeurs.obtenir(\"Champ libre\", \"\")"));
    assert!(b.texte().contains("    valeurs[\"Champ libre\"] = \"\"\n"));
    // Le curseur fait avancer la progression.
    b.appuyer("Curseur Curseur");
    b.appuyer("Ajouter une action");
    b.appuyer("Donner à « Progression » la valeur de « Curseur »");
    // Le programme obtenu fait vraiment ce qui a été choisi.
    let (haut, _) = b.texte().split_once("si __name__").unwrap();
    let essai = format!(
        "{haut}
importer Essai depuis écran

e = Essai(fonction(): vue(valeurs, gestes))
e.remplir(\"Champ libre\", \"Awa\")
e.cliquer(\"Bouton\")
afficher(e.contient(\"Bonjour Awa\"), valeurs[\"Champ libre\"] == \"\")
e.cliquer(\"Curseur\")
e.toucher(\"droite\")
afficher(valeurs[\"Progression\"] == valeurs[\"Curseur\"], valeurs[\"Curseur\"] > 0)
"
    );
    std::fs::write(b.dossier.join("essai.fe"), essai).unwrap();
    let s = std::process::Command::new(feron())
        .arg(b.dossier.join("essai.fe"))
        .output()
        .unwrap();
    assert_eq!(
        String::from_utf8_lossy(&s.stdout).replace('\r', ""),
        "vrai vrai\nvrai vrai\n",
        "{}\n{}",
        String::from_utf8_lossy(&s.stderr),
        b.texte()
    );
    // Retirer les deux effets rend au texte sa forme simple.
    b.appuyer("Bouton Bouton");
    b.appuyer("Retirer : Écrire dans « Texte »");
    b.appuyer("Retirer : Vider « Champ libre »");
    assert!(b.texte().contains("Texte(\"Texte\")"), "{}", b.texte());
    assert!(!b.texte().contains("au_clic_bouton"));
    b.faire(Cmd::Annuler);
    assert!(b.texte().contains("au_clic_bouton"));
}

#[test]
fn une_action_ecrite_a_la_main_reste_a_sa_place() {
    let mut b = Banc::nouveau(&[("a.fe", "x = 1\n")]);
    b.ouvrir("a.fe");
    b.faire(Cmd::ModeSuivant);
    b.appuyer("Ajouter une interface");
    // Une interface ajoutée s'ouvre avec le programme.
    assert!(
        b.texte().contains("    lancer(fonction(): vue({}, {})"),
        "{}",
        b.texte()
    );
    assert!(b
        .texte()
        .contains("depuis écran importer Colonne, lancer\n"));
    for genre in ["Champ", "Bouton"] {
        b.ide.cliquer(&mut b.m, Msg::Palette(genre));
        b.montrer();
    }
    b.appuyer("Vider « Champ »");
    let neuf = b.texte().replace(
        "    valeurs[\"Champ\"] = \"\"\n",
        "    valeurs[\"Champ\"] = \"\"\n    si x == 1:\n        afficher(\"à moi\")\n",
    );
    let i = b.ide.actif;
    b.ide.ecrire(&mut b.m, i, |d| {
        d.recevoir(&neuf);
    });
    b.ide.changer_mode(Mode::Deux);
    b.donner(Entree::Souris(1.0, 1.0));
    assert!(b.ide.onglet().unwrap().texte.contains("à moi"));
    b.appuyer("Bouton Bouton");
    b.trouver(|e| e.noeud.texte == "Écrit à la main");
    b.appuyer("Ajouter une action");
    b.appuyer("Écrire un texte dans « Champ »");
    assert!(
        b.texte().contains(
            "    si x == 1:\n        afficher(\"à moi\")\n    valeurs[\"Champ\"] = \"Bonjour\"\n"
        ),
        "{}",
        b.texte()
    );
}

// ---------------------------------------------------------------- Conversation

/// Un assistant d'essai : il dit ce qu'il a reçu, avec les lignes que Claude
/// Code écrit.
const ASSISTANT: &str = r#"importer programme

reçu = programme.arguments()
demande = demander()
afficher('{"type": "system", "subtype": "init", "session_id": "s-1"}')
afficher("une ligne qui n'est pas du JSON")

fonction morceau(dit):
    afficher('{"type": "stream_event", "event": {"delta": {"type": "text_delta", "text": "' + dit + '"}}}')

fonction message(contenu, autour=""):
    afficher('{"type": "assistant", ' + autour + '"message": {"content": [' + contenu + ']}}')

si demande == "échoue":
    afficher('{"type": "result", "is_error": true, "result": "Compte à relier", "session_id": "s-1"}')
sinon si demande == "tombe":
    afficher(1 / 0)
sinon si demande == "change":
    importer fichiers
    fichiers.écrire("a.fe", "a = 1\nb = 20\nc = 3\n")
    fichiers.écrire("neuf.fe", "n = 1\n")
    fichiers.écrire("z.fe", "z = 9\n")
    afficher('{"type": "result", "is_error": false, "result": "Fait", "session_id": "s-1"}')
sinon si demande == "attends":
    morceau("Un début")
    # Demander vide aussi ce qui attend d'être écrit.
    essayer:
        demander()
    sauf Erreur:
        rien
    pour chaque i dans intervalle(1000000000):
        i
sinon:
    morceau("Je li")
    message('{"type": "text", "text": "Je lis."}')
    message('{"type": "tool_use", "name": "Read", "input": {"file_path": "a.fe"}}')
    message('{"type": "text", "text": "à part"}', '"parent_tool_use_id": "t", ')
    réponse = "Reçu **" + demande + "** avec " + " ".joindre(reçu) + "\\n\\n```feron\\nafficher(2)\\n```\\n- `a ** b`"
    message('{"type": "text", "text": "' + réponse + '"}')
    afficher('{"type": "result", "is_error": false, "result": "' + réponse + '", "session_id": "s-1", "permission_denials": [{"tool_name": "Bash"}]}')
"#;

impl Banc {
    fn avec_un_assistant() -> Self {
        let mut b = Self::avec_extensions(&[("a.fe", "a = 1\nb = 2\n")]);
        let d = b.poser_une_extension(
            "copain",
            r#"{"nom": "Copain", "conversation": {"programme": "p.fe", "arguments": ["-p"],
                "reprise": ["--resume", "{session}"], "modes": [
                    {"nom": "Lire", "arguments": ["--lire"]},
                    {"nom": "Modifier", "aide": "Il change vos fichiers", "arguments": ["--modifier"]}]}}"#,
            ASSISTANT,
        );
        extensions::copier(&d, b.ide.greffes.as_ref().unwrap()).unwrap();
        b.ide.relire_les_extensions();
        b.montrer();
        b
    }

    fn parler(&mut self, t: &str) {
        let i = self.trouver(|e| e.noeud.cle.as_deref() == Some("demande"));
        self.cliquer(i);
        self.ecrire(t);
        self.touche(Touche::Entree);
    }

    fn fil(&self) -> &[conversation::Propos] {
        &self.ide.causerie.as_ref().unwrap().fil
    }

    fn attendre_la_reponse(&mut self) {
        self.attendre("la réponse", |b| {
            !b.ide.causerie.as_ref().unwrap().attend()
        });
    }
}

impl Banc {
    /// Un assistant d'essai qui complète avec ce programme Feron.
    fn avec_un_souffleur(programme: &str) -> Self {
        let mut b = Self::avec_extensions(&[("a.fe", "")]);
        let d = b.poser_une_extension(
            "souffle",
            r#"{"nom": "Souffle", "complétion": {"programme": "p.fe", "arguments": ["-c"]}}"#,
            programme,
        );
        extensions::copier(&d, b.ide.greffes.as_ref().unwrap()).unwrap();
        b.ide.relire_les_extensions();
        b.ouvrir("a.fe");
        b
    }

    fn activer_le_souffleur(&mut self) {
        self.faire(Cmd::Souffler);
        // Rien ne part sans un accord qui dit ce qui est envoyé.
        assert!(!self.ide.souffleur.actif);
        let Some(Dialogue::Promettre { detail, .. }) = &self.ide.dialogue else {
            panic!("une question était attendue");
        };
        assert!(detail.contains("envoie à « Souffle »"), "{detail}");
        self.accorder();
        assert!(self.ide.souffleur.actif);
        self.placer(0, 0);
    }
}

#[test]
fn l_assistant_complete_pendant_la_frappe() {
    let mut b = Banc::avec_un_souffleur(
        "afficher(\"```feron\")\nafficher(\"    renvoyer a + b\")\nafficher(\"```\")\n",
    );
    b.ecrire("#");
    assert!(!b.ide.souffleur.travaille());
    b.touche(Touche::Retour);
    b.activer_le_souffleur();
    let debut = "fonction ajouter(a, b):\n";
    b.ecrire(debut);
    b.attendre("la suite", |b| b.ide.suite_soufflee().is_some());
    let suite = |b: &Banc| b.ide.suite_soufflee();
    assert_eq!(suite(&b), Some(((1, 4), "renvoyer a + b".into())));
    // Elle ne fait pas partie du texte, et suit la frappe qui lui obéit.
    assert_eq!(b.texte(), format!("{debut}    "));
    b.montrer();
    b.ecrire("r");
    assert_eq!(suite(&b), Some(((1, 5), "envoyer a + b".into())));
    b.touche(Touche::Tab);
    assert_eq!(b.texte(), format!("{debut}    renvoyer a + b"));
    assert_eq!(suite(&b), None);
    // Elle s'annule d'un geste.
    b.faire(Cmd::Annuler);
    assert_eq!(b.texte(), format!("{debut}    r"));
    // Échap la refuse sans rien écrire.
    b.touche(Touche::Retour);
    b.attendre("une autre suite", |b| b.ide.suite_soufflee().is_some());
    b.montrer();
    b.touche(Touche::Echap);
    assert_eq!(suite(&b), None);
    assert_eq!(b.texte(), format!("{debut}    "));
    b.faire(Cmd::Souffler);
    b.ecrire("x");
    assert!(!b.ide.souffleur.actif && !b.ide.souffleur.travaille());
}

/// La liste demandée pour une lettre effacée aussitôt s'ouvrait après coup.
#[test]
fn une_lettre_effacee_n_ouvre_pas_de_liste() {
    let mut b = Banc::nouveau(&[("a.fe", "")]);
    b.ouvrir("a.fe");
    b.ecrire("a");
    b.touche(Touche::Retour);
    assert_eq!(b.texte(), "");
    let debut = Instant::now();
    while debut.elapsed() < Duration::from_millis(1500) {
        b.ide.vivre(&mut b.m);
        assert!(b.ide.completion.is_none());
        std::thread::sleep(Duration::from_millis(10));
    }
}

#[test]
fn un_souffleur_qui_echoue_le_dit() {
    let mut b = Banc::avec_un_souffleur("échouer(\"compte à relier\")\n");
    b.activer_le_souffleur();
    b.ecrire("a = 1 ");
    b.attendre("le refus", |b| b.ide.message.contains("n'a pas pu"));
    assert!(b.ide.suite_soufflee().is_none() && b.ide.souffleur.actif);
}

#[test]
fn une_suite_se_nettoie() {
    use souffleur::{nettoyer as net, question, APRES, AVANT};
    assert_eq!(net("x = 3\n", "x =", ""), Some(" 3".into()));
    assert_eq!(net("    a\n    b\n", "    ", ""), Some("a\n    b".into()));
    assert_eq!(net("Voici :\n```\nz\n```\nfin", "", ""), Some("z".into()));
    assert_eq!(net("  \n", "", ""), None);
    // Ce que la ligne suivante dit déjà n'est pas proposé.
    assert_eq!(net("fin()", "", "fin()"), None);
    // Un long fichier n'est pas envoyé en entier.
    let long = format!("{}\nici\n{}", "é".repeat(9000), "z".repeat(9000));
    let q = question(&long, (1, 1));
    assert!(q.contains("i<CURSEUR>ci\nz"));
    assert_eq!(q.matches('z').count(), APRES - 3);
    assert_eq!(q.matches("éé").count(), (AVANT - 2) / 2);
}

/// Sans fenêtre, Claude Code ne demande pas si le dossier est de confiance : les
/// réglages d'un projet téléchargé lanceraient des programmes.
#[test]
fn claude_code_ignore_les_reglages_du_projet() {
    let catalogue = extensions::catalogue();
    let e = catalogue.iter().find(|e| e.nom == "Claude Code").unwrap();
    let conversation = &e.conversation.as_ref().unwrap().arguments;
    let completion = &e.completion.as_ref().unwrap().arguments;
    for mots in [conversation, completion] {
        assert!(mots.windows(2).any(|m| m == ["--setting-sources", "user"]));
        assert!(mots.iter().any(|m| m == "--strict-mcp-config"));
    }
    // Pour compléter, il n'a aucun outil : ni fichiers, ni commandes.
    assert!(completion.windows(2).any(|m| m == ["--tools", ""]));
}

#[test]
fn parler_avec_un_assistant() {
    use conversation::Propos;
    let mut b = Banc::avec_un_assistant();
    b.ouvrir("a.fe");
    b.appuyer("Ouvrir la conversation");
    assert!(b.ide.causerie_visible && b.ide.dialogue.is_none());
    // Le champ a déjà le clavier : on écrit tout de suite.
    b.ecrire("salut");
    b.donner(Entree::Touche {
        touche: Touche::Entree,
        maj: true,
        ctrl: false,
    });
    assert_eq!(b.ide.causerie.as_ref().unwrap().saisie, "salut\n");
    b.touche(Touche::Entree);
    assert_eq!(b.fil(), [Propos::Moi("salut".into())]);
    b.attendre_la_reponse();
    let fil = b.fil().to_vec();
    assert_eq!(fil[1], Propos::Lui("Je lis.".into()));
    assert_eq!(
        fil[2],
        Propos::Geste("Lit a.fe".into(), Some("a.fe".into()))
    );
    let Propos::Lui(t) = &fil[3] else {
        panic!("{fil:?}")
    };
    assert!(t.starts_with("Reçu **salut** avec -p --lire\n"), "{t}");
    assert!(
        matches!(&fil[4], Propos::Note(t) if t.contains("Bash")),
        "{fil:?}"
    );
    assert_eq!(fil.len(), 5, "{fil:?}");
    // Le second message reprend la conversation, avec d'autres droits.
    b.montrer();
    b.appuyer("Modifier : Il change vos fichiers");
    b.parler("encore");
    b.attendre_la_reponse();
    let dit = |b: &Banc, t: &str| {
        b.fil()
            .iter()
            .any(|p| matches!(p, Propos::Lui(l) if l.contains(t)))
    };
    assert!(dit(&b, "-p --modifier --resume s-1"), "{:?}", b.fil());
    // Écrire dans le fichier le programme proposé.
    let i =
        b.m.elements
            .iter()
            .rposition(|e| e.noeud.nom == "Écrire à la place du curseur");
    b.cliquer(i.unwrap());
    assert!(b.texte().contains("afficher(2)"), "{}", b.texte());
    // Repartir de rien.
    b.appuyer("Commencer une autre conversation");
    assert!(b.fil().is_empty());
}

#[test]
fn les_changements_de_l_assistant_se_relisent() {
    let mut b = Banc::avec_un_assistant();
    std::fs::write(b.dossier.join("z.fe"), "z = 1\n").unwrap();
    b.ouvrir("a.fe");
    b.faire(Cmd::Conversation);
    b.parler("change");
    b.attendre_la_reponse();
    let retouches = |b: &Banc| -> Vec<(String, &str, usize, usize)> {
        let r = &b.ide.causerie.as_ref().unwrap().retouches;
        r.iter()
            .map(|r| (nom_de(&r.chemin), r.mot(), r.ajoutees, r.retirees))
            .collect()
    };
    assert_eq!(
        retouches(&b),
        [
            ("a.fe".into(), "modifié", 2, 1),
            ("neuf.fe".into(), "nouveau", 1, 0),
            ("z.fe".into(), "modifié", 1, 1)
        ],
        "{:?}",
        b.fil()
    );
    // Voir, puis annuler un seul fichier : l'onglet ouvert suit.
    b.montrer();
    b.appuyer("Relire a.fe");
    let d = b.ide.difference.clone().unwrap();
    assert_eq!(d.texte, "a = 1\nb = 2\nb = 20\nc = 3");
    assert_eq!(d.lignes, [(1, false), (2, true), (3, true)]);
    b.appuyer("Annuler les changements de « a.fe »");
    assert_eq!(b.lire("a.fe"), "a = 1\nb = 2\n");
    b.attendre("l'onglet", |b| b.texte() == "a = 1\nb = 2\n");
    // Un fichier changé depuis n'est pas écrasé.
    std::fs::write(b.dossier.join("z.fe"), "z = 100\n").unwrap();
    b.appuyer("Annuler les changements de « z.fe »");
    assert_eq!(b.lire("z.fe"), "z = 100\n");
    assert!(b.ide.message.contains("encore changé"), "{}", b.ide.message);
    b.appuyer("Tout garder");
    assert!(retouches(&b).is_empty());
    assert_eq!(b.lire("neuf.fe"), "n = 1\n");
}

#[test]
fn un_assistant_qui_echoue_le_dit() {
    use conversation::Propos;
    let mut b = Banc::avec_un_assistant();
    b.faire(Cmd::Conversation);
    b.parler("échoue");
    b.attendre_la_reponse();
    assert_eq!(
        b.fil().last(),
        Some(&Propos::Faute("Compte à relier".into()))
    );
    b.parler("tombe");
    b.attendre_la_reponse();
    assert!(
        matches!(b.fil().last(), Some(Propos::Faute(t)) if t.contains("division")),
        "{:?}",
        b.fil()
    );
    b.parler("attends");
    b.attendre("le début", |b| {
        !b.ide.causerie.as_ref().unwrap().en_cours.is_empty()
    });
    b.appuyer("Arrêter la réponse");
    let fin = &b.fil()[b.fil().len() - 2..];
    assert_eq!(
        fin,
        [
            Propos::Lui("Un début".into()),
            Propos::Note("Arrêté".into())
        ]
    );
    assert!(!b.ide.causerie.as_ref().unwrap().attend());
}

#[test]
fn une_reponse_se_met_en_page() {
    use conversation::{morceaux, Morceau};
    let t = "# Titre\nUn **mot** et `a ** b`\nsuite\n\n- un\n  - deux\n1. trois\n| a | b |\n|---|---|\n```fe\nx = 1\n\ny = 2";
    let m = morceaux(t);
    assert_eq!(m.len(), 7, "{m:?}");
    assert_eq!(m[0], Morceau::Titre("Titre".into()));
    assert_eq!(m[1], Morceau::Texte("Un mot et a ** b\nsuite".into()));
    assert_eq!(m[3], Morceau::Puce(1, "•".into(), "deux".into()));
    assert_eq!(m[4], Morceau::Puce(0, "1.".into(), "trois".into()));
    assert_eq!(
        m[5],
        Morceau::Code("|".into(), "| a | b |\n|---|---|".into())
    );
    // Un programme encore en train de s'écrire se lit déjà.
    assert_eq!(m[6], Morceau::Code("fe".into(), "x = 1\n\ny = 2".into()));
    assert_eq!(
        morceaux("un ` seul **"),
        [Morceau::Texte("un ` seul **".into())]
    );
}

#[test]
fn une_extension_livree_se_met_a_jour() {
    let mut b = Banc::avec_extensions(&[("a.fe", "")]);
    let racine = b.ide.greffes.clone().unwrap();
    let ancienne = r#"{"nom": "Compter", "auteur": "Feron", "version": "0.1.0",
        "commandes": [{"nom": "Compter", "programme": "p.fe"}]}"#;
    let d = b.poser_une_extension("compter-les-mots", ancienne, "");
    extensions::copier(&d, &racine).unwrap();
    b.ide.relire_les_extensions();
    assert!(b.ide.extensions[0].a_mettre_a_jour());
    b.ide.voir_cote(Cote::Extensions);
    b.montrer();
    b.lancer("Mettre à jour l'extension Compter");
    assert!(!b.ide.extensions[0].a_mettre_a_jour());
    assert_eq!(b.ide.message, "L'extension est à jour");
}

#[test]
fn une_extension_apporte_un_theme_et_des_extraits() {
    let description = r##"{ "nom": "Nuit", "thèmes": [
        { "nom": "Nuit claire", "couleurs": { "surface": "#202030", "mot": "#ffcc00" } } ],
      "extraits": [
        { "nom": "si", "texte": "si vrai:\n    afficher()", "curseur": 22, "fichiers": [".fe"] },
        { "nom": "page", "texte": "<html>", "fichiers": [".html"] } ] }"##;
    let mut b = Banc::avec_extensions(&[("a.fe", "fonction f():\n    \n")]);
    let d = b.poser_une_extension("nuit", description, "");
    extensions::copier(&d, b.ide.greffes.as_ref().unwrap()).unwrap();
    b.ide.relire_les_extensions();
    b.faire(Cmd::Themes);
    b.ecrire("claire");
    b.touche(Touche::Entree);
    assert_eq!(b.ide.habit().nom, "Nuit claire");
    b.ouvrir("a.fe");
    b.placer(1, 4);
    // Un seul extrait convient à un programme Feron.
    b.faire(Cmd::Extraits);
    assert_eq!(b.ide.choix().len(), 1);
    b.touche(Touche::Entree);
    assert_eq!(
        b.texte(),
        "fonction f():\n    si vrai:\n        afficher()\n"
    );
    b.ecrire("1");
    assert_eq!(
        b.texte(),
        "fonction f():\n    si vrai:\n        afficher(1)\n"
    );
    // Sans l'extension, l'IDE reprend son thème de départ.
    std::fs::remove_dir_all(b.ide.greffes.as_ref().unwrap().join("nuit")).unwrap();
    b.ide.relire_les_extensions();
    assert_eq!(b.ide.theme, SOMBRE);
}
