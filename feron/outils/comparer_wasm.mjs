// Vérifie que Feron donne le même résultat dans le navigateur et sur
// l'ordinateur : chaque programme passe par les deux, sortie et erreur
// comprises.
//
//   node outils/comparer_wasm.mjs feron.wasm target/release/feron
import { spawnSync } from "node:child_process";
import { mkdtempSync, readFileSync, readdirSync, rmSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";

const [wasm, commande] = process.argv.slice(2);
if (!commande) {
  console.error("usage : node comparer_wasm.mjs feron.wasm commande_feron");
  process.exit(2);
}
const module = await WebAssembly.compile(readFileSync(wasm));

async function dansLeNavigateur(source) {
  const { exports: feron } = await WebAssembly.instantiate(module);
  feron.regler_heure(0, 0);
  feron.vider();
  for (const octet of new TextEncoder().encode(source)) feron.ecrire(octet);
  const json = Uint8Array.from({ length: feron.executer() }, (_, i) => feron.lire(i));
  return JSON.parse(new TextDecoder().decode(json));
}

const exemples = new URL("../exemples/", import.meta.url);
const programmes = readdirSync(exemples)
  .filter((nom) => nom.endsWith(".feron"))
  .map((nom) => [nom, readFileSync(new URL(nom, exemples), "utf8")])
  // Le navigateur n'a ni clavier, ni fichier, ni module voisin.
  .filter(([, source]) => !/demander\(|importer|ouvrir\(/.test(source));
programmes.push(
  ["calculs exacts", "afficher(0.1 + 0.2, 1e16, 1 / 3, 7 // -2, 7 % -2, 2 ** 0.5, 10 ** 15 + 0.5)"],
  ["grands entiers", "afficher(9223372036854775807)\nafficher(9223372036854775807 + 1)"],
  ["ordre des clés", "d = {n * 7919 % 101: n pour n dans intervalle(60)}\nd.retirer(0)\nafficher(d)"],
  ["hasard à graine", "importer hasard\nhasard.graine(7)\nafficher([hasard.nombre(1, 1000) pour n dans intervalle(20)])"],
  ["maths", "importer maths\nafficher(maths.sinus(1), maths.logarithme(10), maths.racine(2), maths.exponentielle(1.5))"],
  ["json", 'importer données\nafficher(données.écrire_json(données.lire_json(\'{"a": [1, 2.50, null, "é"]}\')))'],
  ["contrat", 'fonction f(n):\n    exige n > 0, "positif"\n    retourner n\nafficher(f(1))\nf(-1)'],
  ["division", "afficher(1)\nafficher(1 / 0)"],
  ["nom inconnu", "total = 1\nafficher(totl)"],
  ["syntaxe", "si vrai\n    rien"],
);

const dossier = mkdtempSync(join(tmpdir(), "feron-wasm-"));
let ecarts = 0;
try {
  for (const [nom, source] of programmes) {
    const fichier = join(dossier, "programme.feron");
    writeFileSync(fichier, source);
    const local = spawnSync(commande, [fichier], { encoding: "utf8" });
    if (local.error) throw local.error;
    const web = await dansLeNavigateur(source);
    const net = (t) => (t ?? "").replaceAll("\r\n", "\n").trimEnd();
    const message = web.erreur?.message ?? "";
    const pareil =
      net(web.sortie) === net(local.stdout) &&
      !!web.erreur === (local.status !== 0) &&
      net(local.stderr).includes(message);
    if (!pareil) {
      ecarts++;
      console.log(`ÉCART  ${nom}\n--- navigateur\n${net(web.sortie)}\n${JSON.stringify(web.erreur)}\n--- ordinateur\n${net(local.stdout)}\n${net(local.stderr)}`);
    }
  }
} finally {
  rmSync(dossier, { recursive: true, force: true });
}
console.log(`${programmes.length} programmes comparés, ${ecarts} écart(s)`);
process.exit(ecarts ? 1 : 0);
