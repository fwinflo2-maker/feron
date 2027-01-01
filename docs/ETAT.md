# État du projet

Relevé du 1er janvier 2027, pour la version 0.16.2. La
colonne « version » donne celle où la capacité arrive ; « oui » : déjà dans la
0.4.0.

Statuts : **opérationnel** (employé et testé), **partiel** (marche, avec un manque
qui compte), **en développement**, **expérimental**, **bloqué** (attend quelque
chose d'extérieur), **non implémenté**.

## Langage et moteur

| Domaine | Statut | Version | Manque principal |
| --- | --- | --- | --- |
| Syntaxe, classes, modules, erreurs | opérationnel | oui | |
| Vocabulaire de la 0.5 | expérimental | 0.5.0 | retours de personnes qui apprennent |
| Modèle objet (attributs, visibilité, interfaces) | expérimental | 0.5.0 | références faibles, classes génériques |
| `toujours`, `pourquoi`, `tout ou rien` | opérationnel | oui | `tout ou rien` ne couvre ni les fichiers ni Python |
| `parce que`, `en clair`, `en données`, module `explications` | expérimental | 0.15.0 | essais avec des personnes du métier ; voir [Les trois instructions](PILIERS.md) |
| Bases de données et boîte d'envoi dans `tout ou rien` | expérimental | 0.15.0 | emploi réel ; ces bibliothèques passent par Python |
| Types progressifs | expérimental | 0.5.0 | fonctions asynchrones |
| `fiche` : données et règles | prototype | 0.5.0 | essais avec des personnes, voir [Langue](LANGUE.md) |
| `énumération`, `selon`, `à défaut` | expérimental | 0.14.0 | essais avec des personnes ; [pourquoi](INSUFFISANCES.md) |
| Fichiers COBOL, module `cobol` | expérimental | 0.6.0 ; `REDEFINES` : 0.8.0 | essayer sur de vrais fichiers ; voir [Feron Métier](METIER.md) |
| Nombre décimal exact, module `métier` | expérimental | 0.5.0 | états, piste d'audit ; voir [Feron Métier](METIER.md) |
| Contrats | expérimental | 0.5.0 | détecter une condition qui modifie quelque chose |
| Mémoire, ramasseur de cycles | opérationnel | 0.5.0 | un cercle qui passe par Python attend la fin du programme |
| Limites de ressources (`--tours`, `--mémoire`) | expérimental | 0.5.0 | ce ne sont pas des barrières du système |
| Moments, chemins, ensembles, accents | opérationnel | 0.5.0 | |
| Fuseaux horaires, module `dates` | expérimental | 0.6.0 | essayé sous Windows, Linux et macOS ; navigateur à faire |
| Rejeu | expérimental | 0.5.0 | fichiers lus, Python |
| Réseau sans Python, module `réseau` : HTTP, HTTPS, téléchargement, petit serveur | expérimental | 0.6.0 | essayé sous Windows, Linux et macOS ; service en HTTPS à faire |
| Tâches sur plusieurs cœurs, module `parallèle` | expérimental | 0.6.0 | tâches longues qui dialoguent, bibliothèques Python |
| Forme intermédiaire | opérationnel | 0.6.0 | accélérée dans la 0.16.1 ; le rapport de ventes n'atteint pas l'objectif ; voir [Performances](PERFORMANCES.md) |
| Compilation native | non implémenté | | voir [Performances](PERFORMANCES.md) |

## Outils

| Domaine | Statut | Version | Manque principal |
| --- | --- | --- | --- |
| Vérification | opérationnel | oui | |
| Mise en page, tests, diagnostic | opérationnel | 0.5.0 | couverture de code |
| Serveur de langage | opérationnel | 0.5.0 | renommage : suivre les valeurs d'un dictionnaire |
| Traduction depuis Python, `feron depuis-python` | expérimental | 0.16.0 | générateurs, `:=` ; l'essayer sur les programmes d'autres personnes |
| Outils pour assistants, `feron agent` | expérimental | 0.16.0 | mesurer de vrais assistants avec le [banc](BANC_ASSISTANTS.md), écrit mais pas encore employé |
| Bibliothèques d'autres langages | expérimental | 0.14.0 | dépendances de Maven et de NuGet ; voir [Autres langages](AUTRES_LANGAGES.md) |
| Extension VS Code | expérimental | 0.8.0 | essayée dans VS Code 1.151 sous Windows, Linux et macOS (17 essais) ; la 0.5.0 reste à envoyer sur la place de marché ; pas encore employée par d'autres personnes |
| Paquets et catalogue | opérationnel | oui ; catalogue : 0.8.0 ; mise à jour : 0.11.0 | pas de signature d'auteur |
| Bibliothèques officielles | expérimental | 0.5.0 | employées par une seule application ; voir [Bibliothèques](BIBLIOTHEQUES.md) |
| Rechargement à chaud, profileur | expérimental | 0.5.0 | employés par leurs seuls essais |
| Concepteur visuel | prototype | 0.5.0 | listes, conditions, composants du programme |
| Débogueur | opérationnel | 0.5.0 | essayé dans VS Code 1.151 et sur trois applications du dépôt ; un seul fil, et rien des appels qui traversent Python |
| [Feron IDE](IDE.md) | opérationnel sous Windows | 0.6.0 | macOS et Linux ; retours d'autres personnes |

## Domaines d'application

| Domaine | Aujourd'hui | Avec quoi |
| --- | --- | --- |
| Commandes et automatisation (**prioritaire**) | opérationnel | Feron seul |
| Données : CSV, JSON (complément) | opérationnel | Feron seul ; NumPy et pandas pour les gros volumes |
| Serveur web (complément) | expérimental | [Atlas](ATLAS.md) ; `web` pour un petit service |
| Application de bureau | prototype | [Feron UI](ECRAN.md), Windows seulement, lecteurs d'écran à essayer avec des personnes ; `fenetres` pour un petit outil |
| Pages web interactives | non implémenté | l'interpréteur tourne dans le navigateur, sans accès à la page |
| Système, embarqué | non implémenté | hors du domaine visé |

Applications de référence : [`depenses`](../applications/depenses/LISEZMOI.md), avec Feron
seul, et [`taches`](../applications/taches/LISEZMOI.md), avec les bibliothèques officielles.

## Fabrication et distribution

| Domaine | Statut | Remarque |
| --- | --- | --- |
| Windows, Linux | opérationnel | fabriqués et essayés par l'intégration continue |
| macOS | opérationnel | tests réussis ; archives de la 0.6.0 pour puce Apple et processeur Intel, sans signature |
| Intégration continue | opérationnel | Windows, Linux et macOS à chaque envoi |
| Inventaire des composants, sommes de contrôle | opérationnel | joints à chaque version depuis la 0.5.0 |
| Signature Windows et macOS | bloqué | demande des certificats payants |
| Avis de failles | opérationnel | `cargo audit` et `npm audit` passent à chaque vérification sur GitHub ; rien trouvé le 24 décembre 2026 |

## Communauté

| Domaine | Statut |
| --- | --- |
| Guide de contribution, code de conduite, sécurité, modèles, FER | publiés |
| Signalement privé de failles | bloqué : à activer dans les réglages du dépôt GitHub |
| Contributeurs extérieurs | aucun à ce jour ; rien n'est annoncé qui dise le contraire |

## Risques

1. **Un seul mainteneur.** Toute la connaissance tient à une personne.
2. **Ramasseur de cycles récent** : essayé par des graphes au hasard, pas encore par des mois d'usage.
3. **Deux fichiers à garder ensemble** : la commande et le pont Python.
4. **Binaires non signés** : l'avertissement du système décourage un débutant.
