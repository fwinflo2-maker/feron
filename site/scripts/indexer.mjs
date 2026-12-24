// Écrit public/recherche.json, l'index de la recherche dans la documentation.
// Il lit les pages construites : ce qui est montré est ce qui se trouve.
// Lancé après chaque « npm run build ».
import { readFileSync, writeFileSync } from "node:fs";
import { fileURLToPath } from "node:url";
import { ancres } from "../lib/ancres.ts";
import { DOCS } from "../lib/site.ts";

const chemin = (c) => fileURLToPath(new URL(`../${c}`, import.meta.url));
const ENTITES = { amp: "&", lt: "<", gt: ">", quot: '"', nbsp: " " };
const enTexte = (html) =>
  html
    .replace(/<!--.*?-->/gs, "")
    // Les lettres d'un mot coloré se suivent ; les blocs, eux, sont séparés.
    .replace(/<\/?(span|a|code|strong|em|b|i|mark)\b[^>]*>/g, "")
    .replace(/<[^>]*>/g, " ")
    .replace(/&#x([0-9a-f]+);/gi, (_, n) => String.fromCodePoint(parseInt(n, 16)))
    .replace(/&#(\d+);/g, (_, n) => String.fromCodePoint(n))
    .replace(/&(\w+);/g, (tout, n) => ENTITES[n] ?? tout)
    .replace(/\s+/g, " ")
    .trim();

const parties = [];
for (const { href, titre } of DOCS) {
  const html = readFileSync(chemin(`.next/server/app${href}.html`), "utf8");
  const article = html.match(/<article class="doc">(.*?)<\/article>/s)?.[1];
  if (!article) throw new Error(`${href} : texte de la page introuvable`);
  const [tete, ...suite] = article.replace(/<(script|style|svg|button|textarea)\b.*?<\/\1>/gs, " ").split(/(?=<h[23][ >])/);
  parties.push({ href, page: titre, titre, texte: enTexte(tete.replace(/<h1\b.*?<\/h1>/s, "")) });
  const lues = suite.map((s) => {
    const [, options, nom, reste] = s.match(/^<h[23]([^>]*)>(.*?)<\/h[23]>(.*)$/s);
    return { nom: enTexte(nom), id: options.match(/ id="([^"]*)"/)?.[1], texte: enTexte(reste) };
  });
  const places = ancres(lues.map((l) => l.nom));
  lues.forEach((l, i) => parties.push({ href: `${href}#${l.id ?? places[i]}`, page: titre, titre: l.nom, texte: l.texte }));
}
writeFileSync(chemin("public/recherche.json"), JSON.stringify(parties));
console.log(`${parties.length} parties de ${DOCS.length} pages dans l'index de recherche`);
