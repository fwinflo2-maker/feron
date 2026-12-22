# Grammaire de Feron

La grammaire formelle est dans [grammaire.ebnf](grammaire.ebnf). Elle couvre les
expressions et les instructions des phases 1 et 2. L'import de modules viendra avec
la phase 3 : ses mots-clés sont déjà réservés.

## Choix validés avant la phase 2

| Sujet | Choix | Écart avec Python |
| --- | --- | --- |
| Fichiers | extension `.feron`, encodage UTF-8 | |
| Indentation | espaces seulement ; une tabulation est une erreur | Python accepte les deux |
| Mots composés | `tant que` et `sinon si` forment un seul mot-clé | |
| Accents | `arrêter` s'écrit avec son accent | |
| `afficher` | fonction ordinaire, pas un mot-clé | |
| Entiers | 64 bits ; un dépassement est une erreur claire | Python n'a pas de limite |
| Division | `/` donne toujours un décimal, `//` arrondit vers le bas | |
| Booléens | `vrai + 1` est une erreur, `vrai == 1` est faux | Python traite `True` comme 1 |
| `et`, `ou` | renvoient l'un des opérandes, évaluation paresseuse | |
| Comparaisons | enchaînables : `0 <= x < 10` | |
| Décimaux | jamais d'infini ni de NaN : le calcul signale une erreur | Python peut produire `inf` |

## Choix ajoutés pendant la phase 2

| Sujet | Choix | Écart avec Python |
| --- | --- | --- |
| Affectation | `=` seulement ; `a, b = b, a` est permis | pas de `+=` |
| `dans` | sert aussi à tester l'appartenance ; le contraire s'écrit `non x dans l` | pas de `not in` |
| `sauf` | un seul bloc, qui rattrape toutes les erreurs ; `sauf comme e` donne le message en texte | pas de classes d'exceptions |
| `échouer(message)` | fonction qui signale une erreur | remplace `raise` |
| Portée | une fonction lit les variables qui l'entourent, sans pouvoir les remplacer | ni `global` ni `nonlocal` |
| Tranches | `x[début:fin]`, sans pas ; en lecture seulement | Python accepte un pas |
| `position` | donne `rien` si la valeur est absente | `index` lève une erreur |
| `arrondir` | la moitié s'éloigne de zéro : `arrondir(2.5)` vaut 3 | `round(2.5)` vaut 2 |
| Égalité des clés | `1` et `1.0` sont la même clé, `vrai` en est une autre | |

## Limites de sécurité

- 200 niveaux d'imbrication et 1000 opérations enchaînées par expression.
- 100 blocs imbriqués.
- 16 Mio pour un texte, 10 millions d'éléments pour une collection.
- Une réserve de place pour les appels imbriqués : plus de 10 000 appels d'une fonction simple.
- Dans le navigateur : moins d'appels imbriqués, 20 millions d'étapes et 512 Kio d'affichage.

Au-delà, l'interpréteur signale une erreur au lieu d'épuiser la pile ou la mémoire.

Limite connue : les valeurs sont libérées par comptage de références. Deux collections
qui se contiennent l'une l'autre gardent leur mémoire jusqu'à la fin du programme.
