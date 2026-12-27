# Un fichier de 300 000 lignes, lu au fur et à mesure : il ne tient jamais
# en entier dans la mémoire.
totaux = {}
refus = [0]

def cumuler(ligne):
    numero, ville, montant = ligne.rstrip("\n").split(";")
    try:
        montant = int(montant)
    except ValueError:
        refus[0] = refus[0] + 1
        return
    totaux[ville] = totaux.get(ville, 0) + montant

lues = 0
with open("donnees/ventes.csv", encoding="utf-8") as fichier:
    for ligne in fichier:
        cumuler(ligne)
        lues += 1
for ville, total in sorted(totaux.items()):
    print(f"{ville:<10}{total:>14,}")
print(lues, refus[0])
