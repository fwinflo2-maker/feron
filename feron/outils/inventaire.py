"""Inventaire des composants (SBOM, format CycloneDX 1.5) d'une version de Feron.

    python outils/inventaire.py > feron-inventaire.cdx.json

Tout est lu dans Cargo.lock et assembler.py : rien n'est téléchargé, et la même
version du dépôt donne toujours le même inventaire.
"""

import json
import re
import sys
import tomllib
from pathlib import Path

RACINE = Path(__file__).resolve().parent.parent


def composants():
    verrou = tomllib.loads((RACINE / "Cargo.lock").read_text(encoding="utf-8"))
    for paquet in verrou["package"]:
        nom, version = paquet["name"], paquet["version"]
        composant = {
            "type": "library",
            "bom-ref": f"pkg:cargo/{nom}@{version}",
            "name": nom,
            "version": version,
            "purl": f"pkg:cargo/{nom}@{version}",
        }
        if "checksum" in paquet:
            composant["hashes"] = [{"alg": "SHA-256", "content": paquet["checksum"]}]
        yield composant
    # Python n'est joint qu'aux archives faites avec --avec-python.
    texte = (RACINE / "outils" / "assembler.py").read_text(encoding="utf-8")
    python = re.search(r'^PYTHON = "(.+)"', texte, re.M).group(1)
    publication = re.search(r'^PUBLICATION = "(.+)"', texte, re.M).group(1)
    for cible, empreinte in re.findall(r'^    "([\w-]+)": "([0-9a-f]{64})"', texte, re.M):
        yield {
            "type": "platform",
            "bom-ref": f"python-build-standalone/{cible}@{python}+{publication}",
            "name": f"python-build-standalone ({cible})",
            "version": f"{python}+{publication}",
            "hashes": [{"alg": "SHA-256", "content": empreinte}],
        }


def inventaire():
    version = tomllib.loads((RACINE / "Cargo.toml").read_text(encoding="utf-8"))
    version = version["workspace"]["package"]["version"] if "package" in version.get("workspace", {}) else version["package"]["version"]
    return {
        "bomFormat": "CycloneDX",
        "specVersion": "1.5",
        "version": 1,
        "metadata": {"component": {"type": "application", "bom-ref": "feron", "name": "feron", "version": version}},
        "components": list(composants()),
    }


if __name__ == "__main__":
    sys.stdout.reconfigure(encoding="utf-8", newline="\n")
    print(json.dumps(inventaire(), ensure_ascii=False, indent=2))
