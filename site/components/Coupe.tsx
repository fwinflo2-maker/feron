import type { CSSProperties, ReactNode } from "react";
import type { Arbre, Resultat } from "@/lib/feron";
import { colorer } from "./Code";

// La coupe de l'interpréteur : une instruction, et ce que chaque étape en
// fait. Jetons, arbre et valeurs sont ceux que Feron a donnés.

function dessiner(arbre: Arbre): string {
  const suite = (enfants: Arbre[], marge: string): string =>
    enfants
      .map((e, i) => {
        const dernier = i === enfants.length - 1;
        return `\n${marge}${dernier ? "└─ " : "├─ "}${e.l}${suite(e.e, marge + (dernier ? "   " : "│  "))}`;
      })
      .join("");
  return arbre.l + suite(arbre.e, "");
}

export function Coupe({
  source,
  resultat,
  calculs,
  valeur,
  poids,
}: {
  source: string;
  resultat: Resultat;
  /** Chaque calcul, dans l'ordre de l'évaluateur, avec sa valeur. */
  calculs: [string, string][];
  valeur: string;
  poids: number;
}) {
  const jetons = (resultat.jetons ?? []).filter((j) => j.f !== "structure");
  const etapes: { nom: string; fichier?: string; texte: string; vue: ReactNode }[] = [
    {
      nom: "Code source",
      texte: "Un fichier .feron, ou la console.",
      vue: <code>{colorer(source, "feron")}</code>,
    },
    {
      nom: "Analyse lexicale",
      fichier: "lexer.rs",
      texte: "Les caractères deviennent des jetons.",
      vue: (
        <span className="coupe-jetons">
          {jetons.map((j, i) => (
            <b key={i} data-famille={j.f}>
              {j.t}
            </b>
          ))}
        </span>
      ),
    },
    {
      nom: "Analyse syntaxique",
      fichier: "parser.rs",
      texte: "La grammaire est vérifiée, les priorités sont posées dans un arbre.",
      vue: <code>{resultat.arbres?.map(dessiner).join("\n")}</code>,
    },
    {
      nom: "Portée",
      fichier: "portee.rs",
      texte: "Chaque variable reçoit sa place avant l'exécution.",
      vue: <code>{source.split(" ")[0]}</code>,
    },
    {
      nom: "Interprétation",
      fichier: "eval.rs",
      texte: "L'arbre est parcouru, les calculs se font des feuilles vers la racine.",
      vue: (
        <code>
          {calculs.map(([calcul, v]) => (
            <span key={calcul}>
              {calcul} = <b>{v}</b>
              {"\n"}
            </span>
          ))}
        </code>
      ),
    },
    {
      nom: "Résultat",
      texte: "La valeur, ou une erreur expliquée.",
      vue: <code className="coupe-valeur">{valeur}</code>,
    },
  ];
  return (
    <div className="coupe">
      <ol>
        {etapes.map((e, i) => (
          <li key={e.nom} data-rust={e.fichier ? "" : undefined} style={{ "--n": i } as CSSProperties}>
            <h3>{e.nom}</h3>
            <p className="coupe-fichier">{e.fichier ?? "\u00a0"}</p>
            <div className="coupe-vue">{e.vue}</div>
            <p>{e.texte}</p>
          </li>
        ))}
      </ol>
      <div className="coupe-mondes">
        <div>
          <h3>Sur votre ordinateur</h3>
          <p>
            La commande <code>feron</code> lit vos fichiers et vos modules. Python ne démarre que si le
            programme importe une bibliothèque externe, appelle <code>ouvrir</code> ou emploie <code>attendre</code>.
          </p>
        </div>
        <div>
          <h3>Dans votre navigateur</h3>
          <p>
            Le même code Rust, compilé en WebAssembly : {poids} Ko, sans installation, sans serveur, sans Python.
          </p>
        </div>
      </div>
    </div>
  );
}
