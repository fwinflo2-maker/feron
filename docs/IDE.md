# Feron IDE

Il y en a deux, à choisir selon la machine et le travail. Les deux peuvent être installés ensemble.

| | Feron IDE | Feron IDE léger |
| --- | --- | --- |
| Bâti sur | la base ouverte de VS Code (VSCodium 1.143) | Rust et [Feron UI](ECRAN.md) |
| Systèmes | Windows, macOS et Linux | Windows |
| Extensions | toutes celles d'[Open VSX](https://open-vsx.org), avec leurs programmes | les siennes ; thèmes et extraits d'Open VSX |
| Dessin d'interfaces | ouvre l'édition légère, sous Windows | compris |
| Taille | plusieurs centaines de Mo | environ 20 Mo à télécharger, avec Feron et Python |

## Feron IDE

Il s'installe avec Feron, Python et Atlas : rien d'autre n'est à préparer. L'interface est en français
dès la première ouverture (« Configurer la langue d'affichage » en propose d'autres) et les couleurs sont celles de Feron, « Feron nuit » et « Feron jour ».

- L'accueil crée un programme, un projet ou un site [Atlas](ATLAS.md).
- Un programme Feron s'exécute, se débogue et se vérifie avec [l'extension du langage](../editeurs/vscode/README.md),
  déjà installée.
- « Voir le site Atlas à côté du code » montre le site pendant qu'on l'écrit.
- Le panneau Extensions cherche et installe depuis Open VSX : langages, thèmes, Git, bases de données,
  assistants. Le magasin de Microsoft est réservé par contrat à ses propres produits ; la plupart des
  extensions connues sont publiées sur les deux.
- VSCodium, sa base, est construit sans l'envoi de statistiques de Microsoft.

Il est fabriqué par [`editeurs/ide`](../editeurs/ide) à partir d'une version précise de VSCodium, vérifiée par
son empreinte. Ses installateurs ne sont pas signés : Windows et macOS demandent une confirmation à la
première ouverture.

## Feron IDE léger

`feron ide` ouvre une fenêtre pour écrire, dessiner, exécuter et déboguer un
programme Feron. Il est écrit en Rust, avec le moteur de [Feron UI](ECRAN.md) :
ni navigateur, ni bibliothèque extérieure.

**Expérimental.** Depuis la 0.6.0. Il demande Windows, le
seul système où Feron UI ouvre une fenêtre. Pour la compiler : l'option `bureau`.

```
feron ide               rouvre le dernier projet et ses onglets
feron ide mon-projet    ouvre un dossier
feron ide essai.fe      ouvre un fichier et son dossier
```

Sans projet à rouvrir, l'IDE montre l'accueil et les projets récents. Il n'ouvre pas
de lui-même votre dossier personnel, le bureau ou les documents : un projet est un
dossier que vous choisissez. « Fermer le dossier », dans le menu Fichier, revient à l'accueil.

## Ce qu'il fait

| Partie | Contenu |
| --- | --- |
| Fichiers | arborescence, couleur de ce qui a changé depuis la dernière version, onglets, création, renommage, corbeille, fichiers changés par un autre programme |
| Écriture | plusieurs curseurs (Ctrl+Maj+D, Ctrl+Maj+M), parenthèses reliées, titre des blocs gardé en haut, blocs qui se replient (Ctrl+Maj+K), couleurs, annulation, recherche et remplacement, recherche dans le projet, commentaires, mise en page |
| Aide | erreurs pendant la frappe, suites possibles, explication d'un mot, définition, emplois et nouveau nom dans tout le projet, retour à l'endroit précédent, plan |
| Exécution | sortie au fur et à mesure, réponses au clavier, essais et vérification du projet |
| Terminal | de vraies consoles Windows (Ctrl+Maj+J), où `feron` est toujours trouvé |
| Débogage | points d'arrêt dans la marge, pas à pas, pile, variables, calcul d'une expression |
| Versions | avec Git : fichiers changés, comparaison, version gardée, retour en arrière, lignes changées dans la marge, branches |
| Dessin | éléments glissés sur la page et redimensionnés à la souris, actions des boutons, réglages, code et dessin côte à côte |
| Assistant | la suite du programme, proposée pendant la frappe : Tab l'accepte, Échap la refuse. Avec l'extension [Claude Code](EXTENSIONS_IDE.md#compléter-pendant-la-frappe), à activer |
| Extensions | commandes ajoutées à l'IDE, et conversation avec [Claude Code](EXTENSIONS_IDE.md) ; ce qu'il change se relit, se garde ou s'annule |

## La fenêtre

La disposition est celle des éditeurs de code courants, avec le style de Feron.

| Zone | Ce qu'on y trouve |
| --- | --- |
| En haut | menus, recherche d'un fichier ou d'une commande, exécution, panneaux à montrer |
| Bord gauche | fichiers, éléments du dessin, recherche, versions, plan, débogueur, extensions ; commandes, raccourcis et thème en bas |
| Centre | onglets, chemin du fichier, code avec miniature, dessin ou les deux |
| À droite | conversation avec un assistant, si une extension en ajoute un |
| En bas | sortie du programme, problèmes, terminaux |
| Dernière ligne | état, branche Git, erreurs, place du curseur, thème |

Ctrl+P trouve un fichier ; `>` y passe aux commandes. Ctrl+Maj+P montre toutes les
commandes, et Maj+F1 leurs raccourcis. Une icône dit son nom quand la souris s'y
arrête. Les panneaux se règlent en tirant leur bord, et gardent leur taille d'une
fois à l'autre. Quatre thèmes sont livrés : sombre au départ, papier, contraste et clair ; le panneau
Extensions en ajoute d'autres, pris sur [Open VSX](EXTENSIONS_IDE.md#thèmes-et-extraits-dopen-vsx).

Un bloc se replie par le chevron qui apparaît à gauche de sa première ligne, et se rouvre
par le même chevron ou par ses trois points. Rien n'y est caché longtemps : y aller, par une
recherche, une erreur ou l'arrêt du débogueur, le rouvre.

Dans la liste des fichiers, avec Git : bleu et « M » pour un fichier modifié, vert et « N »
pour un nouveau, rouge et « C » pour un conflit. Un point marque un dossier qui en contient.
L'orange reste pour ce qui n'est pas enregistré, et le rouge avec un nombre pour les erreurs.

### Changer de branche

Un clic sur le nom de la branche, en bas à gauche, montre toutes les branches : celles d'ici,
puis celles qui sont seulement sur un dépôt distant. Taper filtre la liste, ou nomme une
branche à créer. « Changer de branche » et « Nouvelle branche » sont aussi dans le menu Fichier.

- Créer une branche ne change aucun fichier : le travail en cours suit.
- Avant de changer, l'IDE propose d'enregistrer les onglets.
- Si l'autre branche remplaçait un travail pas encore gardé, rien ne change, et la sortie nomme
  les fichiers.
- Les fichiers ouverts se relisent ; ceux que l'autre branche n'a pas se ferment.

## Dessiner

F4 passe du code au dessin, puis aux deux côte à côte. Les boutons **Code**, **Dessin** et
**Les deux**, en haut à droite, font de même.

| Place | Ce qu'on y trouve |
| --- | --- |
| À gauche | les éléments à glisser sur la page, puis la structure du dessin |
| Au-dessus de la page | annuler, rétablir, les cadres autour de l'élément choisi, le placement libre, voir le code, monter, descendre, dupliquer, retirer |
| Au milieu | la fenêtre du programme : son logo au coin gauche, son titre, puis la page |
| À droite | les réglages de l'élément choisi ; sous la page si la place manque |

### Placer les éléments

Tirez un élément : il suit la souris et reste exactement où vous le lâchez. Il peut en
recouvrir un autre, entrer dans une carte ou en sortir. Les autres ne bougent pas.

- Sa place s'affiche pendant le geste. Près d'un bord ou du milieu d'un voisin, il s'y
  aligne ; un trait le montre.
- Échap abandonne le geste. Ctrl+Z l'annule en une fois.
- Les flèches le déplacent d'un point, et de dix avec Maj.
- Les réglages donnent sa place en chiffres, sous « Position ».

Le programme reçoit `gauche=…` et `haut=…`, mesurés depuis le coin du cadre. La page est à
la taille de la fenêtre, qui se règle en cliquant sur son titre : une place choisie dans le
dessin est la même une fois le programme lancé. Une page plus grande que l'écran défile à la
molette, avec Maj de gauche à droite, et d'elle-même quand un élément tenu approche du bord.

Ces places sont fixes : elles ne suivent pas une fenêtre qu'on agrandit. Pour une
interface qui s'adapte, éteignez **Placement libre** : les éléments se rangent alors l'un
après l'autre. « Ranger les éléments à la suite », dans les réglages d'un cadre, y remet
ceux qui étaient posés librement. Une `Grille` et un `Défilant` rangent toujours les leurs.

### Voir le code du dessin

**Voir le code**, au-dessus de la page, ouvre à côté d'elle le programme que le dessin écrit.
Chaque geste s'y lit aussitôt, et un clic sur un élément montre sa ligne. Le code se
modifie aussi à la main : le dessin le suit.

### Le logo et le titre de la fenêtre

Cliquez sur **Logo**, au coin gauche de la fenêtre dessinée, puis sur une image PNG. Elle s'affiche
aussitôt, et `lancer` reçoit `logo="…"`. Une image rangée ailleurs est copiée à côté du programme,
qui se déplace ainsi avec elle. Un nouveau clic la change ou la retire.

Un clic sur le titre de la fenêtre ouvre ses réglages à droite.

### Changer une taille

Cliquez sur un élément, puis tirez une des huit poignées autour de lui : bouton, champ,
grille, carte, texte ou autre. Sa taille s'affiche pendant le geste.

- Elle prend celle d'un voisin, le bord d'un autre élément ou toute la place quand elle
  en est proche ; un trait le montre. Sinon, elle avance de 4 points en 4 points.
- Échap abandonne le geste. Ctrl+Z l'annule en une fois.
- Deux clics sur un bord rendent la taille automatique.

Les réglages donnent les mêmes tailles. « Auto » suit le contenu, « Remplir » prend toute
la place et « Fixe » demande des points, ou une part comme `50%`. Le programme reçoit
`largeur`, `hauteur` ou `grandir`.

Un `Séparateur` n'a que sa largeur à régler. Un `Ressort` prend la place libre et la page
suit la fenêtre : ils n'ont pas de poignées.

### Ce qui est écrit

Le programme reste la seule source : le dessin est lu dans
`fonction vue(valeurs, gestes):` et récrit à cette place. L'IDE récrit aussi les
actions, la ligne qui importe `écran` et celle qui lance la vue. Le reste du fichier
n'est pas touché. Chaque geste s'annule avec Ctrl+Z, comme une frappe.

### Dire ce que fait un bouton

Cliquez sur un bouton du dessin : une liste propose des actions, d'après les éléments
présents. Avec un champ « Nom » et un texte « Message », elle propose de vider « Nom »,
ou de montrer « Nom » dans « Message ». Le choix s'écrit aussitôt dans le programme :

```feron
fonction au_clic_envoyer():
    valeurs["Message"] = "Bonjour " + valeurs.obtenir("Nom", "")
    valeurs["Nom"] = ""
```

- Dans une phrase, `{Nom}` est remplacé par la valeur de l'élément « Nom ».
- Un champ, une case ou un curseur agit aussi, quand sa valeur change.
- Changer le nom d'un élément change les actions qui parlent de lui et sa valeur de
  départ, mais pas les lignes écrites à la main.
- Ce que vous écrivez à la main dans une de ces fonctions est gardé, à sa place.
- Retirer un élément retire aussi sa fonction, sauf si elle contient des lignes écrites à
  la main ou sert à un autre élément.

Deux éléments qui agissent ou se remplissent ne portent pas le même nom. Un élément
ajouté devient « Nom 2 » ; un nom déjà pris est refusé.

Une option que le dessin ne connaît pas est gardée telle quelle. S'il rencontre
un élément qu'il ne comprend pas, une boucle par exemple, il refuse de dessiner
et montre la ligne, plutôt que de perdre du code.

## Comment c'est fait

L'IDE ne comprend pas le langage. Il lance la commande `feron` et lui parle :

| Besoin | Programme | Protocole |
| --- | --- | --- |
| Erreurs, suites, définitions | `feron serveur` | LSP |
| Exécution et débogage | `feron deboguer` | DAP |
| Essais, vérification, projet neuf | `feron tester`, `feron verifier`, `feron nouveau` | leur sortie |

Ce qu'il montre est donc ce que montrent la ligne de commande et VS Code.

| Fichier de `src/ide/` | Rôle |
| --- | --- |
| `mod.rs` | état, commandes et gestes |
| `vue.rs` | description de la fenêtre |
| `langage.rs`, `seance.rs` | conversation avec le serveur et le débogueur |
| `cadre.rs` | titre et logo de la fenêtre, dans l'appel à `lancer` |
| `dessin.rs`, `actions.rs` | lecture et écriture d'une vue, et de ce que font ses éléments |
| `conversation.rs` | échanges avec l'assistant d'une extension |
| `souffleur.rs` | suite proposée pendant la frappe |
| `extensions.rs`, `catalogue/` | extensions, et celles qui sont livrées |
| `relecture.rs` | changements d'un assistant, à garder ou à annuler |
| `git.rs`, `branches.rs`, `differences.rs` | versions du projet, branches, comparaison de deux textes |
| `terminal.rs` | terminaux ; leur écran est dans `ecran/src/terminal.rs` |
| `fichiers.rs`, `service.rs`, `couleurs.rs` | disque, processus, couleurs |
| `essais.rs` | essais, par de vrais gestes, sans fenêtre |

L'éditeur de texte est un élément de Feron UI, dans `ecran/src/editeur.rs`. Les icônes
sont dessinées pour Feron, dans `ecran/src/icones.rs`.

`feron-ide.exe` est un petit lanceur : il ouvre `feron ide` sans fenêtre de console. Le
menu Démarrer et « Modifier avec Feron IDE », dans l'explorateur, l'emploient.

## Limites

- Windows seulement.
- Un fichier de plus de 2 Mo, ou qui n'est pas en UTF-8, n'est pas ouvert.
- Git doit être installé. Réunir deux branches, en supprimer une, envoyer et recevoir se font
  dans le terminal.
- L'assistant vient d'[une extension](EXTENSIONS_IDE.md). Sans elle, l'IDE n'envoie rien.
- Les extensions de VS Code ne fonctionnent pas ici.
- Le dessin ne lit pas les boucles, les conditions ni les fonctions qu'une vue
  appelle.
- Les actions du dessin changent des valeurs. Montrer ou cacher un élément, ouvrir une autre
  fenêtre ou lire un fichier s'écrit dans le code.
- Renommer s'arrête sans rien changer si un fichier du projet qui emploie le nom ne se lit pas,
  ou si l'on ne sait pas de quelle classe est un objet : [règles](OUTILS.md#serveur-de-langage).
- La relecture des changements d'un assistant s'arrête à 3000 fichiers et 24 Mo par projet.
