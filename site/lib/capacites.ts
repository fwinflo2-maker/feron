// Les programmes des démonstrations de l'accueil. La page les exécute pendant
// la construction du site, puis le navigateur les relance avec vos valeurs.

export type Paie = { heures: number; taux: number; retenues: number };
export const PAIE: Paie = { heures: 160, taux: 15, retenues: 528 };
export const paie = ({ heures, taux, retenues }: Paie) => `heures = ${heures}
taux = ${taux}
brut = heures * taux
retenues = ${retenues}
net = brut - retenues

pourquoi net`;

export type Commande = { prix: number; quantite: number };
export const COMMANDE: Commande = { prix: 12, quantite: 5 };
/** La même formule, écrite deux fois : une copie, et une règle. */
export const suivi = ({ prix, quantite }: Commande) => `prix = 12
quantité = 3
copie = prix * quantité
toujours total = prix * quantité

prix = ${prix}
quantité = ${quantite}
afficher(copie)
afficher(total)`;

export const STOCK = { cahier: 40, règle: 3 };
export type Stock = typeof STOCK;
/** Le même programme, avec ou sans la ligne « tout ou rien ». */
export function commande(regles: number, protege: boolean) {
  const gestes = [
    'stock["cahier"] -= 5',
    "afficher(stock)",
    `stock["règle"] -= ${regles}`,
    "afficher(stock)",
    'exige stock["règle"] >= 0, "il manque une règle"',
  ];
  const marge = protege ? "        " : "    ";
  return `stock = {"cahier": 40, "règle": 3}
essayer:
${protege ? "    tout ou rien:\n" : ""}${gestes.map((g) => marge + g).join("\n")}
sauf comme erreur:
    afficher("Échec :", erreur)
afficher(stock)`;
}

export type Client = "école" | "particulier";
export const remise = (client: Client, montant: number) => `fonction remise(client, montant):
    si client == "école" et montant >= 200:
        retourner montant * 15 // 100
    sinon si montant >= 500:
        retourner montant * 10 // 100
    sinon:
        retourner 0

accordée = remise("${client}", ${montant})
pourquoi accordée`;
