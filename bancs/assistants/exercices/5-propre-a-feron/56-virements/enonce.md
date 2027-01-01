# Tous les virements, ou aucun

Écrivez la fonction `virer(comptes, ordres)`. `comptes` associe un nom à un solde entier. `ordres` est une liste de triplets
`(de, vers, montant)`, à passer dans l'ordre. La fonction change `comptes`.

Un compte peut passer sous zéro entre deux ordres, mais aucun ne doit être négatif à la fin. Si c'est le cas, ou si un ordre cite un
compte qui n'existe pas, la fonction échoue avec une erreur et `comptes` est exactement ce qu'il était avant l'appel.

Servez-vous de `tout ou rien`.
