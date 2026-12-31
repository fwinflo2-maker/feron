"""Écrit l'empreinte de chaque fichier d'un dossier, dans le même ordre partout."""

import hashlib
import sys
from pathlib import Path

dossier = Path(sys.argv[1])
fichiers = {f.relative_to(dossier).as_posix(): f for f in dossier.rglob("*") if f.is_file()}
if not fichiers:
    sys.exit("aucun fichier")
for nom in sorted(fichiers):
    print(hashlib.sha256(fichiers[nom].read_bytes()).hexdigest(), nom)
