# Un total qui reste juste

Le programme tient le compte d'un seul panier, dans des variables du fichier.

- `panier` est un dictionnaire, vide au départ, qui associe un produit à son montant entier.
- `livraison` vaut 1000 au départ.
- `total` est toujours la somme des montants du panier, plus la livraison. La livraison est offerte dès que la somme des montants
  atteint 10000. Un panier vide coûte 0, sans livraison.

`total` est écrit avec `toujours` : il suit chaque changement, sans que personne ne le recalcule.

Écrivez aussi la fonction `fixer_livraison(montant)`, qui change la variable `livraison`.
