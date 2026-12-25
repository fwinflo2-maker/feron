import donnees from "@/contenu/bibliotheques.json";
import { A_RELIER, AVEC, EXCEPTIONS, LICENCES, ROLES } from "./bibliotheques-textes";

export { ESSAI_TERMINE } from "./bibliotheques-textes";

export type Bibliotheque = {
  /** Ce qui suit « feron installer ». */
  nom: string;
  /** Ce qui suit « importer ». */
  module: string;
  code: string;
  sortie: string;
  role: string;
  licence?: string;
  relier: boolean;
  avec?: string;
};

const retirees = new Set(EXCEPTIONS);

/** Les domaines et leurs bibliothèques, sans celles qui ont échoué à l'essai. */
export const DOMAINES: { domaine: string; liste: Bibliotheque[] }[] = donnees
  .map(({ domaine, liste }) => ({
    domaine,
    liste: liste
      .filter((b) => !retirees.has(b.nom))
      .map((b) => ({ ...b, role: ROLES[b.nom], licence: LICENCES[b.nom], relier: A_RELIER.has(b.nom), avec: AVEC[b.nom] })),
  }))
  .filter((d) => d.liste.length > 0);

export const NOMBRE_BIBLIOTHEQUES = DOMAINES.reduce((n, d) => n + d.liste.length, 0);
