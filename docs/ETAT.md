# État du projet

Relevé du 23 décembre 2026, sur la branche de développement. La version publiée
est la 0.4.0 ; la colonne « publié » dit ce qui s'y trouve déjà.

Statuts : **opérationnel** (employé et testé), **partiel** (marche, avec un manque
qui compte), **en développement**, **expérimental**, **bloqué** (attend quelque
chose d'extérieur), **non implémenté**.

## Langage et moteur

| Domaine | Statut | Publié | Manque principal |
| --- | --- | --- | --- |
| Syntaxe, classes, modules, erreurs | opérationnel | oui | |
| `toujours`, `pourquoi`, `tout ou rien` | opérationnel | oui | `tout ou rien` ne couvre ni les fichiers ni Python |
| Types progressifs | expérimental | non | types d'éléments (`liste[entier]`), unions, attributs |
| Contrats | expérimental | non | détecter une condition qui modifie quelque chose |
| Mémoire | partiel | oui | les cycles attendent la fin du programme |
| Limites de ressources | partiel | en partie | mémoire totale |
| Rejeu | expérimental | non | fichiers lus, Python |
| Forme intermédiaire, compilation native | non implémenté | | voir [Performances](PERFORMANCES.md) |

## Outils

| Domaine | Statut | Publié | Manque principal |
| --- | --- | --- | --- |
| Vérification | opérationnel | oui | |
| Mise en page, tests, diagnostic | opérationnel | non | couverture de code |
| Serveur de langage | opérationnel | non | renommage dans plusieurs fichiers |
| Extension VS Code | en développement | non | essayée avec un éditeur factice et le vrai serveur, pas encore dans VS Code |
| Paquets | partiel | oui | pas de registre ni de signature |
| Bibliothèques officielles | expérimental | non | employées par une seule application ; voir [Bibliothèques](BIBLIOTHEQUES.md) |
| Débogueur, profileur, inspection | non implémenté | | |

## Domaines d'application

| Domaine | Aujourd'hui | Avec quoi |
| --- | --- | --- |
| Commandes et automatisation (**prioritaire**) | opérationnel | Feron seul |
| Données : CSV, JSON (complément) | opérationnel | Feron seul ; NumPy et pandas pour les gros volumes |
| Serveur web (complément) | partiel | `web`, expérimental ; Flask, par le pont Python |
| Application de bureau | partiel | `fenetres`, expérimental, pour un petit outil ; sinon une bibliothèque Python |
| Pages web interactives | non implémenté | l'interpréteur tourne dans le navigateur, sans accès à la page |
| Système, embarqué | non implémenté | hors du domaine visé |

Applications de référence : [`depenses`](../applications/depenses/LISEZMOI.md), avec Feron
seul, et [`taches`](../applications/taches/LISEZMOI.md), avec les bibliothèques officielles.

## Fabrication et distribution

| Domaine | Statut | Remarque |
| --- | --- | --- |
| Windows, Linux | opérationnel | fabriqués et essayés par l'intégration continue |
| macOS | partiel | fabrication prête ; archives de la 0.4.0 à compléter |
| Intégration continue | opérationnel | les ajouts de cette branche n'ont pas encore tourné sur GitHub |
| Inventaire des composants, sommes de contrôle | en développement | écrits, essayés en local pour l'inventaire, à confirmer à la prochaine version |
| Signature Windows et macOS | bloqué | demande des certificats payants |
| Avis de failles | en développement | `npm audit` lancé le 23 décembre 2026 : rien trouvé ; `cargo audit` ajouté, jamais encore lancé |

## Communauté

| Domaine | Statut |
| --- | --- |
| Guide de contribution, code de conduite, sécurité, modèles, FER | écrits, visibles quand la branche sera publiée |
| Signalement privé de failles | bloqué : à activer dans les réglages du dépôt GitHub |
| Contributeurs extérieurs | aucun à ce jour ; rien n'est annoncé qui dise le contraire |

## Risques

1. **Un seul mainteneur.** Toute la connaissance tient à une personne.
2. **Cycles non libérés** dans un programme qui dure.
3. **Deux fichiers à garder ensemble** : la commande et le pont Python.
4. **Binaires non signés** : l'avertissement du système décourage un débutant.
