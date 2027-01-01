# La caisse du marché

Cet exercice réunit plusieurs instructions de Feron.

- La fiche `Vente` a deux champs : `produit`, un texte, et `quantité`, un entier plus grand que zéro.
- La classe `Étal(stock, prix)` reçoit deux dictionnaires : la quantité en stock et le prix entier de chaque produit. Elle les garde dans
  ses attributs `stock` et `prix`. Son attribut `recette` vaut 0 au départ.
- `étal.valeur` est toujours la valeur de ce qui reste en stock : la somme des quantités multipliées par les prix. Elle se lit sans
  parenthèses, et suit tout changement du stock ou des prix.
- `étal.encaisser(ventes)` reçoit une liste de ventes, retire les quantités du stock et ajoute le prix de chaque vente à la recette. Si
  une vente ne peut pas être servie, produit inconnu ou stock trop faible, la méthode échoue avec une erreur et l'étal redevient
  exactement ce qu'il était.

Servez-vous de `fiche`, `toujours` et `tout ou rien`.
