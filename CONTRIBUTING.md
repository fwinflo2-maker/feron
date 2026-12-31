# Contribuer à Feron

Merci de votre intérêt. *English is fine in issues.*

## Sans écrire de code

Un message d'erreur qui ne vous a pas aidé est un défaut : signalez-le avec le
programme et ce que vous attendiez. Un exemple, une correction du guide ou un
retour d'enseignant comptent autant qu'une fonction.

## Ce que l'auteur du langage ne peut pas faire seul

Huit critères de la [feuille de route](docs/FEUILLE_DE_ROUTE.md) demandent d'autres personnes. Vous pouvez en
faire avancer un en quelques minutes :

- [refaire les mesures](https://github.com/fwinflo2-maker/feron/issues/new?template=mesures.yml) sur votre machine, même si Feron y perd ;
- [montrer un programme ou un projet](https://github.com/fwinflo2-maker/feron/issues/new?template=projet.yml) qui emploie Feron, une de ses bibliothèques ou son extension.

## Préparer sa machine

Il faut Rust stable. Python 3.9 ou plus sert au pont (3.10 et 3.13 sont essayés), Node 24 au site et à
l'extension.

    git clone https://github.com/fwinflo2-maker/feron
    cd feron/feron
    cargo test --workspace --exclude feron-python

[Architecture](docs/ARCHITECTURE.md) dit où se trouve chaque chose.

## Avant de proposer

    cargo fmt --all
    cargo clippy --workspace --all-targets -- -D warnings
    cargo test --workspace --exclude feron-python

- Un défaut corrigé a un test qui échouait avant.
- Une optimisation donne ses mesures : programme, machine, avant, après, nombre
  d'essais. Voir [Performances](docs/PERFORMANCES.md).
- Le code, les messages et les commits sont en français simple.
- Pas de nouvelle dépendance dans le noyau.
- Un changement du langage passe d'abord par une
  [FER](docs/GOUVERNANCE.md).

## Bons premiers sujets

- une méthode ou un message manquants dans la bibliothèque fournie ;
- un exemple dans `feron/exemples`, avec son fichier `.attendu` ;
- une description plus claire dans l'aide au survol (`src/serveur.rs`).

Votre contribution est placée sous la licence du projet (MIT).
