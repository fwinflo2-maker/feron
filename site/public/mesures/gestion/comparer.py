"""Un travail de gestion, comparé sur la vitesse, la justesse et l'explication.

    python comparer.py chemin/de/feron [--sortie releve.json]

Vingt mille lignes de factures, tirées avec une graine fixe. La référence est
calculée ici en centimes, avec des entiers seulement : aucun des programmes
comparés n'y participe. La taxe s'arrondit par ligne, une moitié vers le haut.
"""

import json
import platform
import random
import subprocess
import sys
import tempfile
from pathlib import Path
from statistics import median
from time import perf_counter

ICI = Path(__file__).resolve().parent
LIGNES, ESSAIS = 20_000, 15


def preparer(fichier):
    hasard = random.Random(2026)
    totaux, texte = {}, ["facture,article,quantité,prix,taux"]
    for n in range(LIGNES):
        facture = f"F{n // 4:05}"
        quantite, centimes = hasard.randint(1, 40), hasard.randint(5, 9999)
        taux = hasard.choice(("5.5", "10", "18", "20"))
        texte.append(f"{facture},article {n % 97},{quantite},{centimes // 100}.{centimes % 100:02},{taux}")
        ht = quantite * centimes
        # Le taux en dixièmes de pour cent : la taxe tombe juste, en millièmes.
        taxe = (ht * int(float(taux) * 10) * 2 + 1000) // 2000
        totaux[facture] = totaux.get(facture, 0) + ht + taxe
    fichier.write_text("\n".join(texte) + "\n", encoding="utf-8", newline="\n")
    return {f: f"{t // 100}.{t % 100:02}" for f, t in totaux.items()}, texte[1:5]


def lancer(commande):
    debut = perf_counter()
    fait = subprocess.run(commande, capture_output=True, check=True)
    return (perf_counter() - debut) * 1000, fait.stdout.decode("utf-8")


def main():
    feron = str(Path(sys.argv[1]).resolve())
    sortie = sys.argv[sys.argv.index("--sortie") + 1] if "--sortie" in sys.argv else None
    programmes = {
        "Feron, `exact`": [feron, str(ICI / "factures.fe")],
        "Python, `float`": [sys.executable, str(ICI / "factures_decimaux.py")],
        "Python, `decimal`": [sys.executable, str(ICI / "factures_exact.py")],
    }
    with tempfile.TemporaryDirectory() as dossier:
        fichier = Path(dossier) / "factures.csv"
        reference, premieres = preparer(fichier)
        releves, sorties = {n: [] for n in programmes}, {}
        for _ in range(ESSAIS):
            for nom, commande in programmes.items():
                temps, sorties[nom] = lancer([*commande, str(fichier)])
                releves[nom].append(temps)
        explication = lancer([feron, str(ICI / "expliquer.fe"), str(fichier)])[1]
    resultats = {}
    for nom in programmes:
        lus = dict(l.split(";") for l in sorties[nom].split())
        faux = sum(lus.get(f) != t for f, t in reference.items())
        resultats[nom] = {"mediane": round(median(releves[nom]), 1), "faux": faux}
    # Une explication sert si elle remonte aux données : les quatre prix de la
    # première facture doivent s'y trouver.
    retrouves = sum(f'"{l.split(",")[3]}"' in explication for l in premieres)
    print(f"{len(reference)} factures, {LIGNES} lignes, {platform.system()}, Python {platform.python_version()}\n")
    print("| Programme | Temps médian | Factures fausses |\n| --- | --- | --- |")
    for nom, r in resultats.items():
        print(f"| {nom} | {r['mediane']:.0f} ms | {r['faux']} |")
    print(f"\n`pourquoi` cite {retrouves} des 4 prix de la première facture.")
    if sortie:
        donnees = {"systeme": platform.system(), "python": platform.python_version(), "factures": len(reference),
                   "lignes": LIGNES, "essais": ESSAIS, "resultats": resultats, "prix_cites": retrouves}
        Path(sortie).write_text(json.dumps(donnees, ensure_ascii=False, indent=2), encoding="utf-8")
    return resultats["Feron, `exact`"]["faux"] > 0


if __name__ == "__main__":
    sys.exit(main())
