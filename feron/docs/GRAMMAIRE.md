# Grammaire de Feron, phase 1 (proposition à valider)

La grammaire formelle est dans [grammaire.ebnf](grammaire.ebnf). Elle couvre les
expressions. Les instructions (`si`, `pour`, `fonction`...) seront ajoutées avant la
phase 2 : le lexer reconnaît déjà leurs mots-clés et l'indentation.

## Choix à valider avant de figer le parser

| Sujet | Choix proposé | Écart avec Python |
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

## Limites de sécurité

- 200 niveaux d'imbrication et 1000 opérations enchaînées par expression.
- 16 Mio pour un texte produit par un calcul.

Au-delà, l'interpréteur signale une erreur au lieu d'épuiser la pile ou la mémoire.
