# Ce qui peut faire gagner Feron

Étude du 1er janvier 2027. Elle croise des recherches sur le web et l'[état du projet](ETAT.md).
Beaucoup de sources ont été lues par leur résumé, pas en entier : les chiffres marqués d'un
astérisque sont à revérifier avant de les publier.

## Verdict

**Aucun langage ne surpasse tous les autres partout**, et viser cela disperserait le travail. Rust
garde la vitesse et la sûreté mémoire, Python ses bibliothèques, JavaScript le navigateur.

Un langage gagne quand il devient le meilleur choix évident pour un besoin précis. Pour Feron, ce
besoin existe et personne ne l'occupe :

> Le calcul de gestion en français, écrit par une personne ou par une IA, dont chaque résultat est
> juste au centime et s'explique à celui qui le conteste.

## Ce qui décide du succès d'un langage

- Les **bibliothèques, le code existant et l'entourage** pèsent plus que les qualités du langage.
  C'est la conclusion de la grande étude sur le sujet, qui porte sur plus de 200 000 projets
  ([Meyerovich et Rabkin, 2013](https://lmeyerov.github.io/projects/socioplt/papers/oopsla2013.pdf)).
- Une ouverture récente : avec les assistants, porter une bibliothèque coûte bien moins cher. Un
  langage jeune n'est plus condamné par son catalogue
  ([Ronacher, février 2026](https://lucumr.pocoo.org/2026/2/9/a-language-for-agents/)).

Ajouter de la syntaxe ne fera donc pas gagner Feron. Les pistes ci-dessous sont classées par effet
attendu.

## Les pistes

### 1. Être le langage que les IA écrivent juste

**Le constat.** Sans aide, les modèles réussissent en moyenne 9 % des exercices dans deux langages
jeunes, Gleam et MoonBit, contre environ 79 %\* en Python et Java. Leur donner un manuel aide sur
les exercices simples et presque pas sur les difficiles
([étude de juin 2026](https://arxiv.org/abs/2606.16827)). Feron est dans la même situation.

**L'avantage de Feron.** Sa structure est proche de celle de Python, que les modèles écrivent très
bien. Ni Gleam ni MoonBit n'ont ce raccourci.

**À faire :**

- **écrit** : `feron depuis-python programme.py`, qui traduit ce qu'elle sait traduire et nomme
  précisément le reste ([Outils](OUTILS.md#venir-de-python)) ;
- **écrit** : un serveur MCP, `feron agent`, qui offre aux assistants `verifier`, l'exécution isolée,
  `pourquoi` et le vocabulaire ; Elixir a le sien ([Tidewave](https://hexdocs.pm/tidewave/mcp.html)) ;
- **écrit**, dans `feron agent` : les erreurs et la vérification en données, pour qu'un assistant se
  corrige seul ;
- **écrit**, pas encore employé : un [banc public](BANC_ASSISTANTS.md), qui compte les exercices qu'un modèle
  réussit en Feron, avec et sans ces outils.

`llms.txt`, déjà écrit, est la première marche.

### 2. La facture électronique

**Le constat.** C'est une obligation datée, dans des pays francophones :

| Pays | Situation relevée |
| --- | --- |
| France | réception obligatoire depuis septembre 2026 ; [émission par les PME et TPE au 1er septembre 2027](https://www.legifiscal.fr/reperes-fiscaux/facturation-electronique-calendrier-obligations.html) |
| Bénin | [facture normalisée e-MECeF](https://edicomgroup.com/fr/blog/facture-electronique-benin-systeme-facture-normalisee) |
| Côte d'Ivoire | [facture normalisée, avec une API](https://osiris.sn/la-rci-lance-la-facturation-normalisee-electronique.html) |
| Burkina Faso | [première phase au 1er juillet 2026](https://europe.thomsonreuters.com/compliance/regulatory-updates/burkina-faso?page=1) |
| Sénégal | prévue par la loi de finances 2025, calendrier à confirmer |

**L'avantage de Feron.** Nombres exacts, `exige`, `pourquoi` et `tout ou rien` répondent déjà au
besoin. Rien dans le dépôt ne produit encore de facture électronique.

**À faire :** une bibliothèque `facture` qui écrit et relit Factur-X (norme EN 16931), contrôlée par
les règles officielles. Puis un pays d'Afrique de l'Ouest, avec une entreprise qui l'emploie. En
France, l'envoi passe de toute façon par une plateforme agréée : Feron prépare, il ne transmet pas.

### 3. Le calcul qui se justifie devant la loi

**Le constat.** En France, une administration doit signaler la part d'un algorithme dans une décision
individuelle, et la décision doit pouvoir être expliquée
([Défenseur des droits](https://eno.ombudsman.europa.eu/home/news/archives-2024/maincontent/les-droits-des-usagers-des-servi.html)).
La Cnaf a choisi en juin 2026 le langage Catala, d'Inria, pour
[calculer des prestations](https://caf.fr/professionnels/presse/publications/la-cnaf-et-inria-s-engagent-ensemble-pour-developper-catala-une-solution-souveraine-de-calcul-des).
Le besoin est donc réel, et payé.

**La place de Feron.** Catala traduit un texte de loi entier, avec des juristes. Feron peut servir à
tous ceux qui n'ont pas cette équipe : paie, barème d'une mairie, cotisation d'une association.

**À faire :** que `parce que` et `pourquoi ... en clair` produisent un document à remettre à la
personne concernée ; puis refaire un calcul public réel et le comparer au simulateur officiel.

### 4. Des paquets qui n'ont que les droits déclarés

**Le constat.** En mai 2026, un ver a contaminé des paquets de npm et de PyPI qui portaient
pourtant [une attestation d'origine valide](https://labs.cloudsecurityalliance.org/research/csa-whitepaper-npm-ai-toolchain-supply-chain-security-v1-0-c/).
Or au moins 72,9 % des paquets npm étudiés n'emploient
[aucune capacité sensible](https://www.cs.au.dk/~amoeller/papers/capa/paper.pdf) : les interdire par
défaut gênerait peu.

**L'avantage de Feron.** Son catalogue est petit : la règle peut être posée maintenant, alors que
Python et JavaScript ne le peuvent plus sans tout casser.

**À faire :** chaque paquet déclare `fichiers`, `réseau`, `python` ou `programmes` ; le reste est
refusé, et `feron paquet ajouter` montre les droits avant d'installer. Limite à écrire : un paquet
qui passe par Python échappe à ce contrôle.

### 5. Un programme qui reprend où il s'est arrêté

**Le constat.** Reprendre un traitement après une panne demande aujourd'hui une plateforme ou une
bibliothèque : [Temporal](https://thenewstack.io/temporal-durable-execution-platform/),
[Restate](https://restate.dev/what-is-durable-execution), [DBOS](https://en.wikipedia.org/wiki/DBOS).
La recherche n'a pas trouvé de langage répandu qui le fasse de lui-même ; une seule recherche ne le
prouve pas.

**L'avantage de Feron.** `--enregistrer`, `tout ou rien` et la bibliothèque `envois` en sont déjà les
morceaux. Une paie de 300 salariés interrompue au 212e reprendrait au 213e, sans payer deux fois.

**À faire :** une proposition écrite, puis un prototype. C'est la piste la plus originale, et la
plus risquée.

### 6. La vitesse là où elle manque

Feron démarre 6,5 fois plus vite que Python et va plus vite sur les boucles, mais restait 2,3 à
2,6 fois plus lent sur les appels et les objets à chaud, au relevé du 28 décembre
([détail](COMPETITIVITE.md)). Un compilateur à la volée n'est pas la réponse immédiate : celui de
Python, après des années, apporte [4 à 12 %](https://peps.python.org/pep-0836/). Le coût des appels
et la compilation guidée par profil passent d'abord.

### 7. Apprendre dans sa langue

Dans cinq pays, plus de 15 000 débutants ont été suivis sur Scratch. Ceux qui programmaient dans leur
langue [découvraient de nouvelles notions plus vite](https://www.raspberrypi.org/blog/translating-free-coding-computing-resources-improved-educational-social-outcomes/).
C'est l'argument le plus solide pour un langage en français, même si Scratch est fait de blocs. Il y a
[396 millions de francophones](https://www.francophonie.org/sites/default/files/2026-04/Synthese_rapport_Langue_francaise_dans_le_monde_2026.pdf),
dont 65 % en Afrique, et le programme de SNT au lycée
[est en révision](https://www.socinfo.fr/uploads/2026/07/SIF_communique_saisineSNT.pdf).

**À faire :** un mode classe (exercices, correction isolée, suivi) et une classe qui l'essaie.

## Ce qui bloque tout le reste

Aucune de ces pistes ne compte si personne ne trouve Feron ou n'ose l'installer.

1. **Google ne voit pas le site.** Son adresse gratuite interdit Googlebot, constaté encore le
   1er janvier 2027. Un nom de domaine propre règle cela, pour un prix faible.
2. **Aucun utilisateur extérieur.** Trois personnes réelles apprendront plus que dix versions.
3. **Pas de 1.0**, et des installateurs non signés, que Windows et macOS signalent.

## Ordre proposé

| Rang | Chantier | Pourquoi maintenant | Preuve attendue |
| --- | --- | --- | --- |
| 1 | Nom de domaine | tout le reste en dépend | le site sort sur Google |
| 2 | `feron depuis-python` et `feron agent` | écrits, à publier ; avantage propre, peu de concurrents | le banc d'exercices, publié |
| 3 | Bibliothèque `facture` | échéance de septembre 2027 | une facture acceptée par les règles officielles |
| 4 | Droits des paquets | plus tard, il faudra casser des programmes | un paquet malveillant d'essai est arrêté |
| 5 | Reprise après panne | original, mais demande une conception | un prototype coupé à chaque étape |

## À ne pas viser

Calcul sur carte graphique, mobile, systèmes embarqués, vitesse de Rust, et « plus rapide que Python
partout ». Ces terrains sont pris, et chacun demande une équipe.
