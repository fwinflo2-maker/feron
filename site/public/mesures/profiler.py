"""Dit où un programme Feron passe son temps et ce qu'il réserve en mémoire.

    python3 profiler.py CHEMIN_DE_FERON DOSSIER [programmes...]

Sous Linux, avec valgrind. L'exécutable doit garder ses symboles. Le nombre
d'instructions ne dépend pas de la machine : deux relevés se comparent même
quand l'ordinateur est agité.
"""

import concurrent.futures
import os
import re
import subprocess
import sys
from pathlib import Path

import etudier


def profiler(feron, dossier, nom):
    programme = str(etudier.source(nom, "feron"))
    trace = dossier / f"{nom}.callgrind"
    subprocess.run(
        ["valgrind", "--tool=callgrind", f"--callgrind-out-file={trace}", feron, programme],
        capture_output=True, check=True, cwd=etudier.ICI,
    )
    annote = subprocess.run(
        ["callgrind_annotate", "--auto=yes", "--threshold=97", str(trace)],
        capture_output=True, text=True, check=True, errors="replace",
    ).stdout
    (dossier / f"{nom}.txt").write_text(annote, encoding="utf-8")
    trace.unlink()
    dhat = subprocess.run(
        ["valgrind", "--tool=dhat", f"--dhat-out-file={dossier / (nom + '.dhat')}", feron, programme],
        capture_output=True, text=True, check=True, cwd=etudier.ICI, errors="replace",
    ).stderr
    (dossier / f"{nom}.dhat").unlink()
    memoire = [l.split("==")[-1].strip() for l in dhat.splitlines() if re.search(r"Total:|t-gmax:", l)]
    lignes = annote.splitlines()
    total = next(l for l in lignes if "PROGRAM TOTALS" in l)
    debut = next(i for i, l in enumerate(lignes) if "file:function" in l) + 2
    fonctions = []
    for ligne in lignes[debut:]:
        if not ligne.strip():
            break
        ligne = re.sub(r"\s*\[[^\]]*\]$", "", ligne)
        fonctions.append(re.sub(r"/\S*/(?=[\w.-]+:)", "", ligne.strip())[:150])
    return "\n".join([f"== {nom} : {total.strip()}", *memoire, *fonctions[:16], ""])


def main():
    feron, dossier = str(Path(sys.argv[1]).resolve()), Path(sys.argv[2]).resolve()
    dossier.mkdir(exist_ok=True)
    etudier.preparer_donnees()
    with concurrent.futures.ThreadPoolExecutor(os.cpu_count()) as equipe:
        for texte in equipe.map(lambda n: profiler(feron, dossier, n), sys.argv[3:] or etudier.tous()):
            print(texte, flush=True)


if __name__ == "__main__":
    main()
