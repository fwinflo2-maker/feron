# Deux cases égales

Écrivez la classe `Case(colonne, ligne)`, une case d'un jeu de plateau. `colonne` et `ligne` sont des entiers, lisibles comme
attributs.

- Deux cases de même colonne et de même ligne sont égales avec `==`, même si ce sont deux objets différents. Une case n'est
  égale à rien d'autre qu'une case.
- `voisine(dx, dy)` rend une **nouvelle** case, décalée de `dx` colonnes et `dy` lignes.
- `distance(autre)` rend le plus petit nombre de pas pour rejoindre l'autre case, sans pas en diagonale.
