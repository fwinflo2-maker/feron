# FER-0002 : le réseau, sans Python

- Auteur : Winamou Florent
- Statut : prototype fonctionnel, à l'essai (expérimental)

## Problème

Interroger un service web demandait Python. Un programme sans autre besoin que
celui-là démarrait donc un second langage, et ne marchait pas sans lui.

HTTP peut s'écrire dans le noyau. Le chiffrement, non : une faute y passe
inaperçue et met en danger ceux qui s'en servent.

## Proposition

Un module fourni, `réseau`, en deux parties.

- **HTTP** est écrit dans le noyau, avec la seule bibliothèque standard de Rust :
  client, téléchargement, petit serveur.
- **HTTPS** vient d'un paquet séparé, `feron/https`, que la commande branche par
  `monde.rs`, comme le moteur graphique. Le noyau connaît une fonction qui protège
  une connexion, et rien d'autre.

| Système | Chiffrement | Paquets extérieurs |
| --- | --- | --- |
| Windows | celui de Windows (`schannel`) | 1 |
| Linux, macOS | `rustls` et `ring`, avec les certificats du système | une dizaine |

Un certificat refusé arrête l'échange. Aucune option ne passe outre.

## Compatibilité

Rien ne change pour un programme existant. Un fichier `réseau.fe` du projet garde la
priorité, comme pour les autres modules.

## Coût

- Les premiers paquets extérieurs de la commande. Ils figurent dans l'inventaire de
  chaque version, et la vérification des failles connues les couvre.
- Une construction sans l'option `https` reste sans dépendance ; elle refuse alors
  les adresses `https://`, sans se rabattre sur `http://`.
- Fabriquer la commande sous Linux et macOS demande un compilateur C, pour `ring`.
- `ring` n'a pas d'échange de clés à l'épreuve d'un ordinateur quantique. `rustls` conseille
  `aws-lc-rs` pour cette raison ; il est plus lourd à construire. À revoir avant de déclarer
  le module stable.

## Autres solutions

Tout écrire nous-mêmes : dangereux. OpenSSL partout : une bibliothèque de plus à
livrer et à tenir à jour sous Windows. Appeler `curl` : absent de certains
ordinateurs, et ses erreurs changent d'une version à l'autre.

## Comment saurons-nous que c'était une bonne idée ?

Les essais contre de vrais sites, dont ceux aux certificats volontairement mauvais,
passent sur les trois systèmes. Une application du dépôt n'emploie plus Python pour
son réseau.
