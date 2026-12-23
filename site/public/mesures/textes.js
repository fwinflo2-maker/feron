const compte = new Map();
for (let n = 0; n < 600000; n++) {
  const mot = `mot${n % 1000}`;
  if (compte.has(mot)) {
    compte.set(mot, compte.get(mot) + 1);
  } else {
    compte.set(mot, 1);
  }
}
console.log(compte.size, compte.get("mot42"));
