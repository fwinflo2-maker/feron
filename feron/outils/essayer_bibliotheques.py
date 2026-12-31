"""Essaie les bibliothèques officielles avec la commande assemblée.

Tests, exemples de la documentation, puis l'application de tâches, avec ses
paquets installés et un vrai service. Rien n'est téléchargé.
"""

import json
import os
import re
import secrets
import subprocess
import tempfile
import time
import urllib.request
from concurrent.futures import ThreadPoolExecutor
from pathlib import Path

RACINE = Path(__file__).resolve().parents[2]
BIBLIOTHEQUES = RACINE / "bibliotheques"
TACHES = RACINE / "applications" / "taches"
VIREMENTS = RACINE / "applications" / "virements"
FERON = RACINE / "feron" / "target" / "feron" / ("feron.exe" if os.name == "nt" else "feron")


def lancer(ici, *arguments):
    fini = subprocess.run(
        [FERON, *arguments], cwd=ici, capture_output=True, text=True, encoding="utf-8", timeout=180
    )
    if fini.returncode:
        raise RuntimeError(f"{arguments} : code {fini.returncode}\n{fini.stdout}{fini.stderr}")
    return fini.stdout


def exemples():
    texte = (BIBLIOTHEQUES / "LISEZMOI.md").read_text(encoding="utf-8")
    trouves = re.findall(r"```\n(importer.*?)```(?:(?:(?!```).)*?```text\n(.*?)```)?", texte, re.S)
    essayes = 0
    for code, attendu in trouves:
        fichier = BIBLIOTHEQUES / "_exemple.fe"
        try:
            fichier.write_text(code, encoding="utf-8")
            # Sans résultat annoncé, l'exemple a besoin d'un réseau ou d'un écran.
            lancer(BIBLIOTHEQUES, "verifier", fichier.name)
            obtenu = lancer(BIBLIOTHEQUES, fichier.name) if attendu else attendu
        finally:
            fichier.unlink()
        if obtenu != attendu:
            raise RuntimeError(f"exemple différent :\n{code}\nobtenu :\n{obtenu}\nattendu :\n{attendu}")
        essayes += 1
    if essayes < 8:
        raise RuntimeError(f"{essayes} exemples trouvés seulement")
    return f"{essayes} conformes"


def service():
    """Ouvre le service sur un port libre et lui parle depuis Python."""
    jeton = secrets.token_hex(16)
    with tempfile.TemporaryDirectory() as ici:
        environnement = {**os.environ, "TACHES_JETON": jeton, "TACHES_BASE": str(Path(ici) / "t.db")}
        processus = subprocess.Popen(
            [FERON, "taches.fe", "servir", "--port", "0"],
            cwd=TACHES, env=environnement, stderr=subprocess.PIPE, text=True, encoding="utf-8",
        )
        try:
            premiere = processus.stderr.readline()
            adresse = re.search(r"http://127\.0\.0\.1:\d+", premiere)
            if not adresse:
                raise RuntimeError(f"le service n'a pas démarré : {premiere}{processus.stderr.read()}")
            lancer(TACHES, "taches.fe", "sonder", adresse[0])
            demande = urllib.request.Request(
                adresse[0] + "/taches",
                data=json.dumps({"titre": "Été"}).encode(),
                headers={"Content-Type": "application/json", "Authorization": f"Bearer {jeton}"},
            )
            with urllib.request.urlopen(demande, timeout=10) as reponse:
                recu = json.load(reponse)
            if (reponse.status, recu["titre"]) != (201, "Été"):
                raise RuntimeError(f"réponse inattendue : {reponse.status} {recu}")
        finally:
            processus.kill()
            # Sous Windows, Python est un second processus : il doit s'arrêter aussi,
            # sinon cette lecture attendrait sans fin.
            processus.communicate(timeout=20)


def tests():
    return lancer(BIBLIOTHEQUES, "tester", "tests").strip().splitlines()[-1]


def application():
    lancer(TACHES, "installer")
    lancer(TACHES, "verifier", "--types")
    bilan = lancer(TACHES, "tester").strip().splitlines()[-1]
    service()
    return f"{bilan} ; le service répond"


def virements():
    """Base, boîte d'envoi et « tout ou rien » dans un même programme."""
    lancer(VIREMENTS, "installer")
    lancer(VIREMENTS, "verifier")
    bilan = lancer(VIREMENTS, "tester").strip().splitlines()[-1]
    if lancer(VIREMENTS, "virements.fe") != (VIREMENTS / "virements.attendu").read_text(encoding="utf-8"):
        raise RuntimeError("virements.fe ne donne pas virements.attendu")
    return bilan


def chronometrer(partie):
    debut = time.monotonic()
    bilan = partie()
    print(f"{partie.__name__} ({time.monotonic() - debut:.0f} s) : {bilan}", flush=True)


if __name__ == "__main__":
    # Quatre parties sans rien en commun, donc ensemble.
    with ThreadPoolExecutor() as fils:
        for fini in [fils.submit(chronometrer, partie) for partie in (tests, exemples, application, virements)]:
            fini.result()
