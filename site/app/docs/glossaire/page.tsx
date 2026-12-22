import type { Metadata } from "next";
import Link from "next/link";

export const metadata: Metadata = {
  title: "Glossaire",
  description: "Les mots de la programmation et de l'interprétation, expliqués simplement.",
};

const TERMES: [string, string][] = [
  ["Arbre syntaxique", "La structure d'un programme, où chaque opération porte ses éléments en dessous d'elle. On parle aussi d'AST."],
  ["Booléen", "Une valeur qui ne peut être que vrai ou faux."],
  ["Bytecode", "Un code intermédiaire, plus rapide à exécuter qu'un arbre. Feron n'en utilise pas."],
  ["CPython", "L'interpréteur Python officiel. Feron l'embarquera en phase 3 pour utiliser ses bibliothèques."],
  ["Décimal", "Un nombre à virgule, écrit avec un point. Il est stocké avec une précision limitée : 0.1 + 0.2 ne donne pas exactement 0.3."],
  ["EBNF", "Une notation qui décrit la grammaire d'un langage, règle par règle."],
  ["Entier", "Un nombre sans virgule. En Feron, il tient sur 64 bits."],
  ["Évaluateur", "La partie de l'interpréteur qui parcourt l'arbre et calcule les valeurs."],
  ["Expression", "Un morceau de programme qui a une valeur, comme 2 + 3."],
  ["Indentation", "Les espaces en début de ligne. Ils montrent quelles lignes vont ensemble."],
  ["Interpréteur", "Un programme qui lit un autre programme et l'exécute directement."],
  ["Jeton", "Le plus petit élément qui a un sens : un nombre, un mot, un symbole."],
  ["Lexer", "La partie de l'interpréteur qui découpe le texte en jetons."],
  ["Opérateur", "Un signe ou un mot qui combine des valeurs, comme +, == ou et."],
  ["Parser", "La partie de l'interpréteur qui vérifie la grammaire et construit l'arbre."],
  ["Priorité", "L'ordre dans lequel les opérateurs s'appliquent. La multiplication passe avant l'addition."],
  ["PyO3", "La bibliothèque Rust qui servira de pont vers Python."],
  ["REPL", "Une console qui lit une ligne, la calcule, affiche la réponse et recommence."],
  ["WebAssembly", "Un format qui permet d'exécuter du code Rust dans un navigateur. Ce site l'utilise."],
];

export default function Glossaire() {
  return (
    <>
      <h1>Glossaire</h1>
      <p className="chapo">
        Les mots employés dans cette documentation. L'<Link href="/atelier">atelier</Link> montre plusieurs d'entre
        eux en mouvement.
      </p>
      <dl className="glossaire">
        {TERMES.map(([mot, sens]) => (
          <div key={mot}>
            <dt>{mot}</dt>
            <dd>{sens}</dd>
          </div>
        ))}
      </dl>
    </>
  );
}
