# Extensions de Feron IDE

Une extension ajoute des commandes à [Feron IDE](IDE.md). C'est un dossier : une
description et, si besoin, des programmes Feron.

**Expérimental**, depuis la 0.6.0. Le format peut changer.

## Installer, retirer

L'icône Extensions, à gauche, ou Ctrl+Maj+X ouvre le panneau. Trois extensions sont
livrées avec l'IDE et s'installent d'un clic :

| Extension | Ce qu'elle ajoute |
| --- | --- |
| Claude Code | ouvrir l'assistant d'Anthropic, lui poser une question, lui demander un changement |
| Trier les lignes | range les lignes choisies dans l'ordre du dictionnaire |
| Compter les mots | lignes, mots et lettres du texte choisi |

L'icône de dossier, en haut du panneau, en installe une autre depuis l'ordinateur. Les
commandes installées sont dans le panneau et dans la palette (Ctrl+Maj+P). Retirer une
extension met son dossier à la corbeille.

Les extensions de VS Code ne fonctionnent pas ici : elles sont écrites pour son moteur.

## Claude Code

L'extension ne contient pas Claude Code : elle lance le programme d'Anthropic. S'il
manque, l'IDE montre la commande qui l'installe,
`winget install --id Anthropic.ClaudeCode --exact`, et ne la lance qu'après votre accord.
Il faut un compte chez Anthropic ; la connexion se fait dans la fenêtre de Claude Code.
Installé ainsi, il ne se met pas à jour seul : `winget upgrade Anthropic.ClaudeCode`.

| Commande | Ce que Claude Code peut faire |
| --- | --- |
| Ouvrir Claude Code | tout ce que vous acceptez, dans sa propre fenêtre |
| Poser une question à Claude Code | lire les fichiers du projet, sans les changer |
| Demander un changement à Claude Code | lire et changer les fichiers du projet, sans demander à chaque fois |

La réponse s'écrit dans la sortie. Un fichier ouvert et changé se recharge ; s'il avait des
changements non enregistrés, l'IDE les enregistre avant de lancer la commande. Gardez votre
travail dans Git pour pouvoir comparer et revenir en arrière.

Vos questions et les fichiers lus sont envoyés à Anthropic. Sans cette extension, l'IDE
n'envoie rien.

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

`nom` et `commandes` sont obligatoires. `programme` est un fichier `.fe` du dossier, ou le
nom d'un logiciel installé ; jamais un chemin.

| Dans `arguments` | Devient |
| --- | --- |
| `{fichier}` | chemin du fichier ouvert |
| `{dossier}` | dossier du projet |
| `{extension}` | dossier de l'extension |
| `{texte}` | chemin d'un fichier provisoire qui contient le texte choisi, ou tout le fichier |
| `{question}` | ce que répond l'utilisateur ; `demande` est le texte montré dans le champ |

| `résultat` | Où va ce que le programme écrit |
| --- | --- |
| `sortie` | dans la sortie de l'IDE ; c'est le choix par défaut |
| `remplacer` | à la place du texte choisi ; rien ne change si le programme échoue |
| `terminal` | dans une fenêtre à part, qui se ferme avec le programme |

`logiciel` annonce un logiciel nécessaire : `nom`, `programme`, `installer` (la commande,
mot par mot), `site` et `avertissement`. Le modèle est
[celui de Claude Code](../feron/src/ide/catalogue/claude-code/extension.json).

## Sûreté

Installer copie des fichiers et ne lance rien. Mais une commande d'extension a les mêmes
droits que vous : elle peut lire et changer vos fichiers. Rien ne l'isole. N'installez que
celles dont vous connaissez l'auteur.

## Limites

- Une extension ajoute des commandes : ni panneau, ni couleurs, ni langage.
- Pas de catalogue en ligne ni de mise à jour : retirez l'ancienne, installez la nouvelle.
- Une seule commande à la fois, sauf dans une fenêtre à part.
