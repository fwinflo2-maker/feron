//! L'aide de la commande `feron` : le résumé, et une fiche par commande.

use crate::dire;
use feron::commande::{signaler, USAGE as MAL_ECRITE};
use feron::internes::proche;
use feron::vocabulaire;

pub const USAGE: &str = "\
Utilisation :
  feron                      ouvre la console interactive
  feron programme.fe         exécute un fichier ; ce qui suit va au programme
  feron -c \"2 + 3 * 4\"       exécute un texte et montre sa valeur
  feron verifier             cherche les erreurs du dossier, sans l'exécuter
  feron verifier essai.fe    cherche celles d'un fichier et de ses modules
  feron verifier --types     compare aussi les types que vous avez écrits
  feron suivre essai.fe      le relance quand un fichier change ; une fenêtre
                             reste ouverte et garde ce qu'elle montre
  feron ide                  ouvre l'IDE : écrire, dessiner, exécuter, déboguer ;
                             un dossier ou un fichier peut suivre (Windows)
  feron concevoir vue.fe     dessine une interface et l'écrit en Feron
  feron profiler essai.fe    montre où passe le temps
  feron tester               exécute les fonctions test_... du projet
  feron formater             met en page les fichiers du dossier
  feron formater --vérifier  dit ceux qui sont à mettre en page, sans y toucher
  feron moderniser           remplace les anciens mots du langage (expérimental)
  feron vocabulaire          montre les mots du langage et leur sens
  feron depuis-python a.py   traduit un programme Python et l'écrit dans a.fe

Sites et applications web, avec Atlas (expérimental) :
  feron atlas nouveau site   crée un site
  feron atlas développer     le montre et le refait à chaque changement
  feron atlas servir         le sert, sur tous les cœurs
  feron atlas construire     écrit ses pages gardées, à poser n'importe où
  feron atlas routes         montre ses adresses

Projets et bibliothèques Python :
  feron nouveau mon-projet   crée un projet
  feron installer flask      installe une bibliothèque dans le projet
  feron installer            installe tout ce que le projet énumère
  feron désinstaller flask   retire une bibliothèque du projet
  feron lister               montre les bibliothèques du projet et leur version
  feron actualiser flask     prend la dernière version ; sans nom, de toutes
  feron pip ...              transmet la suite à pip, pour qui le connaît
  feron python               montre le Python employé

Paquets écrits en Feron :
  feron paquet               montre ceux du projet
  feron paquet nouveau geo   crée un paquet à partager
  feron paquet chercher mot  cherche dans le catalogue ; sans mot, montre tout
  feron paquet ajouter geo   ajoute un paquet du catalogue
  feron paquet ajouter ../geo
                             ou celui d'un dossier ou d'une adresse Git,
                             suivie de #dossier s'il n'est pas à la racine
  feron paquet actualiser    prend la version suivante de chacun, ou d'un seul
  feron paquet retirer geo   le retire du projet

À placer avant le nom du programme (expérimental, sans Python) :
  feron --isolé essai.fe     refuse l'accès aux fichiers
  feron --tours 1000000 ...  arrête le programme après ce nombre d'étapes
  feron --mémoire 256 ...    l'arrête s'il emploie plus de 256 Mio
  feron --enregistrer j ...  note dans le journal j l'heure, le hasard et le clavier
  feron --rejouer j ...      refait la même exécution
  feron --types ...          vérifie pendant l'exécution les types écrits,
                             avec ou sans Python ; vaut aussi pour « tester »

Pour comprendre l'interpréteur :
  feron diagnostic           examine l'installation, sans rien changer
  feron serveur              renseigne un éditeur de texte (protocole LSP)
  feron agent                prête ses outils à un assistant (protocole MCP)
  feron deboguer             exécute pas à pas pour un éditeur (protocole DAP)
  feron --jetons \"2 + 3\"     montre les jetons produits par le lexer
  feron --arbre \"2 + 3\"      montre l'arbre produit par le parser
  feron -v                   donne la version ; aussi : feron --version
  feron --aide               montre ce texte

Pour en savoir plus sur une commande : feron aide installer
Pour un mot du langage : feron aide toujours";

/// Les noms d'une commande, le bon en premier, et son mode d'emploi.
const FICHES: [(&[&str], &str); 28] = [
    (
        &["atlas"],
        "\
feron atlas nouveau mon-site
feron atlas développer [dossier] [--port 3000] [--hôte 127.0.0.1]
feron atlas servir [dossier] [--port 3000] [--hôte 0.0.0.0] [--ouvriers 8]
feron atlas construire [dossier]
feron atlas routes [dossier]

Atlas est le cadre web de Feron. Un fichier pages/…/page.fe donne une page,
pages/…/route.fe une adresse qui répond en JSON ou en texte.

  développer   relit les fichiers changés, montre les erreurs dans la page et
               la recharge sans perdre ce qui y est écrit
  servir       répond sur plusieurs cœurs et garde les pages qui le demandent
  construire   écrit dans « sortie » les pages gardées et le dossier public,
               pour un hébergement sans Feron

Le site n'est ouvert qu'à cet ordinateur ; --hôte 0.0.0.0 l'ouvre au réseau.
La variable PORT remplace --port, ATLAS_SECRET la clé qui signe les cookies.",
    ),
    (
        &["programme"],
        "\
feron programme.fe [arguments]

Exécute un programme. Ce qui suit son nom est pour lui :
  feron rapport.fe janvier

L'ancienne extension, .feron, est toujours lue. Si le programme importe une
bibliothèque Python, Feron emploie celles du projet.

Codes de sortie :
  0    tout s'est bien passé
  1    une erreur a arrêté le programme
  2    la commande est mal écrite
  n    le programme a appelé quitter(n)

Réglages, par variable d'environnement :
  FERON_PYTHON     chemin du Python à employer
  FERON_TRACE=1    ajoute aux erreurs la trace complète de Python",
    ),
    (
        &["console"],
        "\
feron

Ouvre la console : une ligne tapée est exécutée tout de suite. Les variables
restent d'une ligne à l'autre. Une ligne vide termine un bloc.

  :aide       rappelle le mode d'emploi
  :quitter    ferme la console

Pour une seule ligne, sans ouvrir la console :
  feron -c \"2 + 3 * 4\"",
    ),
    (
        &["verifier", "vérifier"],
        "\
feron verifier [fichier ou dossier] [--types]

Cherche les erreurs sans exécuter le programme : nom inconnu, module
introuvable, appel mal écrit. Donne aussi des avertissements.

  feron verifier               tout le dossier
  feron verifier essai.fe      un fichier et les modules qu'il importe
  feron verifier --types       compare aussi les types écrits (expérimental)",
    ),
    (
        &["tester"],
        "\
feron tester [fichiers ou dossiers] [--seulement MOT] [--délai SECONDES]

Exécute les fonctions test_... des fichiers test_....fe.

  feron tester                       tous les tests du projet
  feron tester --seulement remise    ceux dont le nom contient « remise »
  feron tester --délai 5             arrête un fichier trop long

Exemple, dans test_calculs.fe :
  fonction test_addition():
      exige 1 + 1 == 2",
    ),
    (
        &["suivre"],
        "\
feron suivre programme.fe

Relance le programme quand un de ses fichiers change. Une fenêtre Feron UI
n'est pas relancée : son code change sur place et elle garde ce qu'elle montre.
Ctrl + C arrête.",
    ),
    (
        &["profiler"],
        "\
feron profiler programme.fe

Exécute le programme, puis montre le nombre d'appels et le temps de chaque
fonction (expérimental). La mesure ralentit le programme : comparez les parts,
pas les durées.",
    ),
    (
        &["formater"],
        "\
feron formater [fichiers ou dossiers] [--vérifier]

Met en page les fichiers, sans changer leur sens : si un seul mot différait,
le fichier ne serait pas touché. Il n'y a pas de réglage.

  feron formater               tout le dossier
  feron formater essai.fe      un fichier
  feron formater --vérifier    ne change rien, renvoie 1 s'il y a du travail",
    ),
    (
        &["agent"],
        "\
feron agent

Prête les outils de Feron à un assistant de programmation, par le protocole
MCP. C'est l'assistant qui lance cette commande ; il suffit de la lui donner :

  {\"mcpServers\": {\"feron\": {\"command\": \"feron\", \"args\": [\"agent\"]}}}

Il peut alors vérifier un programme, l'exécuter, demander d'où vient une
valeur, le mettre en page, traduire du Python et apprendre les mots du langage.

Un programme qu'il exécute n'a ni fichiers, ni réseau, ni Python, et dix
secondes au plus. Ce n'est pas une protection du système d'exploitation.",
    ),
    (
        &["depuis-python"],
        "\
feron depuis-python programme.py [sortie.fe] [--montrer] [--remplacer]

Traduit un programme Python en Feron, commentaires et mise en page compris.

  feron depuis-python paie.py             écrit paie.fe à côté
  feron depuis-python paie.py --montrer   l'affiche, sans rien écrire

Rien n'est deviné. Ce que Feron n'a pas reste en commentaire, sous la mention
« À REPRENDRE », et le programme s'arrête s'il passe par là ; la commande finit
alors par une erreur. Ce qui change de sens est à vérifier, ligne par ligne.
Les bibliothèques Python restent employées telles quelles.

Un fichier qui existe déjà n'est pas touché, sauf avec --remplacer.",
    ),
    (
        &["moderniser"],
        "\
feron moderniser [fichiers ou dossiers] [--vérifier]

Remplace les anciens mots du langage par ceux qui sont conseillés
(expérimental). Les anciens mots marchent toujours.

  feron moderniser --vérifier    dit ce qui changerait, sans y toucher",
    ),
    (
        &["vocabulaire"],
        "\
feron vocabulaire [mot]

Montre les mots du langage et leur sens.

  feron vocabulaire             tous les mots
  feron vocabulaire toujours    un seul, avec sa syntaxe",
    ),
    (
        &["nouveau"],
        "\
feron nouveau nom-du-projet

Crée un dossier avec un premier programme, principal.fe. Ensuite :
  cd nom-du-projet
  feron principal.fe",
    ),
    (
        &["installer", "install"],
        "\
feron installer [bibliothèques]

Installe des bibliothèques Python dans le projet. Elles viennent de pypi.org,
et la commande est la même pour toutes :
  feron installer flask                une bibliothèque
  feron installer flask requests       plusieurs
  feron installer \"flask==3.0\"        une version précise
  feron installer                      tout ce que dependances.txt énumère

Elles vont dans le dossier .venv du projet, pas dans tout l'ordinateur, et leur
nom est noté dans dependances.txt.

Le nom à importer est parfois différent :
  feron installer pillow               importer PIL
  feron installer scikit-learn         importer sklearn
  feron installer beautifulsoup4       importer bs4

Celles des autres langages ont leur origine devant leur nom :
  feron installer npm:lodash           importer lodash depuis javascript
  feron installer composer:nesbot/carbon   importer Carbon depuis php.Carbon
  feron installer gem:kramdown         importer Kramdown depuis ruby
  feron installer maven:groupe:nom:version
  feron installer nuget:Newtonsoft.Json
Leur nom est noté dans langages.txt. Le langage doit être sur l'ordinateur.

Une bibliothèque peut manquer pour votre version de Python ou votre système :
l'installation échoue alors et dit pourquoi.

Voir aussi : feron aide désinstaller, lister, actualiser",
    ),
    (
        &["désinstaller", "desinstaller"],
        "\
feron désinstaller bibliothèque

Retire une bibliothèque du projet et de dependances.txt :
  feron désinstaller flask

Celles qui étaient venues avec elle restent ; feron lister les montre.",
    ),
    (
        &["lister"],
        "\
feron lister

Montre les bibliothèques Python du projet et leur version, puis les autres
bibliothèques installées, dont celles qui sont venues avec elles.",
    ),
    (
        &["actualiser"],
        "\
feron actualiser [bibliothèques]

Prend la dernière version des bibliothèques Python du projet :
  feron actualiser          toutes celles de dependances.txt
  feron actualiser flask    une seule

Sans nom, une version précise de dependances.txt, comme flask==3.0, est gardée.
Avec le nom, elle est remplacée par la nouvelle.",
    ),
    (
        &["pip"],
        "\
feron pip [ce que pip comprend]

Transmet tout à pip, le gestionnaire de bibliothèques de Python, dans
l'environnement du projet :
  feron pip install flask
  feron pip show flask
  feron pip install -r liste.txt

pip répond en anglais, et la bibliothèque n'est pas notée dans
dependances.txt. Pour cela : feron installer flask",
    ),
    (
        &["python"],
        "\
feron python

Montre le Python employé, sa version, et dit si ses bibliothèques peuvent être
importées. La variable FERON_PYTHON permet d'en choisir un autre.",
    ),
    (
        &["paquet"],
        "\
feron paquet [chercher | ajouter | actualiser | retirer | nouveau]

Gère les paquets écrits en Feron. Pour une bibliothèque Python, voyez plutôt
feron aide installer.

  feron paquet                          montre ceux du projet
  feron paquet chercher carte           cherche dans le catalogue
  feron paquet ajouter geo              ajoute un paquet du catalogue
  feron paquet nouveau geo              crée un paquet à partager
  feron paquet ajouter ../geo           ajoute celui d'un dossier
  feron paquet ajouter https://...      ajoute celui d'un dépôt Git
  feron paquet ajouter https://... v2   en choisissant sa version
  feron paquet actualiser geo           prend sa version suivante
  feron paquet actualiser               prend celle de tous
  feron paquet retirer geo              le retire du projet

Si le paquet n'est pas à la racine du dépôt, ajoutez #dossier à l'adresse.

Le catalogue donne une version relue, reconnue par son empreinte : si l'auteur
change son dépôt, c'est toujours elle qui s'installe. Il est lu avec Git.
Actualiser prend la dernière version relue ; pour un paquet hors du catalogue,
la dernière de son dépôt.",
    ),
    (
        &["ide"],
        "\
feron ide [fichier ou dossier]

Ouvre Feron IDE : écrire, dessiner une interface, exécuter, déboguer.
Expérimental, et pour Windows seulement.",
    ),
    (
        &["concevoir"],
        "\
feron concevoir vue.fe

Dessine une interface à la souris et l'écrit en Feron. Pour Windows seulement.
Un fichier auquel du code a été ajouté est refusé, pour ne rien effacer.",
    ),
    (
        &["diagnostic"],
        "\
feron diagnostic

Examine l'installation de Feron et dit ce qui manque, sans rien changer.
À lancer en premier quand quelque chose ne marche pas.",
    ),
    (
        &["serveur"],
        "\
feron serveur

Renseigne un éditeur de texte : erreurs, complétion, définitions, renommage.
Il parle le protocole LSP ; c'est l'éditeur qui le lance, pas vous.",
    ),
    (
        &["deboguer", "déboguer"],
        "\
feron deboguer

Exécute un programme pas à pas pour un éditeur, par le protocole DAP
(expérimental). C'est l'éditeur qui le lance. Dans VS Code : F5.",
    ),
    (
        &[
            "options",
            "--isolé",
            "--isole",
            "--tours",
            "--mémoire",
            "--memoire",
        ],
        "\
feron [options] programme.fe

Ces options se placent avant le nom du programme. Elles sont expérimentales et
le programme s'exécute sans Python.

  --isolé             refuse l'accès aux fichiers
  --tours 1000000     arrête le programme après ce nombre d'étapes
  --mémoire 256       l'arrête s'il emploie plus de 256 Mio

Elles se combinent : feron --isolé --tours 1000000 essai.fe",
    ),
    (
        &["--enregistrer", "--rejouer"],
        "\
feron --enregistrer journal programme.fe
feron --rejouer journal programme.fe

La première note l'heure, le hasard et le clavier dans un journal. La seconde
refait exactement la même exécution, pour retrouver une erreur (expérimental).
Un programme qui se sert de Python ne se rejoue pas.",
    ),
    (
        &["--types"],
        "\
feron --types programme.fe

Vérifie pendant l'exécution les types écrits dans le programme (expérimental).
Vaut aussi pour les tests : feron --types tester",
    ),
];

fn fiche(nom: &str) -> Option<&'static str> {
    let trouvee = FICHES.iter().find(|(noms, _)| noms.contains(&nom));
    trouvee.map(|(_, texte)| *texte)
}

pub fn connait(commande: &str) -> bool {
    fiche(commande).is_some()
}

/// `feron aide mot` : une commande d'abord, sinon un mot du langage.
pub fn commander(mots: &[&str]) -> i32 {
    let mot = mots.join(" ");
    if let Some(texte) = fiche(&mot) {
        return dire(texte);
    }
    if vocabulaire::chercher(&mot).is_some() {
        return vocabulaire::commander(mots);
    }
    let noms = FICHES.iter().flat_map(|(noms, _)| noms.iter().copied());
    let aide = match proche(&mot, noms) {
        Some(p) => format!("vouliez-vous écrire « feron aide {p} » ?"),
        None => "feron --aide montre les commandes, feron vocabulaire les mots du langage".into(),
    };
    signaler(&format!(
        "« {mot} » n'est ni une commande ni un mot du langage\n   = aide : {aide}"
    ));
    MAL_ECRITE
}

#[cfg(test)]
mod essais {
    use super::*;

    #[test]
    fn chaque_commande_a_sa_fiche() {
        for ligne in USAGE.lines().filter_map(|l| l.strip_prefix("  feron ")) {
            let mot = ligne.split(' ').next().unwrap();
            let sans_fiche = ["", "-c", "-v", "--aide", "--jetons", "--arbre"];
            if !sans_fiche.contains(&mot) && !mot.ends_with(".fe") {
                assert!(connait(mot), "{mot}");
            }
        }
        for (noms, texte) in FICHES {
            assert!(texte.starts_with("feron"), "{noms:?}");
            let large = texte.lines().find(|l| l.chars().count() > 80);
            assert_eq!(large, None, "{noms:?}");
        }
    }
}
