// Tire de feron/outils/bibliotheques_essayees.py le domaine, le nom, le module
// importé, l'exemple et sa sortie, et les écrit dans contenu/bibliotheques.json.
//
//     node scripts/bibliotheques.mjs [--verifier] [--python CHEMIN_DE_PYTHON]
//
// --verifier n'écrit rien et échoue si le fichier n'est plus à jour. Dans les
// deux cas, chaque bibliothèque doit avoir sa phrase dans
// lib/bibliotheques-textes.ts. Le fichier Python est lu, jamais exécuté.
import { execFileSync } from "node:child_process";
import { readFileSync, writeFileSync } from "node:fs";
import { fileURLToPath } from "node:url";
import { charger, chemin } from "./charger.mjs";

const LIRE = `
import ast, json, sys
arbre = ast.parse(open(sys.argv[1], encoding="utf-8").read())
for n in arbre.body:
    if isinstance(n, ast.Assign) and n.targets[0].id == "DOMAINES":
        sys.stdout.buffer.write(json.dumps(list(ast.literal_eval(n.value).items())).encode())
`;
// Bibliothèques qui servent souvent à préparer l'exemple d'une autre.
const AIDES = new Set(["builtins", "io", "os", "importlib.metadata", "numpy", "pandas", "torch", "flask", "shapely.geometry"]);
// L'exemple n'importe pas le module principal.
const MODULES = { pymongo: "pymongo" };

function module_(nom, code) {
  if (MODULES[nom]) return MODULES[nom];
  const vus = [...code.matchAll(/^\s*(?:importer ([\w.]+)|depuis ([\w.]+) importer (\w+))/gm)].map(([, direct, depuis, objet]) => {
    if (direct) return direct;
    // « google » et « azure » sont partagés : le module est plus loin.
    if (/^(google|azure)\b/.test(depuis)) return /^[a-z]/.test(objet) ? `${depuis}.${objet}` : depuis;
    const racine = depuis.split(".")[0];
    return AIDES.has(depuis) && racine !== nom ? depuis : racine;
  });
  const choisi = vus.find((m) => m === nom) ?? vus.find((m) => !AIDES.has(m));
  if (!choisi) throw new Error(`${nom} : aucun module importé dans l'exemple`);
  return choisi;
}

const i = process.argv.indexOf("--python");
const python = i > 0 ? process.argv[i + 1] : "python";
const source = fileURLToPath(new URL("../../feron/outils/bibliotheques_essayees.py", import.meta.url));
const domaines = JSON.parse(execFileSync(python, ["-I", "-c", LIRE, source], { encoding: "utf8" })).map(([domaine, liste]) => ({
  domaine,
  liste: liste.map(([nom, code, sortie]) => ({ nom, module: module_(nom, code), code, sortie })),
}));

const noms = domaines.flatMap((d) => d.liste.map((b) => b.nom));
const connus = new Set(noms);
const { ROLES, EXCEPTIONS, LICENCES, REMARQUES, A_RELIER, AVEC } = await charger("lib/bibliotheques-textes.ts");
const fautes = [
  ...noms.filter((n, k) => noms.indexOf(n) !== k).map((n) => `${n} : deux fois dans la liste`),
  ...noms.filter((n) => !ROLES[n]).map((n) => `${n} : pas de phrase d'utilité`),
  ...[...Object.keys(ROLES), ...Object.keys(EXCEPTIONS), ...Object.keys(REMARQUES), ...Object.keys(LICENCES), ...A_RELIER, ...Object.keys(AVEC)].filter((n) => !connus.has(n)).map((n) => `${n} : absente de la liste essayée`),
];

const cible = chemin("contenu/bibliotheques.json");
const texte = JSON.stringify(domaines, null, 1) + "\n";
if (process.argv.includes("--verifier")) {
  if (readFileSync(cible, "utf8").replaceAll("\r\n", "\n") !== texte) fautes.push("contenu/bibliotheques.json n'est plus à jour : node scripts/bibliotheques.mjs");
} else if (!fautes.length) writeFileSync(cible, texte);
if (fautes.length) {
  console.error(fautes.join("\n"));
  process.exit(1);
}
console.log(`${noms.length} bibliothèques dans ${domaines.length} domaines`);
