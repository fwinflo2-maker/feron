"""Installe chaque paquet du catalogue et compare son nom et sa version.

Le catalogue lu est celui du dernier commit de ce dépôt.

    python outils/verifier_catalogue.py [noms...]
"""

import os
import subprocess
import sys
import tempfile
from pathlib import Path

RACINE = Path(__file__).resolve().parent.parent
CATALOGUE = RACINE.parent / "catalogue"
FERON = Path(os.environ.get("FERON") or RACINE / "target" / "feron" / ("feron.exe" if os.name == "nt" else "feron"))


def reglages(chemin):
    lignes = chemin.read_text(encoding="utf-8-sig").splitlines()
    paires = (l.split("=", 1) for l in lignes if "=" in l and not l.lstrip().startswith("#"))
    return {cle.strip(): valeur.strip() for cle, valeur in paires}


def verifier(nom, voulue):
    """La raison du refus, ou rien."""
    with tempfile.TemporaryDirectory(ignore_cleanup_errors=True) as dossier:
        # Sans cette liste, Feron remonterait jusqu'à un dossier parent qui a la sienne.
        Path(dossier, "paquets.txt").touch()
        fait = subprocess.run(
            [FERON, "paquet", "ajouter", nom],
            cwd=dossier,
            env={**os.environ, "FERON_CATALOGUE": RACINE.parent.as_uri()},
            capture_output=True,
            timeout=600,
        )
        if fait.returncode:
            return fait.stderr.decode("utf-8", "replace").strip()
        recu = reglages(Path(dossier, "paquets", nom, "paquet.txt"))
        if recu.get("version") != voulue["version"]:
            return f"version {recu.get('version')}, le catalogue annonce {voulue['version']}"
    if not voulue.get("description"):
        return "il manque une description"
    return None


def main():
    sys.stdout.reconfigure(encoding="utf-8", errors="replace")
    fichiers = [f for f in sorted(CATALOGUE.glob("*.txt")) if not sys.argv[1:] or f.stem in sys.argv[1:]]
    refus = 0
    for fichier in fichiers:
        raison = verifier(fichier.stem, reglages(fichier))
        refus += bool(raison)
        print(f"{'refusé' if raison else 'accepté'} {fichier.stem}" + (f" : {raison}" if raison else ""), flush=True)
    print(f"{len(fichiers) - refus} paquets acceptés sur {len(fichiers)}")
    return 1 if refus or not fichiers else 0


if __name__ == "__main__":
    sys.exit(main())
