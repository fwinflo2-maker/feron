# Au centime près

Écrivez la fonction `total_ttc(prix, taux)`. `prix` est une liste de textes comme `"19.99"`, des montants hors taxes ; `taux` est un
texte comme `"5.5"`, le pourcentage de taxe.

La fonction additionne les prix, ajoute la taxe, puis arrondit une seule fois, à deux décimales : un demi-centime va vers le
centime supérieur. Les calculs se font en nombres `exact`, et le résultat est un nombre exact.

Exemple : `total_ttc(["0.10", "0.20"], "20")` donne `exact("0.36")`.
