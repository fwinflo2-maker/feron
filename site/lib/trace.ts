// La réponse de `pourquoi`, relue ligne par ligne. Rien n'est recalculé ici :
// valeurs, lignes et formules sont celles que l'interpréteur a écrites.

export type Trace = {
  nom: string;
  valeur: string;
  ligne: number;
  formule?: string;
  /** Une condition qui a décidé du chemin suivi. */
  condition?: boolean;
  causes: Trace[];
};

const VALEUR = /^(.+?)\s(?:vaut|valait)\s(.+?)(?:, valeur donnée)?, ligne (\d+)(?:\s?:\s(.*))?$/u;
const CONDITION = /^car «\s?(.+?)\s?» est (vrai|faux), ligne (\d+)/u;

export function lireTrace(reponse: string): Trace | undefined {
  const pile: Trace[] = [];
  for (const brute of reponse.split("\n")) {
    const marge = brute.match(/^[\s│├└─]*/u)![0];
    const texte = brute.slice(marge.length).trimEnd();
    const c = texte.match(CONDITION);
    const v = c ? null : texte.match(VALEUR);
    if (!c && !v) continue;
    const trace: Trace = c
      ? { nom: c[1], valeur: c[2], ligne: Number(c[3]), condition: true, causes: [] }
      : { nom: v![1], valeur: v![2], ligne: Number(v![3]), formule: v![4], causes: [] };
    const profondeur = Math.round(marge.length / 3);
    pile.length = Math.min(pile.length, profondeur);
    pile.at(-1)?.causes.push(trace);
    pile.push(trace);
  }
  return pile[0];
}

/** La trace et toutes ses causes, dans l'ordre où Feron les donne. */
export const aplatir = (t: Trace): Trace[] => [t, ...t.causes.flatMap(aplatir)];
