# Les mêmes calculs que exacts.fe, avec le module decimal de Python.
import time
from decimal import Decimal

N = 300000
x, y = Decimal("19.99"), Decimal("0.07")
d, k = 19.99, 1999


def mesurer(nom, action):
    meilleur = min(chronometrer(action) for _ in range(5))
    print(nom, round(meilleur * 1000000000 / N), "ns")


def chronometrer(action):
    debut = time.perf_counter()
    action()
    return time.perf_counter() - debut


def vide():
    for _ in range(N):
        pass


def exacts():
    for _ in range(N):
        x * 3 + y


def decimaux():
    for _ in range(N):
        d * 3 + 0.07


def entiers():
    for _ in range(N):
        k * 3 + 7


mesurer("boucle vide", vide)
mesurer("a * 3 + b, Decimal", exacts)
mesurer("a * 3 + b, float", decimaux)
mesurer("a * 3 + b, int", entiers)
