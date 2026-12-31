# Architecture

    texte → lexer → jetons → parser → arbre → portée → évaluateur ⇄ machine → effets
                      │                 │        │
                      │                 └────────┴→ vérification, types
                      ├→ mise en page
                      └→ symboles → serveur de langage → éditeurs

| Partie | Rôle |
| --- | --- |
| `lexer.rs`, `parser.rs`, `ast.rs` | du texte à l'arbre ; chaque erreur a une ligne et une colonne |
| `portee.rs` | décide avant l'exécution où vit chaque variable |
| `eval.rs`, `operations.rs`, `objets.rs` | parcourt l'arbre et agit |
| `code.rs`, `machine.rs` | expérimental : traduit fonctions et boucles en opérations, et les exécute |
| `valeurs.rs`, `dico.rs` | valeurs et dictionnaires |
| `fournis.rs`, `fournis/` | bibliothèque écrite en Rust et en Feron |
| `monde.rs` | tout ce qui vient de l'extérieur : écran, clavier, heure, hasard, arguments, Python |
| `verification.rs`, `types.rs`, `veille.rs` | erreurs trouvées sans exécuter |
| `formatage.rs`, `symboles.rs`, `serveur.rs`, `essais.rs`, `rejeu.rs` | outils |
| `vocabulaire.rs` | catalogue des mots-clés, seule source pour l'analyse et les outils |
| `modele.rs`, `annotations.rs` | membres déclarés, visibilité, interfaces ; types vérifiés à l'exécution |
| `fiches.rs` | prototype : réécrit une `fiche` en classe |
| `exact.rs` | arithmétique décimale exacte |
| `raisons.rs`, `raisons/` | `pourquoi` : histoire des valeurs, justifications, réponses en clair et en données |
| `formules.rs` | mémoire de `toujours` : ce qu'une formule lit, et ce qui la fait refaire |
| `retour.rs`, `transactions.rs` | `tout ou rien` : journal des changements ; base, compensations et actions d'après |
| `copie.rs`, `parallele.rs` | module `parallèle` : copie de valeurs d'un fil à l'autre, distribution des tâches |
| `renommage.rs` | renommage dans tous les fichiers d'un projet |
| `paquets.rs`, `catalogue.rs` | paquets écrits en Feron ; leur recherche par nom |
| `rechargement.rs`, `profil.rs` | `feron suivre` et `feron profiler` |
| `adaptateur.rs`, `debogueur.rs` | `feron deboguer` : le premier parle à l'éditeur, le second arrête le programme |
| `dialogue.rs` | messages JSON, communs au serveur et au débogueur |
| `ramasseur.rs`, `memoire.rs` | valeurs qui se désignent entre elles ; compte des octets pour `--mémoire` |
| `unicode.rs` | accents composés et décomposés ; tables écrites par `outils/tables_unicode.py` |
| `bureau.rs`, `ecran/` | Feron UI, expérimental : moteur graphique séparé, compilé avec l'option `bureau` |
| `reseau.rs` | module `réseau` : HTTP, client et serveur, tout ce qui arrive étant borné |
| `https.rs`, `https/` | HTTPS, expérimental : paquet séparé, compilé avec l'option `https` |
| `cobol.rs` | zones d'un enregistrement COBOL : EBCDIC, COMP-3, binaire |
| `zoneinfo.rs`, `fuseau.rs` | fuseaux horaires : lecture des fichiers de Linux et macOS ; appel au système, ICU sous Windows |
| `python/` | pont vers Python (PyO3), un fichier séparé |
| `wasm/` | le même interpréteur pour le navigateur |

Le noyau n'a aucune dépendance. `monde.rs` est la seule porte vers l'extérieur :
c'est ce qui rend possibles le navigateur, le mode isolé et le rejeu, qui
remplacent une partie du monde sans toucher à l'évaluateur.

## Mémoire

Les valeurs sont partagées par comptage de références : elles sont libérées dès que
plus rien ne les désigne. Un cercle, comme un parent et son enfant, échappe à ce compte.
`ramasseur.rs` le retrouve : il suit les objets, les listes et les dictionnaires par où un
cercle peut passer, compare pour chacun les références qui existent à celles qui viennent
des valeurs examinées, et vide ce que rien d'autre ne retient. Une référence oubliée par
ce calcul garde une valeur en trop ; elle ne peut pas en libérer une de trop.

La recherche commence après 2 000 valeurs suivies, puis attend que leur nombre ait assez
grandi : son coût reste proportionnel au travail du programme. Un cercle qui passe par un
objet Python n'est pas libéré avant la fin.

`--mémoire N` compte les octets réservés. Le programme s'arrête avec un message situé
après l'instruction qui dépasse ; au-delà de 256 Mio de plus, la réservation est refusée
et la commande s'arrête net.

## Plusieurs cœurs

Une valeur ne change pas de fil : ses références se comptent sans protection, ce qui garde
rapides les programmes ordinaires. `parallèle` donne donc à chaque fil son propre
interpréteur. `copie.rs` écrit les valeurs sous une forme sans référence, puis les
reconstruit ; une fonction part avec le texte où elle est écrite et les variables qu'elle
lit. Au retour, les classes et les fonctions du programme redeviennent les originales.

Après chaque tâche, le mécanisme de `tout ou rien` remet comme avant ce qu'elle a modifié :
la suivante part du même état, quel que soit le fil qui la prend.

## Débogueur

`feron deboguer` lance le programme dans un second processus, relié par une adresse locale
et un jeton à usage unique. Le programme s'arrête aux mêmes endroits que ceux où
`pourquoi` observe une instruction : sans débogueur, rien ne s'ajoute à l'exécution.

## Forme intermédiaire (expérimental)

À sa première exécution, le corps d'une fonction ou une boucle devient une suite
d'opérations (`code.rs`), que `machine.rs` exécute.

- Les variables restent où l'évaluateur les range : les deux moteurs se passent la main à
  tout moment. Ce que `code.rs` ne traduit pas reste un morceau d'arbre, exécuté par
  l'évaluateur.
- La machine ne traite elle-même que des cas courants : deux entiers, deux nombres à
  virgule, une liste et un rang, un attribut ordinaire. Le reste appelle les fonctions de
  l'évaluateur. Les règles et les messages d'erreur ne sont donc écrits qu'une fois.
- Un appel entre fonctions ordinaires n'emploie pas la pile du système. Il compte la même
  place que dans l'arbre : la limite d'appels imbriqués ne change pas.
- `pourquoi` et `feron deboguer` gardent l'arbre, qu'ils observent instruction par
  instruction.

`tests/machine.rs` exécute les exemples, les règles de la grammaire et des milliers de
programmes tirés au hasard par les deux chemins : affichages, erreurs, traces et nombre de
tours doivent être les mêmes. Les mesures sont dans [Performances](PERFORMANCES.md).

## Règles

- `unsafe` est interdit dans la bibliothèque (`forbid`) et refusé dans la
  commande, sauf quelques appels à Windows. Le pont Python en a quelques-uns. Chacun porte un
  commentaire `SAFETY` avec sa raison.
- Une erreur de l'utilisateur est une `Erreur` située, jamais une panique.
- Une fonction du monde extérieur passe par `monde.rs`.
- Le noyau ne dépend ni de `ecran/` ni de `https/` : la commande les branche par `monde.rs`.
- Pas de nouvelle dépendance dans le noyau sans proposition acceptée.
