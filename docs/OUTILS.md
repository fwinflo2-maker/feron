# Outils

Tous les outils se servent du lexer, du parser et de la vérification de
l'interpréteur. Aucun n'a sa propre idée du langage.

| Outil | Commande | État |
| --- | --- | --- |
| Vérification | `feron verifier` | opérationnelle |
| Types écrits | `feron verifier --types` | expérimentale |
| Mise en page | `feron formater` | opérationnelle, non publiée |
| Tests | `feron tester` | opérationnelle, non publiée |
| Diagnostic | `feron diagnostic` | opérationnelle, non publiée |
| Serveur de langage | `feron serveur` | opérationnelle, non publiée |
| VS Code | [`editeurs/vscode`](../editeurs/vscode/LISEZMOI.md) | en développement, non publiée |
| Paquets écrits en Feron | `feron paquet` | opérationnelle, sans registre central |
| Débogueur | | non implémenté |
| Profileur | | non implémenté |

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
lecture : un texte donné à un paramètre `entier`, un `retourner` d'un autre type.
Il se tait dès qu'il ne peut pas savoir. Un programme sans annotation n'est pas
concerné, et l'exécution n'en tient jamais compte.

## Serveur de langage

`feron serveur` parle le Language Server Protocol sur l'entrée et la sortie
standard : erreurs, complétion, aide au survol, définition, emplois, plan,
renommage, mise en page. Rien n'est exécuté.

Un renommage est d'abord essayé en mémoire. Il est refusé si, dans l'arbre du
programme, un seul autre nom change de place ou de sens.

## Débogueur

Il n'existe pas, et rien ne l'imite. La voie retenue est le Debug Adapter
Protocol, avec un point d'arrêt au début de chaque instruction de l'évaluateur.
Conditions avant de commencer : un coût nul quand il est éteint (à mesurer), et
une réponse claire pour les appels qui traversent Python.

En attendant : `pourquoi` explique une valeur, et `--enregistrer` puis
`--rejouer` refont la même exécution.

## Feron Studio : décision

| Choix | Pour | Contre |
| --- | --- | --- |
| Extension VS Code | éditeur, terminal, Git et accessibilité déjà faits ; quelques centaines de lignes à entretenir | dépend de VS Code |
| Application autonome | expérience entièrement en français | refaire un éditeur de texte, sa mise à jour, sa signature, sur trois systèmes |
| Hybride | le même serveur sert tous les éditeurs et l'Atelier du site | rien de plus à installer, mais deux présentations |

**Décision : hybride.** `feron serveur` est le produit ; l'extension VS Code est
son premier client. Pas d'éditeur propriétaire. L'Atelier du site reste l'endroit
où essayer sans rien installer. Décision à revoir si le débogueur et le profileur
existent et que VS Code devient l'obstacle, pas avant.
