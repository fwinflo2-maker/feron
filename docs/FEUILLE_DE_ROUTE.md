# Feuille de route

Cinq générations, sans date. Plusieurs avancent ensemble ; aucune n'est terminée.
Les textes, les états et les critères montrés sur le site sont dans
[`site/lib/generations.ts`](../site/lib/generations.ts) : c'est là qu'on les change.
Cette page garde les preuves et l'ordre du travail.

| Génération | État | Pourquoi |
| --- | --- | --- |
| 1. Consolidation | en cours | langage complet et testé, syntaxe pas encore figée |
| 2. Autonomie | partiellement réalisé | modules courants et réseau sans Python, le réseau encore expérimental |
| 3. Innovation | partiellement réalisé | trois capacités publiées ; plusieurs cœurs à titre expérimental, pas de compilation |
| 4. Écosystème | en cours | outils écrits, publiés dans la 0.5.0 ; extension VS Code publiée le 25 décembre 2026 ; aucun contributeur extérieur |
| 5. Compétition internationale | en recherche | un relevé élargi à 26 programmes, mesuré sur Linux et Windows ; aucun domaine établi |

## Changer un état

- **Terminé** demande tous les critères de la génération, et ce dont elle dépend.
- Un critère ne passe à « rempli » qu'avec une preuve publique : un test, une
  mesure ou un fichier de la version publiée.
- Ce qui est dans une branche est « en développement », même si tout marche.
- Pas de pourcentage : les critères n'ont pas le même poids.

## Matrice

Relevé du 31 décembre 2026. La colonne « version » donne la première version
qui contient le travail. La dernière à télécharger est la 0.16.2.

| Objectif | État | Preuve | Version | Reste à faire | Dépend de |
| --- | --- | --- | --- | --- | --- |
| **1. Consolidation** | | | | | |
| Langage de base | terminé | `tests/langage.rs`, `instructions.rs`, `nouveautes.rs` | 0.3.0 | rien pour ce périmètre | |
| Erreurs situées | terminé | `src/erreurs.rs`, `tests/langage.rs` | 0.1.0 | mesurer l'aide apportée | |
| Vérification sans exécuter | terminé | `tests/verification.rs` | 0.4.0 | | |
| Tests sur trois systèmes | terminé | GitHub Actions, commit `d2ab33c` | 0.4.0 | relancer à chaque version | |
| Syntaxe stable | gelée | `docs/grammaire.ebnf`, `tests/gel.rs`, `tests/syntaxe-gelee.ebnf` | 0.14.0 | la tenir jusqu'à la version 1 | |
| Vocabulaire de la 0.5 | en cours, expérimental | `src/vocabulaire.rs`, `tests/objets.rs`, `VOCABULAIRE.md` | 0.5.0 | l'essayer avec des débutants, puis geler | |
| Modèle objet | en cours, expérimental | `src/modele.rs`, `tests/objets.rs`, trois applications | 0.5.0 | références faibles, classes génériques | |
| Comportements spécifiés | en cours | `tests/conformite.txt` : un programme ou un essai nommé par règle de `GRAMMAIRE.md` | 0.5.0 | tenir la page complète | syntaxe stable |
| Non-régression entre versions | en cours | `tests/anciens` : les programmes livrés de la 0.3.0 à la 0.14.0 | 0.5.0 | y ajouter ceux de chaque version | |
| Politique de compatibilité | partiel | `docs/PUBLICATION.md`, `tests/anciens` | 0.5.0 | des programmes venus d'autres personnes | non-régression |
| Mémoire des programmes longs | en cours | `src/ramasseur.rs`, `tests/memoire.rs` | 0.5.0 | cercles qui passent par Python | |
| Archives macOS | terminé | `feron-0.6.0-macos-arm64.tar.gz` et `macos-x64` dans la version publiée | 0.5.0 | refaire à chaque version ; la 0.4.0 n'en a pas | machines GitHub |
| Signature des programmes | bloqué | aucune étape de signature dans `publier.yml` | | certificats payants | budget |
| Sommes et inventaire | en cours | `publier.yml`, `outils/inventaire.py` | 0.5.0 | refaire à chaque version | |
| **2. Autonomie** | | | | | |
| Fichiers, JSON, CSV, dates, hasard, maths | terminé | `tests/fournis.rs` | 0.4.0 | étendre, voir ci-dessous | |
| Paquets Feron | partiel | `src/paquets.rs` | 0.4.0 | signature | |
| Catalogue de paquets | terminé | `src/catalogue.rs`, `tests/outils.rs`, `catalogue/`, contrôle `catalogue.yml` | 0.8.0 ; mise à jour : 0.11.0 | des paquets d'autres auteurs | |
| Verrou des dépendances | en cours | `src/paquets.rs` | 0.5.0 | retours d'autres personnes | |
| Arguments, environnement | en cours | module `programme` | 0.5.0 | retours d'autres personnes | |
| Client et service web, SQLite | en cours, avec Python | `bibliotheques/` : `http.client`, `ssl`, `wsgiref`, `sqlite3` | 0.5.0 | relecture, autres programmes | |
| Interfaces graphiques (Feron UI) | prototype, expérimental | `feron/ecran/tests`, `tests/ecran.rs`, `applications/gestion` | 0.5.0, Windows | lecteurs d'écran, Linux, macOS | |
| Réseau natif | expérimental | `tests/reseau.rs`, `tests/https.rs`, [FER-0002](propositions/FER-0002-reseau.md) | 0.6.0 ; plusieurs clients : 0.11.0 | service en HTTPS | |
| Date avec heure, chemins, ensembles, accents, statistiques | terminé | `tests/fournis.rs` | 0.5.0 | | |
| Fuseaux horaires | expérimental | `tests/fournis.rs`, `src/zoneinfo.rs` | 0.6.0 | navigateur | |
| Fichiers en octets | réalisé | `tests/fournis.rs` | 0.6.0 | | |
| Fichiers COBOL | expérimental | `src/cobol.rs`, `tests/cobol.rs` | 0.6.0 ; `REDEFINES` : 0.8.0 | de vrais fichiers d'ordinateurs IBM | un fichier réel, sans données privées |
| **3. Innovation** | | | | | |
| `pourquoi`, `toujours`, `tout ou rien` | terminé pour leur périmètre | `tests/vivant.rs`, `tests/piliers.rs`, `bases.yml` | 0.4.0 ; justifications, mémoire des formules et bases : 0.15.0 | emplois par d'autres personnes | |
| Contrats | en cours, expérimental | `tests/outils.rs`, FER-0001 | 0.5.0 | conditions qui modifient, retours extérieurs | |
| Types écrits | en cours, expérimental | `src/types.rs` | 0.5.0 | fonctions asynchrones | |
| Enregistrer et rejouer | en cours, expérimental | `src/rejeu.rs` | 0.5.0 | fichiers lus, Python | |
| Exécution à budget | en cours, expérimental | `--isolé`, `--tours`, `--mémoire` | 0.5.0 | bac à sable du système | |
| Code intermédiaire, machine virtuelle | réalisé | `src/code.rs`, `src/machine.rs`, `tests/machine.rs` ; mesures dans `PERFORMANCES.md` | 0.6.0 | gardé bien que `fibonacci` n'aille que 1,6 fois plus vite, 2 visés ; accélérer les appels | |
| Compilation native | écartée pour l'instant | `PERFORMANCES.md` | | | code intermédiaire |
| Tâches sur plusieurs cœurs | en cours, expérimental | `src/parallele.rs`, `tests/parallele.rs` ; `asynchrone` passe par `asyncio` | 0.6.0 | tâches qui dialoguent ; l'employer sur de vrais programmes | |
| **4. Écosystème** | | | | | |
| Commande, projets | terminé | `src/projet.rs` | 0.3.0 | | |
| Mise en forme, tests, diagnostic | en cours | `tests/outils.rs` | 0.5.0 | retours d'autres personnes | |
| Serveur de langage | en cours | `tests/serveur.rs`, `src/renommage.rs` | 0.5.0 ; renommage dans tout le projet : 0.8.0 ; des membres de classe : 0.9.0 | suivre les valeurs d'un dictionnaire et ce que renvoie une fonction | |
| Traduction depuis Python | en cours, expérimental | `src/depuis_python.rs`, `tests/depuis_python.rs`, `outils/comparer_python.py` | 0.16.0 | programmes d'autres personnes | |
| Outils pour assistants (MCP) | en cours, expérimental | `src/agent.rs`, `tests/agent.rs`, `bancs/assistants` | 0.16.0 | première mesure publiée avec le [banc](BANC_ASSISTANTS.md) | |
| Extension VS Code | en cours | `editeurs/vscode/essais.mjs`, `essais-reels.mjs` dans VS Code 1.151 | place de marché | emploi par d'autres personnes | |
| Autres éditeurs | à venir | le serveur suit le protocole LSP | | essayer un second éditeur | |
| Débogueur | terminé | `tests/deboguer.rs`, dont trois applications, `editeurs/vscode/essais-reels.mjs` dans VS Code 1.151 | 0.5.0 ; modifier une variable : 0.8.0 | emploi par d'autres personnes | |
| Profileur | en cours, expérimental | `src/profil.rs`, `tests/outils.rs` | 0.5.0 | l'employer sur de vrais programmes | |
| Feron IDE | en cours, expérimental | `src/ide/essais.rs`, [IDE](IDE.md) | 0.6.0 | l'essayer sur de vrais projets ; macOS et Linux | |
| Outils de Feron UI | en partie | F12, `Essai`, galerie | 0.5.0 | concepteur : listes, conditions | |
| Bibliothèques officielles | en cours, expérimental | `bibliotheques/tests` | 0.5.0 | trois programmes d'auteurs différents | |
| Contribution, propositions | en cours | `CONTRIBUTING.md`, `GOUVERNANCE.md` | 0.5.0 | retours d'autres personnes | |
| Contributeurs extérieurs | à venir | un seul auteur dans l'historique Git | | | version 1 |
| **5. Compétition** | | | | | |
| Relevé face à Python et JavaScript | en cours | `site/public/mesures` : 26 programmes comparés à Python 3.13, à froid et à chaud, mémoire, Linux et Windows, exécution `52661185842` du 30 décembre 2026 ; `.github/workflows/mesures.yml` | `phase-19-libre` | publier le relevé élargi sur le site | |
| Autres systèmes et ordinateurs | en cours | `resultats.json` et `resultats-windows.json` du 30 décembre 2026 | | macOS ; un Mac et un ordinateur sous Linux hors GitHub | |
| Relevé à chaque version | terminé | `.github/workflows/banc.yml`, travail réutilisable appelé par `mesures.yml` (chaque envoi sur une branche `phase-*`) et par `publier.yml` (chaque étiquette `v*`) ; les chiffres de chaque version sont joints à sa page de version (`feron-<version>-mesures-ubuntu-latest.json`, `feron-<version>-mesures-windows-latest.json`) | | | |
| Domaine établi | en recherche | priorité à l'automatisation, `ETAT.md` | | programmes réels | version 1 |
| Langages compilés | à venir | | | les classer à part | |

## Protocole de comparaison

1. Une question par programme, posée avant de mesurer.
2. La même démarche dans chaque langage, écrite dans son style habituel, relue par
   une personne qui le connaît.
3. Versions, ordinateur, système et options de compilation notés.
4. Quinze essais au moins, un essai perdu au début, ordre alterné. On publie la
   médiane, les quartiles et chaque durée.
5. Sous 15 % d'écart entre langages, on dit « équivalents ».
6. Le démarrage et la compilation comptent à part. Les langages compilés à l'avance
   ont leur propre tableau.
7. Le script s'arrête si les réponses diffèrent. Tout est publié, victoires et défaites.

Domaines visés, dans l'ordre : commandes et automatisation, démarrage, compréhension
des erreurs. Domaines écartés pour l'instant : calcul intensif et très grandes
quantités d'objets.

## Extensions du moteur

Aujourd'hui, on étend Feron par un paquet Feron ou une bibliothèque Python, et un
éditeur par le serveur de langage. Un greffon compilé, chargé dans le moteur, aurait
tous les droits et contournerait l'interdiction du code `unsafe`. À étudier par une
FER, avec une interface numérotée et des droits annoncés. Rien ne le presse.

## Ordre du travail

### Fait dans la 0.5.0

Outils (`formater`, `tester`, `diagnostic`, `serveur`), sommes de contrôle et inventaire
des composants, contrats, rejeu, bibliothèques officielles, vocabulaire, modèle objet,
Feron UI, nombres exacts, ramasseur de cycles, borne de mémoire, débogueur, moments,
chemins, ensembles, accents, programmes anciens et règles reliées à leurs essais : tous
écrits et testés, la plupart expérimentaux.

### Fait dans la 0.6.0

Feron IDE sous Windows et ses extensions, code intermédiaire, calcul sur plusieurs cœurs,
réseau et HTTPS sans Python, fichiers en octets, fuseaux horaires, fichiers COBOL.

### Fait dans la 0.7.0

`pourquoi`, `toujours` et `tout ou rien` revus selon [Vision 1.0](VISION_1.0.md), grands entiers,
commandes pour les bibliothèques Python et 242 bibliothèques essayées.

### Fait dans la 0.8.0

`modifie`, renommage dans tout le projet, `REDEFINES` pour COBOL,
changement d'une variable pendant un arrêt du débogueur, catalogue de paquets Feron. Feron IDE : terminal, Git, relecture de
l'assistant, plusieurs curseurs, menus, et son propre installateur.

### Fait dans la 0.9.0

Renommage des méthodes, attributs et champs de fiche, avec les objets d'une liste. Feron IDE : repli des blocs,
fichiers changés marqués dans la liste, branches Git. Extension VS Code publiée en préversion.

### Fait dans la 0.10.0

Feron IDE : dessin refait, avec boîte à outils, réglages à droite et tailles à la souris ; accueil et
projets récents. `renvoyer`, `rattraper` et `enfin` stables ; un objet à égalité propre n'est plus une clé.

### Fait dans la 0.11.0

Complétion des membres d'un objet et noms trouvés sans accent, plusieurs clients à la fois pour `servir`,
`feron paquet actualiser`, débogueur essayé sur trois applications, extension VS Code sortie de la préversion,
blocs repliés gardés par Feron IDE.

### Fait dans la 0.12.0

Feron IDE : l'assistant complète le code pendant la frappe, avec l'extension Claude Code. Une extension livrée
avec l'IDE se met à jour d'un clic.

### Fait dans la 0.13.0

Feron IDE : dans le dessin, un élément reste où la souris le lâche, et le programme écrit se lit à côté.

### Fait dans la 0.14.0

Syntaxe gelée, Atlas et ses scènes 3D, Feron IDE sur la base ouverte de VS Code, bibliothèques de JavaScript, Java,
PHP, Ruby, C# et C, types des éléments d'une collection, appels de fonction plus rapides, banc sous macOS et
comparaison sur des factures.

### Fait dans la 0.15.0

Justifications (`parce que`), réponses en clair et en données, formules qui ne refont que le nécessaire, `tout ou rien`
avec SQLite, PostgreSQL, MariaDB et MySQL, envois après validation. [Le guide](PILIERS.md).

### Fait dans la 0.15.1

Feron IDE en français dès la première ouverture, et les textes de sa base qui restaient en anglais.

### Fait dans la 0.16.0

Traduction des programmes Python (`feron depuis-python`, et dans la page du site), outils pour les assistants de
programmation (`feron agent`).

### Fait dans la 0.16.1

Moteur plus rapide (appels, méthodes, boucles, tableaux, compilation guidée par profil).
[Les mesures](PERFORMANCES.md).

### Fait dans la 0.16.2

Attributs et méthodes des objets retrouvés avec moins de travail.

### Ensuite

1. Tenir la syntaxe gelée, corriger seulement des défauts, puis publier la version 1.
2. Emploi de l'extension VS Code, publiée le 25 décembre 2026, sur de vrais projets.
3. Lecteurs d'écran essayés avec des personnes qui s'en servent.
4. Conversation et complétion de Feron IDE essayées avec le vrai Claude Code.
5. Bibliothèques officielles employées dans deux autres programmes, puis relues.
6. Signature des programmes Windows et macOS (demande des certificats payants).

### Plus tard, si les mesures le justifient

7. Accélérer encore les appels de fonction dans la forme intermédiaire.
8. PostgreSQL, interface web en Feron : [études](BIBLIOTHEQUES.md#études).

### Pas prévu

Une traduction des mots-clés en anglais, une dépendance à un
service en ligne.
