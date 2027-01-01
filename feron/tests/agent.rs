//! `feron agent` parle aux assistants : un message JSON par ligne, dans la
//! révision actuelle du protocole MCP comme dans les précédentes.

use feron::dialogue::{champ, champ_liste, champ_oui, champ_texte, comprendre, texte};
use feron::valeurs::Valeur;
use std::io::Write;
use std::process::{Command, Stdio};

/// Envoie ces messages et rend les réponses, une par ligne.
fn dialoguer(messages: &[String]) -> Vec<Valeur> {
    let mut enfant = Command::new(env!("CARGO_BIN_EXE_feron"))
        .arg("agent")
        .env("FERON_PYTHON", "python-absent")
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .spawn()
        .unwrap();
    let mut entree = enfant.stdin.take().unwrap();
    for message in messages {
        writeln!(entree, "{message}").unwrap();
    }
    drop(entree);
    let fini = enfant.wait_with_output().unwrap();
    assert!(fini.status.success());
    let sortie = String::from_utf8(fini.stdout).unwrap();
    sortie
        .lines()
        .map(|l| comprendre(l).unwrap_or_else(|| panic!("{l}")))
        .collect()
}

const META: &str = r#""_meta":{"io.modelcontextprotocol/protocolVersion":"2026-07-28","io.modelcontextprotocol/clientCapabilities":{}}"#;

fn appel(outil: &str, arguments: &str) -> String {
    format!(
        r#"{{"jsonrpc":"2.0","id":1,"method":"tools/call","params":{{"name":"{outil}","arguments":{arguments},{META}}}}}"#
    )
}

fn appeler(outil: &str, arguments: &str) -> Valeur {
    dialoguer(&[appel(outil, arguments)]).remove(0)
}

fn code(source: &str) -> String {
    format!(r#"{{"code":{}}}"#, texte(source).en_texte())
}

fn dit(reponse: &Valeur) -> String {
    let contenu = champ_liste(reponse, "result.content");
    champ_texte(&contenu[0], "text").unwrap()
}

#[test]
fn la_revision_actuelle_se_passe_de_poignee_de_main() {
    let demande = |id: u32, methode: &str| {
        format!(r#"{{"jsonrpc":"2.0","id":{id},"method":"{methode}","params":{{{META}}}}}"#)
    };
    let reponses = dialoguer(&[demande(1, "server/discover"), demande(2, "tools/list")]);
    let versions = champ_liste(&reponses[0], "result.supportedVersions");
    assert!(matches!(&versions[0], Valeur::Texte(v) if v.as_str() == "2026-07-28"));
    for reponse in &reponses {
        assert_eq!(
            champ_texte(reponse, "result.resultType").unwrap(),
            "complete"
        );
        assert_eq!(champ_texte(reponse, "result.cacheScope").unwrap(), "public");
        assert!(champ(reponse, "result.ttlMs").is_some());
    }
    let outils = champ_liste(&reponses[1], "result.tools");
    assert_eq!(outils.len(), 7);
    for outil in &outils {
        let nom = champ_texte(outil, "name").unwrap();
        assert!(nom.chars().all(|c| c.is_ascii_lowercase() || c == '_'));
        assert_eq!(champ_texte(outil, "inputSchema.type").unwrap(), "object");
    }
}

#[test]
fn les_revisions_precedentes_commencent_par_initialize() {
    let ouvrir = |version: &str| {
        format!(
            r#"{{"jsonrpc":"2.0","id":"a","method":"initialize","params":{{"protocolVersion":"{version}","capabilities":{{}},"clientInfo":{{"name":"essai","version":"1"}}}}}}"#
        )
    };
    let reponses = dialoguer(&[
        ouvrir("2025-06-18"),
        r#"{"jsonrpc":"2.0","method":"notifications/initialized"}"#.into(),
        r#"{"jsonrpc":"2.0","id":2,"method":"ping"}"#.into(),
        r#"{"jsonrpc":"2.0","id":3,"method":"tools/list"}"#.into(),
    ]);
    assert_eq!(reponses.len(), 3);
    assert_eq!(champ_texte(&reponses[0], "id").unwrap(), "a");
    assert_eq!(
        champ_texte(&reponses[0], "result.protocolVersion").unwrap(),
        "2025-06-18"
    );
    assert_eq!(
        champ_texte(&reponses[0], "result.serverInfo.name").unwrap(),
        "feron"
    );
    assert_eq!(champ_liste(&reponses[2], "result.tools").len(), 7);
    let inconnue = dialoguer(&[ouvrir("1999-01-01")]);
    assert_eq!(
        champ_texte(&inconnue[0], "result.protocolVersion").unwrap(),
        "2025-11-25"
    );
}

#[test]
fn les_messages_faux_ont_une_reponse_claire() {
    let reponses = dialoguer(&[
        "{pas du json".into(),
        r#"{"jsonrpc":"2.0","id":1,"method":"tools/list"}"#.into(),
        r#"{"jsonrpc":"2.0","id":2,"method":"tools/list","params":{"_meta":{"io.modelcontextprotocol/protocolVersion":"1900-01-01"}}}"#.into(),
        format!(r#"{{"jsonrpc":"2.0","id":3,"method":"resources/list","params":{{{META}}}}}"#),
        appel("effacer", "{}"),
    ]);
    let codes: Vec<String> = reponses
        .iter()
        .map(|r| match champ(r, "error.code") {
            Some(Valeur::Entier(n)) => n.to_string(),
            _ => "aucun".into(),
        })
        .collect();
    assert_eq!(codes, ["-32700", "-32602", "-32022", "-32601", "-32602"]);
    assert_eq!(
        champ_texte(&reponses[2], "error.data.requested").unwrap(),
        "1900-01-01"
    );
}

#[test]
fn verifier_rend_les_erreurs_en_donnees() {
    let juste = appeler("verifier", &code("afficher(1 + 1)\n"));
    assert!(champ_oui(&juste, "result.structuredContent.valide"));
    let faux = appeler("verifier", &code("prix = 3\nafficher(prx)\n"));
    assert!(!champ_oui(&faux, "result.structuredContent.valide"));
    assert!(!champ_oui(&faux, "result.isError"));
    let erreurs = champ_liste(&faux, "result.structuredContent.erreurs");
    assert!(matches!(
        champ(&erreurs[0], "ligne"),
        Some(Valeur::Entier(2))
    ));
    assert!(dit(&faux).contains("prx"));
    let autre = appeler("verifier", r#"{"chemin":"Cargo.toml"}"#);
    assert!(champ_oui(&autre, "result.isError"));
}

#[test]
fn executer_rend_l_affichage_et_l_erreur() {
    let arguments =
        r#"{"code":"nom = demander()\nafficher(\"Bonjour\", nom)\n1 / 0","entree":"Awa\n"}"#;
    let reponse = appeler("executer", arguments);
    let donnees = champ(&reponse, "result.structuredContent").unwrap();
    assert_eq!(champ_texte(&donnees, "sortie").unwrap(), "Bonjour Awa\n");
    let erreurs = champ_texte(&donnees, "erreurs").unwrap();
    assert!(erreurs.contains("programme.fe, ligne 3"), "{erreurs}");
    assert!(!erreurs.contains("feron-agent"), "{erreurs}");
    assert!(matches!(champ(&donnees, "code"), Some(Valeur::Entier(1))));
}

#[test]
fn executer_ne_donne_acces_a_rien() {
    for source in [
        "importer fichiers\nafficher(fichiers.lire(\"Cargo.toml\"))",
        "importer os",
        "importer réseau\nréseau.obtenir(\"http://127.0.0.1\")",
        "importer fs depuis javascript",
        "importer secret",
    ] {
        let reponse = appeler("executer", &code(source));
        let donnees = champ(&reponse, "result.structuredContent").unwrap();
        assert_eq!(champ_texte(&donnees, "sortie").unwrap(), "", "{source}");
        assert!(
            !matches!(champ(&donnees, "code"), Some(Valeur::Entier(0))),
            "{source}"
        );
    }
}

#[test]
fn executer_arrete_ce_qui_ne_finit_pas() {
    let sans_fin = appeler("executer", &code("tant que vrai:\n    rien\n"));
    assert!(
        dit(&sans_fin).contains("trop longtemps") || dit(&sans_fin).contains("plus de 10 secondes"),
        "{}",
        dit(&sans_fin)
    );
}

#[test]
fn expliquer_dit_d_ou_vient_une_valeur() {
    let arguments =
        r#"{"code":"prix = 10\ntva = 2\nafficher(\"vu\")\ntotal = prix + tva","variable":"total"}"#;
    let reponse = appeler("expliquer", arguments);
    let donnees = champ(&reponse, "result.structuredContent").unwrap();
    let explication = champ_texte(&donnees, "explication").unwrap();
    assert!(
        explication.starts_with("total vaut 12, ligne 4"),
        "{explication}"
    );
    assert!(explication.contains("prix valait 10"), "{explication}");
    assert_eq!(champ_texte(&donnees, "sortie").unwrap(), "vu\n");
    let detourne = r#"{"code":"a = 1","variable":"a\nafficher(3)"}"#;
    assert!(champ_oui(&appeler("expliquer", detourne), "result.isError"));
}

#[test]
fn les_autres_outils_repondent() {
    assert_eq!(dit(&appeler("formater", &code("a=1+ 2"))), "a = 1 + 2\n");
    let python = appeler("traduire_python", &code("print(len('ab'))\n"));
    assert_eq!(
        champ_texte(&python, "result.structuredContent.code").unwrap(),
        "afficher(longueur('ab'))\n"
    );
    assert!(champ_oui(&python, "result.structuredContent.complete"));
    assert!(dit(&appeler("guide", "{}")).starts_with("# Écrire du Feron"));
    assert!(dit(&appeler("vocabulaire", r#"{"mot":"pourquoi"}"#)).contains("Forme :"));
    assert!(champ_oui(&appeler("formater", "{}"), "result.isError"));
}
