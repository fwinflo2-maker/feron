"""Bulletin de paie simplifié. Les taux sont des exemples, pas la loi."""
from dataclasses import dataclass
from decimal import ROUND_HALF_UP, Decimal

CENTIME = Decimal("0.01")


def au_centime(montant: Decimal) -> Decimal:
    return montant.quantize(CENTIME, ROUND_HALF_UP)


@dataclass(frozen=True)
class Cotisation:
    nom: str
    taux: Decimal
    plafond: Decimal = Decimal("999999.00")

    def retenue(self, brut: Decimal) -> Decimal:
        return au_centime(min(brut, self.plafond) * self.taux)


COTISATIONS = [
    Cotisation("santé", Decimal("0.0050")),
    Cotisation("retraite de base", Decimal("0.0690"), Decimal("3925.00")),
    Cotisation("retraite complémentaire", Decimal("0.0315"), Decimal("3925.00")),
]


def salaire_brut(
    heures: Decimal, taux_horaire: Decimal, base: Decimal = Decimal("151.67")
) -> Decimal:
    if heures < 0:
        raise ValueError("les heures ne peuvent pas être négatives")
    normales = min(heures, base)
    supplementaires = max(heures - base, Decimal(0))
    majore = taux_horaire * Decimal("1.25")
    return au_centime(normales * taux_horaire + supplementaires * majore)


brut = salaire_brut(Decimal("159.67"), Decimal("18.50"))
retenues = {c.nom: c.retenue(brut) for c in COTISATIONS}
net = brut - sum(retenues.values())

for nom, montant in {**retenues, "brut": brut, "net": net}.items():
    print(f"{nom:<26}{montant:>10}")
