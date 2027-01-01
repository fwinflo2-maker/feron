import { DEPOT, DOCS } from "./site";

/** Une destination ; `dit` décrit celles que l'index de la documentation ne connaît pas. */
export type Lieu = { href: string; titre: string; dit?: string };

/** Pages de la documentation, avec leur titre du sommaire ; une page retirée disparaît aussi d'ici. */
const docs = (...noms: string[]): Lieu[] =>
  noms.flatMap((nom) => DOCS.filter((d) => d.href === `/docs/${nom}`).map(({ href, titre }) => ({ href, titre })));

/** La carte du site, par besoin. L'invite la montre en entier. */
export const CARTE: { besoin: string; lieux: Lieu[] }[] = [
  {
    besoin: "Découvrir",
    lieux: [
      { href: "/decouvrir", titre: "L'identité de Feron", dit: "Des mots français, un moteur à lui et trois instructions pour suivre, annuler et expliquer." },
      { href: "/pourquoi", titre: "Pourquoi Feron", dit: "Un langage en français qui montre son calcul : pour qui, et ce que Rust apporte." },
      { href: "/visite", titre: "Visite guidée", dit: "Apprendre le langage leçon par leçon, avec des programmes à exécuter." },
      { href: "/exemples", titre: "Exemples", dit: "Des programmes à exécuter et à modifier : boutique, facture, bulletin, algorithmes, textes." },
      ...docs("premier-projet", "comparaison", "faq"),
    ],
  },
  {
    besoin: "Construire",
    lieux: [
      { href: "/atlas", titre: "Atlas, sites web et 3D", dit: "Atlas, le cadre web de Feron : des pages, des composants vivants et des scènes 3D écrits en français." },
      { href: "/docs/ide", titre: "Feron IDE" },
      { href: "/construire", titre: "Projets et outils", dit: "Créer, vérifier et partager un projet, et l'état réel des outils." },
      { href: "/telecharger", titre: "Télécharger Feron", dit: "Installer Feron sur Windows, macOS ou Linux, avec Python compris." },
      { href: "/console", titre: "Console", dit: "Écrire et exécuter un programme dans le navigateur, puis le partager par un lien." },
      ...docs("projets", "commandes", "python", "autres-langages"),
    ],
  },
  {
    besoin: "Vérifier un détail",
    lieux: [
      { href: "/docs", titre: "Toute la documentation" },
      ...docs("mots-cles", "fonctions-fournies", "erreurs", "grammaire", "glossaire"),
    ],
  },
  {
    besoin: "Technologie",
    lieux: [
      { href: "/technologie", titre: "L'état du moteur", dit: "Le moteur axe par axe : ce qui fonctionne, ce qui avance et ce qui est à l'étude." },
      { href: "/atelier", titre: "Atelier", dit: "Un calcul découpé, organisé en arbre, puis résolu sous vos yeux." },
      ...docs("architecture", "mesures", "vision", "feuille-de-route", "nouveautes"),
      { href: "/#createur", titre: "Créateur", dit: "Winamou Florent, l'auteur de Feron." },
      { href: DEPOT, titre: "Code source sur GitHub", dit: "Le code de Feron, libre, sous licence MIT." },
      { href: `${DEPOT}/issues`, titre: "Signaler un problème", dit: "Un bug dans Feron, une erreur sur le site ? C'est ici." },
    ],
  },
];
