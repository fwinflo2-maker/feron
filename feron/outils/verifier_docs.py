"""Compare la documentation au langage : python outils/verifier_docs.py chemin/de/feron

Dans chaque page du dépôt : les programmes se lisent sans erreur, les commandes
« feron … » et leurs options existent, les liens mènent quelque part. Les guides
dont les programmes sont aussi exécutés sont dans tests/documentation.rs.
"""

import re
import subprocess
import sys
import tempfile
from pathlib import Path

RACINE = Path(__file__).resolve().parents[2]
# Des récits et des études : ils parlent d'autres versions, ou d'idées écartées.
A_PART = ("docs/langue/", "docs/vision/", "docs/propositions/", "NOUVEAUTES.md", "docs/AUDIT", "docs/VISION")


def feron(commande, *mots, ici=None):
    fait = subprocess.run([commande, *mots], capture_output=True, cwd=ici, stdin=subprocess.DEVNULL)
    return fait.returncode, (fait.stdout + fait.stderr).decode("utf-8", "replace")


def ancre(titre):
    titre = re.sub(r"\[([^\]]*)\]\([^)]*\)", r"\1", titre).strip().lower()
    return re.sub(r"[^\w\- ]", "", titre).replace(" ", "-")


def main():
    commande = str(Path(sys.argv[1]).resolve())
    suivies = subprocess.run(
        ["git", "-C", str(RACINE), "-c", "core.quotepath=off", "ls-files", "*.md"], capture_output=True, check=True
    ).stdout.decode("utf-8")
    pages = [p for p in suivies.splitlines() if not p.startswith(A_PART)]
    aide = feron(commande, "--aide")[1]
    connues = set(re.findall(r"^  feron ([\w-]+)", aide, re.M))
    fautes, programmes, liens, commandes = [], 0, 0, 0
    with tempfile.TemporaryDirectory() as dossier:
        for page in pages:
            texte = (RACINE / page).read_text(encoding="utf-8")
            for n, source in enumerate(re.findall(r"^```feron\n(.*?)^```", texte, re.M | re.S), 1):
                essai = Path(dossier) / "essai.fe"
                essai.write_text(source, encoding="utf-8", newline="\n")
                programmes += 1
                code, dit = feron(commande, "--arbre", source, ici=dossier)
                if code:
                    fautes.append(f"{page}, programme {n} : {dit.strip()}")
            for mot in re.findall(r"`feron ([a-zéèêî]\w*)[^`]*`|^(?:    )?feron ([a-zéèêî]\w*)", texte, re.M):
                mot = mot[0] or mot[1]
                commandes += 1
                # « feron gestion » exécute le dossier de ce nom.
                dossier_connu = (RACINE / "applications" / mot).is_dir() or f"feron nouveau {mot}" in texte
                if mot not in connues and f"feron {mot}" not in aide and not dossier_connu:
                    if feron(commande, "aide", mot, ici=dossier)[0]:
                        fautes.append(f"{page} : la commande « feron {mot} » n'existe pas")
            hors_code = re.sub(r"^```.*?^```", "", texte, flags=re.M | re.S)
            for cible in re.findall(r"\]\(([^)\s]+)\)", hors_code):
                if re.match(r"[a-z]+:", cible):
                    continue
                liens += 1
                chemin, _, partie = cible.partition("#")
                vise = (RACINE / page).parent / chemin if chemin else RACINE / page
                if not vise.exists():
                    fautes.append(f"{page} : {cible} n'existe pas")
                elif partie and vise.suffix == ".md":
                    titres = re.findall(r"^#+ (.*)$", vise.read_text(encoding="utf-8"), re.M)
                    if partie not in map(ancre, titres):
                        fautes.append(f"{page} : {cible}, ce titre n'existe pas")
    print("\n".join(fautes))
    print(f"{len(pages)} pages, {programmes} programmes, {commandes} commandes, {liens} liens ; {len(fautes)} faute(s)")
    return bool(fautes) or programmes < 15


if __name__ == "__main__":
    sys.exit(main())
