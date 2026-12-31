"""Le temps de trois programmes, avant et après le code intermédiaire.

    python outils/comparer_vitesse.py ancien/feron nouveau/feron

Échoue si l'un d'eux va moins de deux fois plus vite. Les deux versions passent à
tour de rôle, pour qu'une machine occupée les ralentisse pareil.
"""

import subprocess
import sys
from pathlib import Path
from statistics import median
from time import perf_counter

MESURES = Path(__file__).resolve().parents[2] / "site" / "public" / "mesures"


def temps(feron, programme):
    debut = perf_counter()
    subprocess.run([feron, programme], check=True, capture_output=True)
    return (perf_counter() - debut) * 1000


bon = True
print("| Programme | Avant | Après | Rapport |\n| --- | --- | --- | --- |")
for nom in ("boucle", "premiers", "fibonacci"):
    programme = MESURES / f"{nom}.feron"
    releves = [[temps(f, programme) for f in sys.argv[1:3]] for _ in range(31)]
    avant, apres = (median(r[i] for r in releves) for i in (0, 1))
    bon &= avant >= 2 * apres
    print(f"| {nom} | {avant:.0f} ms | {apres:.0f} ms | {avant / apres:.2f} |")
sys.exit(not bon)
