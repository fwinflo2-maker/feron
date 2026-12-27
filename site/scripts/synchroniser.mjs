// Copie dans le site ce qui vient de l'interpréteur : module et grammaire.
// Le module se compile avant, voir ../feron/README.md.
import { copyFileSync, statSync } from "node:fs";

const feron = new URL("../../feron/", import.meta.url);
const site = new URL("../", import.meta.url);
const age = (u) => statSync(u, { throwIfNoEntry: false })?.mtimeMs ?? 0;
// Le module peut se trouver à deux endroits : le plus récent est le bon.
const compile = ["target/wasm/", "target/"]
  .map((d) => new URL(`${d}wasm32-unknown-unknown/release/feron_wasm.wasm`, feron))
  .sort((a, b) => age(b) - age(a))[0];
if (!age(compile)) throw new Error("module introuvable : compilez feron-wasm d'abord");
copyFileSync(compile, new URL("public/feron.wasm", site));
copyFileSync(new URL("docs/grammaire.ebnf", feron), new URL("contenu/grammaire.ebnf", site));
console.log(`feron.wasm (${Math.round(statSync(compile).size / 1024)} Ko) et grammaire.ebnf copiés`);
