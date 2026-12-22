fiches = []
for n in range(150000):
    fiches.append({"numéro": n, "nom": f"client {n}", "solde": n * 1.5})

total = 0.0
for fiche in fiches:
    total = total + fiche["solde"]
print(len(fiches), int(total))
