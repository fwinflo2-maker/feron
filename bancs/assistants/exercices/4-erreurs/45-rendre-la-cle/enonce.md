# Toujours rendre la clé

Écrivez la fonction `avec_la_clé(armoire, travail)`. `armoire` est un objet qui a deux méthodes, `prendre()` et `rendre()` ;
`travail` est une fonction qui reçoit ce que donne `prendre()`.

La fonction prend la clé, fait le travail et rend son résultat. Une clé prise est toujours rendue, une seule fois, même si le
travail échoue ; l'erreur du travail sort alors de la fonction. Si `prendre()` échoue, il n'y a rien à rendre.
