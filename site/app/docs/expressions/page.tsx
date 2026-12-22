import type { Metadata } from "next";
import Link from "next/link";
import { Essai } from "@/components/Console";

export const metadata: Metadata = {
  title: "Valeurs et opérateurs",
  description: "Entiers, décimaux, textes, booléens et opérateurs du langage Feron, avec des exemples exécutables.",
};

const TYPES = [
  ["entier", "42, 1_000_000", "De −9 223 372 036 854 775 808 à 9 223 372 036 854 775 807"],
  ["décimal", "3.14, 2.5e-3", "Le séparateur est le point"],
  ["texte", "\"été\", 'été'", "Guillemets doubles ou simples"],
  ["booléen", "vrai, faux", "Résultat des comparaisons"],
  ["rien", "rien", "L'absence de valeur"],
  ["liste", "[1, 2, 3]", "Modifiable, toutes sortes de valeurs"],
  ["tuple", "(3, 4)", "Ne change plus une fois créé"],
  ["dictionnaire", "{\"pain\": 150}", "Associe une clé à une valeur"],
];

const PRIORITES = [
  ["**", "Puissance", "2 ** 3 ** 2 se lit 2 ** (3 ** 2)"],
  ["+x  -x", "Signe", "-2 ** 2 vaut -4"],
  ["*  /  //  %", "Multiplication, division, division entière, reste", ""],
  ["+  -", "Addition, soustraction", ""],
  ["==  !=  <  <=  >  >=  dans", "Comparaisons et appartenance", "Enchaînables"],
  ["non", "Négation", ""],
  ["et", "Les deux", "S'arrête au premier faux"],
  ["ou", "L'un ou l'autre", "S'arrête au premier vrai"],
];

export default function Expressions() {
  return (
    <>
      <h1>Valeurs et opérateurs</h1>
      <p className="chapo">Les briques de tout calcul. Chaque exemple s'exécute sur cette page.</p>

      <h2>Les types de base</h2>
      <div className="tableau">
        <table>
          <thead>
            <tr>
              <th>Type</th>
              <th>Exemples</th>
              <th>À savoir</th>
            </tr>
          </thead>
          <tbody>
            {TYPES.map(([type, exemples, note]) => (
              <tr key={type}>
                <td>{type}</td>
                <td>
                  <code>{exemples}</code>
                </td>
                <td>{note}</td>
              </tr>
            ))}
          </tbody>
        </table>
      </div>

      <p>
        Les trois derniers types ont leur page, <Link href="/docs/collections">Listes et dictionnaires</Link>. La
        fonction <code>type</code> donne le type d'une valeur.
      </p>

      <h2>Calculer</h2>
      <p>
        La division <code>/</code> donne toujours un décimal. La division entière <code>//</code> arrondit vers le
        bas, et le reste <code>%</code> prend le signe du diviseur, comme en Python.
      </p>
      <Essai>{"afficher(6 / 2, 7 // 2, -7 // 2)\nafficher(7 % 3, -7 % 3)\n2 ** 10"}</Essai>
      <p>
        Un entier et un décimal se mélangent librement ; le résultat est un décimal. Un calcul qui dépasse la
        capacité signale une erreur : Feron ne renvoie jamais un nombre faux en silence.
      </p>
      <Essai>{"9223372036854775807 + 1"}</Essai>

      <h2>Écrire des textes</h2>
      <p>
        <code>+</code> assemble deux textes, <code>*</code> répète un texte. Pour montrer un texte et un nombre
        ensemble, séparez-les par une virgule dans <code>afficher</code>.
      </p>
      <Essai>{'afficher("Fer" + "on")\nafficher("-" * 20)\nafficher("Total :", 25, "euros")'}</Essai>
      <p>
        Les séquences <code>{"\\n"}</code> (nouvelle ligne), <code>{"\\t"}</code> (tabulation), <code>{'\\"'}</code>,{" "}
        <code>{"\\'"}</code>, <code>{"\\\\"}</code> et <code>{"\\u{e9}"}</code> (caractère Unicode) sont reconnues.
      </p>
      <Essai>{'afficher("Première ligne\\nSeconde ligne")'}</Essai>

      <h2>Comparer</h2>
      <p>
        Les comparaisons s'enchaînent. L'égalité accepte tous les types ; l'ordre ne compare que des nombres entre
        eux ou des textes entre eux.
      </p>
      <Essai>{'afficher(0 <= 5 < 10)\nafficher(1 == 1.0, 1 == "1")\n"abc" < "abd"'}</Essai>

      <h2>Combiner des conditions</h2>
      <p>
        <code>et</code> et <code>ou</code> n'évaluent la partie droite que si elle est utile, et renvoient l'une des
        deux valeurs. Zéro, le texte vide et <code>rien</code> comptent comme faux.
      </p>
      <Essai>{'afficher(faux et 1 / 0)\nafficher(rien ou "valeur par défaut")\nnon (3 > 2)'}</Essai>
      <p>
        Un booléen n'est pas un nombre : <code>vrai + 1</code> est une erreur, alors que Python l'accepte.
      </p>

      <h2>Les priorités</h2>
      <p>De la plus forte à la plus faible. En cas de doute, ajoutez des parenthèses.</p>
      <div className="tableau">
        <table>
          <thead>
            <tr>
              <th>Opérateur</th>
              <th>Rôle</th>
              <th>Note</th>
            </tr>
          </thead>
          <tbody>
            {PRIORITES.map(([op, role, note]) => (
              <tr key={op}>
                <td>
                  <code>{op}</code>
                </td>
                <td>{role}</td>
                <td>{note}</td>
              </tr>
            ))}
          </tbody>
        </table>
      </div>

      <h2>Plusieurs lignes</h2>
      <p>
        Une instruction par ligne. Entre parenthèses, crochets ou accolades, elle peut continuer sur la ligne suivante.
      </p>
      <Essai>{"(\n    1_000\n    + 200\n    + 30\n)"}</Essai>
    </>
  );
}
