# FER-0003 : `énumération`, `selon` et `à défaut`

- Auteur : Winamou Florent
- Statut : prototype, expérimental

## Problème

Un état est souvent un texte convenu. Une faute de frappe passe alors sans bruit, et rien ne dit
quels endroits revoir quand un état s'ajoute :

```
si statut == "payee":          # l'accent manque : jamais vrai
    expédier()
sinon si statut == "envoyée":
    suivre()
```

L'absence d'énumérations sûres et le choix qui oublie un cas en silence reviennent souvent dans les
enquêtes et les forums : voir [Insuffisances](../INSUFFISANCES.md).

## Proposition

```feron
énumération Statut:
    brouillon
    envoyée = "E"
    payée = "P"

statut = Statut.trouver("P")
selon statut:
    cas Statut.payée:
        afficher("expédier")
    cas Statut.brouillon, Statut.envoyée:
        afficher("attendre")

remise = rien
afficher(remise à défaut 0)
```

```text
expédier
0
```

- Un membre est un objet unique, avec un `nom` et une `valeur`. L'énumération ne change pas.
- `selon` lit la valeur une fois. Un cas ne continue pas dans le suivant.
- Sans `sinon`, une valeur sans cas est une `ErreurValeur` à l'exécution. `feron verifier` nomme les
  membres oubliés avant l'exécution.
- `cas x:` compare à `x`. Il ne crée pas de variable : en Python, `case x:` accepte tout, ce qui surprend.
- `x à défaut y` ne remplace que `rien`. `x ou y` remplace aussi `0`, `""` et `faux`.

## Compatibilité

Aucun programme ne change de sens. Les mots ne sont réservés que là où Feron 0.13.0 refusait la
phrase ; `selon`, `cas`, `énumération`, `à` et `défaut` restent des noms ailleurs.

## Coût

- Pour le lecteur : quatre mots.
- Pour la vitesse : aucune pour les autres programmes. `selon` est réécrit avec un `si`.
- Pour l'entretien : l'énumération est réécrite en classe, comme `fiche`.

## Autres solutions

- Ne rien changer : deux suites seulement, dans 5 677 lignes du projet, comparaient trois fois ou plus
  la même valeur. `selon` seul ne le méritait pas ; la vérification des cas oubliés change le calcul.
- Un filtrage par motif, qui ouvre les listes et les objets : plus puissant, bien plus à apprendre.
- `??` : un signe de plus, qui ne se lit pas.

## Comment saurons-nous que c'était une bonne idée ?

Trois programmes réels d'auteurs différents l'emploient, et l'avertissement y a montré au moins un
vrai oubli. Sinon, les mots ne deviennent pas stables.
