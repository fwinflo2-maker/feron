# Une erreur sur cinq lignes : la signaler, la rattraper, continuer.
def verifier(n):
    if n % 5 == 0:
        raise ValueError("refusé")
    return n

acceptes = 0
refuses = 0
finis = 0
for n in range(100000):
    try:
        acceptes = acceptes + verifier(n)
    except ValueError as e:
        refuses = refuses + 1
    finally:
        finis = finis + 1
print(acceptes, refuses, finis)
