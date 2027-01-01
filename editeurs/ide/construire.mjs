// Fabrique Feron IDE : la base ouverte de VS Code (VSCodium, licence MIT), le
// nom et les couleurs de Feron, son extension, sa langue et sa commande.
//
//   node construire.mjs win32-x64 --feron dossier/de/feron --sortie dossier
//
// Demande gh et 7z ou tar : prévu pour les machines de GitHub.
import { execFileSync } from "node:child_process";
import { createHash } from "node:crypto";
import { cpSync, existsSync, mkdirSync, readdirSync, readFileSync, renameSync, rmSync, writeFileSync } from "node:fs";
import { basename, dirname, join, resolve } from "node:path";
import { fileURLToPath } from "node:url";
import { mettreEnFrancais } from "./langue/langue.mjs";

const ici = fileURLToPath(new URL("./", import.meta.url));
const depot = resolve(ici, "../..");
const [cible, ...suite] = process.argv.slice(2);
const option = (nom) => (suite.includes(nom) ? resolve(suite[suite.indexOf(nom) + 1]) : null);
const sortie = option("--sortie") ?? join(ici, "sortie");
const travail = join(sortie, "travail");
const json = (f) => JSON.parse(readFileSync(f, "utf8"));
const base = json(join(ici, "base.json"));
const lancer = (commande, arguments_, options) => execFileSync(commande, arguments_, { stdio: "inherit", ...options });
const systeme = cible.split("-")[0];
if (!["win32", "linux", "darwin"].includes(systeme)) throw new Error("cible : win32-x64, linux-x64, linux-arm64, darwin-x64 ou darwin-arm64");

/** Les fichiers et dossiers sous `racine` que `garder` reconnaît. */
function chercher(racine, garder, niveau = 0) {
  if (niveau > 9) return [];
  return readdirSync(racine, { withFileTypes: true }).flatMap((e) => {
    const chemin = join(racine, e.name);
    const suite = e.isDirectory() && e.name !== "node_modules" ? chercher(chemin, garder, niveau + 1) : [];
    return garder(e, chemin) ? [chemin, ...suite] : suite;
  });
}

function extraire(archive, vers) {
  mkdirSync(vers, { recursive: true });
  if (archive.endsWith(".tar.gz")) lancer("tar", ["-xzf", archive, "-C", vers]);
  // ditto garde les liens et les droits d'une application macOS.
  else if (process.platform === "darwin") lancer("ditto", ["-xk", archive, vers]);
  else lancer("7z", ["x", "-y", "-bso0", `-o${vers}`, archive]);
}

// --- La base, dont la somme est contrôlée ---

rmSync(travail, { recursive: true, force: true });
const recu = join(sortie, "recu");
mkdirSync(recu, { recursive: true });
const nom = `VSCodium-${cible}-${base.version}.${systeme === "linux" ? "tar.gz" : "zip"}`;
const archive = join(recu, nom);
if (!existsSync(archive)) {
  lancer("gh", ["release", "download", base.version, "-R", base.depot, "-p", nom, "-p", `${nom}.sha256`, "-D", recu]);
}
const somme = createHash("sha256").update(readFileSync(archive)).digest("hex");
if (!readFileSync(`${archive}.sha256`, "utf8").startsWith(somme)) throw new Error(`somme inattendue pour ${nom}`);
extraire(archive, travail);

let racine = travail;
if (systeme === "darwin") {
  racine = join(travail, "Feron IDE.app");
  renameSync(join(travail, "VSCodium.app"), racine);
}
const [fiche] = chercher(racine, (e, c) => e.name === "product.json" && basename(dirname(c)) === "app");
if (!fiche) throw new Error("product.json est introuvable dans la base");
const app = dirname(fiche);

// --- Le nom ---

const produit = json(fiche);
const ancien = produit.applicationName;
if (!JSON.stringify(produit.extensionsGallery ?? {}).includes("open-vsx.org")) throw new Error("la base n'est pas reliée à Open VSX");
for (const [cle, valeur] of Object.entries(json(join(ici, "produit.json")))) {
  if (valeur === null) delete produit[cle];
  else produit[cle] = valeur;
}
writeFileSync(fiche, JSON.stringify(produit, null, 2));
const paquet = join(app, "package.json");
writeFileSync(paquet, JSON.stringify({ ...json(paquet), name: "feron-ide" }, null, 2));

// --- Ce qui est livré avec ---

const extensions = join(app, "extensions");
const compagnon = join(extensions, "feron-ide");
cpSync(join(ici, "extension"), compagnon, { recursive: true });
cpSync(join(ici, "../vscode/icone.png"), join(compagnon, "icone.png"));
const langage = join(extensions, "feron");
mkdirSync(langage);
for (const f of ["package.json", "extension.js", "protocole.js", "language-configuration.json", "syntaxes", "README.md", "CHANGELOG.md", "icone.png"]) {
  cpSync(join(ici, "../vscode", f), join(langage, f), { recursive: true });
}
/** Une extension d'Open VSX, ouverte dans `recu`. */
function recevoir({ id, version }) {
  const [auteur, court] = id.split(".");
  const paquet = join(recu, `${id}-${version}.zip`);
  const adresse = `https://open-vsx.org/api/${auteur}/${court}/${version}/file/${id}-${version}.vsix`;
  if (!existsSync(paquet)) lancer("curl", ["-fsSL", "--retry", "3", "-o", paquet, adresse]);
  const ouvert = join(recu, `${id}-${version}`);
  rmSync(ouvert, { recursive: true, force: true });
  extraire(paquet, ouvert);
  return join(ouvert, "extension");
}
const { id, version, ancienne } = base.langue;
const pack = join(extensions, id.toLowerCase());
cpSync(recevoir({ id, version }), pack, { recursive: true });
mettreEnFrancais(app, pack, recevoir({ id, version: ancienne }));
const feron = option("--feron");
if (feron) cpSync(feron, join(app, "feron"), { recursive: true, verbatimSymlinks: true });
cpSync(join(depot, "LICENSE"), join(app, "LICENCE-FERON.txt"));

// Le signe de Feron à la place de celui de la base.
const signe = readFileSync(join(depot, "logo/feron-signe.svg"));
const signes = chercher(app, (e) => /^(letterpress.*|code-icon|codium.*)\.svg$/.test(e.name));
for (const f of signes) writeFileSync(f, signe);
console.log(`signes remplacés : ${signes.length}`);

// --- Le programme et sa commande ---

const commandes = systeme === "darwin" ? join(app, "bin") : join(racine, "bin");
for (const f of readdirSync(commandes)) {
  if (f.includes("tunnel")) {
    rmSync(join(commandes, f));
    continue;
  }
  const chemin = join(commandes, f);
  let texte = readFileSync(chemin, "utf8").replaceAll("VSCodium.exe", "Feron IDE.exe").replaceAll("VSCodium", "Feron IDE");
  if (systeme === "linux") texte = texte.replaceAll(`/${ancien}"`, '/feron-ide"');
  writeFileSync(chemin, texte);
  renameSync(chemin, join(commandes, f.replace(ancien, "feron-ide")));
}
if (systeme === "win32") {
  const programme = join(racine, "Feron IDE.exe");
  renameSync(join(racine, "VSCodium.exe"), programme);
  const manifeste = join(racine, "VSCodium.VisualElementsManifest.xml");
  if (existsSync(manifeste)) {
    const texte = readFileSync(manifeste, "utf8").replaceAll("VSCodium", "Feron IDE");
    writeFileSync(join(racine, "Feron IDE.VisualElementsManifest.xml"), texte);
    rmSync(manifeste);
  }
  const { default: rcedit } = await import("rcedit");
  await rcedit(programme, {
    icon: join(depot, "logo/feron.ico"),
    "version-string": {
      ProductName: "Feron IDE",
      FileDescription: "Feron IDE",
      InternalName: "feron-ide",
      OriginalFilename: "Feron IDE.exe",
      CompanyName: "Feron",
    },
  });
} else if (systeme === "linux") {
  renameSync(join(racine, ancien), join(racine, "feron-ide"));
  for (const f of chercher(app, (e) => /^(code|codium)\.png$/.test(e.name))) cpSync(join(ici, "../vscode/icone.png"), f);
  writeFileSync(
    join(racine, "feron-ide.desktop"),
    "[Desktop Entry]\nType=Application\nName=Feron IDE\nComment=Écrire, dessiner et déboguer en Feron\nExec=feron-ide %F\nIcon=feron-ide\nCategories=Development;IDE;\nMimeType=text/plain;\nStartupWMClass=feron-ide\n",
  );
} else {
  const infos = join(racine, "Contents/Info.plist");
  // Le programme cherche ses assistants d'après le nom de l'application.
  const nommer = (application, nom, identifiant) => {
    const fiche = join(application, "Contents/Info.plist");
    const programmes = join(application, "Contents/MacOS");
    const [programme] = readdirSync(programmes);
    if (programme !== nom) renameSync(join(programmes, programme), join(programmes, nom));
    const valeurs = { CFBundleName: nom, CFBundleDisplayName: nom, CFBundleExecutable: nom, CFBundleIdentifier: identifiant };
    for (const [cle, valeur] of Object.entries(valeurs)) lancer("plutil", ["-replace", cle, "-string", valeur, fiche]);
  };
  nommer(racine, "Feron IDE", "dev.feron.ide");
  const cadres = join(racine, "Contents/Frameworks");
  for (const f of readdirSync(cadres).filter((f) => f.startsWith("VSCodium Helper") && f.endsWith(".app"))) {
    const nom = f.replace("VSCodium", "Feron IDE").replace(/\.app$/, "");
    const role = /\((.+)\)/.exec(nom)?.[1].toLowerCase();
    renameSync(join(cadres, f), join(cadres, `${nom}.app`));
    nommer(join(cadres, `${nom}.app`), nom, `dev.feron.ide.helper${role ? `.${role}` : ""}`);
  }
  // Une icône macOS se fait de plusieurs tailles.
  const tailles = join(sortie, "feron.iconset");
  mkdirSync(tailles, { recursive: true });
  for (const t of [16, 32, 128, 256, 512]) {
    for (const [double, suffixe] of [[1, ""], [2, "@2x"]]) {
      const vers = join(tailles, `icon_${t}x${t}${suffixe}.png`);
      lancer("sips", ["-z", `${t * double}`, `${t * double}`, join(ici, "../vscode/icone.png"), "--out", vers], { stdio: "ignore" });
    }
  }
  const icone = execFileSync("plutil", ["-extract", "CFBundleIconFile", "raw", infos], { encoding: "utf8" }).trim();
  lancer("iconutil", ["-c", "icns", tailles, "-o", join(racine, "Contents/Resources", icone.endsWith(".icns") ? icone : `${icone}.icns`)]);
  // Sans certificat payant : la signature dit seulement que rien n'a changé.
  lancer("codesign", ["--force", "--deep", "--sign", "-", racine]);
}
const final = join(sortie, systeme === "darwin" ? "Feron IDE.app" : `feron-ide-${cible}`);
rmSync(final, { recursive: true, force: true });
renameSync(racine, final);
rmSync(travail, { recursive: true, force: true });
console.log(final);
