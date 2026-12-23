const nombres = [];
let graine = 42n;
for (let n = 0; n < 200000; n++) {
  // Le produit dépasse 2 ** 53 : JavaScript a besoin d'un grand entier.
  graine = (graine * 1103515245n + 12345n) % 2147483648n;
  nombres.push(Number(graine) % 100000);
}

const groupes = new Map();
for (const nombre of nombres) {
  const cle = nombre % 500;
  if (groupes.has(cle)) {
    groupes.get(cle).push(nombre);
  } else {
    groupes.set(cle, [nombre]);
  }
}

const carres = nombres.toSorted((a, b) => a - b).filter((n) => n % 2 === 0).map((n) => n * n);
console.log(groupes.size, groupes.get(7).length, carres.length, carres[1000]);
