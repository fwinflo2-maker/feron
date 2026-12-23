import type { ReactNode } from "react";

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
  /(#.*)|((?<![\p{L}\p{N}_])[fFrR]{0,2}(?:"""[\s\S]*?(?:"""|$)|"(?:\\.|[^"\\\n])*"?|'(?:\\.|[^'\\\n])*'?))|(\d[\d_]*(?:\.\d+)?(?:[eE][+-]?\d+)?)|(tant[ \t]+que(?![\p{L}\p{N}_])|tout[ \t]+ou[ \t]+rien(?=[ \t]*:)|[\p{L}_][\p{L}\p{N}_]*)/gu;

function ouvreInstruction(code: string, debut: number, mot: string) {
  const ligne = code.slice(code.lastIndexOf("\n", debut - 1) + 1, debut);
  return ligne.trim() === "" && !/^\s*(=|\.|\[|,|\()/.test(code.slice(debut + mot.length));
}

/** Découpe le code en éléments colorés ; le texte est rendu tel quel. */
export function colorer(code: string, langue: Langue): ReactNode[] {
  if (langue === "texte") return [code];
  const mots = new Set(MOTS[langue].split(" "));
  const rendu: ReactNode[] = [];
  let fin = 0;
  for (const m of code.matchAll(MORCEAUX)) {
    const [texte, commentaire, chaine, nombre] = m;
    const classe = commentaire
      ? "c-com"
      : chaine
        ? "c-txt"
        : nombre
          ? "c-num"
          : mots.has(texte) ||
              /^(tant|tout)\s/.test(texte) ||
              (langue === "feron" && EN_TETE.has(texte) && ouvreInstruction(code, m.index, texte)) ||
              (langue === "feron" && texte === "attendre" && /^ +[\p{L}_]/u.test(code.slice(m.index + texte.length)))
            ? "c-mot"
            : FONCTIONS.has(texte) && code[m.index + texte.length] === "("
              ? "c-fon"
              : undefined;
    if (!classe) continue;
    rendu.push(code.slice(fin, m.index));
    rendu.push(
      <span key={m.index} className={classe}>
        {texte}
      </span>,
    );
    fin = m.index + texte.length;
  }
  rendu.push(code.slice(fin));
  return rendu;
}

export function Code({
  children,
  langue = "feron",
  titre,
}: {
  children: string;
  langue?: Langue;
  titre?: string;
}) {
  return (
    <figure className="code">
      {titre && <figcaption>{titre}</figcaption>}
      <pre tabIndex={0}>
        <code>{colorer(children, langue)}</code>
      </pre>
    </figure>
  );
}
