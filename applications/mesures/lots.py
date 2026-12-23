# Le même traitement que lots.fe, en Python : lignes fixes, tri externe, cumul.
#   python lots.py 100000
import heapq
import itertools
import os
import sys
import time
from decimal import Decimal

N = int(sys.argv[1]) if len(sys.argv) > 1 else 20000
SOURCE, TRIE = "lots-source.txt", "lots-trie.txt"
LOT = 5000
soldes = {}


def etape(nom, action):
    debut = time.perf_counter()
    action()
    print(f"{nom} : {time.perf_counter() - debut:.2f} s")


def ecrire():
    with open(SOURCE, "w", newline="\n") as f:
        for i in range(N):
            f.write(f"{i * 7919 % 997:06}{int(Decimal(i) / 100 * 100):011}\n")


def trier():
    morceaux = []
    with open(SOURCE) as f:
        while lot := list(itertools.islice(f, LOT)):
            lot.sort(key=lambda l: l[:6])
            nom = f"lots-{len(morceaux)}.tmp"
            with open(nom, "w", newline="\n") as m:
                m.writelines(lot)
            morceaux.append(nom)
    ouverts = [open(m) for m in morceaux]
    with open(TRIE, "w", newline="\n") as s:
        s.writelines(heapq.merge(*ouverts, key=lambda l: l[:6]))
    for f, nom in zip(ouverts, morceaux):
        f.close()
        os.remove(nom)


def cumuler():
    with open(TRIE) as f:
        for compte, groupe in itertools.groupby(f, key=lambda l: l[:6]):
            soldes[compte] = sum((Decimal(l[6:17]) / 100 for l in groupe), Decimal(0))


etape("écrire", ecrire)
etape("trier", trier)
etape("lire et cumuler", cumuler)
assert sum(soldes.values()) == Decimal(N * (N - 1) // 2) / 100
print(N, "lignes,", len(soldes), "comptes, total juste")
os.remove(SOURCE)
os.remove(TRIE)
