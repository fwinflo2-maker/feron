taille = 120
dedans = 0
for ligne in range(taille):
    ci = 2.0 * ligne / taille - 1.0
    for colonne in range(taille):
        cr = 3.0 * colonne / taille - 2.0
        x = 0.0
        y = 0.0
        tour = 0
        while tour < 100 and x * x + y * y <= 4.0:
            suivant = x * x - y * y + cr
            y = 2.0 * x * y + ci
            x = suivant
            tour = tour + 1
        if tour == 100:
            dedans = dedans + 1
print(dedans)
