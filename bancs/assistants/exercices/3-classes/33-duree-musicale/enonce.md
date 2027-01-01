# La liste de lecture

Écrivez la classe `Lecture`. `Lecture("Matin")` crée une liste de lecture vide qui porte ce nom.

- `ajouter(titre, secondes)` ajoute un morceau et rend la liste de lecture elle-même, pour pouvoir enchaîner les appels.
- `durée()` rend la durée totale en secondes.
- Convertie en texte, avec `texte(...)` ou par `afficher`, elle s'écrit `nom : nombre de morceaux, minutes:secondes`,
  avec toujours deux chiffres de secondes. Le mot `morceau` prend un `x` à partir de deux.

Exemples : `Matin : 0 morceau, 0:00`, puis `Matin : 2 morceaux, 6:05`.
