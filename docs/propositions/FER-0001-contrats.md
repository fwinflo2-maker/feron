# FER-0001 : `exige` et `garantit`

- Auteur : Winamou Florent
- Statut : prototype fonctionnel, à l'essai (expérimentale)

## Problème

`racine(-4)` échoue loin de l'appel fautif, avec un message sur la puissance. Un
`si` suivi de `échouer` marche, mais cache la règle parmi les instructions.

## Proposition

`exige condition, "message"` au début d'une fonction ou ailleurs.
`garantit condition` directement dans le corps d'une fonction, où `résultat`
désigne la valeur renvoyée. Une condition fausse lève `ErreurContrat` et montre les
valeurs des noms qu'elle emploie.

## Compatibilité

`exige`, `garantit` et `résultat` restent des noms ordinaires : ces mots n'ont un
sens spécial que devant une condition, en début d'instruction. `ErreurContrat` est
un nom fourni de plus : un programme qui le définit lui-même garde le sien.

## Coût

Deux mots à apprendre. Une condition calculée à chaque appel ;
`FERON_CONTRATS=0` les ignore.

## Autres solutions

Une fonction `vérifier(...)` : elle ne voit ni la valeur renvoyée ni le texte de la
condition. Des décorateurs : plus lourds à lire.

## Comment saurons-nous que c'était une bonne idée ?

Voir les critères de la fiche 1 dans [Innovations](../INNOVATIONS.md).
