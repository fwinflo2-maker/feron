// Le même interpréteur, appelé pendant la construction du site : les pages
// contiennent ainsi de vrais résultats, visibles sans attendre le module.
import { readFileSync } from "node:fs";
import { join } from "node:path";
import { interpreter, type Module, type Resultat } from "./feron";

let module: Promise<Module> | undefined;

export async function executerIci(source: string): Promise<Resultat> {
  module ??= WebAssembly.instantiate(readFileSync(join(process.cwd(), "public/feron.wasm"))).then(
    ({ instance }) => instance.exports as unknown as Module,
  );
  return interpreter(await module, source);
}
