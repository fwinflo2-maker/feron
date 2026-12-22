# Feron

Interpréteur du langage Feron : une syntaxe proche de Python, des mots-clés en
français, un noyau écrit en Rust.

Créateur : Winamou Florent, docteur ingénieur en génie logiciel, NEXUS TECHNOLOGIES.

## État : phase 1, porte 1

Les expressions s'évaluent, dans un fichier ou dans la console. Les variables, les
fonctions et les boucles arrivent en phase 2, le pont Python en phase 3.

```
cargo run                               # console interactive
cargo run -- exemples/calculs.feron     # exécute un fichier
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
| `src/eval.rs` | arbre → valeur |
| `src/erreurs.rs` | ligne, colonne, extrait et aide |
| `src/repl.rs` | console interactive |
| `wasm/` | le même interpréteur pour le navigateur (console du site) |
| `exemples/` | programmes et résultats attendus, vérifiés par les tests |
| `docs/` | grammaire et choix à valider |

Le noyau n'a aucune dépendance et interdit `unsafe` à la compilation.

## Module du navigateur

```
cargo build --release -p feron-wasm --target wasm32-unknown-unknown
cd ../site && npm run synchroniser
```
