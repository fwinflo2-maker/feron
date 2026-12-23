# Suivi de dépenses

Application de référence : un vrai petit logiciel écrit entièrement en Feron, sans
bibliothèque Python. Il faut une version de Feron postérieure à la 0.4.0, pour les
modules `programme` et `attentes`, les contrats et `fichiers.remplacer`.

    feron depenses.feron importer exemple.csv
    feron depenses.feron ajouter 12,50 Courses "marché"
    feron depenses.feron budget Courses 20000
    feron depenses.feron bilan 2026-03
    feron depenses.feron aide

## Organisation

| Fichier | Rôle |
| --- | --- |
| `depenses.feron` | trois lignes : lit les arguments, rend le code de sortie |
| `suivi/commandes.feron` | comprend la commande et appelle le reste |
| `suivi/registre.feron` | données et fichier ; n'affiche rien |
| `suivi/rapports.feron` | textes montrés ; ne change rien |
| `suivi/argent.feron` | montants, en centimes entiers |
| `suivi/reglages.feron` | réglages et valeurs par défaut |
| `tests/` | `feron tester` |

`depenses.json`, facultatif : `{"registre": "2026.json", "devise": "€", "séparateur": ";"}`.

## Choix

- **Une somme est exacte.** Un montant est un nombre entier de centimes.
- **Une coupure ne perd rien.** Le registre est remplacé d'un coup.
- **Un fichier abîmé n'est jamais écrasé.** L'application s'arrête et le dit.
- **Un import est complet ou nul**, avec le numéro de la ligne fautive.
- **0, 1 ou 2** : réussi, refusé, commande mal écrite.

## Limites

Une seule personne à la fois : deux commandes lancées au même instant peuvent
perdre l'une des deux écritures. Le registre entier est relu à chaque commande.
Les données ne sont pas chiffrées.
