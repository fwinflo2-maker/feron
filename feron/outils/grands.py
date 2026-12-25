"""Calcule avec Python les résultats attendus de tests/grands.txt.

Python sert ici de second avis : les grands entiers de Feron sont écrits à
part, et `tests/grands.rs` compare les deux. Usage : python outils/grands.py
"""

import random
from pathlib import Path

h = random.Random(20261225)
BORDS = [0, 1, 2, 3, 10, 2**31, 2**32 - 1, 2**32, 2**63 - 1, 2**63, 2**63 + 1, 2**64 - 1,
         2**64, 2**96 - 1, 2**127, 2**128 - 1, 10**18, 10**27, 10**38]


def tirer(bits):
    if h.random() < 0.25:
        n = h.choice(BORDS)
    else:
        n = h.getrandbits(h.randint(1, bits))
        # De longues suites de 1 ou de 0 éprouvent les retenues.
        if h.random() < 0.3:
            n |= ((1 << h.randint(1, bits)) - 1) << h.randint(0, 64)
    return -n if h.random() < 0.4 else n


def ecrire(n):
    return f"({n})" if n < 0 else str(n)


def valeur(v):
    if isinstance(v, bool):
        return "vrai" if v else "faux"
    return repr(v)


lignes = []
CALCULS = ["+", "-", "*", "//", "%", "&", "|", "^", "<", "<=", "==", "/"]
for i in range(900):
    bits = 1500 if i % 30 == 0 else 260
    a, b = tirer(bits), tirer(bits if i % 2 else 90)
    op = CALCULS[i % len(CALCULS)]
    if op in ("//", "%", "/") and b == 0:
        b = 7
    if op == "/" and max(abs(a), abs(b)) >= 2**900:
        a >>= 700
    if op == "/" and max(abs(a), abs(b)) < 2**63:
        # Deux petits entiers se divisent comme avant, en décimal.
        a += 2**70
    texte = f"{ecrire(a)} {op} {ecrire(b)}"
    lignes.append((texte, valeur(eval(texte))))
for _ in range(60):
    a, n = tirer(130), h.randint(0, 150)
    for op in ("<<", ">>"):
        lignes.append((f"{ecrire(a)} {op} {n}", valeur(eval(f"({a}) {op} {n}"))))
    a, n = tirer(70), h.randint(0, 12)
    lignes.append((f"{ecrire(a)} ** {n}", valeur(a**n)))
    a = tirer(200)
    lignes.append((f"~{ecrire(a)}", valeur(~a)))
    lignes.append((f"décimal({a})", valeur(float(a))))
    lignes.append((f"entier(décimal({a}))", valeur(int(float(a)))))
    for f in ("x", "X", "b", "o", "d", ",", "+d", "080"):
        lignes.append((f'f"{{{a}:{f}}}"', '"' + format(a, f) + '"'))
sortie = Path(__file__).parent.parent / "tests" / "grands.txt"
sortie.write_text("".join(f"{e}\t{r}\n" for e, r in lignes), encoding="utf-8", newline="\n")
print(len(lignes), "calculs")
