# Course de taxi

Écrivez la fonction `prix_course(km, nuit)`, qui rend le prix d'une course en francs, un entier.

- La prise en charge coûte 500 francs, puis chaque kilomètre 150 francs. `km` est un entier positif ou nul.
- La nuit (`nuit` vaut vrai), le tout est augmenté de moitié.
- Le prix est enfin arrondi à la centaine supérieure. Un prix déjà multiple de 100 ne change pas.

Exemples : `prix_course(7, faux)` donne 1600 ; `prix_course(7, vrai)` donne 2400.
