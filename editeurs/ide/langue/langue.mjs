// Le français de Feron IDE : présent dès le premier démarrage, et complété là
// où le pack de la communauté est en retard sur la base.
import { createHash } from "node:crypto";
import { existsSync, readdirSync, readFileSync, writeFileSync } from "node:fs";
import { join } from "node:path";
import { fileURLToPath } from "node:url";

const ici = fileURLToPath(new URL("./", import.meta.url));
const json = (f) => JSON.parse(readFileSync(f, "utf8").replace(/^\uFEFF/, ""));
const emplacements = (t) => [...new Set(t.match(/\{\d+\}/g) ?? [])].sort().join();
/** Une traduction d'une autre version ne vaut que si elle reçoit les mêmes valeurs. */
const convient = (anglais, t) => typeof t === "string" && t !== "" && emplacements(anglais) === emplacements(t);

/** Remplace `avant`, qui doit être présent une seule fois. */
function remplacer(texte, avant, apres) {
  const fois = [...texte.matchAll(new RegExp(avant, "g"))].length;
  if (fois !== 1) throw new Error(`la base a changé : ${fois} fois ${avant}`);
  return texte.replace(new RegExp(avant), apres);
}

/** Met `app` en français. `pack` est installé ; `ancien` est une version passée du même pack. */
export function mettreEnFrancais(app, pack, ancien) {
  const fiche = join(pack, "package.json");
  const paquet = json(fiche);
  const nom = `${paquet.publisher}.${paquet.name}`.toLowerCase();
  // Le pack suit VS Code de près et refuserait une base plus ancienne.
  paquet.engines.vscode = "^1.100.0";
  writeFileSync(fiche, JSON.stringify(paquet, null, 2));

  const principal = join(pack, "translations/main.i18n.json");
  const recent = json(principal);
  const passe = json(join(ancien, "translations/main.i18n.json")).contents;
  const ajouts = json(join(ici, "textes.json"));
  const cles = json(join(app, "out/nls.keys.json"));
  const textes = json(join(app, "out/nls.messages.json"));
  const liste = cles.flatMap(([module, noms]) => noms.map((n) => [module, n])).map(([m, n], i) => [m, n, textes[i]]);
  // Le même texte est souvent traduit à un autre endroit.
  const connus = new Map();
  for (const [m, n, anglais] of liste) {
    const t = recent.contents[m]?.[n];
    if (convient(anglais, t) && !connus.has(anglais)) connus.set(anglais, t);
  }
  const absents = [];
  for (const [m, n, anglais] of liste) {
    const t = [recent.contents[m]?.[n], ajouts[anglais], passe[m]?.[n], connus.get(anglais)].find((t) => convient(anglais, t));
    if (t) (recent.contents[m] ??= {})[n] = t;
    else {
      if (recent.contents[m]) delete recent.contents[m][n];
      absents.push(`${m} ${n}`);
    }
  }
  const ecrit = JSON.stringify(recent);
  writeFileSync(principal, ecrit);

  const dossier = "translations/extensions";
  for (const f of readdirSync(join(ancien, dossier))) {
    const ici = join(pack, dossier, f);
    if (!existsSync(ici)) continue;
    const neuf = json(ici);
    for (const [partie, valeurs] of Object.entries(json(join(ancien, dossier, f)).contents)) {
      neuf.contents[partie] = { ...valeurs, ...neuf.contents[partie] };
    }
    writeFileSync(ici, JSON.stringify(neuf));
  }

  // La base calcule la même empreinte ; une autre ferait effacer les textes en cours d'usage.
  const empreinte = createHash("md5").update(nom).update(paquet.version).digest("hex");
  const premiere = readFileSync(join(ici, "premiere.mjs"), "utf8").replaceAll("PACK", nom).replace("EMPREINTE", empreinte);
  writeFileSync(join(app, "out/langue-feron.mjs"), premiere);

  const programme = join(app, "out/mainImpl.js");
  let code = readFileSync(programme, "utf8");
  const N = "[\\w$]+";
  // Sans langue choisie, c'est le français.
  code = remplacer(code, `(typeof (${N})\\?\\.locale=="string"\\?\\2\\.locale\\.toLowerCase\\(\\):)void 0`, '$1"fr"');
  code = remplacer(
    code,
    `let (${N})=(await ${N}\\(${N}\\));if\\(!\\1\\)return `,
    'let $1=(await import("./langue-feron.mjs")).completer($2);if(!$1)return ',
  );
  writeFileSync(programme, code);

  // Les textes préparés sont gardés sous ce nom : un autre français, un autre nom.
  const produit = join(app, "product.json");
  const nlsMetadataHash = createHash("sha256").update(ecrit).digest("hex");
  writeFileSync(produit, JSON.stringify({ ...json(produit), nlsMetadataHash }, null, 2));

  const visibles = absents.filter((a) => !/chat|sessions|agent|mcp|copilot|voice|automation/i.test(a));
  console.log(`français : ${liste.length - absents.length} textes sur ${liste.length} ; en anglais hors assistants : ${visibles.length}`);
  if (visibles.length) throw new Error(`à traduire dans langue/textes.json :\n${visibles.join("\n")}`);
}
