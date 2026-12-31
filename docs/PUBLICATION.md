# Versions et publication

## Numéros

`MAJEUR.MINEUR.CORRECTIF`.

| Numéro | Avant la 1.0 | À partir de la 1.0 |
| --- | --- | --- |
| Majeur | | peut casser un programme, avec un guide de migration |
| Mineur | peut changer un comportement, écrit dans [les nouveautés](../NOUVEAUTES.md) avec la façon de s'adapter | ajoute, sans casser |
| Correctif | répare, sans changer un programme juste | répare, sans changer un programme juste |

## Politique de compatibilité

### Avant la 1.0

1. Stabiliser la grammaire fondamentale et documenter chaque règle.
2. Arrêter la [liste des changements incompatibles](COMPATIBILITE.md) prévus, puis la terminer.
3. Geler la syntaxe pendant la préparation finale. La 0.14.0 ouvre le gel : la
   [grammaire figée](../feron/tests/syntaxe-gelee.ebnf) est comparée à celle du
   langage à chaque vérification. Une écriture stable ne change plus ; une
   écriture nouvelle, ou expérimentale, reste possible. S'il fallait quand même
   changer une écriture stable, la version qui le ferait rouvrirait le gel.
4. Valider les fonctions par des tests de conformité et de non-régression.

Aucun nombre de versions sans changement n'est exigé : la 1.0 dépend de ces quatre
points, pas d'un calendrier.

### À partir de la 1.0

> Un programme valide pour Feron 1.x continue de fonctionner dans les versions
> ultérieures 1.x, conformément à la politique de compatibilité du langage.

- **Couvert** : la syntaxe, les fonctions de base, les modules fournis et les
  commandes documentées.
- **Pas couvert** : ce qui est marqué expérimental, le texte exact des messages, la
  vitesse, les bibliothèques Python.
- **Exception** : réparer un défaut ou une faille peut changer un résultat faux. Les
  nouveautés le signalent.
- Un nouveau mot du langage reste utilisable comme nom ordinaire, comme `exige`
  aujourd'hui. Sinon, il attend une version majeure.
- Un changement incompatible attend une version majeure.

## Retirer quelque chose

1. La vérification signale l'ancien usage et montre le nouveau.
2. L'ancien usage marche encore pendant deux versions mineures au moins.
3. Il est retiré : dans une version mineure avant la 1.0, seulement dans une version
   majeure ensuite. Le message d'erreur donne le remplacement.
4. Les nouveautés décrivent la migration, avec un exemple avant et après.

Ce qui est expérimental peut changer sans ce délai.

## Avant une version

Dans `feron/`, sous Windows : Feron UI et Feron IDE ne s'essaient que là.

    cargo fmt --all --check
    cargo clippy --workspace --all-targets --features bureau,https -- -D warnings
    cargo build --features bureau,https
    cargo test --workspace --exclude feron-python --features bureau,https
    FERON_ESSAIS=200000 cargo test --release --test robustesse
    python outils/assembler.py --avec-python
    python outils/essayer.py
    python outils/essayer_debogueur.py
    cargo build --release -p feron-wasm --target wasm32-unknown-unknown
    node outils/comparer_wasm.mjs target/wasm32-unknown-unknown/release/feron_wasm.wasm target/feron/feron

Puis `npm run exemples` et `npm run build` dans `site/`, `node --test essais.mjs`
dans `editeurs/vscode/`, et `feron verifier` puis `feron tester` dans ces dossiers
d'`applications/` : `depenses`, `gestion`, `galerie`, `concepteur`, `bibliotheque`,
`comptabilite`, `entreprise` et `paiement`.

## Publier

Seul le mainteneur le fait, volontairement.

1. Changer le numéro dans `feron/Cargo.toml`, compléter `NOUVEAUTES.md`, fusionner.
2. Lancer à la main le travail « Publier » de GitHub Actions : il fabrique tout
   sans rien publier. Essayer les archives sur de vraies machines.
3. Pousser l'étiquette `vX.Y.Z`. **C'est ce geste, et lui seul, qui publie.**
4. Vérifier que les cinq systèmes, `SHA256SUMS.txt` et l'inventaire sont présents,
   puis mettre le site à jour.
5. Copier `exemples/` et `python/essais/` de cette version dans `tests/anciens/X.Y/` : les
   versions suivantes devront les exécuter sans les modifier.

Une version publiée n'est jamais remplacée : une erreur se corrige par une version
suivante.

## Vérifier un téléchargement

    sha256sum --check --ignore-missing SHA256SUMS.txt

Sous Windows : `Get-FileHash feron-….zip`, à comparer avec la ligne du fichier.

## Secrets

Aucun secret n'est nécessaire dans le dépôt. La publication emploie le jeton que
GitHub crée pour la durée du travail. De futurs certificats de signature iraient
dans un environnement protégé de GitHub Actions, avec approbation manuelle.

Il manque aujourd'hui, pour une installation sans avertissement :

| Système | Ce qu'il faut | Qui peut l'obtenir |
| --- | --- | --- |
| Windows | un certificat de signature de code | le créateur, à son nom ; certaines fondations en offrent aux logiciels libres, sur dossier |
| macOS | un compte de développeur Apple, payant chaque année, puis la notarisation | le créateur |

## En cas de défaut grave

Écrire l'avis dans la page de la version concernée, publier un correctif, ajouter
un test qui aurait trouvé le défaut.
