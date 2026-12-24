import { simplifier } from "./ancres.ts";

/** Une partie de page : d'un titre au suivant. */
export type Partie = { href: string; page: string; titre: string; texte: string };
export type Resultat = Partie & { extrait: [texte: string, trouve: boolean][] };

type Prete = Partie & { p: string; t: string; x: string };

export const preparer = (parties: Partie[]): Prete[] =>
  parties.map((a) => ({ ...a, p: simplifier(a.page), t: simplifier(a.titre), x: simplifier(a.texte) }));

// Ces mots sont dans toutes les pages : ils ne distinguent rien.
const VIDES = new Set("a au aux avec ce comment d dans de des du en est et faire l la le les on ou par pour que qu quoi sur un une".split(" "));

/** Points d'un mot dans un texte : le mot entier vaut plus que son début, et son début plus que son milieu. */
function points(texte: string, mot: string): number {
  let mieux = 0;
  for (let i = texte.indexOf(mot); i >= 0 && mieux < 3; i = texte.indexOf(mot, i + 1)) {
    const lettre = (c: string | undefined) => c !== undefined && /[a-z0-9_]/.test(c);
    const debut = !lettre(texte[i - 1]);
    mieux = Math.max(mieux, debut ? (lettre(texte[i + mot.length]) ? 2 : 3) : mot.length > 2 ? 0.5 : 0);
  }
  return mieux;
}

/** Les parties qui contiennent tous les mots, les plus proches d'abord. */
export function chercher(parties: Prete[], demande: string, combien = 12): Resultat[] {
  const tous = simplifier(demande).split(/[^a-z0-9_]+/).filter(Boolean);
  const utiles = tous.filter((m) => !VIDES.has(m));
  const mots = utiles.length ? utiles : tous;
  if (!mots.length) return [];
  const phrase = mots.join(" ");
  const notes: [number, Prete][] = [];
  for (const a of parties) {
    let note = 0;
    for (const m of mots) {
      const n = points(a.t, m) * 8 + points(a.p, m) * 5 + points(a.x, m);
      if (!n) {
        note = 0;
        break;
      }
      note += n;
    }
    if (!note) continue;
    if (a.t === phrase || a.p === phrase) note += 30;
    // À égalité, le début d'une page passe avant ses parties.
    if (a.titre === a.page) note += 4;
    notes.push([note, a]);
  }
  notes.sort((a, b) => b[0] - a[0]);
  return notes.slice(0, combien).map(([, a]) => ({ href: a.href, page: a.page, titre: a.titre, texte: a.texte, extrait: extraire(a, mots) }));
}

/** Un passage autour du premier mot trouvé, découpé pour montrer les mots. */
function extraire(a: Prete, mots: string[]): Resultat["extrait"] {
  // `simplifier` garde le nombre de lettres, sauf pour « œ » : on montre alors le début.
  const aligne = a.x.length === a.texte.length;
  const places = aligne ? mots.map((m) => a.x.indexOf(m)).filter((i) => i >= 0) : [];
  let debut = Math.max(0, Math.min(...(places.length ? places : [0])) - 40);
  if (debut) debut = a.texte.indexOf(" ", debut) + 1;
  const fin = Math.min(a.texte.length, debut + 150);
  const morceaux: Resultat["extrait"] = [];
  let i = debut;
  while (aligne && i < fin) {
    const suite = mots.map((m) => [a.x.indexOf(m, i), m.length]).filter(([p]) => p >= 0 && p < fin).sort((x, y) => x[0] - y[0] || y[1] - x[1])[0];
    if (!suite) break;
    if (suite[0] > i) morceaux.push([a.texte.slice(i, suite[0]), false]);
    morceaux.push([a.texte.slice(suite[0], suite[0] + suite[1]), true]);
    i = suite[0] + suite[1];
  }
  if (i < fin) morceaux.push([a.texte.slice(i, fin), false]);
  if (debut) morceaux.unshift(["… ", false]);
  if (fin < a.texte.length) morceaux.push([" …", false]);
  return morceaux;
}
