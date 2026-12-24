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
| Fichiers indexés ou relatifs, COMP-3, EBCDIC, *copybooks* | non implémenté | `fichiers.lire_octets` donne le contenu brut, en développement ; le décodage reste à écrire |
| États imprimables, totaux de pages | non implémenté | |
| Piste d'audit, règles versionnées | non implémenté | |
| SQLite, PostgreSQL, MariaDB natifs | non implémenté | SQLite passe par `base` et Python |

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
| `diviser(a, b, décimales, mode)` | quotient arrondi une seule fois |
| `limiter(x, chiffres, décimales)` | refuse ce qui ne tient pas, n'arrondit rien |
| `répartir(montant, parts)` | la somme des parts est toujours le montant |
| `Montant(valeur, monnaie)` | `+`, `-`, `<` refusent deux monnaies ; `converti` demande un taux |
| `Format`, `zone_texte`, `zone_nombre`, `zone_groupe` | lignes de largeur fixe |
| `traiter(chemin, action, reprise, taille)` | un fichier de toute taille, par lots |
| `trier_fichier(source, destination, clé)` | tri externe, stable |
| `ruptures(éléments, clé)` | groupes d'éléments voisins, pour les sous-totaux |

`fichiers.lire_lot(chemin, position, combien)` est la brique de lecture : elle rend les
lignes et l'octet où continuer.

## Garanties, et leurs bornes

- `tout ou rien` défait les changements **en mémoire**. Il ne couvre ni un fichier ni une base.
- `fichiers.remplacer` laisse l'ancien contenu ou le nouveau.
- `traiter` avec `reprise` ne saute aucun lot, mais peut en **rejouer** un : l'action doit
  le supporter, par exemple en remplaçant un résultat au lieu de l'ajouter.
- Rien de cela ne forme une transaction ACID.

## Architecture

- [`exact.rs`](../feron/src/exact.rs) : l'arithmétique, sans dépendance, avec ses tests.
- `Valeur::Exact` : une valeur du moteur. Le nom `exact` reste libre : un programme peut le redéfinir.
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

## Suite

1. COMP-3, EBCDIC et les *copybooks*, à partir de `fichiers.lire_octets`, chacun avec des fichiers réels.
2. États paginés et piste d'audit, sur une application qui en a besoin.
3. Des colonnes exactes dans `base`.
