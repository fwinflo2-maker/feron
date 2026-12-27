# Insertions en masse, puis recherches répétées, présentes et absentes.
stock = {}
for n in range(150000):
    stock[n * 7919 % 1000003] = n
trouves = 0
for n in range(300000):
    if n in stock:
        trouves = trouves + stock[n] % 3
noms = {}
for n in range(50000):
    noms["client " + str(n)] = n
somme = 0
for n in range(50000):
    somme = somme + noms.get("client " + str(n * 2), 1)
for n in range(0, 50000, 2):
    noms.pop("client " + str(n))
print(len(stock), trouves, somme, len(noms))
