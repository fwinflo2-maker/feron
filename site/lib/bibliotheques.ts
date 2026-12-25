import donnees from "@/contenu/bibliotheques.json";
import { A_RELIER, AVEC, EXCEPTIONS, LICENCES, REMARQUES, ROLES } from "./bibliotheques-textes";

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
  /** Pourquoi elle n'est pas approuvée. */
  exception?: string;
  remarque?: string;
};

/** Les domaines et leurs bibliothèques. */
export const DOMAINES: { domaine: string; liste: Bibliotheque[] }[] = donnees.map(({ domaine, liste }) => ({
  domaine,
  liste: liste.map((b) => ({
    ...b,
    role: ROLES[b.nom],
    licence: LICENCES[b.nom],
    relier: A_RELIER.has(b.nom),
    avec: AVEC[b.nom],
    exception: EXCEPTIONS[b.nom],
    remarque: REMARQUES[b.nom],
  })),
}));

export const NOMBRE_BIBLIOTHEQUES = DOMAINES.reduce((n, d) => n + d.liste.length, 0);
export const NOMBRE_APPROUVEES = NOMBRE_BIBLIOTHEQUES - Object.keys(EXCEPTIONS).length;
