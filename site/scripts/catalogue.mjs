// Copie dans le site la liste des paquets du catalogue : le site se déploie seul,
// sans le reste du dépôt.
//
//     node scripts/catalogue.mjs              met la liste à jour
//     node scripts/catalogue.mjs --verifier   échoue si elle a vieilli
import { readFileSync, readdirSync, writeFileSync } from "node:fs";

const catalogue = new URL("../../catalogue/", import.meta.url);
const liste = new URL("../contenu/catalogue.json", import.meta.url);

const paquets = readdirSync(catalogue)
  .filter((nom) => nom.endsWith(".txt"))
  .sort()
  .map((nom) => {
    const lignes = readFileSync(new URL(nom, catalogue), "utf8").split(/\r?\n/);
    const champ = (cle) => lignes.find((l) => l.split("=")[0].trim() === cle)?.replace(/^[^=]*=/, "").trim() ?? "";
    return { nom: champ("nom"), version: champ("version"), description: champ("description"), adresse: champ("adresse") };
  });

const texte = JSON.stringify(paquets, null, 2) + "\n";
if (!process.argv.includes("--verifier")) {
  writeFileSync(liste, texte);
  console.log(`${paquets.length} paquets copiés`);
} else if (readFileSync(liste, "utf8").replaceAll("\r\n", "\n") !== texte) {
  console.error("contenu/catalogue.json a vieilli : lancez « npm run catalogue » dans site/");
  process.exit(1);
}
