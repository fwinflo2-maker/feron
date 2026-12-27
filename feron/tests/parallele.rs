//! Module « parallèle » : plusieurs calculs à la fois, sur des copies.

use std::path::{Path, PathBuf};
use std::process::{Command, Output};

fn dossier(nom: &str) -> PathBuf {
    let ici = Path::new(env!("CARGO_TARGET_TMPDIR")).join(format!("parallele-{nom}"));
    let _ = std::fs::remove_dir_all(&ici);
    std::fs::create_dir_all(&ici).unwrap();
    ici
}

fn lancer(ici: &Path, arguments: &[&str]) -> Output {
    let mut commande = Command::new(env!("CARGO_BIN_EXE_feron"));
    commande.current_dir(ici).args(arguments);
    commande
        .env("FERON_PYTHON", "python-absent")
        .output()
        .unwrap()
}

fn texte(octets: &[u8]) -> String {
    String::from_utf8_lossy(octets).replace("\r\n", "\n")
}

/// Exécute un programme qui commence par importer le module, et compare ce
/// qu'il affiche.
fn affiche(nom: &str, programme: &str, attendu: &str) {
    let ici = dossier(nom);
    let programme = format!("depuis parallèle importer appliquer, ensemble\n{programme}");
    std::fs::write(ici.join("p.fe"), programme).unwrap();
    let s = lancer(&ici, &["p.fe"]);
    assert_eq!(texte(&s.stdout), attendu, "{nom} : {}", texte(&s.stderr));
    assert!(s.status.success(), "{nom} : {}", texte(&s.stderr));
}

/// Exécute un programme qui doit échouer ; renvoie sa sortie et son erreur.
fn echoue(nom: &str, options: &[&str], programme: &str) -> (Option<i32>, String, String) {
    let ici = dossier(nom);
    let programme = format!("depuis parallèle importer appliquer, ensemble\n{programme}");
    std::fs::write(ici.join("p.fe"), programme).unwrap();
    let s = lancer(&ici, &[options, &["p.fe"]].concat());
    assert!(!s.status.success(), "{nom} a réussi");
    (s.status.code(), texte(&s.stdout), texte(&s.stderr))
}

#[test]
fn un_membre_d_enumeration_reste_le_meme() {
    affiche(
        "enumeration",
        "énumération S:\n    a\n    b\nfonction f(s):\n    renvoyer (s, s est S.b)\n\
         r = appliquer(f, [S.a, S.b])\nafficher(r, r[1][0] est S.b)\n",
        "[(S.a, faux), (S.b, vrai)] vrai\n",
    );
}

#[test]
fn les_resultats_gardent_l_ordre_des_elements() {
    affiche(
        "ordre",
        r#"taux = 3
fonction carré(n):
    retourner n * n * taux
fonction fib(n):
    retourner n si n < 2 sinon fib(n - 1) + fib(n - 2)
afficher(appliquer(carré, [1, 2, 3, 4]))
afficher(appliquer(fib, intervalle(20, 0, -4), cœurs=3))
afficher(appliquer(longueur, ("a", "bcd")), appliquer(carré, []))
afficher(ensemble(fonction(): fib(9), fonction(): "deux"), ensemble())
afficher(appliquer(fonction(n): appliquer(carré, intervalle(n)), intervalle(3)))
"#,
        "[3, 12, 27, 48]\n[6765, 987, 144, 21, 3]\n[1, 3] []\n[34, \"deux\"] []\n[[], [0], [0, 3]]\n",
    );
}

#[test]
fn les_objets_reviennent_avec_leur_classe() {
    affiche(
        "objets",
        r#"depuis dates importer Date
classe Point:
    fonction __init__(soi, x):
        soi.x = x
    fonction double(soi):
        retourner Point(soi.x * 2)
fiche Client:
    nom : texte
    âge : entier = 18
points = appliquer(Point, [1, 2, 3])
afficher([p.x pour p dans points], type(points[0]), est_un(points[0], Point))
afficher([p.x pour p dans appliquer(Point.double, points)], [p.x pour p dans points])
clients = appliquer(fonction(nom): Client(nom), ["Ana", "Léo"])
afficher(clients[1] == Client("Léo"), clients[0].âge)
afficher(appliquer(exact, ["1.10", "2"]), appliquer(fonction(d): d.année, [Date(2026, 1, 2)]))
"#,
        "[1, 2, 3] Point vrai\n[2, 4, 6] [1, 2, 3]\nvrai 18\n[1.10, 2] [2026]\n",
    );
}

#[test]
fn une_tache_ne_modifie_que_sa_copie() {
    affiche(
        "copie",
        r#"compte = [0]
classe Total:
    valeur = 0
fonction salit(n):
    compte.ajouter(n)
    Total.valeur += 1
    n.ajouter("sale")
    retourner (longueur(compte), Total.valeur, longueur(n))
donnée = ["propre"]
afficher(appliquer(salit, [donnée, donnée, donnée], cœurs=1))
afficher(appliquer(salit, [donnée, donnée, donnée], cœurs=3))
afficher(compte, Total.valeur, donnée)
fonction compteur():
    vu = [0]
    fonction suivant(n):
        vu[0] += n
        retourner vu[0]
    retourner suivant
suivant = compteur()
suivant(10)
afficher(appliquer(suivant, [1, 2, 3]), suivant(0))
"#,
        "[(2, 1, 2), (2, 1, 2), (2, 1, 2)]\n[(2, 1, 2), (2, 1, 2), (2, 1, 2)]\n[0] 0 [\"propre\"]\n[11, 12, 13] 10\n",
    );
}

#[test]
fn ce_qui_est_partage_ou_circulaire_le_reste() {
    affiche(
        "cercles",
        r#"cercle = [1]
cercle.ajouter(cercle)
r = appliquer(fonction(l): [l, l[1] est l], [cercle])
afficher(r[0][1], r[0][0][1] est r[0][0], r[0][0] est cercle)
commun = {"a": 1}
r = appliquer(fonction(l): l, [[commun, commun]])[0]
r[0]["a"] = 2
afficher(r, commun)
profond = []
pour i dans intervalle(20000):
    profond = [profond]
afficher(longueur(appliquer(fonction(l): l, [profond])[0]))
"#,
        "vrai vrai faux\n[{\"a\": 2}, {\"a\": 2}] {\"a\": 1}\n1\n",
    );
}

#[test]
fn les_fichiers_d_une_tache_restent() {
    affiche(
        "fichiers",
        r#"importer fichiers
fonction garder(n):
    fichiers.écrire(f"{n}.txt", f"tâche {n}")
appliquer(garder, intervalle(3))
afficher([fichiers.lire(f"{n}.txt") pour n dans intervalle(3)])
"#,
        "[\"tâche 0\", \"tâche 1\", \"tâche 2\"]\n",
    );
}

#[test]
fn le_nombre_de_coeurs_ne_change_rien() {
    affiche(
        "hasard",
        r#"importer hasard
fonction tirage(n):
    afficher("tâche", n)
    retourner [hasard.nombre(1, 1000000) pour _ dans intervalle(3)]
hasard.graine(3)
un = appliquer(tirage, intervalle(3), cœurs=1)
hasard.graine(3)
afficher(appliquer(tirage, intervalle(3), cœurs=3) == un, un[0] != un[1])
"#,
        "tâche 0\ntâche 1\ntâche 2\ntâche 0\ntâche 1\ntâche 2\nvrai vrai\n",
    );
}

#[test]
fn la_premiere_erreur_l_emporte_et_arrete_les_autres() {
    affiche(
        "erreurs",
        r#"classe Refus(Erreur):
    code = 7
fonction essai(n):
    afficher("vu", n)
    si n == 1:
        échouer(Refus("non"))
    tant que n > 1:
        n += 1
    retourner n
essayer:
    appliquer(essai, intervalle(4), cœurs=4)
sauf Refus comme e:
    afficher(e, type(e), e.code)
fonction noter(titre, action):
    essayer:
        afficher(titre, action())
    sauf comme e:
        afficher(titre, type(e), e)
noter("a", fonction(): appliquer(longueur, [1], cœurs=0))
noter("b", fonction(): appliquer(longueur, [1], cœurs="deux"))
noter("c", fonction(): appliquer(3, [1]))
noter("d", fonction(): appliquer(longueur, 3))
noter("e", fonction(): appliquer(fonction(n): (fonction(): n), [1]))
fonction classe_neuve(n):
    classe Neuve:
        rien
    retourner Neuve
noter("g", fonction(): appliquer(classe_neuve, [1]))
noter("f", fonction(): appliquer(fonction(n): appliquer(fonction(k): 1 / k, [n]), [1, 0]))
"#,
        "vu 0\nvu 1\nnon Refus 7
a ErreurValeur parallèle.appliquer() a besoin d'au moins un cœur
b ErreurType parallèle.appliquer() attend un nombre de cœurs, pas un texte
c ErreurType parallèle.appliquer() attend une fonction de Feron, pas un entier
d ErreurType parallèle.appliquer() attend une collection, pas un entier
e ErreurType une tâche ne peut pas renvoyer une fonction créée dans la tâche
g ErreurType une tâche ne peut pas renvoyer la classe Neuve, créée dans la tâche
f ErreurCalcul division par zéro
",
    );
    let (code, _, erreur) = echoue(
        "trace",
        &[],
        "fonction inverse(n):\n    retourner 1 / n\nappliquer(inverse, [1, 0])\n",
    );
    assert_eq!(code, Some(1));
    assert!(
        erreur.contains("p.fe, ligne 3, colonne 17") && erreur.contains("dans inverse()"),
        "{erreur}"
    );
}

#[test]
fn les_limites_valent_aussi_pour_les_taches() {
    let boucle = "fonction b(n):\n    tant que vrai:\n        n += 1\nappliquer(b, [1, 2])\n";
    let (code, _, erreur) = echoue("tours", &["--tours", "100000"], boucle);
    assert_eq!(code, Some(130), "{erreur}");
    let gros = "fonction g(n):\n    l = []\n    tant que vrai:\n        l.ajouter(\"x\" * 100000 + texte(longueur(l)))\nappliquer(g, [1, 2])\n";
    let (_, _, erreur) = echoue("memoire", &["--mémoire", "60"], gros);
    assert!(erreur.contains("mémoire"), "{erreur}");
    let lecture = "importer fichiers\nappliquer(fichiers.lire, [\"p.fe\"])\n";
    let (_, _, erreur) = echoue("isole", &["--isolé"], lecture);
    assert!(erreur.contains("--isolé"), "{erreur}");
}

#[test]
fn une_tache_lit_des_modules_et_importe() {
    let ici = dossier("modules");
    std::fs::write(
        ici.join("outils.fe"),
        "base = 10\nfonction plus(n):\n    retourner n + base\n",
    )
    .unwrap();
    let programme = r#"depuis parallèle importer appliquer
importer outils
depuis outils importer plus
fonction tard(n):
    importer outils comme o
    o.base = n
    retourner o.plus(1)
afficher(appliquer(plus, [1, 2]), appliquer(fonction(n): outils.plus(n), [3]))
afficher(appliquer(tard, [5, 6], cœurs=1), outils.base)
"#;
    std::fs::write(ici.join("p.fe"), programme).unwrap();
    let s = lancer(&ici, &["p.fe"]);
    assert_eq!(
        texte(&s.stdout),
        "[11, 12] [13]\n[6, 7] 10\n",
        "{}",
        texte(&s.stderr)
    );
}

#[test]
fn un_journal_rejoue_les_taches() {
    let ici = dossier("rejeu");
    let programme = "depuis parallèle importer appliquer\nimporter hasard, dates\nafficher(appliquer(fonction(n): (hasard.nombre(1, 9999), dates.secondes()), intervalle(4)))\n";
    std::fs::write(ici.join("p.fe"), programme).unwrap();
    let premier = lancer(&ici, &["--enregistrer", "j.txt", "p.fe"]);
    assert!(premier.status.success(), "{}", texte(&premier.stderr));
    let second = lancer(&ici, &["--rejouer", "j.txt", "p.fe"]);
    assert_eq!(texte(&second.stderr), "");
    assert_eq!(premier.stdout, second.stdout);
}
