#!/usr/bin/env bash
# Prend Atlas dans son dépôt et le copie dans `atlas/`, où Feron le construit.
#   bash outils/prendre_atlas.sh              la branche principale
#   bash outils/prendre_atlas.sh v0.1.0       une étiquette
#   bash outils/prendre_atlas.sh ../../atlas  un dossier de cette machine
#   bash outils/prendre_atlas.sh --vérifier   la copie est-elle celle qu'elle annonce ?
set -euo pipefail
cd "$(dirname "$0")/.."
DEPOT=https://github.com/fwinflo2-maker/atlas
source=$(mktemp -d); trap 'rm -rf "$source"' EXIT
copier() { # depuis, vers
    mkdir -p "$2"
    cp -r "$1/Cargo.toml" "$1/LICENSE" "$1/src" "$1/cadre" "$1/modele" "$2/"
}
if [ "${1-}" = --vérifier ]; then
    revision=$(cat atlas/REVISION)
    git clone -q "$DEPOT" "$source/depot"
    git -C "$source/depot" checkout -q "$revision"
    copier "$source/depot" "$source/copie"
    echo "$revision" > "$source/copie/REVISION"
    diff -r "$source/copie" atlas && echo "atlas/ est bien la révision $revision"
    exit
fi
depuis="$source/depot"
if [ -d "${1-}" ]; then
    depuis=$1
else
    git clone -q --branch "${1-main}" "$DEPOT" "$depuis"
fi
revision=$(git -C "$depuis" rev-parse HEAD)
[ -z "$(git -C "$depuis" status --porcelain)" ] || revision="$revision, avec des changements non enregistrés"
rm -rf atlas
copier "$depuis" atlas
echo "$revision" > atlas/REVISION
echo "Atlas $revision"
