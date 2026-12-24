# Feron

Interpréteur du langage Feron : une syntaxe proche de Python, des mots-clés en
français, un noyau écrit en Rust.

Créateur : Winamou Florent, ingénieur en génie logiciel, NEXUS TECHNOLOGIES.

## État : version 0.5

Un programme Feron s'écrit sur plusieurs fichiers, avec des classes, des décorateurs et
des erreurs à rattraper, et importe les bibliothèques Python installées.

```
importer numpy comme np
afficher(np.mean([1, 2, 3]))    # 2.0
```

```
cargo run                               # console interactive
cargo run -- exemples/bulletin.fe    # exécute un fichier
cargo run -- -c "2 + 3 * 4"             # 14
cargo run -- nouveau boutique           # crée un projet
cargo run -- installer flask            # installe une bibliothèque dans le projet
cargo run -- python                     # montre le Python utilisé
cargo run -- tester                     # exécute les tests du dossier
cargo run -- formater --vérifier        # dit ce qui est à mettre en page
cargo test --workspace --exclude feron-python --features bureau   # Windows
```

## Avec les bibliothèques Python

`cargo run` ne produit que la commande. Le pont vers Python est un second fichier, à
placer à côté d'elle :

```
python outils/assembler.py                 # les deux fichiers dans target/feron
python outils/assembler.py --avec-python   # et un Python prêt à l'emploi
python outils/essayer.py                   # exécute les programmes de python/essais
```

Feron cherche Python dans cet ordre : la variable `FERON_PYTHON`, le dossier `.venv` du
projet, l'environnement actif, le Python fourni avec Feron, celui de l'ordinateur. Un
programme sans bibliothèque Python n'en a pas besoin.

## Organisation

| Fichier | Rôle |
| --- | --- |
| `src/lexer.rs` | texte → jetons, indentation comprise |
| `src/parser.rs` | jetons → arbre, avec les priorités |
| `src/ast.rs` | définition de l'arbre |
| `src/portee.rs` | arbre → place de chaque variable |
| `src/valeurs.rs` | types, égalité, ordre et affichage |
| `src/internes.rs` | fonctions et méthodes fournies |
| `src/fournis.rs`, `src/fournis/` | modules `fichiers`, `données`, `dates`, `hasard`, `maths`, `attentes`, `programme`, `motifs`, `métier`, `parallèle`, `réseau` et `écran` |
| `src/copie.rs`, `src/parallele.rs` | valeurs copiées d'un fil à l'autre, tâches sur plusieurs cœurs |
| `src/dico.rs` | dictionnaires : ordre d'arrivée et table compacte |
| `src/vocabulaire.rs` | catalogue des mots-clés |
| `src/exact.rs`, `src/fiches.rs` | nombres décimaux exacts ; `fiche`, réécrite en classe |
| `src/modele.rs` | membres déclarés, visibilité, interfaces |
| `src/bureau.rs`, `ecran/` | Feron UI, expérimental : `cargo build --features bureau` |
| `src/eval.rs` | exécution des instructions et des expressions |
| `src/code.rs`, `src/machine.rs` | expérimental : fonctions et boucles traduites en opérations, puis exécutées |
| `src/erreurs.rs` | ligne, colonne, extrait et aide |
| `src/repl.rs` | console interactive |
| `src/objets.rs` | classes, attributs, modules et importations |
| `src/monde.rs` | ce qui entoure un programme, et l'interface `Pont` |
| `src/python.rs` | recherche et lancement de Python |
| `src/projet.rs` | commandes `nouveau`, `installer` et `python` |
| `src/paquets.rs` | commande `paquet` : modules écrits en Feron, à partager |
| `src/heure.rs` | heure locale de l'ordinateur |
| `src/verification.rs`, `src/types.rs` | `feron verifier` |
| `src/formatage.rs` | `feron formater` |
| `src/essais.rs` | `feron tester` |
| `src/rejeu.rs` | `--enregistrer` et `--rejouer` |
| `src/symboles.rs`, `src/serveur.rs` | noms d'un programme, et serveur pour les éditeurs |
| `python/` | le pont, une extension Python écrite avec PyO3 |
| `outils/` | assemblage, essais du pont, installateur Windows |
| `wasm/` | le même interpréteur pour le navigateur (console du site) |
| `exemples/` | programmes et résultats attendus, vérifiés par les tests |
| `docs/` | grammaire et choix de conception |

Le noyau n'a aucune dépendance et interdit `unsafe` à la compilation.

## Module du navigateur

```
cargo build --release -p feron-wasm --target wasm32-unknown-unknown
cd ../site && npm run synchroniser
```
