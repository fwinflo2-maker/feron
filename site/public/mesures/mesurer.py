"""Compare Feron, Python et, au besoin, Node.js sur des programmes équivalents.

    python mesurer.py CHEMIN_DE_FERON [CHEMIN_DE_PYTHON]
           [--node CHEMIN_DE_NODE] [--essais 11] [--machine "texte"]
           [--sortie resultats.json]

Chaque programme existe dans chaque langage, sous le même nom, et doit afficher
la même réponse ; le script s'arrête si elles diffèrent.

La méthode :
- chaque essai est un nouveau processus ; le temps va de son lancement à sa fin,
  démarrage compris ;
- les langages s'exécutent à tour de rôle, dans un ordre qui tourne à chaque
  essai, pour qu'un ralentissement de l'ordinateur les touche tous ;
- un premier tour, qui remplit le cache du disque, n'est pas compté ;
- la médiane est le temps habituel, le minimum l'essai le moins gêné. L'écart
  entre les quartiles dit si l'ordinateur était calme : au-delà de 15 % de la
  médiane, le script le signale et la mesure est à refaire.

Seule la bibliothèque standard de Python est employée.
"""

import argparse
import ctypes
import datetime
import hashlib
import json
import os
import platform
import statistics
import subprocess
import sys
import time
from pathlib import Path

ICI = Path(__file__).resolve().parent
PROGRAMMES = [
    "bonjour",
    "boucle",
    "decimaux",
    "premiers",
    "fibonacci",
    "textes",
    "grouper",
    "memoire",
    "rapport",
]
SUFFIXES = {"feron": ".feron", "python": ".py", "node": ".js"}
CALME = 0.15
# Feron et Node.js écrivent toujours en UTF-8 ; Python sous Windows, sur demande.
ENVIRONNEMENT = {**os.environ, "PYTHONUTF8": "1"}


class Compteurs(ctypes.Structure):
    """PROCESS_MEMORY_COUNTERS de Windows."""

    _fields_ = [("cb", ctypes.c_uint32), ("defauts", ctypes.c_uint32)] + [
        (nom, ctypes.c_size_t)
        for nom in ("pic", "actuel", "a", "b", "c", "d", "fichier", "pic_fichier")
    ]


def executer(commande):
    """Durée en millisecondes, mémoire maximale en Mio et texte affiché."""
    debut = time.perf_counter()
    p = subprocess.Popen(commande, cwd=ICI, env=ENVIRONNEMENT, stdout=subprocess.PIPE)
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


def resumer(mesures):
    temps = [d for d, _ in mesures]
    q1, mediane, q3 = statistics.quantiles(temps, n=4, method="inclusive")
    return {
        "mediane": round(mediane, 1),
        "minimum": round(min(temps), 1),
        "quartiles": [round(q1, 1), round(q3, 1)],
        "memoire": round(max(m for _, m in mesures), 1),
        "essais": [round(d, 1) for d in temps],
    }


def version(commande):
    r = subprocess.run([commande, "--version"], capture_output=True, text=True, encoding="utf-8")
    return r.stdout.strip()


def main():
    lire = argparse.ArgumentParser(description=__doc__.splitlines()[0])
    lire.add_argument("feron")
    lire.add_argument("python", nargs="?", default=sys.executable)
    lire.add_argument("--node")
    lire.add_argument("--essais", type=int, default=11)
    lire.add_argument("--machine", default=platform.processor())
    lire.add_argument("--sortie", type=Path)
    lire.add_argument("--programmes", nargs="+", default=PROGRAMMES, choices=PROGRAMMES)
    o = lire.parse_args()
    if o.essais < 3:
        lire.error("il faut au moins 3 essais")

    langages = {"feron": o.feron, "python": o.python}
    if o.node:
        langages["node"] = o.node
    versions = {nom: version(commande) for nom, commande in langages.items()}
    if "node" in versions:
        versions["node"] = "Node.js " + versions["node"].removeprefix("v")

    rapport = {
        "date": datetime.date.today().isoformat(),
        "machine": o.machine,
        "systeme": platform.platform(),
        "processeur": platform.processor(),
        "fils": os.cpu_count(),
        "versions": versions,
        "essais": o.essais,
        "unites": {"temps": "millisecondes", "memoire": "mébioctets"},
        "programmes": {},
    }
    agites = []
    for nom in o.programmes:
        mesures = {langage: [] for langage in langages}
        reponses = {}
        ordre = list(langages)
        for tour in range(o.essais + 1):
            for langage in ordre:
                duree, memoire, sortie = executer([langages[langage], nom + SUFFIXES[langage]])
                reponses.setdefault(sortie, langage)
                if tour:
                    mesures[langage].append((duree, memoire))
            ordre.append(ordre.pop(0))
        if len(reponses) != 1:
            sys.exit(f"{nom} : les réponses diffèrent {reponses}")
        rapport["programmes"][nom] = {langage: resumer(m) for langage, m in mesures.items()}
        for langage, r in rapport["programmes"][nom].items():
            q1, q3 = r["quartiles"]
            agite = (q3 - q1) / r["mediane"] > CALME
            if agite:
                agites.append(f"{nom} ({langage})")
            print(
                f"{nom:<12} {langage:<7} médiane {r['mediane']:>8} ms   minimum {r['minimum']:>8} ms"
                f"   mémoire {r['memoire']:>6} Mio{'   agité' if agite else ''}",
                file=sys.stderr,
            )
    rapport["agites"] = agites
    # L'empreinte prouve que le programme mesuré est bien celui qui est publié.
    # Les fins de ligne n'y comptent pas : Git les change d'un système à l'autre.
    rapport["empreintes"] = {
        nom + SUFFIXES[langage]: hashlib.sha256(
            (ICI / (nom + SUFFIXES[langage])).read_bytes().replace(b"\r\n", b"\n")
        ).hexdigest()
        for nom in o.programmes
        for langage in langages
    }
    texte = json.dumps(rapport, ensure_ascii=False, indent=2) + "\n"
    if o.sortie:
        o.sortie.write_text(texte, encoding="utf-8", newline="\n")
    else:
        print(texte, end="")
    if agites:
        print("L'ordinateur n'était pas calme pour : " + ", ".join(agites), file=sys.stderr)


if __name__ == "__main__":
    main()
