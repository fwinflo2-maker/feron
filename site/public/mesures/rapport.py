# Un cas réel : des lignes de ventes, dont certaines sont abîmées, deviennent un rapport.
villes = ["Lomé", "Cotonou", "Douala", "Dakar", "Abidjan"]
produits = ["pain", "lait", "riz", "savon"]
lignes = []
for n in range(60000):
    ville = villes[n * 7 % 5]
    produit = produits[n * 3 % 4]
    montant = "abîmé" if n % 1000 == 999 else str(100 + n * 37 % 900)
    lignes.append(f"{ville};{produit};{montant}")

def lire(ligne):
    ville, produit, montant = ligne.split(";")
    return ville, produit, int(montant)

totaux = {}
refus = 0
for ligne in lignes:
    try:
        ville, produit, montant = lire(ligne)
    except ValueError:
        refus = refus + 1
        continue
    cle = ville.upper() + " " + produit
    totaux[cle] = totaux.get(cle, 0) + montant

for cle, total in sorted(totaux.items()):
    print(f"{cle:<16}{total:>12,}")
print("Lignes refusées :", refus)
