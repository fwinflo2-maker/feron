# Garanties

Cinq degrés, du plus fort au plus faible.

| Garantie | Degré |
| --- | --- |
| Pas de pointeur invalide ni de lecture hors limites dans le noyau | par conception : Rust, `unsafe` interdit |
| Un nom mal écrit, un module ou une fonction absents sont signalés avant l'exécution | vérifié par `feron verifier`, si l'auteur le lance |
| Une valeur contredit un type écrit | vérifié par `feron verifier --types`, pour les seuls cas certains |
| Pas de conversion silencieuse, pas d'entier qui déborde, division par zéro refusée | contrôlé à l'exécution |
| Imbrication, texte (16 Mio) et collection (10 millions d'éléments) bornés | contrôlé à l'exécution |
| `exige` et `garantit` | contrôlé à l'exécution ; désactivable |
| `tout ou rien` rétablit la mémoire du programme | contrôlé à l'exécution ; les fichiers et Python n'en font pas partie |
| `tout ou rien` valide ou annule une base ouverte avec `base` | par la transaction de la base ; une coupure pendant la validation est signalée, pas résolue |
| Une formule `toujours` donne ce que donnerait le calcul refait | contrôlé à l'exécution ; ce que Feron ne peut pas surveiller est relu |
| Une justification de `pourquoi` a été écrite par l'auteur | par conception : Feron n'en déduit aucune |
| `fichiers.remplacer` laisse l'ancien contenu ou le nouveau | protégé par la bibliothèque, si le système de fichiers renomme d'un coup |
| Droits d'accès aux fichiers, réseau, mémoire totale | dépend du système |
| Vérité d'une annotation de type à l'exécution | attributs déclarés : contrôlé ; ailleurs, avec `feron --types` seulement |
| Un programme qui dépasse `--mémoire N` s'arrête | contrôlé à l'exécution ; expérimental, mémoire de Python non comptée |
| Libération des valeurs qui se désignent entre elles | contrôlé à l'exécution, un peu plus tard ; **non garanti** si le cercle passe par Python |
| Comportement d'une bibliothèque Python | **non garanti** |
| Protection contre un programme malveillant | **non garanti**, voir ci-dessous |

## Le mode isolé n'est pas un bac à sable

`feron --isolé` refuse le module `fichiers`, `ouvrir` et toute bibliothèque
Python. C'est une règle du langage, pas une barrière du système d'exploitation :

- la mémoire n'est bornée qu'avec `--mémoire`, et la commande la mesure elle-même ;
- les modules écrits en Feron à côté du programme restent lisibles ;
- un défaut de l'interpréteur ne serait arrêté par rien d'autre.

Pour exécuter le programme d'un inconnu, ajoutez l'isolation du système :
conteneur, compte sans droits, limite de mémoire.

## Menaces étudiées

| Menace | Réponse actuelle | Reste |
| --- | --- | --- |
| Texte fabriqué pour faire planter l'interpréteur | bornes d'imbrication, tests génératifs | fuzzing guidé par la couverture |
| Clés choisies pour ralentir un dictionnaire | empreintes à secret tiré au lancement | la fonction est rapide, pas cryptographique : moins forte que SipHash |
| JSON ou CSV hostile | profondeur 100, taille bornée | |
| Paquet modifié en route | `paquets.txt` et `paquets.verrou` gardent le commit Git exact, dépendances comprises | un paquet pris dans un dossier local n'est pas verrouillé ; pas de signature d'auteur |
| Archive publiée remplacée | HTTPS de GitHub ; sommes SHA-256 publiées à côté des archives depuis la 0.5.0 | binaires non signés : Windows et macOS affichent un avertissement |
| Bibliothèque Python malveillante | aucune : elle a tous les droits de l'utilisateur | choisir ses sources |
| Dossier hostile ouvert dans VS Code | la commande n'est pas lancée tant que le dossier n'est pas approuvé | |

## Erreurs

Les classes d'erreur sont les mêmes en local, avec Python et dans le navigateur.
Code de sortie : 0 réussi, 1 erreur, 2 commande mal écrite, 130 programme
interrompu (Ctrl+C, ou budget `--tours` épuisé), 70 défaut interne de Feron.
Un code 70 est toujours un défaut à signaler.

## Comment c'est vérifié

- tests de chaque partie, et programmes entiers comparés à leur résultat ;
- `tests/anciens` garde les programmes livrés avec chaque version publiée, sans y toucher ;
- `tests/conformite.txt` montre chaque règle de la grammaire par un programme ;
- `tests/memoire.rs` relie des objets au hasard et vérifie que rien d'utile ne disparaît ;
- `tests/robustesse.rs` abîme les programmes du dépôt au hasard, avec une graine
  fixe, et exige que rien ne panique, que la mise en page soit stable et que
  l'exécution respecte son budget ;
- `outils/comparer_wasm.mjs` compare le navigateur et l'ordinateur.
