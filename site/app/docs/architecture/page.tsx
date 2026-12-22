import type { Metadata } from "next";
import Link from "next/link";
import { Architecture } from "@/components/Architecture";
import { Code } from "@/components/Code";

export const metadata: Metadata = {
  title: "Architecture",
  description: "Comment l'interpréteur Feron transforme un texte en résultat : lexer, parser, arbre, évaluateur.",
};

const MODULES = [
  ["lexer", "Découpe le texte en jetons, gère l'indentation"],
  ["parser", "Vérifie la grammaire, applique les priorités, construit l'arbre"],
  ["ast", "Définit l'arbre syntaxique"],
  ["portee", "Trouve où vit chaque variable, avant l'exécution"],
  ["valeurs", "Définit les types : nombres, textes, listes, dictionnaires"],
  ["internes", "Contient les fonctions et les méthodes fournies"],
  ["eval", "Parcourt l'arbre, exécute les instructions et calcule les valeurs"],
  ["erreurs", "Met en forme la ligne, la colonne, l'extrait et l'aide"],
  ["repl", "Console interactive"],
];

export default function PageArchitecture() {
  return (
    <>
      <h1>Architecture</h1>
      <p className="chapo">Du texte au résultat, étape par étape.</p>

      <h2>Le parcours d'un programme</h2>
      <p>
        Prenons <code>2 + 3 * 4</code>. Le lexer lit les caractères et produit cinq jetons :
      </p>
      <Code langue="texte">{`1:1   entier    2
1:3   symbole   +
1:5   entier    3
1:7   symbole   *
1:9   entier    4`}</Code>
      <p>
        Le parser applique les priorités et construit un arbre. La multiplication est plus basse dans l'arbre, donc
        calculée d'abord :
      </p>
      <Code langue="texte">{`+
├─ 2
└─ *
   ├─ 3
   └─ 4`}</Code>
      <p>
        L'évaluateur parcourt l'arbre : 3 * 4 donne 12, puis 2 + 12 donne 14. La{" "}
        <Link href="/console">console</Link> montre les jetons et l'arbre de n'importe quel programme.
      </p>

      <h2>Vue d'ensemble</h2>
      <div className="archi-doc">
        <Architecture />
      </div>

      <h2>Les modules Rust</h2>
      <div className="tableau">
        <table>
          <thead>
            <tr>
              <th>Module</th>
              <th>Rôle</th>
            </tr>
          </thead>
          <tbody>
            {MODULES.map(([nom, role]) => (
              <tr key={nom}>
                <td>
                  <code>{nom}</code>
                </td>
                <td>{role}</td>
              </tr>
            ))}
          </tbody>
        </table>
      </div>

      <h2>Pourquoi l'interpréteur ne plante pas</h2>
      <ul>
        <li>Le code « unsafe » est interdit à la compilation dans le noyau.</li>
        <li>Les débordements, les divisions par zéro et les mélanges de types deviennent des erreurs Feron.</li>
        <li>La profondeur des expressions, des blocs et des appels est limitée, ce qui protège la pile.</li>
        <li>La suite de tests exécute 90 000 programmes assemblés au hasard et vérifie qu'aucun ne plante.</li>
      </ul>

      <h2>Dans le navigateur</h2>
      <p>
        La console de ce site utilise le même code Rust, compilé en WebAssembly. Le module pèse environ 330 Ko et
        s'exécute entièrement sur votre appareil.
      </p>
    </>
  );
}
