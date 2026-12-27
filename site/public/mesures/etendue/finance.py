# Un compte tenu en nombres exacts : aucune somme n'est approchée.
from decimal import ROUND_HALF_UP, Decimal

centime = Decimal("0.01")
taux = Decimal("0.18")
total = Decimal("0")
taxes = Decimal("0")
for n in range(60000):
    montant = Decimal(n % 900) + Decimal("0.99")
    taxe = (montant * taux).quantize(centime, ROUND_HALF_UP)
    total = total + montant + taxe
    taxes = taxes + taxe
print(total, taxes)
