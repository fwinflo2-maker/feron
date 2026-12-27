# Trier des nombres, des textes, des tuples, et selon une clé.
nombres = []
graine = 7
for n in range(60000):
    graine = (graine * 1103515245 + 12345) % 2147483648
    nombres.append(graine)
textes = [str(n) for n in nombres]
paires = [(n % 100, n) for n in nombres]
a = sorted(nombres)
b = sorted(textes)
c = sorted(paires)
d = sorted(nombres, key=lambda n: n % 1000, reverse=True)
e = sorted(a)
print(a[5], b[5], c[5], d[5], e[5])
