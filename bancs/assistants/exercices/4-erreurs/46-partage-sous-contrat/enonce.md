# Le partage sous contrat

Écrivez la fonction `partager(total, personnes)`, qui partage un nombre entier de pièces entre des personnes. Elle rend une liste
d'entiers, un par personne : leur somme vaut `total`, deux parts ne diffèrent jamais de plus d'une pièce, et les plus grandes
parts viennent en premier.

Le contrat de la fonction est écrit avec `exige` : il faut au moins une personne, et un total positif ou nul. Un appel qui ne le
respecte pas échoue donc avec une `ErreurContrat`.

Exemple : `partager(11, 4)` donne `[3, 3, 3, 2]`.
