// Écrit public/llms.txt et public/llms-full.txt, que lisent les assistants :
// l'essentiel du langage et la liste des pages, puis toute la documentation en
// Markdown (https://llmstxt.org). Feron est jeune : sans cela, un assistant
// l'écrit comme du Python. Lancé après chaque « npm run build ».
import { readFileSync, writeFileSync } from "node:fs";
import { charger, chemin } from "./charger.mjs";

const { ADRESSE, DOCS } = await charger("lib/site.ts");

const ENTITES = { amp: "&", lt: "<", gt: ">", quot: '"', nbsp: " " };
const entites = (t) =>
  t
    .replace(/&#x([0-9a-f]+);/gi, (_, n) => String.fromCodePoint(parseInt(n, 16)))
    .replace(/&#(\d+);/g, (_, n) => String.fromCodePoint(n))
    .replace(/&(\w+);/g, (tout, n) => ENTITES[n] ?? tout);

function enMarkdown(article) {
  const blocs = [];
  const html = article
    .replace(/<!--.*?-->/gs, "")
    .replace(/<(script|style|svg|button|textarea)\b.*?<\/\1>/gs, "")
    // Le code est mis de côté : ses espaces et ses signes restent tels quels.
    .replace(/<pre\b[^>]*>(.*?)<\/pre>/gs, (_, code) => {
      blocs.push(entites(code.replace(/<br\s*\/?>/g, "\n").replace(/<[^>]*>/g, "")).replace(/\s+$/, ""));
      return `\n\n\u0000${blocs.length - 1}\u0000\n\n`;
    })
    .replace(/<table\b[^>]*>(.*?)<\/table>/gs, (_, table) => {
      const lignes = [...table.matchAll(/<tr\b[^>]*>(.*?)<\/tr>/gs)].map(([, ligne]) => {
        const cases = [...ligne.matchAll(/<t[hd]\b[^>]*>(.*?)<\/t[hd]>/gs)].map((c) => c[1].replaceAll("|", "\\|"));
        return `| ${cases.join(" | ")} |`;
      });
      if (lignes.length) lignes.splice(1, 0, lignes[0].replace(/(?<!\\)\|[^|]*(?=(?<!\\)\|)/g, "| --- "));
      return `\n\n${lignes.join("\n")}\n\n`;
    })
    .replace(/<h([1-4])\b[^>]*>/g, (_, n) => `\n\n${"#".repeat(Number(n) + 1)} `)
    .replace(/<\/?code\b[^>]*>/g, "`")
    .replace(/<li\b[^>]*>/g, "\n- ")
    .replace(/<\/?(span|a|strong|em|b|i|mark)\b[^>]*>/g, "")
    .replace(/<\/(p|h[1-6]|ul|ol|table|div|figure|figcaption|dt|dd)>/g, "\n\n")
    .replace(/<[^>]*>/g, "");
  return entites(html)
    .replace(/[ \t]+/g, " ")
    .replace(/ ?\n ?/g, "\n")
    .replace(/\n{3,}/g, "\n\n")
    .replace(/\u0000(\d+)\u0000/g, (_, i) => `\`\`\`\n${blocs[i]}\n\`\`\``)
    .trim();
}

const resume = `# Feron

> Feron est un langage de programmation en français, à l'indentation comme Python, avec son propre
> interpréteur écrit en Rust. Fichiers en \`.fe\`, lancés par \`feron programme.fe\`.

Feron n'est pas Python traduit. Avant d'écrire un programme, notez :

- Mots : \`si\` / \`sinon si\` / \`sinon\`, \`pour x dans\`, \`tant que\`, \`arrêter\`, \`fonction\`, \`renvoyer\`,
  \`classe\` (le premier paramètre est \`soi\`), \`essayer\` / \`rattraper Erreur comme e\`, \`échouer("…")\`, \`importer\`.
- Valeurs : \`vrai\`, \`faux\`, \`rien\` ; \`et\`, \`ou\`, \`non\`, \`pas dans\`.
- Fonctions et méthodes en français : \`afficher\`, \`longueur\`, \`intervalle\`, \`somme\`, \`liste.ajouter(x)\`,
  \`texte.séparer()\`. Les accents font partie des noms.
- Propre à Feron : \`toujours total = prix * quantité\` reste à jour ; \`pourquoi total\` explique une
  valeur ; \`tout ou rien:\` annule les changements d'un bloc qui échoue.
- \`feron verifier\` relit un programme sans l'exécuter.
- Prochaine version : \`feron depuis-python programme.py\` traduit du Python, et \`feron agent\` prête ces
  outils à un assistant par le protocole MCP. La traduction marche déjà dans la page « Venir de Python ».

Un programme complet :

\`\`\`
stock = {"cahier": 10, "stylo": 3}

fonction vendre(article, quantité):
    si article pas dans stock:
        échouer("article inconnu : " + article)
    sinon si stock[article] < quantité:
        échouer(f"il ne reste que {stock[article]} {article}")
    stock[article] -= quantité

pour article, quantité dans [("cahier", 4), ("stylo", 5)]:
    essayer:
        vendre(article, quantité)
        afficher("vendu :", quantité, article)
    rattraper Erreur comme erreur:
        afficher("refusé :", erreur)
\`\`\`
`;

// Map.groupBy demanderait Node 21 : le site en accepte un plus ancien.
const groupes = new Map();
for (const d of DOCS) groupes.set(d.groupe, [...(groupes.get(d.groupe) ?? []), d]);
const index = [...groupes]
  .map(([groupe, pages]) => `## ${groupe}\n\n${pages.map((d) => `- [${d.titre}](${ADRESSE}${d.href})`).join("\n")}`)
  .join("\n\n");
writeFileSync(
  chemin("public/llms.txt"),
  `${resume}\nToute la documentation en un fichier : ${ADRESSE}/llms-full.txt\n\n${index}\n`,
);

// Les pages d'une ancienne version répètent le reste : elles ne sont que dans l'index.
const pages = DOCS.filter((d) => !/\/version-0-\d+$/.test(d.href)).map(({ href }) => {
  const html = readFileSync(chemin(`.next/server/app${href}.html`), "utf8");
  const article = html.match(/<article class="doc">(.*?)<\/article>/s)?.[1];
  if (!article) throw new Error(`${href} : texte de la page introuvable`);
  return `<!-- ${ADRESSE}${href} -->\n${enMarkdown(article)}`;
});
writeFileSync(chemin("public/llms-full.txt"), `${resume}\n${pages.join("\n\n---\n\n")}\n`);
console.log(`llms.txt et llms-full.txt : ${pages.length} pages`);
