"""Facture avec plusieurs taux de TVA, arrondie une fois par taux."""
from collections import defaultdict
from dataclasses import dataclass, field
from decimal import ROUND_HALF_UP, Decimal


@dataclass(frozen=True)
class Ligne:
    libelle: str
    quantite: int
    prix: Decimal
    taux: Decimal

    @property
    def ht(self) -> Decimal:
        return self.quantite * self.prix


@dataclass
class Facture:
    lignes: list[Ligne] = field(default_factory=list)

    @property
    def total_ht(self) -> Decimal:
        return sum((l.ht for l in self.lignes), Decimal("0.00"))

    @property
    def tva(self) -> Decimal:
        bases: dict[Decimal, Decimal] = defaultdict(Decimal)
        for ligne in self.lignes:
            bases[ligne.taux] += ligne.ht
        return sum(
            (
                (base * taux).quantize(Decimal("0.01"), ROUND_HALF_UP)
                for taux, base in bases.items()
            ),
            Decimal("0.00"),
        )

    @property
    def ttc(self) -> Decimal:
        return self.total_ht + self.tva


facture = Facture(
    [
        Ligne("Cahier", 12, Decimal("1.99"), Decimal("0.20")),
        Ligne("Livre", 3, Decimal("14.90"), Decimal("0.055")),
        Ligne("Stylo", 25, Decimal("0.45"), Decimal("0.20")),
    ]
)
print("HT", facture.total_ht, "TVA", facture.tva, "TTC", facture.ttc)
facture.lignes.append(Ligne("Gomme", 2, Decimal("0.80"), Decimal("0.20")))
print("HT", facture.total_ht, "TVA", facture.tva, "TTC", facture.ttc)
