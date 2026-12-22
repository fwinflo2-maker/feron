# Performances

La comparaison avec Python et Node.js, programmes compris, est dans
`site/public/mesures`. Python et Node.js y sont plus rapides que Feron sur la
plupart des calculs : Feron parcourt un arbre, ils exécutent une forme compilée.
Cette page suit les progrès de Feron par rapport à lui-même.

## Mesurer

    python outils/comparer_mesures.py ancien nouveau --essais 9

Les deux exécutables alternent, doivent afficher la même chose, et le premier essai
ne compte pas. `bonjour` mesure presque seulement le démarrage : retirez-le des
autres pour estimer l'exécution.

## De la 0.4.0 à la branche de développement

| Programme | Médiane, ms | Écart | Minimum, ms | Mémoire, Mio |
| --- | --- | --- | --- | --- |
| bonjour | 44 → 43 | −4 % | 34 → 33 | 4.9 → 5.0 |
| boucle | 529 → 493 | −7 % | 514 → 483 | 5.0 → 5.1 |
| decimaux | 424 → 333 | −21 % | 402 → 324 | 5.1 → 5.1 |
| premiers | 324 → 275 | −15 % | 310 → 263 | 14.1 → 14.2 |
| fibonacci | 222 → 201 | −9 % | 209 → 190 | 5.0 → 5.1 |
| textes | 651 → 547 | −16 % | 621 → 521 | 5.2 → 5.2 |
| grouper | 474 → 426 | −10 % | 464 → 417 | 24.2 → 24.7 |
| memoire | 530 → 304 | −43 % | 415 → 275 | 81.4 → 56.1 |
| rapport | 451 → 410 | −9 % | 412 → 385 | 11.1 → 11.0 |

Relevé du 23 décembre 2026 : 9 essais, Intel Core i5-4300U, 8 Go, Windows 11, avec
d'autres logiciels ouverts. `bonjour` est dans le bruit. Le gain le plus grand,
`memoire`, vient des dictionnaires. L'exécutable passe de 1,41 à 1,74 Mio, à cause
des nouveaux outils. Un seul ordinateur : ne pas généraliser.

## Optimisations faites

| | Dictionnaires | Lecture des feuilles | Textes assemblés |
| --- | --- | --- | --- |
| Problème | chaque clé rangée deux fois, empreinte lente | lire un nom ou une constante passait par un appel complet | `f"..."` créait un texte par morceau |
| Méthode | temps par opération sur des boucles, avec et sans l'opération | la même | la même |
| Changement | `dico.rs` : une entrée, une table de rangs, pas de table jusqu'à 8 clés | cas courants traités sur place dans l'évaluateur | écriture directe dans le texte final |
| Compromis | empreinte moins forte que SipHash, protégée par un secret tiré au lancement | un peu de code répété | aucun connu |
| Preuve que rien ne change | comparaison avec un dictionnaire modèle sur des suites d'opérations au hasard | toute la suite de tests, sorties identiques entre versions | la même |
| Statut | intégrée | intégrée | intégrée |

Un défaut a été trouvé en chemin : selon le secret tiré, des clés régulières
pouvaient se regrouper (2 683 places occupées sur 8 192 pour 4 096 clés, au lieu
d'environ 3 220). Un second mélange ramène le pire cas mesuré à 3 170, sur 120
tirages. Le test essaie désormais plusieurs secrets.

## Étudié, pas fait

| Piste | Décision | Raison |
| --- | --- | --- |
| Forme intermédiaire et machine virtuelle | plus tard | le gain attendu porte sur les boucles et les appels ; il faut réécrire l'évaluateur, `pourquoi`, `toujours` et le pont. Le ramasseur de cycles passe avant. |
| Compilation native | non | hors d'échelle pour un mainteneur |
| Cache du programme analysé | non | gain supposé faible, non mesuré ; un cache périmé donne des défauts difficiles à comprendre |
| Autre allocateur de mémoire | non | première dépendance du noyau |
| Optimisation guidée par profil (PGO) | à essayer | aucun changement du code, mais la fabrication doit exécuter les programmes sur chaque système |
| `Rc<str>` au lieu de `Rc<String>` | non | ralentit l'ajout en fin de texte |

Avant une machine virtuelle : un prototype sur `boucle`, `fibonacci` et `premiers`,
abandonné s'il ne divise pas au moins par deux le temps des trois.

## Règles

- Un écart de moins de 5 % ne se distingue pas du bruit sur la machine employée.
- Une optimisation arrive avec ses mesures et un test qui compare avant et après.
- Une mesure qui se dégrade est publiée comme les autres.
