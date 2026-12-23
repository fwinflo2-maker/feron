# Démarrer un projet

Les commandes marquées * demandent Feron 0.5.0 ou plus.

    feron nouveau boutique       crée le dossier et un premier programme
    feron boutique/principal.fe
    feron verifier               cherche les erreurs sans exécuter
    feron verifier --types  *    compare aussi les types écrits
    feron tester            *    exécute les tests
    feron formater          *    met les fichiers en page
    feron diagnostic        *    examine l'installation, sans rien changer

## Rangement conseillé

    boutique/
        boutique.fe           le programme à lancer, le plus court possible
        ventes/                  les modules, importés par « depuis ventes importer panier »
        tests/test_panier.fe  les tests
        dependances.txt          bibliothèques Python, si besoin

Un fichier de `tests/` importe les modules du projet comme le fait le programme
principal.

## Écrire un test

```
importer attentes
depuis ventes importer panier


fonction test_total():
    attentes.égal(panier.total([2, 3]), 5)


fonction test_prix_négatif():
    attentes.échoue(fonction(): panier.total([-1]), ErreurContrat)
```

`feron tester` lance chaque fichier `test_….fe` dans son propre processus.
Un fichier qui se bloque est arrêté après 60 secondes (`--délai`), et les autres
continuent. `--seulement total` choisit les tests d'après leur nom.

## Un exemple complet

[`applications/depenses`](../applications/depenses/LISEZMOI.md) est une
application entière : arguments, réglages, fichiers, import et export CSV, tests.
