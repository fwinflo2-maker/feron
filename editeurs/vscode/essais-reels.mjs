// Essaie le paquet dans un vrai VS Code, avec un profil temporaire : ni les
// réglages ni les extensions de la personne ne sont touchés.
//
//   FERON=chemin/feron node essais-reels.mjs [chemin/de/Code]
//   ESSAIS="F5|console" …   seulement les essais de ce nom
//   CAPTURE=image.png …     à la place, l'image de la fiche de l'extension
import { execFileSync, spawn, spawnSync } from "node:child_process";
import { existsSync, mkdirSync, mkdtempSync, readFileSync, rmSync, writeFileSync } from "node:fs";
import { homedir, tmpdir } from "node:os";
import { join, resolve } from "node:path";
import { fileURLToPath } from "node:url";

const ici = fileURLToPath(new URL("./", import.meta.url));
const { name, version } = JSON.parse(readFileSync(join(ici, "package.json"), "utf8"));
const windows = join(homedir(), "AppData/Local/Programs/Microsoft VS Code/Code.exe");
const code = process.argv[2] ?? process.env.CODE ?? (existsSync(windows) ? windows : "code");
const feron = process.env.FERON ? resolve(process.env.FERON) : "feron";

const base = mkdtempSync(join(tmpdir(), "feron-reel-"));
const projet = join(base, "Projet d'été");
const profil = ["--user-data-dir", join(base, "profil"), "--extensions-dir", join(base, "extensions")];
const ecrire = (chemin, texte) => writeFileSync(join(base, chemin), texte);
mkdirSync(projet);
mkdirSync(join(base, "profil/User"), { recursive: true });
// La liste de paquets marque la racine du projet.
ecrire("Projet d'été/paquets.txt", "");
ecrire(
  "profil/User/settings.json",
  JSON.stringify({
    "feron.commande": feron,
    "telemetry.telemetryLevel": "off",
    "update.mode": "none",
    "extensions.autoUpdate": false,
    "extensions.autoCheckUpdates": false,
    "workbench.startupEditor": "none",
    "workbench.enableExperiments": false,
    "chat.disableAIFeatures": true,
    "chat.agentHost.enabled": false,
    "git.enabled": false,
  }),
);
ecrire(
  "Projet d'été/outils.fe",
  "fonction remise(prix, taux):\n    réduction = prix * taux\n    renvoyer prix - réduction\n",
);
ecrire(
  "Projet d'été/principal.fe",
  [
    "depuis outils importer remise",
    "importer outils",
    'titre, total = "😀 été", 0',
    "pour chaque n dans [10, 20, 30]:",
    "    net = remise(n, 0.5)",
    "    total += net",
    "afficher(titre, total)",
    "afficher(outils.remise(100, 0.1))",
    "",
  ].join("\r\n"),
);
ecrire("Projet d'été/faute.fe", "prix=3\nafficher(prx)\n");
ecrire("Projet d'été/simple.fe", 'afficher("bonjour")\n');
ecrire("Projet d'été/vide.fe", "");
ecrire(
  "Projet d'été/objets.fe",
  [
    "classe Livre:",
    "    constructeur(soi, titre):",
    "        soi.titre = titre",
    "",
    "    fonction décrire(soi):",
    "        renvoyer soi.titre",
    "",
    'livre = Livre("Une si longue lettre")',
    "livre.",
  ].join("\n"),
);
ecrire("Projet d'été/erreur.fe", 'nombres = [1, 2]\nafficher("avant")\nafficher(nombres[7])\n');
ecrire("Projet d'été/question.fe", 'nom = demander("Nom ? ")\nafficher("Bonjour", nom)\n');

// Sans rapport avec Feron, et longues à démarrer sur une petite machine.
const inutiles = [
  "GitHub.copilot-chat",
  "vscode.emmet",
  "vscode.git",
  "vscode.git-base",
  "vscode.github",
  "vscode.github-authentication",
  "vscode.microsoft-authentication",
  "vscode.typescript-language-features",
].map((e) => `--disable-extension=${e}`);

const capture = process.env.CAPTURE;
if (capture) {
  mkdirSync(join(base, "Boutique"));
  ecrire("Boutique/paquets.txt", "");
  ecrire(
    "Boutique/boutique.fe",
    `fonction prix_final(prix, fidèle):
    taux = 0.1
    si fidèle:
        taux = 0.25
    réduction = prix * taux
    renvoyer prix - réduction

panier = {"Livre": 20, "Lampe": 60}
total = 0
pour chaque nom, prix dans panier.éléments():
    total += prix_final(prix, vrai)
afficher(f"À payer : {total} €")
`,
  );
}

const pause = (ms) => new Promise((f) => setTimeout(f, ms));

/** Prend l'image de la fenêtre une fois la scène en place. */
async function photographier() {
  for (let i = 0; i < 900 && !existsSync(join(base, "pret")); i++) await pause(100);
  const pages = await (await fetch("http://127.0.0.1:9377/json")).json();
  const { webSocketDebuggerUrl } = pages.find((p) => p.type === "page" && p.url.includes("workbench"));
  const liaison = new WebSocket(webSocketDebuggerUrl);
  await new Promise((f) => (liaison.onopen = f));
  let id = 0;
  const dire = (method, params) =>
    new Promise((f) => {
      const demande = ++id;
      liaison.addEventListener("message", ({ data }) => {
        const reponse = JSON.parse(data);
        if (reponse.id === demande) f(reponse.result);
      });
      liaison.send(JSON.stringify({ id: demande, method, params }));
    });
  const taille = { width: 1200, height: 720, deviceScaleFactor: 1.5, mobile: false };
  await dire("Emulation.setDeviceMetricsOverride", taille);
  await pause(1500);
  const { data } = await dire("Page.captureScreenshot", {
    format: "png",
    // Sans la barre de titre, qui annonce un VS Code d'essai.
    clip: { x: 0, y: 36, width: taille.width, height: taille.height - 36, scale: 1 },
  });
  writeFileSync(capture, Buffer.from(data, "base64"));
  writeFileSync(join(base, "fini"), "");
}

let echec = 1;
try {
  execFileSync(process.execPath, [join(ici, "construire.mjs")]);
  // Le programme de VS Code sert aussi de Node pour sa propre commande.
  const options = { encoding: "utf8", timeout: Number(process.env.DELAI ?? 120) * 1000, maxBuffer: 1 << 26 };
  const extensions = ["--install-extension", join(ici, `${name}-${version}.vsix`), "--force"];
  // Feron IDE a la même disposition, sous son propre nom.
  const dossiers = { darwin: "../../Resources/app/bin" };
  const suffixe = process.platform === "win32" ? ".cmd" : "";
  const nom = /feron.ide/i.test(code) ? "feron-ide" : "code";
  const voisine = join(code, dossiers[process.platform] ?? "../bin", nom + suffixe);
  const commande = existsSync(voisine) ? voisine : code;
  const guillemets = (l) => l.map((a) => `"${a}"`).join(" ");
  const installe = spawnSync(guillemets([commande, ...profil, ...extensions]), { ...options, shell: true });
  console.log((installe.stdout + installe.stderr).trim());
  const bilan = join(base, "bilan.txt");
  const env = { ...process.env, FERON_BILAN: bilan, FERON_SCENE: capture ? base : "" };
  delete env.ELECTRON_RUN_AS_NODE;
  for (const cle of Object.keys(env)) if (cle.startsWith("VSCODE_")) delete env[cle];
  const lance = spawn(
    code,
    [
      capture ? join(base, "Boutique") : projet,
      ...(capture ? ["--remote-debugging-port=9377"] : []),
      ...profil,
      ...inutiles,
      // Les machines d'essai de GitHub n'autorisent pas ce bac à sable.
      ...(process.env.CI ? ["--no-sandbox"] : []),
      "--disable-workspace-trust",
      "--skip-welcome",
      "--skip-release-notes",
      "--disable-updates",
      `--extensionDevelopmentPath=${join(ici, "reels")}`,
      `--extensionTestsPath=${join(ici, "reels/index.js")}`,
    ],
    { env, timeout: options.timeout },
  );
  let dit = "";
  for (const sortie of [lance.stdout, lance.stderr]) sortie.on("data", (d) => (dit += d));
  const fin = new Promise((f) => lance.on("close", f));
  if (capture) await photographier();
  echec = (await fin) ?? 1;
  if (existsSync(bilan)) console.log(readFileSync(bilan, "utf8"));
  else if (!capture) console.log(`VS Code n'a rien essayé (code ${echec})\n${dit.slice(-3000)}`);
} finally {
  if (process.env.GARDER) console.log(base);
  else rmSync(base, { recursive: true, force: true, maxRetries: 10, retryDelay: 300 });
}
process.exit(echec);
