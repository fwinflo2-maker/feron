# Les abonnements

Une salle de sport vend trois formules. Écrivez trois classes, chacune avec une méthode `prix(séances)` qui rend le prix
du mois pour ce nombre de séances.

- `Libre(prix_séance)` : chaque séance est payée.
- `Illimité(mensualité)` : le prix ne dépend pas des séances.
- `Carnet(taille, prix_carnet)` : on achète des carnets entiers de `taille` séances, autant qu'il en faut. Sans séance, rien
  n'est acheté.

Écrivez enfin la fonction `meilleure(formules, séances)`, qui rend la formule la moins chère de la liste. À prix égal, c'est
la première de la liste ; si la liste est vide, `rien`.
