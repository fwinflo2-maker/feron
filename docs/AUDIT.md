# Audit de la feuille de route

23 décembre 2026, branche `phase-12`, commit `10a0faf`. La version publiée est la
0.4.0. La matrice complète, avec preuves et dépendances, est dans la
[feuille de route](FEUILLE_DE_ROUTE.md) ; cette page donne les constats.

## Conclusion

Le site annonçait une génération en cours et quatre « envisagées ». C'était faux
dans les deux sens : des capacités publiées étaient présentées comme futures
(`pourquoi`), et des outils écrits comme inexistants (extension, serveur de langage).
Aucune génération n'est terminée.

| Génération | Avant | Maintenant | Justification |
| --- | --- | --- | --- |
| Consolidation | En cours | En cours | 2 critères remplis sur 12, 8 en partie, 2 pas encore |
| Autonomie | Envisagé | Partiellement réalisé | cinq modules natifs publiés ; aucun réseau natif |
| Innovation | Envisagé | Partiellement réalisé | trois capacités publiées ; aucun code de compilation ni de parallélisme |
| Écosystème | Envisagé | En cours | outils écrits et testés dans la branche ; un seul auteur |
| Compétition internationale | Envisagé | En recherche | un relevé, un ordinateur, aucun domaine établi |

## Ce qui est disponible

**Dans la 0.4.0** : langage complet (fonctions, classes, modules, erreurs), `pourquoi`,
`toujours`, `tout ou rien`, `fichiers`, `données`, `dates`, `hasard`, `maths`, pont vers
Python, `feron nouveau`, `installer`, `verifier`, `paquet`, console, navigateur.

**Écrit, non publié** : `formater`, `tester`, `diagnostic`, `serveur`, extension VS Code,
contrats, types écrits, exécution à budget, rejeu, verrou des paquets, module
`programme`, six bibliothèques, deux applications, règles de contribution.

**Absent** : bytecode, machine virtuelle, compilation native, tâches natives, réseau
natif, ensembles, générateurs, débogueur, profileur, catalogue de paquets.

## Ce qui passe encore par Python

`ouvrir`, `asynchrone` et `attendre` (`asyncio`), `client_http` (`http.client`, `ssl`),
`web` (`wsgiref`), `base` (`sqlite3`). Ces trois bibliothèques sont écrites en Feron,
mais ne rendent pas Feron autonome.

## Ce qui manque pour la version 1

1. La liste des changements incompatibles, terminée, puis une syntaxe gelée.
2. Une collection de programmes anciens, relancée à chaque version.
3. Chaque règle du langage reliée à un test.
4. La politique de compatibilité vérifiée par ces programmes anciens.
5. Les archives macOS de la version courante, et une réponse au problème des signatures.
6. Des sommes de contrôle réellement publiées.
7. Le relevé de vitesse sur trois systèmes.

## Blocages

| Blocage | Nature | Pour en sortir |
| --- | --- | --- |
| Signature Windows et macOS | budget | acheter les certificats, ou assumer l'avertissement |
| Archives macOS de la 0.4.0 | machines GitHub indisponibles, travaux annulés | relancer la fabrication |

Le reste n'est pas bloqué : c'est du travail à faire ou un choix à prendre.

## Contradictions corrigées

| Page | Elle disait | Elle dit maintenant |
| --- | --- | --- |
| Accueil | seule la première génération est en cours | l'état de chacune, avec un lien vers ses critères |
| Construire | aucune étape des outils n'a commencé | cinq sur six écrites au moins en partie, non publiées |
| Construire | extension, serveur, complétion et mise en forme : aucun | en développement, non publiés |
| Technologie | types écrits « à l'étude » | essai pour les types simples, non publié |
| Technologie | réseau : rien | deux bibliothèques en développement, par Python ; réseau natif à l'étude |
| Questions fréquentes | aucune extension commencée | écrite, pas à télécharger |
| `CONTRIBUTING.md` | Python 3.10 au moins | 3.9 au moins, comme le code ; 3.10 et 3.13 essayés |

## Documentation et code

Les documents du dépôt concordent avec le code pour tout ce qui a été essayé. Deux
écarts restent :

- Python 3.9 est accepté par le code, mais aucun essai automatique ne l'emploie.
- Le README dit que les essais du dépôt exécutent scikit-learn et TensorFlow. Les
  programmes d'essai existent, mais GitHub Actions n'installe pas ces deux
  bibliothèques : ces programmes y sont sautés. Ils n'ont pas été relancés ici.

## Essais refaits pour cet audit

Sur Windows 11, le 23 décembre 2026.

| Essai | Résultat |
| --- | --- |
| `cargo test --workspace --exclude feron-python` | 185 réussis, 0 échec |
| `outils/essayer.py` | 6 réussis sur 6 ; 6 sautés, faute des bibliothèques Python demandées sur cet ordinateur |
| `outils/essayer_bibliotheques.py` | 36 tests, 5 exemples, application de tâches et son service : conformes |
| `feron tester` dans `applications/depenses` | 14 réussis |
| `node --test essais.mjs` (extension) | 5 réussis, avec un éditeur simulé et le vrai serveur |
| `npm run exemples` | 199 programmes et 40 messages d'erreur conformes |
| Types et construction du site, liens et ancres | aucune faute |
| Contrats, types, budget, rejeu, mise en forme | essayés à la main, conformes |

NumPy, pandas, Flask, requests et matplotlib sont installés par GitHub Actions, qui
essaie le pont : dernier passage réussi sur les trois systèmes, commit `d2ab33c`. Les commits suivants n'y sont pas encore passés.
Pas refaits : relevé de vitesse, comparaison entre navigateur et ordinateur,
fabrication des archives, `cargo audit`.

## Décisions de cet audit, à confirmer

Les critères de sortie sont nouveaux. Ils reprennent ceux du dépôt quand ils
existaient (gains du code intermédiaire, bibliothèques, contrats) ; les autres sont des
propositions.

Une décision est prise : la version 1 n'exige pas deux versions sans changement de
syntaxe. Elle suit la [politique de compatibilité](PUBLICATION.md#politique-de-compatibilité) :
stabiliser, finir les ruptures prévues, geler, valider.

La qualité, la sûreté et la portabilité restent des exigences communes, pas une
sixième génération : chacune a déjà des critères dans les cinq.

## Priorités conseillées

1. Publier ce qui est écrit. C'est ce qui fait avancer trois générations d'un coup.
2. Commencer la collection de programmes anciens, avant tout changement du moteur.
3. Essayer l'extension dans un vrai VS Code.
4. Libérer les objets liés entre eux, puis seulement prototyper le code intermédiaire.
5. Décider du chiffrement pour le réseau natif, par une FER.
6. Refaire le relevé sous Linux et macOS.
7. Faire essayer Feron à trois personnes extérieures : plusieurs critères en dépendent,
   et aucun code ne peut les remplir.
