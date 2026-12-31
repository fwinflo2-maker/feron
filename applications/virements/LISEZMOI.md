# Virements

Des comptes dans une base, un virement qui passe en entier ou pas du tout, un paiement envoyé à un opérateur une fois tout validé, et un solde qui s'explique. L'opérateur est simulé : rien ne quitte la machine.

    feron installer
    feron virements.fe
    feron tester

Il faut Feron 0.15. `virements.attendu` contient le résultat.

| Ce qui arrive | Ce que fait le programme |
| --- | --- |
| Le solde est insuffisant | la base et la mémoire redeviennent ce qu'elles étaient, et aucun paiement n'est prévu |
| L'opérateur refuse | le paiement reste à faire, avec la même clé |
| L'opérateur ne répond pas | le paiement devient incertain ; le programme lui demande ce qu'il a reçu, puis tranche |

Avec une autre base : `feron virements.fe postgresql://qui:secret@machine/base`.
