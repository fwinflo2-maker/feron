// Place les fichiers à télécharger dans public/telechargements, pour que le site
// les serve lui-même. Lancé avant chaque « npm run build ».
// Un fichier déjà là est gardé si son empreinte est la bonne ; sinon, il vient
// de la version publiée. Sans le bon fichier, la construction s'arrête : le site
// en place reste alors en ligne.
import { createHash } from "node:crypto";
import { createReadStream, createWriteStream, mkdirSync, readdirSync, renameSync, rmSync, statSync } from "node:fs";
import { Readable } from "node:stream";
import { pipeline } from "node:stream/promises";
import { charger, chemin } from "./charger.mjs";

const { FICHIERS } = await charger("lib/site.ts");
const dossier = chemin("public/telechargements");
mkdirSync(dossier, { recursive: true });

async function empreinte(fichier) {
  const somme = createHash("sha256");
  try {
    for await (const bloc of createReadStream(fichier)) somme.update(bloc);
  } catch (e) {
    if (e.code === "ENOENT") return undefined;
    throw e;
  }
  return somme.digest("hex");
}

const taille = (fichier) => statSync(fichier, { throwIfNoEntry: false })?.size ?? 0;

/** Reçoit la suite d'un fichier. Une connexion lente a tout son temps ; seule une minute sans rien l'arrête. */
async function recevoir(origine, provisoire, octets) {
  const recus = taille(provisoire);
  if (recus >= octets) return;
  const arret = new AbortController();
  const guetter = () => setTimeout(() => arret.abort(new Error("plus rien n'arrive")), 60_000);
  let attente = guetter();
  try {
    const reponse = await fetch(origine, { signal: arret.signal, headers: recus ? { Range: `bytes=${recus}-` } : {} });
    if (!reponse.ok) throw new Error(`réponse ${reponse.status}`);
    const suivre = async function* (blocs) {
      for await (const bloc of blocs) {
        clearTimeout(attente);
        attente = guetter();
        yield bloc;
      }
    };
    // 206 : la suite seulement. Sinon, tout le fichier arrive de nouveau.
    await pipeline(Readable.fromWeb(reponse.body), suivre, createWriteStream(provisoire, { flags: reponse.status === 206 ? "a" : "w" }));
  } finally {
    clearTimeout(attente);
  }
}

async function obtenir({ nom, octets, sha256, origine }) {
  const place = `${dossier}/${nom}`;
  if ((await empreinte(place)) === sha256) return "déjà là";
  const provisoire = `${place}.provisoire`;
  let raison;
  for (let essai = 0; essai < 5; essai++) {
    try {
      await recevoir(origine, provisoire, octets);
      if ((await empreinte(provisoire)) === sha256) {
        renameSync(provisoire, place);
        return "reçu et vérifié";
      }
      rmSync(provisoire, { force: true });
      raison = "empreinte inattendue";
    } catch (e) {
      raison = e.message;
    }
  }
  throw new Error(`${nom} : ${raison}`);
}

for (const f of FICHIERS) console.log(`${f.nom} : ${await obtenir(f)}`);
// Les fichiers d'une version précédente n'ont plus de lien.
const gardes = new Set(FICHIERS.map((f) => f.nom));
for (const nom of readdirSync(dossier)) if (/^feron-/.test(nom) && !gardes.has(nom)) rmSync(`${dossier}/${nom}`);
