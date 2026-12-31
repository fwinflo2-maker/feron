"""Compare ce que donnent deux versions de Feron, sur les programmes de l'ancienne.

    python outils/comparer_versions.py v0.13.0 ancien/feron nouveau/feron

Les programmes viennent de l'étiquette : ses exemples, ceux de sa documentation et
ceux de ses règles. La règle est celle de docs/COMPATIBILITE.md : un refus peut
devenir un résultat, un résultat ne change pas. Un changement décidé s'écrit dans
tests/changements.txt, avec sa raison.
"""

import re
import subprocess
import sys
import tempfile
from concurrent.futures import ThreadPoolExecutor
from pathlib import Path

RACINE = Path(__file__).resolve().parents[2]
CHANGEMENTS = RACINE / "feron" / "tests" / "changements.txt"


def git(*mots):
    fait = subprocess.run(["git", "-C", RACINE, *mots], capture_output=True, check=True)
    return fait.stdout.decode("utf-8")


def programmes(etiquette):
    """Rend (nom, texte) pour chaque programme de cette version."""
    for chemin in git("-c", "core.quotepath=off", "ls-tree", "-r", "--name-only", etiquette).splitlines():
        lire = lambda: git("show", f"{etiquette}:{chemin}").replace("\r\n", "\n")
        if re.fullmatch(r"feron/exemples/[^/]+\.(fe|feron)", chemin):
            yield chemin, lire()
        elif chemin == "feron/tests/conformite.txt":
            for n, bloc in enumerate(("\n" + lire()).split("\n§ ")[1:], 1):
                texte = re.split(r"^(?:--|!!|>>) ", bloc.split("\n", 1)[1], maxsplit=1, flags=re.M)[0]
                yield f"{chemin} règle {n}", texte
        elif chemin.endswith(".md") and chemin.startswith(("docs/", "feron/docs/", "README")):
            for n, texte in enumerate(re.findall(r"^```feron\n(.*?)^```", lire(), re.M | re.S), 1):
                yield f"{chemin} exemple {n}", texte


def executer(feron, texte):
    """La réussite et la sortie, dans un dossier neuf, sans Python."""
    with tempfile.TemporaryDirectory() as dossier:
        fichier = Path(dossier) / "essai.fe"
        fichier.write_text(texte, encoding="utf-8", newline="\n")
        try:
            fait = subprocess.run(
                [feron, "essai.fe"], cwd=dossier, capture_output=True, timeout=20, stdin=subprocess.DEVNULL,
                env={"FERON_PYTHON": "/inexistant", "PATH": ""},
            )
        except subprocess.TimeoutExpired:
            return None
        return fait.returncode == 0, fait.stdout.decode("utf-8", "replace").replace(dossier, "")


def main():
    etiquette, ancien, nouveau = sys.argv[1], *(str(Path(p).resolve()) for p in sys.argv[2:4])
    decides = CHANGEMENTS.read_text(encoding="utf-8")

    def comparer(cas):
        nom, texte = cas
        avant = executer(ancien, texte)
        # Un programme qui dépend de l'heure ou du hasard ne se compare pas.
        if avant is None or not avant[0] or executer(ancien, texte) != avant:
            return nom, None
        apres = executer(nouveau, texte)
        return nom, "" if apres == avant else f"avant :\n{avant[1]}\naprès :\n{apres and apres[1]}"

    with ThreadPoolExecutor(8) as fils:
        resultats = list(fils.map(comparer, programmes(etiquette)))
    compares = [r for r in resultats if r[1] is not None]
    changes = [r for r in compares if r[1] and f"\n{etiquette} | {r[0]} |" not in decides]
    for nom, detail in changes:
        print(f"=== {nom}\n{detail}")
    print(f"{len(compares)} programmes de {etiquette} comparés, {len(changes)} changement(s) inattendu(s)")
    # Trop peu de programmes : la recherche s'est trompée, pas le langage.
    return bool(changes) or len(compares) < 150


if __name__ == "__main__":
    sys.exit(main())
