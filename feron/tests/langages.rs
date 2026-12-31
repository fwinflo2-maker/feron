//! Bibliothèques des autres langages, avec leurs vrais programmes.
//!
//! Un langage absent de l'ordinateur fait passer son essai, sauf si
//! `FERON_LANGAGES=tout` : c'est ce que demande la vérification sur GitHub.

use std::path::{Path, PathBuf};
use std::process::{Command, Output};

fn dossier(nom: &str, fichiers: &[(&str, &str)]) -> PathBuf {
    let ici = std::env::temp_dir().join(format!("feron-langages-{}-{nom}", std::process::id()));
    let _ = std::fs::remove_dir_all(&ici);
    std::fs::create_dir_all(&ici).unwrap();
    for (nom, texte) in fichiers {
        let fichier = ici.join(nom);
        std::fs::create_dir_all(fichier.parent().unwrap()).unwrap();
        std::fs::write(fichier, texte).unwrap();
    }
    ici
}

fn lancer(ici: &Path, arguments: &[&str]) -> Output {
    Command::new(env!("CARGO_BIN_EXE_feron"))
        .current_dir(ici)
        .env("PYTHONUTF8", "1")
        .args(arguments)
        .output()
        .unwrap()
}

/// `None` si le langage n'est pas installé.
fn essayer(ici: &Path, programme: &str) -> Option<(String, String)> {
    std::fs::write(ici.join("programme.fe"), programme).unwrap();
    let fait = lancer(ici, &["programme.fe"]);
    let erreurs = String::from_utf8_lossy(&fait.stderr).into_owned();
    let tout = std::env::var("FERON_LANGAGES").is_ok_and(|v| v == "tout");
    if erreurs.contains("est introuvable sur cet ordinateur") && !tout {
        return None;
    }
    let sortie = String::from_utf8_lossy(&fait.stdout).replace("\r\n", "\n");
    Some((sortie, erreurs))
}

fn verifier(ici: &Path, programme: &str, attendu: &str) {
    if let Some((sortie, erreurs)) = essayer(ici, programme) {
        assert_eq!(sortie, attendu, "{erreurs}");
        assert_eq!(erreurs, "");
    }
}

const MESURES: &str = r#"
class Compte {
  constructor(nom) { this.nom = nom; this.solde = 0; }
  deposer(somme) { this.solde += somme; return this; }
  get riche() { return this.solde > 100; }
  *mouvements() { yield 1; yield "deux"; }
  toString() { return `${this.nom} : ${this.solde}`; }
}
const attente = (ms) => new Promise((fini) => setTimeout(() => fini("arrivé"), ms));
module.exports = {
  Compte, attente, infini: 1e400, grand: 2n ** 80n,
  additionner: (a, b) => a + b,
  fiche: ({ nom, age = 3 } = {}) => ({ nom, age, tags: ["é", null, true] }),
  appliquer: (f, liste) => liste.map((x) => f(x)),
  refuser() { throw new RangeError("hors limites"); },
  parler() { console.log("depuis JavaScript"); },
};
"#;

#[test]
fn javascript() {
    let ici = dossier("js", &[("node_modules/mesures/index.js", MESURES)]);
    verifier(
        &ici,
        r#"importer mesures depuis javascript
importer Compte, attente depuis javascript.mesures
importer basename depuis javascript.path

afficher(mesures.additionner(2, 3), mesures.additionner("a", "é"), mesures.additionner(0.5, 1))
afficher(mesures.grand, mesures.infini)
afficher(mesures.fiche(nom="Awa"))
afficher(basename("/a/b.txt"))

compte = Compte("Awa")
afficher("avant")
compte.deposer(50).deposer(70)
mesures.parler()
afficher("après")
afficher(compte, compte.riche, compte.solde)
compte.solde = 7
afficher(compte.solde, est_un(compte, Compte))
afficher([m pour m dans compte.mouvements()])

base = 10
afficher(mesures.appliquer(fonction(x): x * base, [1, 2]))
afficher(attendre attente(5))

essayer:
    mesures.refuser()
sauf ErreurLangage comme e:
    afficher("refus", texte(e))

fonction fautive(x):
    retourner x / 0

essayer:
    mesures.appliquer(fautive, [1])
sauf ErreurCalcul:
    afficher("l'erreur de Feron revient")

essayer:
    mesures.absente
sauf ErreurAttribut:
    afficher("absente")
"#,
        "5 aé 1.5\n1208925819614629174706176 inf\n{\"nom\": \"Awa\", \"age\": 3, \"tags\": [\"é\", rien, vrai]}\nb.txt\navant\ndepuis JavaScript\naprès\nAwa : 120 vrai 120\n7 vrai\n[1, \"deux\"]\n[10, 20]\narrivé\nrefus JavaScript signale RangeError : hors limites\nl'erreur de Feron revient\nabsente\n",
    );
}

#[test]
fn un_module_qui_ne_sait_que_s_importer() {
    let ici = dossier(
        "esm",
        &[
            (
                "node_modules/@equipe/moderne/package.json",
                r#"{"name": "@equipe/moderne", "type": "module", "exports": {".": {"import": "./src/index.js"}}}"#,
            ),
            (
                "node_modules/@equipe/moderne/src/index.js",
                "await 0; export default function saluer(n) { return 'bonjour ' + n; }\nexport const version = 3;\n",
            ),
        ],
    );
    verifier(
        &ici,
        "importer javascript\nm = javascript.charger(\"@equipe/moderne\")\nafficher(m(\"Awa\"), m.version)\n",
        "bonjour Awa 3\n",
    );
}

#[test]
fn java() {
    let ici = dossier("java", &[]);
    verifier(
        &ici,
        r#"importer ArrayList, HashMap, Collections depuis java.util
importer Math, Integer, StringBuilder depuis java
importer BigInteger depuis java.math

liste = ArrayList([3, 1, 2])
Collections.sort(liste)
afficher(longueur(liste), liste[0], liste[-1], liste)
liste.add("quatre")
afficher([x pour x dans liste], "quatre" dans liste)
liste[0] = 9
afficher(liste.get(0))
ages = HashMap()
ages["Awa"] = 31
afficher(ages["Awa"], dictionnaire(ages), "Awa" dans ages)
afficher(Math.max(3, 4), Math.sqrt(16), Math.PI > 3)
afficher(Integer.parseInt("42"), Integer.MAX_VALUE)
afficher(StringBuilder("é").append(1).append("x"))
afficher(BigInteger("2").pow(80))
liste = ArrayList([3, 1, 2])
liste.sort(fonction(a, b): b - a)
afficher(liste)
afficher(ArrayList([1, 2, 3]).stream().map(fonction(x): x * 2).toList())
essayer:
    Integer.parseInt("x")
sauf ErreurLangage:
    afficher("refusé")
essayer:
    ages["Zoé"]
sauf ErreurAccès:
    afficher("absente")
"#,
        "3 1 3 [1, 2, 3]\n[1, 2, 3, \"quatre\"] vrai\n9\n31 {\"Awa\": 31} vrai\n4 4.0 vrai\n42 2147483647\né1x\n1208925819614629174706176\n[3, 2, 1]\n[2, 4, 6]\nrefusé\nabsente\n",
    );
}

#[test]
fn php() {
    let ici = dossier(
        "php",
        &[(
            "vendor/autoload.php",
            r#"<?php
namespace Boutique;
class Panier implements \Countable, \IteratorAggregate {
    const TAUX = 18;
    public $client = "Awa";
    private $lignes = [];
    function ajouter(string $nom, int $prix = 5) { $this->lignes[$nom] = $prix; return $this; }
    function total() { return array_sum($this->lignes); }
    function count(): int { return count($this->lignes); }
    function getIterator(): \Iterator { return new \ArrayIterator(array_keys($this->lignes)); }
    function trier(callable $f) { uasort($this->lignes, $f); return $this; }
    static function vide() { return new self; }
    function casser() { throw new \DomainException("cassé"); }
}
"#,
        )],
    );
    verifier(
        &ici,
        r#"importer Panier depuis php.Boutique
importer strtoupper, str_replace depuis php

afficher(strtoupper("abc"), str_replace("a", "é", "bas"))
panier = Panier()
panier.ajouter("thé", 12).ajouter("pain").ajouter(prix=3, nom="sel")
afficher(panier.total(), longueur(panier), panier.client, Panier.TAUX)
afficher([x pour x dans panier])
panier.trier(fonction(a, b): a - b)
afficher([x pour x dans panier])
panier.client = "Zoé"
afficher(panier.client, longueur(Panier.vide()))
essayer:
    panier.casser()
sauf ErreurLangage comme e:
    afficher(texte(e))
"#,
        "ABC bés\n20 3 Awa 18\n[\"thé\", \"pain\", \"sel\"]\n[\"sel\", \"pain\", \"thé\"]\nZoé 0\nPHP signale DomainException : cassé\n",
    );
}

#[test]
fn ruby() {
    let ici = dossier("ruby", &[]);
    verifier(
        &ici,
        r#"importer Set, Time, Comparable depuis ruby
importer ruby

ensemble = Set([3, 1, 3])
afficher(longueur(ensemble), 3 dans ensemble, [x pour x dans ensemble])
ruby.charger("json")
importer JSON depuis ruby
afficher(JSON.generate({"nom": "Awa", "notes": [1, 2.5]}))
afficher(JSON.parse("[1, null, true]"))
essayer:
    JSON.parse("{")
sauf ErreurLangage:
    afficher("illisible")
"#,
        "2 vrai [3, 1]\n{\"nom\":\"Awa\",\"notes\":[1,2.5]}\n[1, rien, vrai]\nillisible\n",
    );
}

#[test]
fn csharp() {
    let ici = dossier("csharp", &[]);
    verifier(
        &ici,
        r#"importer StringBuilder depuis csharp.System.Text
importer List, Dictionary depuis csharp.System.Collections.Generic
importer Math, Console, DateTime depuis csharp

afficher(Math.Sqrt(16), Math.Max(3, 4))
afficher(StringBuilder("é").Append("suite"))
ages = Dictionary["String", "Int32"]()
ages["Awa"] = 31
afficher(ages["Awa"], dictionnaire(ages), longueur(ages))
liste = List([3, 1, 2])
liste.Sort(fonction(a, b): a - b)
afficher([x pour x dans liste], liste[-1])
afficher("avant")
Console.WriteLine("depuis {0}", "C#")
afficher(DateTime(2026, 12, 31).AddDays(1).Year)
essayer:
    Math.Sqrt("x")
sauf ErreurType:
    afficher("refusé")
"#,
        "4.0 4\nésuite\n31 {\"Awa\": 31} 1\n[1, 2, 3] 3\navant\ndepuis C#\n2027\nrefusé\n",
    );
}

#[test]
fn deux_langages_ensemble() {
    let ici = dossier("deux", &[]);
    verifier(
        &ici,
        r#"importer Set depuis ruby
importer JSON depuis javascript
s = Set([1])
afficher(s == JSON, s != JSON)
afficher(JSON.stringify([x pour x dans s]))
essayer:
    JSON.stringify(s)
sauf ErreurType:
    afficher("pas à lui")
"#,
        "faux vrai\n[1]\npas à lui\n",
    );
}

#[test]
fn ce_qui_est_refuse() {
    let ici = dossier("refus", &[("x.fe", "importer JSON depuis javascript\n")]);
    let fait = lancer(&ici, &["--isolé", "x.fe"]);
    assert_eq!(fait.status.code(), Some(1));
    let fait = lancer(&ici, &["--enregistrer", "journal", "x.fe"]);
    let erreurs = String::from_utf8_lossy(&fait.stderr).into_owned();
    assert!(erreurs.contains("ne se rejoue pas"), "{erreurs}");
    // Un module du projet passe avant le langage du même nom.
    let ici = dossier("local", &[("ruby.fe", "nom = \"à moi\"\n")]);
    verifier(&ici, "importer nom depuis ruby\nafficher(nom)\n", "à moi\n");
    let ici = dossier("inconnu", &[]);
    if let Some((_, erreurs)) = essayer(&ici, "importer pas_la depuis javascript\n") {
        assert!(erreurs.contains("feron installer npm:pas_la"), "{erreurs}");
    }
}
