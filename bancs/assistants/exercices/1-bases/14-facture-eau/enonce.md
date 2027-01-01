# La facture d'eau

L'eau est vendue par tranches. Chaque mètre cube est payé au tarif de la tranche où il tombe :

| Tranche | Prix du mètre cube |
| --- | --- |
| du 1er au 10e | 200 |
| du 11e au 30e | 350 |
| à partir du 31e | 500 |

Écrivez la fonction `facture_eau(volume)`, qui rend le montant à payer pour un nombre entier de mètres cubes,
positif ou nul.

Exemple : `facture_eau(12)` donne 2700, soit 10 × 200 + 2 × 350.
