# Le classement du tournoi

Écrivez la fonction `classement(points)`. `points` associe le nom de chaque joueur à son nombre de points.

La fonction rend une liste de textes `"rang. nom (points)"`, du meilleur au moins bon. Les joueurs qui ont autant de
points partagent le même rang et sont placés par ordre alphabétique ; le rang suivant saute d'autant de places.

Exemple : `classement({"Awa": 8, "Léo": 12, "Ali": 8, "Zoé": 5})` donne
`["1. Léo (12)", "2. Ali (8)", "2. Awa (8)", "4. Zoé (5)"]`.
