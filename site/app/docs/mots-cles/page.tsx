import type { Metadata } from "next";
import Link from "next/link";
import { Essai } from "@/components/Console";
import { MOTS_CLES } from "@/lib/site";

export const metadata: Metadata = {
  title: "Mots-clés",
  description: "Tous les mots-clés français de Feron et leur équivalent Python.",
};

export default function MotsCles() {
  return (
    <>
      <h1>Mots-clés</h1>
      <p className="chapo">Chaque mot-clé de Python a son équivalent français.</p>
      <div className="tableau">
        <table>
          <thead>
            <tr>
              <th>Feron</th>
              <th>Python</th>
              <th>Disponibilité</th>
            </tr>
          </thead>
          <tbody>
            {MOTS_CLES.map(([feron, python, etat]) => (
              <tr key={feron}>
                <td>
                  <code>{feron}</code>
                </td>
                <td>
                  <code>{python}</code>
                </td>
                <td>{etat}</td>
              </tr>
            ))}
          </tbody>
        </table>
      </div>
      <p>
        <code>sinon si</code> et <code>tant que</code> s'écrivent en deux mots mais forment un seul mot-clé.{" "}
        <code>arrêter</code> prend son accent. <code>afficher</code> est une fonction : elle s'emploie avec des
        parenthèses.
      </p>
      <p>
        Les mots de la phase 3 sont déjà réservés. Si vous les employez, Feron dit quand ils arriveront. Un mot-clé
        Python est reconnu lui aussi, et Feron donne son équivalent.
      </p>
      <Essai>{"while vrai:\n    afficher(1)"}</Essai>

      <h2>Les mots en action</h2>
      <h3>Conditions et boucles</h3>
      <Essai>{`pour n dans [1, 2, 3, 4]:
    si n == 2:
        continuer
    sinon si n > 3:
        arrêter
    sinon:
        afficher(n)`}</Essai>
      <h3>Boucle avec condition</h3>
      <Essai>{`n = 3
tant que n > 0:
    afficher(n)
    n = n - 1`}</Essai>
      <h3>Fonctions et erreurs</h3>
      <Essai>{`fonction diviser(a, b):
    essayer:
        retourner a / b
    sauf:
        retourner rien

afficher(diviser(9, 2), diviser(9, 0))`}</Essai>
      <p>
        Chaque mot est expliqué dans <Link href="/docs/instructions">Variables et blocs</Link> et dans{" "}
        <Link href="/docs/fonctions">Fonctions</Link>.
      </p>
    </>
  );
}
