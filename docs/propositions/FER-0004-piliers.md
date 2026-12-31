# FER-0004 : `pourquoi`, `toujours` et `tout ou rien`

- Statut : acceptée, en cours d'écriture
- Branche : `phase-21-piliers`, partie de `main` (0.14.0). `phase-19-libre` est déjà entière dans `main`.
- Règle : aucun programme de la 0.14.0 ne change de sens. La syntaxe est gelée ; tout ce qui suit s'ajoute.

## 1. Audit de la 0.14.0

### `pourquoi` (`src/raisons.rs`, 1 710 lignes)

| | |
| --- | --- |
| Fonctionne | Calculs, fonctions et leurs paramètres, conditions, boucles (passages réunis), listes, dictionnaires, objets, formules `toujours`, erreurs rattrapées, plusieurs modules, variables défaites par `tout ou rien`. Profondeur et mémoire bornées : 40 étapes, 24 lectures, 10 parts. |
| En partie | `comme raison` rend un texte : un autre programme ne peut pas l'exploiter. |
| Architecture | L'histoire d'une valeur est un graphe immuable et partagé (`Raison`), relié à la ligne du programme. C'est la bonne base. |
| Coût | Un programme qui contient `pourquoi` garde l'arbre et note chaque lecture : environ dix fois plus lent dans une boucle. Les autres ne paient qu'un test par instruction. |
| Sécurité | Toute valeur citée est écrite en clair, y compris un mot de passe ou un salaire. |
| Manque | Le sens métier : pourquoi cette règle, d'où vient ce montant, qui l'a décidé. Une sortie structurée. La comparaison de deux résultats. Le masquage. |

### `toujours` (`src/eval.rs`, `calculer`)

| | |
| --- | --- |
| Fonctionne | La formule est relue à chaque lecture. Elle est donc toujours juste, à travers plusieurs niveaux, les collections, les objets et les modules. Une erreur apparaît à la lecture. |
| Coût | Relire deux fois un total relit deux fois toute la liste. Trois formules en chaîne, chacune lue deux fois par la suivante, calculent huit fois la première. |
| Cohérence | Aucun état intermédiaire faux, puisque rien n'est gardé. |
| Manque | Ne recalculer que ce qui a changé. Dire quel cycle empêche un calcul de finir. |

### `tout ou rien` (`src/retour.rs`)

| | |
| --- | --- |
| Fonctionne | Variables, listes, dictionnaires, objets, classes, références partagées, suppressions, blocs imbriqués, valeurs de Feron changées par Python. Essayé sur 3 000 suites de gestes tirées au hasard. |
| Coût | Une collection est copiée en entier avant son premier changement : modifier une clé d'un dictionnaire de 100 000 entrées le copie. |
| Sécurité | Rien ne relie le bloc à une base de données : un programme peut croire annuler ce qui est déjà écrit. |
| Manque | Bases de données, effets extérieurs, reprise. |

Un même passage obligé, `Evaluateur::garder`, précède déjà toute modification d'une collection. Les trois évolutions s'y appuient.

## 2. `pourquoi` : l'explication métier

### `parce que`

Une règle ou une donnée porte sa justification là où elle est écrite :

```feron
prime = 50000 parce que "prime de rendement du trimestre"
avance = 30000 parce que {"motif": "avance sur salaire", "auteur": "Awa", "date": "2026-12-12"}
toujours net = brut - avance parce que RÈGLE_NET
```

- `parce que` termine une affectation (`=`, `+=`…) ou une formule `toujours`. Deux noms qui se suivent étaient une erreur : aucun programme n'est touché, et `parce` reste un nom ordinaire.
- Ce qui suit est un texte, ou un dictionnaire dont les clés sont connues : `nom`, `motif`, `règle`, `source`, `référence`, `auteur`, `date`, `début`, `fin`, `unité`, `secret`. Une autre clé est une erreur, avec la liste.
- La justification est évaluée comme le reste du programme, même sans `pourquoi` : une faute s'y voit tout de suite. Elle ne change jamais la valeur.
- Feron ne la déduit jamais. Une valeur sans justification est annoncée comme telle.

Un module ou un commentaire ne suffisaient pas : l'un sépare la raison de la donnée, l'autre n'existe pas à l'exécution.

### Trois façons de demander

| Écriture | Réponse |
| --- | --- |
| `pourquoi net` | l'explication technique, comme aujourd'hui, avec les justifications à côté des valeurs |
| `pourquoi net en clair` | l'explication métier : composition, justifications, puis ce qui n'est pas justifié |
| `pourquoi net en données comme trace` | un dictionnaire, à enregistrer en JSON ou à comparer |

`comme raison` marche avec les trois. Aucun mot nouveau n'est réservé. `explique` n'est pas ajouté : il ferait la même chose que `pourquoi … en clair`.

La composition vient du calcul lui-même : une somme ou une différence montre ses termes et leur signe, et une étape faite de la même façon est dépliée. Une multiplication reste une étape, avec sa formule.

`{"secret": vrai}` remplace la valeur par « (masqué) » dans toutes les réponses, et cache la ligne du programme où elle est écrite. Une collection faite d'une valeur secrète est montrée sans son contenu. Un résultat calculé à partir d'elle reste visible : c'est à l'auteur de le masquer aussi.

Le module `explications` compare deux traces et nomme les valeurs qui ont fait changer un résultat.

## 3. `toujours` : ne refaire que le nécessaire

Le calcul reste tiré par la lecture : une formule ne travaille que si on la lit. C'est ce qui interdit les états intermédiaires, regroupe d'office les changements simultanés et rend l'ordre sans effet. On y ajoute une mémoire.

- Une formule est **gardable** si tout ce qu'elle lit est connu en la lisant : variables, attributs, éléments, calculs, compréhensions, autres formules, fonctions fournies sans effet. Une fonction écrite par le programme l'est si son corps l'est aussi.
- Ses dépendances sont les variables lues et toutes les collections que l'on peut atteindre depuis elles. Une variable se compare à ce qu'elle valait ; une collection prévient quand elle change, par `garder`.
- Une formule courte (`prix * quantité`) n'est pas gardée : la refaire coûte moins que la vérifier.
- Le résultat n'est gardé que s'il ne peut pas être modifié : nombre, texte, booléen, tuple de ceux-ci.
- Tout le reste est relu à chaque fois, comme aujourd'hui : heure, hasard, fichiers, réseau, Python, objets à méthodes spéciales. Aucune donnée extérieure n'est donc surveillée en silence.
- Une erreur n'est jamais gardée : la lecture suivante réessaie.
- Une formule qui dépend d'elle-même s'arrête avec une erreur qui montre le cycle.
- Avec `pourquoi`, rien n'est gardé : l'explication demande de refaire le calcul.

## 4. `tout ou rien` : un journal, et les bases de données

### En mémoire

Un changement simple (un élément remplacé ou ajouté, une clé écrite) note seulement ce qu'il défait. Un changement plus large (tri, insertion, suppression, tranche) copie la collection. Le journal d'un bloc intérieur réussi rejoint celui du bloc qui l'entoure.

### Blocs imbriqués

Un bloc intérieur est un point de sauvegarde du bloc extérieur. S'il échoue, il s'annule seul et son erreur peut être rattrapée. S'il réussit, rien n'est encore définitif : seul le bloc le plus extérieur valide.

### Participants

Le module `transactions` relie le bloc à ce qui sait valider et annuler :

| Fonction | Rôle |
| --- | --- |
| `participer(objet)` | l'objet suit le bloc : `commencer()`, `valider()`, `annuler()`, `poser(point)`, `revenir(point)`, `lâcher(point)` |
| `après_validation(f)` | `f` s'exécute une fois tout validé, jamais si le bloc échoue |
| `compenser(f)` | `f` s'exécute si le bloc échoue, dans l'ordre inverse : pour défaire une action extérieure |
| `en_cours()` | vrai dans un bloc |

La bibliothèque `base` s'inscrit elle-même à la première requête. SQLite, PostgreSQL, MariaDB et MySQL emploient leurs vraies transactions et leurs points de sauvegarde.

| Contexte | Garantie |
| --- | --- |
| Mémoire seule | tout ou rien |
| Mémoire et une base | la base décide : elle valide d'abord, la mémoire suit. Si elle refuse, la mémoire est remise |
| Deux bases | refusé : aucune ne sait annuler ce qu'elle a validé si l'autre échoue |
| Connexion perdue pendant la validation | `ErreurIncertaine` : la base a peut-être validé. Feron ne prétend pas le savoir |
| Paiement, SMS, e-mail | aucune annulation : boîte d'envoi, clé d'idempotence, compensation |

La bibliothèque `envois` range l'action à faire dans la même transaction que les données, puis l'exécute après, avec une clé qui empêche de la faire deux fois. Un envoi dont la réponse n'est pas arrivée reste « incertain » jusqu'à ce que le programme le tranche.

### Plusieurs programmes à la fois

Un programme Feron n'exécute qu'une instruction à la fois, et une tâche de `parallèle` reçoit une copie : la mémoire n'a pas de conflit. Entre deux programmes, c'est la base qui isole. Un conflit ou un interblocage devient `ErreurConflit`, et `rejouer(f)` recommence le bloc entier.

## 5. Les trois ensemble

| Question | Réponse |
| --- | --- |
| Que vaut une formule pendant un bloc ? | Ce que donnent les valeurs du moment : `exige solde >= 0` voit la modification. |
| Et après une annulation ? | Ce que donnent les valeurs remises. Une valeur gardée pendant le bloc est oubliée. |
| Que voit `pourquoi` après une validation ? | Les changements du bloc, avec leurs lignes. |
| Et après une annulation ? | L'histoire d'avant le bloc. Il n'en reste rien. |
| Dans quel ordre valide-t-on ? | Le corps, la base, la mémoire, puis `après_validation`. |

## 6. Ce qui n'est pas promis

Une transaction répartie sur plusieurs systèmes. L'annulation d'un fichier, d'un affichage ou d'une requête. Une justification que personne n'a écrite. Une donnée extérieure surveillée sans qu'on la relise.
