# Des fonctions fabriquées par d'autres, puis données en valeur.
def ajouter(n):
    return lambda x: x + n

def composer(f, g):
    return lambda x: g(f(x))

total = 0
for n in range(60000):
    f = composer(ajouter(n), ajouter(1))
    total = total + f(n) + f(1)
print(total)
