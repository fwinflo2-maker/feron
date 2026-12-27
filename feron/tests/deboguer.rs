//! Dialogue avec `feron deboguer`, comme le ferait un éditeur.

use std::io::{BufRead, BufReader, Read, Write};
use std::path::PathBuf;
use std::process::{Child, ChildStdout, Command, Stdio};
use std::time::{Duration, Instant};

struct Editeur {
    adaptateur: Child,
    lecteur: BufReader<ChildStdout>,
    dernier: usize,
    dossier: PathBuf,
    /// Textes affichés par le programme jusqu'ici.
    affiche: String,
    /// Avis reçus avant la réponse attendue.
    avis: Vec<String>,
}

impl Editeur {
    fn ouvrir(nom: &str, fichiers: &[(&str, &str)]) -> Self {
        let dossier = std::env::temp_dir().join(format!("feron-pas-{nom}-{}", std::process::id()));
        std::fs::create_dir_all(&dossier).unwrap();
        for (nom, texte) in fichiers {
            std::fs::write(dossier.join(nom), texte).unwrap();
        }
        let mut adaptateur = Command::new(env!("CARGO_BIN_EXE_feron"))
            .arg("deboguer")
            .env("FERON_PYTHON", "python-absent")
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .spawn()
            .unwrap();
        let lecteur = BufReader::new(adaptateur.stdout.take().unwrap());
        let mut editeur = Self {
            adaptateur,
            lecteur,
            dernier: 0,
            dossier,
            affiche: String::new(),
            avis: Vec::new(),
        };
        let reponse = editeur.demander("initialize", r#"{"adapterID":"feron"}"#);
        assert!(reponse.contains("supportsConfigurationDoneRequest"));
        editeur
    }

    fn chemin(&self, nom: &str) -> String {
        format!("{:?}", self.dossier.join(nom).to_str().unwrap())
    }

    fn recevoir(&mut self) -> String {
        let mut taille = 0;
        loop {
            let mut ligne = String::new();
            let lus = self.lecteur.read_line(&mut ligne).unwrap();
            assert!(lus > 0, "adaptateur fermé");
            if ligne.trim().is_empty() {
                break;
            }
            if let Some(n) = ligne.strip_prefix("Content-Length: ") {
                taille = n.trim().parse().unwrap();
            }
        }
        let mut octets = vec![0; taille];
        self.lecteur.read_exact(&mut octets).unwrap();
        let message = String::from_utf8(octets).unwrap();
        if message.contains(r#""event":"output""#) {
            let (_, ecrit) = message.split_once(r#""output":""#).unwrap();
            self.affiche += &ecrit[..ecrit.len() - 3]
                .replace("\\n", "\n")
                .replace("\\\"", "\"");
        }
        message
    }

    fn demander(&mut self, commande: &str, arguments: &str) -> String {
        self.dernier += 1;
        let seq = self.dernier;
        let json = format!(
            r#"{{"seq":{seq},"type":"request","command":"{commande}","arguments":{arguments}}}"#
        );
        let entree = self.adaptateur.stdin.as_mut().unwrap();
        write!(entree, "Content-Length: {}\r\n\r\n{json}", json.len()).unwrap();
        entree.flush().unwrap();
        loop {
            let message = self.recevoir();
            if message.contains(&format!(r#""request_seq":{seq},"#)) {
                return message;
            }
            self.avis.push(message);
        }
    }

    fn attendre(&mut self, evenement: &str) -> String {
        let cherche = format!(r#""event":"{evenement}""#);
        if let Some(rang) = self.avis.iter().position(|a| a.contains(&cherche)) {
            return self.avis.drain(..=rang).next_back().unwrap();
        }
        loop {
            let message = self.recevoir();
            if message.contains(&cherche) {
                return message;
            }
            assert!(
                !message.contains(r#""event":"terminated""#),
                "programme fini avant « {evenement} » :\n{}",
                self.affiche
            );
        }
    }

    /// Lance le programme avec ces points d'arrêt et ces filtres d'erreurs.
    fn lancer(&mut self, points: &str, filtres: &str, plus: &str) -> String {
        let chemin = self.chemin("essai.fe");
        let reponse = self.demander("launch", &format!(r#"{{"program":{chemin}{plus}}}"#));
        assert!(reponse.contains(r#""success":true"#), "{reponse}");
        self.attendre("initialized");
        let places = self.points("essai.fe", points);
        self.demander(
            "setExceptionBreakpoints",
            &format!(r#"{{"filters":[{filtres}]}}"#),
        );
        self.demander("configurationDone", "{}");
        places
    }

    fn points(&mut self, nom: &str, points: &str) -> String {
        let chemin = self.chemin(nom);
        self.demander(
            "setBreakpoints",
            &format!(r#"{{"source":{{"path":{chemin}}},"breakpoints":[{points}]}}"#),
        )
    }

    /// Noms et lignes des appels en cours, du plus récent au plus ancien.
    fn pile(&mut self) -> Vec<(String, usize)> {
        let pile = self.demander("stackTrace", r#"{"threadId":1}"#);
        let appels = pile.split(r#"{"id":"#).skip(1);
        appels
            .map(|a| {
                let entre = |debut: &str, fin: char| {
                    let (_, suite) = a.split_once(debut).unwrap();
                    suite.split(fin).next().unwrap().to_string()
                };
                let ligne = entre(r#""line":"#, ',').parse().unwrap();
                (entre(r#""name":""#, '"'), ligne)
            })
            .collect()
    }

    fn ligne(&mut self) -> usize {
        self.pile()[0].1
    }

    /// Fait un pas et donne la ligne où il s'arrête.
    fn pas(&mut self, commande: &str) -> usize {
        self.demander(commande, r#"{"threadId":1}"#);
        self.attendre("stopped");
        self.ligne()
    }

    /// Valeur d'une expression dans l'appel de ce rang, 0 pour le plus récent.
    fn calculer(&mut self, expression: &str, rang: usize) -> String {
        let cadre = self.pile().len() - rang;
        let reponse = self.demander(
            "evaluate",
            &format!(r#"{{"expression":{expression:?},"frameId":{cadre},"context":"watch"}}"#),
        );
        for nom in [r#""result":""#, r#""message":""#] {
            if let Some((_, suite)) = reponse.split_once(nom) {
                let fin = suite.find(r#"","#).or_else(|| suite.find(r#""}"#));
                return suite[..fin.unwrap()].to_string();
            }
        }
        panic!("{reponse}")
    }

    /// Contenu d'une portée (0 : la première) de l'appel le plus récent.
    fn portee(&mut self, rang: usize) -> String {
        let cadre = self.pile().len();
        let portees = self.demander("scopes", &format!(r#"{{"frameId":{cadre}}}"#));
        let numero = portees
            .split(r#""variablesReference":"#)
            .nth(rang + 1)
            .and_then(|s| s.split(',').next())
            .unwrap()
            .to_string();
        self.demander(
            "variables",
            &format!(r#"{{"variablesReference":{numero}}}"#),
        )
    }

    fn finir(&mut self) -> String {
        self.demander("continue", r#"{"threadId":1}"#);
        self.attendre("exited")
    }
}

impl Drop for Editeur {
    fn drop(&mut self) {
        let _ = self.adaptateur.kill();
        let _ = self.adaptateur.wait();
        let _ = std::fs::remove_dir_all(&self.dossier);
    }
}

const PROGRAMME: &str = "\
fonction double(n):
    résultat = n * 2
    retourner résultat

total = 0
pour i dans [1, 2, 3]:
    total += double(i)

afficher(total)
";

#[test]
fn points_d_arret_et_pas_a_pas() {
    let mut e = Editeur::ouvrir("pas", &[("essai.fe", PROGRAMME)]);
    // La ligne 4 est vide : le point descend à la suivante.
    let places = e.lancer(
        r#"{"line":4},{"line":3,"condition":"n == 2"},{"line":99}"#,
        "",
        "",
    );
    assert!(
        places.contains(
            r#"{"verified":true,"line":5},{"verified":true,"line":3},{"verified":false,"line":99"#
        ),
        "{places}"
    );
    let arret = e.attendre("stopped");
    assert!(arret.contains(r#""reason":"breakpoint""#), "{arret}");
    assert_eq!(e.pile(), [("programme".to_string(), 5)]);
    assert_eq!(e.pas("next"), 6);
    assert_eq!(e.pas("next"), 7);
    assert_eq!(e.pas("stepIn"), 2);
    assert_eq!(e.pile(), [("double()".into(), 2), ("programme".into(), 7)]);
    // « résultat » n'a pas encore de valeur.
    let locales = e.portee(0);
    assert!(locales.contains(r#""name":"n","value":"1""#), "{locales}");
    assert!(!locales.contains("résultat"), "{locales}");
    assert_eq!(e.pas("stepOut"), 7);
    // Un pas par-dessus l'appel s'arrête au point placé dedans.
    assert_eq!(e.pas("next"), 3);
    assert_eq!(e.calculer("résultat + n", 0), "6");
    assert_eq!(e.calculer("total + i", 1), "4");
    assert_eq!(e.calculer("[résultat + k pour k dans [1, 2]]", 0), "[5, 6]");
    assert!(e.calculer("résulta", 0).contains("résulta"));
    assert!(e.calculer("n = 3", 0).contains("passez par la liste"));
    // Un calcul ne s'arrête pas aux points qu'il rencontre.
    assert_eq!(e.calculer("double(2)", 0), "4");
    e.points("essai.fe", "");
    let fin = e.finir();
    assert!(fin.contains(r#""exitCode":0"#), "{fin}");
    assert_eq!(e.affiche, "12\n");
    e.attendre("terminated");
}

#[test]
fn valeurs_et_histoire() {
    let programme = "\
classe Compte:
    fonction __créer__(soi, nom):
        soi.nom = nom
        soi._solde = 5
        soi.moi = soi

    fonction vider(soi):
        ancien = soi._solde
        soi._solde = 0
        retourner ancien

fonction compteur(pas):
    n = 10
    fonction avancer():
        suites = [x + pas pour x dans [1, 2, 3]]
        retourner suites[0] + n
    retourner avancer

c = Compte(\"Léa\")
notes = {\"maths\": [12, 15], \"dessin\": 18}
longue = [0] * 5000
prix = 4
somme = prix * 3
compteur(1)()
c.vider()
";
    let mut e = Editeur::ouvrir("valeurs", &[("essai.fe", programme)]);
    e.lancer(r#"{"line":16},{"line":9}"#, "", "");
    e.attendre("stopped");
    // Les variables prises à la fonction englobante se voient aussi.
    let locales = e.portee(0);
    for attendu in [r#""name":"n","value":"10""#, r#""name":"pas","value":"1""#] {
        assert!(locales.contains(attendu), "{locales}");
    }
    assert_eq!(e.calculer("n + pas", 0), "11");
    let globales = e.portee(1);
    assert!(
        globales.contains(r#""name":"prix","value":"4""#),
        "{globales}"
    );
    assert!(
        globales.contains(r#""indexedVariables":5000"#),
        "{globales}"
    );
    // Les fonctions et les classes encombreraient la liste.
    assert!(!globales.contains("compteur"), "{globales}");
    assert!(e.calculer("pourquoi somme", 1).contains("prix * 3"));
    let ouvrir = |e: &mut Editeur, dans: &str, nom: &str, plus: &str| {
        let (_, suite) = dans.split_once(&format!(r#""name":"{nom}""#)).unwrap();
        let (_, suite) = suite.split_once(r#""variablesReference":"#).unwrap();
        let numero = suite.split([',', '}']).next().unwrap();
        e.demander(
            "variables",
            &format!(r#"{{"variablesReference":{numero}{plus}}}"#),
        )
    };
    let notes = ouvrir(&mut e, &globales, "notes", "");
    let maths = ouvrir(&mut e, &notes, r#"[\"maths\"]"#, "");
    assert!(maths.contains(r#""name":"[1]","value":"15""#), "{maths}");
    let tranche = ouvrir(&mut e, &globales, "longue", r#","start":4000,"count":2"#);
    assert!(
        tranche.contains("[4001]") && !tranche.contains("[4002]"),
        "{tranche}"
    );
    assert_eq!(e.pas("continue"), 9);
    assert_eq!(e.calculer("soi._solde + ancien", 0), "10");
    let moi = e.portee(0);
    let moi = ouvrir(&mut e, &moi, "soi", "");
    assert!(moi.contains(r#""name":"nom","value":"\"Léa\"""#), "{moi}");
    e.finir();
}

/// Un changement fait depuis la liste des variables suit les règles du langage.
#[test]
fn changer_une_variable() {
    let programme = "\
classe Compte:
    fonction __créer__(soi):
        soi.solde = 5

fonction total(prix, nombre):
    remise = 1
    fonction net():
        retourner prix * nombre - remise
    résultat = net()
    retourner résultat

c = Compte()
notes = {\"maths\": [12, 15]}
fixe = (1, 2)
base = 2
constante TAUX = 3
toujours double = base * 2
afficher(total(10, base))
afficher(base, double, notes, c.solde)
";
    let mut e = Editeur::ouvrir("changer", &[("essai.fe", programme)]);
    e.lancer(r#"{"line":9},{"line":19}"#, "", "");
    e.attendre("stopped");
    let numero = |dans: &str, nom: &str| {
        let (_, suite) = dans.split_once(&format!(r#""name":"{nom}""#)).unwrap();
        let (_, suite) = suite.split_once(r#""variablesReference":"#).unwrap();
        suite.split([',', '}']).next().unwrap().to_string()
    };
    let changer = |e: &mut Editeur, ou: &str, nom: &str, valeur: &str| {
        let arguments =
            format!(r#"{{"variablesReference":{ou},"name":"{nom}","value":{valeur:?}}}"#);
        e.demander("setVariable", &arguments)
    };
    // Les numéros de portées sont donnés dans l'ordre : locales, puis programme.
    let portees = |e: &mut Editeur| {
        let cadre = e.pile().len();
        let recu = e.demander("scopes", &format!(r#"{{"frameId":{cadre}}}"#));
        let numeros = recu.split(r#""variablesReference":"#).skip(1);
        numeros
            .map(|s| s.split(',').next().unwrap().to_string())
            .collect::<Vec<_>>()
    };
    let dans = portees(&mut e);
    // `nombre` est partagée avec la fonction intérieure ; le calcul voit l'appel.
    let recu = changer(&mut e, &dans[0], "nombre", "nombre + 1");
    assert!(recu.contains(r#""value":"3""#), "{recu}");
    let recu = changer(&mut e, &dans[0], "remise", "inconnue");
    assert!(recu.contains(r#""success":false"#), "{recu}");
    let recu = changer(&mut e, &dans[0], "résultat", "3");
    assert!(recu.contains("n'a pas de valeur ici"), "{recu}");
    assert!(e.calculer("pourquoi nombre", 0).contains("débogueur"));
    assert_eq!(e.pas("next"), 10);
    assert_eq!(e.calculer("résultat", 0), "29");
    // Une variable qui n'appartient qu'à cet appel.
    let dans = portees(&mut e);
    let recu = changer(&mut e, &dans[0], "résultat", "résultat * 2");
    assert!(recu.contains(r#""value":"58""#), "{recu}");
    assert_eq!(e.pas("continue"), 19);
    let dans = portees(&mut e);
    let variables = e.portee(0);
    let recu = changer(&mut e, &dans[0], "base", "7");
    assert!(recu.contains(r#""value":"7""#), "{recu}");
    let recu = changer(&mut e, &dans[0], "double", "1");
    assert!(recu.contains(r#""success":false"#), "{recu}");
    let recu = changer(&mut e, &dans[0], "TAUX", "1");
    assert!(recu.contains("est une constante"), "{recu}");
    let recu = changer(&mut e, &dans[0], "total", "1");
    assert!(recu.contains("n'a pas de valeur ici"), "{recu}");
    let objet = numero(&variables, "c");
    let recu = changer(&mut e, &objet, "solde", "base * 100");
    assert!(recu.contains(r#""value":"700""#), "{recu}");
    let notes = numero(&variables, "notes");
    let contenu = e.demander("variables", &format!(r#"{{"variablesReference":{notes}}}"#));
    let maths = numero(&contenu, r#"[\"maths\"]"#);
    let recu = changer(&mut e, &maths, "[1]", "20");
    assert!(recu.contains(r#""value":"20""#), "{recu}");
    let recu = changer(&mut e, &maths, "[9]", "20");
    assert!(recu.contains(r#""success":false"#), "{recu}");
    let recu = changer(&mut e, &notes, r#"[\"dessin\"]"#, "20");
    assert!(recu.contains("n'est plus dans"), "{recu}");
    let fixe = numero(&variables, "fixe");
    let recu = changer(&mut e, &fixe, "[0]", "9");
    assert!(recu.contains("ne se modifie pas"), "{recu}");
    assert!(e.calculer("pourquoi base", 0).contains("débogueur"));
    assert!(e.finir().contains(r#""exitCode":0"#));
    assert!(e.affiche.starts_with("58\n7 14 "), "{}", e.affiche);
    assert!(e.affiche.contains("[12, 20]") && e.affiche.contains("700"));
}

#[test]
fn erreurs() {
    let programme = "\
fonction diviser(a, b):
    retourner a / b

pour i dans [1, 2]:
    essayer:
        diviser(i, 0)
    sauf ErreurCalcul:
        afficher(\"rattrapée\")
diviser(7, 0)
";
    let fichiers = [("essai.fe", programme)];
    let mut e = Editeur::ouvrir("erreur", &fichiers);
    e.lancer("", r#""non_rattrapees""#, "");
    let arret = e.attendre("stopped");
    assert!(arret.contains(r#""reason":"exception""#), "{arret}");
    assert_eq!(e.pile(), [("diviser()".into(), 2), ("programme".into(), 9)]);
    assert_eq!(e.calculer("a", 0), "7");
    let fin = e.finir();
    assert!(fin.contains(r#""exitCode":1"#), "{fin}");
    assert!(
        e.affiche.contains("rattrapée\nrattrapée\n"),
        "{}",
        e.affiche
    );
    assert!(e.affiche.contains("Erreur de calcul"), "{}", e.affiche);
    drop(e);

    let mut e = Editeur::ouvrir("erreurs", &fichiers);
    e.lancer("", r#""toutes""#, "");
    for i in ["1", "2", "7"] {
        e.attendre("stopped");
        assert_eq!(e.calculer("a", 0), i);
        e.demander("continue", "{}");
    }
    e.attendre("exited");
}

#[test]
fn clavier_modules_et_arguments() {
    let programme = "\
importer outil, système_absent_ou_pas dans_un_essai
";
    // Un programme mal écrit se termine en disant pourquoi.
    let mut e = Editeur::ouvrir("syntaxe", &[("essai.fe", programme)]);
    let places = e.lancer(r#"{"line":1}"#, "", "");
    assert!(places.contains(r#""verified":false"#), "{places}");
    e.attendre("exited");
    assert!(e.affiche.contains("Erreur"), "{}", e.affiche);
    drop(e);

    let programme = "\
importer outil
depuis programme importer arguments
nom = demander(\"Nom ? \")
outil.saluer(nom)
afficher(arguments())
";
    let outil = "fonction saluer(nom):\n    message = \"Bonjour \" + nom\n    afficher(message)\n";
    let mut e = Editeur::ouvrir("clavier", &[("essai.fe", programme), ("outil.fe", outil)]);
    e.points("outil.fe", r#"{"line":3}"#);
    e.lancer("", "", r#","args":["un","deux"],"stopOnEntry":true"#);
    assert!(e.attendre("stopped").contains(r#""reason":"entry""#));
    assert_eq!(e.ligne(), 1);
    e.demander("continue", "{}");
    while !e.affiche.contains("Nom ?") {
        e.attendre("output");
    }
    // Hors d'un arrêt, la console sert de clavier.
    e.demander("evaluate", r#"{"expression":"Zoé","context":"repl"}"#);
    e.attendre("stopped");
    assert_eq!(e.pile(), [("saluer()".into(), 3), ("programme".into(), 4)]);
    assert_eq!(e.calculer("message", 0), r#"\"Bonjour Zoé\""#);
    e.finir();
    assert!(e.affiche.contains("Bonjour Zoé\n"), "{}", e.affiche);
    assert!(e.affiche.contains("un") && e.affiche.contains("deux"));
}

#[test]
fn pause_et_arret() {
    let boucle = "i = 0\ntant que vrai:\n    i += 1\n";
    let mut e = Editeur::ouvrir("pause", &[("essai.fe", boucle)]);
    e.lancer("", "", "");
    let refus = e.demander("stackTrace", r#"{"threadId":1}"#);
    assert!(refus.contains(r#""success":false"#), "{refus}");
    e.demander("pause", r#"{"threadId":1}"#);
    assert!(e.attendre("stopped").contains(r#""reason":"pause""#));
    assert!(e.ligne() >= 1);
    // Un point placé pendant l'arrêt compte aussitôt.
    e.points("essai.fe", r#"{"line":3}"#);
    assert_eq!(e.pas("continue"), 3);
    e.points("essai.fe", "");
    e.demander("continue", "{}");
    // Une boucle sans fin n'empêche pas de quitter.
    let debut = Instant::now();
    e.demander("disconnect", "{}");
    e.adaptateur.wait().unwrap();
    assert!(debut.elapsed() < Duration::from_secs(5));
}

/// Une application du dépôt, en plusieurs fichiers, et ce qu'elle doit afficher.
fn application(nom: &str, module: &str) -> (Editeur, String) {
    let dossier = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("../applications")
        .join(nom);
    let lire = |fichier: String| {
        let texte = std::fs::read_to_string(dossier.join(fichier)).unwrap();
        texte.replace("\r\n", "\n")
    };
    let (programme, outils) = (lire(format!("{nom}.fe")), lire(format!("{module}.fe")));
    let module = format!("{module}.fe");
    let fichiers = [("essai.fe", &*programme), (&*module, &*outils)];
    let editeur = Editeur::ouvrir(nom, &fichiers);
    (editeur, lire(format!("{nom}.attendu")))
}

fn lignes(e: &mut Editeur) -> Vec<usize> {
    e.pile().into_iter().map(|(_, ligne)| ligne).collect()
}

/// Des arrêts dans les modules ne changent rien à ce que le programme affiche.
#[test]
fn applications_du_depot() {
    let (mut e, attendu) = application("bibliotheque", "modeles");
    e.points("modeles.fe", r#"{"line":129,"condition":"code == \"R1\""}"#);
    e.lancer("", r#""non_rattrapees""#, "");
    e.attendre("stopped");
    assert_eq!(lignes(&mut e), [129, 12]);
    assert_eq!(e.calculer("nom", 0), r#"\"Koffi\""#);
    assert_eq!(e.calculer("document.titre", 0), r#"\"Sciences du mois\""#);
    assert_eq!(e.calculer("longueur(b.catalogue())", 1), "4");
    // Le pas entre dans la méthode d'un autre objet.
    assert_eq!(e.pas("stepIn"), 80);
    assert_eq!(e.calculer("soi.nombre", 0), "0");
    // L'appel finit la ligne 129 : on ressort sur l'instruction suivante.
    assert_eq!(e.pas("stepOut"), 130);
    assert_eq!(e.pile().len(), 2);
    assert_eq!(e.pas("next"), 131);
    assert!(e.finir().contains(r#""exitCode":0"#));
    assert_eq!(e.affiche, attendu);

    let (mut e, attendu) = application("entreprise", "modeles");
    e.points("modeles.fe", r#"{"line":78}"#);
    e.lancer("", "", "");
    e.attendre("stopped");
    // Une propriété calculée dans un texte, dans une boucle.
    assert_eq!(lignes(&mut e), [78, 31, 21]);
    assert_eq!(e.calculer("soi.nom", 0), r#"\"Awa\""#);
    assert_eq!(e.calculer("employé.rôle()", 2), r#"\"directeur\""#);
    assert!(e.portee(0).contains(r#""name":"soi""#));
    e.points("modeles.fe", "");
    assert!(e.finir().contains(r#""exitCode":0"#));
    assert_eq!(e.affiche, attendu);

    // Un arrêt au milieu d'un « tout ou rien », puis après son annulation.
    let (mut e, attendu) = application("paiement", "paiements");
    e.points(
        "paiements.fe",
        r#"{"line":120,"condition":"montant.centimes == 9000"}"#,
    );
    e.lancer(r#"{"line":24}"#, r#""non_rattrapees""#, "");
    e.attendre("stopped");
    assert_eq!(lignes(&mut e), [120, 12, 22]);
    assert_eq!(e.calculer("soi.total.centimes", 0), "22500");
    assert_eq!(e.pas("continue"), 24);
    assert_eq!(e.calculer("caisse.total.centimes", 0), "13500");
    e.points("essai.fe", "");
    assert!(e.finir().contains(r#""exitCode":0"#));
    assert_eq!(e.affiche, attendu);
}
