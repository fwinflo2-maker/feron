# Architecture

    texte → lexer → jetons → parser → arbre → portée → évaluateur → effets
                      │                 │        │
                      │                 └────────┴→ vérification, types
                      ├→ mise en page
                      └→ symboles → serveur de langage → éditeurs

| Partie | Rôle |
| --- | --- |
| `lexer.rs`, `parser.rs`, `ast.rs` | du texte à l'arbre ; chaque erreur a une ligne et une colonne |
| `portee.rs` | décide avant l'exécution où vit chaque variable |
| `eval.rs`, `operations.rs`, `objets.rs` | parcourt l'arbre et agit |
| `valeurs.rs`, `dico.rs` | valeurs et dictionnaires |
| `fournis.rs`, `fournis/` | bibliothèque écrite en Rust et en Feron |
| `monde.rs` | tout ce qui vient de l'extérieur : écran, clavier, heure, hasard, arguments, Python |
| `verification.rs`, `types.rs` | erreurs trouvées sans exécuter |
| `formatage.rs`, `symboles.rs`, `serveur.rs`, `essais.rs`, `rejeu.rs` | outils |
| `vocabulaire.rs` | catalogue des mots-clés, seule source pour l'analyse et les outils |
| `modele.rs`, `annotations.rs` | membres déclarés, visibilité, interfaces ; types vérifiés à l'exécution |
| `fiches.rs` | prototype : réécrit une `fiche` en classe |
| `exact.rs` | arithmétique décimale exacte |
| `rechargement.rs`, `profil.rs` | `feron suivre` et `feron profiler` |
| `bureau.rs`, `ecran/` | Feron UI, expérimental : moteur graphique séparé, compilé avec l'option `bureau` |
| `python/` | pont vers Python (PyO3), un fichier séparé |
| `wasm/` | le même interpréteur pour le navigateur |

Le noyau n'a aucune dépendance. `monde.rs` est la seule porte vers l'extérieur :
c'est ce qui rend possibles le navigateur, le mode isolé et le rejeu, qui
remplacent une partie du monde sans toucher à l'évaluateur.

## Mémoire

Les valeurs sont partagées par comptage de références, sans ramasse-miettes. Un
cycle (deux objets qui se désignent) n'est libéré qu'à la fin du programme. Pour
un script, c'est sans conséquence ; pour un serveur qui crée des cycles à chaque
requête, la mémoire grandit. C'est la limite la plus sérieuse du moteur actuel.

## Architecture visée

1. Garder le parcours d'arbre tant que les mesures n'imposent pas autre chose.
2. Un ramasseur de cycles, avant tout travail sur la vitesse.
3. Ensuite seulement une forme intermédiaire compacte : l'étude est dans
   [Performances](PERFORMANCES.md).

## Règles

- `unsafe` est interdit dans la bibliothèque (`forbid`) et refusé dans la
  commande, sauf quelques appels à Windows. Le pont Python en a quelques-uns. Chacun porte un
  commentaire `SAFETY` avec sa raison.
- Une erreur de l'utilisateur est une `Erreur` située, jamais une panique.
- Une fonction du monde extérieur passe par `monde.rs`.
- Le noyau ne dépend pas de `ecran/` : la commande le branche par `monde.rs`.
- Pas de nouvelle dépendance dans le noyau sans proposition acceptée.
