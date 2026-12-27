# Beaucoup de petits textes : coller, comparer, mettre en majuscules, découper.
prenoms = ["Awa", "Koffi", "Élodie", "Ibrahim", "Zoé"]
trouves = 0
longueurs = 0
for n in range(100000):
    nom = prenoms[n % 5] + "-" + str(n % 97)
    if nom.startswith("É") or nom == "Awa-7":
        trouves = trouves + 1
    longueurs = longueurs + len(nom.upper()) + len(nom.split("-"))
print(trouves, longueurs)
