# Feron IDE

`feron ide` ouvre une fenêtre pour écrire, dessiner, exécuter et déboguer un
programme Feron. Il est écrit en Rust, avec le moteur de [Feron UI](ECRAN.md) :
ni navigateur, ni bibliothèque extérieure.

**Expérimental.** Depuis la 0.6.0. Il demande Windows, le
seul système où Feron UI ouvre une fenêtre. Pour la compiler : l'option `bureau`.

```
feron ide               rouvre le dernier dossier et ses onglets
feron ide mon-projet    ouvre un dossier
feron ide essai.fe      ouvre un fichier et son dossier
```

## Ce qu'il fait

| Partie | Contenu |
| --- | --- |
| Fichiers | arborescence, onglets, création, renommage, corbeille, fichiers changés par un autre programme |
| Écriture | couleurs, annulation, recherche et remplacement, recherche dans le projet, commentaires, mise en page |
| Aide | erreurs pendant la frappe, suites possibles, explication d'un mot, définition, emplois, nouveau nom, plan |
| Exécution | sortie au fur et à mesure, réponses au clavier, essais et vérification du projet |
| Débogage | points d'arrêt dans la marge, pas à pas, pile, variables, calcul d'une expression |
| Extensions | commandes ajoutées à l'IDE, dont [Claude Code](EXTENSIONS_IDE.md) |
| Dessin | éléments glissés sur la page, réglages, structure, code et dessin côte à côte |

## La fenêtre

La disposition est celle des éditeurs de code courants, avec le style de Feron.

| Zone | Ce qu'on y trouve |
| --- | --- |
| En haut | projet ouvert, recherche d'un fichier ou d'une commande, exécution, panneaux à montrer |
| Bord gauche | fichiers, recherche, plan, débogueur, extensions ; commandes, raccourcis et thème en bas |
| Centre | onglets, chemin du fichier, code avec miniature, dessin ou les deux |
| En bas | sortie du programme, problèmes |
| Dernière ligne | état, branche Git, erreurs, place du curseur, thème |

Ctrl+P trouve un fichier ; `>` y passe aux commandes. Ctrl+Maj+P montre toutes les
commandes, et Maj+F1 leurs raccourcis. Une icône dit son nom quand la souris s'y
arrête. Les panneaux se règlent en tirant leur bord, et gardent leur taille d'une
fois à l'autre. Quatre thèmes : sombre au départ, papier, contraste et clair.

## Dessiner

F4 passe du code au dessin. Un élément se glisse depuis la palette, puis se
déplace dans la page ou dans la liste de sa structure.

Le programme reste la seule source : le dessin est lu dans
`fonction vue(valeurs, gestes):` et récrit à cette place. Le reste du fichier
n'est pas touché. Chaque geste s'annule avec Ctrl+Z, comme une frappe.

Une option que le dessin ne connaît pas est gardée telle quelle. S'il rencontre
un élément qu'il ne comprend pas, une boucle par exemple, il refuse de dessiner
et montre la ligne, plutôt que de perdre du code.

## Comment c'est fait

L'IDE ne comprend pas le langage. Il lance deux programmes et leur parle :

| Besoin | Programme | Protocole |
| --- | --- | --- |
| Erreurs, suites, définitions | `feron serveur` | LSP |
| Exécution et débogage | `feron deboguer` | DAP |
| Essais, vérification, projet neuf | la commande du même nom | sa sortie |

Ce qu'il montre est donc ce que montrent la ligne de commande et VS Code.

| Fichier de `src/ide/` | Rôle |
| --- | --- |
| `mod.rs` | état, commandes et gestes |
| `vue.rs` | description de la fenêtre |
| `langage.rs`, `seance.rs` | conversation avec le serveur et le débogueur |
| `dessin.rs` | lecture et écriture d'une vue |
| `extensions.rs`, `catalogue/` | extensions, et celles qui sont livrées |
| `fichiers.rs`, `service.rs`, `couleurs.rs` | disque, processus, couleurs |
| `essais.rs` | essais, par de vrais gestes, sans fenêtre |

L'éditeur de texte est un élément de Feron UI, dans `ecran/src/editeur.rs`. Les icônes
sont dessinées pour Feron, dans `ecran/src/icones.rs`.

`feron-ide.exe` est un petit lanceur : il ouvre `feron ide` sans fenêtre de console. Le
menu Démarrer et « Modifier avec Feron IDE », dans l'explorateur, l'emploient.

## Limites

- Windows seulement.
- Un fichier de plus de 2 Mo, ou qui n'est pas en UTF-8, n'est pas ouvert.
- Pas de terminal. De Git, seule la branche est montrée.
- Pas d'assistant intégré : [une extension](EXTENSIONS_IDE.md) lance Claude Code. Sans
  elle, l'IDE n'envoie rien.
- Les extensions de VS Code ne fonctionnent pas ici.
- Le dessin ne lit pas les boucles, les conditions ni les fonctions qu'une vue
  appelle.
- Renommer agit dans un seul fichier.
