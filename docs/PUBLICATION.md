# Versions et publication

## Numéros

`MAJEUR.MINEUR.CORRECTIF`. Avant la 1.0, une version mineure peut changer un
comportement, à condition de l'écrire dans [les nouveautés](../NOUVEAUTES.md) avec
la façon de s'adapter. Un correctif ne change jamais un programme juste.

## Retirer quelque chose

1. La vérification signale l'ancien usage et montre le nouveau.
2. L'ancien usage marche encore pendant deux versions mineures au moins.
3. Il est retiré dans une version mineure (majeure après la 1.0), et le message
   d'erreur donne le remplacement.

Ce qui est expérimental peut changer sans ce délai.

## Avant une version

Dans `feron/` :

    cargo fmt --all --check
    cargo clippy --workspace --all-targets -- -D warnings
    cargo test --workspace --exclude feron-python
    FERON_ESSAIS=200000 cargo test --release --test robustesse
    python outils/assembler.py --avec-python
    python outils/essayer.py
    cargo build --release -p feron-wasm --target wasm32-unknown-unknown
    node outils/comparer_wasm.mjs target/wasm32-unknown-unknown/release/feron_wasm.wasm target/feron/feron

Puis `npm run exemples` et `npm run build` dans `site/`, `node --test essais.mjs`
dans `editeurs/vscode/`, et `feron tester` dans `applications/depenses/`.

## Publier

Seul le mainteneur le fait, volontairement.

1. Changer le numéro dans `feron/Cargo.toml`, compléter `NOUVEAUTES.md`, fusionner.
2. Lancer à la main le travail « Publier » de GitHub Actions : il fabrique tout
   sans rien publier. Essayer les archives sur de vraies machines.
3. Pousser l'étiquette `vX.Y.Z`. **C'est ce geste, et lui seul, qui publie.**
4. Vérifier que les cinq systèmes, `SHA256SUMS.txt` et l'inventaire sont présents,
   puis mettre le site à jour.

Une version publiée n'est jamais remplacée : une erreur se corrige par une version
suivante.

## Vérifier un téléchargement

    sha256sum --check --ignore-missing SHA256SUMS.txt

Sous Windows : `Get-FileHash feron-….zip`, à comparer avec la ligne du fichier.

## Secrets

Aucun secret n'est nécessaire dans le dépôt. La publication emploie le jeton que
GitHub crée pour la durée du travail. De futurs certificats de signature iraient
dans un environnement protégé de GitHub Actions, avec approbation manuelle.

## En cas de défaut grave

Écrire l'avis dans la page de la version concernée, publier un correctif, ajouter
un test qui aurait trouvé le défaut.
