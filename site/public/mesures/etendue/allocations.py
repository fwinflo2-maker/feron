# Des milliers de petites collections, créées puis abandonnées.
total = 0
for n in range(150000):
    paire = (n, n + 1)
    trio = [n, paire, "x"]
    fiche = {"a": trio, "b": n}
    total = total + fiche["a"][1][1] - fiche["b"]
print(total)
