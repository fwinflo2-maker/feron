# Vision de Feron 1.0

**Décisions validées le 25 décembre 2026** : les dix recommandations de la partie 8 sont retenues.
Les parties 1 à 6 et 9 décrivent la 0.6.0 (`ea9c253`), avant tout changement ; l'avancement est en
partie 11.

Le but : que Feron soit le meilleur choix sur un terrain précis, les programmes qui
**justifient leurs résultats** et **ne laissent rien à moitié fait** : paie, comptabilité,
facturation, stock, transferts.

Dans ce document :

- **[exécuté]** : constaté en lançant un programme ou une suite de tests ;
- **[lu]** : déduit du code ou d'une documentation, sans exécution.

Sauf mention contraire, les comportements décrits ont été exécutés avec la 0.6.0 installée.

## 1. En bref

- **La base est saine.** Les 303 tests Rust lancés réussissent ; les décimaux exacts et cinq modes
  d'arrondi existent déjà et tiennent bon.
- **`pourquoi` n'est pas encore digne de confiance.** Il peut nommer une instruction qui n'a rien
  à voir avec la valeur, et dans une boucle il ne montre que la dernière contribution. Sur une paie
  dont la première cotisation est fausse, il ne la montre pas.
- **`tout ou rien` a un trou silencieux.** Une liste Feron modifiée par une fonction Python n'est
  pas rétablie, sans aucun avertissement. C'est documenté, mais le programme ne le dit pas.
- **`toujours` est simple et juste**, avec un coût qui peut exploser et une protection incomplète.
- **Aucune des trois idées n'est nouvelle prise seule.** Ce qui est peu courant est de les trouver
  ensemble, dans un langage général, en français, avec des messages faits pour être lus.
- **Dix décisions t'attendent** (partie 8).

## 2. Résultats réels des tests

| Vérification | Résultat |
| --- | --- |
| Compilation des tests (`cargo test -p feron --no-run`) | réussie, 19 min |
| Les 23 suites Rust de `feron` | 303 réussis, 0 échec |
| Suite `https` | **0 test exécuté** : elle demande l'option `https`, absente de cette compilation |
| `cargo fmt --all --check` | aucun écart |
| `cargo clippy -p feron --all-targets` | aucun avertissement |
| Exécutable comparé à WebAssembly | 22 programmes, 0 écart |
| Tests des applications (0.6.0 installée) | 63 réussis, 0 échec |
| Débogueur avec Python | réussi |
| Programmes d'essai du pont Python et des versions publiées | 31 réussis ; ceux qui demandent NumPy, pandas, scikit-learn, TensorFlow ou Flask ont été **sautés**, ces bibliothèques n'étant pas installées |
| Bibliothèques officielles | 47 tests, 9 exemples et l'application de tâches : réussis |
| Exemples et fautes du site | 205 programmes et 39 fautes conformes |
| Extension VS Code | 6 réussis, 0 échec |
| Intégration continue de `main` | marquée en échec, mais aucun test n'échoue : des travaux macOS ont été annulés faute de machine |

Non vérifié ici : HTTPS, les bibliothèques sautées ci-dessus, Feron UI. L'intégration continue couvre
HTTPS et une partie de ces bibliothèques.

## 3. Ce que font réellement les trois mécanismes

### 3.1 `pourquoi`

Dès qu'un programme contient `pourquoi`, **toute** son exécution est suivie : chaque variable garde
l'instruction qui l'a écrite et les valeurs que cette instruction a lues. `pourquoi x` affiche cet
arbre, sur 6 niveaux et 25 lignes au plus.

| Situation | Constat |
| --- | --- |
| Fonctions, paramètres, valeurs renvoyées | suivis, y compris à travers un module |
| Objets, `fiche`, attributs, dictionnaires, listes | suivis ; 5 dernières modifications |
| `toujours`, nombres exacts, erreurs rattrapées | suivis |
| Après l'annulation d'un `tout ou rien` | l'histoire annulée est oubliée, ce qui est juste |
| Condition d'un `si`, d'un `sinon` | montrée |
| Retour anticipé | la condition qui n'a **pas** été remplie n'apparaît pas (documenté) |
| `a si c sinon b` | les valeurs lues sont montrées, pas la branche choisie |
| Récursion | un seul niveau d'appel est détaillé |
| Appel à Python | le résultat est montré, sans les arguments si ce sont des valeurs écrites |
| Liste changée par Python | la valeur est juste, le changement n'est pas signalé |

**Défauts trouvés**

1. **Explication fausse** après une suppression dans la même collection :

   ```text
   stock = {"a": 1, "b": 2}
   stock["b"] = 5
   supprimer stock["a"]
   pourquoi stock["b"]
   → stock["b"] vaut 5, ligne 3 : supprimer stock["a"]
   ```

   La bonne réponse est la ligne 2. `retirer` fait de même. Cause [lu] : `noter_changement`, dans
   `raisons.rs`, efface l'histoire de tous les éléments dès qu'un rang a pu bouger, même pour un
   dictionnaire, qui n'a pas de rang.
2. **Une somme ne montre que sa dernière part.** `retenues += montant` (3 fois) affiche le départ et
   la troisième cotisation. En mettant un taux faux sur la première, l'explication ne la cite pas.
3. **`pourquoi` peut modifier le programme.** `pourquoi l.retirer(0)` retire vraiment l'élément.
4. **`pourquoi longueur(l)` répond « l vaut [3, 4] »** : ni la question ni la réponse. Même chose avec
   `arrondir(x, 2)`, `texte(x)` et `l.position(4)`.
5. **Lignes tronquées** quand seul un module emploie `pourquoi` : « v valait 6, valeur donnée, »
   s'arrête sur une virgule.
6. `pourquoi (x)` : « le nom « pourquoi » n'est pas défini ».
7. L'explication ne peut qu'être affichée. Impossible de la ranger dans un bulletin ou un journal.

### 3.2 `toujours`

`toujours t = prix * q` lie un nom à une formule, **recalculée à chaque lecture**. Rien n'est gardé en
mémoire entre deux lectures : c'est pour cela que le résultat est toujours juste.

| Situation | Constat |
| --- | --- |
| Fonction, classe, `fiche`, héritage, module, fermeture | fonctionne |
| Collection modifiée sur place | formule à jour |
| `t = 3`, `t += 1`, `pour t dans`, `m.t = 3` | refusés, message clair |
| Formule qui dépend d'elle-même | « le calcul de « a » ne finit pas » |
| Erreur dans la formule | signalée à la lecture, à la ligne de la formule |
| `toujours t: entier = …`, `toujours a, b = …`, `toujours o.x = …` | refusés |

**Défauts trouvés**

1. `fonction t()`, `classe t`, `importer … comme t` et `sauf … comme t` **remplacent la formule sans
   erreur**, alors que `t = 3` est refusé.
2. `feron verifier` ne signale pas `t = 2` après `toujours t = 1`.
3. `t.ajouter(3)` sur une formule qui donne une liste est accepté et **perdu en silence**.
4. Une formule qui agit (`journal.ajouter(1)`, hasard) agit à chaque lecture : `t == t` peut être faux.
5. Une chaîne où chaque formule lit deux fois la précédente double son temps à chaque niveau.

### 3.3 `tout ou rien`

À l'entrée du bloc, Feron note les variables. Avant la première modification d'une collection ou d'un
objet, il en garde une copie. Si une erreur sort du bloc, tout est remis.

| Situation | Constat |
| --- | --- |
| 16 façons de modifier liste, dictionnaire, objet, classe | toutes annulées |
| Fonctions appelées, modules, fermetures | annulés |
| Blocs imbriqués | l'extérieur annule aussi ce que l'intérieur avait gardé |
| `retourner`, `arrêter`, `continuer` | sorties normales : les changements restent |
| `quitter()` | annule, puis quitte |
| Erreur rattrapée **dans** le bloc | pas d'annulation : aucune erreur n'est sortie |
| Erreur dans `finalement` après un bloc réussi | les changements restent |
| Calcul dans `parallèle` | annulé avec le reste |
| `attendre` | refusé |
| Texte affiché, fichier écrit, tirage au hasard | **pas** annulés |
| `t[0] = 1` sur un objet Python que Feron ne sait pas copier | refusé, avec un message |

**Défauts trouvés**

1. **Collection Feron modifiée par une fonction Python : pas rétablie, aucun message.**

   ```text
   importer bisect
   l = [1, 3]
   tout ou rien:
       bisect.insort(l, 2)
       échouer("a")
   sauf:
       afficher(l)
   → [1, 2, 3]
   ```

   Même résultat avec `heapq.heappush`, un dictionnaire, ou un attribut d'objet Feron.
2. **Les méthodes d'objets Python passent aussi en silence** (`tampon.write("x")`), alors que
   l'affectation directe est refusée. La règle est difficile à deviner.
3. **SQLite** : une ligne insérée dans le bloc reste dans la base. La bibliothèque `base` a sa propre
   `transaction()`, sans lien avec `tout ou rien`.

### 3.4 Coût mesuré

Médiane de trois lancements, démarrage compris (38 ms et 8,2 Mo pour un programme vide), sur un
ordinateur portable qui compilait en même temps. **Ce sont des ordres de grandeur.**

| Mesure | Sans | Avec |
| --- | --- | --- |
| `pourquoi`, boucle de 200 000 tours | 61 ms | 508 ms |
| `pourquoi`, dictionnaire de 100 000 clés | 198 ms, 18,5 Mo | 619 ms, 66,3 Mo |
| `toujours`, 300 000 lectures | 78 ms | 269 ms |
| `tout ou rien`, 100 000 blocs sur une petite liste | 72 ms | 156 ms |
| `tout ou rien`, 300 blocs changeant une case d'une liste de 100 000 | 61 ms | 1 038 ms |

- `pourquoi` coûte cher, mais seulement aux programmes qui l'emploient. Sa mémoire grandit avec les
  collections, pas avec les tours de boucle.
- `tout ou rien` coûte la taille de ce qu'on modifie, pas la taille du changement : environ 3 ms
  pour 100 000 éléments.
- Vingt formules `toujours` enchaînées, chacune lisant deux fois la précédente : 439 ms ; seize : 69 ms.

## 4. Décimaux exacts et arrondis

**Feron les gère déjà.** Il n'y a pas de chantier à ouvrir, seulement des finitions.

| Besoin | Constat |
| --- | --- |
| `exact("0.1") + exact("0.2")` | `0.3` |
| Mélange avec un décimal ordinaire | refusé (`+`, `*`, `<`), message qui dit quoi écrire |
| `exact(0.1)` | refusé : le nombre est déjà approché |
| `exact(1) / 3` | refusé, renvoie vers `diviser(1, 3, 2)` du module `métier` |
| Dépassement de 38 chiffres ou 28 décimales | erreur, jamais de valeur tronquée |
| Arrondis | `commercial` (d'office), `bancaire`, `inférieur`, `supérieur`, `tronqué` |
| Partage sans perdre un centime | `répartir(100, [1, 1, 1])` donne `33.34, 33.33, 33.33` |

Reste à améliorer :

- `f(0.1)` avec `x: exact` passe sans `--types`, alors qu'une `fiche` le refuse.
- `exact("0.1") == 0.1` donne `faux` tandis que `<` est refusé : le piège est silencieux.
- `diviser` demande un import, alors que c'est l'opération la plus courante après `arrondir`.
- Écrire `exact("19.99")` partout est lourd.

## 5. Trois programmes, en Feron et en Python

Dossier [`docs/vision`](vision). Chaque couple donne les mêmes montants. Les taux sont des exemples,
pas la loi. Le Python emploie `Decimal`, des `dataclass` figées, des propriétés et des annotations.

Lignes de code, sans lignes vides, commentaires ni description :

| Programme | Feron | Python |
| --- | --- | --- |
| Bulletin de paie | 29 | 31 |
| Sortie de stock | 22 | 27 |
| Facture avec TVA | 23 | 43 |

L'écart de la facture vient surtout de `fiche` et `toujours` face aux propriétés et à leurs types. Une
partie tient à la mise en page habituelle de Python. Les deux autres sont **presque à égalité**.

### Quinze fautes, réparties entre les trois programmes

| Faute | Feron | Python |
| --- | --- | --- |
| Nom d'attribut mal écrit | **avant l'exécution** (`verifier`) | à l'exécution |
| Prix ou taux en décimal ordinaire (2 fautes) | à la création de la `fiche` | plus loin, au premier calcul |
| Quantité donnée en texte | à la création de la `fiche` | plus loin, au premier calcul |
| Heures ou quantité négatives (2) | contrat | `raise` écrit à la main |
| Article inconnu en deuxième ligne | refusé, stock intact | refusé, stock intact |
| Écrire dans un total calculé | refusé | refusé |
| Division par 3 sans arrondi | **refusée** | arrondie à 28 chiffres, sans rien dire |
| Prix et taux intervertis | non vue | non vue |
| Plafond oublié, arrondi oublié, taux dix fois trop grand (3) | non vues | non vues |
| Contrôle du stock supprimé, annulation oubliée (2) | non vues | non vues |

Neuf fautes détectées par Feron, huit par Python, six par personne. **L'écart est mince.** Feron les
signale plus tôt et plus près de leur cause.

### Où Python fait mieux

- **Vérification avant l'exécution.** Un outil comme mypy ou pyright devrait signaler les décimaux et
  le texte passés à `Ligne(…)` [lu : aucun des deux n'est installé ici]. `feron verifier --types`
  n'en voit aucun.
- **Le stock sans `tout ou rien` est tout aussi sûr** : tout vérifier, puis tout modifier. C'est
  simple, rapide et connu. `tout ou rien` gagne quand la vérification ne peut pas précéder
  l'action, ou quand elle est répartie entre plusieurs fonctions.
- Débogueurs, bibliothèques comptables, bases de données et documentation : sans comparaison possible.
- `Decimal` a une précision réglable ; celle de Feron est fixe.

### Expliquer un résultat faux

C'est l'avantage le plus net, mais il est **incomplet**.

- Python n'a rien dans le langage : il faut des `print`, un journal ou le débogueur.
- Feron explique le net jusqu'aux heures et au taux horaire, sans une ligne de plus que `pourquoi net`.
- Mais avec le taux de « santé » dix fois trop grand, le bulletin donne 2540.77 et `pourquoi net` ne
  parle que de la « retraite complémentaire », la dernière de la boucle. **C'est précisément le cas
  que Feron doit réussir.**

## 6. Ce qui existe déjà ailleurs

| Mécanisme | Antécédents | Ce que Feron fait autrement |
| --- | --- | --- |
| `pourquoi` | Le *Whyline* répond à « pourquoi » et « pourquoi pas » depuis 2004 [1]. Excel montre les antécédents d'une cellule [2]. *noWorkflow* enregistre les dépendances entre variables d'un script Python [3]. Pernosco remonte l'origine d'une valeur dans un enregistrement fait par rr [4]. Catala, langage pour la loi, peut afficher la trace d'un calcul [5]. | Une instruction du langage, sans outil à part ; réponse en français ; conditions comprises |
| `toujours` | Toute formule de tableur. Les valeurs dérivées de Svelte, recalculées seulement quand il le faut, et où modifier l'état est interdit [6]. Babelsberg emploie même le mot `always` pour des contraintes qui vont dans les deux sens [7]. | Une formule à sens unique, sans outil ni bibliothèque |
| `tout ou rien` | Les transactions des bases de données. Les transactions en mémoire de Haskell [8]. Les blocs *try-all* étudiés par Microsoft en 2004, avec des actions d'annulation pour les ressources externes [9]. Les *Worlds* [10]. Verse, d'Epic, annule les effets d'une expression qui échoue [11]. | Une annulation ordinaire, pour listes et objets modifiables, sans type particulier à déclarer |

**Ce qui n'est pas original** : l'idée de chacun des trois mécanismes.

**Ce qui l'est peut-être** : leur réunion. L'histoire de `pourquoi` est annulée avec le bloc
`tout ou rien`, et une formule `toujours` s'explique comme le reste. Je n'ai trouvé aucun langage
général qui propose les trois ensemble, mais cette recherche a été courte : à présenter comme
« à notre connaissance ».

**Ce que les autres font mieux** : le Whyline répond à « pourquoi pas » ; Svelte ne recalcule pas pour
rien et interdit les effets ; *try-all* sait annuler hors de la mémoire ; Pernosco ne perd rien de
l'histoire.

Je me suis appuyé sur les pages et résumés trouvés par recherche, sans relire chaque article en entier.

1. [Ko et Myers, *Designing the Whyline*, 2004](https://hci.rwth-aachen.de/materials/conferences/CHI2004/1p151.pdf) ; [version pour Java](https://faculty.washington.edu/ajko/papers/Ko2008JavaWhyline.pdf)
2. [Microsoft, relations entre formules et cellules](https://support.microsoft.com/en-us/excel/display-the-relationships-between-formulas-and-cells)
3. [noWorkflow](https://pypi.python.org/pypi/noworkflow)
4. [Pernosco, explication du flux de données](https://robert.ocallahan.org/2019/11/explaining-dataflow-in-pernosco.html) ; [rr](https://rr-project.org/)
5. [Catala, option `--trace`](https://catalalang.github.io/catala/catala.html) ; [article](https://arxiv.org/abs/2103.03198v2)
6. [Svelte, `$derived`](https://svelte.dev/docs/svelte/$derived)
7. [Babelsberg/R](https://www.github.com/babelsberg/babelsberg-r)
8. [*Composable Memory Transactions*](https://www.microsoft.com/en-us/research/publication/composable-memory-transactions/)
9. [Microsoft Research, rapport TR-2004-140](https://www.microsoft.com/en-us/research/wp-content/uploads/2016/02/tr-2004-140.pdf)
10. [*Worlds: Controlling the Scope of Side Effects*](https://link.springer.com/doi/10.1007/978-3-642-22655-7_9)
11. [Verse, exécution spéculative](https://dev.epicgames.com/documentation/fortnite/speculative-execution)

## 7. Définition proposée des trois mécanismes

C'est le texte que les tests de conformité devront vérifier. **En gras**, ce qui changerait.

### 7.1 `pourquoi expression`

- **Rôle** : affiche la valeur, l'instruction qui l'a donnée, les valeurs lues, les conditions suivies.
- **Promesse** : *une explication peut être incomplète, elle n'est jamais fausse.* **Ce qui manque est
  dit** (« la suite n'a pas été gardée », « modifié hors de Feron »).
- **Une question ne change rien** : ce que l'expression modifie en mémoire est aussitôt annulé.
- **Une somme montre ses parts** : les 10 dernières contributions, puis « et 12 autres avant ».
- **La valeur affichée est celle de l'expression écrite** : `pourquoi longueur(l)` répond
  « longueur(l) vaut 2 ».
- Bornes : 6 niveaux, 40 lignes, 5 modifications par collection. L'intérieur de Python n'est pas suivi.

```text
retenues vaut 450.13, ligne 31 : retenues += montant (3 fois)
├─ au départ, retenues valait 0.00, ligne 27
├─ 1er tour, montant valait 149.55, ligne 29 : montant = retenue(brut, c)
├─ 2e tour, montant valait 206.37, ligne 29 : montant = retenue(brut, c)
└─ 3e tour, montant valait 94.21, ligne 29 : montant = retenue(brut, c)
```

### 7.2 `toujours nom = formule`

- **Rôle** : le nom vaut toujours sa formule, calculée au moment où on le lit.
- **Le nom ne se remplace que par un autre `toujours`**, ou se libère par `supprimer`. Une affectation,
  **une fonction, une classe, un import ou un `sauf … comme`** du même nom est une erreur, **que
  `feron verifier` signale aussi**.
- Une erreur de la formule apparaît à la lecture. Une formule circulaire est une erreur.
- **`verifier` avertit** quand une formule modifie visiblement quelque chose, ou quand on modifie son
  résultat sur place.

Message conservé : « « t » suit toujours sa formule : il ne reçoit pas d'autre valeur ».

### 7.3 `tout ou rien:`

- **Rôle** : si une erreur sort du bloc, la mémoire du programme redevient celle de l'entrée.
- **Promesse** : *ce que Feron peut remettre est remis ; ce qu'il ne peut pas remettre, il le dit.*
- Sont remis : variables, listes, dictionnaires, objets, classes, modules, **même si c'est Python qui
  les a modifiés**.
- Ne sont pas remis : texte affiché, fichiers, réseau, bases, objets propres à Python.
- `sauf` et `finalement` ne font pas partie du bloc : leurs changements restent. Une erreur dans
  `finalement` après un bloc réussi n'annule rien.
- Sorties normales : `retourner`, `arrêter`, `continuer`. `quitter()` et une limite dépassée annulent.
- Ce n'est pas une transaction de base de données : rien ne protège d'une coupure de courant.

Message conservé : « « tout ou rien » ne saurait pas remettre un objet … comme avant ».

## 8. Décisions qui te reviennent

**D1. Que montrer d'une somme faite en boucle ?**
A. La dernière part, comme aujourd'hui. B. Les 10 dernières, puis le nombre des autres. C. Toutes.
B garde la mémoire bornée ; C peut l'épuiser. **Recommandation : B.** C'est le changement le plus
important de ce document.

**D2. `pourquoi` devant un appel qui modifie quelque chose ?**
A. Laisser faire. B. Évaluer puis annuler, avec le mécanisme de `tout ou rien`. C. Refuser les appels.
C casserait `pourquoi f(x)`, employé aujourd'hui. **Recommandation : B.** Un fichier écrit par l'appel
resterait écrit.

**D3. Garder une explication dans un document ?**
A. Affichage seul. B. `pourquoi net comme texte` range l'explication dans une variable.
Un bulletin ou un journal d'audit en a besoin. L'écriture est refusée aujourd'hui, donc rien ne casse.
**Recommandation : B**, avant le gel.

**D4. `toujours` : recalculer ou garder le résultat ?**
A. Recalculer à chaque lecture. B. Garder le résultat jusqu'à un changement.
B est plus rapide, mais une dépendance manquée donnerait un total faux, surtout avec Python.
**Recommandation : A**, et mesurer avant d'y revenir. B resterait possible plus tard.

**D5. `fonction t()` ou `importer … comme t` sur un nom `toujours` ?**
A. Remplace en silence. B. Erreur. Un programme qui le fait aujourd'hui cesserait de marcher ; je
chercherai ce cas dans tous les programmes du dépôt. **Recommandation : B.**

**D6. Collection Feron donnée à une fonction Python dans `tout ou rien` ?**
A. Pas rétablie, documenté. B. Copiée avant l'appel. C. Appel refusé.
B coûte une copie par collection donnée, contenu imbriqué compris. C interdirait beaucoup d'appels sans
danger. **Recommandation : B.**

**D7. Méthode d'un objet propre à Python dans le bloc ?**
A. Silence. B. Refus. C. Avertissement de `feron verifier`.
B refuserait aussi les simples lectures, car Feron ne sait pas les distinguer. **Recommandation : C.**

**D8. Bases et fichiers dans `tout ou rien` ?**
A. Mémoire seulement. B. `tout ou rien avec base:` lie le bloc à la transaction de la base. C. Rétablir
aussi les fichiers. C promettrait plus qu'il ne tient en cas de coupure.
**Recommandation : A pour la 1.0, B ensuite.** B s'ajoute sans rien casser.

**D9. Une écriture courte pour les exacts ?**
A. `exact("19.99")` seulement. B. Un suffixe, comme `19.99x`. C. `19.99` devient exact.
C changerait le résultat de programmes existants. B peut s'ajouter après le gel.
**Recommandation : A pour la 1.0**, mais rendre `diviser` disponible sans import.

**D10. Valeur de départ partagée ?** `fonction f(l=[])` garde la même liste d'un appel à l'autre, comme
Python. A. Garder. B. La recalculer à chaque appel. **Recommandation : B**, avec un avertissement
avant le changement.

## 9. Bogues et points non tranchés

### Bogues, en plus de ceux de la partie 3

| N° | Exemple minimal | Constat |
| --- | --- | --- |
| 1 | `essayer: quitter(7)` puis `finalement: retourner 1`, dans une fonction | le programme ne s'arrête pas |
| 2 | `f"{a n'est pas 2}"` | « { n'est pas refermée » |
| 3 | `p.l += ["x"]` sur un attribut constant ou typé | erreur affichée, mais la liste a changé |
| 4 | `importer m` puis `m.K = 9`, où `K` est une constante | accepté |
| 5 | `9223372036854775807 + 1` | erreur, ou résultat si un module Python a été importé |
| 6 | `x = -9223372036854775808` | ce nombre, pourtant valide, ne peut pas s'écrire |
| 7 | `renvoyer = 10` puis, dans une fonction, `renvoyer -x` | la fonction renvoie `rien` en silence |
| 8 | `exige -a > 0` | « le nom « exige » n'est pas défini » |
| 9 | une `fiche` avec une valeur du mauvais type | le message parle de `__init__()` |
| 10 | deux `constructeur` dans une classe | le premier disparaît sans erreur |

Le n° 5 compte pour l'argent : **le même calcul ne doit pas dépendre de la présence de Python.**

### Grammaire : à trancher ou à corriger dans la documentation

| Exemple | Question |
| --- | --- |
| `avec (f()):` | la grammaire le dit refusé, il est accepté |
| `classe C hérite de A, B:` | annoncé, mais refusé ; `classe C(A, B):` marche |
| `exiger x > 0` | l'infinitif est refusé sans que le message propose `exige` |
| `list: liste = []` | refusé alors que `list = []` passe |
| `d[objet]` | deux objets égaux ne sont pas la même clé : à garder ? |
| `renvoyer` / `retourner`, `rattraper` / `sauf`, `enfin` / `finalement` | le mot conseillé est encore marqué expérimental, l'autre est stable |
| `exige`, `garantit` | « stables » dans le code, « expérimentaux » dans la documentation |
| `fiche` | quelles instructions admettre dans son corps ? |

## 10. Plan jusqu'au gel de la syntaxe

Chaque étape finit avec toutes les suites vertes. Rien n'est publié sans ton accord.

1. **Tests de conformité d'abord.** La partie 7, telle que tu l'auras validée, écrite en tests. Ceux qui
   échouent aujourd'hui sont listés, pas contournés.
2. **`pourquoi` ne ment plus** : explication fausse après une suppression, valeur de l'expression
   écrite, lignes tronquées, question sans effet (D2).
3. **`pourquoi` explique une somme** (D1), puis se range dans une variable (D3).
4. **`tout ou rien` sans trou silencieux** (D6, D7).
5. **`toujours` protégé partout**, à l'exécution et dans `verifier` (D5).
6. **Bogues de la partie 9**, en commençant par les n° 1, 3, 5 et 7, qui faussent un résultat en silence.
7. **Exacts** : `diviser` sans import, contrôle des paramètres `exact`, comparaison piégeuse.
8. **Points de grammaire** tranchés un par un, puis `GRAMMAIRE.md` et `grammaire.ebnf` mis d'accord avec
   le code. Changement annoncé pour D10.
9. **Non-régression** : tous les programmes des versions publiées, les applications et ceux de
   `docs/vision` doivent garder leur résultat. Toute exception est signalée et justifiée.
10. **Performance en dernier**, là où la mesure le demande. Deux candidats : la copie entière d'une
    grande collection pour une seule case modifiée, et les formules `toujours` enchaînées.
11. **Version d'essai de la 1.0**, sans nouveauté, puis gel.

**Critère de sortie** : dans chacun des trois programmes de `docs/vision`, une valeur fausse introduite
n'importe où dans les données est nommée par `pourquoi`, avec sa ligne.

## 11. Avancement

**Étape 1, tests de conformité** **[exécuté]** : `feron/tests/mecanismes.rs`, 30 essais tirés de la
partie 7. Avec le code de la 0.6.0, 9 réussissent et 21 échouent :

- `pourquoi`, 17 échecs : explication fausse après une suppression, un `+=` ou une clé exacte ; parts
  d'une somme ; valeur de l'expression écrite ; question qui modifie ; lignes incomplètes ; suite
  coupée sans le dire ; réponse impossible à ranger.
- `toujours`, 3 échecs : nom repris par une fonction, une classe ou un import ; `feron verifier` muet.
- `tout ou rien`, 1 échec : méthode d'un objet Python non annoncée. `python/essais/annulation.fe`
  montre aussi que ce que Python change dans une valeur de Feron n'est pas remis.

**Étapes 2 à 5, les trois mécanismes** **[exécuté]** : les 30 essais réussissent. En les faisant passer,
trois attentes que j'avais écrites avant le code ont été précisées : une valeur écrite dans le programme
est montrée avec sa ligne, sans recopier l'instruction ; `l += [x]` et `l.insérer(0, y)` montrent aussi
la liste d'avant.

**Critère de sortie** **[exécuté]** : `une_donnee_fausse_est_nommee` introduit 24 valeurs fausses, une par
une, dans les trois programmes de `docs/vision`. `pourquoi` les nomme toutes, avec leur ligne. Restent hors de
l'essai : les données qui ne changent pas la valeur demandée (le stock de « stylo » n'entre pas dans
celui de « cahier »), les zéros de départ, les nombres de décimales et les libellés.

**Étape 6, bogues de la partie 9** **[exécuté]** : les dix sont corrigés, chacun avec un essai. Le n° 5, le
débordement d'un entier selon la présence de Python, l'est par de grands entiers écrits dans Feron
(`feron/src/grand.rs`, sans paquet extérieur) : choix validé le 25 décembre 2026. Une erreur partout
aurait cassé `python/essais/tableaux.fe`, qui compte sur `2 ** 100` depuis la 0.3. 1 740 calculs
tirés au hasard donnent le même résultat que Python (`feron/tests/grands.txt`). Douze attentes
d'essais plus anciens disaient « trop grand » au-delà de 64 bits : elles suivent la nouvelle règle.

**Étape 7, exacts** **[exécuté]** : `diviser` sans import, paramètre `exact` contrôlé. La comparaison
`exact("0.1") == 0.1` garde sa réponse, `faux`, documentée et testée depuis la 0.5 ; `feron verifier`
avertit du piège.

**Étape 8, grammaire** : réglés, `avec (f()):` (la documentation avait tort), `hérite de A, B` (une seule
base est voulue ; la documentation est corrigée), `exiger` (le message propose `exige`),
`list: liste = []` (accepté) et l'avertissement de D10. Tranché le 27 décembre 2026, voir
[Compatibilité](COMPATIBILITE.md) :

- `d[objet]` : un objet dont la classe définit `__égal__`, fiches comprises, n'est plus une clé, c'est une
  erreur ; les autres objets le restent, chacun pour soi ;
- `renvoyer`, `rattraper`, `enfin`, `exige` et `garantit` sont stables ;
- `fiche` reste expérimentale, hors du gel, comme `modifie` et les mots des objets : ce qu'admet son
  corps pourra donc encore changer.

**Écarts avec la partie 7**, à relire :

- l'explication dit « la 1re fois » au lieu de « 1er tour », car l'instruction peut être répétée sans
  boucle ;
- elle va jusqu'à 40 lignes au lieu de 25 : dix parts et leurs origines n'y tenaient pas.

**Programmes publiés** : leurs résultats sont inchangés. Seule l'explication de `vivant` est plus longue,
dans les versions 0.4, 0.5 et 0.6. La sortie d'origine reste dans `.attendu` ; la nouvelle est dans
`.explication`, et l'essai vérifie que les autres lignes sont identiques.

**Étape 9, non-régression** **[exécuté]** : 343 essais Rust ; applications et bibliothèques officielles ;
débogueur ; extension VS Code ; version navigateur identique à la commande sur 22 programmes ; exemples du
site, dont un seul diffère, un tirage au hasard sans graine fixée. `annulation.fe` donne avec le vrai
Python le résultat fixé avant le code.

**Non essayé** : les programmes qui demandent numpy, pandas, matplotlib, scikit-learn, TensorFlow, flask ou
requests, absents de l'ordinateur ; Linux et macOS ; HTTPS, car MinGW manque.

**Étape 10, performance** **[exécuté]** : temps par rapport à la 0.6.0 installée, meilleur de cinq essais,
sur un seul ordinateur : boucle 0,92 ; appels 0,85 ; objets 0,94 ; exacts 1,10 ; `toujours` enchaînés
0,98 ; `tout ou rien` sur une liste de 2 000 éléments 0,81 ; boucle suivie par `pourquoi` 1,27. Les deux
commandes ne viennent pas de la même fabrication : un écart de 10 % ne prouve rien. Le surcoût de
`pourquoi` vient sans doute des dix parts gardées **[lu]**. Rien ne justifie d'optimiser pour l'instant.
