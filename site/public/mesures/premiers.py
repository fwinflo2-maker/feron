limite = 600000
est_premier = [True] * (limite + 1)
n = 2
while n * n <= limite:
    if est_premier[n]:
        for multiple in range(n * n, limite + 1, n):
            est_premier[multiple] = False
    n = n + 1

nombre = 0
for n in range(2, limite + 1):
    if est_premier[n]:
        nombre = nombre + 1
print(nombre)
