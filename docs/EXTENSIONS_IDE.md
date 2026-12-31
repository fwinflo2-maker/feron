# Extensions de Feron IDE léger

Feron IDE, bâti sur la base de VS Code, prend directement les extensions d'[Open VSX](https://open-vsx.org).
Cette page parle de [l'édition légère](IDE.md).

Une extension lui ajoute des commandes, des thèmes, des extraits de code ou un assistant avec qui parler. C'est un
dossier : une description et, si besoin, des programmes Feron.

**Expérimental**, depuis la 0.6.0. Le format peut changer.

## Installer, retirer

L'icône Extensions, à gauche, ou Ctrl+Maj+X ouvre le panneau. Trois extensions sont
livrées avec l'IDE et s'installent d'un clic :

| Extension | Ce qu'elle ajoute |
| --- | --- |
| Claude Code | parler de votre projet avec l'assistant d'Anthropic, dans un panneau à droite du code, et compléter pendant la frappe |
| Trier les lignes | range les lignes choisies, ou tout le fichier, dans l'ordre du dictionnaire |
| Compter les mots | lignes, mots et signes du texte choisi, ou de tout le fichier |

L'icône de dossier, en haut du panneau, en installe une autre depuis l'ordinateur. Les
commandes installées sont dans le panneau et dans la palette (Ctrl+Maj+P). Retirer une
extension met son dossier à la corbeille.

## Thèmes et extraits d'Open VSX

Dans le panneau Extensions, la partie « Open VSX » cherche parmi les milliers de thèmes et d'extraits de code publiés
pour VS Code. Un clic installe. « Choisir un thème » et « Insérer un extrait » sont dans la palette, Ctrl+Maj+P.

L'IDE lit les couleurs et les extraits de l'archive, les écrit à sa façon dans `extension.json`, puis la jette :
aucun programme n'est gardé ni lancé. Une couleur trop pâle pour être lue est renforcée.

Les autres extensions de VS Code demandent son moteur : elles s'installent dans Feron IDE.

## Claude Code

L'extension ne contient pas Claude Code : elle lance le programme d'Anthropic. S'il
manque, l'IDE montre la commande qui l'installe,
`winget install --id Anthropic.ClaudeCode --exact`, et ne la lance qu'après votre accord.
Il faut un compte chez Anthropic : la première fois, ouvrez Claude Code dans un terminal,
par le bouton du panneau, et connectez-vous. Installé ainsi, il ne se met pas à jour seul :
`winget upgrade Anthropic.ClaudeCode`.

**La conversation** s'ouvre à droite du code, par le bouton du haut ou Ctrl+Maj+L. Entrée
envoie, Maj+Entrée va à la ligne. La réponse s'écrit à mesure ; chaque fichier lu ou changé
est nommé, et un clic l'ouvre. Un programme proposé se copie, ou s'écrit à la place du curseur.

| Choix | Ce que Claude Code peut faire |
| --- | --- |
| Lire, au départ | lire les fichiers du projet, sans les changer |
| Modifier | lire, changer, déplacer et effacer les fichiers du projet, sans demander à chaque fois |
| Dans un terminal | tout ce que vous acceptez, dans sa propre fenêtre |

Le nom du fichier ouvert et les lignes choisies partent avec la question ; décochez-les pour
ne pas les indiquer. L'IDE enregistre les fichiers avant d'envoyer, et recharge ceux qui
changent. Gardez votre travail dans Git pour pouvoir comparer et revenir en arrière.

La conversation dure tant que l'IDE est ouvert sur ce dossier. Une commande non
permise n'est pas lancée, et la conversation le dit : passez par le terminal. Ce que vous avez
permis dans vos propres réglages de Claude Code l'est aussi ici.

### Compléter pendant la frappe

Depuis la 0.12.0. Arrêté au départ : le bouton « Compléter pendant la frappe » du panneau
Extensions, ou Ctrl+Maj+Espace, le met en route après avoir dit ce qui est envoyé.

Écrivez dans un programme Feron, puis marquez une pause en fin de ligne. La suite proposée
paraît en gris. Tab l'accepte, et Ctrl+Z la retire d'un coup. Échap la refuse. Continuer à écrire la
fait avancer si vous tapez la même chose, ou la remplace. La réponse peut prendre quelques secondes.

Chaque pause envoie à Anthropic le texte autour du curseur, 6000 lettres avant et 2000 après au plus,
et compte dans l'usage de votre compte. Les autres fichiers ne partent pas, et seuls les programmes
Feron sont concernés : un `.env` ouvert n'est jamais envoyé ainsi. Claude Code n'a ici aucun outil : il ne
lit et ne change rien. Relisez ce qu'il propose avant de l'exécuter.

Une extension installée avec une version précédente montre « Mettre à jour » dans le panneau.

Vos questions et les fichiers lus sont envoyés à Anthropic. Sans cette extension, l'IDE n'envoie que
ce que vous cherchez sur Open VSX.

## Écrire une extension

```
trier-les-lignes/
  extension.json
  trier.fe
```

```json
{
  "nom": "Trier les lignes",
  "version": "1.0.0",
  "auteur": "Vous",
  "description": "Range les lignes choisies.",
  "commandes": [
    {
      "nom": "Trier les lignes",
      "programme": "trier.fe",
      "arguments": ["{texte}"],
      "résultat": "remplacer"
    }
  ]
}
```

`nom` est obligatoire, avec au moins `commandes`, `conversation`, `complétion`, `thèmes` ou `extraits`. Chaque commande a un `nom`
et un `programme` : un fichier `.fe` du dossier, ou le nom d'un logiciel installé ; jamais un
chemin.

Une extension a au plus 300 fichiers et 20 Mo. Ce dont le nom commence par un point n'est pas
copié.

| Dans `arguments` | Devient |
| --- | --- |
| `{fichier}` | chemin du fichier ouvert |
| `{dossier}` | dossier du projet |
| `{extension}` | dossier de l'extension |
| `{texte}` | chemin d'un fichier provisoire qui contient le texte choisi, ou tout le fichier |
| `{question}` | ce que répond l'utilisateur ; `demande` est le texte montré dans le champ |

Ces mots valent pour les `commandes`, pas pour `conversation`.

| `résultat` | Où va ce que le programme écrit |
| --- | --- |
| `sortie` | dans la sortie de l'IDE ; c'est le choix par défaut |
| `remplacer` | à la place du texte choisi ; rien ne change si le programme échoue |
| `terminal` | dans une fenêtre à part, qui se ferme avec le programme |

Le fichier provisoire est effacé à la fin de la commande, ou à la fermeture de l'IDE pour une
commande en `terminal`. Dans ce dernier cas, un script `.cmd` ou `.bat` ne reçoit pas les signes
`&`, `|`, `<`, `>`, `^`, `%`, `!` et `"`, que Windows pourrait prendre pour des ordres, ni un texte
de plusieurs lignes : la commande est refusée.

`conversation` décrit un assistant : `programme`, `arguments`, `reprise` (ajoutés à partir du
deuxième message, avec `{session}`) et `modes`, chacun avec `nom`, `aide` et `arguments`. Le
programme lit la demande sur son entrée et répond par des lignes JSON, celles de
`claude -p --output-format stream-json`.

`complétion` décrit un assistant qui complète : `programme` et `arguments`. À chaque pause, il reçoit sur
son entrée les règles de Feron puis le programme, où `<CURSEUR>` marque la place. Il écrit seulement le texte à
insérer, douze lignes au plus, et finit avec le code 0.

`thèmes` est une liste de `nom` et `couleurs`. `extraits` est une liste de `nom`, `texte`, `curseur` (rang de
la lettre où écrire ensuite) et `fichiers` (`[".fe"]` ; vide, l'extrait vaut partout).

`logiciel` annonce un logiciel nécessaire : `nom`, `programme`, `installer` (la commande,
mot par mot), `site` et `avertissement`. Le modèle est
[celui de Claude Code](../feron/src/ide/catalogue/claude-code/extension.json).

## Sûreté

Installer copie des fichiers et ne lance rien. Mais une commande d'extension a les mêmes
droits que vous : elle peut lire et changer vos fichiers. Rien ne l'isole. N'installez que
celles dont vous connaissez l'auteur.

Un projet reçu d'un autre peut contenir des réglages qui lancent des programmes. Dans la
conversation, Claude Code n'est lancé qu'avec vos réglages à vous : ni les réglages du projet
(`.claude/settings.json`) ni ses serveurs (`.mcp.json`) ne sont chargés. Ouvert dans un terminal, il
suit ses propres règles.

## Limites

- Une extension n'ajoute ni panneau à elle, ni langage.
- Seules les extensions livrées avec l'IDE se mettent à jour d'un clic ;
  pour une autre, retirez l'ancienne et installez la nouvelle.
- Une seule commande à la fois, sauf dans une fenêtre à part.
- La complétion est essayée avec un assistant de remplacement, pas encore avec Claude Code lui-même.
