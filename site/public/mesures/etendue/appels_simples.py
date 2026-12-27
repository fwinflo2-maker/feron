# Un million d'appels d'une fonction, sans puis avec des valeurs.
def un():
    return 1

def ponderer(a, b, c, d=2):
    return a * b + c * d

def parcourir(fois):
    total = 0
    for n in range(fois):
        total = total + un() + ponderer(n, 3, 1) + ponderer(n, 1, c=2, d=5)
    return total

print(parcourir(200000))
