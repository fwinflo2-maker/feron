# Le chiffre de contrôle

Un numéro de dossier se termine par un chiffre qui permet de repérer une faute de frappe. Voici son calcul :

1. en partant de la **droite**, multiplier les chiffres par 3, 1, 3, 1, et ainsi de suite ;
2. additionner les résultats ;
3. le chiffre de contrôle est ce qu'il faut ajouter à cette somme pour atteindre un multiple de 10. C'est un
   entier de 0 à 9.

Écrivez la fonction `chiffre_contrôle(numéro)`. Le numéro est un texte fait d'au moins un chiffre.

Exemple : pour `"1234"`, la somme vaut 4×3 + 3×1 + 2×3 + 1×1 = 22, et la fonction rend 8.
