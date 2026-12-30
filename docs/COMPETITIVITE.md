# Analyse compétitive et plan

> Note du 30 décembre : le relevé élargi de 26 programmes est publié sur `/docs/mesures`
> (exécution `52661185842` : à froid sous Linux, Feron devant 11 fois, Python 8 fois,
> équivalents 7 fois ; à chaud, Python devant 14 fois sur 25). Les chiffres et l'état
> décrits ci-dessous datent du 28 décembre et sont gardés comme analyse.

28 décembre 2026. Base : branche `phase-19-libre` (0.13.0 publiée le 27 décembre, plus le
chantier moteur du 27 au soir), [État du projet](ETAT.md), [Feuille de route](FEUILLE_DE_ROUTE.md),
et les artéfacts du travail « Mesures » sur GitHub Actions (exécution `52181428665`,
commit `b459cf2`).

## 1. Verdict

**Le moteur n'est plus le principal frein.** Sur 26 programmes, la 0.13.0 démarre 6,5 fois
plus vite que Python 3.13 sous Linux, exécute les boucles 2,6 à 4 fois plus vite, et
reste devant sur les nombres premiers, les erreurs rattrapées et les montants exacts.
Python garde l'avantage sur les appels, les objets, les textes et les gros traitements
de dictionnaires, avec un écart médian de 1,3 à 1,4 fois. Quatre commits du 27 au soir,
pas encore poussés, visent exactement ces points.

**Le frein compétitif est la preuve publique et l'adoption.**

1. La page [Mesures](../site/app/docs/mesures/page.tsx) montre encore le relevé de la
   **0.4.0** (9 programmes, 22 décembre). Treize versions plus tard, le visiteur lit des
   chiffres qui ne décrivent plus Feron.
2. Le banc élargi (26 programmes, Linux et Windows, à froid et à chaud) existe et tourne
   sur GitHub, mais ses résultats ne sont ni publiés sur le site, ni joints à une version.
3. Aucun utilisateur extérieur, aucun contributeur extérieur, un seul mainteneur. Tous
   les critères des générations 4 et 5 dépendent de personnes hors du dépôt.
4. Binaires non signés (Windows et macOS), donc un avertissement du système au premier
   lancement.
5. 13 versions mineures en 4 jours, syntaxe pas encore gelée, pas de 1.0.

En clair : Feron a maintenant un moteur défendable sur une niche précise, mais rien ne
le prouve encore publiquement à jour.

## 2. Ce que disent les chiffres du 27 décembre 2026

Machine GitHub Actions, 4 cœurs, 30 essais par programme, ordre tourné, premier essai
perdu. Ratio = temps Feron / temps Python 3.13 (moins de 1 : Feron plus rapide).
Sous 15 % d'écart : « équivalents ». Source : artéfacts `etude-ubuntu-latest` et
`etude-windows-latest` du travail « Mesures ».

| Programme | Linux à froid, ms | Ratio | Windows à froid, ms | Ratio |
| --- | --- | --- | --- | --- |
| bonjour (démarrage) | 1,4 / 9,1 | 0,15 | 6,4 / 20,9 | 0,30 |
| boucle (3 millions de tours) | 38,4 / 143,7 | 0,27 | 58,5 / 244,9 | 0,24 |
| decimaux (Mandelbrot) | 52,9 / 90,2 | 0,59 | 80,1 / 167,8 | 0,48 |
| premiers | 37,5 / 77,3 | 0,49 | 49,8 / 120,9 | 0,41 |
| erreurs | 21,1 / 27,5 | 0,77 | 40,7 / 44,3 | 0,92 |
| finance (montants exacts) | 32,7 / 50,6 | 0,65 | 67,4 / 85,4 | 0,79 |
| textes_longs | 468,8 / 458,4 | 1,02 | 759,9 / 1193,3 | 0,64 |
| interpolation | 61,9 / 70,5 | 0,88 | 134,2 / 95,8 | 1,40 |
| fibonacci (appels récursifs) | 35,5 / 23,7 | 1,50 | 52,2 / 48,3 | 1,08 |
| appels_simples | 70,7 / 39,1 | 1,81 | 136,9 / 63,5 | 2,15 |
| objets | 94,9 / 60,9 | 1,56 | 164,2 / 92,8 | 1,77 |
| fermetures | 63,8 / 41,3 | 1,54 | 124,5 / 62,7 | 1,98 |
| rapport de ventes | 85,9 / 56,5 | 1,52 | 171,3 / 87,3 | 1,96 |

Bilans, avec la règle des 15 % du protocole :

| Mesure | Feron devant | Équivalents | Python devant |
| --- | --- | --- | --- |
| Linux, à froid (26 programmes) | 6 | 6 | 14 |
| Windows, à froid (26 programmes) | 6 | 4 | 16 |
| Linux, à chaud (25 programmes) | 4 | 3 | 18 |

Autres constats :

- **À chaud, l'écart se creuse sur les appels** : `paie` passe à 3,4 fois plus lent
  (19 ms contre 5,6 ms), `fibonacci` à 2,7 fois, `objets` à 2,6 fois. Le démarrage
  n'explique plus rien : c'est le coût des appels et des objets qu'il faut réduire.
- **À froid, le démarrage est un vrai avantage** : 6,5 fois plus vite sous Linux, 3,3
  fois sous Windows. Utile pour les scripts courts et les outils en ligne de commande.
- **La colonne « depart »** de cette exécution (commit `48e300f`) donne exactement les
  mêmes temps que `feron` : les quatre commits moteur du 27 au soir (`1a25487`,
  `745ef98`, `0f49d6d`) ne sont ni poussés ni mesurés.
- Node.js n'est pas dans le nouveau banc. Le seul relevé face à JavaScript reste celui
  de la 0.4.0, où Node passait devant sur 8 programmes sur 9.
- Les chiffres viennent de machines partagées : ils comparent des moteurs au même
  moment, ils ne promettent pas une durée sur un poste donné.

## 3. Forces à mettre en avant

| Force | Preuve |
| --- | --- |
| Mots, erreurs et documentation en français | site, `feron aide`, messages situés |
| Programmes qui rendent des comptes : `pourquoi`, `toujours`, `tout ou rien`, `exact`, `fiche` | `tests/vivant.rs`, `tests/mecanismes.rs`, `docs/METIER.md` |
| Autonomie sans Python : fichiers, dates, réseau HTTPS, COBOL, parallèle | `src/fournis/`, `src/reseau.rs`, `src/cobol.rs` |
| Pont Python réel : 242 bibliothèques essayées, Python 3.9 à 3.15 | `.github/workflows/verifier.yml` |
| Outillage complet : `verifier`, `formater`, `tester`, débogueur, profileur, serveur LSP, IDE, extension VS Code | `docs/OUTILS.md`, `docs/IDE.md` |
| Paquets : catalogue, verrou, mise à jour | `src/catalogue.rs`, `src/paquets.rs` |
| Fiabilité : aucun `unsafe` dans le noyau, 90 000 programmes tirés au hasard, non-régression depuis la 0.3.0 | `feron/tests/`, `docs/GARANTIES.md` |
| Même moteur dans le navigateur (WebAssembly), zéro installation | `feron/wasm/`, console du site |
| Licence MIT, hors-ligne, noyau sans dépendance | `feron/Cargo.toml` |

## 4. Faiblesses, par ordre d'impact

1. **Preuve périmée.** Le site compare la 0.4.0 ; il ignore le banc élargi et les progrès
   du moteur. Les pages FAQ, Questions et `generations.ts` répètent des conclusions
   tirées de ces vieux chiffres.
2. **Chantier moteur en attente.** Les commits qui attaquent les pertes (appels, objets,
   fermetures, copies) ne sont ni poussés ni mesurés. Le dernier envoi de « Mesures » a
   échoué sur une erreur de dossier de travail dans le travail `essais`, déjà corrigée
   localement.
3. **Aucune validation extérieure.** Zéro utilisateur, zéro contributeur, zéro retour
   publié. La syntaxe n'est pas gelée, donc un extérieur n'a pas de raison de s'engager.
4. **Signature.** Windows SmartScreen et macOS Gatekeeper découragent un débutant.
   Bloqué par le budget des certificats.
5. **Rythme.** 13 versions mineures en quatre jours. C'est une force de développement,
   mais un obstacle pour quelqu'un qui veut adopter : la 1.0 est le signal attendu.
6. **Positionnement encore large.** « Automatisation en français » est annoncé, mais
   aucun programme réel d'un utilisateur ne le démontre, et aucun chiffre ne mesure
   l'avantage propre à Feron (justesse, explication, annulation).
7. **Documentation d'état à resynchroniser.** Par exemple `ETAT.md` indique encore les
   archives macOS de la 0.6.0 alors que la 0.13.0 est publiée.

## 5. Où Feron peut gagner

**Cœur de cible : les programmes de gestion et d'automatisation en français, qui doivent
rendre des comptes.** Paie, facture, stock, rapprochement, rapports ; publics :
associations et PME francophones, administrations, enseignants et élèves, développeurs
Python francophones qui veulent un outil juste et explicable.

Trois avantages défendables :

1. **Démarrage quasi instantané et boucles natives rapides** : scripts courts, traitements
   par lots, outils en ligne de commande.
2. **Justesse et preuve** : décimaux exacts, division qui refuse d'arrondir seule,
   `pourquoi` qui nomme la ligne fautive, `tout ou rien` qui annule, `exact` testé face
   à Python sur `finance` et `paie`.
3. **Français complet** : mots, erreurs, aide, documentation, visite guidée dans le
   navigateur.

**À ne pas promettre :** « plus rapide que Python » en général. **À ne pas viser :**
calcul intensif et apprentissage automatique (déléguer à NumPy et pandas), pages web
interactives, mobile, embarqué.

**Phrase de positionnement à publier partout :**

> Feron n'est pas plus rapide que Python partout. Il démarre six fois plus vite, exécute
> vos boucles deux à quatre fois plus vite, refuse un calcul faux au centime près, et
> sait expliquer d'où vient un résultat.

## 6. Objectifs mesurables

| Indicateur | Aujourd'hui (28 décembre) | 90 jours | 12 mois |
| --- | --- | --- | --- |
| Programmes comparés à Python, publiés sur le site | 9 (relevé 0.4.0) | 26, sur Linux et Windows | 26 ou plus, sur trois systèmes |
| Écart médian à froid, ratio Feron / Python 3.13 | 1,3 (Linux), 1,4 (Windows) | 1,1 sur Linux | sous 1,0 sur Linux, 1,1 sur Windows |
| Appels simples et objets, ratio à chaud | 2,3 à 2,6 sur Linux | 1,5 | 1,2 |
| Relevé fait à chaque version publiée | non | oui, joint à la version | oui |
| Utilisateurs extérieurs déclarés | 0 | 3 | 20 |
| Contributeurs extérieurs (correctif fusionné) | 0 | 1 | 5 |
| Domaines où les chiffres justifient Feron, retrouvés par un tiers | 0 | 1 | 2 |
| Version 1.0 | non | gel annoncé, version candidate | publiée |
| Binaires signés | non | décision prise | Windows signé |
| Paquets du catalogue d'auteurs extérieurs | 0 | 1 | 3 |

## 7. Plan priorisé

| Priorité | Action | Pourquoi | Preuve attendue |
| --- | --- | --- | --- |
| P0 | Pousser les commits moteur du 27 au soir et lancer « Mesures » | Ils visent les seuls points où Python gagne | tableau avant / après, Linux et Windows, sans ligne agitée |
| P0 | Remplacer le relevé du site par le banc élargi de la 0.13.x | Le visiteur voit des chiffres de la 0.4.0 | `/docs/mesures` à jour, avec code et JSON brut |
| P0 | Corriger les textes qui répètent les vieux chiffres : FAQ, `Questions.tsx`, `generations.ts` | Une affirmation fausse coûte plus que pas d'affirmation | mêmes chiffres partout |
| P0 | Ajouter le relevé au travail `publier.yml` (étiquette `v*`) | Critère « chaque version est mesurée de la même façon » | artéfact JSON joint à chaque version |
| P1 | Finir la [compatibilité](COMPATIBILITE.md) et ouvrir le gel | Sans gel, pas de 1.0, donc pas d'adoption | `1.0.0-rc.1` |
| P1 | Trois utilisateurs réels : un professionnel, un enseignant, un développeur | Tous les critères 4 et 5 passent par des extérieurs | leurs programmes, leurs retours écrits, un correctif fusionné |
| P1 | Message unique et page « en 5 minutes » vers l'IDE, l'extension et la console | Réduire la friction au premier essai | extension sur la place de marché, utilisée |
| P1 | Arbitrer le budget des certificats Windows puis macOS | Premier lancement sans avertissement | installateur signé |
| P2 | Mesurer l'aide des erreurs avec cinq débutants | C'est un avantage annoncé, jamais chiffré | nombre d'erreurs comprises, avant / après |
| P2 | Un domaine chiffré : trois programmes réels, dont un d'un tiers | Critère « domaine établi » | chiffres retrouvés par une autre personne |
| P2 | Relevé face à Node.js et à un langage compilé à part | Un tableau complet, honnête | trois langages, même protocole |

## 8. Risques

- **Un seul mainteneur.** Toute la connaissance tient à une personne. Réduire par des
  relectures extérieures, des documents à jour et de petits chantiers livrables.
- **Endettement documentaire.** Le code avance plus vite que l'état, la feuille de route
  et le site. Une page « état » fausse fait douter de tout le reste.
- **Vitesse promise.** Le chiffre publié doit être celui de la version publiée, pas d'un
  commit intermédiaire. Sinon la promesse vieillit comme le relevé actuel.
- **Rythme de versions.** Publier moins souvent tant que la 1.0 n'est pas là, ou marquer
  clairement les versions de développement.

## 9. Limites de cette analyse

- Les chiffres viennent de machines GitHub partagées, pas d'un poste calme. Ils servent
  à comparer des moteurs, pas à promettre une durée.
- Il n'y a ni Mac réel, ni mesure hors GitHub.
- Les programmes mesurent le moteur, pas le temps d'écriture, ni les erreurs évitées,
  ni l'aide apportée par `pourquoi`.
- Aucun entretien avec un utilisateur : aucune validation extérieure n'existe encore.
