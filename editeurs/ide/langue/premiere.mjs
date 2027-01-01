// Livré dans Feron IDE, à côté de son programme principal. La base ne note ses
// langues qu'après un premier démarrage : sans ceci, il se ferait en anglais.
import { existsSync, readFileSync } from "node:fs";
import { join } from "node:path";

const pack = join(import.meta.dirname, "../extensions/PACK");

/** Les langues notées par la base, avec le français de Feron IDE s'il y manque. */
export function completer(notees) {
  const { version, contributes } = JSON.parse(readFileSync(join(pack, "package.json"), "utf8"));
  const [{ languageId, localizedLanguageName, translations }] = contributes.localizations;
  const livre = Object.fromEntries(translations.map(({ id, path }) => [id, join(pack, path)]));
  // Un pack choisi dans le magasin passe avant le nôtre.
  const choisi = notees?.[languageId]?.translations?.vscode;
  if (choisi && choisi.toLowerCase() !== livre.vscode.toLowerCase() && existsSync(choisi)) return notees;
  const extensions = [{ extensionIdentifier: { id: "PACK" }, version }];
  return { ...notees, [languageId]: { hash: "EMPREINTE", extensions, translations: livre, label: localizedLanguageName } };
}
