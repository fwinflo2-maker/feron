<p align="center">
  <a href="https://sublime-lightseagreen-crow-93.hostingersite.com">
    <img src="logo/banniere.png" alt="Feron, programmez en français. À droite, un programme Feron et son résultat." width="100%">
  </a>
</p>

<p align="center">
  <a href="https://sublime-lightseagreen-crow-93.hostingersite.com/docs/nouveautes"><img src="https://img.shields.io/badge/version-0.15.1-146cb1?style=flat-square" alt="Version 0.15.1"></a>
  <a href="#feuille-de-route"><img src="https://img.shields.io/badge/phase-3%20sur%204-c8401a?style=flat-square" alt="Phase 3 sur 4"></a>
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

Feron est un langage de programmation en français, avec son propre interpréteur, écrit en Rust. Il explique d'où vient une valeur, garde une formule à jour et annule une opération ratée. Autour de lui : un cadre web avec de la 3D, un éditeur complet, des interfaces à fenêtres, et les bibliothèques de sept langages.

| | |
| --- | --- |
| **[Atlas](https://sublime-lightseagreen-crow-93.hostingersite.com/atlas)** | Des sites web écrits en Feron : pages, composants vivants, scènes 3D, moteur en Rust, sans Node |
| **[Feron IDE](https://sublime-lightseagreen-crow-93.hostingersite.com/docs/ide)** | Deux éditions : l'une bâtie sur la base ouverte de VS Code, sous trois systèmes ; l'autre, légère, où l'on dessine ses fenêtres à la souris |
| **[Les autres langages](https://sublime-lightseagreen-crow-93.hostingersite.com/docs/autres-langages)** | `importer lodash depuis javascript` : Python, JavaScript, Java, PHP, Ruby, C# et C |
| **[Feron UI](https://sublime-lightseagreen-crow-93.hostingersite.com/docs/feron-ui)** | Des applications à fenêtres, sous Windows |

<p align="center">
  <a href="https://sublime-lightseagreen-crow-93.hostingersite.com/atlas"><img src="site/public/atlas/radio.webp" alt="Onde, un site fait avec Atlas : une radio corail en 3D, devant son nom écrit en très grand." width="49%"></a>
  <a href="https://sublime-lightseagreen-crow-93.hostingersite.com/atlas"><img src="site/public/atlas/quartier.webp" alt="Les Filaos, un site fait avec Atlas : la maquette 3D d'un quartier au coucher du soleil." width="49%"></a>
  <a href="https://sublime-lightseagreen-crow-93.hostingersite.com/atlas"><img src="site/public/atlas/orbites.webp" alt="Huit voisines, un site fait avec Atlas : le Soleil et ses huit planètes." width="49%"></a>
  <a href="https://sublime-lightseagreen-crow-93.hostingersite.com/atlas"><img src="site/public/atlas/traversees.webp" alt="La Lagunaire, un site fait avec Atlas : les départs du jour et le plan d'un bateau." width="49%"></a>
</p>

Quatre sites écrits en Feron. [Leur code](https://github.com/fwinflo2-maker/atlas/tree/main/exemples) est public ; les entreprises sont inventées.

Le nom vient du latin « ferō », porter.

## Essayer tout de suite

Rien à installer : la [visite guidée](https://sublime-lightseagreen-crow-93.hostingersite.com/visite) présente le langage en vingt courtes leçons. L'interpréteur tourne dans votre navigateur, et votre code n'est envoyé à aucun serveur.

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

## Ce que Feron fait de lui-même

Trois besoins que les langages laissent d'ordinaire à des bibliothèques ou au débogueur font ici partie du sien.

**`toujours`** : une variable qui reste juste, comme une cellule de tableur.

```python
notes = [12, 15]
toujours moyenne = somme(notes) / longueur(notes)
notes.ajouter(18)
afficher(moyenne)          # 15.0
```

**`tout ou rien`** : si le bloc échoue, la mémoire redevient ce qu'elle était. L'argent déjà déposé repart, la ligne du journal aussi.

```python
tout ou rien:
    koffi.déposer(500)
    journal.ajouter("Awa vers Koffi : 500")
    awa.retirer(500)
sauf comme erreur:
    afficher("annulé :", erreur)
```

**`pourquoi`** : le programme explique d'où vient une valeur, à partir de ce qui s'est vraiment passé.

```python
prix = 35
quantité = 4
total = prix * quantité
si quantité > 3:
    total = total - 10
pourquoi total
```

```text
total vaut 130, ligne 5 : total = total - 10
├─ car « si quantité > 3 » est vrai, ligne 4
│  └─ quantité valait 4, ligne 2
└─ total valait 140, ligne 3 : total = prix * quantité
   ├─ prix valait 35, ligne 1
   └─ quantité valait 4, ligne 2
```

Une valeur peut aussi porter sa raison, pour la personne qui demandera des comptes :

```python
base = 300000 parce que {"motif": "contrat du 3 janvier", "unité": "FCFA"}
prime = 50000 parce que "prime de rendement"
avance = 30000
net = base + prime - avance
pourquoi net en clair
```

```text
Net : 320 000 FCFA

Composition
  Base : 300 000 FCFA
  Prime : + 50 000 FCFA
  Avance : - 30 000 FCFA

Justifications
  Base : contrat du 3 janvier
  Prime : prime de rendement

Sans justification
  Avance, ligne 3
```

`tout ou rien` suit aussi les transactions de SQLite, PostgreSQL, MariaDB et MySQL. Les règles, les garanties, les limites et les mesures sont dans [le guide des trois instructions](docs/PILIERS.md).

## Avec les bibliothèques Python

```sh
feron installer pandas
```

```python
importer pandas comme pd

ventes = pd.DataFrame({
    "ville": ["Lomé", "Cotonou", "Lomé", "Cotonou"],
    "montant": [120, 80, 60, 200],
})
totaux = ventes.groupby("ville")["montant"].sum()

pour ville, total dans totaux.items():
    afficher(f"{ville:<8} {total:>5} F")

essayer:
    ventes["pays"]
sauf ErreurAccès comme e:
    afficher("Colonne absente :", e)
```

```text
Cotonou    280 F
Lomé       180 F
Colonne absente : 'pays'
```

Les appels, les objets, les fonctions données en paramètre et les erreurs passent d'un langage à l'autre. Les essais du dépôt exécutent NumPy, pandas, scikit-learn, TensorFlow et Flask depuis Feron. La page [Échanges et limites](https://sublime-lightseagreen-crow-93.hostingersite.com/docs/python-echanges) dit aussi ce qui ne passe pas.

## Le langage

- Variables, conditions, boucles, tranches et compréhensions.
- Fonctions avec valeurs par défaut, arguments nommés, décorateurs et fonctions sans nom.
- Classes, héritage et méthodes spéciales comme `__texte__` ou `__longueur__`.
- Modules et paquets, pour répartir un projet sur plusieurs fichiers.
- Modules fournis, sans Python : `fichiers`, `données`, `dates`, `hasard` et `maths`.
- `essayer`, `sauf`, `finalement` et `avec` ; `asynchrone` et `attendre`.
- Listes, tuples, dictionnaires et textes formatés comme `f"{total:.2f}"`.

La [documentation](https://sublime-lightseagreen-crow-93.hostingersite.com/docs) compte plus de cinquante pages.

## Des erreurs qui aident

Chaque message dit quoi, où, et comment corriger.

```text
Erreur de type : « + » ne s'applique pas entre un texte et un entier
  --> essai.fe, ligne 2, colonne 8
  |
2 | "prix" + 25
  |        ^
  = aide : convertissez avec texte(...), ou séparez-les : afficher(a, b)
```

## Installer

La [page des versions](https://github.com/fwinflo2-maker/feron/releases/latest) propose Feron avec Python compris.

- **Windows** : lancez le fichier dont le nom contient « installateur ». Il ne demande pas les droits d'administrateur. Windows peut afficher un avertissement, car ce fichier n'est pas encore signé.
- **Linux et macOS** : décompressez l'archive de votre système et ajoutez son dossier à la variable `PATH`. Pour un Mac, choisissez `macos-arm64` avec une puce Apple, `macos-x64` avec un processeur Intel.

Pour compiler Feron, il faut [Git](https://git-scm.com), [Rust](https://rustup.rs) et [Python](https://www.python.org/downloads/) :

```sh
git clone https://github.com/fwinflo2-maker/feron.git
cd feron/feron
python outils/assembler.py
```

Le dossier `target/feron` contient alors la commande et le pont vers Python, à garder ensemble.

| Commande | Effet |
| --- | --- |
| `feron` | Ouvre la console interactive |
| `feron programme.fe` | Exécute un fichier |
| `feron nouveau boutique` | Crée un projet |
| `feron atlas nouveau mon-site` | Crée un site web |
| `feron installer flask` | Installe une bibliothèque Python dans le projet |
| `feron installer npm:lodash` | Installe une bibliothèque JavaScript ; aussi `composer:`, `gem:`, `maven:`, `nuget:` |
| `feron désinstaller flask` | La retire du projet |
| `feron lister` | Montre les bibliothèques du projet et leur version |
| `feron pip …` | Transmet la suite à `pip`, dans le projet |
| `feron actualiser` | Prend la dernière version des bibliothèques |
| `feron paquet ajouter ../geo` | Ajoute un paquet écrit en Feron, d'un dossier ou d'un dépôt Git |
| `feron verifier` | Cherche les erreurs du dossier, sans l'exécuter |
| `feron python` | Montre le Python utilisé |
| `feron -c "2 + 3 * 4"` | Évalue une expression : `14` |
| `feron --arbre "2 + 3 * 4"` | Montre l'arbre syntaxique |

## Comment ça marche

```mermaid
flowchart LR
    A["Fichier .fe<br>ou console"] --> B[Lexer] --> C[Parser] --> D[Arbre] --> E[Évaluateur] --> F[Résultat]
    E <--> G["Pont PyO3"] <--> H["Python et ses<br>bibliothèques"]
    classDef rust fill:#146cb1,stroke:#112241,color:#ffffff
    classDef python fill:#f3f7fb,stroke:#42a8cb,color:#112241
    class B,C,D,E,G rust
    class H python
```

Pour `2 + 3 * 4`, le parser place la multiplication plus bas dans l'arbre : elle est donc calculée d'abord. L'[atelier](https://sublime-lightseagreen-crow-93.hostingersite.com/atelier) anime ces étapes pour n'importe quelle expression.

```text
+
├─ 2
└─ *
   ├─ 3
   └─ 4
```

Python n'est lancé que si un programme en a besoin. Le noyau n'a aucune dépendance et interdit le code `unsafe` à la compilation. Le même code Rust, compilé en WebAssembly, fait tourner la console du site.

## Feuille de route

Feron avance en cinq générations : consolidation, autonomie, innovation, écosystème, compétition internationale. L'autonomie a rempli ses critères ; [leur état, leurs critères et leurs preuves](docs/FEUILLE_DE_ROUTE.md) sont publics.

La première mène à la version 1. Chaque phase a un critère à remplir avant de passer à la suivante.

| Phase | Contenu | Critère |
| --- | --- | --- |
| **1. Fondations** | Lexer, parser, arbre syntaxique, console | ✅ Une expression simple s'évalue |
| **2. Cœur du langage** | Variables, conditions, boucles, fonctions, listes et dictionnaires | ✅ Un programme complet s'exécute |
| **3. Classes, modules et Python** | Classes, modules, bibliothèques Python, conversion des valeurs et des erreurs | ✅ NumPy est appelé depuis Feron |
| **4. Version 1** | Langage stabilisé, tests sur Windows, Linux et macOS, comparatif de vitesse | Tous les critères de la version 1 sont remplis |

## Le dépôt

| Dossier | Contenu |
| --- | --- |
| [`feron/`](feron) | L'interpréteur : `src`, `tests`, `exemples`, pont Python et module WebAssembly |
| [`feron/docs/`](feron/docs) | La [grammaire EBNF](feron/docs/grammaire.ebnf) et les [choix de conception](feron/docs/GRAMMAIRE.md) |
| [`docs/`](docs/README.md) | Le projet : architecture, garanties, performances, état, feuille de route |
| [`bibliotheques/`](bibliotheques/LISEZMOI.md) | Huit bibliothèques officielles écrites en Feron, expérimentales |
| `applications/` | Deux applications complètes : [dépenses](applications/depenses/LISEZMOI.md), avec Feron seul, et [tâches](applications/taches/LISEZMOI.md), avec un service web |
| [`feron/atlas/`](docs/ATLAS.md) | La copie d'[Atlas](https://github.com/fwinflo2-maker/atlas), qui a son propre dépôt |
| [`editeurs/`](editeurs/vscode/LISEZMOI.md) | Feron IDE, et l'extension VS Code, [publiée](https://marketplace.visualstudio.com/items?itemName=nexus-technologiescorp.feron) en préversion |
| [`site/`](site) | Le site et la documentation, en Next.js |
| [`logo/`](logo) | Le logo et la bannière |

```sh
# Tests de l'interpréteur, depuis feron/
cargo test --workspace --exclude feron-python

# Site en local, depuis site/
npm install
npm run dev
```

Les tests couvrent le lexer, le parser, l'évaluateur et l'exécutable. Ils lancent aussi 90 000 programmes assemblés au hasard, pour vérifier qu'aucun ne fait planter l'interpréteur.

## Contribuer

Le [guide](CONTRIBUTING.md) dit par où commencer, le [code de conduite](CODE_OF_CONDUCT.md) comment nous nous parlons, et [les nouveautés](NOUVEAUTES.md) ce qui a changé. *An [overview in English](docs/EN.md) is available.*

## Créateur

<img src="site/public/winamou-florent.webp" alt="Portrait de Winamou Florent" width="120" align="left">

**Winamou Florent**<br>
Ingénieur en génie logiciel

<br clear="left">

## Licence

Feron est distribué sous [licence MIT](LICENSE).
