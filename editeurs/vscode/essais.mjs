// Tests de l'extension : la grammaire des couleurs, le paquet, et l'extension
// entière contre le vrai serveur, avec un éditeur factice.
//
//   node --test essais.mjs            (la commande « feron » du PATH)
//   FERON=chemin/feron node --test essais.mjs
import assert from "node:assert/strict";
import { execFileSync } from "node:child_process";
import { mkdtempSync, readFileSync, readdirSync, rmSync, writeFileSync } from "node:fs";
import Module, { createRequire } from "node:module";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { test } from "node:test";
import { fileURLToPath, pathToFileURL } from "node:url";

const ici = fileURLToPath(new URL("./", import.meta.url));
const json = (nom) => JSON.parse(readFileSync(join(ici, nom), "utf8"));
const feron = process.env.FERON ?? "feron";

// Lecteur de grammaire réduit à ce que la nôtre emploie. Les expressions
// d'Oniguruma qu'elle contient se lisent aussi en JavaScript, avec « u ».
const grammaire = json("syntaxes/feron.tmLanguage.json");
const motif = (m) => new RegExp(m.replaceAll("\\\"", '"').replace(/\\'/g, "'"), "dgu");
function regles(liste) {
  return liste.flatMap((r) =>
    r.include ? regles([grammaire.repository[r.include.slice(1)]]) : r.match || r.begin ? [r] : regles(r.patterns),
  );
}
function colorer(source) {
  const jetons = [];
  const pile = [{ regles: regles(grammaire.patterns), noms: [] }];
  source.split("\n").forEach((ligne) => {
    let ou = 0;
    const noter = (fin, noms) => {
      if (fin > ou) jetons.push([ligne.slice(ou, fin), noms.join(" ")]);
      ou = Math.max(ou, fin);
    };
    for (let tours = 0; ; tours++) {
      assert.ok(tours < 10_000, `grammaire sans fin sur : ${ligne}`);
      const haut = pile.at(-1);
      let mieux = null;
      const candidats = haut.fin ? [{ fin: true, motif: haut.fin }] : [];
      for (const r of haut.regles) candidats.push({ r, motif: r.lu ??= motif(r.match ?? r.begin) });
      for (const c of candidats) {
        c.motif.lastIndex = ou;
        const m = c.motif.exec(ligne);
        if (m && (!mieux || m.index < mieux.m.index)) mieux = { ...c, m };
      }
      if (!mieux) break;
      const { m, r } = mieux;
      noter(m.index, haut.noms);
      const fin = m.index + m[0].length;
      if (mieux.fin) {
        noter(fin, haut.noms);
        pile.pop();
      } else if (r.begin) {
        const noms = [...haut.noms, r.name];
        noter(fin, noms);
        pile.push({ regles: regles(r.patterns), noms, fin: motif(r.end) });
      } else {
        for (const [rang, { name }] of Object.entries(r.captures ?? {})) {
          if (!m.indices[rang]) continue;
          noter(m.indices[rang][0], haut.noms);
          noter(m.indices[rang][1], [...haut.noms, name]);
        }
        noter(fin, r.name ? [...haut.noms, r.name] : haut.noms);
        if (!m[0]) break;
      }
    }
    noter(ligne.length, pile.at(-1).noms);
  });
  assert.equal(pile.length, 1, "un texte ou une valeur n'est pas refermé");
  return jetons;
}
const couleur = (source, mot) => colorer(source).find(([t]) => t.trim() === mot)?.[1];

// Modèle objet et vocabulaire récent.
for (const [source, mot, attendu] of [
  ["classe abstraite Forme:", "abstraite", "storage.modifier.feron"],
  ["classe Livre hérite de Document et respecte Empruntable:", "Livre", "entity.name.type.class.feron"],
  ["classe Livre hérite de Document et respecte Empruntable:", "et respecte", "storage.modifier.feron"],
  ["interface Empruntable:", "interface", "storage.type.class.feron"],
  ["fiche Client:", "fiche", "storage.type.class.feron"],
  ["énumération Statut:", "énumération", "storage.type.class.feron"],
  ["énumération Statut:", "Statut", "entity.name.type.class.feron"],
  ["selon statut:", "selon", "keyword.control.feron"],
  ["    cas 1, 2:", "cas", "keyword.control.feron"],
  ["    cas un Cercle:", "cas un", "keyword.control.feron"],
  ["y = x à défaut 0", "à défaut", "keyword.operator.logical.feron"],
  ["fiche Client:", "Client", "entity.name.type.class.feron"],
  ["    attribut privé solde: décimal = 0", "privé", "storage.modifier.feron"],
  ["    attribut privé solde: décimal = 0", "solde", "variable.other.property.feron"],
  ["    fonction privée finale f(soi):", "f", "entity.name.function.feron"],
  ["    propriété modifiée âge(soi, valeur):", "âge", "entity.name.function.feron"],
  ["    constructeur(soi, x):", "constructeur", "storage.type.function.feron"],
  ["    renvoyer x", "renvoyer", "keyword.control.feron"],
  ["rattraper ErreurType comme e:", "rattraper", "keyword.control.feron"],
  ["pour chaque x dans y:", "pour chaque", "keyword.control.feron"],
  ["si x pas dans y:", "pas dans", "keyword.operator.logical.feron"],
  ["si x est un Livre:", "est un", "keyword.operator.logical.feron"],
]) assert.equal(couleur(source, mot), attendu, `${mot} dans : ${source}`);
// Ces mots restent des noms ordinaires.
for (const source of ["renvoyer = 1", "attribut = 2", "est = 3", "fiche = 4", "constructeur(1)", "selon = 5", "cas = 6", "selon(1)"])
  assert.ok(!/keyword.control|storage/.test(couleur(source, source.split(/[ (]/)[0]) ?? ""), source);

test("couleurs", () => {
  assert.match(couleur("fonction été(x):", "été"), /entity.name.function/);
  assert.match(couleur("sinon si x:", "sinon si"), /keyword.control/);
  assert.match(couleur("tout ou rien:", "tout ou rien"), /keyword.control/);
  assert.match(couleur("exige n > 0", "exige"), /keyword.control/);
  assert.match(couleur('f"total {prix * 2:.2f} {{x}}"', "prix ") ?? couleur('f"total {prix}"', "prix"), /interpolation/);
  assert.match(couleur("x = 1_000.5e-3", "1_000.5e-3"), /numeric/);
  // Un mot souple reste un nom ordinaire, et « ré » ne contient pas de mot-clé.
  assert.doesNotMatch(couleur("classe = 2", "classe =") ?? "", /class/);
  for (const mot of ["n'est pas", "n’est pas"]) assert.match(couleur(`si a ${mot} b:`, mot), /^keyword/);
  assert.match(couleur("si a n'est pas un Livre:", "n'est pas un"), /^keyword/);
  assert.doesNotMatch(couleur("a = n + 1", "n") ?? "", /keyword/);
  assert.equal(colorer("siècle").find(([, n]) => n.includes("keyword")), undefined);
  assert.equal(colorer("objet.type").find(([t, n]) => t === "type" && n.includes("support")), undefined);
});

test("tous les programmes du dépôt se colorent, textes refermés", () => {
  const racine = join(ici, "..", "..");
  let vus = 0;
  for (const dossier of ["feron/exemples", "feron/src/fournis", "applications"]) {
    for (const nom of readdirSync(join(racine, dossier), { recursive: true })) {
      if (!nom.endsWith(".fe")) continue;
      const source = readFileSync(join(racine, dossier, nom), "utf8").replaceAll("\r\n", "\n");
      const jetons = colorer(source);
      assert.equal(jetons.map(([t]) => t).join(""), source.replaceAll("\n", ""), nom);
      vus++;
    }
  }
  assert.ok(vus > 20);
});

/** Ce que chaque couleur du site doit trouver dans la grammaire. */
const FAMILLES = {
  "c-com": /^comment/,
  "c-txt": /^string/,
  "c-num": /constant\.numeric/,
  "c-mot": /keyword|storage|constant\.language/,
  "c-fon": /support\.function|name\.function\.call|variable\.language/,
};

test("les exemples du site ont les mêmes familles de couleurs que sur le site", async () => {
  const { morceaux } = await import("../../site/lib/couleurs.ts");
  const exemples = JSON.parse(readFileSync(join(ici, "../../site/contenu/exemples-attendus.json"), "utf8"));
  const ecarts = [];
  for (const [nom, { code }] of Object.entries(exemples)) {
    // Les noms de la grammaire, caractère par caractère.
    const suite = colorer(code).flatMap(([t, n]) => new Array(t.length).fill(n));
    const noms = code.split("").map((c) => (c === "\n" ? null : suite.shift()));
    const site = new Array(code.length).fill("");
    for (const { ou, texte, classe } of morceaux(code, "feron")) site.fill(classe, ou, ou + texte.length);
    for (let i = 0; i < code.length; i++) {
      if (noms[i] === null || /\s/.test(code[i])) continue;
      const juste = site[i] ? FAMILLES[site[i]].test(noms[i]) : !/^(comment|string)|numeric/.test(noms[i]);
      if (juste) continue;
      const ligne = code.slice(0, i).split("\n").length;
      ecarts.push(`${nom}, ligne ${ligne} : ${code.split("\n")[ligne - 1].trim()}\n    « ${code[i]} » ${site[i] || "sans couleur"} / ${noms[i] || "sans couleur"}`);
      while (i + 1 < code.length && code[i + 1] !== "\n") i++;
    }
  }
  assert.ok(Object.keys(exemples).length > 200);
  assert.deepEqual(ecarts, []);
});

test("le paquet est une archive lisible et reproductible", () => {
  const { name, version } = json("package.json");
  const fichier = join(ici, `${name}-${version}.vsix`);
  const construire = () => {
    execFileSync(process.execPath, [join(ici, "construire.mjs")]);
    return readFileSync(fichier);
  };
  const premier = construire();
  assert.deepEqual(construire(), premier);
  const noms = premier.toString("latin1");
  for (const nom of ["extension/package.json", "extension/extension.js", "extension/README.md", "extension/icone.png", "extension.vsixmanifest"]) {
    assert.ok(noms.includes(nom), nom);
  }
});

/** Ce qu'il faut de VS Code pour que l'extension vive. */
function editeurFactice(document) {
  const ecoute = {};
  const fournisseurs = {};
  const erreurs = new Map();
  const attentes = [];
  const signal = (nom) => (f) => ((ecoute[nom] = f), { dispose() {} });
  const range = (nom) => (_, f) => ((fournisseurs[nom] = f), { dispose() {} });
  class Simple {
    constructor(...valeurs) {
      this.valeurs = valeurs;
    }
  }
  const vscode = {
    env: { appRoot: tmpdir() },
    Range: Simple,
    Location: Simple,
    Hover: Simple,
    MarkdownString: Simple,
    DocumentSymbol: Simple,
    CompletionItem: Simple,
    Diagnostic: class {
      constructor(zone, message, severity) {
        Object.assign(this, { zone, message, severity });
      }
    },
    DiagnosticSeverity: { Error: 0 },
    TextEdit: { replace: (zone, texte) => ({ zone, texte }) },
    WorkspaceEdit: class extends Map {},
    Uri: { parse: (t) => ({ toString: () => t }) },
    window: {
      avertissements: [],
      showWarningMessage(m) {
        this.avertissements.push(m);
        attentes.splice(0).forEach((f) => f());
        return Promise.resolve();
      },
    },
    commands: { registerCommand: () => ({ dispose() {} }) },
    debug: {
      registerDebugConfigurationProvider: (type, f) => ((vscode.pasAPas = [type, f]), { dispose() {} }),
      registerDebugAdapterDescriptorFactory: (type, f) => ((vscode.adaptateur = [type, f]), { dispose() {} }),
    },
    DebugAdapterExecutable: Simple,
    workspace: {
      isTrusted: true,
      textDocuments: [document],
      getConfiguration: () => ({ get: (nom) => (nom === "types" ? true : vscode.commande) }),
      onDidOpenTextDocument: signal("ouvert"),
      onDidChangeTextDocument: signal("change"),
      onDidSaveTextDocument: signal("range"),
      onDidCloseTextDocument: signal("ferme"),
      onDidChangeConfiguration: signal("regle"),
      onDidGrantWorkspaceTrust: signal("confiance"),
    },
    languages: {
      createDiagnosticCollection: () => ({
        set(uri, liste) {
          erreurs.set(uri.toString(), liste);
          attentes.splice(0).forEach((f) => f());
        },
        clear: () => erreurs.clear(),
        dispose() {},
      }),
      registerCompletionItemProvider: range("completion"),
      registerHoverProvider: range("bulle"),
      registerDefinitionProvider: range("definition"),
      registerReferenceProvider: range("references"),
      registerDocumentSymbolProvider: range("plan"),
      registerDocumentFormattingEditProvider: range("page"),
      registerRenameProvider: range("renommage"),
    },
  };
  return { vscode, ecoute, fournisseurs, erreurs, suite: () => new Promise((f) => attentes.push(f)) };
}

function charger(vscode) {
  const require = createRequire(import.meta.url);
  const origine = Module._load;
  Module._load = (nom, ...reste) => (nom === "vscode" ? vscode : origine(nom, ...reste));
  delete require.cache[require.resolve("./extension.js")];
  try {
    return require("./extension.js");
  } finally {
    Module._load = origine;
  }
}

test("l'extension dialogue avec le vrai serveur", { timeout: 30_000 }, async (t) => {
  const dossier = mkdtempSync(join(tmpdir(), "feron-vscode-"));
  t.after(() => rmSync(dossier, { recursive: true, force: true }));
  const chemin = join(dossier, "essai.fe");
  let texte = "prix=3\nafficher(prx)\n";
  writeFileSync(chemin, texte);
  const uri = pathToFileURL(chemin).href;
  const document = {
    languageId: "feron",
    version: 1,
    uri: { scheme: "file", fsPath: chemin, toString: () => uri },
    getText: () => texte,
  };
  const e = editeurFactice(document);
  e.vscode.commande = feron;
  const extension = charger(e.vscode);
  t.after(() => extension.deactivate());

  let suite = e.suite();
  const active = extension.activate({ subscriptions: [] });
  // Demandé avant que le serveur soit prêt : la réponse attend, sans se perdre.
  const tot = e.fournisseurs.references.provideReferences(document, { line: 0, character: 1 });
  await active;
  assert.equal((await tot).length, 1);
  await suite;
  assert.deepEqual(e.vscode.window.avertissements, []);
  assert.match(e.erreurs.get(uri)[0].message, /« prx »/);
  assert.equal(e.erreurs.get(uri)[0].severity, 0);

  // Un avertissement n'est pas montré comme une erreur.
  texte = 'x = exact("0.1")\nafficher(x == 0.1)\n';
  suite = e.suite();
  e.ecoute.change({ document });
  await suite;
  assert.deepEqual(e.erreurs.get(uri).map((d) => d.severity), [1]);

  texte = "prix=3\nafficher(prix)\n";
  suite = e.suite();
  e.ecoute.change({ document });
  await suite;
  assert.deepEqual(e.erreurs.get(uri), []);

  const debut = { line: 1, character: 10 };
  const f = e.fournisseurs;
  assert.ok((await f.completion.provideCompletionItems(document, debut)).some((c) => c.valeurs[0] === "prix"));
  assert.equal((await f.references.provideReferences(document, debut)).length, 2);
  assert.ok(await f.definition.provideDefinition(document, debut));
  assert.ok(await f.bulle.provideHover(document, { line: 1, character: 1 }));
  assert.match((await f.page.provideDocumentFormattingEdits(document))[0].texte, /^prix = 3\n/);
  const renommage = await f.renommage.provideRenameEdits(document, debut, "cout");
  assert.equal([...renommage.values()][0].length, 2);
  await assert.rejects(f.renommage.provideRenameEdits(document, debut, "si"), /ne peut pas être un nom/);
});

test("F5 lance le débogueur sur le programme ouvert", { timeout: 30_000 }, async (t) => {
  const document = { languageId: "feron", uri: { scheme: "file", fsPath: "essai.fe", toString: () => "file:///essai.fe" }, getText: () => "" };
  const e = editeurFactice(document);
  e.vscode.commande = feron;
  e.vscode.window.activeTextEditor = { document };
  const extension = charger(e.vscode);
  t.after(() => extension.deactivate());
  await extension.activate({ subscriptions: [] });
  const { type } = json("package.json").contributes.debuggers[0];
  const [pour, fournisseur] = e.vscode.pasAPas;
  assert.equal(pour, type);
  const demande = await fournisseur.resolveDebugConfiguration(undefined, {});
  assert.deepEqual([demande.type, demande.request, demande.program], [type, "launch", "essai.fe"]);
  const choisie = { type, request: "launch", program: "autre.fe" };
  assert.equal(await fournisseur.resolveDebugConfiguration(undefined, choisie), choisie);

  // Le vrai adaptateur répond à la première question de l'éditeur.
  const [commande, arguments_] = e.vscode.adaptateur[1].createDebugAdapterDescriptor().valeurs;
  const demandee = JSON.stringify({ seq: 1, type: "request", command: "initialize", arguments: {} });
  const recu = execFileSync(commande, arguments_, {
    input: `Content-Length: ${Buffer.byteLength(demandee)}\r\n\r\n${demandee}`,
    encoding: "utf8",
  });
  assert.match(recu, /"success":true.*"supportsConditionalBreakpoints":true/);
});

test("une commande absente est annoncée, sans faire échouer l'extension", async () => {
  const e = editeurFactice({ languageId: "autre", uri: { scheme: "file" } });
  e.vscode.commande = join(ici, "commande-absente");
  const suite = e.suite();
  await charger(e.vscode).activate({ subscriptions: [] });
  await suite;
  assert.match(e.vscode.window.avertissements[0], /ne fonctionne pas/);
});
