// Place des espaces insécables avant ; : ? ! et dans les guillemets français,
// dans la prose seulement. Le code Feron (attributs, chaînes, <code>) est exclu.
import { readFileSync, writeFileSync } from "node:fs";
import ts from "typescript";

const insecables = (t) => t.replace(/(\S) ([;:?!»])/g, "$1\u00a0$2").replace(/« /g, "«\u00a0");
const PROSE = new Set(["titre", "contenu", "porte", "essayez", "texte", "description"]);

for (const fichier of process.argv.slice(2)) {
  const source = readFileSync(fichier, "utf8");
  const arbre = ts.createSourceFile(fichier, source, ts.ScriptTarget.Latest, true, ts.ScriptKind.TSX);
  const zones = [];
  const propriete = (n) => (ts.isArrayLiteralExpression(n.parent) ? n.parent.parent : n.parent);
  (function visiter(n) {
    if (ts.isJsxElement(n) && n.openingElement.tagName.getText() === "code") return;
    if (ts.isJsxText(n)) zones.push([n.getStart(), n.end]);
    if (ts.isStringLiteral(n)) {
      const p = propriete(n);
      if (ts.isPropertyAssignment(p) && PROSE.has(p.name.getText())) zones.push([n.getStart(), n.end]);
    }
    ts.forEachChild(n, visiter);
  })(arbre);
  let rendu = source;
  for (const [a, b] of zones.reverse()) rendu = rendu.slice(0, a) + insecables(source.slice(a, b)) + rendu.slice(b);
  if (rendu !== source) writeFileSync(fichier, rendu);
}
