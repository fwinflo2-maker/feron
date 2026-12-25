import type { ReactNode } from "react";

/** Un passage entre accents graves devient du code ; le reste est de la prose. */
export function cellule(texte: string): ReactNode[] {
  return texte
    .split("`")
    .map((morceau, i) =>
      i % 2 ? <code key={i}>{morceau}</code> : morceau.replace(/(\S) ([;:?!»])/g, "$1\u00a0$2").replace(/« /g, "«\u00a0"),
    );
}

/**
 * Sur un petit écran, chaque ligne devient une fiche (voir `.fiches`). Les rôles
 * sont écrits : un navigateur les oublie quand le style change l'affichage.
 */
export function Tableau({ titres, lignes }: { titres: string[]; lignes: ReactNode[][] }) {
  return (
    <div className="tableau fiches">
      <table role="table">
        <thead role="rowgroup">
          <tr role="row">
            {titres.map((t) => (
              <th key={t} role="columnheader" scope="col">
                {t}
              </th>
            ))}
          </tr>
        </thead>
        <tbody role="rowgroup">
          {lignes.map((ligne, n) => (
            <tr key={n} role="row">
              {ligne.map((contenu, i) => (
                <td key={i} role="cell" data-titre={titres.length > 2 && i > 0 ? titres[i] : undefined}>
                  {typeof contenu === "string" ? cellule(contenu) : contenu}
                </td>
              ))}
            </tr>
          ))}
        </tbody>
      </table>
    </div>
  );
}
