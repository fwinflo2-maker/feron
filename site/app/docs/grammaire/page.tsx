import { readFileSync } from "node:fs";
import { join } from "node:path";
import type { Metadata } from "next";
import { Code } from "@/components/Code";

export const metadata: Metadata = {
  title: "Grammaire",
  description: "Grammaire formelle (EBNF) des expressions du langage Feron et choix de conception.",
};
export const dynamic = "force-static";

const CHOIX = [
  ["Indentation", "Espaces seulement ; une tabulation est une erreur"],
  ["Entiers", "64 bits ; un dépassement est signalé (Python n'a pas de limite)"],
  ["Booléens", "vrai + 1 est une erreur, vrai == 1 est faux (Python traite True comme 1)"],
  ["Décimaux", "Jamais d'infini : le calcul signale une erreur"],
  ["Accents", "arrêter s'écrit avec son accent"],
];

export default function Grammaire() {
  const ebnf = readFileSync(join(process.cwd(), "contenu/grammaire.ebnf"), "utf8").trimEnd();
  return (
    <>
      <h1>Grammaire</h1>
      <p className="chapo">
        La définition formelle des expressions, en notation EBNF. C'est une proposition : elle sera validée puis
        figée avant la phase 2.
      </p>
      <Code langue="texte" titre="grammaire.ebnf">
        {ebnf}
      </Code>

      <h2>Les écarts avec Python</h2>
      <p>Feron suit Python, sauf sur ces points.</p>
      <div className="tableau">
        <table>
          <thead>
            <tr>
              <th>Sujet</th>
              <th>Choix proposé</th>
            </tr>
          </thead>
          <tbody>
            {CHOIX.map(([sujet, choix]) => (
              <tr key={sujet}>
                <td>{sujet}</td>
                <td>{choix}</td>
              </tr>
            ))}
          </tbody>
        </table>
      </div>

      <h2>Les limites</h2>
      <p>
        Une expression accepte 200 niveaux d'imbrication et 1000 opérations enchaînées ; un texte calculé, 16 Mio.
        Au-delà, Feron signale une erreur au lieu d'épuiser la mémoire.
      </p>
    </>
  );
}
