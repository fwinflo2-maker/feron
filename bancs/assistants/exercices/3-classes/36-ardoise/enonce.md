# L'ardoise qui se souvient

Écrivez la classe `Ardoise`. Une ardoise neuve, `Ardoise()`, est vide.

- `écrire(mot)` ajoute un mot à la fin.
- `contenu()` rend les mots séparés par une espace, `""` si l'ardoise est vide.
- `annuler()` défait le dernier changement, et `refaire()` remet le dernier changement annulé. Les deux rendent vrai si
  quelque chose a changé, faux s'il n'y avait rien à faire.
- `effacer()` vide l'ardoise. C'est un changement comme un autre : `annuler()` fait revenir les mots. Effacer une ardoise
  déjà vide n'est pas un changement.
- Après un nouveau changement, ce qui avait été annulé ne peut plus être refait.
