# Une erreur qui dit combien il manque

Écrivez la classe d'erreur `SoldeInsuffisant`, qui hérite de `ErreurValeur` et garde le montant manquant dans son attribut
`manque`.

Écrivez ensuite la fonction `retirer(solde, montant)`, qui rend le nouveau solde. Si le solde ne suffit pas, elle échoue avec
une erreur `SoldeInsuffisant`, dont le message est `il manque 300` s'il manque 300. Retirer tout le solde est permis.
