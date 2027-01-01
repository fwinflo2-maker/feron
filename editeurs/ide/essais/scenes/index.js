// Joué à l'intérieur de Feron IDE par ../essayer.mjs.
"use strict";
const assert = require("node:assert/strict");
const { appendFileSync, existsSync, writeFileSync } = require("node:fs");
const { join } = require("node:path");
const vscode = require("vscode");
const { commands, extensions, languages, window, workspace } = vscode;

const pause = (ms) => new Promise((f) => setTimeout(f, ms));
async function attendre(quoi, f, delai = 30_000) {
  for (const fin = Date.now() + delai; Date.now() < fin; await pause(100)) {
    const x = await f();
    if (x) return x;
  }
  throw new Error(`rien après ${delai / 1000} s : ${quoi}`);
}
async function photo(nom) {
  const demande = join(process.env.FERON_BASE, "photo");
  writeFileSync(demande, nom);
  await attendre(`image ${nom}`, () => !existsSync(demande));
}

const SCENES = {
  accueil: {
    "l'IDE porte le nom de Feron": () => assert.equal(vscode.env.appName, "Feron IDE"),
    "la première ouverture est en français": () => assert.equal(vscode.env.language, "fr"),
    "les couleurs de Feron sont en place": () =>
      assert.equal(workspace.getConfiguration("workbench").get("colorTheme"), "Feron nuit"),
    "l'extension du langage est livrée avec": () => assert.ok(extensions.getExtension("nexus-technologiescorp.feron")),
    "l'accueil s'ouvre": async () => {
      await attendre("onglet d'accueil", () => window.tabGroups.all.some((g) => g.tabs.some((t) => t.label === "Accueil")));
      await photo("accueil");
    },
    "le magasin s'ouvre": async () => {
      await commands.executeCommand("workbench.extensions.search", "theme");
      await pause(6000);
      await photo("magasin");
    },
  },
  programme: {
    "l'interface est en français": () => assert.equal(vscode.env.language, "fr"),
    "le programme est compris, sans rien régler": async () => {
      const uri = vscode.Uri.joinPath(workspace.workspaceFolders[0].uri, "boutique.fe");
      const document = await workspace.openTextDocument(uri);
      await window.showTextDocument(document);
      assert.equal(document.languageId, "feron");
      const plan = await attendre("plan du programme", async () => {
        const s = await commands.executeCommand("vscode.executeDocumentSymbolProvider", uri);
        return s?.length ? s : null;
      });
      assert.ok(plan.some((s) => s.name.startsWith("prix_final")));
      assert.deepEqual(languages.getDiagnostics(uri), []);
    },
    "il s'exécute avec le Feron livré": async () => {
      let ecoute;
      const code = new Promise((f) => (ecoute = vscode.tasks.onDidEndTaskProcess((e) => f(e.exitCode))));
      await commands.executeCommand("feron.executer");
      assert.equal(await Promise.race([code, pause(60_000)]), 0);
      ecoute.dispose();
      await photo("programme");
    },
  },
};

exports.run = async () => {
  let echecs = 0;
  for (const [nom, faire] of Object.entries(SCENES[process.env.FERON_SCENE])) {
    let mot = "réussi";
    let raison = "";
    try {
      await faire();
    } catch (e) {
      mot = "ÉCHEC ";
      raison = `\n        ${e.message}`;
      echecs++;
    }
    appendFileSync(process.env.FERON_BILAN, `${mot}  ${nom}${raison}\n`);
  }
  if (echecs) throw new Error(`${echecs} échec(s)`);
};
