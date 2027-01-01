"""Compile Feron et réunit la commande et le pont Python dans un dossier.

    python outils/assembler.py                       target/feron, prêt à l'emploi
    python outils/assembler.py --archive windows-x64  la même chose, en archive
    python outils/assembler.py --avec-python          Python fourni dans target/feron/python

Les deux fichiers doivent rester dans le même dossier : la commande `feron`
cherche le pont à côté d'elle.
"""

import argparse
import glob
import hashlib
import json
import os
import re
import shutil
import subprocess
import sys
import tarfile
import urllib.request
from pathlib import Path

from profil import optimiser

RACINE = Path(__file__).resolve().parent.parent

# Python déplaçable, publié par https://github.com/astral-sh/python-build-standalone
PYTHON = "3.13.18"
PUBLICATION = "20261215"
EMPREINTES = {
    "x86_64-pc-windows-msvc": "8eeb270d51cc9cd544cb6c314719f170b251859b61016ec7915494d016ef5932",
    "x86_64-unknown-linux-gnu": "ff74eb4cbfedf13968cb04545b4626bbcd1c05bf976f7dbaa625cb5143ef44b7",
    "aarch64-unknown-linux-gnu": "6ba18019c976442543df14609e3c8d32943a85dff417900cea3fc9290a61748d",
    "aarch64-apple-darwin": "d48c41b0e03bb060c3a87e18b00e4b1947671fb0286fa6c9066e1637f40c82c8",
    "x86_64-apple-darwin": "f42a1c210e73a27dcbecb5bafc0ef6733b5d9f2606c73fc714ecef3e3428cfc0",
}
# Composant de Microsoft que demandent des bibliothèques comme TensorFlow.
VISUAL_CPP = "C:/Program Files*/Microsoft Visual Studio/*/*/VC/Redist/MSVC/*/x64/Microsoft.VC*.CRT"


def compiler(cible, rapide, profil):
    """Compile les fichiers et rend leur emplacement ; le lanceur de l'IDE n'existe que sous Windows."""
    commande = ["cargo", "build", "-p", "feron", "-p", "feron-python", "--message-format", "json-render-diagnostics"]
    if not rapide:
        commande.append("--release")
    if cible:
        commande += ["--target", cible]
    options = ["https"]
    if (cible or machine()).endswith("windows-gnu") and not (shutil.which("as") and shutil.which("dlltool")):
        # Les fabrications publiées emploient les outils de Microsoft, qui n'en
        # ont pas besoin.
        print("HTTPS laissé de côté : `as` et `dlltool`, de MinGW, sont introuvables", file=sys.stderr)
        options.remove("https")
    if "windows" in (cible or cible_locale()):
        # Feron UI, expérimental, n'ouvre de fenêtre que sous Windows.
        options.append("bureau")
    if options:
        commande += ["--features", ",".join(f"{p}/{o}" for p in ("feron", "feron-python") for o in options)]
    environnement = {**os.environ, "PYO3_BUILD_EXTENSION_MODULE": "1"}
    if cible and "msvc" in cible:
        # Rien d'autre à installer sur l'ordinateur qui recevra la commande.
        environnement["CARGO_ENCODED_RUSTFLAGS"] = "-Ctarget-feature=+crt-static"
    if profil:
        environnement = optimiser(commande, environnement)
    sortie = subprocess.run(commande, cwd=RACINE, env=environnement, stdout=subprocess.PIPE, check=True).stdout
    trouves = {}
    for ligne in sortie.splitlines():
        message = json.loads(ligne)
        if message.get("reason") != "compiler-artifact":
            continue
        if message["target"]["name"] == "feron" and message.get("executable"):
            trouves["commande"] = Path(message["executable"])
        elif message["target"]["name"] == "feron-ide" and message.get("executable"):
            trouves["ide"] = Path(message["executable"])
        elif message["target"]["name"] == "_feron":
            fichiers = [Path(f) for f in message["filenames"]]
            trouves["pont"] = next(f for f in fichiers if f.suffix in (".dll", ".so", ".dylib"))
    return trouves["commande"], trouves["pont"], trouves.get("ide")


def licences(cible):
    """Textes des licences des paquets compris dans les deux fichiers."""
    commande = ["cargo", "metadata", "--locked", "--format-version", "1", "--features", "feron/https,feron-python/https"]
    commande += ["--filter-platform", cible or machine()]
    sortie = subprocess.run(commande, cwd=RACINE, stdout=subprocess.PIPE, check=True).stdout
    donnees = json.loads(sortie)
    liens = {n["id"]: n["deps"] for n in donnees["resolve"]["nodes"]}
    paquets = {p["id"]: p for p in donnees["packages"]}
    a_voir = [i for i, p in paquets.items() if p["name"] in ("feron", "feron-python") and not p["source"]]
    compris = set()
    while a_voir:
        paquet = a_voir.pop()
        if paquet not in compris:
            compris.add(paquet)
            # Ce qui sert seulement à construire ou à essayer n'est pas livré.
            a_voir += [d["pkg"] for d in liens[paquet] if any(k["kind"] is None for k in d["dep_kinds"])]
    parties = ["Feron comprend ces paquets, écrits par d'autres. Merci à leurs auteurs.\n"]
    for paquet in sorted((paquets[i] for i in compris if paquets[i]["source"]), key=lambda p: p["name"]):
        dossier = Path(paquet["manifest_path"]).parent
        textes = sorted(f for f in dossier.iterdir() if re.match("(licen[cs]e|copying|notice)", f.name, re.I) and f.is_file())
        parties.append(f"\n==== {paquet['name']} {paquet['version']} ({paquet['license']}) ====\n")
        parties += [f.read_text(encoding="utf-8", errors="replace").strip() + "\n" for f in textes]
    return "\n".join(parties)


def reunir(commande, pont, ide, dossier):
    dossier.mkdir(parents=True, exist_ok=True)
    nom = "_feron.pyd" if pont.suffix == ".dll" else "_feron.abi3.so"
    shutil.copy2(commande, dossier / commande.name)
    if ide:
        shutil.copy2(ide, dossier / ide.name)
    shutil.copy2(pont, dossier / nom)


def machine():
    sortie = subprocess.run(["rustc", "-vV"], stdout=subprocess.PIPE, text=True, check=True).stdout
    return next(l.split()[1] for l in sortie.splitlines() if l.startswith("host:"))


def cible_locale():
    return machine().replace("windows-gnu", "windows-msvc")


def telecharger_python(cible):
    """Rend l'archive de Python, après contrôle de son empreinte."""
    nom = f"cpython-{PYTHON}+{PUBLICATION}-{cible}-install_only_stripped.tar.gz"
    archive = RACINE / "target" / "python-fourni" / nom
    if not archive.is_file():
        archive.parent.mkdir(parents=True, exist_ok=True)
        lien = f"https://github.com/astral-sh/python-build-standalone/releases/download/{PUBLICATION}/{nom}"
        en_cours = archive.with_suffix(".partiel")
        with urllib.request.urlopen(lien.replace("+", "%2B"), timeout=60) as r, open(en_cours, "wb") as f:
            shutil.copyfileobj(r, f)
        en_cours.replace(archive)
    empreinte = hashlib.sha256(archive.read_bytes()).hexdigest()
    if empreinte != EMPREINTES[cible]:
        archive.unlink()
        raise SystemExit(f"{nom} n'a pas l'empreinte attendue : {empreinte}")
    return archive


def fournir_python(cible, dossier, visual_cpp):
    """Place Python, et sous Windows le composant de Microsoft, dans `dossier`."""
    shutil.rmtree(dossier / "python", ignore_errors=True)
    with tarfile.open(telecharger_python(cible)) as archive:
        # Sans filtre "data", un lien pourrait sortir du dossier.
        archive.extractall(dossier, filter="data")
    if "windows" not in cible:
        return
    sources = [visual_cpp] if visual_cpp else sorted(glob.glob(VISUAL_CPP))
    fichiers = sorted(Path(sources[-1]).glob("msvcp140*.dll")) if sources else []
    if not any(f.name == "msvcp140_1.dll" for f in fichiers):
        raise SystemExit("msvcp140_1.dll est introuvable : donnez son dossier avec --visual-cpp")
    for fichier in fichiers + sorted(Path(sources[-1]).glob("vcruntime140*.dll")):
        shutil.copy2(fichier, dossier)


def version():
    for ligne in (RACINE / "Cargo.toml").read_text(encoding="utf-8").splitlines():
        if ligne.startswith("version"):
            return ligne.split('"')[1]
    raise SystemExit("version introuvable dans Cargo.toml")


def main():
    lecteur = argparse.ArgumentParser(description=__doc__.splitlines()[0])
    lecteur.add_argument("--cible", help="système visé, au format de Rust")
    lecteur.add_argument("--archive", metavar="NOM", help="crée aussi une archive à distribuer")
    lecteur.add_argument("--rapide", action="store_true", help="compile sans optimiser")
    lecteur.add_argument("--avec-python", action="store_true", help="ajoute un Python prêt à l'emploi")
    lecteur.add_argument("--visual-cpp", metavar="DOSSIER", help="dossier qui contient msvcp140_1.dll")
    lecteur.add_argument("--profil", action="store_true", help="compile en deux fois, guidé par un profil d'exécution")
    choix = lecteur.parse_args()
    commande, pont, ide = compiler(choix.cible, choix.rapide, choix.profil)
    dossier = RACINE / "target" / "feron"
    reunir(commande, pont, ide, dossier)
    (dossier / "LICENCES.txt").write_text(licences(choix.cible), encoding="utf-8", newline="\n")
    if choix.avec_python:
        fournir_python(choix.cible or cible_locale(), dossier, choix.visual_cpp)
    print(dossier)
    if choix.archive:
        nom = f"feron-{version()}-{choix.archive}"
        prepare = RACINE / "target" / "archives-en-cours" / nom
        shutil.rmtree(prepare, ignore_errors=True)
        shutil.copytree(dossier, prepare, symlinks=True)
        licence = RACINE.parent / "LICENSE"
        if licence.is_file():
            shutil.copy2(licence, prepare)
        sorties = RACINE / "target" / "archives"
        sorties.mkdir(exist_ok=True)
        forme = "zip" if pont.suffix == ".dll" else "gztar"
        print(shutil.make_archive(str(sorties / nom), forme, prepare.parent, nom))


if __name__ == "__main__":
    sys.exit(main())
