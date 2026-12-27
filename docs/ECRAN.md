# Feron UI

Des applications graphiques écrites en Feron, peintes par un moteur écrit pour
Feron. Module `écran`, statut : **prototype fonctionnel, expérimental**. Il est
arrivé dans la 0.5.0. Tout peut encore changer.

| Système | Fenêtre | Image sans fenêtre (`Essai`) |
| --- | --- | --- |
| Windows 11 | essayé, sur un ordinateur, à l'échelle 1 | essayé |
| Linux, macOS | non implémentée | le code le prévoit, jamais essayé |
| Navigateur, téléphone | non implémentée | non implémentée |

## Un premier programme

```feron
importer Bouton, Colonne, Texte, Titre, lancer depuis écran

état = {"nombre": 0}
toujours message = f"{état['nombre']} passages"

fonction compter():
    état["nombre"] += 1

fonction vue():
    renvoyer Colonne(
        Titre("Accueil"),
        Texte(message),
        Bouton("Ajouter", compter, variante="principal"),
        espace=16, intérieur=24,
    )

lancer(vue, "Accueil", 480, 320)
```

Une **vue** est une fonction qui décrit ce qu'il faut montrer. Après chaque
action, elle est décrite à nouveau ; le moteur compare et ne repeint que ce qui a
changé. Il n'y a pas de second système réactif : `toujours` suffit.

Pour un morceau qui garde son état, héritez de `Composant` et écrivez `rendu(soi)`.
Dans une liste qui change d'ordre, donnez une `clé` à chaque élément.

## Éléments

| Famille | Éléments |
| --- | --- |
| Placer | `Colonne`, `Ligne`, `Grille`, `Pile`, `Défilant`, `Ressort`, `Carte`, `Séparateur` |
| Montrer | `Texte`, `Titre`, `Indicateur`, `Progression`, `Courbe`, `Barres`, `Tableau` |
| Agir | `Bouton`, `Champ`, `Case`, `Curseur`, `Choix`, `Dialogue` |

Options communes :

- **taille** : `largeur`, `hauteur` (en points ou `"50%"`), `largeur_min`,
  `largeur_max`, `hauteur_min`, `hauteur_max`, `grandir` ;
- **place** : `espace`, `intérieur`, `aligner`, `répartir`, `retour` (à la ligne),
  `défiler`, `colonnes`, `largeur_case` (un élément de `Grille` remplit sa case,
  sauf s'il a sa propre `largeur` ou `hauteur`), et `haut`, `droite`, `bas`, `gauche` pour
  poser un élément à cette distance des bords de son cadre, hors de la file ;
- **aspect** : `fond`, `couleur`, `bordure`, `rayon`, `ombre`, `opacité`, `taille`,
  `gras`, `abréger` ;
- **mouvement** : `animer`, la durée en millisecondes d'un changement de place, de
  couleur ou d'opacité. Si Windows demande de réduire les animations, elles sont coupées.

Une option inconnue est une erreur qui la nomme. Les couleurs d'un thème ont un nom
(`"surface"`, `"accent"`, `"discret"`, `"danger"`…) : changer de thème change tout.
Quatre thèmes : `clair`, `sombre`, `papier`, `contraste`.

`lancer(vue, titre, largeur, hauteur, thème=…, raccourcis={"ctrl+n": f},
rythme=1000, au_rythme=f, logo="logo.png")` ouvre une fenêtre. Pour plusieurs fenêtres : `Fenêtre(…)`
pour chacune, puis `suivre_fenêtres()`.

`logo` est une image PNG. Elle paraît au coin gauche de la fenêtre et dans la barre des tâches.
Son chemin part du dossier courant, sinon de celui du programme. `fenêtre.changer_logo("autre.png")`
la remplace.

## Tester sans fenêtre

```feron
importer Bouton, Champ, Colonne, Essai, Texte depuis écran

état = {"nom": "", "envoyé": faux}

fonction nommer(nom):
    état["nom"] = nom

fonction envoyer():
    état["envoyé"] = vrai

fonction vue():
    renvoyer Colonne(Champ("Nom", état["nom"], nommer), Bouton("Envoyer", envoyer, désactivé=état["nom"] == ""), Texte("reçu") si état["envoyé"] sinon rien)

essai = Essai(vue)
essai.remplir("Nom", "Awa")
essai.cliquer("Envoyer")
afficher(essai.contient("reçu"), état["nom"])
```

```text
vrai Awa
```

`Essai` emploie le même moteur que la fenêtre. `cliquer`, `remplir`, `toucher`
(clavier), `dimensionner`, `lire`, `capturer("image.png")`, `mesures()`. Un élément
caché par un dialogue ne se laisse pas cliquer, comme en vrai.

## Outils

- **F12** montre le contour, la taille et le nom de l'élément sous la souris.
- `mesures()` rend le nombre d'éléments, le temps de disposition et de peinture en
  microsecondes, les pixels repeints et le nombre d'images.
- [La galerie](../applications/galerie) montre les composants dans les quatre thèmes.
- `feron suivre app.fe` relit les fichiers modifiés sans fermer la fenêtre : les
  variables et les objets gardent leur valeur, les fonctions et les classes changent. Une
  erreur de syntaxe s'affiche et l'ancienne version continue. Un attribut ajouté à une classe
  n'existe que dans les objets créés ensuite.
- `feron profiler app.fe` donne, à la fermeture, le temps de chaque fonction.
- `feron concevoir vue.fe` ouvre le concepteur visuel.

## Concepteur visuel

Une [application](../applications/concepteur) écrite avec Feron UI. À gauche les éléments à
ajouter, au milieu la page, à droite sa structure et les réglages de l'élément choisi.

- **À la souris** : glissez un élément depuis la palette, ou d'un endroit à l'autre de la page
  ou de la structure. Un trait montre où il ira, un cadre signale qu'il entrera dedans. Échap annule.
- **Au clavier** : Monter, Descendre, Ctrl+Z, Ctrl+S.

Il écrit une fonction `vue(valeurs, gestes)`, du Feron ordinaire, et sait la relire. Il refuse
un fichier qu'il ne comprend pas en entier, ou auquel du code a été ajouté, et ne l'écrase jamais.

Pas encore : les formes calculées (listes, conditions), les couleurs, les composants du
programme, le choix de plusieurs éléments.

[Feron IDE](IDE.md) reprend ce concepteur en Rust, à côté du code, avec les couleurs et les actions
des boutons. Ce concepteur-ci ne rouvre pas un fichier où l'IDE a écrit une action.

## Glisser-déposer

```feron
importer Colonne, Essai, Texte depuis écran

ordre = ["lire", "écrire", "compter"]

fonction poser(quoi, place):
    afficher("reçu :", quoi, place)

fonction vue():
    renvoyer Colonne(*[Texte(nom, déplaçable=nom, au_dépôt=poser, dépôt="autour") pour nom dans ordre])

Essai(vue).glisser("lire", "compter", "après")
```

```text
reçu : lire après
```

`déplaçable` est le texte remis à qui reçoit l'élément. `dépôt` dit où l'on peut lâcher :
`"dans"` (par défaut), `"autour"` (avant ou après) ou `"partout"`. `figé=vrai` montre un contenu
qui ne réagit pas. Prévoyez toujours un autre moyen que la souris pour faire la même chose.

## Architecture

    vue Feron → dictionnaires → arbre → disposition → zones changées → peinture → fenêtre
     écran.fe   bureau.rs   arbre.rs  disposition.rs  moteur.rs     peinture.rs  windows.rs

| Partie | Rôle |
| --- | --- |
| `src/fournis/écran.fe` | l'API, en Feron |
| `src/bureau.rs` | traduit les descriptions, avec des erreurs en français |
| `ecran/` | le moteur, qui ne connaît pas Feron |
| `ecran/src/editeur.rs` | l'éditeur de plusieurs lignes ; seul l'IDE l'emploie, `écran.fe` ne le propose pas |
| `ecran/src/windows.rs` | la fenêtre |
| `ecran/src/acces.rs` | les lecteurs d'écran ; avec `windows.rs`, les deux seuls fichiers du moteur avec du code `unsafe` |

`monde.rs` ne voit qu'une fonction, `agir(action, valeurs)`. Le reste de Feron ne
dépend pas du moteur : sans l'option de compilation `bureau`, il n'y est pas.

### Décisions

| Question | Choix | Raison |
| --- | --- | --- |
| Peindre avec le processeur ou la carte graphique | processeur | aucune dépendance, même image partout, testable sans écran ; une interface change peu de pixels à la fois |
| Mode retenu, immédiat, ou mixte | mixte | la vue est redécrite, simple à écrire ; l'arbre est retenu, donc le focus, le défilement et les animations restent |
| Réutiliser Qt, GTK, un navigateur | non | le projet demande un moteur à lui |
| Bibliothèques Rust (winit, wgpu, cosmic-text) | non | plusieurs dizaines de dépendances pour un noyau qui n'en a aucune ; à revoir pour Linux et macOS |

Une peinture par la carte graphique remplacerait `peinture.rs` et `toile.rs` ; la
disposition et les événements n'y touchent pas.

### Dépendances et licences

| Élément | Nature |
| --- | --- |
| Moteur, disposition, lecture des polices, PNG | écrit pour Feron, licence MIT |
| `user32`, `gdi32`, `dwmapi`… | fonctions de Windows, déclarées à la main |
| Segoe UI et autres polices | lues sur l'ordinateur, jamais distribuées |
| Paquets Rust | aucun |

## Mesures

Intel Core i5-4300U, 8 Go, Windows 11, fenêtre de 1000 × 700, programme
`applications/mesures/ecran.fe`, un ordinateur. Une étiquette change ;
temps pour décrire, placer et repeindre.

| Éléments | Total | Disposition | Peinture | Pixels repeints | Tout repeindre |
| --- | --- | --- | --- | --- | --- |
| 102 | 1,7 ms | 0,2 ms | 0,1 ms | 3 578 sur 756 223 | 16,2 ms, premières lettres comprises |
| 1 002 | 10,4 ms | 2,2 ms | 0,7 ms | 3 318 sur 754 263 | 5,5 ms |
| 4 002 | 44,5 ms | 14,3 ms | 1,9 ms | 3 315 sur 754 141 | 5,9 ms |

Le plus long est la description, exécutée par l'interpréteur. Au-delà d'environ mille
éléments visibles, une action peut dépasser une image à 60 par seconde : montrez une
page à la fois, ou employez `ListeLongue`. Au repos, la démonstration n'emploie pas de processeur (0 ms en 3 s)
et tient dans 28 Mo.

## Longues listes

`ListeLongue(nombre, ligne, hauteur=40)` ne décrit que les lignes visibles : `ligne(rang)` en
décrit une. `Tableau(…, hauteur_ligne=40)` fait de même. Avec 100 000 lignes, environ 150
éléments sont décrits à la fois. Toutes les lignes ont la même hauteur.

## Accessibilité

- Tout au clavier (Tab, Maj+Tab, Entrée, Espace, flèches, Échap), focus visible, focus retenu
  par un dialogue, thème à fort contraste, animations réduites.
- **Lecteurs d'écran, sous Windows** : le moteur répond à UI Automation. Chaque élément donne
  son rôle, son nom et sa valeur ; on peut l'activer, écrire dans un champ, régler un curseur.
  `annoncer=vrai` fait lire un texte qui change, `muet=vrai` évite de lire deux fois la même chose.

Vérifié avec le client UI Automation de Windows (`outils/lecteur.ps1`), pas encore avec Narrateur,
NVDA ou JAWS ni par une personne aveugle. Jusque-là, ne présentez pas une application comme
accessible.

## Limites

- Pas de fenêtre sous Linux ni macOS.
- Pas d'écriture de droite à gauche, ni de ligatures, ni de saisie composée
  (chinois, japonais).
- Pas de toucher, de menus, de plein écran, d'images dans la vue.
- Dans un programme qui emploie Python, les tâches de fond de Python attendent pendant que la
  fenêtre attend un geste.
- Un long calcul fige la fenêtre : les actions s'exécutent l'une après l'autre.

## Linux et macOS : étude

Aucune fenêtre n'existe sur ces systèmes, et rien n'a pu y être essayé : le projet n'a qu'un
ordinateur sous Windows. Voici ce que le travail demande.

| Partie | Linux | macOS |
| --- | --- | --- |
| Peinture, disposition, événements | déjà communs | déjà communs |
| Fenêtre | X11 : un protocole d'octets sur une prise locale, faisable sans bibliothèque ni `unsafe`, et lisible sous Wayland par XWayland | AppKit, par le moteur Objective-C : du code `unsafe` |
| Image | envoi de la zone changée (`PutImage`) | une image dans la couche de la vue |
| Clavier | table des touches du serveur ; la saisie composée demande un autre protocole | fournie par AppKit |
| Polices | dossiers du système à essayer | dossiers du système à essayer |
| Lecteurs d'écran | AT-SPI, par D-Bus : le plus long | NSAccessibility |

Décision : Linux par X11 d'abord, sans dépendance, à condition de l'essayer sur un vrai bureau et
en intégration continue avec un écran virtuel. macOS attend un Mac. Aucun des deux n'est annoncé
avant ces essais.

## Suite

1. Essais avec Narrateur et NVDA, avant toute sortie de l'état expérimental.
2. Fenêtre sous Linux.
3. Images et menus.
