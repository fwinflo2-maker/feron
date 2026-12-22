// Exécute les programmes montrés sur le site avec un module compilé, et
// range leurs vraies réponses dans contenu/apercu.json. Rien n'y est écrit à la
// main : pour changer un exemple, modifiez-le ici puis relancez le script.
//
//     node scripts/apercu.mjs CHEMIN_DU_MODULE.wasm
import { readFileSync, writeFileSync } from "node:fs";

const PROGRAMMES = {
  pourquoi: `prix = 35
quantité = 4
remise = 10
total = prix * quantité - remise

pourquoi total`,
  toujours: `prix = 35
quantité = 4
toujours total = prix * quantité

afficher(total)
quantité = 10
afficher(total)`,
  toutOuRien: `soldes = {"Awa": 100, "Koffi": 50}

tout ou rien:
    soldes["Koffi"] += 500
    échouer("solde insuffisant")
sauf comme erreur:
    afficher("Annulé :", erreur)

afficher(soldes)`,
};

const { instance } = await WebAssembly.instantiate(readFileSync(process.argv[2]));
const feron = instance.exports;
const apercu = {};
for (const [nom, code] of Object.entries(PROGRAMMES)) {
  feron.vider();
  for (const octet of new TextEncoder().encode(code)) feron.ecrire(octet);
  const json = new Uint8Array(feron.executer());
  for (let i = 0; i < json.length; i++) json[i] = feron.lire(i);
  const { sortie, erreur } = JSON.parse(new TextDecoder().decode(json));
  if (erreur) throw new Error(`${nom} : ${erreur.rendu}`);
  apercu[nom] = { code, sortie: sortie.trimEnd() };
}
writeFileSync(new URL("../contenu/apercu.json", import.meta.url), JSON.stringify(apercu, null, 2) + "\n");
console.log(Object.entries(apercu).map(([n, a]) => `${n}\n${a.sortie}`).join("\n\n"));
