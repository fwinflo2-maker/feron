"""Refait les mesures publiées, sur votre machine.

    python outils/refaire_les_mesures.py chemin/de/feron

Rien n'est envoyé. Le relevé s'écrit à l'écran, prêt à être collé dans un ticket :
https://github.com/fwinflo2-maker/feron/issues/new?template=mesures.yml
Il contient le système, le processeur et les temps ; ni nom, ni chemin.
"""

import os
import platform
import subprocess
import sys
from pathlib import Path

MESURES = Path(__file__).resolve().parents[2] / "site" / "public" / "mesures"


def lancer(script, feron):
    fait = subprocess.run(
        [sys.executable, "-X", "utf8", str(MESURES / script), feron],
        capture_output=True, text=True, encoding="utf-8",
    )
    if fait.returncode:
        # Un résultat faux est aussi un résultat : il se montre.
        return f"{fait.stdout}\n{fait.stderr.strip().splitlines()[-1] if fait.stderr.strip() else 'échec'}"
    return fait.stdout.strip()


def main():
    if len(sys.argv) != 2:
        sys.exit(__doc__)
    feron = str(Path(sys.argv[1]).resolve())
    version = subprocess.run([feron, "--version"], capture_output=True, text=True, encoding="utf-8").stdout.strip()
    processeur = platform.processor() or platform.machine()
    print(f"{version}, {platform.system()} {platform.release()}, {processeur}, {os.cpu_count()} cœurs\n")
    print("Cinq mille factures\n")
    print(lancer("gestion/comparer.py", feron))
    print("\n« toujours » et « tout ou rien »\n")
    print(lancer("piliers/mesurer.py", feron))


if __name__ == "__main__":
    main()
