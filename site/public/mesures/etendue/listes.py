# Ajouter, lire, remplacer, trancher, retirer, parcourir.
l = []
for n in range(200000):
    l.append(n * 3 % 1009)
for n in range(len(l) - 1):
    l[n] = l[n] + l[n + 1]
paires = l[0:200000:2]
renversee = l[::-1]
doubles = [x * 2 for x in l if x % 3 == 1]
retires = 0
while len(l) > 100000:
    retires = retires + l.pop()
total = 0
for rang, x in enumerate(paires):
    total = total + rang * x
for a, b in zip(paires, renversee):
    total = total + a - b
print(len(paires), len(doubles), retires, total, max(renversee), sum(l))
