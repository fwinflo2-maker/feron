// Un cas réel : des lignes de ventes, dont certaines sont abîmées, deviennent un rapport.
const villes = ["Lomé", "Cotonou", "Douala", "Dakar", "Abidjan"];
const produits = ["pain", "lait", "riz", "savon"];
const lignes = [];
for (let n = 0; n < 60000; n++) {
  const ville = villes[(n * 7) % 5];
  const produit = produits[(n * 3) % 4];
  const montant = n % 1000 === 999 ? "abîmé" : String(100 + ((n * 37) % 900));
  lignes.push(`${ville};${produit};${montant}`);
}

function lire(ligne) {
  const [ville, produit, montant] = ligne.split(";");
  if (Number.isNaN(Number(montant))) {
    throw new RangeError(montant);
  }
  return [ville, produit, Number(montant)];
}

const totaux = new Map();
let refus = 0;
for (const ligne of lignes) {
  let vente;
  try {
    vente = lire(ligne);
  } catch {
    refus = refus + 1;
    continue;
  }
  const [ville, produit, montant] = vente;
  const cle = ville.toUpperCase() + " " + produit;
  totaux.set(cle, (totaux.get(cle) ?? 0) + montant);
}

for (const [cle, total] of [...totaux].sort(([a], [b]) => (a < b ? -1 : 1))) {
  console.log(cle.padEnd(16) + total.toLocaleString("en-US").padStart(12));
}
console.log("Lignes refusées :", refus);
