import type { ReactNode } from "react";

/** Un passage entre accents graves devient du code ; le reste est de la prose. */
export function cellule(texte: string): ReactNode[] {
  return texte
    .split("`")
    .map((morceau, i) =>
      i % 2 ? <code key={i}>{morceau}</code> : morceau.replace(/(\S) ([;:?!»])/g, "$1\u00a0$2").replace(/« /g, "«\u00a0"),
    );
}

export function Tableau({ titres, lignes }: { titres: string[]; lignes: string[][] }) {
  return (
    <div className="tableau">
      <table>
        <thead>
          <tr>
            {titres.map((t) => (
              <th key={t}>{t}</th>
            ))}
          </tr>
        </thead>
        <tbody>
          {lignes.map((ligne) => (
            <tr key={ligne.join("|")}>
              {ligne.map((texte, i) => (
                <td key={i}>{cellule(texte)}</td>
              ))}
            </tr>
          ))}
        </tbody>
      </table>
    </div>
  );
}
