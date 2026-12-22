// Copie dans le site ce qui vient de l'interpréteur : module et grammaire.
// Le module se compile avant, voir ../feron/README.md.
import { copyFileSync, existsSync } from "node:fs";

const feron = new URL("../../feron/", import.meta.url);
const site = new URL("../", import.meta.url);
const module = ["target/wasm/", "target/"]
  .map((d) => new URL(`${d}wasm32-unknown-unknown/release/feron_wasm.wasm`, feron))
  .find((u) => existsSync(u));
if (!module) throw new Error("module introuvable : compilez feron-wasm d'abord");
copyFileSync(module, new URL("public/feron.wasm", site));
copyFileSync(new URL("docs/grammaire.ebnf", feron), new URL("contenu/grammaire.ebnf", site));
console.log("feron.wasm et grammaire.ebnf copiés");
