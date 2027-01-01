# Lire un âge

Écrivez la fonction `lire_âge(saisie)`, qui transforme un texte tapé par une personne en entier.

- Les espaces au début et à la fin sont ignorées.
- Un âge est un entier de 0 à 130.
- Tout le reste (texte vide, lettres, nombre hors des limites) est refusé par une erreur de la classe `ErreurValeur` dont
  le message contient la saisie telle qu'elle a été reçue.

Exemples : `lire_âge(" 42 ")` donne 42 ; `lire_âge("douze")` échoue avec un message qui contient `douze`.
