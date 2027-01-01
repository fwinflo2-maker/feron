# Réunir deux inventaires

Écrivez la fonction `réunir(a, b)`. Chaque inventaire est un dictionnaire qui associe un produit à une quantité
entière, peut-être négative pour une correction.

La fonction rend un nouvel inventaire où les quantités d'un même produit sont additionnées. Un produit dont la
quantité finale vaut zéro n'y figure pas. Les deux inventaires reçus ne doivent pas changer.

Exemple : `réunir({"riz": 3, "sel": 1}, {"riz": 2, "sel": -1})` donne `{"riz": 5}`.
