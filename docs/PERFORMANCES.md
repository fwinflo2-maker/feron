# Performances

La comparaison avec Python et Node.js, programmes compris, est dans `site/public/mesures`
et sur la page [Mesures](https://sublime-lightseagreen-crow-93.hostingersite.com/docs/mesures).
Le chantier de vitesse de la 0.16.1 est décrit ci-dessous ; les sections suivantes gardent
l'historique.

## La 0.16.1 : audit, optimisations, résultats

### Audit du moteur (état de la 0.16.0)

| Partie | Mécanisme | Coût relevé | Traitement |
| --- | --- | --- | --- |
| Lexer, parser, arbre | une passe, une fois | démarrage de 1 ms environ | noms rendus uniques, comparés par adresse |
| Appels de fonction | cadre et variables préparés à chaque appel | le plus lourd sur `fibonacci`, `appels_simples` | étage des calculs entiers ; appels avec valeurs par défaut et noms ; cadres recyclés |
| Méthodes et objets | liaison de la méthode, dictionnaire d'attributs | allocations par appel | méthode courte sans objet lié ; attributs réservés d'avance |
| Boucles `énumérer`, `associer` | un tuple créé par tour | allocations inutiles | colonnes lues directement |
| Tableaux `t[i][j]` | deux lectures, une copie intermédiaire | `matrices` | une seule opération |
| Variables et portées | rangs calculés par `portee` | faible | inchangé |
| Textes et dictionnaires | `dico.rs`, `Rc<String>` | hachage salé contre les clés hostiles | inchangé ; règles Unicode inchangées |
| Modules natifs, délégations Python | appel direct | hors du chemin chaud des bancs | inchangé |
| Exceptions | valeur de retour | faible | inchangé |

Les profils viennent de `callgrind` et `dhat`, lancés par le travail « Mesures » sur GitHub.
Après ces changements, le premier poste des profils reste la machine à registres elle-même
(`derouler`), puis la lecture des valeurs (`valeur`), leur copie et leur libération.

### Compilation guidée par profil

`outils/profil.py` compile la commande deux fois : la première mesure les chemins employés par
des programmes d'entraînement distincts des bancs (`outils/entrainement/`), la seconde s'en sert.
Le programme fait exactement la même chose. Les bancs et les versions publiées l'emploient. La
compilation dure plus longtemps ; ce temps n'est pas compté dans les mesures, qui portent sur le
programme compilé.

### Résultats

Rapport « temps de Feron / temps de Python 3.13 » à froid, démarrage compris, médiane de
30 essais (moins de 1 : Feron est plus rapide). Mesures jointes à la version 0.16.2 (GitHub
Actions, course 53236525558). Objectif : 0,85 au plus.

| Catégorie | Programmes | Linux | Windows | macOS |
| --- | --- | --- | --- | --- |
| Fonctions | fibonacci / appels_simples / fermetures | 0,26 / 0,87 / 1,05 | 0,26 / 0,88 / 1,10 | 0,25 / 0,72 / 1,05 |
| Textes et dictionnaires | textes / dictionnaires / textes_courts | 0,84 / 0,84 / 1,09 | 0,69 / 0,77 / 0,83 | 0,79 / 0,78 / 0,91 |
| Collections | grouper / listes / tri | 0,53 / 0,72 / 0,73 | 0,50 / 0,60 / 0,84 | 0,38 / 0,58 / 0,58 |
| Mémoire | memoire (temps) | 0,52 | 0,53 | 0,46 |
| Rapport de ventes | rapport / flux_ventes | 1,06 / 1,09 | 0,85 / 0,81 | 0,84 / 0,88 |
| Objets | objets | 1,05 | 1,04 | 0,29 |

Mémoire des 150 000 fiches : 42,1 Mio contre 56,0 pour Python sous Linux, soit 25 % de moins.

Les écarts avec la 0.16.1 sur les textes sous Linux viennent de la machine de la course : sur ces
programmes, Feron exécute le même nombre d'instructions à 0,3 % près, et Python y va plus vite.
Seul `objets` change, avec environ 6 % d'instructions en moins.

### Objectifs

| Objectif | État |
| --- | --- |
| Textes, dictionnaires, collections : 15 % plus rapide | atteint sous Windows ; sous Linux, `textes_courts` non (Python 9 % devant) |
| Mémoire des fiches : 10 % sous Python | atteint (25 %) |
| Fonctions : 15 % plus rapide | partiel : `fibonacci` oui, `appels_simples` sur macOS seulement, `fermetures` à égalité |
| Rapport de ventes : 15 % plus rapide | partiel : atteint sous Windows et macOS, **non sous Linux** (Python 6 % devant) |
| Objets | à égalité sous Linux et Windows (Python 4 à 5 % devant) |
| Pas de recul du démarrage, des boucles, du calcul, des listes | tenu |

**Causes de ce qui reste.** Dans `rapport`, le temps va à la machine à registres et à la lecture
des valeurs : le texte est découpé puis converti case par case, avec une copie comptée à chaque
lecture. `fermetures` et `objets` paient encore la préparation d'un cadre par appel. À chaud,
sans le démarrage, Python reste devant sur `paie`, `fermetures`, `objets` et `matrices` : il
spécialise ses instructions pendant l'exécution, Feron ne le fait que pour les calculs.

### Vérifications

Les essais comparent la machine à l'évaluateur d'arbre, avec le même nombre de tours compté
(`tests/machine.rs`, dont `les_methodes` et les nouvelles boucles). Les bancs s'arrêtent si les
réponses de Feron et de Python diffèrent. Les preuves et les bases de données passent aussi.

### Proposition pour la suite : bytecode et compilation

Feron a déjà une forme intermédiaire à registres (`code.rs`, `machine.rs`) pour les fonctions et
les boucles. Étapes proposées, dans l'ordre, chacune mesurée avant la suivante :

1. caches en ligne pour les attributs et les méthodes (objets, fermetures) ;
2. lecture des valeurs sans copie quand la durée de vie le permet (rapport) ;
3. spécialisation des instructions pendant l'exécution, au-delà des entiers ;
4. fusion des suites d'instructions fréquentes, relevées dans les profils ;
5. Cranelift seulement si les points précédents ne suffisent pas : cela ajouterait une
   dépendance et du code `unsafe` à un cœur qui n'en a pas.

Aucune réécriture n'est nécessaire à ce stade.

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
| Optimisation guidée par profil (PGO) | fait dans la 0.16.1 | voir plus haut |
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
