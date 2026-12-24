# Feron IDE

`feron ide` ouvre une fenêtre pour écrire, dessiner, exécuter et déboguer un
programme Feron. Elle est écrite en Rust, avec le moteur de [Feron UI](ECRAN.md) :
ni navigateur, ni bibliothèque extérieure.

**En développement.** Elle n'est pas dans la 0.5.0. Elle demande Windows, le seul
système où Feron UI ouvre une fenêtre, et la fonctionnalité `bureau`.

```
feron ide               rouvre le dernier dossier et ses onglets
feron ide mon-projet    ouvre un dossier
feron ide essai.fe      ouvre un fichier et son dossier
```

## Ce qu'elle fait

| Partie | Contenu |
| --- | --- |
| Fichiers | arborescence, onglets, création, renommage, corbeille, fichiers changés par un autre programme |
| Écriture | couleurs, annulation, recherche et remplacement, recherche dans le projet, commentaires, mise en page |
| Aide | erreurs pendant la frappe, suites possibles, explication d'un mot, définition, emplois, nouveau nom, plan |
| Exécution | sortie au fur et à mesure, réponses au clavier, essais et vérification du projet |
| Débogage | points d'arrêt dans la marge, pas à pas, pile, variables, calcul d'une expression |
| Dessin | éléments glissés sur la page, réglages, structure, code et dessin côte à côte |

Ctrl+Maj+P montre toutes les commandes, et Maj+F1 leurs raccourcis.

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

L'IDE ne comprend pas le langage. Elle lance deux programmes et leur parle :

| Besoin | Programme | Protocole |
| --- | --- | --- |
| Erreurs, suites, définitions | `feron serveur` | LSP |
| Exécution et débogage | `feron deboguer` | DAP |
| Essais, vérification, projet neuf | la commande du même nom | sa sortie |

Ce qu'elle montre est donc ce que montrent la ligne de commande et VS Code.

| Fichier de `src/ide/` | Rôle |
| --- | --- |
| `mod.rs` | état, commandes et gestes |
| `vue.rs` | description de la fenêtre |
| `langage.rs`, `seance.rs` | conversation avec le serveur et le débogueur |
| `dessin.rs` | lecture et écriture d'une vue |
| `fichiers.rs`, `service.rs`, `couleurs.rs` | disque, processus, couleurs |
| `essais.rs` | essais, par de vrais gestes, sans fenêtre |

L'éditeur de texte est un élément de Feron UI, dans `ecran/src/editeur.rs`.

## Limites

- Windows seulement. Lancée hors d'un terminal, elle ouvre aussi une console.
- Un fichier de plus de 2 Mo, ou qui n'est pas en UTF-8, n'est pas ouvert.
- Pas de Git, ni de terminal.
- Le dessin ne lit pas les boucles, les conditions ni les fonctions qu'une vue
  appelle.
- Renommer agit dans un seul fichier.
