# Feuille de route

Cinq générations, sans date. Plusieurs avancent ensemble ; aucune n'est terminée.
Les textes, les états et les critères montrés sur le site sont dans
[`site/lib/generations.ts`](../site/lib/generations.ts) : c'est là qu'on les change.
Cette page garde les preuves et l'ordre du travail.

| Génération | État | Pourquoi |
| --- | --- | --- |
| 1. Consolidation | en cours | langage complet et testé, syntaxe pas encore figée |
| 2. Autonomie | partiellement réalisé | cinq modules sans Python ; pas de réseau natif |
| 3. Innovation | partiellement réalisé | trois capacités publiées ; ni compilation ni parallélisme |
| 4. Écosystème | en cours | outils publiés dans la 0.5.0 ; aucun contributeur extérieur |
| 5. Compétition internationale | en recherche | un relevé publié ; aucun domaine établi |

## Changer un état

- **Terminé** demande tous les critères de la génération, et ce dont elle dépend.
- Un critère ne passe à « rempli » qu'avec une preuve publique : un test, une
  mesure ou un fichier de la version publiée.
- Ce qui est dans une branche est « en développement », même si tout marche.
- Pas de pourcentage : les critères n'ont pas le même poids.

## Matrice

Relevé du 23 décembre 2026, commit `10a0faf`. « Branche » voulait dire : écrit et testé,
absent de la 0.4.0 ; tout cela est arrivé dans la 0.5.0.

| Objectif | État | Preuve | Version | Reste à faire | Dépend de |
| --- | --- | --- | --- | --- | --- |
| **1. Consolidation** | | | | | |
| Langage de base | terminé | `tests/langage.rs`, `instructions.rs`, `nouveautes.rs` | 0.3.0 | rien pour ce périmètre | |
| Erreurs situées | terminé | `src/erreurs.rs`, `tests/langage.rs` | 0.1.0 | mesurer l'aide apportée | |
| Vérification sans exécuter | terminé | `tests/verification.rs` | 0.4.0 | | |
| Tests sur trois systèmes | terminé | GitHub Actions, commit `d2ab33c` | 0.4.0 | relancer avec la branche | |
| Syntaxe stable | en cours | `docs/grammaire.ebnf` | 0.4.0 | lister et finir les changements incompatibles, puis geler | |
| Vocabulaire de la 0.5 | en cours, expérimental | `src/vocabulaire.rs`, `tests/objets.rs`, `VOCABULAIRE.md` | branche | l'essayer avec des débutants, puis geler | |
| Modèle objet | en cours, expérimental | `src/modele.rs`, `tests/objets.rs`, trois applications | branche | types à l'exécution, références faibles | ramasseur de cycles |
| Comportements spécifiés | partiel | `feron/docs/GRAMMAIRE.md` | 0.4.0 | relier chaque règle à un test | syntaxe stable |
| Non-régression entre versions | partiel | `exemples/*.attendu` | 0.4.0 | collection de programmes anciens | |
| Politique de compatibilité | partiel | `docs/PUBLICATION.md` | branche | la vérifier par des programmes anciens | non-régression |
| Mémoire des programmes longs | à venir | `docs/ARCHITECTURE.md` | | ramasseur de cycles | |
| Archives macOS | partiel | fabrications `macos-*` annulées | 0.3.0 | compléter la 0.4.0 | machines GitHub |
| Signature des programmes | bloqué | aucune étape de signature dans `publier.yml` | | certificats payants | budget |
| Sommes et inventaire | en cours | `publier.yml`, `outils/inventaire.py` | branche | première publication | |
| **2. Autonomie** | | | | | |
| Fichiers, JSON, CSV, dates, hasard, maths | terminé | `tests/fournis.rs` | 0.4.0 | étendre, voir ci-dessous | |
| Paquets Feron | partiel | `src/paquets.rs` | 0.4.0 | catalogue, signature | |
| Verrou des dépendances | en cours | `src/paquets.rs` | branche | publier | |
| Arguments, environnement | en cours | module `programme` | branche | publier | |
| Client et service web, SQLite | en cours, avec Python | `bibliotheques/` : `http.client`, `ssl`, `wsgiref`, `sqlite3` | branche | relecture, autres programmes | |
| Interfaces graphiques (Feron UI) | prototype, expérimental | `feron/ecran/tests`, `tests/ecran.rs`, `applications/gestion` | branche, Windows | lecteurs d'écran, Linux, macOS | |
| Réseau natif | en recherche | aucun code | | décider du chiffrement | règle « noyau sans dépendance » |
| Date avec heure, chemins, ensembles, statistiques | à venir | `docs/BIBLIOTHEQUES.md` | | écrire | |
| **3. Innovation** | | | | | |
| `pourquoi`, `toujours`, `tout ou rien` | terminé pour leur périmètre | `tests/vivant.rs` | 0.4.0 | entrer dans la syntaxe gelée | syntaxe stable |
| Contrats | en cours, expérimental | `tests/outils.rs`, FER-0001 | branche | conditions qui modifient, retours extérieurs | |
| Types écrits | en cours, expérimental | `src/types.rs` | branche | types d'éléments, unions, attributs | |
| Enregistrer et rejouer | en cours, expérimental | `src/rejeu.rs` | branche | fichiers lus, Python | |
| Exécution à budget | en cours, expérimental | `--isolé`, `--tours` | branche | borne de mémoire | |
| Code intermédiaire, machine virtuelle | en recherche | aucun code ; étude dans `PERFORMANCES.md` | | prototype | ramasseur de cycles |
| Compilation native | écartée pour l'instant | `PERFORMANCES.md` | | | code intermédiaire |
| Tâches natives, plusieurs cœurs | en recherche | évaluateur sur un seul fil ; `asynchrone` passe par `asyncio` | | modèle de mémoire | code intermédiaire |
| **4. Écosystème** | | | | | |
| Commande, projets | terminé | `src/projet.rs` | 0.3.0 | | |
| Mise en forme, tests, diagnostic | en cours | `tests/outils.rs` | branche | publier | |
| Serveur de langage | en cours | `tests/serveur.rs` | branche | renommage multi-fichiers, publier | |
| Extension VS Code | en cours | `editeurs/vscode/essais.mjs` | branche | essai dans un vrai VS Code | serveur publié |
| Autres éditeurs | à venir | le serveur suit le protocole LSP | | essayer un second éditeur | serveur publié |
| Débogueur | à venir | aucun code | | protocole DAP | |
| Profileur | à venir | aucun code | | | |
| Feron Studio | écarté | décision dans `OUTILS.md` | | | |
| Outils de Feron UI | en partie | F12, `Essai`, galerie | branche | rechargement à chaud, profileur ; concepteur visuel à l'étude | |
| Bibliothèques officielles | en cours, expérimental | `bibliotheques/tests` | branche | trois programmes d'auteurs différents | |
| Contribution, propositions | en cours | `CONTRIBUTING.md`, `GOUVERNANCE.md` | branche | publier | |
| Contributeurs extérieurs | à venir | un seul auteur dans l'historique Git | | | version 1 |
| **5. Compétition** | | | | | |
| Relevé face à Python et JavaScript | terminé pour un ordinateur | `site/public/mesures` | 0.4.0 | | |
| Autres systèmes et ordinateurs | à venir | | | refaire le relevé | archives macOS |
| Relevé à chaque version | à venir | `outils/comparer_mesures.py` aide | | l'ajouter à la publication | |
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
Feron UI, nombres exacts : tous publiés, la plupart expérimentaux.

### Ensuite

6. Ramasseur de cycles.
7. Pont de Feron UI vers les lecteurs d'écran.
8. Débogueur par le Debug Adapter Protocol.
9. Renommage dans plusieurs fichiers ; publication de l'extension VS Code.
10. Borne de mémoire pour l'exécution à budget.
11. Signature des programmes Windows et macOS (demande des certificats payants).
12. Bibliothèque standard : normalisation Unicode, date avec heure, chemins, statistiques.
13. Bibliothèques officielles employées dans deux autres programmes, puis relues.

### Plus tard, si les mesures le justifient

14. Forme intermédiaire compacte à la place du parcours d'arbre.
15. Registre de paquets : seulement quand il y aura assez de paquets.
16. PostgreSQL, interface web en Feron : [études](BIBLIOTHEQUES.md#études).

### Pas prévu

Un éditeur autonome, une traduction des mots-clés en anglais, une dépendance à un
service en ligne.
