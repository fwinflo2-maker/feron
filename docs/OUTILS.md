# Outils

Tous les outils se servent du lexer, du parser et de la vérification de
l'interpréteur. Aucun n'a sa propre idée du langage.

| Outil | Commande | État |
| --- | --- | --- |
| Vérification | `feron verifier` | opérationnelle |
| Types écrits | `feron verifier --types` | expérimentale |
| Mise en page | `feron formater` | opérationnelle, depuis la 0.5.0 |
| Vocabulaire | `feron vocabulaire`, `feron moderniser` | opérationnelle, depuis la 0.5.0 |
| Tests | `feron tester` | opérationnelle, depuis la 0.5.0 |
| Diagnostic | `feron diagnostic` | opérationnelle, depuis la 0.5.0 |
| Serveur de langage | `feron serveur` | opérationnelle, depuis la 0.5.0 |
| Traduction depuis Python | `feron depuis-python` | expérimentale |
| Outils pour un assistant | `feron agent` | expérimentale |
| VS Code | [`editeurs/vscode`](../editeurs/vscode/LISEZMOI.md) | [publiée](https://marketplace.visualstudio.com/items?itemName=nexus-technologiescorp.feron), depuis la 0.8.0 |
| Paquets écrits en Feron | `feron paquet` | opérationnelle, avec un catalogue ; pas de signature d'auteur |
| Débogueur | `feron deboguer`, F5 dans VS Code | opérationnel, depuis la 0.5.0 |
| Profileur | `feron profiler` | expérimental |
| [Feron IDE](IDE.md) | `feron ide` | opérationnel sous Windows, depuis la 0.6.0 ; Windows, macOS et Linux depuis la 0.14.0 |

## Mise en page

Quatre espaces par niveau, une espace autour des opérateurs, deux avant un
commentaire en fin de ligne, deux lignes vides de suite au plus. Les retours à
la ligne de l'auteur sont gardés. Il n'y a pas de réglage.

Le résultat est relu avant d'être écrit : si un seul jeton ou commentaire
diffère, le fichier n'est pas touché et la commande le dit. Le fichier est
remplacé d'un coup, jamais à moitié écrit. `feron formater --vérifier` ne change
rien et renvoie 1 s'il y a du travail : c'est la forme à employer en intégration
continue.

## Types écrits

`feron verifier --types` compare les annotations avec ce qui est certain à la
lecture : un texte donné à un paramètre `entier`, un `retourner` d'un autre type, ou
`notes.ajouter("dix")` quand `notes` est annoncée `liste[entier]`.
Il se tait dès qu'il ne peut pas savoir. Un programme sans annotation n'est pas
concerné.

`feron --types programme.fe` vérifie aussi pendant l'exécution les paramètres, les résultats
et les variables annotées ; `feron --types tester` fait de même pour les tests. Sans cette option,
seuls les [attributs déclarés](OBJETS.md#types) sont vérifiés. Les fonctions asynchrones et les
objets venus de Python ne le sont pas.

## Suivre les modifications

`feron suivre programme.fe` relance un programme quand un de ses fichiers change. Une application
[Feron UI](ECRAN.md) n'est pas relancée : son code change sur place et son état reste.

## Profileur

`feron profiler programme.fe` donne, à la fin, le nombre d'appels et le temps de chaque fonction,
avec et sans les fonctions qu'elle appelle. Le temps des fonctions fournies et de Python compte dans
celle qui les appelle. La mesure ralentit le programme : comparez les parts, pas les durées.

## Serveur de langage

`feron serveur` parle le Language Server Protocol sur l'entrée et la sortie
standard : erreurs, complétion, aide au survol, définition, emplois, plan,
renommage, mise en page. Rien n'est exécuté.

Après `livre.`, la complétion donne les membres de la classe de `livre`, avec ceux de ses
parents, si cette classe se déduit de la même façon que pour un renommage. Sinon, elle propose
les méthodes connues de tous les types. Les membres privés n'apparaissent que dans leur classe.

Un renommage touche tous les fichiers du dossier ouvert : la définition, les
imports, `outils.nom` et les modules qui redonnent le nom. Il est d'abord essayé
en mémoire et refusé, avec sa raison, si un seul autre nom change de place ou de
sens, ou si un emploi ne peut pas être suivi (`m = outils`, puis `m.nom`). Les
fichiers Python qui importent un module Feron ne sont pas lus.

Une méthode, une propriété, un attribut ou un champ de fiche se renomme aussi, avec les
classes liées par l'héritage, `parent().nom`, `Client(nom=...)` et `client.avec(nom=...)`.
Pour `x.nom`, le serveur cherche ce qu'est `x` : `soi`, `x = Livre()`, `x: Livre`, ou un
attribut dont on voit la valeur. Il suit aussi les listes : `pour livre dans livres` et
`livres[0]`, si `livres` est annoncée `liste[Livre]` ou si l'on voit tout ce qu'elle reçoit.
Une liste donnée à une de vos fonctions, renvoyée ou rangée ailleurs a besoin de cette
annonce. Le contenu d'un dictionnaire et `pour i, livre dans ...` ne sont pas suivis.
Si le serveur ne trouve pas ce qu'est `x`, `x.nom` ne change que si rien d'autre
ne peut porter ce nom. Le renommage est donc refusé, avec le fichier et la ligne, si une autre
classe a ce membre, si une liste ou un texte a une méthode de ce nom, ou si le projet importe
un module Python. Il l'est aussi pour une classe qui hérite d'une classe Python et pour un nom
cherché par `getattr`. Un nom écrit dans un fichier de données, comme du JSON, ne change pas.

## Venir de Python

`feron depuis-python paie.py` écrit `paie.fe` à côté, avec les commentaires et la mise en page de
l'auteur. `--montrer` affiche le résultat sans rien écrire. Un fichier qui existe n'est pas touché,
sauf avec `--remplacer`.

La règle est de ne rien deviner :

- **Ce que Feron n'a pas** (`yield`, `:=`, deux parents pour une classe…) reste en commentaire, avec
  la ligne d'origine, sous la mention « À REPRENDRE ». À cet endroit le programme s'arrête, au lieu
  de faire autre chose que l'original. La commande finit alors par une erreur.
- **Ce qui n'a pas le même sens** est signalé avec sa ligne : `round(2.5)` donne 2 en Python et 3 en
  Feron, par exemple.
- **Une méthode sans équivalent direct**, comme `ljust` ou `title`, devient une petite fonction écrite
  en Feron, ajoutée en haut du fichier.
- **Les bibliothèques Python** restent employées telles quelles, avec leurs propres noms.
- Un nom du programme qui est un mot de Feron, `si` ou `pour`, reçoit un tiret bas.

`outils/comparer_python.py` traduit des programmes, exécute les deux versions et compare ce qu'elles
affichent. Relisez quand même le résultat : deux affichages égaux ne prouvent pas tout.

## Assistants de programmation

`feron agent` prête les outils de Feron à un assistant, par le
[protocole MCP](https://modelcontextprotocol.io). L'assistant lance lui-même la commande ; sa
configuration contient :

```json
{"mcpServers": {"feron": {"command": "feron", "args": ["agent"]}}}
```

| Outil | Ce qu'il rend |
| --- | --- |
| `guide` | ce qu'il faut savoir pour écrire du Feron quand on connaît Python |
| `verifier` | les erreurs d'un programme ou d'un dossier, avec ligne, colonne et aide, sans l'exécuter |
| `executer` | ce qu'un programme affiche, et son erreur |
| `expliquer` | d'où vient la valeur d'une variable, comme `pourquoi` |
| `formater` | le programme mis en page |
| `traduire_python` | le programme traduit, et ce qui reste à reprendre |
| `vocabulaire` | le sens et la forme d'un mot |

Un programme confié par l'assistant s'exécute à part : ni fichiers, ni réseau, ni Python, dix
secondes, 512 Mio et 16 Kio d'affichage au plus. C'est le
[mode isolé](GARANTIES.md#le-mode-isolé-nest-pas-un-bac-à-sable), pas une protection du système.
`verifier` ne lit que des fichiers `.fe`, et ne les change pas.

Ce que ces outils apportent se mesure avec le [banc des assistants](BANC_ASSISTANTS.md).

## Débogueur

`feron deboguer` parle le Debug Adapter Protocol sur l'entrée et la sortie standard.
L'extension VS Code s'en sert : F5 sur un programme ouvert suffit.

- Points d'arrêt, avec ou sans condition ; pas à pas, entrer, sortir, pause.
- Variables de chaque appel, contenu des listes et des objets, expressions surveillées.
- Changer une variable, un élément ou un attribut depuis la liste des variables. Ce que le programme
  refuserait est refusé aussi, une variable `toujours` par exemple. `pourquoi` le dit ensuite.
- Arrêt sur toute erreur, ou seulement sur celles que rien ne rattrape.
- `pourquoi x`, dans la console de débogage, raconte d'où vient la valeur.
- Quand le programme tourne, ce qu'on tape dans cette console répond à `demander`.

Limites : le débogueur suit un seul fil ; dans un appel
qui traverse Python, les variables des fonctions qui l'entourent ne se lisent pas.

## Feron Studio : décision

| Choix | Pour | Contre |
| --- | --- | --- |
| Extension VS Code | éditeur, terminal, Git et accessibilité déjà faits ; quelques centaines de lignes à entretenir | dépend de VS Code |
| Application autonome | expérience entièrement en français | refaire un éditeur de texte, sa mise à jour, sa signature, sur trois systèmes |
| Hybride | le même serveur sert tous les éditeurs et l'Atelier du site | rien de plus à installer, mais deux présentations |

**Première décision : hybride.** `feron serveur` est le produit ; l'extension
VS Code est son premier client. L'Atelier du site reste l'endroit où essayer sans
rien installer.

**Décision revue le 24 décembre 2026 : une application aussi.** Dessiner une
interface en glissant ses éléments, avec le code à côté, ne tient pas dans une
extension sans refaire Feron UI dans un navigateur. [Feron IDE](IDE.md) emploie le
même serveur et le même débogueur que VS Code : rien n'est fait deux fois. Elle
ajoute à Feron UI un éditeur de plusieurs lignes. L'extension reste, pour ceux
qui préfèrent VS Code et pour les autres systèmes.
