"""Compte ce qui se compte dans le corpus comparatif et dans les applications.

    python mesurer_syntaxe.py

Ce sont des quantités de texte, pas des mesures de compréhension : aucune
personne n'a lu ces programmes pendant un essai.
"""
import re
import statistics
from pathlib import Path

RACINE = Path(__file__).resolve().parents[2]
CORPUS = RACINE / "docs" / "langue" / "corpus"


def compter(texte):
    lignes = [l for l in texte.splitlines() if l.strip() and not l.strip().startswith("#")]
    corps = "\n".join(lignes)
    return len(lignes), len(re.findall(r"[^\W\d_]\w*", corps)), len(re.findall(r"[^\w\s]", corps))


def corpus():
    problemes = sorted({f.name.rsplit("-", 1)[0] for f in CORPUS.iterdir()})
    sortes = ["structure.fe", "intention.txt", "declaratif.txt", "retenue.fe"]
    print(f"{'lignes / mots / signes':24}", *(f"{s.split('.')[0]:>16}" for s in sortes))
    totaux = {s: [] for s in sortes}
    for p in problemes:
        cases = []
        for s in sortes:
            f = CORPUS / f"{p}-{s}"
            if not f.exists():
                f = CORPUS / f"{p}-structure.fe"
            n = compter(f.read_text(encoding="utf-8"))
            totaux[s].append(n)
            cases.append("/".join(map(str, n)))
        print(f"{p:24}", *(f"{c:>16}" for c in cases))
    print(f"{'total':24}", *(f"{'/'.join(str(sum(c)) for c in zip(*t)):>16}" for t in totaux.values()))


def applications():
    """Où les deux formes retenues serviraient dans les programmes existants."""
    fichiers = [f for d in ("applications", "bibliotheques") for f in (RACINE / d).rglob("*.fe")]
    lignes = chaines = constructeurs = copies = 0
    longueurs = []
    for f in fichiers:
        texte = f.read_text(encoding="utf-8")
        toutes = texte.splitlines()
        lignes += len(toutes)
        for i, l in enumerate(toutes):
            m = re.match(r"(\s*)si (\w+(?:\.\w+)*) (?:==|est|dans|<|>)", l)
            if m:
                suite = re.compile(re.escape(m[1]) + r"sinon si " + re.escape(m[2]) + r" ")
                n = 1
                for s in toutes[i + 1:]:
                    if s.strip() and len(s) - len(s.lstrip()) < len(m[1]):
                        break
                    if suite.match(s):
                        n += 1
                    elif s.startswith(m[1]) and s[len(m[1]):len(m[1]) + 1].strip() and not s.strip().startswith("sinon"):
                        break
                if n >= 3:
                    chaines += 1
                    longueurs.append(n)
            if re.match(r"\s+(constructeur|fonction __créer__)\(soi, ", l):
                constructeurs += 1
                marge = len(l) - len(l.lstrip())
                corps = []
                for s in toutes[i + 1:]:
                    if s.strip() and len(s) - len(s.lstrip()) <= marge:
                        break
                    if s.strip():
                        corps.append(s.strip())
                copies += all(re.match(r"soi\.(\w+) = \1$", c) or c.startswith("exige ") for c in corps)
    print(f"\n{len(fichiers)} fichiers, {lignes} lignes")
    print(f"suites de trois tests ou plus sur la même valeur : {chaines}", f"(médiane {statistics.median(longueurs)} cas)" if longueurs else "")
    print(f"constructeurs : {constructeurs}, dont {copies} ne font que vérifier et recopier leurs paramètres")


corpus()
applications()
