# Grammaire de Feron

Cette page décrit ce que Feron 0.5 accepte. La grammaire formelle est dans
[grammaire.ebnf](grammaire.ebnf). La dernière partie liste les différences avec Python.

## Écriture d'un programme

- Un fichier porte l'extension `.fe` et s'écrit en UTF-8. L'ancienne extension, `.feron`, est toujours lue.
- Un bloc commence par `:` et continue à la ligne suivante, en retrait. Le retrait se
  fait avec des espaces ; une tabulation est une erreur.
- Une instruction occupe une ligne. Elle ne peut continuer sur la suivante qu'entre
  parenthèses, crochets ou accolades, ou dans un texte entre triples guillemets.
- `#` commence un commentaire.
- `rien` est une valeur, celle de `None`. Seule sur sa ligne, elle n'a aucun effet : elle sert
  donc aussi de bloc vide.

### Mots-clés

`si`, `sinon si`, `sinon`, `pour`, `dans`, `tant que`, `arrêter`, `continuer`,
`fonction`, `retourner`, `importer`, `comme`, `depuis`, `essayer`, `sauf`, `vrai`,
`faux`, `rien`, `et`, `ou`, `non`.

`classe`, `avec`, `supprimer`, `asynchrone`, `attendre`, `finalement`, `parent`, `toujours`,
`pourquoi` et `tout ou rien` n'ont
un sens particulier qu'à leur place : `avec = 1` reste permis. Pour cette raison,
`supprimer` et `attendre` doivent être suivis d'un nom. `avec f():` et `avec (f()):` sont acceptés.

Mots arrivés avec la 0.5. `renvoyer`, `rattraper` et `enfin` sont stables, comme `exige` et
`garantit`. Restent expérimentaux : `chaque`, `pas dans`,
`est`, `n'est pas`, `est un`, `est une`, `constante`, `modifie`, `interface`, `hérite de`, `respecte`,
`attribut`, `constructeur`, `propriété`, `énumération`, `selon`, `cas`, `à défaut`, et les qualités comme `privé` ou `abstraite`. Eux aussi restent
des noms ailleurs qu'à leur place. Liste et choix : [Vocabulaire](../../docs/VOCABULAIRE.md).

Après un point, un mot-clé est un nom comme un autre : `regle.si`.

## Instructions

| Instruction | Écriture |
| --- | --- |
| Affecter | `x = 1`, `a, b = b, a`, `a, (b, c) = 1, (2, 3)`, `soi.x = 1`, `l[0] = 1`, `l[1:3] = [9]` |
| Affecter le reste | `a, *reste = l`, `premier, *_, dernier = l`, `pour nom, *notes dans lignes:` ; une seule étoile, qui reçoit une liste, vide au besoin (expérimental) |
| Modifier | `x += 1`, et de même `-=` `*=` `/=` `//=` `%=` `**=` `@=` `&=` `\|=` `^=` `<<=` `>>=` |
| Indiquer un type | `âge: entier = 30` ; le type n'est pas vérifié |
| Supprimer | `supprimer x`, `supprimer d["a"], l[0], soi.x`, `supprimer l[1:3]` |
| Choisir | `si …:`, `sinon si …:`, `sinon:` |
| Choisir d'après une valeur | `selon statut:`, puis `cas "a", "b":`, `cas un Cercle:`, `sinon:` |
| Répéter | `tant que …:`, `pour x dans …:`, `pour i, x dans énumérer(l):`, avec `arrêter` et `continuer` |
| Définir | `fonction nom(…):`, `retourner …`, `classe Nom(Base):` |
| Décorer | `@décorateur` sur la ligne au-dessus d'une fonction ou d'une classe |
| Rattraper | `essayer:`, `sauf ErreurCalcul:`, `sauf (A, B) comme e:`, `sauf:`, `finalement:` ; ou `rattraper` et `enfin` |
| Ouvrir puis fermer | `avec ressource() comme r:`, `avec a() comme x, b() comme y:` |
| Garder à jour | `toujours total = prix * quantité` |
| Annuler si ça échoue | `tout ou rien:`, suivi au besoin de `sauf` et `finalement` |
| Expliquer | `pourquoi total`, `pourquoi compte.solde`, `pourquoi stock["cahier"]`, `pourquoi net comme raison` |
| Expliquer autrement | `pourquoi net en clair`, `pourquoi net en données comme trace` (expérimental) |
| Justifier | `prime = 50 parce que "rendement"`, `toujours net = brut - taxe parce que {"règle": "article 3"}` (expérimental) |
| Fixer | `constante TVA = 0.2` : le nom ne reçoit pas d'autre valeur |
| Changer une variable du dehors | `modifie total`, `modifie a, b` : au début d'une fonction ; ensuite `total = …` change la variable du programme ou de la fonction qui entoure |
| Importer | `importer outils`, `importer outils.texte comme t`, `depuis outils importer (a, b comme c)`, `importer a, b comme c depuis outils` |

### `toujours`

`toujours total = prix * quantité` lie un nom à une formule. La formule est calculée à la lecture :
elle est donc juste même après `liste.ajouter(…)` ou `compte.solde = …`. Son résultat est gardé tant que
rien de ce qu'elle lit ne change.

- Le nom ne reçoit pas d'autre valeur : `total = 3` est une erreur. Une nouvelle ligne `toujours total = …`
  change la formule, `supprimer total` libère le nom. Une fonction, une classe, un import ou un
  `sauf … comme` du même nom est aussi une erreur. `feron verifier` signale ces erreurs sans exécuter.
- `feron verifier` avertit quand une formule modifie visiblement quelque chose.
- Une erreur dans la formule apparaît à la lecture, pas à la définition.
- Une formule qui lit l'heure, le hasard, un fichier ou un objet Python, ou qui modifie quelque chose, est
  refaite à chaque lecture.
- Une formule qui dépend d'elle-même est une erreur, qui montre le cycle.
- Dans une classe, `toujours aire = soi.l * soi.h` donne une propriété à chaque objet.
- `depuis boutique importer total` importe la formule : elle reste liée aux variables du module.

### `tout ou rien`

Si une erreur sort du bloc, les variables, listes, dictionnaires, objets et classes redeviennent ce
qu'ils étaient à l'entrée, même modifiés dans une fonction appelée. Un `sauf` du même bloc s'exécute
après ce retour. Sans `sauf`, l'erreur continue son chemin. `retourner`, `arrêter` et `continuer` sont des
sorties normales : ils gardent les changements.

- Ce qui a quitté la mémoire ne revient pas : texte affiché, fichier écrit, requête envoyée.
- Les listes, dictionnaires et objets de classes Feron partagés avec Python sont remis aussi, même
  modifiés par une fonction Python : ils sont copiés avant l'appel. Pour un autre objet Python (tableau NumPy, DataFrame…), une modification directe comme
  `t[0] = 1` est refusée dans le bloc, mais l'effet d'une méthode comme `t.sort()` n'est pas annulé ;
  `feron verifier` avertit de cet appel.
- `attendre` est refusé dans le bloc.
- Écrire ou ajouter un élément ne note que de quoi le défaire. Une collection est copiée avant une
  modification plus large : le coût dépend alors de sa taille.
- Un bloc dans un autre s'annule seul ; ce qu'il a réussi n'est définitif qu'à la fin du bloc extérieur.
- Une base de données suit le bloc, avec la bibliothèque `base` : voir [les trois instructions](../../docs/PILIERS.md).

### `pourquoi`

`pourquoi x` affiche la valeur de `x`, l'instruction qui la lui a donnée, les valeurs que cette instruction
a lues, les conditions qui y ont mené, et ainsi de suite. L'explication vient de ce qui s'est vraiment passé
pendant l'exécution. Une instruction répétée, comme `total += x`, compte pour une seule étape.

- Avec `pourquoi`, toute l'exécution est suivie : une longue boucle prend environ dix fois plus de temps.
  Retirez-le une fois la réponse trouvée. La console suit toujours.
- L'explication montre au plus 6 niveaux et 40 lignes, et les 5 dernières modifications d'une collection.
  Ce qui manque est annoncé : « suite non montrée ».
- Une somme faite en boucle montre ses 10 dernières parts, puis « et 12 autres avant ».
- `pourquoi longueur(l)` répond sur l'expression écrite. Ce que l'expression modifie en mémoire est
  aussitôt annulé ; un texte affiché ou un fichier écrit reste.
- `pourquoi net comme raison` n'affiche rien : l'explication est rangée, en texte, dans `raison`.
- `pourquoi net en clair` montre la composition du résultat et ses justifications, puis ce qui n'en a pas.
- `pourquoi net en données` donne la même histoire en JSON, ou dans un dictionnaire avec `comme trace`.
- `parce que` est suivi d'un texte, ou d'un dictionnaire dont les clés sont `motif`, `règle`, `source`,
  `référence`, `auteur`, `date`, `début`, `fin`, `nom`, `unité` ou `secret`.
- `{"secret": vrai}` masque la valeur dans toutes les réponses.
- Ce qui se passe à l'intérieur d'une bibliothèque Python n'est pas suivi.
- Un `retourner` ou un `arrêter` anticipé n'apparaît pas parmi les conditions de ce qui suit.

### `selon` et `cas`

`selon valeur:` lit la valeur une seule fois et exécute le premier `cas` qui lui est égal. Un cas ne
continue jamais dans le suivant.

- Un cas a une ou plusieurs valeurs, séparées par des virgules : `cas 1, 2:`. `cas un Cercle:` demande la classe, comme `est un`.
- `cas x:` compare à la valeur de `x` ; il ne crée pas de variable.
- Sans `sinon`, une valeur qu'aucun cas n'attend est une `ErreurValeur`.
- `feron verifier` avertit d'un membre d'énumération oublié et d'un cas écrit deux fois.

### Erreurs

Un `essayer` a au moins un `sauf` ou un `finalement`. Le `sauf` sans classe vient en dernier.

### `exige` et `garantit`

`exige condition, "message"` arrête la fonction si la condition est fausse.
`garantit condition` s'écrit directement dans le corps d'une fonction et se vérifie
quand elle renvoie sa valeur, que `résultat` désigne. L'erreur, de classe
`ErreurContrat`, montre la valeur des noms de la condition. Une garantie n'est pas
vérifiée si la fonction échoue.

Ces mots restent des noms ordinaires : ils n'ont ce sens que devant un nom, un
nombre, un texte ou `non`, en début d'instruction. `exige (a > b)` est donc un
appel de fonction ; écrivez `exige a > b`. `FERON_CONTRATS=0` ignore tous les
contrats.

## Priorité des opérateurs

De la plus faible à la plus forte. Sur une même ligne, le calcul va de gauche à droite.

| Rang | Opérateurs | Remarque |
| --- | --- | --- |
| 1 | `a si c sinon b`, `fonction(x): …` | `sinon` peut contenir un autre choix |
| 2 | `ou` | renvoie l'une des deux valeurs |
| 3 | `et` | renvoie l'une des deux valeurs |
| 4 | `non` | |
| 5 | `==` `!=` `<` `<=` `>` `>=` `dans` `pas dans` `est` `n'est pas` `est un` `n'est pas un` | s'enchaînent : `0 <= x < 10` |
| 6 | `x à défaut y` | la droite remplace `rien`, et seulement `rien` ; elle n'est calculée que dans ce cas |
| 7 | `\|` | bits, ou booléens |
| 8 | `^` | bits, ou booléens |
| 9 | `&` | bits, ou booléens |
| 10 | `<<` `>>` | |
| 11 | `+` `-` | |
| 12 | `*` `/` `//` `%` `@` | |
| 13 | `+x` `-x` `~x` | |
| 14 | `**` | de droite à gauche ; `-2 ** 2` vaut `-4`, `2 ** -1` vaut `0.5` |
| 15 | `f(…)` `x.nom` `x[…]` | |

`@` appelle les méthodes `__matmul__` et `__rmatmul__` d'un objet. Aucune valeur de Feron ne
le définit.

## Fonctions

```
fonction f(a, b=2, *reste, c, d=4, **options):
```

- `a` est obligatoire, `b` a une valeur par défaut. Une valeur qui construit quelque chose, liste,
  dictionnaire ou appel, est refaite à chaque appel qui ne la donne pas. Les noms qu'elle lit gardent
  leur valeur de la définition : `b=i` comme `b=[i]`.
- `*reste` reçoit dans un tuple les valeurs en trop. Ce qui suit se donne par son nom.
- `*` seule oblige à nommer la suite : `fonction f(a, *, précis):`.
- `**options` reçoit dans un dictionnaire les valeurs nommées en trop.
- `a: entier` et `-> texte` sont des indications : elles ne sont pas vérifiées sans `--types`. Une seule
  exception : un paramètre annoncé `exact` refuse un `décimal`, déjà approché.

À l'appel : `f(1, c=3)`, `f(*liste, **dictionnaire)`. Les valeurs sans nom viennent avant les
valeurs nommées. Un mot-clé peut servir de nom : `f(si=1)`.

`fonction(x): x * 2` est une fonction anonyme. Elle contient une seule expression. Elle ne peut
pas commencer une ligne : donnez-lui un nom, ou placez-la entre parenthèses.

Une fonction lit les variables qui l'entourent, mais ne peut pas les remplacer.

## Classes

Les attributs déclarés, la visibilité, les interfaces et les classes abstraites sont décrits dans
[Classes et objets](../../docs/OBJETS.md). Cette partie rappelle la forme d'origine, toujours valable.

```
classe Chien(Animal):
    fonction __créer__(soi, nom):
        parent().__créer__(nom)
```

- Une classe a un seul constructeur. Donnez-lui des valeurs par défaut plutôt que d'en écrire deux.
- Le premier paramètre d'une méthode reçoit l'objet ; `soi` est l'usage, pas une obligation.
- Une classe peut avoir plusieurs bases. L'ordre de recherche est celui de Python.
- `parent()` donne accès aux méthodes et aux attributs des bases. Il s'écrit toujours sans valeur.
- `fiche Nom:` (prototype) décrit des données et leurs règles : voir [Langue](../../docs/LANGUE.md).
- `énumération Nom:` décrit une liste fermée de valeurs, une par ligne : `brouillon`, ou `payée = "P"`. Chaque membre a un `nom` et une `valeur` ; sans `=`, la valeur est le nom.
- `Statut.trouver(valeur)` rend le membre qui a cette valeur ; `pour s dans Statut` les parcourt dans l'ordre. Une énumération ne change pas, ne s'appelle pas et n'a pas d'héritière.
- `@propriété` : la méthode se lit comme un attribut. Elle ne peut pas être affectée ; pour cela, écrivez `propriété modifiée`.
- `@statique` : la méthode ne reçoit pas l'objet. `@de_classe` : elle reçoit la classe.

### Méthodes spéciales

| Nom en Feron | Nom Python | Sert à |
| --- | --- | --- |
| `__créer__` | `__init__` | `Classe(…)` |
| `__texte__` | `__str__` | `afficher(x)`, `texte(x)` |
| `__représentation__` | `__repr__` | affichage dans une liste ou dans la console |
| `__longueur__` | `__len__` | `longueur(x)` ; un objet de longueur 0 est faux |
| `__booléen__` | `__bool__` | `si x`, `booléen(x)` |
| `__appeler__` | `__call__` | `x(…)` |
| `__parcourir__` | `__iter__` | `pour … dans x` ; renvoie une collection |
| `__contient__` | `__contains__` | `… dans x` |
| `__élément__` | `__getitem__` | `x[i]` |
| `__changer_élément__` | `__setitem__` | `x[i] = v` |
| `__retirer_élément__` | `__delitem__` | `supprimer x[i]` |
| `__entrer__` | `__enter__` | entrée du bloc `avec` |
| `__sortir__` | `__exit__` | sortie du bloc `avec` ; `vrai` absorbe l'erreur |
| `__égal__` | `__eq__` | `==` et `!=` |
| `__inférieur__` | `__lt__` | `<`, `>`, `trier`, `minimum`, `maximum` |
| `__supérieur__` | `__gt__` | `>` et `<`, si l'autre objet ne répond pas |
| `__inférieur_égal__`, `__supérieur_égal__` | `__le__`, `__ge__` | `<=`, `>=` |
| `__plus__`, `__moins__` | `__add__`, `__sub__` | `+`, `-` |
| `__fois__`, `__divisé__` | `__mul__`, `__truediv__` | `*`, `/` |
| `__divisé_entier__`, `__reste__` | `__floordiv__`, `__mod__` | `//`, `%` |
| `__puissance__` | `__pow__` | `**` |
| `__opposé__` | `__neg__` | `-x` |

Les autres opérateurs utilisent le nom Python : `__and__`, `__radd__`, etc. Les noms Python marchent aussi pour tous les autres.

`__sortir__(soi, genre, valeur, trace)` reçoit trois fois `rien` si tout s'est bien passé. Sinon
`genre` est un texte comme `"Erreur de calcul"`, `valeur` est l'erreur et `trace` vaut `rien`.

## Erreurs

`échouer("message")` ou `échouer(MonErreur(…))` signale une erreur. `échouer()` sans valeur, pendant
un bloc `sauf`, relance l'erreur en cours.

`Erreur` accepte toutes les erreurs. Les classes plus précises sont `ErreurType`, `ErreurNom`,
`ErreurCalcul`, `ErreurAccès`, `ErreurAttribut`, `ErreurImport`, `ErreurFichier`, `ErreurValeur` et
`ErreurLimite`, `ErreurPython` pour une erreur venue de Python et `ErreurLangage` pour celle d'un autre langage. Une classe du programme peut s'appuyer sur chacune d'elles.

Avec `sauf … comme e`, `e` est l'objet donné à `échouer`. Pour une erreur signalée par Feron
lui-même, comme une division par zéro, `e` est un objet de la classe correspondante, ici
`ErreurCalcul`, qui s'affiche comme son message.

Le bloc `finalement` s'exécute dans tous les cas, même après `retourner`, `arrêter` ou `quitter()`.
`quitter()` n'est jamais retenu par `sauf`.

## Collections et textes

- **Tranches** : `x[début:fin:pas]` sur une liste, un tuple, un texte ou un intervalle. Chaque partie
  est facultative, un nombre négatif compte depuis la fin, une borne trop grande est ramenée au bord.
  On peut remplacer ou supprimer une tranche de liste, sans pas.
- **Compréhensions** : `[x * 2 pour x dans l si x > 0]`, `{clé: v pour clé, v dans paires}`. Plusieurs
  `pour` et `si` se suivent. Les variables n'existent qu'à l'intérieur.
- **Étaler** : `[*a, 0, *b]`, `(*a, 1)` et `{**d, "clé": 1}` recopient une collection dans une autre. Pour
  une clé répétée, la dernière valeur l'emporte (expérimental).
- **Textes** : `"…"` ou `'…'`, et `"""…"""` sur plusieurs lignes. Échappements : `\n`, `\t`, `\r`, `\\`,
  `\"`, `\'`, `\u{e9}`. Avec le préfixe `r`, `\` est un caractère ordinaire.
- **Textes formatés** : `f"{nom} : {prix:>10,.2f}"`. Pour une accolade, doublez-la : `{{`.

Le format suit cet ordre, chaque partie étant facultative :

| Partie | Exemple | Résultat |
| --- | --- | --- |
| remplissage et alignement `<` `>` `^` `=` | `f"{'ab':*^6}"` | `**ab**` |
| signe `+` `-` ou espace | `f"{5:+}"` | `+5` |
| `0` pour compléter par des zéros | `f"{42:06}"` | `000042` |
| largeur | `f"{42:6}"` | `    42` |
| milliers `,` ou `_` | `f"{1234567:,}"` | `1,234,567` |
| précision | `f"{3.14159:.2f}"` | `3.14` |
| type `d` `f` `e` `%` `x` `X` `b` `o` `s` | `f"{0.256:.1%}"` | `25.6%` |

## Modules

`importer outils` lit `outils.fe` dans le dossier du programme. Un dossier est aussi un module :
`importer outils.texte` lit `outils/texte.fe`. S'il contient `__init__.fe`, ce fichier est
exécuté d'abord. Un module n'est exécuté qu'une fois, sauf si son exécution a échoué.

Si deux modules s'importent l'un l'autre, le second voit le premier tel qu'il est à ce moment-là :
importez le module entier plutôt que ses noms.

Ordre de recherche : le dossier du programme, `paquets/` à côté du `paquets.txt` le plus proche, les
modules fournis, puis Python. Un fichier `dates.py` à côté du programme passe avant le module fourni
`dates`.

Modules fournis, sans Python : `fichiers`, `données` (JSON et CSV), `dates`, `hasard`, `maths`,
`chemins`, `textes` (accents, tri), `ensembles`, `attentes` (tests), `programme` (arguments, environnement, sortie d'erreur, mémoire), `motifs` (expressions régulières), `métier` ([nombres exacts, montants, lots](../../docs/METIER.md), expérimental), `cobol` ([fichiers COBOL](../../docs/METIER.md#module-cobol), en développement), `transactions` et `explications` ([les trois instructions](../../docs/PILIERS.md), expérimental), `parallèle` (plusieurs cœurs, expérimental), `réseau` (HTTP et HTTPS, expérimental) et `écran` ([interfaces graphiques](../../docs/ECRAN.md), expérimental). Dans le
navigateur, `fichiers` et `réseau` signalent une erreur.

`fichiers.lire` attend un texte en UTF-8. Pour tout autre fichier, `fichiers.lire_octets(chemin)` donne
une liste d'entiers de 0 à 255 ; une position et un nombre d'octets, facultatifs, en choisissent un
morceau. `fichiers.écrire_octets` remplace le contenu, `fichiers.ajouter_octets` écrit à la suite ; si un
élément ne convient pas, le fichier reste intact. Un octet occupe 16 octets en mémoire : lisez un gros
fichier par morceaux.

### Fuseaux horaires

```feron
importer dates

réunion = dates.depuis_fuseau(dates.Moment(2026, 12, 24, 15), "Africa/Douala")
pour chaque ville dans ["Africa/Douala", "Europe/Paris", "Asia/Tokyo"]:
    afficher(ville, dates.vers_fuseau(réunion, ville))
```

Un `Moment` ne porte pas de fuseau : gardez vos moments à l'heure universelle, et traduisez-les pour les
montrer. `depuis_fuseau(local, fuseau)` donne le moment universel d'une heure locale, `vers_fuseau(universel,
fuseau)` fait l'inverse, `décalage(fuseau, universel)` donne l'écart et `maintenant_dans(fuseau)` l'heure
qu'il est. Un fuseau s'écrit avec son nom international.

- Quand on recule les montres, la même heure passe deux fois : `depuis_fuseau` choisit la première, ou la
  seconde avec `seconde_fois=vrai`. Quand on les avance, une heure n'existe pas : `ErreurValeur`.
- Les règles viennent du système : Windows 10 ou 11, Linux ou macOS à jour. Un fuseau que l'ordinateur ne
  connaît pas donne `ErreurValeur`. Dans le navigateur, les fuseaux ne sont pas disponibles.

### Plusieurs calculs à la fois

```feron
depuis parallèle importer appliquer, ensemble

fonction compter(nom):
    retourner longueur(nom)

afficher(appliquer(compter, ["Ana", "Léo", "Inès"]))
afficher(ensemble(fonction(): 6 * 7, fonction(): "prêt"))
```

`appliquer(fonction, collection)` calcule un résultat par élément, sur les cœurs de l'ordinateur, et
les rend dans l'ordre. `ensemble(...)` exécute plusieurs fonctions sans paramètre. `cœurs=2` limite le
nombre de calculs menés de front ; `nombre_de_cœurs()` dit combien l'ordinateur en a.

- **Une tâche travaille sur des copies.** Elle lit les variables du programme, mais ce qu'elle modifie
  disparaît avec elle : seul ce qu'elle renvoie revient. Deux tâches ne peuvent pas s'abîmer leurs données.
- **Le résultat ne dépend pas du nombre de cœurs.** Les affichages sortent dans l'ordre des éléments,
  `hasard` donne les mêmes tirages après la même `graine`, et si plusieurs tâches échouent, l'erreur est
  celle du premier élément fautif. Les autres tâches s'arrêtent.
- Une tâche reçoit et renvoie des nombres, des textes, des collections et des objets. Elle ne peut pas
  renvoyer une fonction ou une classe créée pendant la tâche, ni employer une bibliothèque Python.
- Les fichiers écrits par une tâche sont bien écrits : donnez-leur des noms différents.

Copier a un prix. Le gain vient quand chaque tâche calcule longtemps, pas quand il y en a beaucoup.

Avec `--enregistrer`, `--rejouer` et dans le navigateur, les tâches passent l'une après l'autre.

### Réseau

```
importer réseau

villes = réseau.obtenir("https://api.exemple.org/villes", {"pays": "TG"}).vérifier().json()
réseau.envoyer("https://api.exemple.org/villes", {"nom": "Lomé"}).vérifier()
réseau.télécharger("https://exemple.org/carte.png", "carte.png")
```

`demander(méthode, adresse, …)` donne tous les réglages : `paramètres`, `json` ou `corps`, `entêtes`,
`délai`, `maximum`, `redirections`. Une réponse a `code`, `réussie`, `adresse`, `entêtes` (noms en
minuscules), `texte()`, `json()` et `vérifier()`, qui signale une erreur si le code est un refus.

- Une machine absente, un délai dépassé ou un certificat refusé donne `ErreurRéseau`, qui est aussi une
  `ErreurFichier`. Un refus du serveur donne `ErreurRéponse`, après `vérifier()` seulement.
- `délai` borne chaque étape, pas l'échange entier : un gros fichier a le temps d'arriver s'il avance.
- Une réponse en mémoire a 16 millions d'octets au plus. `télécharger` garde tout genre de fichier, et ne
  remplace l'ancien qu'une fois tout reçu.
- Une redirection de `https` vers `http` est refusée. Un mot de passe ou un cookie placé dans les entêtes
  ne suit pas une redirection vers un autre serveur.
- Une demande `POST` n'est jamais envoyée deux fois.

`servir(fonction, port=8000)` répond aux demandes de cet ordinateur. Plusieurs clients sont reçus à la fois :
un client lent ne fait pas attendre les autres. La fonction, elle, s'exécute pour une demande à la fois ; un
long calcul retarde donc les suivantes. Elle reçoit
une demande (`méthode`, `chemin`, `paramètres`, `entêtes`, `contenu`, `json()`) et renvoie un texte, une
valeur écrite en JSON, une `page(html)` ou un `Envoi(contenu, code, genre, entêtes)`. Il convient à un outil
ou à un essai, pas à un site public : il ne sert pas en HTTPS.

`--isolé` refuse le réseau. `--enregistrer` ne garde pas les réponses : un programme rejoué redemande.

### Motifs

`motifs.chercher(motif, texte)` donne le premier passage ou `rien`, `tous` les donne tous, `correspondre`
veut le texte entier ; `remplacer`, `séparer` et `échapper` complètent. Un passage a `texte`, `début`,
`fin`, `groupes` et `noms`. Écrivez le motif dans un texte brut : `r"\d+"`.

| Écriture | Sens |
| --- | --- |
| `.` `[a-z]` `[^a-z]` | un caractère, sauf la fin de ligne ; un de la liste ; un autre |
| `\d` `\w` `\s` | chiffre de 0 à 9 ; lettre, accents compris, chiffre ou `_` ; blanc. En majuscule : le contraire |
| `*` `+` `?` `{2,5}` | répétition, la plus longue ; suivie de `?`, la plus courte |
| `^` `$` `\b` `\B` | début, fin, bord de mot, ailleurs qu'à un bord |
| `a\|b` `(…)` `(?:…)` `(?<nom>…)` | choix, groupe, groupe non retenu, groupe nommé |
| `(?i)` `(?m)` `(?s)` au début | sans la casse ; `^` et `$` à chaque ligne ; `.` accepte la fin de ligne |

Une recherche prend un temps proportionnel au texte : pas de motif piège, mais pas non plus de renvoi (`\1`)
ni de regard alentour. `$` ne vaut qu'à la toute fin, sans tolérer un retour à la ligne comme Python. Quand un
morceau répété peut être vide, `(a*)*`, le découpage peut différer d'autres langages.

Un paquet est un dossier avec `paquet.txt` (`nom`, `version`, `description`, et `dépend = nom adresse`
autant de fois qu'il faut) et des fichiers `.fe`. `feron paquet ajouter` le copie sans rien exécuter.

## Fonctions asynchrones

La grammaire accepte `asynchrone fonction` et `attendre x`. Leur exécution demande Python : sans lui,
Feron signale une erreur. La console du site ne peut pas importer de bibliothèque Python.

## Différences avec Python

### Ce qui se comporte autrement

| Sujet | Feron | Python |
| --- | --- | --- |
| Entiers | jusqu'à environ 301 000 chiffres ; au-delà, une erreur claire | sans limite |
| Décimaux | jamais d'infini ni de NaN : le calcul signale une erreur | peut produire `inf` |
| Booléens | `vrai + 1` est une erreur, `vrai == 1` est faux, `~vrai` est `faux` | `True` vaut 1 |
| Clés | `1` et `1.0` sont la même clé, `vrai` en est une autre | les trois sont égales |
| `arrondir(2.5)` | 3 : la moitié s'éloigne de zéro | 2 |
| `position` | `rien` si la valeur est absente | `index` lève une erreur |
| `sauf … comme e` | `e` existe encore après le bloc | `e` est effacé ensuite |
| `(x pour x dans l)` | une liste | un générateur |
| `énumérer`, `associer` | des listes | des itérateurs |
| `__parcourir__` | renvoie une collection ; ne suffit pas pour `x dans objet` | renvoie un itérateur |
| Objets dans un dictionnaire | permis comme clés, sauf si leur classe définit `__égal__` | interdits si `__eq__` est défini sans `__hash__` |

### Ce qui s'écrit autrement

| Python | Feron |
| --- | --- |
| `x not in l` | `x pas dans l` |
| `None`, `x is None` | `rien`, `x est rien` |
| `isinstance(x, T)` | `x est un T` |
| `raise Exception("…")` | `échouer("…")` |
| `lambda x: x + 1` | `fonction(x): x + 1` |
| `pass` | `rien`, seul sur sa ligne |
| `"a" "b"` | `"a" + "b"` |
| `"\x41"`, `"\u0041"` | `"\u{41}"` |
| `0x1f`, `0b101` | `31`, `5` |

### Ce qui n'existe pas

- `yield` et les générateurs, ainsi que `__next__`.
- `global` et `nonlocal`. Pour changer une variable du dehors, écrivez `modifie` ; un objet convient souvent mieux.
- `assert`, `match` (voir `selon`), `:=`, et `else` après une boucle ou un `essayer`.
- L'écriture `{1, 2}` d'un ensemble : le module `ensembles` donne `en_ensemble([1, 2])`.
- `a = b = 1` : une affectation par ligne.
- Plusieurs instructions sur une ligne : ni `;`, ni `si x: y`.
- La barre oblique inverse en fin de ligne, sauf entre triples guillemets.
- L'indication de type sur un attribut : `soi.x: entier = 1`.
- `depuis m importer *` et les imports relatifs.
- Dans un texte formaté : `{x!r}`, `{x=}`, un format calculé `{x:{largeur}}`, et le même guillemet que
  celui du texte. Écrivez `f"{d['a']}"`.
- Une tranche avec un pas ne se remplace pas et ne se supprime pas.

## Limites de sécurité

- 200 niveaux d'imbrication et 1000 opérations enchaînées par expression.
- 100 blocs imbriqués.
- 16 Mio pour un texte, 10 millions d'éléments pour une collection.
- Une réserve de place pour les appels imbriqués : plus de 10 000 appels d'une fonction simple.
- Dans le navigateur : moins d'appels imbriqués, 20 millions d'étapes et 512 Kio d'affichage.

Au-delà, l'interpréteur signale une erreur au lieu d'épuiser la pile ou la mémoire.

`feron --mémoire 256 programme.fe` arrête un programme qui emploie plus de 256 Mio. Le module
`programme` donne `libérer()`, qui rend tout de suite la mémoire des valeurs inaccessibles.

Les valeurs sont libérées dès que plus rien ne les désigne. Celles qui se désignent entre elles,
comme un parent et son enfant, le sont un peu plus tard, par un ramasseur. Limite connue : un cercle
qui passe par un objet Python garde sa mémoire jusqu'à la fin du programme.
