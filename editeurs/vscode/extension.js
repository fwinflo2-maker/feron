// Extension Feron pour VS Code. Toute la connaissance du langage est dans
// « feron serveur » et « feron deboguer » ; ce fichier ne fait que relier leurs
// réponses à l'éditeur.
"use strict";
const vscode = require("vscode");
const { existsSync } = require("node:fs");
const path = require("node:path");
const { Serveur } = require("./protocole.js");

const TELECHARGER = "https://sublime-lightseagreen-crow-93.hostingersite.com/telecharger";
const LANGAGE = { language: "feron", scheme: "file" };

let serveur = null;
let erreurs = null;
/** Tenue quand le serveur connaît les fichiers ouverts. */
let pret = Promise.resolve();

const reglage = (nom) => vscode.workspace.getConfiguration("feron").get(nom);

/** Feron IDE livre sa propre commande : elle sert tant que rien d'autre n'est réglé. */
function commandeFeron() {
  const choisie = reglage("commande");
  const livree = path.join(vscode.env.appRoot, "feron", process.platform === "win32" ? "feron.exe" : "feron");
  return choisie === "feron" && existsSync(livree) ? livree : choisie;
}

const concerne = (d) => d.languageId === "feron" && d.uri.scheme === "file";
const place = (p) => ({ line: p.line, character: p.character });
const zone = (r) => new vscode.Range(r.start.line, r.start.character, r.end.line, r.end.character);
// Comme pour les symboles : le protocole compte à partir de 1, VS Code de 0.
const gravite = (g) => (g ?? 1) - 1;
const lieu = (l) => new vscode.Location(vscode.Uri.parse(l.uri), zone(l.range));

function ouvrir(document) {
  if (!serveur || !concerne(document)) return;
  serveur.prevenir("textDocument/didOpen", {
    textDocument: {
      uri: document.uri.toString(),
      languageId: "feron",
      version: document.version,
      text: document.getText(),
    },
  });
}

const demarrer = () => (pret = lancer());

async function lancer() {
  if (!vscode.workspace.isTrusted) return;
  const commande = commandeFeron();
  const nouveau = new Serveur(commande, {
    avis(methode, params) {
      if (methode !== "textDocument/publishDiagnostics" || serveur !== nouveau) return;
      const liste = params.diagnostics.map((d) => {
        const erreur = new vscode.Diagnostic(zone(d.range), d.message, gravite(d.severity));
        erreur.source = d.source;
        erreur.code = d.code;
        return erreur;
      });
      erreurs.set(vscode.Uri.parse(params.uri), liste);
    },
    async fin(raison) {
      if (serveur !== nouveau) return;
      serveur = null;
      erreurs.clear();
      const [obtenir, regler] = ["Télécharger Feron", "Ouvrir les réglages"];
      const choix = await vscode.window.showWarningMessage(
        `Feron : « ${commande} serveur » ne fonctionne pas (${raison}). Les couleurs restent actives. ` +
          "Installez Feron 0.8 ou une version plus récente, puis relancez VS Code.",
        obtenir,
        regler,
      );
      if (choix === obtenir) vscode.env.openExternal(vscode.Uri.parse(TELECHARGER));
      if (choix === regler) vscode.commands.executeCommand("workbench.action.openSettings", "feron.commande");
    },
  });
  serveur = nouveau;
  try {
    await nouveau.demander("initialize", {
      processId: process.pid,
      rootUri: vscode.workspace.workspaceFolders?.[0]?.uri.toString() ?? null,
      capabilities: {},
      initializationOptions: { types: reglage("types") },
    });
  } catch {
    return; // « fin » a déjà prévenu.
  }
  nouveau.prevenir("initialized", {});
  vscode.workspace.textDocuments.forEach(ouvrir);
}

async function arreter() {
  const ancien = serveur;
  serveur = null;
  erreurs?.clear();
  await ancien?.arreter();
}

/** Pose une question au serveur ; une réponse impossible vaut « rien ». */
async function demander(methode, document, position, plus) {
  // Une demande faite pendant le démarrage attend son tour.
  await pret;
  if (!serveur) return null;
  const params = { textDocument: { uri: document.uri.toString() }, ...plus };
  if (position) params.position = place(position);
  return serveur.demander(`textDocument/${methode}`, params);
}

const enModifications = (liste) => (liste ?? []).map((m) => vscode.TextEdit.replace(zone(m.range), m.newText));

function enSymbole(s) {
  // Les numéros du protocole commencent à 1, ceux de VS Code à 0.
  const symbole = new vscode.DocumentSymbol(s.name, s.detail, s.kind - 1, zone(s.range), zone(s.selectionRange));
  symbole.children = s.children.map(enSymbole);
  return symbole;
}

function dansLeTerminal(document, ...arguments_) {
  const dossier = path.dirname(document.uri.fsPath);
  const nom = "Feron";
  // Le programme est lancé directement : aucun nom de fichier n'est relu par
  // un interpréteur de commandes.
  const tache = new vscode.Task(
    { type: "feron" },
    vscode.TaskScope.Workspace,
    arguments_.join(" "),
    nom,
    new vscode.ProcessExecution(commandeFeron(), arguments_, { cwd: dossier }),
  );
  tache.presentationOptions = { clear: true, focus: true };
  return vscode.tasks.executeTask(tache);
}

/** Feron lit les fichiers sur le disque : un renommage a pu en changer
 * plusieurs, même sans onglet ouvert. */
const enregistrer = () =>
  Promise.all(vscode.workspace.textDocuments.filter((d) => d.isDirty && concerne(d)).map((d) => d.save()));

async function executer() {
  const document = vscode.window.activeTextEditor?.document;
  if (!document || !concerne(document) || !vscode.workspace.isTrusted) return;
  await enregistrer();
  await dansLeTerminal(document, path.basename(document.uri.fsPath));
}

async function tester() {
  const document = vscode.window.activeTextEditor?.document;
  const racine =
    (document && vscode.workspace.getWorkspaceFolder(document.uri)) ?? vscode.workspace.workspaceFolders?.[0];
  if (!racine || !vscode.workspace.isTrusted) return;
  await enregistrer();
  await dansLeTerminal({ uri: vscode.Uri.joinPath(racine.uri, "tests") }, "tester");
}

/** Ce que lance F5 sans fichier launch.json. */
const pasAPas = (program) => ({ type: "feron", request: "launch", name: "Déboguer ce programme", program });

const debogueur = {
  async resolveDebugConfiguration(_dossier, demande) {
    await enregistrer();
    if (demande.program) return demande;
    const document = vscode.window.activeTextEditor?.document;
    if (document && concerne(document)) return { ...pasAPas(document.uri.fsPath), noDebug: demande.noDebug };
    vscode.window.showWarningMessage("Feron : ouvrez d'abord le programme à déboguer.");
    return undefined;
  },
  createDebugAdapterDescriptor: () => new vscode.DebugAdapterExecutable(commandeFeron(), ["deboguer"]),
};

async function deboguer() {
  const document = vscode.window.activeTextEditor?.document;
  if (!document || !concerne(document) || !vscode.workspace.isTrusted) return;
  await vscode.debug.startDebugging(vscode.workspace.getWorkspaceFolder(document.uri), pasAPas(document.uri.fsPath));
}

async function activate(contexte) {
  erreurs = vscode.languages.createDiagnosticCollection("feron");
  const { languages: l, workspace: w, commands: c } = vscode;
  contexte.subscriptions.push(
    erreurs,
    w.onDidOpenTextDocument(ouvrir),
    w.onDidChangeTextDocument(({ document }) => {
      if (!serveur || !concerne(document)) return;
      serveur.prevenir("textDocument/didChange", {
        textDocument: { uri: document.uri.toString(), version: document.version },
        contentChanges: [{ text: document.getText() }],
      });
    }),
    w.onDidSaveTextDocument((document) => {
      if (serveur && concerne(document)) {
        serveur.prevenir("textDocument/didSave", { textDocument: { uri: document.uri.toString() } });
      }
    }),
    w.onDidCloseTextDocument((document) => {
      if (serveur && concerne(document)) {
        serveur.prevenir("textDocument/didClose", { textDocument: { uri: document.uri.toString() } });
      }
    }),
    w.onDidChangeConfiguration(async (e) => {
      if (e.affectsConfiguration("feron")) await arreter().then(demarrer);
    }),
    w.onDidGrantWorkspaceTrust(demarrer),
    c.registerCommand("feron.executer", executer),
    c.registerCommand("feron.deboguer", deboguer),
    vscode.debug.registerDebugConfigurationProvider("feron", debogueur),
    vscode.debug.registerDebugAdapterDescriptorFactory("feron", debogueur),
    c.registerCommand("feron.tester", tester),
    c.registerCommand("feron.relancer", () => arreter().then(demarrer)),
    l.registerCompletionItemProvider(
      LANGAGE,
      {
        async provideCompletionItems(document, position) {
          const choix = (await demander("completion", document, position)) ?? [];
          return choix.map((x) => {
            const element = new vscode.CompletionItem(x.label, x.kind - 1);
            element.detail = x.detail;
            element.documentation = x.documentation;
            element.filterText = x.filterText;
            return element;
          });
        },
      },
      ".",
    ),
    l.registerHoverProvider(LANGAGE, {
      async provideHover(document, position) {
        const bulle = await demander("hover", document, position);
        return bulle && new vscode.Hover(new vscode.MarkdownString(bulle.contents.value));
      },
    }),
    l.registerDefinitionProvider(LANGAGE, {
      async provideDefinition(document, position) {
        const trouve = await demander("definition", document, position);
        return trouve && lieu(trouve);
      },
    }),
    l.registerReferenceProvider(LANGAGE, {
      async provideReferences(document, position) {
        return ((await demander("references", document, position)) ?? []).map(lieu);
      },
    }),
    l.registerDocumentSymbolProvider(LANGAGE, {
      async provideDocumentSymbols(document) {
        return ((await demander("documentSymbol", document)) ?? []).map(enSymbole);
      },
    }),
    l.registerDocumentFormattingEditProvider(LANGAGE, {
      async provideDocumentFormattingEdits(document) {
        return enModifications(await demander("formatting", document));
      },
    }),
    l.registerRenameProvider(LANGAGE, {
      async provideRenameEdits(document, position, newName) {
        const reponse = await demander("rename", document, position, { newName });
        if (!reponse) throw new Error("Feron n'a rien pu renommer ici : son serveur ne répond pas.");
        const changement = new vscode.WorkspaceEdit();
        for (const [uri, liste] of Object.entries(reponse.changes)) {
          changement.set(vscode.Uri.parse(uri), enModifications(liste));
        }
        return changement;
      },
    }),
  );
  await demarrer();
}

module.exports = { activate, deactivate: arreter };
