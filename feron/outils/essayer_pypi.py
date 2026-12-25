"""Installe des bibliothèques de pypi.org avec Feron et s'en sert.

La liste est dans `bibliotheques_essayees.py`. Tout est installé par « feron
installer », dans un projet temporaire par domaine. Rien n'est caché : une bibliothèque qui échoue est nommée.

    python outils/essayer_pypi.py [--hors-ligne] [noms...]

« --hors-ligne » n'essaie que les commandes, avec une bibliothèque fabriquée
sur place.
"""

import os
import subprocess
import sys
import tempfile
import time
import zipfile
from concurrent.futures import ThreadPoolExecutor
from pathlib import Path

from bibliotheques_essayees import DOMAINES, LIMITES

RACINE = Path(__file__).resolve().parent.parent
FERON = RACINE / "target" / "feron" / ("feron.exe" if os.name == "nt" else "feron")
# Domaines essayés en même temps, chacun dans son projet : deux bibliothèques
# éloignées peuvent demander des versions incompatibles d'une troisième.
ENSEMBLE = 3


def feron(projet, *arguments, **environnement):
    fait = subprocess.run(
        [FERON, *arguments],
        cwd=projet,
        env={**os.environ, "PYTHONIOENCODING": "utf-8", "TF_CPP_MIN_LOG_LEVEL": "3", **environnement},
        stdin=subprocess.DEVNULL,
        capture_output=True,
        timeout=1200,
    )
    lire = lambda octets: octets.decode("utf-8", "replace").replace("\r\n", "\n")
    return fait.returncode, lire(fait.stdout), lire(fait.stderr)


def fabriquer(dossier, version):
    """Une petite bibliothèque, au format que pip installe sans réseau."""
    infos = f"feron_essai-{version}.dist-info"
    with zipfile.ZipFile(dossier / f"feron_essai-{version}-py3-none-any.whl", "w") as archive:
        archive.writestr("feron_essai.py", f"VERSION = '{version}'\n")
        archive.writestr(f"{infos}/METADATA", f"Metadata-Version: 2.1\nName: feron-essai\nVersion: {version}\n")
        archive.writestr(f"{infos}/WHEEL", "Wheel-Version: 1.0\nGenerator: essai\nRoot-Is-Purelib: true\nTag: py3-none-any\n")
        archive.writestr(f"{infos}/RECORD", "")


def commandes(projet, depot):
    """Installer, lister, actualiser et désinstaller, sans réseau."""
    reglages = {"PIP_NO_INDEX": "1", "PIP_FIND_LINKS": str(depot)}
    programme = projet / "essai.fe"
    programme.write_text("importer feron_essai\nafficher(feron_essai.VERSION)\n", encoding="utf-8")

    def attendre(vrai, quoi, resultat):
        if not vrai:
            raise SystemExit(f"commandes : {quoi}\n{resultat}")

    fabriquer(depot, "1.0")
    r = feron(projet, "installer", "feron-essai", **reglages)
    attendre(r[0] == 0, "installer échoue", r)
    r = feron(projet, "essai.fe")
    attendre(r[1] == "1.0\n", "la bibliothèque installée ne s'importe pas", r)
    r = feron(projet, "lister")
    attendre("feron-essai 1.0" in r[1].replace("_", "-"), "lister ne la montre pas", r)
    r = feron(projet, "pip", "show", "feron-essai")
    attendre(r[0] == 0 and "Version: 1.0" in r[1], "feron pip ne transmet pas", r)
    fabriquer(depot, "2.0")
    r = feron(projet, "actualiser", **reglages)
    attendre(r[0] == 0 and feron(projet, "essai.fe")[1] == "2.0\n", "actualiser garde l'ancienne", r)
    r = feron(projet, "installer", "feron-essai==1.0", **reglages)
    attendre(r[0] == 0 and feron(projet, "essai.fe")[1] == "1.0\n", "la version demandée n'est pas prise", r)
    r = feron(projet, "actualiser", "feron-essai", **reglages)
    liste = (projet / "dependances.txt").read_text(encoding="utf-8")
    attendre(r[0] == 0 and "feron-essai==2.0" in liste, "la liste garde l'ancienne version", (r, liste))
    r = feron(projet, "installer", "PIL", **reglages)
    attendre(r[0] != 0 and "feron installer pillow" in r[2], "l'aide sur le nom manque", r)
    r = feron(projet, "désinstaller", "absente")
    attendre(r[0] != 0 and "n'est pas dans ce projet" in r[2], "une absente est retirée", r)
    r = feron(projet, "désinstaller", "feron-essai")
    attendre(r[0] == 0, "désinstaller échoue", r)
    liste = (projet / "dependances.txt").read_text(encoding="utf-8")
    attendre("feron" not in liste, "désinstaller la laisse dans la liste", liste)
    r = feron(projet, "essai.fe")
    attendre(r[0] != 0 and "introuvable" in r[2], "elle s'importe encore", r)
    print("commandes : installer, lister, actualiser et désinstaller, réussi", flush=True)


def essayer(projet, nom, source, attendu):
    """La raison de l'échec, ou rien."""
    code, sortie, erreurs = feron(projet, "installer", nom)
    if code:
        return "installation : " + (erreurs.strip().splitlines() or sortie.splitlines() or ["?"])[0]
    programme = projet / "essai.fe"
    programme.write_text(source + "\n", encoding="utf-8")
    code, sortie, erreurs = feron(projet, "essai.fe")
    if code or sortie.strip() != attendu:
        return f"programme : code {code}, attendu {attendu!r}\n" + (sortie + erreurs)[-1500:]
    return None


def limite(nom):
    """La raison d'un échec connu ici, ou rien."""
    ici = ("macOS" if sys.platform == "darwin" else sys.platform, "Python %d.%d" % sys.version_info[:2])
    return next((raison for (n, ou), raison in LIMITES.items() if n == nom and ou in ici), None)


def essayer_domaine(domaine, choisies):
    """Les lignes à montrer, les noms qui échouent et ceux dont c'est connu."""
    lignes, echecs, connus = [f"\n{domaine}"], [], []
    with tempfile.TemporaryDirectory(ignore_cleanup_errors=True) as dossier:
        for nom, source, attendu in choisies:
            debut = time.monotonic()
            try:
                raison = essayer(Path(dossier), nom, source, attendu)
            except subprocess.TimeoutExpired:
                raison = "délai dépassé"
            lignes.append(f"{'échec  ' if raison else 'réussi '} {nom} ({time.monotonic() - debut:.0f} s)")
            if raison and limite(nom):
                connus.append(nom)
                lignes.append(f"    limite connue : {limite(nom)}")
            elif raison:
                echecs.append(nom)
            if raison:
                lignes.append("    " + raison.replace("\n", "\n    "))
    return lignes, echecs, connus


def main():
    sys.stdout.reconfigure(encoding="utf-8", errors="replace")
    noms = [a for a in sys.argv[1:] if a != "--hors-ligne"]
    with tempfile.TemporaryDirectory(ignore_cleanup_errors=True) as dossier:
        projet, depot = Path(dossier, "projet"), Path(dossier, "depot")
        projet.mkdir()
        depot.mkdir()
        commandes(projet, depot)
    if "--hors-ligne" in sys.argv:
        return 0
    choix = {d: [e for e in liste if not noms or e[0] in noms] for d, liste in DOMAINES.items()}
    choix = {d: liste for d, liste in choix.items() if liste}
    echecs, connus = [], []
    with ThreadPoolExecutor(ENSEMBLE) as ensemble:
        for lignes, rates, limites in ensemble.map(essayer_domaine, choix, choix.values()):
            print("\n".join(lignes), flush=True)
            echecs += rates
            connus += limites
    total = sum(map(len, choix.values()))
    print(f"\n{total - len(echecs) - len(connus)} bibliothèques réussies sur {total}")
    if connus:
        print("Limites connues : " + ", ".join(connus))
    if echecs:
        print("Échecs : " + ", ".join(echecs))
    return 1 if echecs else 0


if __name__ == "__main__":
    sys.exit(main())
