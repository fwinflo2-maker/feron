const fiches = [];
for (let n = 0; n < 150000; n++) {
  fiches.push({ numéro: n, nom: `client ${n}`, solde: n * 1.5 });
}

let total = 0.0;
for (const fiche of fiches) {
  total = total + fiche.solde;
}
console.log(fiches.length, Math.trunc(total));
