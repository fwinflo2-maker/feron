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

export type Salaire = { prime: number; avance: number };
export const SALAIRE: Salaire = { prime: 50000, avance: 30000 };
/** Les trois instructions dans un même programme. */
export const bulletin = ({ prime, avance }: Salaire) => `base = 300000 parce que {"nom": "Salaire de base", "motif": "contrat du 3 janvier", "unité": "FCFA"}
prime = ${prime} parce que {"motif": "prime de rendement", "règle": "accord, article 12"}
avance = 0 parce que "aucune avance en cours"
toujours net = base + prime - avance parce que {"nom": "Salaire net"}

tout ou rien:
    avance = ${avance} parce que {"motif": "avance sur salaire", "auteur": "Awa Koné", "date": "2026-12-12"}
    exige net >= 200000, "il resterait moins de 200 000 FCFA"
sauf ErreurContrat comme refus:
    afficher("Refusé :", refus)

pourquoi net en clair`;

export type Panier = { prix: number; taux: number; port: number };
export const PANIER: Panier = { prix: 14, taux: 20, port: 8 };
/** Quatre formules qui se lisent entre elles. Le port n'est lu que sous 100. */
export const panier = ({ prix, taux, port }: Panier) => `prix = ${prix}
taux = ${taux}
port = ${port}
toujours articles = prix * 6
toujours taxe = articles * taux // 100
toujours livraison = port si articles < 100 sinon 0
toujours total = articles + taxe + livraison

afficher(articles, taxe, livraison, total)`;
