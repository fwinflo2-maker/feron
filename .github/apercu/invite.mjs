// Essaie l'invite « feron> » et la carte du site : ouverture, demande, calcul,
// clavier, téléphone, accessibilité. Les captures vont dans captures/.
import { mkdirSync, writeFileSync } from "node:fs";
import AxeBuilder from "@axe-core/playwright";
import { chromium } from "playwright";

const SITE = "http://localhost:3100";
const DOSSIER = new URL("captures/", import.meta.url).pathname;
mkdirSync(DOSSIER, { recursive: true });
const fautes = [];
const notes = [];
const navigateur = await chromium.launch();

async function essayer(nom, options, chemin, faire) {
  const contexte = await navigateur.newContext({ locale: "fr-FR", ...options });
  const page = await contexte.newPage();
  page.setDefaultTimeout(15000);
  page.on("pageerror", (e) => fautes.push(`${nom} erreur : ${e.message}`));
  page.on("console", (m) => m.type() === "error" && fautes.push(`${nom} console : ${m.text()}`));
  const boite = page.locator("#invite");
  const photo = (titre) => page.screenshot({ path: `${DOSSIER}invite-${nom}-${titre}.png` });
  const exiger = (vrai, texte) => {
    if (!vrai) throw new Error(texte);
  };
  const acces = async () => {
    const { violations } = await new AxeBuilder({ page }).include("#invite").withTags(["wcag2a", "wcag2aa", "wcag21aa"]).analyze();
    for (const v of violations) fautes.push(`${nom} accessibilité ${v.id} : ${v.nodes.slice(0, 5).map((n) => `${n.target.join(" ")} ${n.any[0]?.message ?? ""}`).join(" | ")}`);
  };
  const tient = async () => exiger(await boite.evaluate((e) => e.scrollWidth <= e.clientWidth), "la carte déborde en largeur");
  try {
    await page.goto(SITE + chemin, { waitUntil: "load" });
    await faire({ page, boite, champ: page.locator("#invite-demande"), appel: page.locator(".invite-appel"), photo, exiger, acces, tient });
    notes.push(`bon  ${nom}`);
  } catch (e) {
    await photo("echec").catch(() => {});
    fautes.push(`${nom} : ${e.message.split("\n")[0]}`);
  }
  await contexte.close();
}

const ECRAN = { viewport: { width: 1440, height: 900 } };
const TELEPHONE = { viewport: { width: 375, height: 812 }, hasTouch: true, isMobile: true };

await Promise.all([
  essayer("accueil", ECRAN, "/", async ({ page, appel, boite, champ, photo, exiger }) => {
    await page.waitForTimeout(1500);
    exiger(!(await appel.isVisible()), "l'appel cache l'ouverture de l'accueil");
    await page.locator("#couverture").evaluate((e) => scrollTo({ top: e.offsetTop + 400, behavior: "instant" }));
    await appel.waitFor();
    await page.waitForTimeout(500);
    await photo("appel");
    await appel.click();
    await page.waitForTimeout(260);
    await photo("deploiement");
    exiger(await champ.evaluate((e) => e === document.activeElement), "le champ n'a pas le focus");
    await page.keyboard.press("Escape");
    exiger(!(await boite.isVisible()), "Échap ne ferme pas la carte");
    await page.locator(".pied").scrollIntoViewIfNeeded();
    await page.evaluate(() => scrollTo({ top: document.body.scrollHeight, behavior: "instant" }));
    await appel.waitFor({ state: "hidden" });
    await page.waitForTimeout(3500);
    await photo("pied");
    await page.getByRole("button", { name: "Tout le site" }).click();
    await boite.getByRole("link", { name: "Créateur" }).click();
    await page.waitForFunction(() => Math.abs(document.getElementById("createur").getBoundingClientRect().top) < innerHeight);
  }),
  essayer("demande", ECRAN, "/pourquoi", async ({ page, boite, champ, photo, exiger, acces, tient }) => {
    await page.waitForTimeout(800);
    await photo("page");
    await page.keyboard.press("Control+k");
    await page.waitForTimeout(2200);
    await photo("carte");
    await acces();
    await tient();
    exiger((await boite.locator(".carte a").count()) === 32, `${await boite.locator(".carte a").count()} lieux au lieu de 32`);
    exiger((await boite.locator('.carte a[aria-current="page"]').innerText()) === "Pourquoi Feron", "la page ouverte n'est pas marquée");
    await champ.fill("pandas");
    await boite.locator(".carte a[data-chaud]").first().waitFor();
    await page.waitForTimeout(600);
    await photo("pandas");
    await acces();
    await champ.fill("zzzz");
    await boite.getByText("Rien pour").waitFor();
    await champ.fill("17 * 24");
    await boite.locator("output", { hasText: "408" }).waitFor();
    await page.waitForTimeout(600);
    await photo("calcul");
    exiger(!(await boite.locator("#trouves li").count()), "un calcul montre des passages");
    await champ.press("Enter");
    exiger(await boite.isVisible(), "Entrée quitte la page après un calcul");
    await champ.fill("atlas");
    await page.waitForTimeout(600);
    await photo("atlas");
    await champ.press("Enter");
    await page.waitForURL((u) => u.pathname === "/atlas");
    exiger(!(await boite.isVisible()), "la carte reste ouverte sur la page choisie");
  }),
  essayer("petit-ecran", { viewport: { width: 1280, height: 680 } }, "/docs/textes", async ({ page, boite, champ, photo, exiger, tient }) => {
    await page.getByRole("button", { name: "Rechercher" }).click();
    await champ.fill("liste");
    await boite.locator("#trouves li").nth(3).waitFor();
    for (let i = 0; i < 5; i++) await champ.press("ArrowDown");
    await page.waitForTimeout(500);
    exiger(await boite.locator('#trouves li[aria-selected="true"]').evaluate((e) => e.getBoundingClientRect().bottom <= innerHeight + 1), "le passage choisi sort de l'écran");
    await photo("liste");
    await tient();
  }),
  essayer("tablette", { viewport: { width: 820, height: 1180 } }, "/technologie", async ({ page, photo, tient }) => {
    await page.keyboard.press("Control+k");
    await page.waitForTimeout(2200);
    await photo("carte");
    await tient();
  }),
  essayer("telephone", TELEPHONE, "/decouvrir", async ({ page, boite, champ, appel, photo, exiger, acces, tient }) => {
    await page.waitForTimeout(800);
    await photo("page");
    await appel.tap();
    await page.waitForTimeout(2200);
    exiger(!(await champ.evaluate((e) => e === document.activeElement)), "le clavier cacherait la carte");
    await photo("carte");
    await acces();
    await tient();
    await champ.fill("fichier");
    await boite.locator("#trouves li").first().waitFor();
    await page.waitForTimeout(600);
    await photo("demande");
    await tient();
    await champ.fill('"fer" * 12');
    await boite.locator("output").waitFor();
    await page.waitForTimeout(600);
    await photo("calcul");
    await tient();
    await champ.fill("");
    await boite.getByRole("button", { name: "Fermer" }).tap();
    await page.evaluate(() => scrollTo({ top: document.body.scrollHeight, behavior: "instant" }));
    await page.waitForTimeout(3500);
    await photo("pied");
  }),
  essayer("sans-mouvement", { ...ECRAN, reducedMotion: "reduce" }, "/console", async ({ page, appel, photo, exiger }) => {
    await page.waitForTimeout(1000);
    await photo("page");
    exiger(!(await appel.isVisible()), "l'appel couvre la console");
    await page.keyboard.press("Control+k");
    await page.waitForTimeout(150);
    await photo("carte");
  }),
  essayer("sans-script", { ...ECRAN, javaScriptEnabled: false }, "/telecharger", async ({ page, exiger }) => {
    exiger((await page.locator(".carte a").count()) === 32, "les liens de la carte manquent dans la page");
    exiger(await page.locator('.pied a[href="/docs"]').isVisible(), "le pied de page ne mène plus à la documentation");
  }),
]);
await navigateur.close();

const bilan = [`${fautes.length} faute(s)`, ...fautes.map((f) => `FAUTE ${f}`), ...notes].join("\n");
writeFileSync(`${DOSSIER}bilan-invite.txt`, bilan);
console.log(bilan);
process.exitCode = fautes.length ? 1 : 0;
