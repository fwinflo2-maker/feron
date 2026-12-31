"""Les mêmes factures, avec le module decimal et l'arrondi demandé par la règle."""

import csv
import sys
from decimal import ROUND_HALF_UP, Decimal

CENTIME = Decimal("0.01")
totaux = {}
with open(sys.argv[1], encoding="utf-8", newline="") as f:
    for l in csv.DictReader(f):
        ht = int(l["quantité"]) * Decimal(l["prix"])
        taxe = (ht * Decimal(l["taux"]) / 100).quantize(CENTIME, ROUND_HALF_UP)
        totaux[l["facture"]] = totaux.get(l["facture"], Decimal(0)) + ht + taxe

for facture, total in totaux.items():
    print(f"{facture};{total:.2f}")
