# Trois récursions différentes : double, imbriquée et profonde.
def ackermann(m, n):
    if m == 0:
        return n + 1
    if n == 0:
        return ackermann(m - 1, 1)
    return ackermann(m - 1, ackermann(m, n - 1))

def hanoi(n, depart, but, aide):
    if n == 0:
        return 0
    return hanoi(n - 1, depart, aide, but) + 1 + hanoi(n - 1, aide, but, depart)

def profondeur(n):
    return 0 if n == 0 else 1 + profondeur(n - 1)

print(ackermann(2, 150), hanoi(16, "a", "b", "c"))
print(sum([profondeur(400) for _ in range(200)]))
