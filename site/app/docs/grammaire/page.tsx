import { readFileSync } from "node:fs";
import { join } from "node:path";
import type { Metadata } from "next";
import { Code } from "@/components/Code";

export const metadata: Metadata = {
  title: "Grammaire",
  description: "Grammaire formelle (EBNF) du langage Feron, choix de conception et limites.",
};
export const dynamic = "force-static";

const CHOIX = [
  ["Indentation", "Espaces seulement ; une tabulation est une erreur"],
  ["Entiers", "64 bits ; un dépassement est signalé (Python n'a pas de limite)"],
  ["Booléens", "vrai + 1 est une erreur, vrai == 1 est faux (Python traite True comme 1)"],
  ["Décimaux", "Jamais d'infini : le calcul signale une erreur"],
  ["Accents", "arrêter s'écrit avec son accent"],
  ["Affectation", "= seulement, une cible à la fois ou plusieurs séparées par des virgules ; pas de +="],
  ["Bloc sauf", "Un seul par essayer ; il rattrape toutes les erreurs et peut nommer le message"],
  ["Portée", "Une fonction lit les variables qui l'entourent, sans pouvoir les remplacer"],
  ["position", "Donne rien si la valeur est absente (index lève une erreur en Python)"],
  ["Arrondi", "arrondir(2.5) vaut 3 (round(2.5) vaut 2 en Python)"],
];

export default function Grammaire() {
  const ebnf = readFileSync(join(process.cwd(), "contenu/grammaire.ebnf"), "utf8").trimEnd();
  return (
    <>
      <h1>Grammaire</h1>
      <p className="chapo">
        La définition formelle du langage, en notation EBNF. Les choix de base ont été validés avant la phase 2.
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
              <th>Choix de Feron</th>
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
        Au-delà de ces limites, Feron signale une erreur au lieu d'épuiser la mémoire.
      </p>
      <ul>
        <li>200 niveaux d'imbrication et 1000 opérations enchaînées dans une expression.</li>
        <li>100 blocs les uns dans les autres.</li>
        <li>16 Mio pour un texte, dix millions d'éléments pour une collection.</li>
        <li>
          Plus de dix mille appels de fonction imbriqués sur un ordinateur pour une fonction simple, plusieurs
          centaines dans le navigateur.
        </li>
      </ul>
      <p>
        Dans le navigateur, un programme est aussi arrêté après vingt millions d'étapes ou dix secondes, et son
        affichage est limité à 512 Kio.
      </p>
      <p>
        Une limite connue : deux collections qui se contiennent l'une l'autre gardent leur mémoire jusqu'à la fin du
        programme.
      </p>
    </>
  );
}
