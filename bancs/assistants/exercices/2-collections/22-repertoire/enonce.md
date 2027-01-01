# Le répertoire

Écrivez la fonction `répertoire(noms)`, qui range une liste de noms par initiale.

Elle rend un dictionnaire : chaque clé est la première lettre d'un nom, en majuscule, et chaque valeur la liste
triée des noms qui commencent par cette lettre, écrits comme ils ont été reçus. Un nom donné deux fois n'est
gardé qu'une fois. Aucun nom n'est vide.

Exemple : `répertoire(["Luc", "awa", "Lina"])` donne `{"L": ["Lina", "Luc"], "A": ["awa"]}`. L'ordre des clés est
libre.
