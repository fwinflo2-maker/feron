# Des textes composés, avec et sans format.
total = 0
for n in range(80000):
    prix = n * 1.25
    ligne = f"{n:>8} | article {n % 50} | {prix:.2f} | {n * 1000:,}"
    total = total + len(ligne)
print(total, ligne)
