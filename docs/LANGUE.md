# La langue de Feron

Comment un programme se dit en Feron, pourquoi, et ce qui pourra changer. Relevé
du 23 décembre 2026. Les mots eux-mêmes sont dans [Vocabulaire](VOCABULAIRE.md).

Chaque élément porte un statut : **idée**, **proposition** (écrite, comparée),
**conception validée** (choix fait, pas programmé), **prototype** (marche, peut
disparaître), **implémentation** (testée, encore expérimentale), **stable** (publiée, ne changera pas sans délai).

Aucune personne n'a encore lu ces syntaxes dans un essai. Les jugements de
lisibilité de cette page sont des **analyses**, pas des mesures. Seuls les
comptages du corpus et des applications sont des mesures.

## Philosophie

1. Un programme se lit comme une consigne écrite avec soin, pas comme une conversation.
2. Une phrase n'a qu'un sens. La grammaire décide, jamais une intelligence artificielle.
3. Le français sert les intentions ; les termes techniques reçus restent : module, classe, interface, type, transaction.
4. Un mot doit épargner une répétition ou empêcher une erreur. Sinon, une fonction suffit.
5. Le court gagne quand il reste clair : `x = 1` se passe de « soit ».

## Audit de la syntaxe actuelle

| Constat | Exemple | Suite |
| --- | --- | --- |
| Une classe de données répète chaque champ quatre fois ou plus | attribut, paramètre, `soi.x = x`, égalité, texte | prototype `fiche` |
| Aucun mot ne change une variable du module depuis une fonction | il fallait un dictionnaire ou un objet | `modifie`, expérimental |
| Pas de choix multiple | `si signe == … sinon si …` | `selon` et `énumération`, expérimentaux |
| Type des collections emprunté | `liste[entier]` | idée : `liste de entier` |
| Genre des mots | `x est un liste` | idée ; dans les noms fournis, seul `est_un(x, liste)` évite la faute |
| Négation technique | `non x` | gardé : court et sans ambiguïté ; `n'est pas` et `pas dans` existent |

## Trois architectures

Onze problèmes sont écrits de trois façons dans [`langue/corpus`](langue/corpus).
Les fichiers `.fe` s'exécutent. Les fichiers `.txt` sont des propositions que **Feron ne lit pas**.

| | A. Français structuré | B. Par intentions | C. Déclaratif |
| --- | --- | --- | --- |
| Principe | des instructions en mots français, une structure par décalage | des phrases qui disent le but | des données, des règles, des résultats voulus |
| Exemple | `pour chaque c dans clients:` | `un client est décrit par son nom` | `données Client` |
| Force | précis ; proche de ce que l'on apprend ailleurs | le but se lit d'abord | très court ; les règles sont à leur place |
| Faiblesse | répète pour décrire des données | accords, articles et ordre des mots ouvrent des doutes | l'ordre d'exécution se devine ; mal adapté aux actions |
| Analyseur | descente récursive, un jeton d'avance ou deux | accords et tournures à énumérer ; erreurs difficiles à situer | simple pour les données ; un moteur de règles pour le reste |
| Types | écrits où l'on veut | cachés dans la phrase | au centre |
| Mise au point | ligne par ligne | loin de ce qui s'exécute | il faut expliquer pourquoi une règle a servi |
| Grands projets | connu | la longueur fatigue | bon pour le modèle, insuffisant seul |
| Compatibilité 1.x | entière | un second langage | entière si c'est un ajout |

### Ce que compte le corpus

`python feron/outils/mesurer_syntaxe.py`, sans les commentaires :

| Onze problèmes | Lignes | Mots | Signes |
| --- | --- | --- | --- |
| A | 166 | 700 | 913 |
| B | 98 | 687 | 112 |
| C | 74 | 283 | 255 |
| A avec `fiche` | 148 | 597 | 823 |

B n'épargne presque aucun mot : il remplace des signes par des mots de liaison.
C divise les mots par plus de deux, surtout là où le problème décrit des données. `fiche` prend ce gain sans changer
le reste : le problème des clients passe de 101 mots à 44, celui des factures de 111 à 65.

### Ce que comptent les programmes existants

Dans 50 fichiers et 5 677 lignes d'applications et de bibliothèques :

- 17 constructeurs sur 61 ne font que vérifier et recopier leurs paramètres ;
- 2 suites seulement comparent trois fois ou plus la même valeur.

## Choix

**Conception validée : A reste la langue, C entre par la description des données,
B donne ses idées, pas ses phrases** (le but dans la documentation, `exige`, `garantit`).

| Élément | Statut | Raison |
| --- | --- | --- |
| `fiche` | prototype | un constructeur sur quatre en profite ; les règles sont à côté des champs |
| `selon` / `cas` | prototype | seul, il épargne peu ; avec `énumération`, il montre les cas oubliés, voir la [proposition](propositions/FER-0003-choix-et-enumerations.md) |
| `modifie compteur` dans une fonction | prototype | utile, mais un objet convient souvent mieux ; à comparer sur de vrais cas |
| `règle` | idée | attend les besoins de [Feron Métier](METIER.md) |
| phrases à articles et accords (B) | écarté | plusieurs lectures possibles, pas moins de mots |
| tout déclaratif (C seul) | écarté | une action se décrit mal sans ordre |

## `fiche` (prototype)

```feron
fiche Ligne:
    produit: texte
    quantité: entier
    prix: exact
    note: texte = rien
    exige quantité > 0, "la quantité est positive"
    toujours total = quantité * prix

riz = Ligne("riz", 2, prix=exact("9.50"))
afficher(riz)
afficher(riz.total, riz.avec(quantité=3).total)
```

```text
Ligne(produit="riz", quantité=2, prix=9.50, note=rien)
19.00 28.50
```

- Une fiche ne change plus. `avec(...)` en fait une copie modifiée, vérifiée elle aussi.
- Deux fiches sont égales si leurs champs le sont.
- `= rien` rend un champ facultatif. Une liste par défaut est neuve pour chaque fiche.
- `toujours` se calcule à chaque lecture. Règles et calculs nomment les champs sans `soi`.
- Des fonctions peuvent suivre ; elles emploient `soi`, comme dans une classe.
- Limites : pas d'héritage, pas d'interface ; `avec` ne peut pas être un champ ;
  une liste dans une fiche reste modifiable.

Mots retenus parmi : `données` (déjà un module), `structure` (parle de la machine),
`enregistrement` (long, garde un sens propre en gestion), `fiche` (le mot du bureau).

### Grammaire et moteur

- Lexer : rien ne change. `fiche` reste un nom ordinaire ailleurs que devant `Nom:` et une fin de ligne ; cette suite était une erreur de syntaxe.
- Parser : la fiche est réécrite en classe finale, jeton par jeton ([`fiches.rs`](../feron/src/fiches.rs)). Chaque jeton garde sa place, donc les erreurs montrent la ligne de l'auteur.
- Types et exécution : ceux des classes. Aucune valeur nouvelle, aucun coût pour les autres programmes.
- La règle complète est dans la [grammaire](../feron/docs/grammaire.ebnf).

## Règles pour la suite

**Mot-clé, fonction ou bibliothèque ?** Un mot-clé si la construction change
l'ordre d'exécution, crée un nom ou contient un bloc. Une fonction si elle reçoit
des valeurs et en rend une. Une bibliothèque si tout le monde n'en a pas besoin.

**Choisir un mot** : un verbe à l'infinitif pour agir (`renvoyer`), un nom pour créer
(`classe`, `fiche`), une préposition pour relier (`dans`, `depuis`). Pas de synonymes.

**Éviter l'ambiguïté** : au plus deux jetons d'avance ; pas d'accord obligatoire ; un mot
nouveau n'est réservé que là où l'ancien langage refusait la phrase.

**Faire entrer un mot** : corpus d'abord, comptage dans les programmes existants,
prototype sur une branche, essais avec des personnes, puis stable. Un prototype peut
être retiré sans délai ; un mot stable reste au moins deux versions mineures après
son remplacement, et `feron moderniser` fait le changement.

**Migration** : aucune. Une classe existante reste juste ; rien n'oblige à la récrire.

## Vers Feron 1.0

1. Faire lire A et `fiche` à des personnes qui débutent, et mesurer : temps, erreurs.
2. Décider du sort de `fiche` après ces essais, avant de geler la grammaire.
3. Comparer `modifie` sur de vrais programmes, puis le garder ou le retirer.
4. Ne geler que ce qui est publié et employé. Tout le reste garde son statut.

## Limites de cette étude

Onze problèmes courts, écrits par la même main que les trois syntaxes ; peu
d'applications au-delà de quelques centaines de lignes ; aucun essai avec des lecteurs.
