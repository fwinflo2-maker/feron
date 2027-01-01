# Écrire du Feron quand on connaît Python

Feron se lit comme Python : mêmes indentations de quatre espaces, mêmes
deux-points, mêmes listes, dictionnaires, tranches et textes `f"…"`. Les mots
sont en français. Un fichier finit par `.fe`.

## Mots

| Python | Feron |
| --- | --- |
| `if` / `elif` / `else` | `si` / `sinon si` / `sinon` |
| `for x in xs` / `while c` | `pour x dans xs` / `tant que c` |
| `break` / `continue` / `pass` | `arrêter` / `continuer` / `rien` |
| `def f(x):` / `return x` | `fonction f(x):` / `renvoyer x` |
| `lambda x: x + 1` | `fonction(x): x + 1` |
| `class A(B):` / `self` / `super()` | `classe A(B):` / `soi` / `parent()` |
| `try` / `except E as e` / `finally` | `essayer` / `rattraper E comme e` / `enfin` |
| `raise ValueError("…")` / `raise` | `échouer(ErreurValeur("…"))` / `échouer()` |
| `import m` / `from m import a as b` | `importer m` / `depuis m importer a comme b` |
| `and` `or` `not` `in` `not in` | `et` `ou` `non` `dans` `pas dans` |
| `is None` / `is not None` | `est rien` / `n'est pas rien` |
| `True` `False` `None` | `vrai` `faux` `rien` |
| `global x` / `nonlocal x` | `modifie x`, au début de la fonction |
| `assert c, "…"` / `del x` / `with` | `exige c, "…"` / `supprimer x` / `avec` |
| `match` / `case 1 \| 2` / `case _` | `selon` / `cas 1, 2` / `sinon` |

## Fonctions et méthodes

`print` afficher (`sep` séparateur, `end` fin), `input` demander, `len` longueur,
`range` intervalle, `int` entier, `float` décimal, `str` texte, `bool` booléen,
`list` liste, `dict` dictionnaire, `sorted` trier (`key` clé, `reverse` inverse),
`enumerate` énumérer, `zip` associer, `min` minimum, `max` maximum, `sum` somme,
`abs` absolu, `round` arrondir, `isinstance` est_un, `exit` quitter.

- Listes : `ajouter`, `insérer`, `retirer(rang)`, `position`, `compter`,
  `inverser`, `trier`, `copier`.
- Dictionnaires : `clés`, `valeurs`, `éléments`, `obtenir`, `retirer(clé)`.
- Textes : `majuscules`, `minuscules`, `nettoyer` (strip), `séparer` (split),
  `joindre`, `remplacer`, `commence_par`, `finit_par`, `position`, `compter`.
- Erreurs : `ErreurValeur`, `ErreurType`, `ErreurAccès` (clé ou rang absent),
  `ErreurCalcul`, `ErreurFichier`, `ErreurNom`, et `Erreur` pour toutes.

```feron
fonction moyenne(notes: liste[décimal]) -> décimal:
    si non notes:
        échouer(ErreurValeur("aucune note"))
    renvoyer somme(notes) / longueur(notes)

classe Élève:
    fonction __init__(soi, nom, notes):
        soi.nom = nom
        soi.notes = notes

élèves = [Élève("Awa", [14, 16]), Élève("Léo", [9, 11])]
pour rang, é dans énumérer(trier(élèves, clé=fonction(é): -moyenne(é.notes)), 1):
    afficher(f"{rang}. {é.nom} : {moyenne(é.notes):.1f}")
```

## Ce qui change de sens

- `liste.retirer(x)` retire le rang `x`, comme `pop`, et non la valeur `x`.
- `position` rend `rien` si la valeur est absente : ni -1, ni une erreur.
- `arrondir(2.5)` donne 3.
- `type(x)` rend un texte : `"entier"`, `"texte"`, ou le nom de la classe.
- `vrai` n'est pas 1 : un booléen ne s'additionne pas.
- Une valeur par défaut, même `[]`, est refaite à chaque appel.
- Une méthode se nomme toujours avec ses parenthèses : `clé=fonction(c): d.obtenir(c)`.

## Ce qui n'existe pas

`a = b = 1`, `:=`, `;`, un bloc sur la ligne de ses deux-points, `yield`, `else`
après une boucle, `"…" % x`, `{x!r}`, `0xFF`, deux parents pour une classe,
`any` et `all` sans import. Deux textes ne se collent pas seuls : il faut `+`.

## Modules fournis, sans rien installer

`maths` (racine, sinus, plancher, plafond, pi), `hasard` (nombre, fraction,
choisir, mélanger, tirer), `dates`, `fichiers` (lire, écrire, lignes, existe,
lister), `données` (lire_json, écrire_json, lire_csv), `ensembles` (Ensemble),
`textes`, `motifs`, `réseau`, `parallèle`. Toute bibliothèque Python installée
s'importe aussi, sous son propre nom : `importer requests`.

## Ce que seul Feron a

```feron
importer maths

fiche Ligne:
    nom: texte
    prix: exact
    quantité: entier = 1
    exige quantité > 0
    toujours total = prix * quantité

fonction racine_de(x):
    exige x >= 0, "pas de racine pour un négatif"
    garantit résultat >= 0
    renvoyer maths.racine(x)

remise = 5
base = 200
toujours net = base - remise
base = 300
afficher(net)
pourquoi net
afficher(Ligne("Stylo", exact("0.1"), 3).total, racine_de(9))

stock = {"stylo": 2}
essayer:
    tout ou rien:
        stock["stylo"] = 0
        échouer(Erreur("commande annulée"))
rattraper Erreur:
    afficher(stock)
```

- `pourquoi x` montre la ligne et le calcul qui ont donné `x`.
- `toujours a = …` garde `a` à jour quand ses valeurs changent.
- `tout ou rien:` annule tous les changements du bloc si une erreur en sort.
- `exige` et `garantit` vérifient l'entrée et la sortie d'une fonction.
- `fiche` donne un objet constant, comparé par ses champs.
- `exact("0.1") + exact("0.2")` vaut 0.3, au centime près et au-delà.
