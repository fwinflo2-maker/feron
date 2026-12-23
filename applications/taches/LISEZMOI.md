# Tâches

Les tâches d'une équipe, au terminal et par un service web qui partagent la même base.
Cette application montre les [bibliothèques officielles](../../bibliotheques/LISEZMOI.md)
ensemble. Il faut Python, joint à l'installateur de Feron, et rien d'autre.

    feron installer
    feron taches.feron ajouter "Appeler Awa" --priorité 1 --échéance 2026-03-14
    feron taches.feron lister
    feron taches.feron servir

Le service demande un jeton, donné par la variable `TACHES_JETON`. Sans elle, il en
fabrique un pour la séance et l'affiche.

| Demande | Effet |
| --- | --- |
| `GET /sante` | dit si le service et sa base répondent, sans jeton |
| `GET /taches?faites=non` | liste, les plus urgentes d'abord, 100 au plus |
| `POST /taches` | ajoute `{"titre": ..., "priorité": 1 à 3, "échéance": "2026-03-14"}` |
| `GET /taches/1` | une tâche |
| `POST /taches/1/terminer` | la marque comme faite |
| `DELETE /taches/1` | l'efface |

| Fichier | Rôle |
| --- | --- |
| `service/modeles.feron` | ce qu'une tâche accepte |
| `service/stockage.feron` | la base, seul endroit qui connaît les tables |
| `service/api.feron` | le service web |
| `service/terminal.feron` | les commandes |
| `tests/` | parcours complet, refus, partage de la base |

Réglages : `TACHES_BASE`, `TACHES_PORT`, `TACHES_JETON`, ou les options du même nom sauf
pour le jeton. Limites : un seul jeton pour toute l'équipe, et un serveur fait pour
travailler, pas pour être exposé à Internet.
