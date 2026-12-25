// Les cas d'emploi de l'accueil : un problème, un programme des exemples, et
// des essais qui changent vraiment une ligne de ce programme.
import { EXEMPLES, PUBLICS } from "./exemples";

type Mise = { probleme: string; interet: string; essais: [nom: string, de: string, vers: string][] };

const MISES: Record<string, Mise> = {
  eleve: {
    probleme: "J'ai trouvé 2 et 3 pour x²\u00a0-\u00a05x\u00a0+\u00a06\u00a0=\u00a00. Est-ce juste ?",
    interet: "La fonction s'écrit comme la formule du cours. Quand il n'y a pas de solution, la liste est vide.",
    essais: [
      ["x² - 5x + 6", "", ""],
      ["x² - 7x + 12", `"x² - 5x + 6 :", solutions(1, -5, 6)`, `"x² - 7x + 12 :", solutions(1, -7, 12)`],
      ["x² + 2x - 8", `"x² - 5x + 6 :", solutions(1, -5, 6)`, `"x² + 2x - 8 :", solutions(1, 2, -8)`],
    ],
  },
  enseignant: {
    probleme: "Comment montrer un tri à des élèves qui n'ont jamais programmé ?",
    interet: "Les élèves lisent l'algorithme avec les mots du cours et voient la liste changer à chaque passage.",
    essais: [
      ["Quatre valeurs", "", ""],
      ["À l'envers", "[5, 2, 4, 1]", "[9, 7, 5, 3, 1]"],
      ["Déjà triée", "[5, 2, 4, 1]", "[1, 2, 4, 5]"],
    ],
  },
  debutant: {
    probleme: "Que restera-t-il à la fin du mois, une fois tout payé ?",
    interet: "Remplacez les montants par les vôtres : c'est un premier programme, et il sert déjà.",
    essais: [
      ["Ce mois-ci", "", ""],
      ["Loyer plus cher", `"loyer": 60000`, `"loyer": 75000`],
      ["Sans l'école", `, "école": 25000`, ""],
    ],
  },
  developpeur: {
    probleme: "Quelle page du site tombe en panne le plus souvent ?",
    interet: "Un dictionnaire, un tri par clé, une fonction anonyme : les outils habituels, avec des mots français.",
    essais: [
      ["Ce matin", "", ""],
      ["L'accueil aussi", "10:02 OK accueil", "10:02 ERREUR accueil"],
      ["Paiement réparé", "10:03 ERREUR paiement", "10:03 OK paiement"],
    ],
  },
  entreprise: {
    probleme: "Le programme applique-t-il bien la règle que nous avons écrite ?",
    interet: "Le service commercial compare la règle à son document, phrase par phrase, sans savoir programmer.",
    essais: [
      ["Seuil à 100 000", "", ""],
      ["Seuil à 30 000", "montant >= 100000", "montant >= 30000"],
    ],
  },
};

/** Les programmes à exécuter ; un essai qui ne change rien arrête la construction. */
export const EMPLOIS = PUBLICS.map((p) => {
  const base = EXEMPLES.flatMap((g) => g.exemples).find((e) => e.id === p.exemple)?.code;
  const mise = MISES[p.id];
  if (!base || !mise) throw new Error(`Cas d'emploi incomplet : ${p.id}`);
  return {
    id: p.id,
    qui: p.qui,
    cas: p.cas,
    probleme: mise.probleme,
    interet: mise.interet,
    essais: mise.essais.map(([nom, de, vers]) => {
      if (de && !base.includes(de)) throw new Error(`« ${de} » n'est plus dans l'exemple ${p.exemple}`);
      return { nom, code: de ? base.replaceAll(de, vers) : base };
    }),
  };
});
