import { readFileSync } from "node:fs";
import { fileURLToPath } from "node:url";
import ts from "typescript";

export const chemin = (c) => fileURLToPath(new URL(`../${c}`, import.meta.url));

// Le serveur construit avec Node 20, qui ne lit pas le TypeScript.
export const charger = (c) => {
  const { outputText } = ts.transpileModule(readFileSync(chemin(c), "utf8"), { compilerOptions: { module: ts.ModuleKind.ESNext, target: ts.ScriptTarget.ES2022 } });
  return import(`data:text/javascript,${encodeURIComponent(outputText)}`);
};
