# Catalogue des paquets Feron

Un fichier par paquet écrit en Feron. Il dit où est le code et quelle version a été relue :

```
nom = geo
adresse = https://github.com/quelquun/geo
version = 1.0
empreinte = le commit Git complet
description = Ce que fait le paquet, en une phrase.
```

`#dossier` à la fin de l'adresse désigne un dossier du dépôt.

## Proposer un paquet

1. `feron paquet nouveau geo` crée un paquet ; publiez-le dans un dépôt Git.
2. Ajoutez ici `geo.txt`. L'empreinte est celle que montre `git rev-parse HEAD`.
3. Ouvrez une demande de fusion.

Un contrôle installe chaque paquet et vérifie son nom et sa version. Puis une personne relit le code :
rien n'entre sans elle. Une nouvelle version suit le même chemin, avec une nouvelle empreinte.

L'empreinte protège d'un dépôt modifié après la relecture. Elle ne dit pas que le code est sans défaut.

Une bibliothèque Python n'a pas sa place ici : `feron installer` la prend sur pypi.org.
