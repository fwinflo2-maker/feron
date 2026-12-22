# Nouveautés

L'historique jusqu'à la 0.4.0 est sur le
[site](https://sublime-lightseagreen-crow-93.hostingersite.com/docs/nouveautes).

## Prochaine version (non publiée)

### Outils

- `feron formater`, avec `--vérifier` pour l'intégration continue.
- `feron tester` et le module `attentes`.
- `feron diagnostic` examine l'installation sans rien changer.
- `feron serveur` renseigne un éditeur ; une extension VS Code s'en sert.
- `feron paquet` écrit `paquets.verrou` : les dépendances d'un paquet gardent leur
  version d'une machine à l'autre.

### Bibliothèque

- `programme.arguments()` : ce qui suit le nom du programme.
- `fichiers.remplacer(chemin, contenu)` : l'ancien contenu ou le nouveau, jamais
  un mélange.

### Expérimental

Peut changer ou disparaître sans délai.

- `exige` et `garantit`, et la classe `ErreurContrat`.
- `feron --isolé`, `--tours N`, `--enregistrer JOURNAL`, `--rejouer JOURNAL`.
- `feron verifier --types`.

### Moteur

- Dictionnaires plus compacts, lecture directe des noms et des constantes, textes
  assemblés sans copie. Mesures dans [Performances](docs/PERFORMANCES.md).

### Compatibilité

Aucun programme juste de la 0.4.0 ne doit changer de résultat. À savoir :

- `attentes` et `programme` sont des modules fournis. Un fichier `attentes.feron`
  ou `programme.feron` de votre projet garde la priorité ; un paquet ne peut plus
  prendre ces noms.
- `ErreurContrat` est un nom fourni de plus. Si vous le définissez, le vôtre gagne.
- `exige x` et `garantit x`, en début d'instruction, étaient des erreurs de
  syntaxe ; ce sont maintenant des contrats. `exige = 3` reste une variable.
