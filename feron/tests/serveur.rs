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
