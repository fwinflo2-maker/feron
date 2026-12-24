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

## De la 0.4.0 à la 0.5.0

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

Ce tableau date d'avant Feron UI et les nombres exacts. Depuis, sous Windows, un programme
occupe environ 1,7 Mio de mémoire de plus, et l'exécutable 2,40 Mio.

## Objets

`applications/mesures/objets.fe`, même ordinateur, en nanosecondes par opération,
boucle déduite :

| Opération | Classe simple | Attributs déclarés |
| --- | --- | --- |
| créer un objet | 580 | 485 |
| lire un attribut | 40 | 45 |
| écrire un attribut | 70 | 80 |
| appeler une méthode | 245 | 245 |

Un appel de fonction libre prend 90 ns ; une méthode héritée de cinq niveaux, 255 ns.

Les appels et les créations ont ensuite été accélérés. Programme de la 0.4 (un million
d'opérations, boucle comprise), minimum de trois relevés alternés, 0.4.0 →
0.5.0 : appel 224 → 204 ns, méthode 456 → 269, création 1003 → 766, lecture
107 → 113, écriture 177 → 164. Les relevés varient de plus de 30 % entre eux sur cet
ordinateur : le gain sur les méthodes est net, le reste est proche du bruit.

Nombres exacts et traitements par lots : voir [Feron Métier](METIER.md#performances).

Feron UI : voir [ses mesures](ECRAN.md#mesures).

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

## Forme intermédiaire

Fonctions et boucles traduites en opérations, exécutées par une machine qui partage ses
variables avec l'arbre : voir [Architecture](ARCHITECTURE.md). Sans et avec elle, même
code pour le reste :

| Programme | Médiane, ms | Écart | Minimum, ms | Mémoire, Mio |
| --- | --- | --- | --- | --- |
| bonjour | 29 → 28 | −6 % | 20 → 20 | 5.1 → 5.1 |
| boucle | 512 → 189 | −63 % | 491 → 160 | 5.2 → 5.2 |
| decimaux | 379 → 188 | −50 % | 362 → 161 | 5.2 → 5.3 |
| premiers | 291 → 151 | −48 % | 270 → 141 | 14.2 → 14.3 |
| fibonacci | 210 → 132 | −37 % | 194 → 114 | 5.2 → 5.3 |
| textes | 597 → 617 | +3 % | 579 → 579 | 5.2 → 5.3 |
| grouper | 451 → 413 | −8 % | 441 → 392 | 24.7 → 25.4 |
| memoire | 319 → 322 | +1 % | 298 → 295 | 56.2 → 56.3 |
| rapport | 400 → 410 | +2 % | 367 → 365 | 11.1 → 11.2 |

Relevé du 24 décembre 2026, 13 essais, même ordinateur, l'exécutable passe de 2,81 à
2,91 Mio.

Le critère fixé d'avance était : diviser par deux au moins le temps de `boucle`,
`fibonacci` et `premiers`, ou abandonner. **Il n'est pas rempli.** Elle est gardée
malgré cela, par décision du 24 décembre 2026 : aucun programme mesuré ne ralentit
nettement, et les résultats restent ceux de l'arbre. `boucle` est 2,7 fois plus rapide,
`premiers` 1,9 fois (2,1 sans le démarrage), `fibonacci` 1,6 fois (1,75 sans le
démarrage). Un appel de fonction coûte surtout la mise en place des variables et la
trace des erreurs, que la machine doit faire comme l'arbre.

Ce que l'essai a montré en chemin :

- La première version ralentissait `decimaux` de 28 % : un cas courant sans chemin court
  coûte plus que l'arbre.
- Une boucle du module n'était plus défaite par `tout ou rien`. La suite existante l'a
  vu ; la comparaison au hasard ne tirait pas ce bloc, elle le fait maintenant.
- `objets.fe` déduit le prix d'une boucle vide. Cette boucle étant devenue plus rapide, ses
  nombres ne se comparent plus à ceux d'avant : un million d'appels de méthode, boucle
  comprise, prend environ 20 % de temps en moins.

## Étudié, pas fait

| Piste | Décision | Raison |
| --- | --- | --- |
| Compilation native | non | hors d'échelle pour un mainteneur |
| Cache du programme analysé | non | gain supposé faible, non mesuré ; un cache périmé donne des défauts difficiles à comprendre |
| Autre allocateur de mémoire | non | première dépendance du noyau |
| Optimisation guidée par profil (PGO) | à essayer | aucun changement du code, mais la fabrication doit exécuter les programmes sur chaque système |
| `Rc<str>` au lieu de `Rc<String>` | non | ralentit l'ajout en fin de texte |

## Règles

- Un écart de moins de 5 % ne se distingue pas du bruit sur la machine employée.
- Une optimisation arrive avec ses mesures et un test qui compare avant et après.
- Une mesure qui se dégrade est publiée comme les autres.

## Prix du ramasseur de cycles

Relevé du 24 décembre 2026, même ordinateur, médiane de sept essais, avant et après
l'ajout du ramasseur, du débogueur et de la borne de mémoire.

| Programme | Avant, ms | Après, ms |
| --- | --- | --- |
| beaucoup d'objets créés puis oubliés | 1453 | 1895 |
| un grand arbre d'objets | 798 | 976 |
| des cercles, jamais libérés avant | 841 | 1311 |

Les neuf programmes des mesures publiées ne montrent pas de changement net : de −11 % à
+10 % selon le programme, dans les deux sens, et +34 % sur `bonjour`, dont le minimum n'a
pas bougé (30 et 31 ms). Un programme qui crée des centaines de milliers d'objets paie donc
de 20 à 30 % de temps en plus ; en échange, sa mémoire ne grandit plus avec les cercles.
