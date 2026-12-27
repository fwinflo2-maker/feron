//! Dialogue avec `feron serveur`, comme le ferait un éditeur.

use std::io::{BufRead, BufReader, Read, Write};
use std::path::{Path, PathBuf};
use std::process::{Child, ChildStdout, Command, Stdio};

struct Editeur {
    serveur: Child,
    lecteur: BufReader<ChildStdout>,
    dernier: usize,
}

impl Editeur {
    fn ouvrir() -> Self {
        let mut serveur = Command::new(env!("CARGO_BIN_EXE_feron"))
            .arg("serveur")
            .env("FERON_PYTHON", "python-absent")
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .spawn()
            .unwrap();
        let lecteur = BufReader::new(serveur.stdout.take().unwrap());
        let mut editeur = Self {
            serveur,
            lecteur,
            dernier: 0,
        };
        let reponse = editeur.demander("initialize", "{\"capabilities\":{}}");
        assert!(reponse.contains("\"renameProvider\":true"), "{reponse}");
        editeur.prevenir("initialized", "{}");
        editeur
    }

    fn envoyer(&mut self, json: &str) {
        let entree = self.serveur.stdin.as_mut().unwrap();
        write!(entree, "Content-Length: {}\r\n\r\n{json}", json.len()).unwrap();
        entree.flush().unwrap();
    }

    fn prevenir(&mut self, methode: &str, params: &str) {
        self.envoyer(&format!(
            r#"{{"jsonrpc":"2.0","method":"{methode}","params":{params}}}"#
        ));
    }

    fn recevoir(&mut self) -> String {
        let mut taille = 0;
        loop {
            let mut ligne = String::new();
            assert!(
                self.lecteur.read_line(&mut ligne).unwrap() > 0,
                "serveur fermé"
            );
            if ligne.trim().is_empty() {
                break;
            }
            if let Some(n) = ligne.strip_prefix("Content-Length: ") {
                taille = n.trim().parse().unwrap();
            }
        }
        let mut octets = vec![0; taille];
        self.lecteur.read_exact(&mut octets).unwrap();
        String::from_utf8(octets).unwrap()
    }

    /// Réponse à une demande ; les avis reçus entre-temps sont ignorés.
    fn demander(&mut self, methode: &str, params: &str) -> String {
        self.dernier += 1;
        let id = self.dernier;
        self.envoyer(&format!(
            r#"{{"jsonrpc":"2.0","id":{id},"method":"{methode}","params":{params}}}"#
        ));
        loop {
            let message = self.recevoir();
            if message.contains(&format!("\"id\":{id},")) {
                return message;
            }
        }
    }

    fn ecrire(&mut self, uri: &str, texte: &str) {
        self.prevenir(
            "textDocument/didOpen",
            &format!(r#"{{"textDocument":{{"uri":"{uri}","text":{texte:?}}}}}"#),
        );
    }

    /// Erreurs publiées pour ce document.
    fn erreurs(&mut self, uri: &str) -> String {
        loop {
            let message = self.recevoir();
            if message.contains("publishDiagnostics") && message.contains(uri) {
                return message;
            }
        }
    }

    fn a(&mut self, methode: &str, uri: &str, ligne: usize, colonne: usize, plus: &str) -> String {
        self.demander(
            &format!("textDocument/{methode}"),
            &format!(
                r#"{{"textDocument":{{"uri":"{uri}"}},"position":{{"line":{ligne},"character":{colonne}}}{plus}}}"#
            ),
        )
    }
}

impl Drop for Editeur {
    fn drop(&mut self) {
        let _ = self.serveur.kill();
        let _ = self.serveur.wait();
    }
}

fn dossier(nom: &str) -> PathBuf {
    let dossier = Path::new(env!("CARGO_TARGET_TMPDIR"))
        .join("serveur")
        .join(nom);
    let _ = std::fs::remove_dir_all(&dossier);
    std::fs::create_dir_all(&dossier).unwrap();
    dossier
}

fn uri(chemin: &Path) -> String {
    let texte = chemin
        .to_string_lossy()
        .replace('\\', "/")
        .replace(' ', "%20");
    format!("file:///{}", texte.trim_start_matches('/'))
}

const SOURCE: &str = "depuis outils importer aider\nimporter outils\n\n\n# Double un nombre.\nfonction doubler(n: entier) -> entier:\n    retourner n * 2\n\n\ntotal = doubler(aider(2))\nafficher(f\"🙂 {total}\", outils.aider(1))\n";

#[test]
fn dialogue_complet() {
    let ici = dossier("complet");
    std::fs::write(
        ici.join("outils.fe"),
        "# Aide.\nfonction aider(x):\n    retourner x\n",
    )
    .unwrap();
    let principal = uri(&ici.join("principal.fe"));
    std::fs::write(ici.join("principal.fe"), SOURCE).unwrap();
    let mut e = Editeur::ouvrir();

    // Le texte de l'éditeur compte, pas celui du disque.
    e.ecrire(&principal, &format!("{SOURCE}doubler(\"a\")\ntotl\n"));
    let erreurs = e.erreurs("principal.fe");
    assert!(erreurs.contains("doubler() attend entier"), "{erreurs}");
    assert!(
        erreurs.contains("vouliez-vous écrire « total »"),
        "{erreurs}"
    );
    assert!(
        erreurs.contains(r#""start":{"line":12,"character":0}"#),
        "{erreurs}"
    );
    e.ecrire(&principal, SOURCE);
    let erreurs = e.erreurs("principal.fe");
    assert!(erreurs.contains(r#""diagnostics":[]"#), "{erreurs}");

    let bulle = e.a("hover", &principal, 9, 10, "");
    assert!(bulle.contains("Double un nombre."), "{bulle}");
    assert!(e
        .a("hover", &principal, 10, 2, "")
        .contains("Écrit des valeurs"));
    assert!(e.a("hover", &principal, 9, 18, "").contains("Aide."));

    let place = e.a("definition", &principal, 9, 18, "");
    assert!(
        place.contains("outils.fe") && place.contains(r#""line":1,"character":9"#),
        "{place}"
    );
    let place = e.a("definition", &principal, 9, 10, "");
    assert!(place.contains(r#""line":5,"character":9"#), "{place}");

    // « 🙂 » compte pour deux unités dans l'éditeur.
    let places = e.a("references", &principal, 9, 1, "");
    assert!(
        places.contains(r#""start":{"line":10,"character":15}"#),
        "{places}"
    );
    let noms = e.a("rename", &principal, 9, 1, r#","newName":"somme_finale""#);
    assert_eq!(noms.matches("somme_finale").count(), 2, "{noms}");
    for (colonne, nom, raison) in [
        (1, "doubler", "modifierait le programme"),
        (1, "si", "ne peut pas être un nom"),
        (18, "doubler", "déjà un sens"),
    ] {
        let refus = e.a(
            "rename",
            &principal,
            9,
            colonne,
            &format!(r#","newName":"{nom}""#),
        );
        assert!(refus.contains(raison), "{refus}");
    }

    let choix = e.a("completion", &principal, 6, 4, "");
    for nom in [
        "\"n\"",
        "\"doubler\"",
        "\"afficher\"",
        "\"tant que\"",
        "\"aider\"",
    ] {
        assert!(choix.contains(&format!("\"label\":{nom}")), "{nom}");
    }
    let choix = e.a("completion", &principal, 10, 31, "");
    assert!(
        choix.contains("\"label\":\"aider\"") && !choix.contains("\"label\":\"si\""),
        "{choix}"
    );

    let plan = e.demander(
        "textDocument/documentSymbol",
        &format!(r#"{{"textDocument":{{"uri":"{principal}"}}}}"#),
    );
    assert!(plan.contains(r#""name":"doubler""#), "{plan}");
    assert!(
        plan.contains(r#""end":{"line":6,"character":19}"#),
        "{plan}"
    );

    // Le fichier fermé change aussi, à partir d'un emploi ou de l'import.
    for (ligne, colonne) in [(0, 25), (9, 18), (10, 32)] {
        let noms = e.a(
            "rename",
            &principal,
            ligne,
            colonne,
            r#","newName":"soutenir""#,
        );
        assert_eq!(noms.matches("soutenir").count(), 4, "{noms}");
        assert!(noms.contains("outils.fe"), "{noms}");
        assert!(
            noms.contains(r#""start":{"line":1,"character":9}"#),
            "{noms}"
        );
    }

    e.demander("shutdown", "null");
    e.prevenir("exit", "null");
    assert!(e.serveur.wait().unwrap().success());
}

#[test]
fn un_nom_se_renomme_dans_les_autres_fichiers() {
    let ici = dossier("renommer");
    let ecrire = |nom: &str, t: &str| std::fs::write(ici.join(nom), t).unwrap();
    ecrire("calcul.fe", "fonction total(x):\n    renvoyer x\n");
    ecrire(
        "entier.fe",
        "importer calcul comme c\nafficher(c.total(1), \"total\")\n",
    );
    // Un nom importé passe par ce fichier vers le suivant.
    ecrire("relais.fe", "depuis calcul importer total\n");
    ecrire(
        "loin.fe",
        "depuis relais importer total comme t\nafficher(t(1))\n",
    );
    ecrire("autre.fe", "importer calcul\ntotal = 1\nafficher(total)\n");
    let calcul = uri(&ici.join("calcul.fe"));
    let mut e = Editeur::ouvrir();
    e.ecrire(&calcul, "fonction total(x):\n    renvoyer x\n");
    let noms = e.a("rename", &calcul, 0, 10, r#","newName":"due""#);
    assert_eq!(noms.matches(r#""newText":"due""#).count(), 4, "{noms}");
    for f in ["calcul.fe", "entier.fe", "relais.fe", "loin.fe"] {
        assert!(noms.contains(f), "{f} : {noms}");
    }
    assert!(!noms.contains("autre.fe"), "{noms}");
    // Les emplois, ce fichier d'abord, à partir de n'importe lequel.
    let places = e.a("references", &calcul, 0, 10, "");
    assert_eq!(places.matches(r#""uri""#).count(), 4, "{places}");
    let premier = places.find("calcul.fe").unwrap();
    assert!(premier < places.find("entier.fe").unwrap(), "{places}");
    let entier = uri(&ici.join("entier.fe"));
    e.ecrire(
        &entier,
        "importer calcul comme c\nafficher(c.total(1), \"total\")\n",
    );
    let places = e.a("references", &entier, 1, 13, "");
    assert_eq!(places.matches(r#""uri""#).count(), 4, "{places}");
    // Un nom fourni par Feron ne se suit que dans ce fichier.
    let places = e.a("references", &entier, 1, 2, "");
    assert!(!places.contains("calcul.fe"), "{places}");
    // Un nom déjà pris dans l'autre fichier, puis un fichier illisible.
    ecrire(
        "relais.fe",
        "due = 5\ndepuis calcul importer total\nafficher(due, total)\n",
    );
    let refus = e.a("rename", &calcul, 0, 10, r#","newName":"due""#);
    assert!(
        refus.contains("modifierait") && refus.contains("relais.fe"),
        "{refus}"
    );
    ecrire("relais.fe", "depuis calcul importer total\nsi (\n");
    let refus = e.a("rename", &calcul, 0, 10, r#","newName":"due""#);
    assert!(refus.contains("corrigez d'abord"), "{refus}");
}

#[test]
fn la_completion_connait_la_classe_d_un_objet() {
    let ici = dossier("membres");
    let livres = "\
classe Document:
    constructeur(soi, titre):
        soi.titre = titre

    fonction décrire(soi):
        renvoyer soi.titre

classe Livre hérite de Document:
    attribut privé secret = 1
    attribut pages = 0

    fonction lire(soi, n):
        soi.pages = n
";
    std::fs::write(ici.join("livres.fe"), livres).unwrap();
    let chemin = uri(&ici.join("a.fe"));
    let mut e = Editeur::ouvrir();
    let debut = "depuis livres importer Livre\nlivre = Livre(\"a\")\nrayon = [Livre(\"b\")]\n";
    // Le dernier essai a une parenthèse encore ouverte.
    for ligne in ["livre.", "Livre(\"c\").", "rayon[0].", "afficher(livre."] {
        e.ecrire(&chemin, &format!("{debut}{ligne}\n"));
        let choix = e.a("completion", &chemin, 3, ligne.len(), "");
        for nom in ["titre", "décrire", "pages", "lire"] {
            assert!(
                choix.contains(&format!("\"label\":\"{nom}\"")),
                "{ligne} {nom} : {choix}"
            );
        }
        assert!(
            choix.contains("fonction lire(soi, n)")
                && choix.contains("\"filterText\":\"décrire decrire\""),
            "{choix}"
        );
        for absent in ["secret", "majuscules", "constructeur"] {
            assert!(
                !choix.contains(&format!("\"label\":\"{absent}\"")),
                "{ligne} {absent} : {choix}"
            );
        }
    }
    // Un objet inconnu garde les méthodes de Feron.
    e.ecrire(&chemin, "fonction f(x):\n    x.\n");
    let choix = e.a("completion", &chemin, 1, 6, "");
    assert!(choix.contains("\"label\":\"majuscules\""), "{choix}");
    // Dans sa classe, un membre privé se propose.
    let livres_uri = uri(&ici.join("livres.fe"));
    let dedans = livres.replace("soi.pages = n", "soi.");
    e.ecrire(&livres_uri, &dedans);
    let choix = e.a("completion", &livres_uri, 12, 12, "");
    assert!(
        choix.contains("\"label\":\"secret\"") && choix.contains("\"label\":\"titre\""),
        "{choix}"
    );
}

#[test]
fn messages_abimes_et_texte_en_cours_d_ecriture() {
    let ici = dossier("abimes");
    let chemin = uri(&ici.join("a.fe"));
    let mut e = Editeur::ouvrir();
    e.envoyer("{pas du json");
    assert!(e.recevoir().contains("-32700"));
    assert!(e.demander("inconnue/methode", "{}").contains("-32601"));
    assert!(e.a("hover", "file:///absent.fe", 0, 0, "").contains("null"));

    e.ecrire(&chemin, "fonction f():\n    retourner 1\n");
    e.ecrire(&chemin, "fonction f():\n    retourner 1\nx = f(\n");
    std::fs::write(ici.join("a.fe"), "").unwrap();
    e.erreurs("a.fe");
    // Le programme ne se lit plus, mais la fonction reste proposée.
    let choix = e.a("completion", &chemin, 2, 6, "");
    assert!(choix.contains("\"label\":\"f\""), "{choix}");
    let refus = e.demander(
        "textDocument/formatting",
        &format!(r#"{{"textDocument":{{"uri":"{chemin}"}},"options":{{}}}}"#),
    );
    assert!(refus.contains("error"), "{refus}");
    // Des positions hors du texte ne font rien d'autre qu'une réponse vide.
    assert!(e.a("hover", &chemin, 900, 900, "").contains("\"result\""));
}
