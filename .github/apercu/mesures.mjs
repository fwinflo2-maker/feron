// Mesure le même accueil avant (site en ligne) et après (construction de cette
// branche) : octets reçus, premier affichage, décalages, et captures de comparaison.
// Ces mesures viennent d'une machine de GitHub : elles comparent, elles ne
// promettent rien sur l'ordinateur d'un visiteur.
import { appendFileSync, mkdirSync } from "node:fs";
import { chromium } from "playwright";

const DOSSIER = new URL("captures/", import.meta.url).pathname;
mkdirSync(DOSSIER, { recursive: true });
const SITES = { avant: "https://sublime-lightseagreen-crow-93.hostingersite.com", apres: "http://localhost:3100" };
const navigateur = await chromium.launch();

for (const [largeur, hauteur] of [[1440, 900], [375, 812]]) {
  for (const [nom, url] of Object.entries(SITES)) {
    const contexte = await navigateur.newContext({ viewport: { width: largeur, height: hauteur }, locale: "fr-FR" });
    const page = await contexte.newPage();
    try {
      await page.addInitScript(() => {
        window.__m = { lcp: 0, cls: 0, long: 0 };
        new PerformanceObserver((l) => l.getEntries().forEach((e) => ((window.__m.lcp = e.startTime), (window.__m.quoi = `${e.element?.tagName}.${e.element?.className} « ${e.element?.textContent?.trim().slice(0, 40)} »`)))).observe({ type: "largest-contentful-paint", buffered: true });
        new PerformanceObserver((l) => l.getEntries().forEach((e) => !e.hadRecentInput && (window.__m.cls += e.value))).observe({ type: "layout-shift", buffered: true });
        new PerformanceObserver((l) => l.getEntries().forEach((e) => (window.__m.long += Math.max(0, e.duration - 50)))).observe({ type: "longtask", buffered: true });
      });
      await page.goto(url, { waitUntil: "load", timeout: 60000 });
      await page.waitForTimeout(5000);
      await page.screenshot({ path: `${DOSSIER}comparer-${largeur}-${nom}-ouverture.png` });
      const charge = await page.evaluate(() => {
        const r = performance.getEntriesByType("resource");
        const ko = (f) => Math.round(r.filter(f).reduce((s, e) => s + e.encodedBodySize, 0) / 1024);
        return { js: ko((e) => e.name.endsWith(".js")), css: ko((e) => e.name.includes(".css")), total: ko(() => true) };
      });
      // Toute la page défilée, pour les décalages et les images fluides.
      const total = await page.evaluate(() => document.documentElement.scrollHeight);
      for (let y = 0; y < total; y += hauteur / 2) {
        await page.evaluate((v) => scrollTo({ top: v, behavior: "instant" }), y);
        await page.waitForTimeout(60);
      }
      const m = await page.evaluate(() => window.__m);
      const ligne = `${largeur} ${nom.padEnd(5)} : JS ${charge.js} Ko, CSS ${charge.css} Ko, total ${charge.total} Ko, LCP ${Math.round(m.lcp)} ms (${m.quoi}), CLS ${m.cls.toFixed(3)}, blocage ${Math.round(m.long)} ms`;
      console.log(ligne);
      appendFileSync(`${DOSSIER}mesures.txt`, ligne + "\n");
      await page.evaluate(() => scrollTo({ top: 0, behavior: "instant" }));
      for (const id of ["philosophie", "architecture", "essayer", "technologie", "capacites", "bibliotheques", "avenir", "commencer", "rejoindre"]) {
        const bloc = page.locator(`#${id}, section.${id}`).first();
        if (!(await bloc.count())) continue;
        await bloc.evaluate((e) => scrollTo({ top: e.getBoundingClientRect().top + scrollY, behavior: "instant" }));
        await page.waitForTimeout(1800);
        await page.screenshot({ path: `${DOSSIER}comparer-${largeur}-${nom}-${id}.png` });
      }
    } catch (e) {
      appendFileSync(`${DOSSIER}mesures.txt`, `${largeur} ${nom} : non mesuré (${e.message.split("\n")[0]})\n`);
    }
    await contexte.close();
  }
}
await navigateur.close();
