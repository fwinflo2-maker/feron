# Nouveautés

L'historique jusqu'à la 0.4.0 est sur le
[site](https://sublime-lightseagreen-crow-93.hostingersite.com/docs/nouveautes).

## 0.16.2, janvier 2027

Un petit gain pour les objets, le langage ne change pas.

- La place des attributs et des méthodes est retenue d'une lecture à l'autre : environ 6 % d'instructions en
  moins sur notre programme d'objets. Le temps mesuré bouge moins que la variation d'une machine à l'autre.

## 0.16.1, janvier 2027

Le moteur est plus rapide, le langage ne change pas.

- Appels de fonctions, de méthodes et de fermetures, boucles `énumérer` et `associer`, tableaux à deux
  dimensions : moins de travail et moins d'allocations.
- Les versions téléchargeables sont compilées avec un profil d'exécution.
- Mesures, objectifs atteints ou non et limites : [Performances](docs/PERFORMANCES.md).

## 0.16.0, janvier 2027

- `feron depuis-python programme.py` traduit un programme Python en Feron. Ce qui n'a pas d'équivalent
  n'est pas deviné : c'est laissé en commentaire et signalé. Expérimental.
- `feron agent` prête les outils de Feron à un assistant de programmation, par le protocole MCP :
  vérifier, exécuter à part, demander d'où vient une valeur. Expérimental.

### Dans la version du navigateur

- Une formule `toujours` qui dépend d'elle-même, une longue chaîne de formules ou un `__texte__` qui se
  rappelle débordaient la pile du navigateur. Feron répond maintenant par son message habituel. La limite
  y est d'environ cent cinquante formules enchaînées. La version installée n'était pas touchée.

## 0.15.1, janvier 2027

- Feron IDE est en français dès sa première ouverture. Il fallait auparavant le redémarrer une fois.
- Les menus, réglages et messages qui restaient en anglais sont traduits. Il en reste dans les panneaux
  d'assistants de la base, éteints au départ, et dans certaines extensions.

Le langage ne change pas depuis la 0.15.0.

## 0.15.0, décembre 2026

`pourquoi`, `toujours` et `tout ou rien` vont plus loin : [guide, garanties et limites](docs/PILIERS.md).
Les programmes de la 0.14.0 marchent tels quels.

- `parce que` justifie une valeur ou une formule : motif, règle, source, auteur, date… Expérimental.
- `pourquoi net en clair` donne la composition d'un résultat, ses justifications, et ce qui n'en a pas.
  `pourquoi net en données` donne la même histoire à un programme. Une valeur `secret` est masquée partout.
- Module `explications` : ce qui a fait changer un résultat, et une ligne par étape pour un outil d'audit.
- `toujours` ne refait que les formules dont une donnée a changé. Une formule qui dépend d'elle-même montre le cycle.
- `tout ou rien` ne copie plus une grande collection pour un seul élément écrit ou ajouté.
- Module `transactions` : une base suit le bloc, des actions attendent la validation, d'autres compensent.
- Bibliothèque `base` 0.2 : PostgreSQL, MariaDB et MySQL rejoignent SQLite, et suivent `tout ou rien`.
- Bibliothèque `envois` : un paiement ou un message part une fois les données validées, sans se perdre ni se répéter
  en silence.
- `exige` ne met plus en texte une grande collection pour écrire son message.

## 0.14.0, décembre 2026

La syntaxe est gelée, avec un dernier changement à relire plus bas. Atlas, une seconde édition de
Feron IDE et six autres langages arrivent. Les ajouts à la syntaxe répondent aux plaintes les plus
fréquentes sur les langages : [sources et choix](docs/INSUFFISANCES.md). Ils sont expérimentaux.

- `énumération Statut:` décrit une liste fermée de valeurs. Un membre inconnu est une erreur.
- `selon statut:` et `cas A, B:` choisissent un bloc. Une valeur qu'aucun cas n'attend est une
  erreur, et `feron verifier` nomme les membres oubliés.
- `remise à défaut 0` remplace `rien`, et seulement `rien` : `0`, `""` et `faux` sont gardés.
- `premier, *reste = liste` range dans une liste ce que les autres variables laissent. L'étoile se
  place où l'on veut, et marche aussi dans `pour nom, *notes dans lignes:`.
- `[*a, *b]`, `(*a, 1)` et `{**réglages, "taille": 12}` recopient une collection dans une autre.
- Une classe répond à `<=`, `>`, `>=`, `//`, `%` et `**` avec des noms français :
  `__inférieur_égal__`, `__supérieur__`, `__supérieur_égal__`, `__divisé_entier__`, `__reste__` et
  `__puissance__`.
- `feron verifier` avertit d'un `rattraper:` qui cache toute erreur, et d'une fonction gardée dans une
  boucle qui lira la dernière valeur.

- **Atlas**, le cadre web : `feron atlas nouveau mon-site`. Pages par fichiers, composants vivants,
  pages gardées, scènes 3D, moteur en Rust, sans Node. Il a [son propre dépôt](https://github.com/fwinflo2-maker/atlas).
- `importer lodash depuis javascript` : les bibliothèques de JavaScript, Java, PHP, Ruby, C# et C, et
  `feron installer npm:lodash` pour les installer. [Comment faire](docs/AUTRES_LANGAGES.md).
- `feron verifier --types` connaît les éléments d'une `liste[entier]` ou d'un `dictionnaire[texte,
  entier]`, et ceux qu'on y ajoute ensuite : `notes.ajouter("dix")` est signalé.
- **Feron IDE existe en deux éditions**. La nouvelle est bâtie sur la base ouverte de VS Code : ses
  extensions, son débogueur, son terminal, sous Windows, macOS et Linux, avec Feron et Atlas compris.
  L'édition légère, celle des versions précédentes, garde le mode dessin et reçoit les thèmes et les
  extraits de code d'Open VSX. [Laquelle choisir](docs/IDE.md).
- La syntaxe est gelée : une écriture stable ne change plus. [Ce qui est figé](docs/COMPATIBILITE.md).
- Les appels de fonctions vont 2,8 fois plus vite que dans la 0.5.0, et les boucles 7 fois, mesurés sur la
  même machine de GitHub.

Un seul changement touche des programmes existants, le dernier avant le gel de la syntaxe :

- Une valeur de départ qui construit quelque chose, comme `l=[]` ou `quand=maintenant()`, est refaite à
  chaque appel. Jusqu'à la 0.13.0, elle était calculée une fois : un programme qui comptait sur cette
  liste partagée doit la garder dans une variable et écrire `l=mémoire`.

Des programmes en réseau ou à paquets peuvent le remarquer :

- Module `réseau` : le corps d'une réponse doit avancer. Il dispose de 10 fois le `délai`, plus une
  seconde par Kio reçu.
- Module `réseau` : quand un nom a plusieurs adresses, le `délai` vaut pour leur ensemble, et chacune
  en reçoit une part.
- Module `réseau` : un service qui a 64 demandes en attente répond `503` aux suivantes.
- Module `réseau` : une redirection qui passe à `GET` ne garde aucun entête décrivant le corps.
- `feron paquet` : les noms réservés par Windows, comme `con`, `aux` ou `com1`, sont refusés. Git ne
  lance plus de crochet, et une installation qui échoue remet tous les anciens paquets.
- `feron vérifier` et les éditeurs ne lancent plus le Python du dossier `.venv` d'un projet : ouvrir
  un projet reçu d'ailleurs n'exécute rien. Ses bibliothèques ne sont alors pas vérifiées, sauf si
  vous avez activé son environnement ou réglé `FERON_PYTHON`.
- `exact` accepte un nombre dont seuls des zéros après le point dépassent les limites.
- La mémoire d'un programme qui remplit plusieurs listes ou dictionnaires ne grandit plus à chaque
  ajout.

## 0.13.0, décembre 2026

Le langage n'a pas changé : les programmes de la 0.12.0 marchent tels quels.

- Feron IDE : dans le dessin, un élément suit la souris et reste où vous le lâchez, au point près.
  Les autres ne bougent pas. Il s'aligne sur ses voisins quand il en est tout proche, et les flèches
  du clavier l'ajustent. « Placement libre » s'éteint pour ranger les éléments à la suite :
  [placer les éléments](docs/IDE.md#placer-les-éléments).
- Feron IDE : « Voir le code », au-dessus de la page, montre à côté du dessin le programme qu'il écrit.
  Un clic sur un élément y montre sa ligne.
- Feron IDE : la page du dessin a la taille de la fenêtre du programme, qui se règle à droite.
- Feron IDE : une lettre tapée puis effacée aussitôt n'ouvre plus la liste des mots.
- Module `écran` : `haut`, `droite`, `bas` et `gauche` placent un `Champ` entier, étiquette comprise.

## 0.12.0, décembre 2026

Le langage n'a pas changé : les programmes de la 0.11.0 marchent tels quels.

- Feron IDE : l'assistant complète le code pendant la frappe. À chaque pause, la suite proposée
  paraît en gris ; Tab l'accepte, Échap la refuse. Il demande l'extension Claude Code, un compte
  Anthropic et votre accord : [ce qui est envoyé](docs/EXTENSIONS_IDE.md#compléter-pendant-la-frappe).
- Feron IDE : le dessin montre la fenêtre du programme, avec son titre. Son logo se pose d'un clic,
  au coin gauche : choisissez une image PNG, l'IDE écrit le reste.
- Module `écran` : `lancer` et `Fenêtre` acceptent `logo="logo.png"`, une image PNG montrée au coin de
  la fenêtre et dans la barre des tâches. `fenêtre.changer_logo(…)` la remplace.
- Feron IDE : une extension livrée avec l'IDE se met à jour d'un clic.

## 0.11.0, décembre 2026

Le langage n'a pas changé : les programmes de la 0.10.0 marchent tels quels.

- Complétion : après `livre.`, le serveur de langage propose les champs et les méthodes de la
  classe de `livre`, parents compris, quand cette classe se déduit du programme. Les membres privés
  n'apparaissent que dans leur classe. Un nom accentué se trouve sans accent dans VS Code :
  `enumer` propose `énumérer`.
- Réseau : `servir` reçoit plusieurs clients à la fois. Un client lent ne fait plus attendre les
  autres. Votre fonction répond toujours à une demande à la fois.
- `feron paquet actualiser` prend la version suivante d'un paquet, ou de tous, et montre
  l'ancienne et la nouvelle. Un paquet du catalogue passe à la dernière version relue.
- Feron IDE : les blocs repliés le restent d'une séance à l'autre.
- Débogueur : essayé sur trois applications en plusieurs fichiers, dont l'affichage doit rester
  identique.
- Extension VS Code 0.5.0 : elle n'est plus une préversion. Ses
  couleurs sont comparées à celles du site sur tous ses exemples.

## 0.10.0, décembre 2026

Deux programmes de la 0.9.0 sont à corriger : celui qui prend une `fiche` ou un objet à égalité
propre comme clé, et celui qui donne une taille à un élément de `Grille`.

- Une `fiche`, ou un objet dont la classe définit `__égal__`, ne sert plus de clé de dictionnaire :
  deux objets égaux y donnaient deux clés. C'est aussi le cas des `Date`, `Moment`, `Durée`,
  `Montant` et `Ensemble` fournis. Prenez pour clé un champ, ou un tuple de champs.
- `renvoyer`, `rattraper` et `enfin` sont stables, comme `exige` et `garantit`.
- Feron IDE, dessin : un élément se redimensionne à la souris par huit poignées. Sa taille
  s'aligne sur celle de ses voisins et s'affiche pendant le geste. Deux clics sur un bord la
  rendent automatique.
- Feron IDE, dessin : boîte à outils et structure à gauche, page au milieu, réglages à droite,
  rangés par parties. Largeur et hauteur ont trois choix : Auto, Remplir ou Fixe.
- Feron IDE : sans projet à rouvrir, il s'ouvre sur l'accueil et les projets récents, et non
  plus sur le dossier de l'utilisateur. « Fermer le dossier » y revient.
- Écran : un élément de `Grille` qui a sa propre `largeur` ou `hauteur` la garde. Elle était
  ignorée : retirez-la pour que l'élément remplisse de nouveau sa case.

## 0.9.0, décembre 2026

Le langage n'a pas changé : les programmes de la 0.8.0 marchent tels quels.

- Feron IDE : un bloc se replie et se déplie, par la marge ou par Ctrl+Maj+K. La liste des
  fichiers montre ce qui a changé depuis la dernière version gardée avec Git.
  Une branche se change et se crée sans le terminal, d'un clic sur son nom.
- Feron IDE : Entrée ne double plus le retrait d'une ligne placée après le curseur.
- Éditeur : une méthode, un attribut ou un champ de fiche se renomme dans tout le projet, avec
  les classes liées par l'héritage. Les objets d'une liste sont suivis. Dans le doute, rien
  n'est changé et la ligne est donnée.
- Extension VS Code, publiée en préversion et essayée dans VS Code 1.151 : un avertissement
  n'est plus montré comme une erreur ; une demande faite pendant le démarrage n'est plus perdue ; « Exécuter » et F5
  enregistrent tous les fichiers Feron changés. Un renommage refusé pour une faute de syntaxe
  donne la faute et sa ligne.

## 0.8.0, décembre 2026

Nous ne connaissons aucun programme de la 0.7.0 à corriger. Ceux livrés avec elle sont essayés à
chaque changement.

### Langage et outils

- `modifie total`, au début d'une fonction : elle change la variable du programme ou de la
  fonction qui l'entoure. `tout ou rien` la remet comme avant si le bloc échoue. Expérimental.
- Éditeur : un renommage change tous les fichiers du dossier, imports compris. Dans le
  doute, rien n'est changé et la raison est donnée.
- Débogueur : une variable, un élément de liste ou un attribut se change pendant un arrêt.
- Module `cobol` : `REDEFINES`, une même zone lue de plusieurs façons.
- Catalogue : un paquet écrit en Feron s'ajoute et se cherche par son nom, sans son adresse.

### Feron IDE

- Un vrai terminal, avec ses couleurs. Plusieurs à la fois.
- Les versions du projet, avec Git : changements, comparaison, version gardée, retour en arrière.
- Les changements d'un assistant se relisent fichier par fichier, puis se gardent ou s'annulent.
- Plusieurs curseurs, parenthèses reliées, titre des blocs gardé en haut, menus.
- « Trouver les emplois » suit un nom dans tout le projet, et sert aussi dans VS Code.
- Une bibliothèque s'installe depuis le menu Lancer.
- Un installateur à part, Feron IDE, avec Feron et Python dedans. Il vit à côté de Feron.
- Toujours expérimental, et seulement sous Windows.

## 0.7.0, décembre 2026

Les raisons sont dans [Vision 1.0](docs/VISION_1.0.md).

### `pourquoi`

- Une somme montre ses 10 dernières parts au lieu de la dernière, puis « et 12 autres avant ».
- La réponse porte sur l'expression écrite : `pourquoi longueur(l)` dit « longueur(l) vaut 2 ».
- L'explication n'est plus fausse après une suppression, un tri, un `+=` ou une clé exacte. Ce qui
  manque est annoncé. Une donnée d'une `fiche` est montrée avec sa ligne.
- Une question ne change plus rien en mémoire. `pourquoi net comme raison` range la réponse.

### `toujours` et `tout ou rien`

- `tout ou rien` remet aussi ce qu'une fonction Python a changé dans une valeur de Feron.
- `feron verifier` donne des avertissements : formule `toujours` qui modifie quelque chose, méthode
  d'un objet Python dans `tout ou rien`, valeur de départ qui changera à la 1.0, `exact("0.1") == 0.1`.

### Grands entiers

- Un entier n'est plus limité à 64 bits : `2 ** 100` donne 1267650600228229401496703205376, avec ou
  sans Python. Avant, ce calcul était une erreur, sauf si un module Python était importé.
- La limite est d'un million de bits, soit environ 301 000 chiffres. Au-delà, c'est une erreur.
- Ils servent partout où un entier sert : clés, `pourquoi`, formats, JSON, `parallèle`, Python. Un
  rang, un `intervalle` et un tirage de `hasard` restent sur 64 bits.

### Bibliothèques Python

- `feron désinstaller flask` retire une bibliothèque, `feron lister` montre celles du projet et leur
  version, `feron actualiser` prend les dernières. `feron installer` reste la commande pour ajouter.
- 242 bibliothèques de 21 domaines, dont l'intelligence artificielle, sont installées et employées
  par un essai automatique. La liste est dans `feron/outils/bibliotheques_essayees.py`.
- Le même Feron est essayé avec chaque version de Python, de 3.9 à 3.15.
- `feron pip …` transmet tout à `pip`, dans l'environnement du projet, pour qui le connaît déjà.
- Quand le nom à installer n'est pas celui à importer, l'erreur le dit : pour `importer PIL`, elle
  propose `feron installer pillow`. 25 noms sont connus.
- `feron aide installer` explique une commande, avec des exemples ; `feron aide toujours`, un mot du
  langage. Chaque commande a sa fiche.
- `feron -v` et `feron version` donnent la version, comme `feron --version`.

### Exacts

- `diviser` s'emploie sans import.

### Programmes à corriger

- Une fonction, une classe, un import ou un `sauf … comme` ne remplace plus un nom `toujours`.
- Deux constructeurs dans une classe sont une erreur : le premier disparaissait en silence.
- Un paramètre annoncé `exact` refuse un `décimal`.
- `module.K = 9` est refusé si `K` est une constante du module.
- Un programme qui comptait sur l'erreur « le résultat est trop grand » au-delà de 64 bits reçoit
  maintenant le résultat.
- Avec Python, un calcul de Feron qui dépasse 301 000 chiffres devient une erreur. Un entier aussi
  long venu de Python reste utilisable.

### Corrections

- `quitter()` s'arrête même si `finalement` contient un `renvoyer`.
- `f"{a n'est pas 2}"`, `exige -a > 0`, `list: liste = []` et -9223372036854775808 sont acceptés.
- `renvoyer -x` renvoie bien `-x`, même si le programme a une variable `renvoyer`.
- Un `+=` refusé par un attribut ou un tuple ne modifie plus la liste.

## 0.6.0, décembre 2026

- `feron ide` (expérimental, Windows) : une fenêtre pour écrire, dessiner, exécuter et
  déboguer. Une interface s'y dessine en glissant ses éléments, et le programme s'écrit à
  mesure. Un clic sur un bouton du dessin propose ce qu'il peut faire aux autres éléments.
  L'installateur l'ajoute au menu Démarrer. Voir [Feron IDE](docs/IDE.md).
- Extensions de Feron IDE : un dossier ajoute des commandes à l'IDE. Trois sont livrées,
  dont une pour parler avec Claude Code, l'assistant d'Anthropic, à côté du code. Il
  s'installe à part et demande un compte. La conversation a été essayée avec un programme
  de remplacement, pas encore avec le vrai Claude Code. Voir [Extensions](docs/EXTENSIONS_IDE.md).
- Module `parallèle` (expérimental) : répartit un calcul sur plusieurs cœurs. Chaque
  tâche travaille sur une copie de ses données et n'emploie pas Python.
- Module `réseau` (expérimental) : demandes et téléchargements en HTTP et HTTPS, petit
  serveur, sans Python. HTTPS est essayé sous Windows, Linux et macOS. Voir la
  [proposition](docs/propositions/FER-0002-reseau.md).
- Moteur : les fonctions et les boucles sont traduites en opérations avant d'être exécutées.
  Sur un ordinateur, boucles 2,7 fois plus rapides, appels 1,6 fois, textes inchangés. Voir
  [Performances](docs/PERFORMANCES.md).
- `fichiers.lire_octets`, `écrire_octets` et `ajouter_octets` : le contenu brut d'un
  fichier, en entiers de 0 à 255. `lire_octets(chemin, position, combien)` lit par morceaux.
- `dates` connaît les fuseaux horaires : `vers_fuseau`, `depuis_fuseau`, `décalage` et
  `maintenant_dans`. Les règles viennent du système de l'ordinateur.
- Module `cobol` : lit et écrit les fichiers d'un programme COBOL à partir de sa description
  (*copybook*) : textes EBCDIC, COMP-3, binaire, tableaux fixes. Pas encore essayé sur un
  fichier venu d'un vrai ordinateur IBM. Voir [Feron Métier](docs/METIER.md#module-cobol).
- `feron concevoir` refuse un fichier auquel du code a été ajouté, ou qui a changé depuis son
  ouverture : l'enregistrer en aurait effacé une partie.

## 0.5.0, 24 décembre 2026

### Extension `.fe`

- Un fichier Feron se termine par `.fe`. L'ancienne extension, `.feron`, est
  toujours lue ; si les deux existent, `.fe` l'emporte.

### Vocabulaire (expérimental)

- `renvoyer`, `rattraper`, `enfin` ; `pour chaque x dans l` ; `x pas dans l` ;
  `a est b`, `a n'est pas b` ; `x est un T` ; `importer a depuis m` ; `constante`.
- `feron vocabulaire` explique un mot, `feron moderniser` remplace les anciens.
  Voir [Vocabulaire](docs/VOCABULAIRE.md).

### Objets (expérimental)

- Attributs déclarés, `constructeur`, `propriété`, visibilité vérifiée, interfaces,
  classes abstraites et finales, `hérite de`, `respecte`. Voir [Classes et objets](docs/OBJETS.md).
- Le type d'un attribut déclaré est vérifié à l'exécution ; `liste[entier]`, `texte ou rien`.

- `fiche Client:` (prototype) : des champs, leurs règles et leurs valeurs calculées,
  sans constructeur à écrire. Voir [Langue](docs/LANGUE.md).

### Feron Métier (expérimental)

- `exact("12.50")` : un nombre décimal exact. Un calcul est juste ou refusé, jamais arrondi en silence.
- Module `métier` : `diviser`, `répartir`, `Montant`, enregistrements de largeur
  fixe, lecture par lots avec reprise, tri de grands fichiers. Voir [Feron Métier](docs/METIER.md).
- `fichiers.lire_lot(chemin, position, combien)` lit un fichier de toute taille par morceaux.

### Feron UI (prototype, Windows)

- Module `écran` : applications graphiques peintes par un moteur écrit pour Feron.
  Voir [Feron UI](docs/ECRAN.md) et ses limites.
- Rôle, nom et valeur de chaque élément donnés aux lecteurs d'écran de Windows.
- `ListeLongue` et `Tableau(hauteur_ligne=…)` : 100 000 lignes, seules les visibles sont décrites.
- Glisser-déposer : `déplaçable`, `au_dépôt`, `figé`.
- `feron concevoir` : un premier concepteur visuel, à la souris ou au clavier, qui écrit du Feron.

### Outils

- `feron formater`, avec `--vérifier` pour l'intégration continue.
- `feron suivre` : le code change sans perdre l'état d'une application Feron UI.
- `feron profiler` : le temps de chaque fonction.
- `feron tester` et le module `attentes`.
- `feron deboguer` (expérimental) : points d'arrêt, pas à pas et variables, dans VS Code
  avec F5 ou dans un éditeur qui parle le Debug Adapter Protocol. Voir [Outils](docs/OUTILS.md).
- `feron diagnostic` examine l'installation sans rien changer.
- `feron serveur` renseigne un éditeur ; une extension VS Code s'en sert.
- `feron paquet` écrit `paquets.verrou` : les dépendances d'un paquet gardent leur
  version d'une machine à l'autre.
- `feron paquet ajouter ADRESSE.git#dossier` prend un paquet rangé dans un dossier
  d'un dépôt.

### Bibliothèque

- `motifs` : expressions régulières, sans Python. Chaque recherche prend un temps
  proportionnel au texte, même avec un motif piégé.
- `dates` : `Moment` et `Durée`, `maintenant()`, `maintenant_universel()`, `lire_moment(…)`.
  Un moment ne connaît pas son fuseau horaire.
- `chemins` : `joindre`, `nom`, `parent_de`, `extension`, `absolu`, `relatif`, avec `/` partout.
- `ensembles` : `en_ensemble([1, 2])`, `union`, `commun`, `sans`, `est_inclus`.
- `textes` : `normaliser`, `sans_accents`, `se_ressemblent`, et `clé_de_tri` pour ranger
  « école » avant « facile ».
- `fichiers.parcourir(dossier)`, `fichiers.modifié(chemin)`.
- `programme.arguments()` : ce qui suit le nom du programme.
- `programme.variable(nom, défaut)` lit une variable d'environnement ;
  `programme.signaler(texte)` écrit sur la sortie d'erreur.
- `fichiers.remplacer(chemin, contenu)` : l'ancien contenu ou le nouveau, jamais
  un mélange.

### Expérimental

Peut changer ou disparaître sans délai.

- `exige` et `garantit`, et la classe `ErreurContrat`.
- `feron --isolé`, `--tours N`, `--mémoire N` (en Mio), `--enregistrer JOURNAL`, `--rejouer JOURNAL`.
- `feron verifier --types`, et `feron --types` pour vérifier pendant l'exécution.
- Huit bibliothèques officielles, à installer : `validation`, `journal`, `commandes`,
  `base`, `client_http`, `web`, `canaux` (WebSocket) et `fenetres`. Voir [Bibliothèques](docs/BIBLIOTHEQUES.md).

### Moteur

- Les objets qui se désignent entre eux sont libérés pendant l'exécution. Avant, ils
  attendaient la fin du programme. `programme.libérer()` le fait tout de suite.
- Dictionnaires plus compacts, lecture directe des noms et des constantes, textes
  assemblés sans copie. Mesures dans [Performances](docs/PERFORMANCES.md).

### Correction

- Un module Python employé par un sous-module (`depuis dossier importer fichier`,
  `importer a.b`) est trouvé : Feron ne chargeait pas toujours Python dans ce cas.
- Sous Windows, arrêter de force `feron` arrête aussi le Python qu'il a lancé.

### Vitesse

- Un programme qui crée énormément d'objets peut demander 20 à 30 % de temps en plus :
  c'est le prix du ramasseur. Les autres ne changent pas nettement.

### Compatibilité

Aucun programme juste de la 0.4.0 ne doit changer de résultat. À savoir :

- `attentes`, `programme`, `motifs`, `chemins`, `ensembles` et `textes` sont des modules fournis. Un fichier de votre
  projet qui porte ce nom garde la priorité ; un paquet ne peut plus
  prendre ces noms.
- `ErreurContrat` est un nom fourni de plus. Si vous le définissez, le vôtre gagne.
- `retourner`, `sauf` et `finalement` marchent toujours ; l'éditeur propose
  `renvoyer`, `rattraper` et `enfin`. `feron moderniser` fait le remplacement.
- Les mots nouveaux restent des noms : `est = 3` et une fonction `renvoyer(x)` marchent.
- `écran` et `métier` sont des modules fournis de plus ; votre fichier du même nom garde la priorité.
- `exact` est un nom fourni de plus. Si vous le définissez, le vôtre gagne.
- `fiche Nom:` suivi d'une fin de ligne était une erreur de syntaxe. `fiche = 3` reste une variable.
- `exige x` et `garantit x`, en début d'instruction, étaient des erreurs de
  syntaxe ; ce sont maintenant des contrats. `exige = 3` reste une variable.
