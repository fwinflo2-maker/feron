// Exécute tous les programmes montrés sur le site et compare leurs réponses à
// celles qui ont été relues. Trois familles :
//
//  1. les programmes à exécuter dans la page (<Essai>, exemples, visite) :
//     la réponse est comparée à contenu/exemples-attendus.json ;
//  2. les fautes expliquées (<Fautes>) : le message écrit dans la page doit être
//     mot pour mot celui de l'interpréteur ;
//  3. avec --feron et --python, les mêmes programmes dans l'exécutable, puis les
//     exemples qui importent des bibliothèques Python et leurs équivalents .py.
//
//     node scripts/verifier-exemples.mjs [--ecrire]
//          [--feron CHEMIN_DE_FERON] [--python CHEMIN_DE_PYTHON]
//
// --ecrire remplace les réponses attendues : relisez la différence avant de
// l'enregistrer.
import { execFile } from "node:child_process";
import { existsSync, mkdtempSync, readFileSync, readdirSync, rmSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { join, relative } from "node:path";
import { fileURLToPath } from "node:url";
import { Worker, isMainThread, parentPort } from "node:worker_threads";

const SITE = fileURLToPath(new URL("..", import.meta.url));
const MODULE = join(SITE, "public/feron.wasm");

// Un ouvrier exécute les programmes qu'on lui donne, un par un. Certains
// tournent exprès sans fin, jusqu'à la limite : plusieurs ouvriers font gagner
// le temps que le plus lent ferait perdre à tous.
if (!isMainThread) {
  const compile = new WebAssembly.Module(readFileSync(MODULE));
  parentPort.on("message", (code) => {
    const { exports: feron } = new WebAssembly.Instance(compile);
    // Une date fixe : les programmes qui lisent l'heure donnent toujours la même réponse.
    feron.regler_heure?.(Date.UTC(2026, 11, 22, 9, 30), 60);
    feron.vider();
    for (const octet of new TextEncoder().encode(code)) feron.ecrire(octet);
    const json = new Uint8Array(feron.executer());
    for (let i = 0; i < json.length; i++) json[i] = feron.lire(i);
    const { sortie, valeur, erreur } = JSON.parse(new TextDecoder().decode(json));
    parentPort.postMessage({ sortie, valeur, erreur: erreur?.rendu });
  });
  await new Promise(() => {});
}

const { default: ts } = await import("typescript");
const ATTENDUS = join(SITE, "contenu/exemples-attendus.json");
const option = (nom) => {
  const i = process.argv.indexOf(nom);
  return i < 0 ? undefined : process.argv[i + 1];
};
const ecrire = process.argv.includes("--ecrire");
const problemes = [];
const signaler = (ou, quoi) => problemes.push(`${ou}\n  ${quoi.replaceAll("\n", "\n  ")}`);

// --- Trouver les programmes dans les pages -----------------------------------

const pages = readdirSync(join(SITE, "app"), { recursive: true })
  .filter((f) => f.endsWith(".tsx"))
  .map((f) => join(SITE, "app", f));

/** Texte d'une chaîne écrite telle quelle, ou `undefined` si elle est calculée. */
function chaine(n) {
  if (!n) return undefined;
  if (ts.isStringLiteralLike(n)) return n.text;
  if (ts.isJsxExpression(n)) return chaine(n.expression);
  // Les programmes partagés avec l'accueil : apercu.pourquoi.code
  const partage = n.getText().match(/^apercu\.(\w+)\.code$/);
  if (partage) return APERCU[partage[1]].code;
  return undefined;
}

const APERCU = JSON.parse(readFileSync(join(SITE, "contenu/apercu.json"), "utf8"));
const essais = [];
const fautes = [];
const python = [];
for (const fichier of pages) {
  const page = relative(join(SITE, "app"), fichier).replaceAll("\\", "/");
  const arbre = ts.createSourceFile(fichier, readFileSync(fichier, "utf8"), ts.ScriptTarget.Latest, true, ts.ScriptKind.TSX);
  let rang = 0;
  (function visiter(n) {
    if (ts.isJsxElement(n)) {
      const balise = n.openingElement.tagName.getText();
      const attribut = (nom) =>
        n.openingElement.attributes.properties.find((p) => p.name?.getText() === nom)?.initializer?.text;
      if (balise === "Essai" || (balise === "Code" && attribut("langue") === "python")) {
        const code = n.children.map(chaine).find((c) => c !== undefined);
        if (code === undefined) {
          if (page !== "exemples/page.tsx" && page !== "docs/mesures/page.tsx")
            signaler(page, `un <${balise}> n'est pas écrit en toutes lettres : il échappe au contrôle`);
        } else if (balise === "Essai") essais.push({ nom: `${page} n° ${++rang}`, code });
        else python.push({ nom: `${page}, Python`, code });
      }
    }
    if (ts.isObjectLiteralExpression(n)) {
      const champ = (nom) => chaine(n.properties.find((p) => p.name?.getText() === nom)?.initializer);
      const [code, message] = [champ("code"), champ("message")];
      if (code !== undefined && message !== undefined) fautes.push({ nom: `${page}, « ${champ("titre")} »`, code, message });
    }
    ts.forEachChild(n, visiter);
  })(arbre);
}
const { EXEMPLES } = await import("../lib/exemples.ts");
const { LECONS } = await import("../lib/visite.ts");
for (const g of EXEMPLES) for (const e of g.exemples) essais.push({ nom: `exemples#${e.id}`, code: e.code });
for (const l of LECONS) essais.push({ nom: `visite/${l.id}`, code: l.code });

// --- Dans le navigateur : le module du site ----------------------------------

const LARGEUR = 3;
/** Réponses des programmes, dans leur ordre. */
async function executerTous(codes) {
  const reponses = new Array(codes.length);
  let suivant = 0;
  await Promise.all(
    Array.from({ length: LARGEUR }, async () => {
      const ouvrier = new Worker(new URL(import.meta.url));
      while (suivant < codes.length) {
        const rang = suivant++;
        reponses[rang] = await new Promise((finir, echouer) => {
          ouvrier.once("message", finir);
          ouvrier.once("error", echouer);
          ouvrier.postMessage(codes[rang]);
        });
        ouvrier.removeAllListeners("error");
      }
      await ouvrier.terminate();
    }),
  );
  return reponses;
}
const reponses = await executerTous([...essais, ...fautes].map((x) => x.code));

const attendus = existsSync(ATTENDUS) ? JSON.parse(readFileSync(ATTENDUS, "utf8")) : {};
const obtenus = {};
for (const [i, { nom, code }] of essais.entries()) {
  const reponse = JSON.parse(JSON.stringify(reponses[i]));
  obtenus[nom] = { code, ...reponse };
  if (!ecrire && JSON.stringify(attendus[nom]) !== JSON.stringify(obtenus[nom]))
    signaler(nom, `réponse différente de celle qui a été relue\nobtenu  ${JSON.stringify(reponse)}\nattendu ${JSON.stringify(attendus[nom])}`);
}
if (ecrire) writeFileSync(ATTENDUS, JSON.stringify(obtenus, null, 2) + "\n");

// Le nom du fichier change d'un endroit à l'autre ; le reste doit être identique.
const sansNom = (t) => t.replace(/(--> |dans )[^\s,]+\.fe(ron)?(?![a-z])/g, "$1programme.fe").trimEnd();
for (const [i, { nom, message }] of fautes.entries()) {
  const { sortie, erreur } = reponses[essais.length + i];
  if (!erreur) signaler(nom, "la page annonce une erreur, le programme n'en donne pas");
  // La page peut aussi montrer ce que le programme a affiché avant l'erreur.
  else if (![erreur, sortie + erreur].map(sansNom).includes(sansNom(message))) signaler(nom, `message différent\nobtenu\n${erreur}\nécrit dans la page\n${message}`);
}
console.log(`${essais.length} programmes et ${fautes.length} fautes contrôlés dans le module du site`);

// --- Sur l'ordinateur : l'exécutable et le vrai Python -------------------------

const lancer = (commande, dossier, env = {}) =>
  new Promise((finir) =>
    execFile(
      commande[0],
      commande.slice(1),
      { cwd: dossier, env: { ...process.env, PYTHONUTF8: "1", PYTHONDONTWRITEBYTECODE: "1", ...env }, timeout: 120_000 },
      (echec, sortie, erreurs) => finir({ code: echec ? (echec.code ?? 1) : 0, sortie: sortie.replaceAll("\r\n", "\n"), erreurs }),
    ).stdin.end(),
  );

/** Traite la liste avec quelques programmes à la fois, sans charger l'ordinateur. */
async function parMorceaux(liste, travail, largeur = 3) {
  const reste = [...liste];
  await Promise.all(Array.from({ length: largeur }, async () => { while (reste.length) await travail(reste.shift()); }));
}

const [feron, py] = [option("--feron"), option("--python")];
const racine = mkdtempSync(join(tmpdir(), "feron-exemples-"));
let numero = 0;
if (feron) {
  await parMorceaux(essais, async ({ nom, code }) => {
    const { sortie: attendue, erreur } = obtenus[nom];
    // Seul le navigateur arrête une boucle sans fin ; sur l'ordinateur, elle tourne.
    if (erreur?.includes("il dure trop longtemps")) return;
    const fichier = `essai-${++numero}.feron`;
    writeFileSync(join(racine, fichier), code);
    const { sortie, erreurs } = await lancer([feron, fichier], racine);
    // L'heure et le hasard changent d'une exécution à l'autre.
    if (/importer (dates|hasard)|depuis (dates|hasard)/.test(code)) return;
    if (sortie !== attendue) signaler(nom, `l'exécutable et le navigateur diffèrent\nexécutable ${JSON.stringify(sortie)} ${erreurs}\nnavigateur ${JSON.stringify(attendue)}`);
    if (Boolean(erreurs.trim()) !== Boolean(erreur) && !/quitter\(/.test(code)) signaler(nom, `erreur d'un seul côté\n${erreurs || erreur}`);
  });
  console.log(`${essais.length} programmes comparés avec ${feron}`);
}
if (py) {
  await parMorceaux(python, async ({ nom, code }) => {
    const { code: fin, erreurs } = await lancer([py, "-c", code], racine);
    if (fin) signaler(nom, `Python refuse ce programme\n${erreurs}`);
  });
  console.log(`${python.length} programmes Python contrôlés`);
}
if (feron && py) {
  const { EXEMPLES: avecPython } = await import("../app/docs/_exemples-python.ts");
  const chaines = Object.entries(avecPython).filter(([, e]) => e.resultat);
  await parMorceaux(chaines, async ([nom, e]) => {
    const dossier = mkdtempSync(join(racine, "p-"));
    const suite = [];
    // Chaque programme garde son nom : le suivant peut l'importer.
    for (let [cle, x] = [nom, e]; x; [cle, x] = [x.apres, avecPython[x.apres]]) suite.unshift([cle, x.code]);
    let r;
    for (const [i, [cle, code]] of suite.entries()) {
      writeFileSync(join(dossier, `${cle}.feron`), code);
      // Un module que le suivant importe n'a pas à tourner seul : un site web ne s'arrêterait pas.
      if (suite[i + 1]?.[1].includes(`depuis ${cle} importer`)) continue;
      r = await lancer([feron, `${cle}.feron`], dossier, { FERON_PYTHON: py, MPLBACKEND: "Agg" });
    }
    if (sansNom(r.sortie + r.erreurs).trim() !== sansNom(e.resultat).trim())
      signaler(`_exemples-python#${nom}`, `obtenu\n${r.sortie}${r.erreurs}\nécrit dans la page\n${e.resultat}`);
  }, 2);
  console.log(`${chaines.length} exemples avec bibliothèques exécutés, ${Object.keys(avecPython).length - chaines.length} sans résultat affiché`);
}

try {
  rmSync(racine, { recursive: true, force: true, maxRetries: 5, retryDelay: 200 });
} catch {
  console.error(`Dossier temporaire encore occupé, à supprimer : ${racine}`);
}

if (problemes.length) {
  console.error(`\n${problemes.length} problème(s)\n\n${problemes.join("\n\n")}`);
  process.exit(1);
}
console.log(ecrire ? "Réponses écrites : relisez la différence." : "Tout est conforme.");
