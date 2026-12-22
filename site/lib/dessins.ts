// Les dessins de l'accueil : de vrais programmes Feron. Chacun affiche des
// lignes « longueur virage » que la page relie d'un trait de lumière.

export type Reglage = { nom: string; min: number; max: number; pas: number; valeur: number };

export type Dessin = {
  id: string;
  nom: string;
  /** Une courbe qui peut tourner sur elle-même sans perdre son sens. */
  tourne: boolean;
  reglages: Reglage[];
  /** Le programme ; `{nom}` marque la place d'un nombre réglable. */
  modele: string;
};

const TRACER = `# Avancer d'un pas, puis tourner.
fonction tracer(pas, virage):
    afficher(pas, virage)
`;

export const DESSINS: Dessin[] = [
  {
    id: "spirale",
    nom: "Spirale",
    tourne: true,
    reglages: [
      { nom: "angle", min: 30, max: 179, pas: 1, valeur: 121 },
      { nom: "traits", min: 40, max: 420, pas: 1, valeur: 260 },
    ],
    modele: `pour i dans intervalle({traits}):
    tracer(i, {angle})`,
  },
  {
    id: "rosace",
    nom: "Rosace",
    tourne: true,
    reglages: [
      { nom: "pétales", min: 3, max: 48, pas: 1, valeur: 18 },
      { nom: "côtés", min: 3, max: 48, pas: 1, valeur: 36 },
    ],
    modele: `pour p dans intervalle({pétales}):
    pour c dans intervalle({côtés}):
        tracer(360 / {côtés}, 360 / {côtés})
    tracer(0, 360 / {pétales})`,
  },
  {
    id: "arbre",
    nom: "Arbre",
    tourne: false,
    reglages: [
      { nom: "angle", min: 5, max: 90, pas: 1, valeur: 24 },
      { nom: "rapport", min: 0.6, max: 0.8, pas: 0.01, valeur: 0.75 },
      { nom: "étages", min: 2, max: 10, pas: 1, valeur: 9 },
    ],
    modele: `fonction branche(taille, étage):
    si étage > 0:
        tracer(taille, -{angle})
        branche(taille * {rapport}, étage - 1)
        tracer(0, 2 * {angle})
        branche(taille * {rapport}, étage - 1)
        tracer(0, -{angle})
        tracer(-taille, 0)

branche(100, {étages})`,
  },
  {
    id: "flocon",
    nom: "Flocon",
    tourne: true,
    reglages: [
      { nom: "branches", min: 3, max: 9, pas: 1, valeur: 3 },
      { nom: "finesse", min: 0, max: 4, pas: 1, valeur: 4 },
    ],
    modele: `fonction bord(taille, n):
    si n == 0:
        tracer(taille, 0)
    sinon:
        bord(taille / 3, n - 1)
        tracer(0, -60)
        bord(taille / 3, n - 1)
        tracer(0, 120)
        bord(taille / 3, n - 1)
        tracer(0, -60)
        bord(taille / 3, n - 1)

pour i dans intervalle({branches}):
    bord(300, {finesse})
    tracer(0, 360 / {branches})`,
  },
];

export const ecrireNombre = (v: number, pas: number) => (pas < 1 ? v.toFixed(2) : String(v));

/** Le programme affiché, avec les valeurs du moment. */
export const programme = (d: Dessin, valeurs: number[]) =>
  d.reglages.reduce(
    (texte, r, i) => texte.replaceAll(`{${r.nom}}`, ecrireNombre(valeurs[i], r.pas)),
    d.modele,
  );

export const source = (d: Dessin, valeurs: number[]) => `${TRACER}\n${programme(d, valeurs)}`;
