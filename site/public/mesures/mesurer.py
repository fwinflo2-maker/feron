"""Compare Feron et Python sur des programmes équivalents.

    python mesurer.py CHEMIN_DE_FERON [CHEMIN_DE_PYTHON] [--essais 9]

Chaque programme existe en deux versions, `nom.feron` et `nom.py`, qui affichent
la même réponse ; le script s'arrête si elles diffèrent. Les deux langages
s'exécutent en alternance, dans un nouveau processus à chaque fois. Le temps va
du lancement du processus à sa fin, démarrage compris. La médiane est le temps
habituel ; le minimum est l'essai le moins gêné par le reste de l'ordinateur.
"""

import argparse
import ctypes
import json
import os
import platform
import statistics
import subprocess
import sys
import time
from pathlib import Path

ICI = Path(__file__).resolve().parent
PROGRAMMES = ["bonjour", "boucle", "fibonacci", "premiers", "textes"]


class Compteurs(ctypes.Structure):
    """PROCESS_MEMORY_COUNTERS de Windows."""

    _fields_ = [("cb", ctypes.c_uint32), ("defauts", ctypes.c_uint32)] + [
        (nom, ctypes.c_size_t)
        for nom in ("pic", "actuel", "a", "b", "c", "d", "fichier", "pic_fichier")
    ]


def executer(commande):
    """Durée en millisecondes, mémoire maximale en Mio et texte affiché."""
    debut = time.perf_counter()
    p = subprocess.Popen(commande, cwd=ICI, stdout=subprocess.PIPE)
    sortie = p.stdout.read()
    if os.name == "nt":
        code = p.wait()
        duree = time.perf_counter() - debut
        compteurs = Compteurs()
        compteurs.cb = ctypes.sizeof(compteurs)
        lire = ctypes.windll.psapi.GetProcessMemoryInfo
        lire.argtypes = [ctypes.c_void_p, ctypes.POINTER(Compteurs), ctypes.c_uint32]
        lire(int(p._handle), ctypes.byref(compteurs), compteurs.cb)
        memoire = compteurs.pic / 2**20
    else:
        _, statut, usage = os.wait4(p.pid, 0)
        duree = time.perf_counter() - debut
        code = p.returncode = os.waitstatus_to_exitcode(statut)
        memoire = usage.ru_maxrss / (2**20 if sys.platform == "darwin" else 2**10)
    if code:
        sys.exit(f"{commande} a échoué (code {code})")
    return duree * 1000, memoire, sortie.decode("utf-8").replace("\r\n", "\n")


def main():
    lire = argparse.ArgumentParser(description=__doc__.splitlines()[0])
    lire.add_argument("feron")
    lire.add_argument("python", nargs="?", default=sys.executable)
    lire.add_argument("--essais", type=int, default=9)
    o = lire.parse_args()
    version = lambda c: subprocess.run([c, "--version"], capture_output=True, text=True).stdout.strip()
    langages = {"feron": [o.feron], "python": [o.python]}
    rapport = {
        "systeme": platform.platform(),
        "processeur": platform.processor(),
        "feron": version(o.feron),
        "python": version(o.python),
        "essais": o.essais,
        "programmes": {},
    }
    for nom in PROGRAMMES:
        mesures = {l: [] for l in langages}
        reponses = set()
        # Le premier tour chauffe le cache du disque : il n'est pas compté.
        for tour in range(o.essais + 1):
            for l, commande in langages.items():
                suffixe = ".feron" if l == "feron" else ".py"
                duree, memoire, sortie = executer(commande + [nom + suffixe])
                reponses.add(sortie)
                if tour:
                    mesures[l].append((duree, memoire))
        if len(reponses) != 1:
            sys.exit(f"{nom} : les réponses diffèrent {reponses}")
        rapport["programmes"][nom] = {
            l: {
                "mediane": round(statistics.median(d for d, _ in m), 1),
                "minimum": round(min(d for d, _ in m), 1),
                "memoire": round(max(k for _, k in m), 1),
            }
            for l, m in mesures.items()
        }
    print(json.dumps(rapport, ensure_ascii=False, indent=2))


if __name__ == "__main__":
    main()
