# Bibliothèques

## Cinq niveaux

| Niveau | Contenu | Où | Règle d'entrée |
| --- | --- | --- | --- |
| A. Cœur | syntaxe, types, erreurs | `feron/src` | la sémantique en dépend |
| B. Modules fournis | `fichiers`, `chemins`, `données`, `dates`, `textes`, `ensembles`, `hasard`, `maths`, `attentes`, `programme`, `motifs`, `métier`, `parallèle`, `réseau`, `écran` | dans l'exécutable | utile à la plupart des programmes, sans Python, sans dépendance |
| C. Bibliothèques officielles | `validation`, `journal`, `commandes`, `base`, `envois`, `client_http`, `canaux`, `fenetres` | `bibliotheques/` | un besoin précis ; s'installe avec `feron paquet` |
| D. Cadres officiels | `web` ; `commandes` joue ce rôle pour le terminal | `bibliotheques/` | réunit des bibliothèques C, chacune restant utilisable seule |
| E. Communauté | vos paquets | n'importe quel dépôt Git | aucune : pas d'accord à demander |

Une dépendance ne va que vers le même niveau ou vers le bas, jamais en rond :

```mermaid
flowchart LR
    web --> validation
    web --> journal
    commandes --> validation
    base --> sqlite["sqlite3 (Python)"]
    client_http --> http["http.client, ssl (Python)"]
    canaux --> socket["socket, http.server (Python)"]
    fenetres --> tk["tkinter (Python)"]
    web --> wsgi["wsgiref (Python)"]
```

« Python » désigne ici sa bibliothèque standard, jointe à l'installateur de Feron.
Aucune bibliothèque officielle ne télécharge autre chose.

Le module fourni `réseau` fait sans Python l'essentiel de `client_http`, qui reste là pour
les programmes écrits avec la 0.5.

## État

Toutes sont **expérimentales** : en version 0.1, employées par une seule
application. Elles demandent Feron 0.5.0 ou plus.

| Bibliothèque | Fait | Ne fait pas |
| --- | --- | --- |
| `validation` | textes, nombres, dates, choix, listes, objets imbriqués, règles entre champs, toutes les fautes d'un coup | adresses de courriel internationales |
| `journal` | niveaux, détails nommés, contexte, texte ou JSON, rotation, secrets masqués | plusieurs programmes sur un même fichier ; masquer un secret écrit dans le message lui-même |
| `commandes` | sous-commandes, options, variables d'environnement, aide, codes de sortie | complétion du terminal, commandes imbriquées |
| `base` | SQLite, PostgreSQL, MariaDB et MySQL : valeurs à part, transactions qui suivent `tout ou rien`, migrations | réserve de connexions, ORM, transaction répartie sur deux bases |
| `envois` | boîte d'envoi : une action extérieure part une fois les données validées, avec une clé | appeler le service, choisir quand réessayer |
| `client_http` | JSON, délais, tailles, redirections, certificats, connexion gardée | HTTP/2, serveur mandataire, lecture au fil de l'eau, asynchrone |
| `canaux` | WebSocket, client et serveur : textes, octets, sondes, origines, limites | compression, sous-protocoles, grand nombre de canaux (un fil chacun, 100 par défaut) |
| `fenetres` | champs, choix, listes, boutons, erreurs montrées | menus, images, mise en page libre, aspect du système sous Linux |
| `web` | routes, corps vérifié, enveloppes, jeton, erreurs, journal, essais sans réseau | sessions, comptes, fichiers statiques, HTTPS |

## Conventions

- **Noms** en français, accents compris. Une fonction porte un verbe (`ouvrir_base`),
  une classe un nom. Jamais le nom d'une fonction du langage : `un_texte`, pas `texte`.
- **Import** : `importer validation`, puis `validation.un_texte()`.
- **Valeurs** : l'indispensable d'abord, le reste par son nom avec une valeur par
  défaut sûre. Les durées sont en secondes, les tailles en octets.
- **Erreurs** : une donnée refusée descend d'`ErreurValeur` ; un refus du monde
  extérieur (disque, réseau, base) descend d'`ErreurFichier`. Un programme peut donc
  traiter les deux sans connaître la bibliothèque. Une erreur de Python ne sort pas
  sans être traduite, sauf défaut.
- **Absence** : `rien` pour « il n'y en a pas » (`lire_une`), une erreur pour « ça a échoué ».
- **Ressources** : tout ce qui s'ouvre s'emploie avec `avec`.
- **Heures** : `dates` donne l'heure locale ; `journal` écrit en temps universel, avec `Z`.
- **Asynchrone** : ces bibliothèques attendent la réponse. `web` traite chaque demande
  dans un fil, ce qui permet d'attendre plusieurs réponses, pas de calculer plus vite.

## Versions

- Les bibliothèques officielles d'un même dépôt vont ensemble : prenez-les à la même
  version. `feron paquet` refuse d'en mélanger deux.
- `paquets.txt` et `paquets.verrou` gardent le commit exact.
- Une version mineure peut changer une API avant la 1.0, à condition de le dire dans
  [les nouveautés](../NOUVEAUTES.md). Le retrait suit [la règle commune](PUBLICATION.md).

Installer depuis le dépôt de Feron, dès qu'elles y seront :

    feron paquet ajouter https://github.com/fwinflo2-maker/feron.git#bibliotheques/web

## Devenir stable

1. API documentée, exemples exécutés par les tests.
2. Tests de chaque fonction publique, des refus et des limites, sur Windows, Linux et macOS.
3. Employée dans trois programmes réels d'auteurs différents.
4. Relue du point de vue de la sécurité par une autre personne.
5. API inchangée pendant deux versions mineures.

La 1 et la 2 sont en bonne voie ; la 3 et la 4 ne sont pas commencées.

## Bibliothèque standard : ce qui manque

| Domaine | Aujourd'hui | Priorité |
| --- | --- | --- |
| Texte | recherche, remplacement, découpage, casse Unicode, expressions régulières (`motifs`), accents et tri à la française (`textes`) | règles de tri d'autres langues |
| Collections | listes, tuples, dictionnaires ordonnés, `ensembles` | files, tas |
| Dates | jours, mois, moments, durées, heure locale et universelle ; fuseaux horaires | règles des fuseaux dans le navigateur |
| Fichiers | texte, dossiers, parcours, copie, remplacement sûr, date de modification, `chemins` | octets |
| Maths | usuelles, moyenne, médiane, écart type | corrélation, quartiles |
| Tests | attentes, résultats, délai | tests de propriétés, préparation commune |

## Études

**PostgreSQL et MariaDB.** Pas maintenant : il faudrait un pilote Python à installer,
et un serveur pour l'essayer dans l'intégration continue.
Si le besoin vient, une bibliothèque par base avec les mêmes verbes que `base`
(`lire`, `exécuter`, `transaction`), plutôt qu'une couche qui cache les différences.

**Interfaces web.** Feron convient au serveur, avec une page écrite en HTML et
JavaScript. L'interpréteur tourne dans le navigateur (0,7 Mo), mais n'accède pas à
la page. Un cadre d'interface en Feron n'aurait d'intérêt qu'avec cet accès : prototype
à faire avant toute décision.

**Applications de bureau.**

| Voie | Pour | Contre |
| --- | --- | --- |
| Tkinter, par Python | déjà là, simple | aspect daté ; absent de certains Linux |
| Qt, par PySide6 | complet, portable | plus de 100 Mo, licence à respecter |
| Page web locale servie par `web` | rien à installer, mêmes outils que le web | pas une vraie fenêtre |
| Moteur graphique propre à Feron | contrôle | des années de travail : écarté |

Choix : `fenetres`, sur Tkinter, pour un petit outil ; une page locale pour des données.

**Tâches asynchrones.** `asynchrone` et `attendre` s'appuient sur `asyncio`, qui a déjà
l'annulation, les délais et la coordination. Une bibliothèque de plus ne ferait que
renommer : écartée pour l'instant.
