# Le relevé abîmé

Un relevé est une liste de lignes `"produit;quantité;prix"`, où la quantité et le prix sont des entiers. Certaines lignes
sont abîmées : il y manque un morceau, il y en a un de trop, ou un nombre ne se lit pas.

Écrivez la fonction `lire_relevé(lignes)`, qui rend un dictionnaire à deux clés :

- `"total"` : la somme des quantités multipliées par leur prix, pour les lignes correctes ;
- `"refusées"` : la liste des numéros des lignes abîmées, dans l'ordre, la première ligne portant le numéro 1.

Une ligne abîmée n'empêche pas de lire les suivantes.

Exemple : `lire_relevé(["riz;2;500", "sel;x;100", "thé;1;300"])` donne `{"total": 1300, "refusées": [2]}`.
