# Le suivi d'un colis

Écrivez l'énumération `Colis`, avec le mot `énumération`. Ses membres sont, dans cet ordre, `préparé`, `expédié`, `livré` et `perdu`.

Écrivez ensuite deux fonctions qui reçoivent un membre de `Colis` et le traitent avec `selon` :

- `suivant(état)` rend l'état qui suit : expédié après préparé, livré après expédié. Un colis livré ou perdu ne change plus : la
  fonction rend l'état reçu.
- `message(état)` rend `"En préparation"`, `"En route"`, `"Arrivé"` ou `"Introuvable"`.
