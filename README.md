<p align="center">
  <a href="https://sublime-lightseagreen-crow-93.hostingersite.com">
    <img src="logo/banniere.png" alt="Feron, programmez en français. À droite, un programme Feron et son résultat." width="100%">
  </a>
</p>

<p align="center">
  <a href="https://sublime-lightseagreen-crow-93.hostingersite.com/docs/nouveautes"><img src="https://img.shields.io/badge/version-0.2.0-146cb1?style=flat-square" alt="Version 0.2.0"></a>
  <a href="#feuille-de-route"><img src="https://img.shields.io/badge/phase-2%20sur%204-c8401a?style=flat-square" alt="Phase 2 sur 4"></a>
  <a href="feron/Cargo.toml"><img src="https://img.shields.io/badge/noyau-Rust%2C%20z%C3%A9ro%20d%C3%A9pendance-112241?style=flat-square" alt="Noyau en Rust, sans dépendance"></a>
  <a href="LICENSE"><img src="https://img.shields.io/badge/licence-MIT-42a8cb?style=flat-square" alt="Licence MIT"></a>
</p>

<p align="center">
  <a href="https://sublime-lightseagreen-crow-93.hostingersite.com"><b>Site</b></a> &nbsp;|&nbsp;
  <a href="https://sublime-lightseagreen-crow-93.hostingersite.com/visite"><b>Visite guidée</b></a> &nbsp;|&nbsp;
  <a href="https://sublime-lightseagreen-crow-93.hostingersite.com/console"><b>Console</b></a> &nbsp;|&nbsp;
  <a href="https://sublime-lightseagreen-crow-93.hostingersite.com/atelier"><b>Atelier</b></a> &nbsp;|&nbsp;
  <a href="https://sublime-lightseagreen-crow-93.hostingersite.com/exemples"><b>Exemples</b></a> &nbsp;|&nbsp;
  <a href="https://sublime-lightseagreen-crow-93.hostingersite.com/docs"><b>Documentation</b></a>
</p>

Feron est un langage de programmation à la syntaxe proche de Python, avec des mots-clés en français. Son interpréteur est écrit en Rust. À terme, il appellera directement les bibliothèques Python, NumPy en premier.

Le nom vient du latin « ferō », porter : un langage qui porte Rust et Python ensemble.

> [!NOTE]
> Feron a franchi sa phase 2 : il exécute des **programmes complets**. L'appel de NumPy et des bibliothèques Python arrive en phase 3.

## Essayer tout de suite

Rien à installer : la [visite guidée](https://sublime-lightseagreen-crow-93.hostingersite.com/visite) présente le langage en seize courtes leçons. L'interpréteur tourne dans votre navigateur, et votre code n'est envoyé à aucun serveur.

```python
stock = {"cahier": 10, "stylo": 3}

fonction vendre(article, quantité):
    si stock[article] < quantité:
        échouer("il ne reste que " + texte(stock[article]) + " " + article)
    stock[article] = stock[article] - quantité

pour article, quantité dans [("cahier", 4), ("stylo", 5)]:
    essayer:
        vendre(article, quantité)
        afficher("vendu :", quantité, article)
    sauf comme erreur:
        afficher("refusé :", erreur)
```

```text
vendu : 4 cahier
refusé : il ne reste que 3 stylo
```

Le langage comprend aujourd'hui :

- les variables, `si`, `pour`, `tant que`, `arrêter` et `continuer` ;
- les fonctions, récursives, imbriquées ou données en paramètre ;
- les listes, les tuples, les dictionnaires et leurs méthodes ;
- `essayer`, `sauf` et `échouer` pour les erreurs ;
- une [bibliothèque de fonctions](https://sublime-lightseagreen-crow-93.hostingersite.com/docs/fonctions-fournies), de `longueur` à `arrondir`.

## Des erreurs qui aident

Chaque message dit quoi, où, et comment corriger.

```text
Erreur de type : « + » ne s'applique pas entre un texte et un entier
  --> essai.feron, ligne 2, colonne 8
  |
2 | "prix" + 25
  |        ^
  = aide : convertissez avec texte(...), ou séparez-les : afficher(a, b)
```

## Installer

Il faut [Git](https://git-scm.com) et [Rust](https://rustup.rs).

```sh
git clone https://github.com/fwinflo2-maker/feron.git
cd feron/feron
cargo build --release
```

L'exécutable se trouve dans `target/release`. Il ne dépend d'aucun autre programme.

| Commande | Effet |
| --- | --- |
| `feron` | Ouvre la console interactive |
| `feron programme.feron` | Exécute un fichier |
| `feron -c "2 + 3 * 4"` | Évalue une expression : `14` |
| `feron --jetons "2 + 3"` | Montre la sortie du lexer |
| `feron --arbre "2 + 3 * 4"` | Montre l'arbre syntaxique |

## Comment ça marche

```mermaid
flowchart LR
    A["Fichier .feron<br>ou console"] --> B[Lexer] --> C[Parser] --> D[Arbre] --> E[Évaluateur] --> F[Résultat]
    E -. "phase 3" .-> G["Pont PyO3"] -.-> H["CPython<br>et NumPy"]
    classDef rust fill:#146cb1,stroke:#112241,color:#ffffff
    classDef futur fill:#f3f7fb,stroke:#42a8cb,color:#112241,stroke-dasharray:5 4
    class B,C,D,E rust
    class G,H futur
```

Pour `2 + 3 * 4`, le parser place la multiplication plus bas dans l'arbre : elle est donc calculée d'abord. L'[atelier](https://sublime-lightseagreen-crow-93.hostingersite.com/atelier) anime ces étapes pour n'importe quelle expression.

```text
+
├─ 2
└─ *
   ├─ 3
   └─ 4
```

Le noyau n'a aucune dépendance et interdit le code `unsafe` à la compilation. Le même code Rust, compilé en WebAssembly, fait tourner la console du site.

## Feuille de route

Chaque phase se termine par une porte : un critère à remplir avant de passer à la suivante.

| Phase | Contenu | Porte |
| --- | --- | --- |
| **1. Fondations** | Lexer, parser, arbre syntaxique, console | ✅ Une expression simple s'évalue |
| **2. Cœur du langage** | Variables, conditions, boucles, fonctions, listes et dictionnaires | ✅ Un programme complet s'exécute |
| **3. Pont Python** | Import de modules, appel de NumPy, conversion des types et des erreurs | NumPy est appelé depuis Feron |
| **4. Version 1** | Messages d'erreur, tests sur Windows, Linux et macOS, documentation | Tous les critères de la version 1 sont remplis |

## Le dépôt

| Dossier | Contenu |
| --- | --- |
| [`feron/`](feron) | L'interpréteur : `src`, `tests`, `exemples` et module WebAssembly |
| [`feron/docs/`](feron/docs) | La [grammaire EBNF](feron/docs/grammaire.ebnf) et les [choix de conception](feron/docs/GRAMMAIRE.md) |
| [`site/`](site) | Le site et la documentation, en Next.js |
| [`logo/`](logo) | Le logo et la bannière |

```sh
# Tests de l'interpréteur, depuis feron/
cargo test --workspace

# Site en local, depuis site/
npm install
npm run dev
```

Les tests couvrent le lexer, le parser, l'évaluateur et l'exécutable. Ils lancent aussi 90 000 programmes assemblés au hasard, pour vérifier qu'aucun ne fait planter l'interpréteur.

## Créateur

<img src="site/public/winamou-florent.webp" alt="Portrait de Winamou Florent" width="120" align="left">

**Winamou Florent**<br>
Ingénieur en génie logiciel<br>
NEXUS TECHNOLOGIES

<br clear="left">

## Licence

Feron est distribué sous [licence MIT](LICENSE).
