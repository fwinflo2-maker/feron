# Ce que la 1.0 figera

État au 25 décembre 2026, sur la branche de développement. Une fois la 1.0 publiée, un
programme juste doit garder son résultat dans toutes les versions 1.x : voir la
[politique](PUBLICATION.md#politique-de-compatibilité). Cette page dit ce qu'il faut
décider avant.

**La règle qui trie tout** : une erreur peut devenir un résultat, un résultat ne peut pas
changer. Les grands entiers, refusés jusqu'à la 0.6, sont ainsi arrivés dans la 0.7.

## À décider avant le gel

| Sujet | Aujourd'hui | Proposition |
| --- | --- | --- |
| `d[objet]` | deux objets égaux ne sont pas la même clé | à garder ou à changer |
| `fiche` | expérimental ; ce que son corps admet n'est pas fixé | à faire lire à des personnes qui débutent, puis garder ou retirer |
| `modifie` | expérimental, en développement | à comparer à un objet sur de vrais programmes |
| Vocabulaire et objets de la 0.5 | expérimental | rendre stable ce qui n'a pas changé pendant deux versions, dont `renvoyer`, `rattraper`, `enfin`, `exige` et `garantit` |

## Décidé, à faire à la 1.0

La valeur de départ d'un paramètre, `fonction f(l=[])`, sera recalculée à chaque appel. Aujourd'hui,
la même liste sert à tous les appels ; `feron verifier` prévient depuis la 0.7.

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
