# Feron

Interpréteur du langage Feron : une syntaxe proche de Python, des mots-clés en
français, un noyau écrit en Rust.

Créateur : Winamou Florent, ingénieur en génie logiciel, NEXUS TECHNOLOGIES.

## État : phase 2, porte 2

Un programme complet s'exécute, depuis un fichier ou dans la console : variables,
conditions, boucles, fonctions, listes, tuples, dictionnaires et gestion des erreurs.
Le pont Python arrive en phase 3.

```
cargo run                               # console interactive
cargo run -- exemples/bulletin.feron    # exécute un fichier
cargo run -- -c "2 + 3 * 4"             # 14
cargo run -- --jetons "2 + 3"           # sortie du lexer
cargo run -- --arbre "2 + 3 * 4"        # sortie du parser
cargo test --workspace                  # tous les tests
```

## Organisation

| Fichier | Rôle |
| --- | --- |
| `src/lexer.rs` | texte → jetons, indentation comprise |
| `src/parser.rs` | jetons → arbre, avec les priorités |
| `src/ast.rs` | définition de l'arbre |
| `src/portee.rs` | arbre → place de chaque variable |
| `src/valeurs.rs` | types, égalité, ordre et affichage |
| `src/internes.rs` | fonctions et méthodes fournies |
| `src/eval.rs` | exécution des instructions et des expressions |
| `src/erreurs.rs` | ligne, colonne, extrait et aide |
| `src/repl.rs` | console interactive |
| `wasm/` | le même interpréteur pour le navigateur (console du site) |
| `exemples/` | programmes et résultats attendus, vérifiés par les tests |
| `docs/` | grammaire et choix de conception |

Le noyau n'a aucune dépendance et interdit `unsafe` à la compilation.

## Module du navigateur

```
cargo build --release -p feron-wasm --target wasm32-unknown-unknown
cd ../site && npm run synchroniser
```
