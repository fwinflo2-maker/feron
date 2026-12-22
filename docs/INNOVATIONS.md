# Innovations

Aucune idée ci-dessous n'est nouvelle en informatique, et aucune ne met Feron
« devant » un autre langage. L'intérêt est de les trouver réunies, en français,
sans bibliothèque à installer.

## Ce que font d'autres langages

| Langage | Ce qui inspire | Ce qui reste difficile pour un débutant |
| --- | --- | --- |
| Python | lisibilité, bibliothèques | les annotations ne sont pas vérifiées sans outil ; `assert` disparaît avec `-O` |
| Rust | erreurs explicites, propriété des données | courbe d'apprentissage |
| C, C++ | contrôle complet ; contrats ajoutés à C++26 | sûreté de la mémoire à la charge de l'auteur |
| Go | outils livrés avec le langage | peu de moyens d'exprimer une règle |
| Java, Kotlin | outillage, nullité suivie par Kotlin | cérémonie d'un projet |
| TypeScript | types progressifs | ils n'existent plus à l'exécution |
| Swift | `precondition`, valeurs optionnelles | centré sur un écosystème |
| Elixir, Erlang | un processus tombe sans entraîner les autres | modèle à apprendre |
| OCaml, Haskell | types inférés | vocabulaire abstrait |
| Zig | exécution à la compilation, allocations visibles | bas niveau |

Eiffel (contrats) et rr (rejeu d'une exécution) sont les références directes des
fiches 1 et 3.

## Fiche 1 : contrats

- **Statut : expérimental**, dans la branche de développement, non publié.
- Problème : une fonction reçoit une valeur absurde, et l'erreur apparaît bien
  plus loin.
- Écriture :

```
fonction racine(n):
    exige n >= 0, "n doit être positif"
    garantit résultat * résultat <= n
    retourner entier(n ** 0.5)
```

- Le message montre les valeurs en cause et la ligne de l'appel fautif.
- Architecture : deux instructions de l'arbre. `exige` et `garantit` restent des
  noms ordinaires ailleurs. L'erreur est de classe `ErreurContrat`.
- Désactivation : `FERON_CONTRATS=0`, sans toucher au programme.
- Risque : une condition qui modifie quelque chose change le programme quand on
  désactive. À détecter par `verifier` avant toute stabilisation.
- Critères pour devenir stable : employés dans trois programmes réels d'auteurs
  différents ; coût mesuré ; syntaxe inchangée pendant deux versions.

## Fiche 2 : exécution à budget

- **Statut : expérimental**, non publié.
- Problème : essayer un programme reçu, ou corriger cent exercices, sans boucle
  sans fin ni fichier effacé.
- Écriture : `feron --isolé --tours 1000000 exercice.feron`
- Limites : voir [Garanties](GARANTIES.md). Ce n'est pas un bac à sable, et la
  mémoire n'est pas bornée.
- Critères : borne de mémoire, puis revue de sécurité par une autre personne.

## Fiche 3 : enregistrer et rejouer

- **Statut : expérimental**, non publié.
- Problème : « l'erreur ne se produit qu'une fois sur dix ».
- Écriture : `feron --enregistrer journal.txt jeu.feron`, puis
  `feron --rejouer journal.txt jeu.feron`
- Le journal garde l'heure, le hasard, le clavier et une empreinte de ce qui a
  été affiché. Le rejeu dit s'il a vraiment refait la même exécution.
- **Le journal contient les réponses tapées au clavier**, mots de passe compris :
  ne le partagez pas sans l'avoir relu.
- Limites : pas de Python ; les fichiers lus et les modules ne sont pas copiés.
- Critères : journal des fichiers lus ; format documenté et versionné.

## Idées étudiées et laissées de côté

| Idée | Statut | Raison |
| --- | --- | --- |
| Processus isolés à la Erlang | recherche | demande de revoir la mémoire partagée du moteur |
| Unités de mesure dans les nombres | concept | utile, mais touche à toute l'arithmétique |
| Tests tirés des contrats | concept | attend que les contrats soient stables |
| Aide par une IA | écartée | le langage doit marcher seul, hors ligne |
