"""Exécute les programmes de python/essais, puis ceux des versions publiées,
et compare leur sortie.

Chaque programme se sert de vraies bibliothèques ; celles qui manquent font
sauter les programmes qui les demandent, sauf avec --tout.

    python outils/essayer.py [--ecrire] [noms...]
"""

import importlib.util
import os
import re
import subprocess
import sys
import tempfile
from concurrent.futures import ThreadPoolExecutor
from pathlib import Path

RACINE = Path(__file__).resolve().parent.parent
ESSAIS = RACINE / "python" / "essais"
ANCIENS = RACINE / "tests" / "anciens"
FERON = Path(os.environ.get("FERON") or RACINE / "target" / "feron" / ("feron.exe" if os.name == "nt" else "feron"))


def executer(programme):
    """Sortie du programme, suivie de son code quand ce n'est pas 0."""
    with tempfile.TemporaryDirectory() as dossier:
        fait = subprocess.run(
            [FERON, programme],
            cwd=dossier,
            env={**os.environ, "FERON_PYTHON": sys.executable, "PYTHONDONTWRITEBYTECODE": "1"},
            stdin=subprocess.DEVNULL,
            stdout=subprocess.PIPE,
            stderr=subprocess.STDOUT,
            timeout=600,
        )
    texte = fait.stdout.decode("utf-8", "replace").replace("\r\n", "\n").replace(str(programme), programme.name)
    # Journal de TensorFlow, qui porte l'heure, et premier lancement de Matplotlib.
    texte = re.sub(r"^(WARNING: All log messages before absl|I\d{4} |Matplotlib is building).*\n", "", texte, flags=re.M)
    return texte + (f"[code {fait.returncode}]\n" if fait.returncode else "")


def manquantes(programme):
    """Bibliothèques annoncées en première ligne : `# demande : numpy, flask`."""
    premiere = programme.read_text(encoding="utf-8").splitlines()[0]
    demande = re.match(r"# demande : (.+)", premiere)
    noms = demande.group(1).split(", ") if demande else []
    return [n for n in noms if not presente(n)]


def presente(nom):
    """Dit si une bibliothèque, ou une version comme « Python 3.11 », est là."""
    if nom.startswith("Python "):
        return sys.version_info >= tuple(map(int, nom[7:].split(".")))
    return importlib.util.find_spec({"scikit-learn": "sklearn"}.get(nom, nom)) is not None


def publie(programme):
    """Ce que le programme doit afficher. Si `pourquoi` en dit plus depuis la
    version publiée, « .explication » le montre : seules les branches d'une
    explication ont le droit de différer de « .attendu »."""
    attendu = programme.with_suffix(".attendu").read_text(encoding="utf-8")
    nouvelle = programme.with_suffix(".explication")
    if not nouvelle.exists():
        return attendu
    texte = nouvelle.read_text(encoding="utf-8")
    resultats = [[l for l in t.splitlines() if l[:1] not in ("├", "│", "└", " ")] for t in (texte, attendu)]
    if resultats[0] != resultats[1]:
        raise SystemExit(f"{nouvelle} change un résultat, pas seulement une explication")
    return texte


def main():
    options = {a for a in sys.argv[1:] if a.startswith("--")}
    choisis = [a for a in sys.argv[1:] if not a.startswith("--")]
    programmes = sorted(ESSAIS.glob("*.fe"))
    if "--ecrire" not in options:  # ceux-là ne changent jamais
        programmes += sorted(p for p in ANCIENS.glob("*/python/*") if p.suffix in (".fe", ".feron"))
    programmes = [p for p in programmes if not choisis or p.stem in choisis]
    a_faire, echecs = [], 0
    for p in programmes:
        absentes = manquantes(p)
        if absentes and "--tout" not in options:
            print(f"sauté   {p.stem} : il manque {', '.join(absentes)}")
        else:
            a_faire.append(p)
    with ThreadPoolExecutor(2) as fils:
        for p, obtenu in zip(a_faire, fils.map(executer, a_faire)):
            attendu = p.with_suffix(".attendu")
            if "--ecrire" in options:
                attendu.write_text(obtenu, encoding="utf-8", newline="\n")
                print(f"écrit   {p.stem}")
            elif obtenu == publie(p):
                print(f"réussi  {p.stem}")
            else:
                echecs += 1
                print(f"ÉCHEC   {p.stem}\n--- obtenu\n{obtenu}--- attendu\n{publie(p)}")
    print(f"{len(a_faire) - echecs} programmes réussis sur {len(a_faire)}")
    return 1 if echecs or not a_faire else 0


if __name__ == "__main__":
    sys.stdout.reconfigure(encoding="utf-8")
    sys.exit(main())
