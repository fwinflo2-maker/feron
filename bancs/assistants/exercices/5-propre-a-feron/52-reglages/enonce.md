# Les réglages d'une personne

Écrivez la fonction `réglages(choix)`. `choix` est un dictionnaire où les clés `"volume"`, `"surnom"` et `"rappel"` peuvent manquer, ou
valoir `rien`.

La fonction rend un dictionnaire qui a toujours ces trois clés. Une valeur manquante ou `rien` est remplacée par `50` pour
`"volume"`, `"invité"` pour `"surnom"` et `vrai` pour `"rappel"`. Toute autre valeur est gardée, même `0`, `""` ou `faux`.

Servez-vous de `à défaut`.

Exemple : `réglages({"volume": 0})` donne `{"volume": 0, "surnom": "invité", "rappel": vrai}`.
