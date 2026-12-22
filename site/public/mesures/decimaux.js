const taille = 120;
let dedans = 0;
for (let ligne = 0; ligne < taille; ligne++) {
  const ci = (2.0 * ligne) / taille - 1.0;
  for (let colonne = 0; colonne < taille; colonne++) {
    const cr = (3.0 * colonne) / taille - 2.0;
    let x = 0.0;
    let y = 0.0;
    let tour = 0;
    while (tour < 100 && x * x + y * y <= 4.0) {
      const suivant = x * x - y * y + cr;
      y = 2.0 * x * y + ci;
      x = suivant;
      tour = tour + 1;
    }
    if (tour === 100) {
      dedans = dedans + 1;
    }
  }
}
console.log(dedans);
