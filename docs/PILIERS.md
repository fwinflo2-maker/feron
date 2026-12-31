# `pourquoi`, `toujours` et `tout ou rien`

Trois instructions pour un programme qui doit rendre des comptes. Cette page dit ce qu'elles font, ce
qu'elles garantissent et où elles s'arrêtent. Les choix sont dans la
[note technique](propositions/FER-0004-piliers.md).

| Instruction | Question | Depuis |
| --- | --- | --- |
| `pourquoi` | d'où vient ce résultat, et qui l'a voulu ? | 0.4.0 ; `parce que`, `en clair`, `en données` : 0.15.0, expérimental |
| `toujours` | ce total est-il encore juste ? | 0.4.0 ; ne refait que le nécessaire : 0.15.0 |
| `tout ou rien` | que reste-t-il si l'opération échoue ? | 0.4.0 ; bases de données, compensations : 0.15.0, expérimental |

## `pourquoi`

### Donner une justification

`parce que` rattache à une valeur ce que le calcul ne dit pas.

```feron
base = 300000 parce que {"motif": "contrat du 3 janvier", "unité": "FCFA"}
prime = 50000 parce que {"motif": "prime de rendement", "règle": "accord, article 12"}
avance = 30000 parce que {"motif": "avance sur salaire", "auteur": "Awa Koné", "date": "2026-12-12"}
absence = 10000
net = base + prime - avance - absence

pourquoi net
```

```text
net vaut 310000, ligne 5 : net = base + prime - avance - absence
├─ base valait 300000, ligne 1, parce que « contrat du 3 janvier »
├─ prime valait 50000, ligne 2, parce que « prime de rendement »
├─ avance valait 30000, ligne 3, parce que « avance sur salaire »
└─ absence valait 10000, ligne 4
```

La même question, pour la personne concernée :

```feron
base = 300000 parce que {"motif": "contrat du 3 janvier", "unité": "FCFA"}
prime = 50000 parce que {"motif": "prime de rendement", "règle": "accord, article 12"}
avance = 30000 parce que {"motif": "avance sur salaire", "auteur": "Awa Koné", "date": "2026-12-12"}
absence = 10000
net = base + prime - avance - absence

pourquoi net en clair
```

```text
Net : 310 000 FCFA

Composition
  Base : 300 000 FCFA
  Prime : + 50 000 FCFA
  Avance : - 30 000 FCFA
  Absence : - 10 000 FCFA

Justifications
  Base : contrat du 3 janvier
  Prime : prime de rendement
    règle : accord, article 12
  Avance : avance sur salaire
    auteur : Awa Koné
    date : 2026-12-12

Sans justification
  Absence, ligne 4
```

**Feron n'invente jamais une justification.** Ce que personne n'a justifié est annoncé, avec sa ligne.

| Écriture | Réponse |
| --- | --- |
| `pourquoi net` | le calcul, étape par étape |
| `pourquoi net en clair` | la composition, les conditions, les justifications, puis ce qui n'en a pas |
| `pourquoi net en données` | la même histoire en JSON ; avec `comme trace`, un dictionnaire |

- `parce que` termine une affectation ou une formule `toujours`. Il est suivi d'un texte, ou d'un
  dictionnaire.
- Les clés permises sont `motif`, `règle`, `source`, `référence`, `auteur`, `date`, `début`, `fin`, `nom`,
  `unité` et `secret`. Une autre clé est une erreur, même si le programme ne pose aucune question.
- Une somme ou une différence se déplie : ses étapes montrent leurs propres termes. Une étape justifiée
  garde sa ligne, et sa composition vient dessous.

### Cacher une valeur

```feron
salaire = 987654 parce que {"motif": "contrat", "secret": vrai}
tranche = "B"
si salaire > 500000:
    tranche = "C" parce que "barème de 2026"

pourquoi salaire
afficher()
pourquoi tranche en clair
```

```text
salaire vaut (masqué), ligne 1, parce que « contrat »

Tranche : C

Conditions
  une condition sur une valeur masquée, ligne 3

Justifications
  Tranche : barème de 2026
```

`secret` masque la valeur et la ligne où elle est écrite, dans toutes les réponses. Le résultat d'une
condition qui la lit est masqué aussi. Un nombre calculé à partir d'elle, lui, se voit : masquez-le de même
s'il permet de la retrouver.

### Comparer deux résultats

```feron
importer explications

fonction net(base, avance):
    résultat = base - avance
    pourquoi résultat en données comme trace
    retourner trace

afficher(explications.raconter(net(300, 30), net(300, 45)))
```

```text
résultat valait 270, et vaut 255, à cause de :
  avance : 30, puis 45
```

`comparer` rend la même chose en liste, et `aplatir` une ligne par étape, prête pour `données.écrire_csv` et un
outil d'audit.

### Limites

- Un programme qui contient `pourquoi` est suivi en entier : une longue boucle prend environ dix fois plus de temps.
- L'histoire d'une valeur garde 40 étapes, et une réponse en montre 6 niveaux et 40 lignes. Ce qui manque est
  annoncé.
- Ce qui se passe dans une bibliothèque Python ou dans une base n'est pas suivi.

## `toujours`

```feron
prix = 100
quantité = 2
toujours sous_total = prix * quantité
toujours taxe = sous_total * 19 // 100
toujours total = sous_total + taxe
afficher(total)
prix = 200
afficher(total)
```

```text
238
476
```

### Fonctionnement

Une formule travaille quand on la lit. Feron garde alors son résultat avec ce dont il dépend : les variables lues,
et toutes les collections qu'on peut atteindre depuis elles. Tant que rien n'a changé, la lecture suivante rend le
résultat gardé. Sinon, seules les formules touchées se refont.

- Aucun état intermédiaire n'est visible : changer le prix puis la quantité ne donne jamais un total à moitié à jour.
- Plusieurs changements avant une lecture ne coûtent qu'un calcul.
- L'ordre des lignes `toujours` n'a pas d'effet.

| Gardé | Relu à chaque fois |
| --- | --- |
| variables, listes, dictionnaires, objets, imbriqués ou non | l'heure, le hasard, un fichier, le réseau |
| compréhensions, `somme`, `longueur`, `trier`… | un objet Python, une bibliothèque d'un autre langage |
| vos fonctions, si elles ne font que calculer | une fonction qui affiche ou qui modifie quelque chose |
| nombres, textes et booléens | un résultat qui est une liste, que l'on pourrait modifier |
| | un objet dont la classe calcule (`propriété`, `__texte__`…) |

Une donnée venue de l'extérieur n'est donc jamais surveillée en silence : rangez-la dans une variable quand elle
change, et la formule suivra.

### Erreurs

- Une erreur dans la formule apparaît à la lecture. Elle n'est pas gardée : la lecture suivante réessaie.
- Une formule qui dépend d'elle-même s'arrête, avec le cycle :

```python
toujours a = b + 1
toujours b = a * 2
afficher(a)
```

```text
Limite atteinte : le calcul de « a » ne finit pas
  --> essai.fe, ligne 2, colonne 14
  |
2 | toujours b = a * 2
  |              ^
  = aide : une formule « toujours » ne peut pas dépendre d'elle-même : a → b → a
```

### Mesures

Relevé du 31 décembre 2026, sur les machines de GitHub. Les réponses des versions comparées sont identiques.

Linux, médiane de cinq essais, du lancement à la fin :

| Programme | Écrit sans `toujours` | Feron 0.14.0 | Feron 0.15.0 |
| --- | --- | --- | --- |
| Trois totaux lus cinquante fois | 54 ms | 5 357 ms | 115 ms |
| Deux cents totaux, un seul change | 324 ms | 334 ms | 12 ms |
| Une donnée change à chaque lecture |  | 67 ms | 67 ms |
| Blocs protégés sur 50 000 articles |  | 1 289 ms | 10 ms |

Windows, médiane de cinq essais, du lancement à la fin :

| Programme | Écrit sans `toujours` | Feron 0.14.0 | Feron 0.15.0 |
| --- | --- | --- | --- |
| Trois totaux lus cinquante fois | 99 ms | 8 829 ms | 244 ms |
| Deux cents totaux, un seul change | 587 ms | 605 ms | 24 ms |
| Une donnée change à chaque lecture |  | 128 ms | 127 ms |
| Blocs protégés sur 50 000 articles |  | 3 283 ms | 21 ms |

- Une formule lue souvent, ou un grand graphe dont peu change, gagne beaucoup : c'est le but.
- Une donnée qui change avant chaque lecture ne gagne rien, et ne perd rien : la formule est refaite à chaque fois.
- Trois totaux recalculés à la main au bon endroit restent plus rapides que trois formules. `toujours` évite d'avoir à
  trouver ce bon endroit, et de l'oublier.

[`mesurer.py`](../site/public/mesures/piliers/mesurer.py) et ses programmes refont ces mesures ;
`feron/outils/refaire_les_mesures.py` y ajoute la comparaison sur des factures.

## `tout ou rien`

```feron
stock = {"cahier": 10, "règle": 3}
essayer:
    tout ou rien:
        stock["cahier"] -= 5
        stock["règle"] -= 4
        exige stock["règle"] >= 0, "stock insuffisant"
sauf ErreurContrat comme e:
    afficher(e, stock)
```

```text
stock insuffisant {"cahier": 10, "règle": 3}
```

### En mémoire

Variables, listes, dictionnaires, objets et classes redeviennent ce qu'ils étaient, références partagées comprises.
Écrire ou ajouter un élément ne note que de quoi le défaire ; un tri, une insertion ou une suppression copie la
collection. Avec Python, elle est toujours copiée.

### Un bloc dans un bloc

Un bloc intérieur est un point de sauvegarde. S'il échoue, il s'annule seul, et son erreur se rattrape. S'il réussit,
rien n'est encore définitif : seul le bloc extérieur valide.

```feron
l = []
tout ou rien:
    l.ajouter("gardé")
    tout ou rien:
        l.ajouter("annulé")
        échouer("non")
    sauf:
        afficher("rattrapé", l)
afficher(l)
```

```text
rattrapé ["gardé"]
["gardé"]
```

### Avec une base de données

La bibliothèque [`base`](../bibliotheques/LISEZMOI.md#base) suit le bloc : elle ouvre une vraie transaction à la première requête,
pose des points de sauvegarde pour les blocs intérieurs, puis valide ou annule. SQLite, PostgreSQL, MariaDB et MySQL sont essayés à
chaque changement, coupure de connexion et arrêt brutal compris.

```python
importer base

b = base.ouvrir_base("postgresql://qui:secret@machine/boutique")
tout ou rien:
    b.exécuter("update comptes set solde = solde - ? where nom = ?", [100, "Awa"])
    b.exécuter("update comptes set solde = solde + ? where nom = ?", [100, "Koffi"])
    exige b.lire_une("select solde from comptes where nom = 'Awa'")["solde"] >= 0, "solde insuffisant"
```

### Ce qui est garanti

| Contexte | Garantie |
| --- | --- |
| Mémoire seule | tout, ou rien |
| Mémoire et une base | la base valide d'abord. Si elle refuse, la mémoire est remise |
| Deux bases dans un bloc | refusé : aucune ne sait annuler ce qu'elle a validé |
| Connexion perdue avant la validation | la base annule, la mémoire est remise |
| Connexion perdue pendant la validation | `ErreurIncertaine` : la base a peut-être tout gardé. Relisez-la |
| Un autre programme écrit au même endroit | `ErreurConflit` : `transactions.rejouer(f)` recommence le bloc |
| MariaDB et MySQL : créer ou changer une table | ces bases valident d'elles-mêmes ; Feron le signale par une erreur |
| Un fichier, un affichage, une requête envoyée | **rien ne revient** |

### Un paiement, un SMS, un e-mail

Aucune annulation ne rattrape un paiement parti. Le module `transactions` et la bibliothèque
[`envois`](../bibliotheques/LISEZMOI.md#envois) donnent trois réponses.

| Besoin | Outil |
| --- | --- |
| N'agir qu'une fois tout validé | `transactions.après_validation(f)` |
| Défaire une action déjà faite, si le bloc échoue | `transactions.compenser(f)` : de la dernière à la première |
| Ne perdre ni répéter un envoi, même si le programme s'arrête | la boîte d'envoi |

```feron
importer transactions

fonction réserver(échec):
    tout ou rien:
        afficher("billet réservé")
        transactions.compenser(fonction(): afficher("billet rendu"))
        transactions.après_validation(fonction(): afficher("confirmation envoyée"))
        si échec:
            échouer("hôtel complet")

réserver(faux)
essayer:
    réserver(vrai)
sauf comme e:
    afficher(e)
```

```text
billet réservé
confirmation envoyée
billet réservé
billet rendu
hôtel complet
```

La boîte d'envoi range la demande dans la même transaction que les données, puis l'envoie avec une clé unique, à donner au
service pour qu'il ne la fasse pas deux fois. Un envoi resté sans réponse devient « incertain » : le programme demande au
service ce qu'il a reçu, puis tranche. Exemple complet : [virements](../applications/virements/LISEZMOI.md).

### Plusieurs opérations à la fois

Un programme Feron n'exécute qu'une instruction à la fois, et une tâche de `parallèle` reçoit une copie : en mémoire, deux
blocs ne se gênent jamais. Entre deux programmes, la base isole. `ouvrir_base(…, isolation="sérialisable")` demande le
degré le plus strict ; `attente` borne le temps passé devant un verrou.

`attendre` est refusé dans un bloc.

## Les trois ensemble

```feron
compte = {"crédit": 500000, "débit": 0}
toujours solde = compte["crédit"] - compte["débit"]

fonction retirer(montant):
    tout ou rien:
        compte["débit"] += montant parce que f"retrait de {montant}"
        exige solde >= 0, f"il manquerait {-solde}"

retirer(100000)
essayer:
    retirer(900000)
sauf ErreurContrat comme e:
    afficher("Refusé :", e)
pourquoi solde
```

```text
Refusé : il manquerait 500000
solde vaut 400000, ligne 2 : toujours solde = compte["crédit"] - compte["débit"]
├─ compte["crédit"] valait 500000, ligne 1
└─ compte["débit"] valait 100000, ligne 6 : compte["débit"] += montant, parce que « retrait de 100000 »
   ├─ compte["débit"] valait 0, ligne 1
   └─ montant valait 100000, valeur donnée, ligne 9 : retirer(100000)
```

| Question | Réponse |
| --- | --- |
| Que vaut une formule pendant un bloc ? | ce que donnent les valeurs du moment : `exige solde >= 0` voit la modification |
| Et après une annulation ? | ce que donnent les valeurs remises ; un résultat gardé pendant le bloc est oublié |
| Que voit `pourquoi` après une validation ? | les changements du bloc, avec leurs lignes et leurs justifications |
| Et après une annulation ? | l'histoire d'avant le bloc |
| Dans quel ordre un bloc réussi se termine-t-il ? | le corps, la base, puis les actions d'`après_validation` |
| Et un bloc raté ? | la base, les compensations, puis la mémoire |

## Preuves

| Capacité | Code | Essais |
| --- | --- | --- |
| Justifications, réponses en clair et en données | `src/raisons/` | `tests/piliers.rs` |
| Mémoire des formules | `src/formules.rs` | `tests/piliers.rs`, dont 600 programmes au hasard |
| Journal et participants | `src/retour.rs`, `src/transactions.rs` | `tests/piliers.rs`, `tests/vivant.rs` : 3 000 suites de gestes au hasard |
| Bases de données, boîte d'envoi | `bibliotheques/base`, `bibliotheques/envois` | `bibliotheques/tests`, `outils/essayer_bases.py` |
| Exemples de cinq métiers | `exemples/metiers` | comparés à leur résultat à chaque changement |
