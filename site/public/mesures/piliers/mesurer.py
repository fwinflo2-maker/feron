"""Mesure `toujours` et `tout ou rien`, avec leurs mémoires et sans.

    python mesurer.py feron [ancien_feron] [--sortie resultats.json]

`complet` relance le même programme avec FERON_FORMULES=0 : chaque lecture refait
la formule. Les réponses doivent être identiques, sinon la mesure s'arrête. Les
programmes alternent, cinq fois chacun, après un premier tour qui ne compte pas.
"""

import json
import os
import platform
import subprocess
import sys
from pathlib import Path
from statistics import median
from time import perf_counter

ICI = Path(__file__).resolve().parent
ESSAIS = 5


def lancer(feron, nom, formules=True):
    env = {**os.environ, "FERON_FORMULES": "1" if formules else "0"}
    debut = perf_counter()
    fait = subprocess.run([feron, str(ICI / nom)], capture_output=True, check=True, env=env)
    return (perf_counter() - debut) * 1000, fait.stdout


def main():
    arguments = [a for a in sys.argv[1:] if a != "--sortie"]
    sortie = arguments.pop() if "--sortie" in sys.argv else None
    feron = str(Path(arguments[0]).resolve())
    ancien = str(Path(arguments[1]).resolve()) if len(arguments) > 1 else None
    sujets = {
        "Trois totaux lus cinquante fois": ["lire_classique.fe", "lire_toujours.fe"],
        "Deux cents totaux, un seul change": ["graphe_classique.fe", "graphe_toujours.fe"],
        "Une donnée change à chaque lecture": [None, "changer_toujours.fe"],
        "Blocs protégés sur 50 000 articles": [None, "bloc_petit.fe"],
    }
    resultats = {}
    for sujet, (classique, programme) in sujets.items():
        cas = {"nouveau": (feron, programme, True)}
        if classique:
            cas["à la main"] = (feron, classique, True)
        if "bloc" not in programme:
            cas["complet"] = (feron, programme, False)
        if ancien:
            cas["ancien"] = (ancien, programme, True)
        temps, reponses = {n: [] for n in cas}, set()
        for essai in range(ESSAIS + 1):
            for nom, (executable, fichier, formules) in cas.items():
                duree, lu = lancer(executable, fichier, formules)
                reponses.add(lu)
                if essai:
                    temps[nom].append(duree)
        if len(reponses) != 1:
            sys.exit(f"{sujet} : les réponses diffèrent {reponses}")
        resultats[sujet] = {n: round(median(t), 1) for n, t in temps.items()}
    noms = ["à la main", "complet", "ancien", "nouveau"]
    print("| Programme | Écrit sans `toujours` | Formules refaites | Version d'avant | Cette version |")
    print("| --- | --- | --- | --- | --- |")
    for sujet, r in resultats.items():
        print(f"| {sujet} | " + " | ".join(f"{r[n]:.0f} ms" if n in r else "" for n in noms) + " |")
    if sortie:
        donnees = {"systeme": platform.system(), "essais": ESSAIS, "resultats": resultats}
        Path(sortie).write_text(json.dumps(donnees, ensure_ascii=False, indent=2) + "\n", encoding="utf-8")


if __name__ == "__main__":
    main()
