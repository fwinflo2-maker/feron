"""Étudie plusieurs moteurs sur les mêmes programmes, à froid puis à chaud.

    python etudier.py feron=CHEMIN python=CHEMIN [python-stable=CHEMIN ...]
           [--essais 30] [--chaud 10] [--reference feron]
           [--programmes boucle textes ...] [--sortie etude.json]

Un moteur dont le nom commence par « python » exécute le fichier `.py` ; les
autres, le fichier `.feron`. Tous doivent afficher la même réponse.

Deux mesures, jamais mélangées :
- à froid : un processus neuf par essai, du lancement à la fin. Démarrage,
  lecture et traduction du programme sont compris ;
- à chaud (`--chaud N`) : le programme entier est répété dans un même processus,
  dans une boucle ajoutée telle quelle dans les deux langages. Les deux
  premières répétitions ne comptent pas. Démarrage et traduction n'y sont pas.

Les moteurs passent à tour de rôle, dans un ordre qui tourne à chaque essai. Un
premier tour n'est pas compté. Toutes les durées sont gardées dans le fichier de
sortie. Seule la bibliothèque standard de Python est employée.
"""

import argparse
import datetime
import hashlib
import json
import os
import platform
import random
import statistics
import subprocess
import sys
import tempfile
from pathlib import Path

import mesurer

ICI = Path(__file__).resolve().parent
ETENDUE = ICI / "etendue"
DONNEES = ICI / "donnees"
ECHAUFFEMENT = 2


def suffixe(moteur):
    return ".py" if moteur.startswith("python") else ".feron"


def tous():
    return mesurer.PROGRAMMES + sorted(p.stem for p in ETENDUE.glob("*.feron"))


def source(nom, moteur):
    dossier = ICI if nom in mesurer.PROGRAMMES else ETENDUE
    return dossier / (nom + suffixe(moteur))


def preparer_donnees(lignes=300_000):
    """Le gros fichier que lisent les programmes `flux_*`, toujours le même."""
    fichier = DONNEES / "ventes.csv"
    if fichier.exists():
        return
    DONNEES.mkdir(exist_ok=True)
    villes = ["Lomé", "Cotonou", "Douala", "Dakar", "Abidjan"]
    with fichier.open("w", encoding="utf-8", newline="\n") as sortie:
        for n in range(lignes):
            montant = "abîmé" if n % 1000 == 999 else 100 + n * 37 % 900
            sortie.write(f"{n};{villes[n * 7 % 5]};{montant}\n")


def processeur():
    if sys.platform == "linux":
        for ligne in Path("/proc/cpuinfo").read_text().splitlines():
            if ligne.startswith("model name"):
                return ligne.split(":", 1)[1].strip()
    if sys.platform == "win32":
        import winreg

        cle = r"HARDWARE\DESCRIPTION\System\CentralProcessor\0"
        with winreg.OpenKey(winreg.HKEY_LOCAL_MACHINE, cle) as k:
            return winreg.QueryValueEx(k, "ProcessorNameString")[0].strip()
    if sys.platform == "darwin":
        lu = subprocess.run(["sysctl", "-n", "machdep.cpu.brand_string"], capture_output=True, text=True)
        return lu.stdout.strip()
    return platform.processor()


def intervalle(durees, tirages=2000):
    """Intervalle de confiance à 95 % de la médiane, par rééchantillonnage."""
    hasard = random.Random(1)
    medianes = sorted(
        statistics.median(hasard.choices(durees, k=len(durees))) for _ in range(tirages)
    )
    return [medianes[int(tirages * 0.025)], medianes[int(tirages * 0.975) - 1]]


def resumer(durees):
    q1, mediane, q3 = statistics.quantiles(durees, n=4, method="inclusive")
    rang = sorted(durees)[max(0, -(-len(durees) * 95 // 100) - 1)]
    arrondir = lambda n: round(n, 2)  # noqa: E731
    return {
        "mediane": arrondir(mediane),
        "confiance95": [arrondir(n) for n in intervalle(durees)],
        "minimum": arrondir(min(durees)),
        "p95": arrondir(rang),
        "quartiles": [arrondir(q1), arrondir(q3)],
        "ecart_type": arrondir(statistics.stdev(durees)),
        "agite": q3 - q1 > mediane * mesurer.CALME,
        "essais": [arrondir(d) for d in durees],
    }


def executer(moteurs, nom, moteur, fichier=None):
    return mesurer.executer([moteurs[moteur], str(fichier or source(nom, moteur))])


def memoire_seule(moteurs, nom, moteur):
    """Mémoire maximale, en Mio, relevée à part sous Linux.

    Linux compte à un processus la mémoire de celui qui le lance, ici ce script :
    les petites valeurs seraient cachées. GNU time, lui, n'en prend presque pas.
    """
    r = subprocess.run(
        ["/usr/bin/time", "-f", "%M", moteurs[moteur], str(source(nom, moteur))],
        cwd=ICI, env=mesurer.ENVIRONNEMENT, stdout=subprocess.DEVNULL, stderr=subprocess.PIPE, check=True,
    )
    return int(r.stderr.split()[-1]) / 1024


def a_froid(moteurs, nom, essais):
    releves = {m: [] for m in moteurs}
    reponses = {}
    ordre = list(moteurs)
    for tour in range(essais + 1):
        for moteur in ordre:
            duree, memoire, sortie = executer(moteurs, nom, moteur)
            reponses.setdefault(sortie, moteur)
            if tour:
                releves[moteur].append((duree, memoire))
        ordre.append(ordre.pop(0))
    if len(reponses) != 1:
        sys.exit(f"{nom} : les réponses diffèrent {reponses}")
    if os.path.exists("/usr/bin/time") and sys.platform == "linux":
        for m in moteurs:
            pics = [memoire_seule(moteurs, nom, m) for _ in range(3)]
            releves[m] = [(d, max(pics)) for d, _ in releves[m]]
    return {
        m: resumer([d for d, _ in r]) | {"memoire": round(max(k for _, k in r), 1)}
        for m, r in releves.items()
    }


def repete(nom, moteur, fois):
    """Le programme, répété dans une boucle qui note la durée de chaque tour."""
    corps = source(nom, moteur).read_text(encoding="utf-8").splitlines()
    corps = "\n".join("    " + ligne if ligne.strip() else "" for ligne in corps)
    if moteur.startswith("python"):
        return (
            "from time import perf_counter as _heure\n_durees = []\n"
            f"for _tour in range({fois}):\n    _debut = _heure()\n{corps}\n"
            "    _durees.append((_heure() - _debut) * 1000)\n"
            'print("\\n@" + ";".join(str(d) for d in _durees))\n'
        )
    return (
        "depuis dates importer secondes\ndurées_ = []\n"
        f"pour tour_ dans intervalle({fois}):\n    début_ = secondes()\n{corps}\n"
        "    durées_.ajouter((secondes() - début_) * 1000)\n"
        'afficher("\\n@" + ";".joindre([texte(d) pour d dans durées_]))\n'
    )


def a_chaud(moteurs, nom, fois, processus=3):
    releves = {m: [] for m in moteurs}
    with tempfile.TemporaryDirectory(dir=ICI) as dossier:
        for _ in range(processus):
            for moteur in moteurs:
                fichier = Path(dossier) / (nom + suffixe(moteur))
                fichier.write_text(repete(nom, moteur, fois + ECHAUFFEMENT), encoding="utf-8", newline="\n")
                sortie = executer(moteurs, nom, moteur, fichier)[2]
                durees = [float(d) for d in sortie.rsplit("@", 1)[1].split(";")]
                releves[moteur] += durees[ECHAUFFEMENT:]
    return {m: resumer(d) for m, d in releves.items()}


def tableau(titre, resultats, reference):
    moteurs = list(next(iter(resultats.values())))
    autres = [m for m in moteurs if m != reference]
    print(f"\n### {titre}\n")
    print("| Programme | " + " | ".join(moteurs) + " | " + " | ".join(f"{reference} / {m}" for m in autres) + " |")
    print("| --- " * (1 + len(moteurs) + len(autres)) + "|")
    for nom, r in resultats.items():
        cases = [
            f"{r[m]['mediane']:.1f} ms" + (f", {r[m]['memoire']:.1f} Mio" if "memoire" in r[m] else "")
            + (" ~" if r[m]["agite"] else "")
            for m in moteurs
        ]
        ecarts = [f"{(r[reference]['mediane'] / r[m]['mediane'] - 1) * 100:+.0f} %" for m in autres]
        print(f"| {nom} | " + " | ".join(cases + ecarts) + " |", flush=True)


def main():
    lire = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    lire.add_argument("moteurs", nargs="+", help="nom=chemin")
    lire.add_argument("--essais", type=int, default=30)
    lire.add_argument("--chaud", type=int, default=0)
    lire.add_argument("--reference")
    lire.add_argument("--machine", default="")
    lire.add_argument("--programmes", nargs="+", default=tous(), choices=tous())
    lire.add_argument("--sortie", type=Path)
    o = lire.parse_args()
    if o.essais < 3:
        lire.error("il faut au moins 3 essais")
    moteurs = dict(m.split("=", 1) for m in o.moteurs)
    reference = o.reference or next(iter(moteurs))
    preparer_donnees()
    rapport = {
        "date": datetime.date.today().isoformat(),
        "machine": o.machine,
        "systeme": platform.platform(),
        "processeur": processeur(),
        "fils": os.cpu_count(),
        "versions": {m: mesurer.version(c) for m, c in moteurs.items()},
        "executables": {
            m: hashlib.sha256(Path(c).read_bytes()).hexdigest() for m, c in moteurs.items()
        },
        "essais": o.essais,
        "unites": {"temps": "millisecondes", "memoire": "mébioctets"},
        "froid": {},
        "chaud": {},
        "empreintes": {
            source(n, m).name: hashlib.sha256(source(n, m).read_bytes().replace(b"\r\n", b"\n")).hexdigest()
            for n in o.programmes
            for m in moteurs
        },
    }
    for cle in ("processeur", "systeme", "versions"):
        print(cle, ":", rapport[cle])
    for nom in o.programmes:
        rapport["froid"][nom] = a_froid(moteurs, nom, o.essais)
        # L'horloge de Feron compte en millisecondes : « bonjour » dure trop peu.
        if o.chaud and nom != "bonjour":
            rapport["chaud"][nom] = a_chaud(moteurs, nom, o.chaud)
    tableau("À froid : un processus neuf par essai", rapport["froid"], reference)
    if o.chaud:
        tableau("À chaud : le programme répété dans un même processus", rapport["chaud"], reference)
    if o.sortie:
        o.sortie.write_text(json.dumps(rapport, ensure_ascii=False, indent=1) + "\n", encoding="utf-8", newline="\n")


if __name__ == "__main__":
    sys.stdout.reconfigure(encoding="utf-8")
    main()
