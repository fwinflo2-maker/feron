"""Les mêmes factures, écrites comme on les écrit d'abord : avec des décimaux."""

import csv
import sys

totaux = {}
with open(sys.argv[1], encoding="utf-8", newline="") as f:
    for l in csv.DictReader(f):
        ht = int(l["quantité"]) * float(l["prix"])
        taxe = round(ht * float(l["taux"]) / 100, 2)
        totaux[l["facture"]] = totaux.get(l["facture"], 0) + ht + taxe

for facture, total in totaux.items():
    print(f"{facture};{total:.2f}")
