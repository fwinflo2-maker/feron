nombres = []
graine = 42
for n in range(200000):
    graine = (graine * 1103515245 + 12345) % 2147483648
    nombres.append(graine % 100000)

groupes = {}
for nombre in nombres:
    cle = nombre % 500
    if cle in groupes:
        groupes[cle].append(nombre)
    else:
        groupes[cle] = [nombre]

carres = [n * n for n in sorted(nombres) if n % 2 == 0]
print(len(groupes), len(groupes[7]), len(carres), carres[1000])
