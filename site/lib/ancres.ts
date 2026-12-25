/** Minuscules, sans accents : « Écrire » et « ecrire » se valent. */
export const simplifier = (t: string) =>
  t
    .normalize("NFD")
    .replace(/[\u0300-\u036f]/g, "")
    .replace(/œ/gi, "oe")
    .replace(/’/g, "'")
    .toLowerCase();

/** Les mots d'un texte, chacun précédé d'une espace : « d'images » donne « d images ». */
export const enMots = (t: string) => ` ${simplifier(t).replace(/[^a-z0-9]+/g, " ").trim()}`;

/** Adresses des titres d'une page, dans l'ordre ; deux titres égaux restent distincts. */
export function ancres(titres: string[]): string[] {
  const vus = new Map<string, number>();
  return titres.map((t) => {
    const base = simplifier(t).replace(/[^a-z0-9]+/g, "-").replace(/^-|-$/g, "") || "partie";
    const n = (vus.get(base) ?? 0) + 1;
    vus.set(base, n);
    return n === 1 ? base : `${base}-${n}`;
  });
}
