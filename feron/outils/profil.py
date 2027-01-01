"""Compile en deux fois : la seconde sait quels chemins du moteur servent le plus.

    python outils/profil.py cargo build --release -p feron

La commande est exécutée une première fois avec des compteurs, dans un dossier à
part. L'exécutable obtenu fait tourner les programmes d'`entrainement/` et
d'`exemples/`, puis la commande est exécutée telle quelle avec ce profil. Le
résultat se place donc là où `cargo` le met toujours. Le programme compilé fait
exactement la même chose : seuls changent l'ordre du code et ce qui est recopié
sur place. Python, GCC et Rust sont distribués ainsi.

Demande le composant `llvm-tools` de rustup.
"""

import json
import os
import shutil
import subprocess
import sys
import tempfile
import time
from pathlib import Path

RACINE = Path(__file__).resolve().parent.parent
SEPARATEUR = "\x1f"


def outil_llvm():
    racine = subprocess.run(["rustc", "--print", "sysroot"], capture_output=True, text=True, check=True).stdout.strip()
    nom = "llvm-profdata" + (".exe" if os.name == "nt" else "")
    trouves = sorted(Path(racine).glob(f"lib/rustlib/*/bin/{nom}"))
    if not trouves:
        raise SystemExit("llvm-profdata est introuvable : rustup component add llvm-tools")
    return trouves[0]


def avec(environnement, *options):
    deja = environnement.get("CARGO_ENCODED_RUSTFLAGS", "")
    options = [*filter(None, deja.split(SEPARATEUR)), *options]
    return {**environnement, "CARGO_ENCODED_RUSTFLAGS": SEPARATEUR.join(options)}


def executable(commande, environnement):
    """Compile, et rend l'emplacement de la commande `feron`."""
    commande = [*commande, "--target-dir", str(RACINE / "target" / "compteurs")]
    if "--message-format" not in commande:
        commande += ["--message-format", "json-render-diagnostics"]
    sortie = subprocess.run(commande, cwd=RACINE, env=environnement, stdout=subprocess.PIPE, check=True).stdout
    for ligne in sortie.splitlines():
        message = json.loads(ligne)
        if message.get("executable") and message["target"]["name"] == "feron":
            return message["executable"]
    raise SystemExit("la compilation n'a pas donné de commande « feron »")


def apprendre(commande, environnement):
    """Rend le fichier de profil que la commande `cargo` pourra employer."""
    llvm = outil_llvm()
    dossier = RACINE / "target" / "profil"
    shutil.rmtree(dossier, ignore_errors=True)
    dossier.mkdir(parents=True)
    releves = dossier / "releves"
    feron = executable(commande, avec(environnement, f"-Cprofile-generate={releves}", "--cfg=feron_profil"))
    # Les programmes de construction ont aussi été comptés : ils ne servent pas.
    shutil.rmtree(releves, ignore_errors=True)
    releves.mkdir()
    environnement = {**os.environ, "LLVM_PROFILE_FILE": str(releves / "%m-%p.profraw")}
    entrainement = sorted((RACINE / "outils" / "entrainement").glob("*.fe"))
    exemples = sorted((RACINE / "exemples").glob("*.fe"))
    with tempfile.TemporaryDirectory() as ailleurs:
        for programme in [*entrainement, *exemples]:
            debut = time.perf_counter()
            fin = subprocess.run(
                [feron, str(programme)], cwd=ailleurs, env=environnement, timeout=120,
                stdin=subprocess.DEVNULL, capture_output=True, text=True, encoding="utf-8", errors="replace",
            )
            print(f"{programme.name:<20}{time.perf_counter() - debut:6.1f} s", file=sys.stderr)
            # Un exemple peut attendre une saisie ; l'entraînement, jamais.
            if fin.returncode and programme in entrainement:
                raise SystemExit(f"{programme.name} a échoué :\n{fin.stdout}\n{fin.stderr}")
    if not any(releves.iterdir()):
        raise SystemExit("l'entraînement n'a laissé aucun relevé")
    profil = dossier / "feron.profdata"
    subprocess.run([llvm, "merge", "-o", profil, releves], check=True)
    print(f"profil : {profil.stat().st_size // 1024} Kio", file=sys.stderr)
    return profil


def optimiser(commande, environnement):
    """L'environnement avec lequel `commande` emploiera un profil tout neuf."""
    return avec(environnement, f"-Cprofile-use={apprendre(commande, environnement)}")


if __name__ == "__main__":
    if len(sys.argv) < 2:
        raise SystemExit(__doc__)
    sys.exit(subprocess.run(sys.argv[1:], cwd=RACINE, env=optimiser(sys.argv[1:], dict(os.environ))).returncode)
