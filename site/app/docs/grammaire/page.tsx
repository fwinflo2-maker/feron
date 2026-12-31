import { readFileSync } from "node:fs";
import { join } from "node:path";
import type { Metadata } from "next";
import Link from "next/link";
import { Code } from "@/components/Code";
import { Tableau } from "../_tableau";

export const metadata: Metadata = {
  title: "Grammaire et limites",
  description: "Grammaire formelle (EBNF) du langage Feron, choix de conception et limites.",
};
export const dynamic = "force-static";

const CHOIX = [
  ["Indentation", "Espaces seulement ; une tabulation est une erreur"],
  ["Entiers", "Jusqu'à la 0.6.0, 64 bits, sauf dans un programme qui utilise Python. À partir de la 0.7.0, un million de bits, soit environ 301 000 chiffres. Au-delà, une erreur"],
  ["Booléens", "`vrai + 1` est une erreur, `vrai == 1` est faux"],
  ["Décimaux", "Jamais d'infini : le calcul signale une erreur"],
  ["Accents", "Obligatoires dans les mots du langage"],
  ["Portée", "Une fonction lit les variables qui l'entourent ; pour en remplacer une, elle écrit `modifie`"],
  ["Import", "Chaque nom est écrit ; `depuis m importer *` est refusé"],
  ["`position`", "Donne `rien` si la valeur est absente"],
  ["Arrondi", "`arrondir(2.5)` vaut 3"],
  ["`énumérer`, `associer`", "Donnent une liste, pas une suite calculée à la demande"],
];

export default function Grammaire() {
  const ebnf = readFileSync(join(process.cwd(), "contenu/grammaire.ebnf"), "utf8").trimEnd();
  return (
    <>
      <h1>Grammaire et limites</h1>
      <p className="chapo">
        La définition formelle du langage, pour qui écrit un outil ou veut trancher un cas douteux. Pour apprendre Feron,
        commencez plutôt par la <Link href="/visite">visite guidée</Link>.
      </p>
      <p className="note">
        Cette grammaire est celle de la 0.7.0. Une forme manque dans la 0.6.0 :{" "}
        <code>pourquoi x comme raison</code>.
      </p>
      <p>
        La notation est l'EBNF : une barre sépare des choix, les crochets entourent ce qui est facultatif, les accolades
        ce qui peut se répéter.
      </p>
      <Code langue="texte" titre="grammaire.ebnf">
        {ebnf}
      </Code>

      <h2>Les choix du langage</h2>
      <p>
        Quand une règle pouvait se décider de plusieurs façons, voici ce que fait Feron.
      </p>
      <Tableau titres={["Sujet", "Choix de Feron"]} lignes={CHOIX} />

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
        Deux collections qui se contiennent l'une l'autre sont retrouvées et libérées pendant l'exécution. Seul un cercle
        qui passe par un objet Python garde sa mémoire jusqu'à la fin du programme.
      </p>
    </>
  );
}
