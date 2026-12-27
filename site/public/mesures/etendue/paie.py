# Un programme de gestion : la paie de mille personnes sur douze mois.
class Employe:
    def __init__(self, numero, base):
        self.numero = numero
        self.base = base
        self.enfants = numero % 4
        self.versements = []

    def prime(self, mois):
        return 50 * self.enfants if mois == 12 else 0

    def payer(self, mois):
        brut = self.base + self.prime(mois)
        retenue = brut * 9 // 100
        net = brut - retenue - impot(brut - retenue)
        self.versements.append({"mois": mois, "brut": brut, "net": net})
        return net

def impot(montant):
    du = 0
    for seuil, taux in [(3000, 30), (1500, 20), (500, 10)]:
        if montant > seuil:
            du += (montant - seuil) * taux // 100
            montant = seuil
    return du

equipe = [Employe(n, 800 + n * 13 % 4000) for n in range(1000)]
masse = {}
for mois in range(1, 13):
    masse[mois] = sum([e.payer(mois) for e in equipe])
mieux_payes = sorted(equipe, key=lambda e: sum([v["net"] for v in e.versements]), reverse=True)
for mois in [1, 12]:
    print(f"Mois {mois:>2} : {masse[mois]:>12,}")
print(", ".join([str(e.numero) for e in mieux_payes[:5]]))
