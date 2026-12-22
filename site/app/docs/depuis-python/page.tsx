import type { Metadata } from "next";
import Link from "next/link";
import { Essai } from "@/components/Console";

export const metadata: Metadata = {
  title: "Venir de Python",
  description: "Ce qui reste pareil, ce qui change et les pièges à éviter quand on passe de Python à Feron.",
};

const DIFFERENCES = [
  ["Mots-clés", "if, for, while, def", "si, pour, tant que, fonction"],
  ["Booléens", "True, False, None", "vrai, faux, rien"],
  ["Affichage", "print(x)", "afficher(x)"],
  ["Entiers", "Taille illimitée", "64 bits, avec une erreur en cas de dépassement"],
  ["Booléens et nombres", "True + 1 donne 2", "Erreur de type"],
  ["Indentation", "Espaces ou tabulations", "Espaces uniquement"],
  ["Affectation", "x += 1", "x = x + 1"],
  ["Erreurs", "except Exception as e", "sauf comme e, où e est le message"],
  ["Absence", "x not in liste", "non x dans liste"],
  ["Fichiers", ".py", ".feron"],
];

export default function DepuisPython() {
  return (
    <>
      <h1>Venir de Python</h1>
      <p className="chapo">Si vous lisez Python, vous lisez déjà Feron. Cette page résume ce qui change.</p>

      <h2>Ce qui reste pareil</h2>
      <ul>
        <li>Les blocs se marquent par l'indentation, après un deux-points.</li>
        <li>
          Les priorités des opérateurs : <code>-3 ** 2</code> donne -9, dans les deux langages.
        </li>
        <li>
          La division <code>/</code> donne un décimal, <code>//</code> arrondit vers le bas, <code>%</code> suit le signe
          du diviseur.
        </li>
        <li>
          Les comparaisons s'enchaînent. <code>et</code> et <code>ou</code> s'arrêtent dès que la réponse est connue.
        </li>
        <li>Un texte s'écrit entre guillemets simples ou doubles.</li>
      </ul>
      <Essai>{"afficher(-3 ** 2)\nafficher(-7 // 2, -7 % 2)\n1 < 2 < 3"}</Essai>

      <h2>Ce qui change</h2>
      <div className="tableau">
        <table>
          <thead>
            <tr>
              <th>Sujet</th>
              <th>Python</th>
              <th>Feron</th>
            </tr>
          </thead>
          <tbody>
            {DIFFERENCES.map(([sujet, python, feron]) => (
              <tr key={sujet}>
                <td>{sujet}</td>
                <td>{python}</td>
                <td>{feron}</td>
              </tr>
            ))}
          </tbody>
        </table>
      </div>
      <p>
        La liste complète des mots se trouve dans la page <Link href="/docs/mots-cles">Mots-clés</Link>, celle des
        fonctions dans <Link href="/docs/fonctions-fournies">Fonctions fournies</Link>. Les classes, les compréhensions
        de listes, les paramètres nommés et les générateurs n'existent pas en Feron.
      </p>

      <h2>Les réflexes à perdre</h2>
      <h3>Écrire True au lieu de vrai</h3>
      <p>Feron reconnaît l'habitude et propose le bon mot.</p>
      <Essai>{"True"}</Essai>
      <h3>Appeler une fonction Python</h3>
      <p>Les fonctions et les méthodes ont un nom français. Feron le rappelle.</p>
      <Essai>{'notes = [12, 9]\nnotes.append(15)'}</Essai>
      <h3>Additionner un booléen</h3>
      <p>En Python, True vaut 1. Feron refuse ce mélange, car il cache souvent une erreur.</p>
      <Essai>{"1 + vrai"}</Essai>
      <h3>Compter sur des entiers sans limite</h3>
      <p>Un entier Feron tient sur 64 bits. Au-delà, vous obtenez une erreur claire, jamais un résultat faux.</p>
      <Essai>{"2 ** 63"}</Essai>
      <p>Pour un très grand nombre, passez en décimal :</p>
      <Essai>{"2.0 ** 100"}</Essai>
    </>
  );
}
