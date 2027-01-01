# Tourner le plan de table

Un plan de table est une liste de rangées, et chaque rangée une liste de noms. Toutes les rangées ont la même
longueur, et le plan n'est pas forcément carré.

Écrivez la fonction `tourner(plan)`, qui rend un nouveau plan, tourné d'un quart de tour dans le sens des aiguilles
d'une montre : la première rangée devient la dernière colonne. Un plan vide reste vide.

Exemple : `tourner([["A", "B", "C"], ["D", "E", "F"]])` donne `[["D", "A"], ["E", "B"], ["F", "C"]]`.
