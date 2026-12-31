# Feron Métier

Calculs d'argent, données de gestion, traitements par lots. **Expérimental**,
depuis la 0.5.0. Feron n'est pas certifié pour la banque ni pour un système
critique, et aucune évaluation indépendante n'a eu lieu.

Tout ce qui suit marche avec Feron seul, sans Python ni compilateur COBOL.

## État

| Capacité | Statut | Ce qui est vérifié |
| --- | --- | --- |
| Nombre décimal exact | fonctionnel | calculs, refus, cinq arrondis, clés de dictionnaire |
| Répartition sans perte, montants avec monnaie | fonctionnel | sommes égales au centime, monnaies jamais mélangées |
| Enregistrements de largeur fixe, imbriqués, répétés | fonctionnel | aller et retour, refus de ce qui ne tient pas |
| Lecture par lots, reprise après arrêt | expérimental | reprise au lot interrompu |
| Tri de fichiers plus grands que la mémoire, ruptures | expérimental | ordre, stabilité, fichiers provisoires effacés |
| Données avec règles | prototype | `fiche`, voir [Langue](LANGUE.md) |
| Fichiers COBOL : *copybooks*, COMP-3, binaire, EBCDIC | expérimental, depuis la 0.6.0 | exemples de la documentation d'IBM, enregistrement écrit par un autre programme ; **aucun fichier venu d'un vrai ordinateur IBM** |
| Fichiers indexés ou relatifs, enregistrements de longueur variable | non implémenté | |
| États imprimables, totaux de pages | non implémenté | |
| Piste d'audit, règles versionnées | non implémenté | |
| SQLite, PostgreSQL, MariaDB et MySQL | expérimental, en développement | transactions liées à `tout ou rien`, avec la bibliothèque `base` et Python |

## Nombre exact

```feron
prix = exact("19.99")
afficher(prix * 3, prix + 1, exact("0.1") + exact("0.2") == exact("0.3"))
afficher(arrondir(exact("2.5")), arrondir(exact("2.5"), 0, "bancaire"))
```

```text
59.97 20.99 vrai
3 2
```

Un nombre exact est un entier de 128 bits et un nombre de décimales : au plus 38
chiffres, dont 28 après le point. **Un calcul donne le résultat juste ou une erreur**,
jamais une valeur tronquée.

| Cas | Ce que fait Feron |
| --- | --- |
| `exact(0.1)`, `exact(1) + 0.5` | erreur : un décimal ordinaire est approché |
| `exact("1,50")` | erreur : le point, et rien d'autre |
| `exact(1) / 3` | erreur : ne tombe pas juste ; `diviser(1, 3, 2)` dit l'arrondi |
| plus de 38 chiffres ou de 28 décimales | erreur |
| `exact(2) == 2`, `exact("0.5") == 0.5` | vrai ; `exact("0.1") == 0.1` est faux, car 0.1 n'est pas un dixième |
| `décimal(x)` | conversion demandée, donc permise |

Arrondis de `arrondir(x, décimales, mode)` : `commercial` (d'office), `bancaire`,
`inférieur`, `supérieur`, `tronqué`. En JSON, un exact s'écrit avec tous ses
chiffres ; relu, un nombre JSON est un décimal ordinaire : écrivez-le en texte pour
le garder exact. Vers Python, il devient un `decimal.Decimal`.

### Face à COBOL et à Python

| | COBOL | Python | Feron |
| --- | --- | --- | --- |
| Écrire un montant exact | `PIC 9(10)V99` | `Decimal("12.50")` | `exact("12.50")` |
| Division sans fin | tronquée, sauf `ROUNDED` | arrondie à 28 chiffres | erreur, ou `diviser` |
| Dépassement | tronqué, sauf `ON SIZE ERROR` | arrondi au contexte | erreur |
| Mélange avec un flottant | permis | refusé en calcul, permis en comparaison | refusé en calcul et pour `<` |
| Taille | 18 ou 31 chiffres | libre | 38 chiffres |

Comparaison faite d'après la norme et la documentation : aucun compilateur COBOL n'est
installé ici, donc aucune mesure ne l'oppose à Feron.

## Module `métier`

```feron
depuis métier importer Format, Montant, répartir, zone_nombre, zone_texte

afficher(répartir(100, [1, 1, 1]))
total = Montant("19.99", "EUR") * 3
afficher(total, total.converti("655.957", "XAF", 0))

format = Format([zone_texte("code", 6), zone_nombre("prix", 7, 2)])
ligne = format.écrire({"code": "RIZ", "prix": exact("12.5")})
afficher(f"[{ligne}]", format.lire(ligne))
```

```text
[33.34, 33.33, 33.33]
59.97 EUR 39338 XAF
[RIZ   0001250] {"code": "RIZ", "prix": 12.50}
```

| Nom | Rôle |
| --- | --- |
| `diviser(a, b, décimales, mode)` | quotient arrondi une seule fois ; disponible sans import |
| `limiter(x, chiffres, décimales)` | refuse ce qui ne tient pas, n'arrondit rien |
| `répartir(montant, parts)` | la somme des parts est toujours le montant |
| `Montant(valeur, monnaie)` | `+`, `-`, `<` refusent deux monnaies ; `converti` demande un taux |
| `Format`, `zone_texte`, `zone_nombre`, `zone_groupe` | lignes de largeur fixe |
| `traiter(chemin, action, reprise, taille)` | un fichier de toute taille, par lots |
| `trier_fichier(source, destination, clé)` | tri externe, stable |
| `ruptures(éléments, clé)` | groupes d'éléments voisins, pour les sous-totaux |

`fichiers.lire_lot(chemin, position, combien)` est la brique de lecture : elle rend les
lignes et l'octet où continuer.

## Module `cobol`

Expérimental, depuis la 0.6.0. La description est celle du programme COBOL, copiée
telle quelle, numéros de lignes et commentaires compris.

```feron
importer cobol

client = cobol.Enregistrement("""
       01  CLIENT.
           05  CODE-CLIENT   PIC X(6).
           05  SOLDE         PIC S9(5)V99 COMP-3.
""", "cp1147")

octets = client.écrire({"CODE-CLIENT": "RIZ", "SOLDE": exact("-12.50")})
afficher(client.largeur, octets)
afficher(client.lire(octets))
```

```text
10 [217, 201, 233, 64, 64, 64, 0, 1, 37, 13]
{"CODE-CLIENT": "RIZ", "SOLDE": -12.50}
```

| Nom | Rôle |
| --- | --- |
| `Enregistrement(description, page)` | la forme d'un enregistrement ; `largeur`, `places()` |
| `lire(octets)`, `écrire(valeurs)` | un enregistrement, en dictionnaire ; les nombres sont exacts |
| `lire_fichier(chemin)`, `écrire_fichier(chemin, liste)` | un fichier entier, en mémoire |
| `traiter(chemin, action, taille)` | un fichier de toute taille, par lots |

`page` est la page de codes, à demander à qui donne le fichier : `cp297` ou `cp1147` (avec
l'euro) pour un ordinateur IBM français, `cp037`, `cp500`, `cp1140`, `cp1148` ailleurs,
`latin-1` ou `cp1252` pour un COBOL sur PC. Le fichier doit avoir été transféré **en binaire** :
une conversion de texte détruit les nombres COMP-3.

- Lu : `PIC` avec `X`, `A`, `9`, `S` et `V` ; `DISPLAY`, `COMP-3`, `COMP`, `COMP-4`, `BINARY` ;
  `SIGN ... SEPARATE`, `OCCURS` fixe, `REDEFINES`, `FILLER`, groupes. Les niveaux 88 et `VALUE` sont ignorés.
- Refusé dès la description, avec le mot en cause : `OCCURS ... DEPENDING`, `COMP-1`,
  `COMP-2`, `COMP-5`, `SYNC`, `JUSTIFIED`, niveaux 66 et 77, `PIC` d'édition comme `ZZ9.99`.
- `REDEFINES` : une même place se lit de plusieurs façons, et la description ne dit pas laquelle est
  la bonne. Feron la demande avec `vues` ; voir plus bas.
- Un chiffre abîmé est une erreur qui nomme l'enregistrement, la rubrique et ses octets. Feron ne
  devine pas : une zone numérique remplie d'espaces est refusée aussi.
- Un nombre binaire (`COMP`) peut dépasser son `PIC`, comme avec l'option `TRUNC(BIN)` : il est lu tel quel.

### Une place lue de plusieurs façons

`vues` nomme la rubrique à lire. Quand la réponse change d'un enregistrement à l'autre, donnez une
fonction : elle reçoit les rubriques qui ne sont pas partagées et renvoie un nom, ou une liste.

```feron
importer cobol

fonction selon(opération):
    renvoyer "CHEQUE" si opération["GENRE"] == "C" sinon "MONTANT"

forme = cobol.Enregistrement("""
       01  OPERATION.
           05  GENRE       PIC X.
           05  CHEQUE      PIC 9(6).
           05  FILLER REDEFINES CHEQUE.
               10  MONTANT PIC S9(5)V99 COMP-3.
""", "latin-1", vues=selon)

afficher(forme.lire([67, 48, 48, 48, 49, 50, 51]))
afficher(forme.lire([86, 1, 35, 69, 12, 32, 32]))
```

```text
{"GENRE": "C", "CHEQUE": 123}
{"GENRE": "V", "MONTANT": 1234.50}
```

- Une redéfinition sans nom (`FILLER`) se désigne par une de ses rubriques.
- Sans `vues`, la description est refusée, avec la liste des choix.
- Une vue plus courte que la place laisse des octets : ils sont ignorés à la lecture et deviennent
  des espaces à l'écriture.
- Dans un groupe répété, le choix vaut pour tous les exemplaires.
- Refusé : une redéfinition plus longue que la place, ou d'une rubrique `OCCURS`.

## Garanties, et leurs bornes

- `tout ou rien` défait les changements **en mémoire**. Il ne couvre ni un fichier ni une base.
- `fichiers.remplacer` laisse l'ancien contenu ou le nouveau.
- `traiter` avec `reprise` ne saute aucun lot, mais peut en **rejouer** un : l'action doit
  le supporter, par exemple en remplaçant un résultat au lieu de l'ajouter.
- Rien de cela ne forme une transaction ACID.

## Architecture

- [`exact.rs`](../feron/src/exact.rs) : l'arithmétique, sans dépendance, avec ses tests.
- `Valeur::Exact` : une valeur du moteur. Le nom `exact` reste libre : un programme peut le redéfinir.
- [`cobol.rs`](../feron/src/cobol.rs) : une zone lue ou écrite, sans dépendance ;
  [`fournis.rs`](../feron/src/fournis.rs) : un lot d'enregistrements lu ;
  [`cobol.fe`](../feron/src/fournis/cobol.fe) : la description et les fichiers.
- [`métier.fe`](../feron/src/fournis/métier.fe) : le reste est écrit en Feron, donc lisible et modifiable.
- Écartés : une dépendance de grands nombres (128 bits suffisent aux montants) ; écrire
  `12.50` pour un exact (les programmes existants changeraient de résultat) ; convertir
  en silence un décimal ordinaire.

Exemple complet : [`applications/comptabilite`](../applications/comptabilite/LISEZMOI.md).

## Performances

Programmes dans [`applications/mesures`](../applications/mesures), écrits deux fois, en
Feron et en Python 3.13. Intel Core i5-4300U, 8 Go, Windows 11, d'autres logiciels ouverts :
des ordres de grandeur, deux relevés chacun.

| | Feron | Python |
| --- | --- | --- |
| `a * 3 + b`, exact (`exacts`), boucle déduite | 320 et 490 ns | 420 et 430 ns, avec `Decimal` |
| Écrire 100 000 lignes fixes (`lots`) | 2,8 et 2,3 s | 0,4 et 0,8 s |
| Les trier par morceaux de fichier | 1,3 et 1,9 s | 1,3 et 3,4 s |
| Les relire et cumuler 997 comptes | 2,1 et 4,2 s | 0,3 et 0,5 s |

Le calcul exact et le tri sont du même ordre qu'en Python. Lire et écrire les lignes est
trois à neuf fois plus lent : `Format` est écrit en Feron et contrôle chaque zone, le
programme Python découpe le texte sans rien vérifier. À améliorer en premier.

`cobol.traiter`, sur le même ordinateur chargé, trois mesures : de 0,04 à 0,07 ms par enregistrement
de 72 octets et treize zones, soit au moins 14 000 par seconde.

## Suite

1. Essayer `cobol` sur de vrais fichiers d'ordinateurs IBM ; puis tableaux de taille
   variable et enregistrements de longueur variable, selon ce qu'ils contiennent.
2. États paginés et piste d'audit, sur une application qui en a besoin.
3. Des colonnes exactes dans `base`.
