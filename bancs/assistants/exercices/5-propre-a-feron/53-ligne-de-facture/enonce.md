# La fiche d'une ligne de facture

Écrivez la fiche `Ligne`, avec le mot `fiche`. Ses champs sont, dans cet ordre :

- `produit`, un texte ;
- `prix`, un nombre exact ;
- `quantité`, un entier qui vaut 1 si on ne le donne pas.

La quantité est plus grande que zéro et le prix n'est pas négatif : sinon, créer la fiche échoue avec une `ErreurContrat`. `total` est
toujours le prix multiplié par la quantité.

Écrivez ensuite la fonction `doubler(ligne)`, qui rend une nouvelle ligne, la même avec une quantité deux fois plus grande.
