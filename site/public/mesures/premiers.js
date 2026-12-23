const limite = 600000;
const estPremier = Array(limite + 1).fill(true);
let n = 2;
while (n * n <= limite) {
  if (estPremier[n]) {
    for (let multiple = n * n; multiple < limite + 1; multiple += n) {
      estPremier[multiple] = false;
    }
  }
  n = n + 1;
}

let nombre = 0;
for (let n = 2; n < limite + 1; n++) {
  if (estPremier[n]) {
    nombre = nombre + 1;
  }
}
console.log(nombre);
