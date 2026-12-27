# Le produit de deux tableaux de 70 lignes, avec trois boucles.
def produit(a, b, taille):
    c = []
    for i in range(taille):
        ligne = []
        for j in range(taille):
            s = 0
            for k in range(taille):
                s += a[i][k] * b[k][j]
            ligne.append(s)
        c.append(ligne)
    return c

taille = 70
a = [[i + j for j in range(taille)] for i in range(taille)]
b = [[i - j for j in range(taille)] for i in range(taille)]
c = produit(a, b, taille)
print(c[3][4], c[69][69])
