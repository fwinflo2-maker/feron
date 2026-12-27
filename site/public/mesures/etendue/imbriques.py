# Des dictionnaires et des listes les uns dans les autres.
commandes = []
for n in range(30000):
    commandes.append({
        "client": {"nom": f"client {n % 100}", "ville": ["Lomé", "Dakar", "Douala"][n % 3]},
        "lignes": [{"article": n % 7, "prix": n % 50}, {"article": n % 11, "prix": 5}],
    })
par_ville = {}
for commande in commandes:
    ville = commande["client"]["ville"]
    if ville not in par_ville:
        par_ville[ville] = {"nombre": 0, "total": 0}
    bilan = par_ville[ville]
    bilan["nombre"] = bilan["nombre"] + 1
    for ligne in commande["lignes"]:
        bilan["total"] = bilan["total"] + ligne["prix"]
for ville, bilan in sorted(par_ville.items()):
    print(ville, bilan["nombre"], bilan["total"])
