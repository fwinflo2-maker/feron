# Classes et objets

Tout ce qui suit est écrit dans l'interpréteur, en Rust, et marche sans Python.
Statut : **expérimental** pour les mots nouveaux (`attribut`, `constructeur`,
`interface`…), **stable** pour `classe Nom(Base):`, `soi`, `parent()` et les
méthodes comme `__créer__`, qui existaient dans la 0.4.0 et gardent leur sens.

Les exemples de cette page sont exécutés par `tests/documentation.rs`.

## Débuter

Une classe décrit une sorte d'objet : ce qu'il contient et ce qu'il sait faire.

```feron
classe Livre:
    attribut titre: texte
    attribut pages = 0

    constructeur(soi, titre):
        soi.titre = titre

    fonction lire(soi, nombre):
        soi.pages += nombre

livre = Livre("Une si longue lettre")
livre.lire(30)
afficher(livre.titre, livre.pages)
```

```text
Une si longue lettre 30
```

- `attribut` déclare une donnée. `= 0` est sa valeur de départ, recalculée pour
  chaque objet : deux paniers n'ont pas la même liste `attribut articles = []`.
- `constructeur` prépare l'objet. Sans constructeur, `Livre()` suffit.
- `soi` est l'objet en cours.

Une classe qui déclare un attribut les déclare tous. Une faute de frappe est
alors une erreur, pas un nouvel attribut :

```feron
classe Livre:
    attribut titre = ""

livre = Livre()
essayer:
    livre.titer = "Les Soleils des indépendances"
rattraper comme e:
    afficher(e)
```

```text
la classe Livre ne déclare pas d'attribut « titer »
```

Une classe sans `attribut` reste ouverte, comme avant.

## Protéger ses données

| Mot | Qui peut l'employer |
| --- | --- |
| rien, ou `public` | tout le monde |
| `protégé` | la classe et ses héritières |
| `interne` | le module où la classe est écrite |
| `privé` | la classe seule |

Ces mots s'accordent : `attribut privé solde`, `fonction privée vérifier(soi)`.
Le contrôle a lieu pendant l'exécution ; `feron verifier` en trouve une partie avant.

```feron
classe Compte:
    attribut constant titulaire: texte
    attribut privé solde = 0

    constructeur(soi, titulaire):
        soi.titulaire = titulaire

    propriété disponible(soi):
        renvoyer soi.solde

    propriété modifiée disponible(soi, valeur):
        exige valeur >= 0, "un solde n'est pas négatif"
        soi.solde = valeur

compte = Compte("Awa")
compte.disponible = 500
afficher(compte.disponible)
pour chaque action dans [fonction(): compte.solde, fonction(): Compte("Koffi").solde]:
    essayer:
        action()
    rattraper ErreurAttribut:
        afficher("solde refusé")
```

```text
500
solde refusé
solde refusé
```

- `propriété` se lit comme un attribut et se calcule comme une fonction.
  `propriété modifiée` dit quoi faire quand elle reçoit une valeur.
- `attribut constant` reçoit une seule valeur, d'habitude dans le constructeur.
- `attribut partagé` n'existe qu'une fois, dans la classe.
- `fonction statique convertir(n)` est rangée dans la classe, sans objet.

`privé` protège des erreurs, pas d'un attaquant : ce n'est pas du chiffrement.

## Hériter, ou composer

```feron
classe abstraite Forme:
    fonction abstraite aire(soi)

    fonction décrire(soi):
        renvoyer f"aire {soi.aire()}"

classe Carré hérite de Forme:
    attribut constant côté

    constructeur(soi, côté):
        soi.côté = côté

    fonction aire(soi):
        renvoyer soi.côté * soi.côté

classe Pavé hérite de Carré:
    attribut constant hauteur

    constructeur(soi, côté, hauteur):
        parent().constructeur(côté)
        soi.hauteur = hauteur

    fonction décrire(soi):
        renvoyer f"{parent().décrire()}, volume {soi.aire() * soi.hauteur}"

pour chaque forme dans [Carré(3), Pavé(2, 5)]:
    afficher(forme.décrire(), forme est une Forme)
```

```text
aire 9 vrai
aire 4, volume 20 vrai
```

- Une classe abstraite ne crée pas d'objet, et ses héritières complètent ses
  fonctions abstraites.
- `parent().décrire()` appelle la version de la classe dont on hérite.
- `classe finale` n'a pas d'héritière ; `fonction finale` ne se redéfinit pas.
- `x est un T` vaut aussi pour les classes héritières et les interfaces ;
  `x n'est pas un T` dit le contraire.

Héritez quand « un pavé **est un** carré avec une hauteur » se défend. Sinon,
rangez un objet dans un autre : une bibliothèque *a* des livres, elle n'en est pas un.

## Interfaces

Une interface liste ce qu'une classe promet. La promesse est vérifiée à la
définition de la classe, pas au premier appel.

```feron
interface Empruntable:
    fonction peut_sortir(soi) -> booléen
    propriété titre(soi)

essayer:
    classe Revue respecte Empruntable:
        attribut titre = "Sciences du mois"
rattraper comme e:
    afficher(e)
```

```text
la classe Revue doit définir peut_sortir()
```

Une classe peut respecter plusieurs interfaces et hériter d'une classe :
`classe Livre hérite de Document respecte Empruntable, Imprimable:`.

## Identité et égalité

`==` compare les valeurs, avec `__égal__` si la classe le définit. `a est b`
demande si c'est le même objet.

```feron
a = [1, 2]
b = [1, 2]
c = a
afficher(a == b, a est b, a est c, a n'est pas b)
```

```text
vrai faux vrai vrai
```

## Avec le reste de Feron

- `toujours aire = soi.l * soi.h` donne une propriété tenue à jour.
- `tout ou rien` rétablit aussi les attributs, privés compris.
- `pourquoi compte.disponible` explique une valeur venue d'un objet.
- `exige` et `garantit` posent des conditions dans un constructeur ou une fonction.
- Python voit un objet Feron comme un objet Python ; ses membres privés restent
  privés.

## Types

Un attribut déclaré avec un type le garde : une valeur d'un autre type est refusée.

```feron
classe Panier:
    attribut articles: liste[texte] = []
    attribut remise: décimal ou rien = rien

panier = Panier()
panier.articles = ["riz", "thé"]
panier.remise = 5
essayer:
    panier.articles = ["riz", 3]
rattraper ErreurType:
    afficher("refusé")
afficher(panier.articles, panier.remise)
```

```text
refusé
["riz", "thé"] 5
```

On écrit `liste[entier]`, `dictionnaire[texte, décimal]`, `tuple[entier, texte]`, une classe, une
interface, ou plusieurs types séparés par `ou`. Un entier convient là où un décimal est attendu.
Les paramètres et les résultats des fonctions sont vérifiés avec `feron --types programme.fe`.

La liste est vérifiée quand elle est rangée, pas à chaque ajout ensuite.

## Référence

```
[classe | classe abstraite | classe finale] Nom [hérite de A, B] [respecte I, J]:
attribut [visibilité] [constant] [partagé] nom [: type] [= valeur]
constructeur(soi, …):
fonction [visibilité] [statique | abstraite | finale] nom(soi, …) [-> type]:
propriété [visibilité] nom(soi):
propriété [visibilité] modifiée nom(soi, valeur):
interface Nom [hérite de I]:
```

`classe Nom(Base):`, `__créer__` et `@propriété` restent valables. `constructeur`
et `__créer__` sont deux noms de la même méthode.

## Ce qui n'existe pas

| Absent | À la place, ou pourquoi |
| --- | --- |
| Surcharge (deux fonctions du même nom) | valeurs par défaut, `*reste`, ou deux noms |
| Classes génériques écrites par le programme (`Pile[T]`) | une classe ordinaire ; `liste[entier]` existe pour les types fournis |
| Méthodes ajoutées à une classe existante | une fonction ordinaire |
| Références faibles, ramassage des cycles | deux objets qui se désignent vivent jusqu'à la fin du programme |

Mesures : [Performances](PERFORMANCES.md). Exemples complets :
[bibliothèque](../applications/bibliotheque), [entreprise](../applications/entreprise),
[paiement](../applications/paiement), [gestion](../applications/gestion).
