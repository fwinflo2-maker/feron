// Dans le navigateur, une récursion sans fin doit finir par un message de Feron,
// jamais par une pile débordée du moteur JavaScript.
//
//     node --stack-size=500 outils/recursions_wasm.mjs feron_wasm.wasm
//
// La pile réduite imite un fil de navigateur, plus étroit que celui de Node.
import { readFileSync } from "node:fs";

const compile = new WebAssembly.Module(readFileSync(process.argv[2]));
const lancer = (code) => {
  const { exports: feron } = new WebAssembly.Instance(compile);
  feron.vider();
  for (const octet of new TextEncoder().encode(code)) feron.ecrire(octet);
  const json = new Uint8Array(feron.executer());
  for (let i = 0; i < json.length; i++) json[i] = feron.lire(i);
  return JSON.parse(new TextDecoder().decode(json));
};

const chaine = (n) =>
  "a0 = 1\n" + Array.from({ length: n }, (_, i) => `toujours a${i + 1} = a${i} + 1`).join("\n") + `\nafficher(a${n})\n`;

// Chacun doit se terminer par une erreur « Limite atteinte ».
const sansFin = {
  "fonction": "fonction f(n):\n    retourner f(n + 1)\nf(0)\n",
  "formule sur elle-même": "a = 1\ntoujours a = a + 1\nafficher(a)\n",
  "deux formules": "b = 1\ntoujours a = b + 1\ntoujours b = a + 1\nafficher(a)\n",
  "chaîne de 2000 formules": chaine(2000),
  "texte d'objet": "classe A:\n    fonction __texte__(soi):\n        retourner texte(soi)\nafficher(A())\n",
  "égalité d'objet": "classe A:\n    fonction __égal__(soi, autre):\n        retourner A() == A()\nafficher(A() == A())\n",
};
// Et ce qui reste raisonnable doit encore marcher.
const permis = { "chaîne de 150 formules": [chaine(150), "151\n"] };

const fautes = [];
const essayer = (nom, code, attendu) => {
  try {
    const { sortie, erreur } = lancer(code);
    const bon = attendu === undefined ? erreur?.rendu.startsWith("Limite atteinte") : sortie === attendu;
    if (!bon) fautes.push(`${nom} : ${erreur?.rendu ?? sortie}`);
  } catch (cause) {
    fautes.push(`${nom} : ${cause.message}`);
  }
};
for (const [nom, code] of Object.entries(sansFin)) essayer(nom, code);
for (const [nom, [code, attendu]] of Object.entries(permis)) essayer(nom, code, attendu);

if (fautes.length) {
  console.error(fautes.join("\n\n"));
  process.exit(1);
}
console.log(`${Object.keys(sansFin).length + Object.keys(permis).length} récursions : des messages, aucune pile débordée`);
