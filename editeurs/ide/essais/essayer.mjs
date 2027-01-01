// Ouvre Feron IDE avec un profil neuf et vérifie ce qui lui est propre.
//
//   node essayer.mjs chemin/du/programme dossier/des/images
import { spawn, spawnSync } from "node:child_process";
import { existsSync, mkdirSync, mkdtempSync, readFileSync, rmSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { dirname, join, resolve } from "node:path";
import { fileURLToPath } from "node:url";

const ici = fileURLToPath(new URL("./", import.meta.url));
const programme = resolve(process.argv[2]);
const images = resolve(process.argv[3] ?? "images");
mkdirSync(images, { recursive: true });
const base = mkdtempSync(join(tmpdir(), "feron-ide-"));
const profil = ["--user-data-dir", join(base, "profil"), "--extensions-dir", join(base, "extensions")];
const env = { ...process.env, FERON_BASE: base };
delete env.ELECTRON_RUN_AS_NODE;
const mac = process.platform === "darwin";
const suffixe = process.platform === "win32" ? ".cmd" : "";
const commande = join(dirname(programme), mac ? "../Resources/app/bin" : "bin", `feron-ide${suffixe}`);
const guillemets = (l) => l.map((a) => `"${a}"`).join(" ");
const appeler = (...a) => {
  const r = spawnSync(guillemets([commande, ...profil, ...a]), { shell: true, encoding: "utf8", timeout: 120_000 });
  return `${r.stdout}${r.stderr}`;
};
const verifier = (juste, quoi) => {
  console.log(`${juste ? "réussi" : "ÉCHEC "}  ${quoi}`);
  if (!juste) process.exitCode = 1;
};

// Une vraie extension, prise dans Open VSX par la commande de l'IDE.
const reponse = appeler("--install-extension", "esbenp.prettier-vscode");
verifier(/successfully installed/i.test(reponse), "une extension s'installe depuis Open VSX");
if (process.exitCode) console.log(reponse);
verifier(appeler("--list-extensions").includes("esbenp.prettier-vscode"), "l'extension est dans la liste");

const pause = (ms) => new Promise((f) => setTimeout(f, ms));
async function photographier(nom) {
  const pages = await (await fetch("http://127.0.0.1:9378/json")).json();
  const page = pages.find((p) => p.type === "page" && p.url.includes("workbench"));
  const liaison = new WebSocket(page.webSocketDebuggerUrl);
  await new Promise((f) => (liaison.onopen = f));
  let id = 0;
  const dire = (method, params) =>
    new Promise((f) => {
      const demande = ++id;
      liaison.addEventListener("message", ({ data }) => {
        const r = JSON.parse(data);
        if (r.id === demande) f(r.result);
      });
      liaison.send(JSON.stringify({ id: demande, method, params }));
    });
  await dire("Emulation.setDeviceMetricsOverride", { width: 1440, height: 900, deviceScaleFactor: 1.5, mobile: false });
  await pause(2000);
  const lu = await dire("Runtime.evaluate", { expression: "document.documentElement.lang + document.body.innerHTML", returnByValue: true });
  const texte = lu.result.value;
  verifier(texte.startsWith("fr") && texte.includes("Explorateur"), `image « ${nom} » : l'interface est en français`);
  const { data } = await dire("Page.captureScreenshot", { format: "png" });
  writeFileSync(join(images, `${nom}.png`), Buffer.from(data, "base64"));
  liaison.close();
}

/** Ouvre l'IDE sur `dossier` et joue la scène ; chaque « photo-NOM » demande une image. */
async function jouer(scene, dossier) {
  const bilan = join(base, `bilan-${scene}.txt`);
  const lance = spawn(
    programme,
    [
      ...(dossier ? [dossier] : []),
      ...profil,
      "--remote-debugging-port=9378",
      ...(process.env.CI ? ["--no-sandbox"] : []),
      "--disable-workspace-trust",
      "--disable-updates",
      `--extensionDevelopmentPath=${join(ici, "scenes")}`,
      `--extensionTestsPath=${join(ici, "scenes/index.js")}`,
    ],
    { env: { ...env, FERON_SCENE: scene, FERON_BILAN: bilan }, timeout: 180_000 },
  );
  let dit = "";
  for (const s of [lance.stdout, lance.stderr]) s.on("data", (d) => (dit += d));
  let fini = false;
  const fin = new Promise((f) => lance.on("close", (c) => ((fini = true), f(c))));
  while (!fini) {
    const demande = join(base, "photo");
    if (existsSync(demande)) {
      const nom = readFileSync(demande, "utf8");
      if (nom) {
        await photographier(nom).catch((e) => verifier(false, `image « ${nom} » : ${e.message}`));
        rmSync(demande);
      }
    }
    await pause(200);
  }
  const code = await fin;
  if (existsSync(bilan)) process.stdout.write(readFileSync(bilan, "utf8"));
  verifier(code === 0, `scène « ${scene} »`);
  if (code !== 0) console.log(dit.slice(-3000));
}

try {
  // Aucune langue n'est demandée : la première ouverture doit déjà être en français.
  await jouer("accueil", null);
  await jouer("programme", join(ici, "projet"));
} finally {
  rmSync(base, { recursive: true, force: true, maxRetries: 10, retryDelay: 300 });
}
