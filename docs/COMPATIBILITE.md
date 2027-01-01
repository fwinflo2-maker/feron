# Ce que la 1.0 figera

État au 1er janvier 2027, pour la 0.15.1. La 0.14.0 a ouvert le gel de la syntaxe. Une fois la 1.0 publiée, un
programme juste doit garder son résultat dans toutes les versions 1.x : voir la
[politique](PUBLICATION.md#politique-de-compatibilité). Cette page dit ce qui a été
décidé avant.

**La règle qui trie tout** : une erreur peut devenir un résultat, un résultat ne peut pas
changer. Les grands entiers, refusés jusqu'à la 0.6, sont ainsi arrivés dans la 0.7.

## Tranché le 27 décembre 2026

| Sujet | Choix |
| --- | --- |
| `d[objet]` | un objet dont la classe définit `__égal__`, fiches comprises, n'est plus une clé : erreur. Les autres objets le restent, chacun pour soi |
| `renvoyer`, `rattraper`, `enfin`, `exige`, `garantit` | stables |
| `fiche`, `modifie`, les mots des objets | restent expérimentaux, hors du gel |

Une erreur pourra redevenir un résultat : une clé par valeur reste possible dans une version 1.x.
Conséquence dans les modules fournis : une `Date`, un `Moment`, une `Durée`, un `Montant` ou un
`Ensemble` ne sert plus de clé ni d'élément d'ensemble.

## La syntaxe gelée

La [grammaire](../feron/docs/grammaire.ebnf) publiée avec la 0.14.0 est figée dans
[`syntaxe-gelee.ebnf`](../feron/tests/syntaxe-gelee.ebnf). Un essai compare les deux à chaque
vérification et refuse toute écriture disparue ou changée. `pourquoi`, `toujours` et `tout ou rien` en
font partie.

Restent hors du gel, parce que leur forme peut encore s'améliorer : `selon` et `cas`, `énumération`,
`fiche`, `modifie`, `à défaut`, `parce que`, `en clair`, `en données`, les mots des objets, et `*` ou `**` pour recopier une collection.

## Fait avant le gel

Une valeur de départ qui construit quelque chose, `fonction f(l=[])`, est refaite à chaque appel. Les
noms qu'elle lit gardent leur valeur de la définition. Jusqu'à la 0.13.0, la même liste servait à tous
les appels, et `feron verifier` prévenait depuis la 0.7.

## Gardé tel quel

Ces choix surprennent parfois ; les changer après la 1.0 casserait des programmes. Un test,
[`gel.rs`](../feron/tests/gel.rs), refuse tout changement involontaire.

| Sujet | Choix | Raison |
| --- | --- | --- |
| Arrondi d'une moitié | `arrondir(2.5)` donne 3, `arrondir(-2.5)` donne -3 | la règle apprise à l'école ; Python donne 2 |
| Booléens | `vrai == 1` est faux, `vrai + 1` est refusé | un booléen n'est pas un nombre |
| Élément absent | `position` donne `rien` | pas d'erreur à rattraper pour une simple recherche |
| Longueur d'un texte | en caractères Unicode : une famille en emoji compte pour 5 | rapide et sans table à mettre à jour ; compter ce que l'œil voit sera une fonction à part |
| Fonction créée dans une boucle | elle voit la variable, donc sa dernière valeur | la même règle partout ; un paramètre garde une valeur |
| `b += [2]` | change la liste, y compris sous son autre nom | comme `ajouter` |
| Exact et décimal | se comparent, ne s'additionnent pas | l'addition perdrait l'exactitude en silence |
| Division exacte qui ne finit pas | refusée | l'auteur choisit son arrondi |
| Séparateur des milliers | `f"{1234567:,}"` donne `1,234,567` | écriture des formats de Python |
| Types écrits | jamais vérifiés pendant l'exécution ; `feron verifier` les contrôle | les vérifier plus tard casserait des programmes qui marchent |
| Anciens mots | `retourner`, `sauf`, `finalement` marchent dans toute la 1.x | `feron moderniser` les remplace |

## Pas figé

Le texte des messages, la vitesse, ce que `feron verifier` signale, la forme affichée par
`pourquoi`, les modules et les mots marqués expérimentaux, les bibliothèques Python.

## Limite

Cette liste vient d'environ quatre-vingts essais du langage, faits par son auteur. Elle ne
couvre pas chaque fonction de chaque module : ceux qui sont stables restent à relire.
