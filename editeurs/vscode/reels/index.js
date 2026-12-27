// Essais lancés par ../essais-reels.mjs, à l'intérieur de VS Code.
"use strict";
const vscode = require("vscode");
const assert = require("node:assert/strict");
const { appendFileSync, existsSync, readFileSync, writeFileSync } = require("node:fs");
const { commands, debug, languages, window, workspace } = vscode;

const pause = (ms) => new Promise((f) => setTimeout(f, ms));
async function attendre(quoi, f, delai = 15_000) {
  for (const fin = Date.now() + delai; Date.now() < fin; await pause(50)) {
    const x = await f();
    if (x) return x;
  }
  throw new Error(`rien après ${delai / 1000} s : ${typeof quoi === "function" ? quoi() : quoi}`);
}
const uri = (nom) => vscode.Uri.joinPath(workspace.workspaceFolders[0].uri, nom);
const ouvrir = async (nom) => (await window.showTextDocument(await workspace.openTextDocument(uri(nom)))).document;
const apres = (d, texte, rang = 0) => {
  let ou = -1;
  for (let i = 0; i <= rang; i++) ou = d.getText().indexOf(texte, ou + 1);
  assert.ok(ou >= 0, `« ${texte} » absent`);
  return d.positionAt(ou);
};
const demander = (nom, d, ...reste) => commands.executeCommand(`vscode.execute${nom}`, d.uri, ...reste);
const remettre = async (d, texte) => {
  const m = new vscode.WorkspaceEdit();
  m.replace(d.uri, new vscode.Range(0, 0, d.lineCount, 0), texte);
  await workspace.applyEdit(m);
};

/** Exécute le programme affiché ; rend son code de sortie. */
async function executer() {
  let ecoute;
  const code = new Promise((f) => (ecoute = vscode.tasks.onDidEndTaskProcess((e) => f(e.exitCode))));
  await commands.executeCommand("feron.executer");
  return Promise.race([code, pause(15_000)]).finally(() => ecoute.dispose());
}

/** Tout ce que le débogueur dit à VS Code. */
const messages = [];
debug.registerDebugAdapterTrackerFactory("feron", {
  createDebugAdapterTracker: () => ({
    onDidSendMessage: (m) => messages.push(m),
    onError: (e) => messages.push({ type: "erreur", e: String(e) }),
  }),
});
const sorties = () => messages.filter((m) => m.event === "output").map((m) => m.body.output).join("");
const journal = () => JSON.stringify(messages.slice(-6)).slice(-1500);
async function arret(avant) {
  const vus = () => messages.filter((m) => m.event === "stopped");
  await attendre(() => `arrêt attendu ; ${journal()}`, () => vus().length > avant);
  const s = debug.activeDebugSession;
  const { stackFrames } = await s.customRequest("stackTrace", { threadId: vus().at(-1).body.threadId ?? 1 });
  return { s, pile: stackFrames, nombre: vus().length, raison: vus().at(-1).body.reason };
}
const variables = async (s, cadre) => {
  const { scopes } = await s.customRequest("scopes", { frameId: cadre.id });
  return Promise.all(
    scopes.map(async (p) => ({ p, v: (await s.customRequest("variables", { variablesReference: p.variablesReference })).variables })),
  );
};
const fini = () => attendre(() => `fin attendue ; ${journal()}`, () => !debug.activeDebugSession);
function preparer(...points) {
  messages.length = 0;
  debug.removeBreakpoints(debug.breakpoints);
  debug.addBreakpoints(
    points.map(([nom, ligne, condition]) => new vscode.SourceBreakpoint(new vscode.Location(uri(nom), new vscode.Position(ligne - 1, 0)), true, condition)),
  );
}

const essais = {
  async "le paquet installé s'active sur un fichier .fe"() {
    const e = vscode.extensions.getExtension("nexus-technologiescorp.feron");
    assert.ok(e, "extension absente");
    const d = await ouvrir("faute.fe");
    assert.equal(d.languageId, "feron");
    await attendre("activation", () => e.isActive);
  },
  async "une erreur se souligne, puis disparaît une fois corrigée"() {
    const d = await ouvrir("faute.fe");
    const [e] = await attendre("erreur", () => {
      const l = languages.getDiagnostics(d.uri);
      return l.length && l;
    });
    assert.match(e.message, /« prx »/);
    assert.equal(d.getText(e.range), "prx");
    assert.equal(e.severity, vscode.DiagnosticSeverity.Error);
    await remettre(d, "prix=3\nafficher(prix)\n");
    await attendre("erreur retirée", () => !languages.getDiagnostics(d.uri).length);
  },
  async "un avertissement n'est pas montré comme une erreur"() {
    const d = await ouvrir("faute.fe");
    await remettre(d, 'x = exact("0.1")\nafficher(x == 0.1)\n');
    const l = await attendre("avertissement", () => {
      const l = languages.getDiagnostics(d.uri);
      return l.length && l;
    });
    assert.deepEqual(l.map((e) => e.severity), [vscode.DiagnosticSeverity.Warning]);
  },
  async "la mise en page s'applique"() {
    const d = await ouvrir("faute.fe");
    await remettre(d, "prix=3\nafficher(prix)\n");
    // L'avertissement de l'essai précédent s'efface quand le serveur a lu ce texte.
    await attendre("texte lu", () => !languages.getDiagnostics(d.uri).length);
    // Sur les Mac de GitHub, une première demande peut se perdre : on la refait.
    await attendre(() => d.getText(), async () => {
      await commands.executeCommand("editor.action.formatDocument");
      await pause(300);
      return d.getText().startsWith("prix = 3\n");
    });
    assert.equal(d.getText(), "prix = 3\nafficher(prix)\n");
    await d.save();
  },
  async "la mise en page garde les fins de ligne Windows"() {
    const d = await ouvrir("principal.fe");
    const avant = d.getText();
    await commands.executeCommand("editor.action.formatDocument");
    await pause(800);
    assert.equal(d.eol, vscode.EndOfLine.CRLF);
    assert.equal(d.getText(), avant);
  },
  async "la complétion propose les noms visibles et les membres d'un module"() {
    const d = await ouvrir("principal.fe");
    const noms = async (p) => (await demander("CompletionItemProvider", d, p)).items.map((i) => i.label.label ?? i.label);
    assert.ok((await noms(apres(d, "total)"))).includes("total"));
    assert.ok((await noms(apres(d, "remise(100"))).includes("remise"));
  },
  async "la complétion connaît la classe d'un objet"() {
    const d = await ouvrir("objets.fe");
    const { items } = await demander("CompletionItemProvider", d, d.positionAt(d.getText().length));
    const noms = items.map((i) => i.label.label ?? i.label);
    for (const nom of ["titre", "décrire"]) assert.ok(noms.includes(nom), `${nom} absent de ${noms.slice(0, 20)}`);
    assert.ok(!noms.includes("minuscules"), "les méthodes d'un texte n'ont rien à faire ici");
  },
  async "un nom accentué se trouve sans accent, au clavier"() {
    const d = await ouvrir("vide.fe");
    await commands.executeCommand("type", { text: "enumer" });
    await commands.executeCommand("editor.action.triggerSuggest");
    await attendre(() => `« énumérer » attendu, « ${d.getText()} » écrit`, async () => {
      await commands.executeCommand("acceptSelectedSuggestion");
      return d.getText().startsWith("énumérer");
    });
    await commands.executeCommand("workbench.action.files.revert");
  },
  async "la bulle, la définition et les emplois traversent les fichiers"() {
    const d = await ouvrir("principal.fe");
    const p = apres(d, "remise(n");
    const [bulle] = await demander("HoverProvider", d, p);
    assert.match(bulle.contents.map((c) => c.value).join(), /remise/);
    const [cible] = await demander("DefinitionProvider", d, p);
    assert.equal((cible.uri ?? cible.targetUri).fsPath, uri("outils.fe").fsPath);
    // Après un émoji, qui compte pour deux colonnes dans l'éditeur.
    const total = await demander("ReferenceProvider", d, apres(d, "total = "));
    assert.deepEqual(total.map((l) => d.getText(l.range)), ["total", "total", "total"]);
  },
  async "le plan du fichier"() {
    const d = await ouvrir("outils.fe");
    const plan = await demander("DocumentSymbolProvider", d);
    assert.equal(plan[0].name, "remise");
    assert.equal(plan[0].kind, vscode.SymbolKind.Function);
  },
  async "un renommage change tous les fichiers du projet"() {
    const d = await ouvrir("principal.fe");
    const m = await commands.executeCommand("vscode.executeDocumentRenameProvider", d.uri, apres(d, "remise(n"), "rabais");
    assert.equal(m.entries().length, 2, "deux fichiers attendus");
    assert.ok(await workspace.applyEdit(m));
    const o = await workspace.openTextDocument(uri("outils.fe"));
    assert.match(o.getText(), /^fonction rabais\(/);
    assert.equal(d.getText().match(/rabais/g).length, 3);
    assert.doesNotMatch(d.getText(), /remise/);
    // Lancé sans rien enregistrer : l'autre fichier n'a même pas d'onglet.
    assert.ok(o.isDirty);
    assert.equal(await executer(), 0);
    for (const f of [o, d]) assert.equal(readFileSync(f.uri.fsPath, "utf8"), f.getText());
    assert.deepEqual(languages.getDiagnostics(d.uri).map((e) => e.message), []);
  },
  async "un renommage impossible donne sa raison"() {
    const d = await ouvrir("principal.fe");
    await assert.rejects(
      commands.executeCommand("vscode.executeDocumentRenameProvider", d.uri, apres(d, "total = "), "si"),
      /ne peut pas être un nom/,
    );
  },
  async "F5 : arrêt, pas à pas, module, variables"() {
    await ouvrir("principal.fe");
    preparer(["principal.fe", 5]);
    await commands.executeCommand("workbench.action.debug.start");
    let a = await arret(0);
    assert.equal(a.pile[0].line, 5, journal());
    await commands.executeCommand("workbench.action.debug.stepInto");
    a = await arret(a.nombre);
    assert.match(a.pile[0].source.path, /outils\.fe$/);
    assert.equal(a.pile.length, 2);
    await commands.executeCommand("workbench.action.debug.stepOver");
    a = await arret(a.nombre);
    const [locales] = await variables(a.s, a.pile[0]);
    assert.deepEqual(locales.v.map((v) => `${v.name}=${v.value}`).sort(), ["prix=10", "réduction=5.0", "taux=0.5"]);
    const { result } = await a.s.customRequest("evaluate", { expression: "prix * 2", frameId: a.pile[0].id, context: "watch" });
    assert.equal(result, "20");
    // La valeur changée dans la liste sert à la suite du calcul.
    const r = await a.s.customRequest("setVariable", {
      variablesReference: locales.p.variablesReference,
      name: "réduction",
      value: "4",
    });
    assert.equal(r.value, "4");
    const p = await a.s.customRequest("evaluate", { expression: "pourquoi réduction", frameId: a.pile[0].id, context: "repl" });
    assert.match(p.result, /débogueur/);
    await commands.executeCommand("workbench.action.debug.stepOut");
    a = await arret(a.nombre);
    assert.match(a.pile[0].source.path, /principal\.fe$/);
    debug.removeBreakpoints(debug.breakpoints);
    await commands.executeCommand("workbench.action.debug.continue");
    await fini();
    assert.match(sorties(), /😀 été 31/);
  },
  async "un point d'arrêt sous condition"() {
    await ouvrir("principal.fe");
    preparer(["principal.fe", 6, "n == 30"]);
    await commands.executeCommand("feron.deboguer");
    const a = await arret(0);
    const { result } = await a.s.customRequest("evaluate", { expression: "n", frameId: a.pile[0].id, context: "hover" });
    assert.equal(result, "30");
    await commands.executeCommand("workbench.action.debug.stop");
    await fini();
  },
  async "arrêt sur une erreur, avec son message"() {
    await ouvrir("erreur.fe");
    preparer();
    await commands.executeCommand("feron.deboguer");
    const a = await arret(0);
    assert.equal(a.raison, "exception");
    assert.equal(a.pile[0].line, 3);
    await commands.executeCommand("workbench.action.debug.continue");
    await fini();
    assert.match(sorties(), /avant/);
  },
  async "la console répond à demander"() {
    await ouvrir("question.fe");
    preparer();
    await commands.executeCommand("feron.deboguer");
    await attendre(() => `question ; ${journal()}`, () => /Nom \?/.test(sorties()));
    await debug.activeDebugSession.customRequest("evaluate", { expression: "Zoé", context: "repl" });
    await fini();
    assert.match(sorties(), /Bonjour Zoé/);
  },
  async "exécuter sans déboguer"() {
    await ouvrir("simple.fe");
    assert.equal(await executer(), 0);
  },
};

/** Un programme arrêté par le débogueur, pour l'image de la fiche. */
async function scene(dossier) {
  await ouvrir("boutique.fe");
  await attendre("activation", () => vscode.extensions.getExtension("nexus-technologiescorp.feron")?.isActive, 30_000);
  preparer(["boutique.fe", 6]);
  await commands.executeCommand("feron.deboguer");
  await arret(0);
  await commands.executeCommand("workbench.view.debug");
  await commands.executeCommand("workbench.action.closeAuxiliaryBar");
  await commands.executeCommand("workbench.debug.action.focusVariablesView");
  await commands.executeCommand("list.focusFirst");
  await commands.executeCommand("list.expand");
  await commands.executeCommand("workbench.debug.action.focusRepl");
  await pause(1000);
  await commands.executeCommand("type", { text: "pourquoi réduction" });
  await commands.executeCommand("repl.action.acceptInput");
  await commands.executeCommand("notifications.clearAll");
  await pause(2500);
  writeFileSync(`${dossier}/pret`, "");
  await attendre("image", () => existsSync(`${dossier}/fini`), 30_000);
  await debug.stopDebugging();
}

exports.run = async () => {
  if (process.env.FERON_SCENE) return scene(process.env.FERON_SCENE);
  let echecs = 0;
  const noter = (t) => appendFileSync(process.env.FERON_BILAN, `${t}\n`);
  noter(`VS Code ${vscode.version}`);
  // Ouvrir un programme réveille l'extension ; les essais commencent après.
  await ouvrir("simple.fe");
  await attendre("activation", () => vscode.extensions.getExtension("nexus-technologiescorp.feron")?.isActive, 30_000);
  const choisis = Object.entries(essais).filter(([nom]) => new RegExp(process.env.ESSAIS ?? "").test(nom));
  for (const [nom, essai] of choisis) {
    try {
      await essai();
      noter(`réussi  ${nom}`);
    } catch (e) {
      echecs++;
      noter(`ÉCHEC   ${nom}\n${e.stack ?? e}`);
      await debug.stopDebugging();
      await pause(500);
    }
  }
  noter(`${choisis.length - echecs} essais réussis, ${echecs} échec(s)`);
  if (echecs) throw new Error(`${echecs} échec(s)`);
};
