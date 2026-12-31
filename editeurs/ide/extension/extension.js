// L'accueil de Feron IDE et ses raccourcis : programme, site Atlas, dessin.
"use strict";
const { execFile, spawn } = require("node:child_process");
const { existsSync, promises: fichiers } = require("node:fs");
const { homedir } = require("node:os");
const { join } = require("node:path");
const vscode = require("vscode");

const DOCS = "https://sublime-lightseagreen-crow-93.hostingersite.com/docs";

/** La commande choisie par la personne, sinon celle livrée avec l'IDE. */
function commande() {
  const choisie = vscode.workspace.getConfiguration("feron").get("commande");
  const livree = join(vscode.env.appRoot, "feron", process.platform === "win32" ? "feron.exe" : "feron");
  return (!choisie || choisie === "feron") && existsSync(livree) ? livree : choisie || "feron";
}

function feron(arguments_, dossier) {
  return new Promise((bien, mal) => {
    const reglages = { cwd: dossier, windowsHide: true, encoding: "utf8" };
    execFile(commande(), arguments_, reglages, (erreur, sortie, erreurs) => {
      if (erreur) mal(new Error(erreurs.trim() || erreur.message));
      else bien(sortie);
    });
  });
}

const dossierOuvert = () => vscode.workspace.workspaceFolders?.[0]?.uri.fsPath;
const existe = (chemin) => fichiers.access(chemin).then(() => true, () => false);

async function creer(titre, exemple, arguments_, premier) {
  const lieu = await vscode.window.showOpenDialog({
    canSelectFolders: true,
    canSelectFiles: false,
    openLabel: "Créer ici",
    title: `${titre} : où le ranger ?`,
  });
  if (!lieu) return;
  const nom = await vscode.window.showInputBox({
    title: titre,
    prompt: "Son nom, qui sera aussi celui de son dossier",
    value: exemple,
    validateInput: (n) => (/^[\p{L}\p{N}][\p{L}\p{N} _-]*$/u.test(n) ? null : "Des lettres, des chiffres, des tirets ou des espaces."),
  });
  if (!nom) return;
  await feron([...arguments_, nom], lieu[0].fsPath);
  const projet = join(lieu[0].fsPath, nom);
  await memoire.update("ouvrir", { projet, premier });
  await vscode.commands.executeCommand("vscode.openFolder", vscode.Uri.file(projet));
}

async function programme() {
  const document = await vscode.workspace.openTextDocument({ language: "feron", content: 'afficher("Bonjour !")\n' });
  await vscode.window.showTextDocument(document);
}

let site = null;
/** Lance l'atelier d'Atlas dans un terminal et montre la page à côté du code. */
async function voirSite() {
  const dossier = dossierOuvert();
  if (!dossier) return;
  if (site && !site.fini) return montrerSite(site.adresse);
  const lance = spawn(commande(), ["atlas", "développer"], { cwd: dossier, windowsHide: true });
  const journal = vscode.window.createOutputChannel("Atlas");
  site = { lance, fini: false, adresse: null, journal };
  const celui = site;
  const lire = (octets) => {
    const texte = octets.toString("utf8");
    journal.append(texte);
    const adresse = /http:\/\/localhost:\d+/.exec(texte)?.[0];
    if (adresse && !celui.adresse) {
      celui.adresse = adresse;
      montrerSite(adresse);
    }
  };
  lance.stdout.on("data", lire);
  lance.stderr.on("data", lire);
  const finir = (cause) => {
    celui.fini = true;
    if (!celui.adresse) vscode.window.showErrorMessage(`Atlas n'a pas démarré. ${cause}`);
    journal.show(true);
  };
  lance.on("error", (e) => finir(e.message));
  lance.on("exit", () => finir("La raison est dans le volet Sortie."));
}

function montrerSite(adresse) {
  if (!adresse) return;
  vscode.commands.executeCommand("simpleBrowser.api.open", vscode.Uri.parse(adresse), { viewColumn: vscode.ViewColumn.Beside }).then(
    undefined,
    () => vscode.env.openExternal(vscode.Uri.parse(adresse)),
  );
}

/** Le dessin d'interfaces s'ouvre dans la fenêtre légère de Feron. */
async function dessiner() {
  const document = vscode.window.activeTextEditor?.document;
  if (document?.languageId !== "feron" || document.isUntitled) {
    vscode.window.showInformationMessage("Enregistrez d'abord un programme .fe, puis dessinez sa fenêtre.");
    return;
  }
  await document.save();
  const lance = spawn(commande(), ["ide", document.fileName], { detached: true, stdio: "ignore", windowsHide: true });
  lance.on("error", (e) => vscode.window.showErrorMessage(`Le dessin ne s'ouvre pas : ${e.message}`));
  lance.unref();
}

const ORIGINES = [
  { label: "Python", description: "pandas, requests…", avant: "" },
  { label: "JavaScript", description: "npm : lodash, dayjs…", avant: "npm:" },
  { label: "PHP", description: "Composer : nesbot/carbon…", avant: "composer:" },
  { label: "Ruby", description: "RubyGems : kramdown…", avant: "gem:" },
  { label: "Java", description: "Maven : groupe:nom:version", avant: "maven:" },
  { label: "C#", description: "NuGet : Newtonsoft.Json…", avant: "nuget:" },
];
async function bibliotheque() {
  const dossier = dossierOuvert();
  if (!dossier) return vscode.window.showInformationMessage("Ouvrez d'abord le dossier de votre projet.");
  const origine = await vscode.window.showQuickPick(ORIGINES, { title: "De quel langage vient la bibliothèque ?" });
  const nom = origine && (await vscode.window.showInputBox({ title: `Bibliothèque ${origine.label}`, prompt: origine.description }));
  if (!nom) return;
  const execution = new vscode.ProcessExecution(commande(), ["installer", origine.avant + nom.trim()], { cwd: dossier });
  const tache = new vscode.Task({ type: "feron" }, vscode.TaskScope.Workspace, `Installer ${nom.trim()}`, "Feron", execution);
  await vscode.tasks.executeTask(tache);
}

async function claude() {
  const identifiant = "anthropic.claude-code";
  if (!vscode.extensions.getExtension(identifiant)) {
    const oui = "Installer";
    const choix = await vscode.window.showInformationMessage(
      "Installer l'extension Claude Code d'Anthropic depuis Open VSX ? Elle demande un compte Claude.",
      { modal: true },
      oui,
    );
    if (choix !== oui) return;
    await vscode.commands.executeCommand("workbench.extensions.installExtension", identifiant);
  }
  await vscode.commands.executeCommand("claude-vscode.editor.open").then(undefined, () => {});
}

/** `argv.json` retient la langue de l'interface. */
async function francais() {
  const reglage = join(homedir(), ".feron-ide", "argv.json");
  const ecrit = await fichiers.readFile(reglage, "utf8").catch(() => "{\n}\n");
  const sans = ecrit.replace(/^\s*"locale"\s*:.*\n/m, "");
  await fichiers.mkdir(join(homedir(), ".feron-ide"), { recursive: true });
  await fichiers.writeFile(reglage, sans.replace("{", '{\n\t"locale": "fr",').replace(/,(\s*})/, "$1"));
  const oui = "Redémarrer";
  const choix = await vscode.window.showInformationMessage("L'interface sera en français au prochain démarrage.", oui);
  if (choix === oui) await vscode.commands.executeCommand("workbench.action.quit");
}

// --- L'accueil ---

let page = null;
function accueil(contexte) {
  if (page) return page.reveal();
  page = vscode.window.createWebviewPanel("feronIde.accueil", "Accueil", vscode.ViewColumn.One, { enableScripts: true });
  page.iconPath = vscode.Uri.joinPath(contexte.extensionUri, "icone.png");
  page.onDidDispose(() => (page = null));
  // La page d'accueil de la base s'ouvre avant que nos réglages ne soient lus.
  const autres = vscode.window.tabGroups.all.flatMap((g) => g.tabs).filter((t) => ["Welcome", "Bienvenue"].includes(t.label));
  vscode.window.tabGroups.close(autres).then(undefined, () => {});
  const permises = new Set(["programme", "projet", "site", "bibliotheque", "claude"].map((n) => `feronIde.${n}`));
  for (const c of ["workbench.action.files.openFolder", "workbench.view.extensions", "workbench.action.openRecent"]) permises.add(c);
  page.webview.onDidReceiveMessage((m) => {
    if (permises.has(m.commande)) vscode.commands.executeCommand(m.commande);
    else if (m.docs) vscode.env.openExternal(vscode.Uri.parse(DOCS));
  });
  const jeton = [...crypto.getRandomValues(new Uint8Array(16))].map((o) => o.toString(16)).join("");
  page.webview.html = `<!doctype html><html lang="fr"><head><meta charset="utf-8">
<meta http-equiv="Content-Security-Policy" content="default-src 'none'; style-src 'nonce-${jeton}'; script-src 'nonce-${jeton}'">
<style nonce="${jeton}">
body { padding: clamp(1.5rem, 6vw, 5rem); color: var(--vscode-foreground); font: 15px/1.6 var(--vscode-font-family); }
main { max-width: 56rem; margin: 0 auto; }
h1 { margin: 0 0 .5rem; font-size: clamp(2rem, 5vw, 3.2rem); line-height: 1.1; letter-spacing: -.02em; font-weight: 700; }
p { margin: 0 0 2rem; color: var(--vscode-descriptionForeground); }
ul { display: grid; grid-template-columns: repeat(auto-fit, minmax(15rem, 1fr)); gap: 1px; margin: 0; padding: 0; list-style: none; border-block: 1px solid var(--vscode-widget-border, #8884); }
li { display: grid; }
button { display: block; align-content: start; min-height: 6rem; padding: 1.1rem .75rem 1.1rem 0; border: 0; background: none; color: inherit; font: inherit; text-align: left; cursor: pointer; }
button strong { display: block; font-size: 1.05rem; }
button span { color: var(--vscode-descriptionForeground); }
button:hover { background: var(--vscode-list-hoverBackground); }
button:focus-visible { outline: 2px solid var(--vscode-focusBorder); outline-offset: -2px; }
</style></head><body><main>
<h1>Qu'allez-vous créer&nbsp;?</h1><p>Écrivez en français, voyez le résultat à côté.</p>
<ul>${[
    ["feronIde.programme", "Un programme", "Une page vide, prête à s'exécuter."],
    ["feronIde.projet", "Un projet", "Un dossier, ses essais, ses bibliothèques."],
    ["feronIde.site", "Un site avec Atlas", "La page suit votre code pendant que vous l'écrivez."],
    ["workbench.action.files.openFolder", "Ouvrir un dossier", "Reprendre un travail commencé."],
    ["workbench.view.extensions", "Ajouter des extensions", "Thèmes, langages et outils d'Open VSX."],
    ["feronIde.claude", "Travailler avec Claude Code", "Une conversation à côté de vos fichiers."],
  ]
    .map(([c, t, d]) => `<li><button data-commande="${c}"><strong>${t}</strong><span>${d}</span></button></li>`)
    .join("")}</ul></main>
<script nonce="${jeton}">
const hote = acquireVsCodeApi();
for (const b of document.querySelectorAll("button")) b.onclick = () => hote.postMessage({ commande: b.dataset.commande });
</script></body></html>`;
}

let memoire;
async function activate(contexte) {
  memoire = contexte.globalState;
  const avec = (faire) => (...a) =>
    Promise.resolve(faire(...a)).catch((e) => vscode.window.showErrorMessage(`Feron IDE : ${e.message}`));
  const commandes = {
    accueil: () => accueil(contexte),
    programme,
    projet: () => creer("Nouveau projet", "mon-projet", ["nouveau"], "principal.fe"),
    site: () => creer("Nouveau site Atlas", "mon-site", ["atlas", "nouveau"], "pages/page.fe"),
    voirSite,
    dessiner,
    bibliotheque,
    claude,
    francais,
  };
  for (const [nom, faire] of Object.entries(commandes)) {
    contexte.subscriptions.push(vscode.commands.registerCommand(`feronIde.${nom}`, avec(faire)));
  }
  contexte.subscriptions.push({ dispose: () => site && !site.fini && site.lance.kill() });

  const dossier = dossierOuvert();
  const atlas = Boolean(dossier && (await existe(join(dossier, "pages"))));
  vscode.commands.executeCommand("setContext", "feronIde.atlas", atlas);
  if (atlas) {
    const barre = vscode.window.createStatusBarItem(vscode.StatusBarAlignment.Left, 50);
    barre.text = "$(browser) Voir le site";
    barre.command = "feronIde.voirSite";
    barre.show();
    contexte.subscriptions.push(barre);
  }
  // Un projet neuf s'ouvre sur son premier fichier.
  const attendu = memoire.get("ouvrir");
  if (attendu && attendu.projet === dossier) {
    await memoire.update("ouvrir", undefined);
    const premier = join(dossier, attendu.premier);
    if (await existe(premier)) await vscode.window.showTextDocument(vscode.Uri.file(premier));
  } else if (!dossier && !vscode.window.activeTextEditor) {
    accueil(contexte);
  }
  if (!vscode.env.language.startsWith("fr") && !memoire.get("langue")) {
    await memoire.update("langue", true);
    const oui = "Passer en français";
    vscode.window.showInformationMessage("Feron IDE parle français.", oui).then((c) => c === oui && avec(francais)());
  }
}

module.exports = { activate, deactivate() {} };
