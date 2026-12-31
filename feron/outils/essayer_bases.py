"""Essaie « tout ou rien » avec les bases de FERON_BASES, et avec SQLite.

Les tests d'abord, puis une panne : un programme est arrêté net au milieu d'un
bloc, un autre relit la base.
"""

import os
import subprocess
import sys
import tempfile
from pathlib import Path

RACINE = Path(__file__).resolve().parents[2]
BIBLIOTHEQUES = RACINE / "bibliotheques"
FERON = RACINE / "feron" / "target" / "feron" / ("feron.exe" if os.name == "nt" else "feron")

ARRET = """importer base
importer os
importer programme

b = base.ouvrir_base(programme.arguments()[0])
b.exécuter("drop table if exists panne")
b.exécuter("create table panne (x integer)")
b.exécuter("insert into panne values (1)")
tout ou rien:
    b.exécuter("update panne set x = 2")
    b.exécuter("insert into panne values (3)")
    os._exit(9)
"""
RELIRE = """importer base
importer programme

b = base.ouvrir_base(programme.arguments()[0])
afficher([l["x"] pour l dans b.lire("select x from panne")])
"""


def lancer(*arguments):
    return subprocess.run(
        [FERON, *arguments], cwd=BIBLIOTHEQUES, capture_output=True, text=True, encoding="utf-8", timeout=300
    )


def main():
    fini = lancer("tester", "tests/test_bases.fe", "tests/test_base.fe", "tests/test_envois.fe")
    print(fini.stdout, fini.stderr)
    echecs = fini.returncode != 0
    with tempfile.TemporaryDirectory() as ici:
        adresses = [str(Path(ici) / "p.db"), *os.environ.get("FERON_BASES", "").split()]
        for nom, texte in (("_arret.fe", ARRET), ("_relire.fe", RELIRE)):
            (BIBLIOTHEQUES / nom).write_text(texte, encoding="utf-8")
        try:
            for adresse in adresses:
                code = lancer("_arret.fe", adresse).returncode
                lu = lancer("_relire.fe", adresse)
                bon = code == 9 and lu.stdout.strip() == "[1]"
                quoi = adresse.split("://")[0] if "://" in adresse else "sqlite"
                print(f"arrêt au milieu d'un bloc, {quoi} : {'rien n’est resté' if bon else (code, lu.stdout, lu.stderr)}")
                echecs |= not bon
        finally:
            for nom in ("_arret.fe", "_relire.fe"):
                (BIBLIOTHEQUES / nom).unlink()
    return int(echecs)


if __name__ == "__main__":
    sys.exit(main())
