# Vocabulaire

Feron n'est pas du Python traduit. Un mot-clé doit se lire dans une phrase
française et dire ce que fait le programme.

La liste complète vit dans un seul fichier, `src/vocabulaire.rs` : 67 entrées.
L'analyse, l'aide au survol, la complétion et `feron vocabulaire` s'en servent.

    feron vocabulaire              la liste
    feron vocabulaire rattraper    un mot
    feron moderniser fichier       remplace les anciens mots

## Principes

1. Un mot dit une seule chose, et une chose n'a qu'un mot conseillé.
2. Le verbe est à l'infinitif quand il donne un ordre (`renvoyer`), conjugué
   quand il décrit (`exige`, `respecte`).
3. L'accord compte : `attribut privé`, `fonction privée`.
4. Un mot nouveau reste un nom ordinaire ailleurs qu'à sa place.
5. Un mot ancien continue de marcher. Il n'est pas retiré avant deux versions
   mineures, et `moderniser` fait le remplacement.

## Jugement sur les mots de la 0.4.0

| Jugement | Mots |
| --- | --- |
| Naturels, gardés | `si`, `sinon`, `sinon si`, `tant que`, `pour`, `dans`, `et`, `ou`, `non`, `vrai`, `faux`, `rien`, `fonction`, `classe`, `importer`, `comme`, `essayer`, `continuer`, `arrêter`, `avec`, `supprimer`, `attendre`, `toujours`, `pourquoi`, `tout ou rien` |
| Améliorables | `retourner`, `finalement`, `depuis m importer n`, `pour x dans`, `non x dans l` |
| À reconcevoir | `sauf` (veut dire « à l'exception de », le contraire de ce qu'il fait), `__créer__`, `classe Livre(Document)` |

## Mots ajoutés

| Écriture | Remplace | Statut |
| --- | --- | --- |
| `renvoyer x` | `retourner x`, déprécié | stable |
| `rattraper E comme e:` | `sauf E comme e:`, déprécié | stable |
| `enfin:` | `finalement:`, déprécié | stable |
| `pour chaque x dans l:` | `pour x dans l:`, toujours conseillé pour un compteur | expérimental |
| `x pas dans l` | `non x dans l` | expérimental |
| `selon x:` et `cas A, B:` | une suite de `sinon si x == …` | expérimental |
| `énumération Statut:` | des textes ou des nombres convenus | expérimental |
| `x à défaut 0` | `0 si x est rien sinon x` | expérimental |
| `a est b`, `a n'est pas b` | rien d'équivalent | expérimental |
| `x est un T`, `x n'est pas un T` | `est_instance(x, T)`, gardé | expérimental |
| `importer a depuis m` | `depuis m importer a`, gardé | expérimental |
| `constante TVA = 0.2` | rien d'équivalent | expérimental |
| `modifie total` | un dictionnaire ou un objet | expérimental |
| `fiche Client:` | une classe qui ne fait que garder et vérifier des données ; voir [Langue](LANGUE.md) | prototype |
| `hérite de`, `respecte`, `attribut`, `constructeur`, `propriété`… | voir [Objets](OBJETS.md) | expérimental |

« Déprécié » veut dire : marche, n'est plus proposé par l'éditeur.

```feron
importer racine depuis maths

constante LIMITE = 3

fonction côté(aire):
    essayer:
        si aire n'est pas un entier:
            échouer("il faut un entier")
        renvoyer racine(aire)
    rattraper comme e:
        renvoyer e
    enfin:
        afficher("calcul de", aire)

pour chaque aire dans [9, "neuf"]:
    afficher(côté(aire))
si LIMITE pas dans [1, 2]:
    afficher("absent")
```

```text
calcul de 9
3.0
calcul de neuf
il faut un entier
absent
```

## Comparaison des propositions

| Idée | Candidats | Choix et raison |
| --- | --- | --- |
| Rendre un résultat | retourner, rendre, renvoyer, donner | `renvoyer` : le verbe employé pour une fonction ; « retourner » vient de *return* |
| Traiter une erreur | sauf, attraper, en cas de, rattraper | `rattraper` : répond à « essayer » et se dit d'une erreur |
| Terminer toujours | finalement, dans tous les cas, enfin | `enfin` : court ; « finalement » suggère un changement d'avis |
| Parcourir | pour, pour chaque, parcourir | `pour chaque` : la phrase est complète |
| Même objet | est, est le même que, === | `est`, à ne pas confondre avec `==` ; « est un » pour la classe |
| Hériter | (Base), étend, hérite de | `hérite de` : se lit sans connaître la parenthèse |

`selon` et `cas`, d'abord écartés, sont arrivés avec `énumération` : ensemble, ils
signalent un cas oublié ([proposition](propositions/FER-0003-choix-et-enumerations.md)).

Écartés : `quand` pour un choix multiple, `soit` pour une variable (n'ajoute rien à `x = 1`), et des synonymes
libres (`si`/`lorsque`), qui obligeraient chaque lecteur à tout connaître.

## Accents et caractères

- Les accents font partie du mot : `arreter` n'est pas `arrêter`. L'erreur propose le bon mot.
- `é` en un caractère ou en deux (`e` puis accent) donne le même nom.
- `n'est pas` accepte `'` et `’`.
- Les majuscules comptent : `Prix` et `prix` sont deux noms.
- Les mots-clés ne se traduisent pas : pas de réglage « anglais ».

## Ambiguïtés traitées

| Cas | Règle |
| --- | --- |
| `renvoyer (x + 1) * 2` et une fonction du programme nommée `renvoyer` | si le programme définit ce nom, son sens l'emporte pour un appel |
| `est`, `constante`, `attribut` comme noms de variable | permis : `est = 3` |
| `non x pas dans l` | se lit `non (x pas dans l)` |
| `n'est pas` et la variable `n` | `n` collé à une apostrophe était une erreur de syntaxe ; rien ne change pour les programmes justes |

## Passer d'une version à l'autre

Rien n'est obligatoire. `feron moderniser` remplace `retourner`, `sauf` et
`finalement` et ne touche ni aux textes ni aux commentaires ; `--vérifier` montre ce
qui changerait. Le retrait éventuel de ces trois mots attend une version majeure.
