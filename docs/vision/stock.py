"""Sortie de stock : toute la commande part, ou rien ne bouge."""


class Stock:
    def __init__(self, quantites: dict[str, int]) -> None:
        self.quantites = dict(quantites)
        self.journal: list[tuple[str, int]] = []

    def _verifier(self, article: str, quantite: int) -> None:
        if quantite <= 0:
            raise ValueError("une quantité est positive")
        if article not in self.quantites:
            raise ValueError(f"article inconnu : {article}")
        if self.quantites[article] < quantite:
            raise ValueError(
                f"{article} : {self.quantites[article]} en stock, {quantite} demandés"
            )

    def livrer(self, commande: dict[str, int]) -> None:
        # Tout vérifier d'abord, tout modifier ensuite.
        for article, quantite in commande.items():
            self._verifier(article, quantite)
        for article, quantite in commande.items():
            self.quantites[article] -= quantite
            self.journal.append((article, -quantite))


stock = Stock({"cahier": 40, "stylo": 100, "règle": 3})
stock.livrer({"cahier": 10, "stylo": 20})
try:
    stock.livrer({"cahier": 5, "règle": 4})
except ValueError as e:
    print("Refusé :", e)

print(stock.quantites)
print(stock.journal)
