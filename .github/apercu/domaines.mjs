// Exécute avec Feron les programmes de `site/lib/domaines.ts`, et vérifie que
// le site montre bien leur réponse. L'image produite va dans captures/domaines.
import { spawn, spawnSync } from "node:child_process";
import { copyFileSync, existsSync, mkdirSync, writeFileSync } from "node:fs";
import { join } from "node:path";
import { DOMAINES, VENTES } from "../../site/lib/domaines.ts";

// `ici` est le dossier où `feron installer` a rangé les bibliothèques.
const [, , feron, ici] = process.argv;
const sorties = new URL("captures/domaines/", import.meta.url).pathname;
mkdirSync(sorties, { recursive: true });

writeFileSync(join(ici, "ventes.csv"), VENTES);
let fautes = 0;

for (const d of DOMAINES) {
  const nom = `essai-${DOMAINES.indexOf(d)}.fe`;
  writeFileSync(join(ici, nom), d.code + "\n");
  let dit;
  let code = 0;
  if (d.adresse) {
    const serveur = spawn(feron, [nom], { cwd: ici, stdio: "inherit" });
    for (let i = 0; i < 40 && dit === undefined; i++) {
      await new Promise((r) => setTimeout(r, 500));
      dit = await fetch(`http://${d.adresse}`).then((r) => r.text()).catch(() => undefined);
    }
    serveur.kill();
  } else {
    const fait = spawnSync(feron, [nom], { cwd: ici, encoding: "utf8", env: { ...process.env, MPLBACKEND: "agg" } });
    dit = fait.stdout.trimEnd();
    code = fait.status;
    if (code) console.log(fait.stderr);
  }
  if (d.image && existsSync(join(ici, d.image))) copyFileSync(join(ici, d.image), join(sorties, d.image));
  const bon = code === 0 && dit === (d.reponse ?? "");
  if (!bon) fautes++;
  console.log(`${bon ? "bon " : "FAUX"} ${d.bibliotheque}\n${dit}\n`);
}
process.exit(fautes ? 1 : 0);
