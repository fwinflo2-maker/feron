"""Traduit des programmes Python et compare ce que les deux versions affichent.

    python outils/comparer_python.py chemin/vers/feron programme.py ...

Un programme que la traduction laisse à reprendre est compté à part : il n'est
pas comparé, car il s'arrête là où il faut écrire à la main.
"""

import pathlib
import subprocess
import sys
import tempfile
from concurrent.futures import ThreadPoolExecutor

MOTS = [("True", "vrai"), ("False", "faux"), ("None", "rien"), ("'", '"')]


def ordinaire(texte):
    """Les deux langages nomment autrement les mêmes valeurs."""
    for python, feron in MOTS:
        texte = texte.replace(python, feron)
    return [ligne.rstrip() for ligne in texte.strip().splitlines()]


def lancer(commande):
    return subprocess.run(
        commande, capture_output=True, encoding="utf-8", timeout=60, stdin=subprocess.DEVNULL
    )


def essayer(feron, chemin):
    with tempfile.TemporaryDirectory() as dossier:
        traduit = pathlib.Path(dossier) / (chemin.stem + ".fe")
        fait = lancer([feron, "depuis-python", str(chemin), str(traduit)])
        if fait.returncode:
            return "à reprendre", fait.stderr
        voulu = lancer([sys.executable, "-X", "utf8", str(chemin)])
        obtenu = lancer([feron, str(traduit)])
        attendu, recu = ordinaire(voulu.stdout), ordinaire(obtenu.stdout)
        if attendu == recu and voulu.returncode == obtenu.returncode:
            return "identique", ""
        ecarts = [
            f"  Python : {a}\n  Feron  : {b}" for a, b in zip(attendu, recu) if a != b
        ][:5]
        if len(attendu) != len(recu):
            ecarts.append(f"  {len(attendu)} lignes en Python, {len(recu)} en Feron")
        return "différent", "\n".join([*ecarts, obtenu.stderr.strip()])


def principal():
    feron, chemins = sys.argv[1], [pathlib.Path(c) for c in sys.argv[2:]]
    with ThreadPoolExecutor(4) as fils:
        bilans = list(fils.map(lambda c: essayer(feron, c), chemins))
    for chemin, (bilan, detail) in zip(chemins, bilans):
        print(f"{chemin.name} : {bilan}")
        if detail:
            print(detail)
    return any(bilan == "différent" for bilan, _ in bilans)


if __name__ == "__main__":
    sys.stdout.reconfigure(encoding="utf-8")
    sys.exit(principal())
