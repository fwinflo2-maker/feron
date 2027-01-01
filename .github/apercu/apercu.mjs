// Essaie l'accueil dans un navigateur : interactions, débordements, erreurs,
// accessibilité, mouvement réduit, sans script. Les captures vont dans captures/.
import { mkdirSync, writeFileSync } from "node:fs";
import AxeBuilder from "@axe-core/playwright";
import { chromium } from "playwright";

const SITE = "http://localhost:3100";
const DOSSIER = new URL("captures/", import.meta.url).pathname;
mkdirSync(DOSSIER, { recursive: true });
const fautes = [];
const notes = [];
const verifier = (vrai, texte) => (vrai ? notes.push(`bon  ${texte}`) : fautes.push(texte));

// WebGL sans carte graphique, pour les scènes 3D.
const navigateur = await chromium.launch({ args: ["--use-angle=swiftshader", "--enable-unsafe-swiftshader"] });

async function ouvrir(options, chemin = "/") {
  const contexte = await navigateur.newContext({ locale: "fr-FR", ...options });
  const page = await contexte.newPage();
  const nom = `${options.viewport.width}${chemin}`;
  page.on("console", (m) => m.type() === "error" && fautes.push(`${nom} console : ${m.text()}`));
  page.on("pageerror", (e) => fautes.push(`${nom} erreur : ${e.message}`));
  await page.goto(SITE + chemin, { waitUntil: "load" });
  return page;
}

// Les captures de sites entiers : la page défile au survol, s'ouvre au clic, se
// referme avec Échap.
async function sitesEntiers(page, ou, photo) {
  const cadre = page.locator(`${ou} .pages-sites button`).first();
  await page.mouse.move(2, 400);
  await cadre.evaluate((e) => scrollTo({ top: e.getBoundingClientRect().top + scrollY - 110, behavior: "instant" }));
  await page.waitForTimeout(1500);
  await photo("sites");
  const place = () => cadre.locator("img").evaluate((e) => ({ y: new DOMMatrix(getComputedStyle(e).transform).m42, lue: e.complete && e.naturalWidth > 0 }));
  const avant = await place();
  await cadre.hover();
  await page.waitForTimeout(3500);
  await photo("sites-survol");
  const apres = await place();
  verifier(avant.lue && apres.y < avant.y - 100, `${ou} : la page défile au survol (${Math.round(apres.y - avant.y)} px)`);
  await cadre.click();
  await page.waitForSelector(".page-lue[open] img");
  await page.waitForTimeout(1500);
  await photo("page-lue");
  const defile = await page.locator(".page-lue section").evaluate((e) => (e.scrollTo(0, 1e6), e.scrollTop));
  await page.keyboard.press("Escape");
  const fermee = await page.locator(".page-lue").evaluate((e) => !e.open);
  const revenu = await cadre.evaluate((e) => e === document.activeElement);
  verifier(defile > 1000 && fermee && revenu, `${ou} : la page s'ouvre, se lit et se referme`);
}

async function debordement(page, nom) {
  const r = await page.evaluate(() => {
    const large = document.documentElement.clientWidth;
    const coupables = [...document.querySelectorAll("main *")]
      .filter((e) => {
        const b = e.getBoundingClientRect();
        if (b.width === 0 || b.right <= large + 1) return false;
        for (let p = e.parentElement; p; p = p.parentElement) if (getComputedStyle(p).overflowX !== "visible") return false;
        return true;
      })
      .slice(0, 4)
      .map((e) => `${e.tagName}.${e.className?.baseVal ?? e.className}`);
    return { trop: document.documentElement.scrollWidth - large, coupables };
  });
  verifier(r.trop <= 0, `${nom} : largeur de page (${r.trop} px de trop) ${r.coupables.join(", ")}`);
}

const SECTIONS = {
  ouverture: ".hero",
  couverture: "#couverture",
  atlas: "#atlas",
  ide: "#ide",
  lecture: "#philosophie",
  pourquoi: "#instruction-pourquoi",
  toujours: "#instruction-toujours",
  technologie: "#technologie",
  "tout-ou-rien": "#instruction-tout-ou-rien",
  ensemble: "#instruction-ensemble",
  trio: ".trio",
  comparaison: "#comparaison",
  emplois: "#capacites",
  console: ".atelier-vif",
  moteur: "#architecture",
  applications: "#applications",
  bibliotheques: "#bibliotheques",
  createur: "#createur",
  generations: "#avenir",
  commencer: ".commencer",
  rejoindre: ".rejoindre",
};

// 1. Chaque section, à cinq largeurs, une fois les animations finies.
await Promise.all(
  [[375, 812], [768, 1024], [1024, 768], [1440, 900], [1920, 1080]].map(async ([width, height]) => {
    const page = await ouvrir({ viewport: { width, height }, reducedMotion: "reduce" });
    for (const [nom, choix] of Object.entries(SECTIONS)) {
      const bloc = page.locator(choix).first();
      await bloc.scrollIntoViewIfNeeded();
      await page.waitForTimeout(250);
      await bloc.screenshot({ path: `${DOSSIER}${width}-${nom}.png` });
    }
    await debordement(page, String(width));
    if (width === 375 || width === 1440) {
      const { violations } = await new AxeBuilder({ page }).withTags(["wcag2a", "wcag2aa", "wcag21aa"]).analyze();
      for (const v of violations) fautes.push(`${width} accessibilité ${v.id} : ${v.nodes.slice(0, 5).map((n) => `${n.target.join(" ")} ${n.any[0]?.message ?? ""}`).join(" | ")}`);
    }
    await page.context().close();
  }),
);

// 2. Les interactions, avec les animations.
{
  const page = await ouvrir({ viewport: { width: 1440, height: 900 } });
  const essai = async (nom, faire) => {
    try {
      await faire();
      notes.push(`bon  ${nom}`);
    } catch (e) {
      fautes.push(`${nom} : ${e.message.split("\n")[0]}`);
    }
  };
  const photo = (nom) => page.screenshot({ path: `${DOSSIER}vif-${nom}.png` });
  const texte = (choix, attendu) => page.waitForFunction(([c, a]) => document.querySelector(c)?.textContent.includes(a), [choix, attendu], { timeout: 20000 });
  const curseur = (bloc, nom, valeur) => page.locator(`${bloc} .reglage`, { hasText: nom }).locator("input").fill(String(valeur));

  await page.waitForTimeout(2500);
  await photo("ouverture-debut");
  await essai("ouverture : une ligne citée s'éclaire", () => page.waitForSelector(".citable[data-vive]", { timeout: 25000 }));
  await photo("ouverture-citee");

  await essai("lecture : un particulier à 600 suit la deuxième règle", async () => {
    await page.locator(".face-a-face").scrollIntoViewIfNeeded();
    await page.getByRole("button", { name: "particulier" }).click();
    await curseur(".face-a-face", "montant", 600);
    await texte(".lecture-essai strong", "60");
    await page.waitForSelector(".lecture-regle li:nth-child(2)[data-vive]");
  });
  await essai("bulletin : une avance trop grande est refusée, le net ne bouge pas", async () => {
    await page.locator(".bulletin").scrollIntoViewIfNeeded();
    await curseur(".ensemble", "avance", 200000);
    await texte(".bulletin-refus", "Avance refusée");
    await texte(".bulletin-net strong", "350");
    await photo("bulletin-refus");
    await curseur(".ensemble", "avance", 50000);
    await page.waitForSelector(".bulletin-refus", { state: "detached" });
    await texte(".bulletin-net strong", "300");
  });
  await essai("graphe : le port ne refait que deux formules, puis aucune au-delà de 100", async () => {
    await page.locator(".graphe").scrollIntoViewIfNeeded();
    const donnee = (nom) => page.locator(".graphe-donnee", { hasText: nom });
    await donnee("port").click();
    await texte(".graphe figcaption", "2 formules se refont, 2 gardent");
    await photo("graphe-port");
    for (let i = 0; i < 3; i++) await donnee("prix").click();
    await texte(".graphe figcaption", "toutes");
    await texte(".graphe-formule", "102");
    await donnee("port").click();
    await texte(".graphe figcaption", "rien ne se refait");
  });
  await essai("pourquoi : la remontée se joue puis suit les curseurs", async () => {
    await page.locator(".remontee").scrollIntoViewIfNeeded();
    await page.waitForSelector('.remontee[data-temps="1"]', { timeout: 8000 });
    await photo("pourquoi-execution");
    await page.waitForSelector('.remontee[data-temps="3"]', { timeout: 15000 });
    await curseur(".remontee", "heures", 100);
    await texte(".noeud[data-racine] strong", "972");
    await page.locator(".noeud", { hasText: "brut" }).first().hover();
    await page.waitForTimeout(500);
    await photo("pourquoi-brut");
  });
  await essai("toujours : le total suit, la copie reste", async () => {
    await page.locator(".toujours").scrollIntoViewIfNeeded();
    await curseur(".toujours", "quantité", 10);
    await texte(".mesure[data-lie] strong", "120");
    await texte(".mesure:not([data-lie]) strong", "36");
  });
  await essai("tout ou rien : sans protection, le stock reste faux", async () => {
    await page.locator(".rien").scrollIntoViewIfNeeded();
    await page.getByRole("button", { name: "Sans", exact: true }).click();
    await texte(".moments [aria-current]", "à moitié");
    await texte(".stock [data-moins] strong", "-1");
    await photo("rien-sans");
    await page.getByRole("button", { name: "Avec tout ou rien" }).click();
    await texte(".moments [aria-current]", "redevenu entier");
  });
  await essai("emplois : un essai change la réponse", async () => {
    await page.getByRole("button", { name: "Débutant adulte" }).click();
    await page.getByRole("button", { name: "Loyer plus cher" }).click();
    await texte(".emploi-reponse pre", "moins de 10 %");
  });
  await essai("bibliothèques : chaque domaine montre son résultat", async () => {
    const bloc = page.locator("#bibliotheques");
    await bloc.scrollIntoViewIfNeeded();
    for (const [nom, attendu] of [["Intelligence artificielle", "99.6 %"], ["Données", "3990"], ["Sites web", "Bonjour Awa"], ["Calcul", "12.85"]]) {
      await bloc.getByRole("button", { name: nom }).click();
      await texte("#bibliotheques .produit", attendu);
      await page.waitForTimeout(300);
      await bloc.screenshot({ path: `${DOSSIER}vif-bibliotheques-${nom.split(" ")[0]}.png` });
    }
  });
  await essai("moteur : chaque étape se montre", async () => {
    await page.locator(".moteur").scrollIntoViewIfNeeded();
    for (const i of [0, 1, 2, 3, 4, 5]) {
      await page.locator(".moteur-rail button").nth(i).click();
      await page.waitForSelector(`.moteur[data-etape="${i}"]`);
      await page.waitForTimeout(1000);
      await page.locator(".moteur").screenshot({ path: `${DOSSIER}vif-moteur-${i}.png` });
    }
    await page.locator(".moteur-choix button").nth(2).click();
    await page.waitForSelector('.moteur[data-etape="5"]', { timeout: 20000 }).catch(async (e) => {
      const vu = await page.evaluate(() => `étape ${document.querySelector(".moteur").dataset.etape}, choix ${[...document.querySelectorAll(".moteur-choix button")].map((b) => b.ariaPressed)}, épinglé ${!!document.querySelector(".moteur-piste[data-epingle]")}, page à ${Math.round(scrollY)}`);
      throw new Error(`${e.message.split("\n")[0]} (${vu})`);
    });
  });
  await essai("générations : une version filtre les réalisations", async () => {
    await page.locator(".trajectoires").scrollIntoViewIfNeeded();
    await page.locator(".trajet-nom").nth(2).click();
    await page.waitForTimeout(500);
    await page.locator("#avenir").screenshot({ path: `${DOSSIER}vif-generations-innovation.png` });
    await page.locator(".trajet[data-choisi] .etape button").first().click();
    await texte(".trajectoire h4", "Publié dans la");
  });
  await essai("ouverture : la chaîne du moteur compte les jetons", () => page.waitForFunction(() => /[1-9][0-9]* trouvés/.test(document.querySelector(".chaine")?.textContent ?? ""), null, { timeout: 20000 }));
  await essai("chapitres : « Essayer » mène à la console", async () => {
    await page.setViewportSize({ width: 1600, height: 900 });
    await page.getByRole("navigation", { name: "Chapitres de la page" }).locator('a[href="#essayer"]').click();
    await page.waitForSelector('.recit a[href="#essayer"][aria-current]', { timeout: 8000 });
  });
  await essai("console : résultat, jetons, arbre et ligne fautive", async () => {
    const bloc = page.locator("#essayer .console");
    await bloc.scrollIntoViewIfNeeded();
    await bloc.locator("textarea").fill("a = 2\nb = a * (3 + 4)\nafficher(b)");
    await bloc.getByRole("button", { name: /Exécuter/ }).click();
    await texte("#essayer .console-sortie", "14");
    await texte("#essayer .console-etat", "instructions");
    await bloc.getByRole("button", { name: "Jetons" }).click();
    await page.waitForSelector("#essayer .jetons li");
    await bloc.getByRole("button", { name: "Arbre" }).click();
    await page.waitForSelector("#essayer .arbres li li");
    await page.waitForTimeout(900);
    await page.screenshot({ path: `${DOSSIER}vif-console-arbre.png` });
    await bloc.locator("textarea").fill("a = 1\nafficher(a / 0)");
    await bloc.getByRole("button", { name: /Exécuter/ }).click();
    await page.waitForSelector("#essayer .marge li:nth-child(2)[data-faute]");
  });
  await essai("applications : chaque métier a sa mise en scène", async () => {
    const bloc = page.locator("#capacites");
    await bloc.scrollIntoViewIfNeeded();
    for (const [nom, choix] of [["Élève", ".courbe"], ["Enseignant", ".passages i"], ["Débutant adulte", ".barres li"], ["Développeur", ".barres li"], ["Entreprise", ".regle-cas li"]]) {
      await bloc.getByRole("button", { name: nom, exact: true }).click();
      await bloc.locator(`.emploi-scene ${choix}`).first().waitFor({ timeout: 15000 });
      await page.waitForTimeout(1400);
      await bloc.locator(".emploi").screenshot({ path: `${DOSSIER}vif-metier-${nom.split(" ")[0]}.png` });
    }
  });
  await essai("couverture : chaque chapitre remplace le précédent", async () => {
    const place = await page.locator(".couv").evaluate((e) => ({ haut: e.getBoundingClientRect().top + scrollY, long: e.offsetHeight - innerHeight }));
    for (let i = 0; i < 6; i++) {
      await page.evaluate((y) => scrollTo({ top: y, behavior: "instant" }), place.haut + place.long * ((i + 0.55) / 6));
      await page.waitForTimeout(700);
      await photo(`couverture-${i + 1}`);
      const vu = await page.evaluate(() => [...document.querySelectorAll(".couv-dit")].map((e) => Number(getComputedStyle(e).opacity) > 0.9));
      if (vu.filter(Boolean).length !== 1 || !vu[i]) throw new Error(`chapitre ${i + 1} : ${vu}`);
    }
    await page.evaluate((y) => scrollTo({ top: y, behavior: "instant" }), place.haut + place.long * (3 / 6));
    await page.waitForTimeout(500);
    await photo("couverture-passage");
  });
  await essai("atlas : la maquette change d'heure, une page défile puis s'ouvre", async () => {
    await page.locator("#atlas .relief").scrollIntoViewIfNeeded();
    await page.waitForSelector("#atlas .relief[data-vif] atlas-scene", { timeout: 20000 });
    await page.waitForTimeout(2500);
    await photo("atlas-soir");
    await page.locator("#atlas .relief-choix button", { hasText: "21 h" }).click();
    await page.waitForTimeout(4000);
    await photo("atlas-nuit");
    await sitesEntiers(page, "#atlas", (nom) => photo(`atlas-${nom}`));
  });
  await essai("ide : les deux fenêtres se posent", async () => {
    await page.locator(".ide-scene").evaluate((e) => scrollTo({ top: e.getBoundingClientRect().top + scrollY - 60, behavior: "instant" }));
    await page.waitForTimeout(900);
    await photo("ide");
  });
  await essai("téléchargement : sept fichiers proposés", async () => {
    if ((await page.locator(".systeme li a[download]").count()) !== 7) throw new Error("il n'y a pas sept fichiers");
  });
  await essai("ancres : chaque lien interne a sa cible", async () => {
    const perdues = await page.evaluate(() => [...document.querySelectorAll('a[href^="#"]')].map((a) => a.getAttribute("href").slice(1)).filter((id) => id && !document.getElementById(id)));
    if (perdues.length) throw new Error(perdues.join(", "));
  });
  await essai("clavier : le nœud ciblé se voit", async () => {
    await page.locator(".noeud").nth(1).focus();
    await texte(".remontee-phrase", "ligne");
  });
  await page.context().close();
}

// 2 bis. La page d'Atlas, avec ses scènes et ses sites qui se superposent.
{
  const page = await ouvrir({ viewport: { width: 1440, height: 900 } }, "/atlas");
  await page.waitForSelector(".atlas-ciel .relief[data-vif]", { timeout: 20000 });
  await page.waitForTimeout(3000);
  await page.screenshot({ path: `${DOSSIER}vif-page-atlas-ciel.png` });
  await page.locator(".atlas-ciel .relief-choix button", { hasText: "Saturne" }).click();
  await page.waitForTimeout(4000);
  await page.screenshot({ path: `${DOSSIER}vif-page-atlas-saturne.png` });
  for (const nom of ["radio", "quartier"]) {
    await page.locator(`.atlas-${nom}`).evaluate((e) => scrollTo({ top: e.getBoundingClientRect().top + scrollY, behavior: "instant" }));
    await page.waitForSelector(`.atlas-${nom} .relief[data-vif]`, { timeout: 20000 });
    await page.waitForTimeout(3000);
    await page.screenshot({ path: `${DOSSIER}vif-page-atlas-${nom}.png` });
  }
  await sitesEntiers(page, "#sites", (nom) => page.screenshot({ path: `${DOSSIER}vif-page-atlas-${nom}.png` }));
  await page.locator("#sites li").nth(3).evaluate((e) => scrollTo({ top: e.getBoundingClientRect().top + scrollY - 110, behavior: "instant" }));
  await page.waitForTimeout(1500);
  await page.screenshot({ path: `${DOSSIER}vif-page-atlas-sites-suite.png` });
  const { violations } = await new AxeBuilder({ page }).withTags(["wcag2a", "wcag2aa", "wcag21aa"]).analyze();
  for (const v of violations) fautes.push(`/atlas accessibilité ${v.id} : ${v.nodes.slice(0, 5).map((n) => `${n.target.join(" ")} ${n.any[0]?.message ?? ""}`).join(" | ")}`);
  await page.context().close();
  const mobile = await ouvrir({ viewport: { width: 390, height: 844 }, reducedMotion: "reduce" }, "/atlas");
  await mobile.waitForSelector(".atlas-ciel .relief[data-vif]", { timeout: 20000 });
  await mobile.waitForTimeout(1500);
  await mobile.screenshot({ path: `${DOSSIER}390-atlas.png` });
  for (const nom of ["radio", "quartier"]) {
    await mobile.locator(`.atlas-${nom}`).scrollIntoViewIfNeeded();
    await mobile.waitForTimeout(2500);
    await mobile.locator(`.atlas-${nom}`).screenshot({ path: `${DOSSIER}390-atlas-${nom}.png` });
  }
  await mobile.locator("#sites li").nth(1).evaluate((e) => scrollTo({ top: e.getBoundingClientRect().top + scrollY - 110, behavior: "instant" }));
  await mobile.waitForTimeout(1500);
  await mobile.screenshot({ path: `${DOSSIER}390-atlas-sites.png` });
  await mobile.locator("#sites li button").nth(1).click();
  await mobile.waitForTimeout(1500);
  await mobile.screenshot({ path: `${DOSSIER}390-atlas-page-lue.png` });
  await mobile.keyboard.press("Escape");
  await debordement(mobile, "390/atlas");
  await mobile.setViewportSize({ width: 768, height: 1024 });
  await mobile.locator("#sites").screenshot({ path: `${DOSSIER}768-atlas-sites.png` });
  await debordement(mobile, "768/atlas");
  await mobile.context().close();
}

// 3. Sans script, la page dit déjà tout ; les autres pages tiennent toujours.
{
  const page = await ouvrir({ viewport: { width: 1440, height: 900 }, javaScriptEnabled: false });
  verifier((await page.locator(".noeud[data-vu]").count()) === 5, "sans script : les cinq valeurs de la paie sont là");
  verifier((await page.locator("h1").count()) === 1, "un seul titre principal");
  await page.context().close();
}
// Le traducteur : un clic, puis le programme obtenu s'exécute.
for (const width of [1440, 390]) {
  const page = await ouvrir({ viewport: { width, height: 900 } }, "/docs/depuis-python");
  const bloc = page.locator(".traduire-python");
  await bloc.getByRole("button", { name: "Traduire en Feron" }).click();
  const sortie = bloc.locator(".console-sortie");
  await sortie.getByText("Total : 11.2").waitFor({ timeout: 20000 }).catch(() => {});
  const vu = await sortie.innerText().catch(() => "rien");
  verifier(vu.includes("Total : 11.2"), `${width} traducteur : ${vu}`);
  await debordement(page, `${width} traducteur`);
  await bloc.screenshot({ path: `${DOSSIER}${width}-traducteur.png` });
  await bloc.locator("textarea").first().fill("def f():\n    yield 1\n");
  await bloc.getByRole("button", { name: "Traduire en Feron" }).click();
  await bloc.getByText("Ligne 2").first().waitFor({ timeout: 20000 }).catch(() => {});
  verifier((await bloc.innerText()).includes("yield"), `${width} traducteur : ce qui reste est nommé`);
  await bloc.screenshot({ path: `${DOSSIER}${width}-traducteur-reste.png` });
  await page.context().close();
}

for (const chemin of ["/telecharger", "/console", "/docs", "/docs/feuille-de-route", "/docs/version-0-14", "/docs/version-0-15", "/docs/version-0-16", "/docs/depuis-python", "/docs/commandes", "/docs/pourquoi", "/docs/atlas", "/docs/autres-langages", "/docs/ide", "/pourquoi", "/technologie", "/atelier", "/exemples", "/visite", "/construire"]) {
  const page = await ouvrir({ viewport: { width: 375, height: 812 } }, chemin);
  verifier((await page.locator("h1").count()) >= 1, `${chemin} s'ouvre`);
  await debordement(page, chemin);
  await page.context().close();
}
await navigateur.close();

const bilan = [`${fautes.length} faute(s)`, ...fautes.map((f) => `FAUTE ${f}`), ...notes].join("\n");
writeFileSync(`${DOSSIER}bilan.txt`, bilan);
console.log(bilan);
process.exitCode = fautes.length ? 1 : 0;
