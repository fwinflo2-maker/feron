// Le découpage du code en couleurs, sans rien qui dépende de la page : les essais
// de l'extension VS Code comparent ses couleurs à celles-ci.

export type Langue = "feron" | "python" | "texte";

const MOTS = {
  feron:
    "si sinon pour dans arrêter continuer fonction retourner importer comme depuis essayer sauf vrai faux rien et ou non",
  python:
    "if elif else for in while break continue def return import as from try except finally with class lambda del raise async await True False None and or not",
};
// Ces mots ne sont réservés qu'en tête d'instruction : `classe = 3` reste permis.
const EN_TETE = new Set("classe avec finalement supprimer asynchrone toujours pourquoi renvoyer rattraper enfin interface attribut constructeur constante fiche exige".split(" "));
const FONCTIONS = new Set(
  (
    "print afficher demander longueur type entier décimal exact texte booléen liste tuple intervalle minimum maximum somme " +
    "arrondir absolu échouer dictionnaire trier énumérer associer est_un parent ouvrir quitter"
  ).split(" "),
);
const MORCEAUX =
  /(#.*)|((?<![\p{L}\p{N}_])[fFrR]{0,2}(?:"""[\s\S]*?(?:"""|(?![\s\S]))|"(?:\\.|[^"\\\n])*"?|'(?:\\.|[^'\\\n])*'?))|(\d[\d_]*(?:\.\d+)?(?:[eE][+-]?\d+)?)|(tant[ \t]+que(?![\p{L}\p{N}_])|tout[ \t]+ou[ \t]+rien(?=[ \t]*:)|parce[ \t]+que(?![\p{L}\p{N}_])|(?<=^[ \t]*pourquoi [^\n]*)en[ \t]+(?:clair|données)(?![\p{L}\p{N}_])|[\p{L}_][\p{L}\p{N}_]*)/gmu;

function ouvreInstruction(code: string, debut: number, mot: string) {
  const ligne = code.slice(code.lastIndexOf("\n", debut - 1) + 1, debut);
  return ligne.trim() === "" && !/^\s*(=|\.|\[|,|\()/.test(code.slice(debut + mot.length));
}

export type Classe = "c-com" | "c-txt" | "c-num" | "c-mot" | "c-fon";

/** Les morceaux colorés, dans l'ordre : leur place, leur texte, leur couleur. */
export function morceaux(code: string, langue: Exclude<Langue, "texte">) {
  const mots = new Set(MOTS[langue].split(" "));
  const trouves: { ou: number; texte: string; classe: Classe }[] = [];
  for (const m of code.matchAll(MORCEAUX)) {
    const [texte, commentaire, chaine, nombre] = m;
    const classe = commentaire
      ? "c-com"
      : chaine
        ? "c-txt"
        : nombre
          ? "c-num"
          : mots.has(texte) ||
              /^(tant|tout|parce|en)\s/.test(texte) ||
              (langue === "feron" && EN_TETE.has(texte) && ouvreInstruction(code, m.index, texte)) ||
              (langue === "feron" && texte === "attendre" && /^ +[\p{L}_]/u.test(code.slice(m.index + texte.length)))
            ? "c-mot"
            : FONCTIONS.has(texte) && code[m.index + texte.length] === "("
              ? "c-fon"
              : undefined;
    if (classe) trouves.push({ ou: m.index, texte, classe });
  }
  return trouves;
}
