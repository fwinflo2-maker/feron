import type { Metadata } from "next";
import { Code } from "@/components/Code";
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
        L'interpréteur reconnaît déjà tous ces mots. Si vous employez un mot-clé d'une phase suivante, il vous dit
        quand il arrivera.
      </p>

      <h2>La syntaxe visée</h2>
      <p>
        Ces programmes montrent la direction du langage. Ils ne s'exécutent pas encore, et leur forme exacte sera
        figée avant la phase 2.
      </p>
      <h3>Conditions et boucles</h3>
      <Code>{`pour n dans [1, 2, 3, 4]:
    si n == 2:
        continuer
    sinon si n > 3:
        arrêter
    sinon:
        afficher(n)`}</Code>
      <h3>Boucle avec condition</h3>
      <Code>{`n = 3
tant que n > 0:
    afficher(n)
    n = n - 1`}</Code>
      <h3>Fonctions et erreurs</h3>
      <Code>{`fonction diviser(a, b):
    essayer:
        retourner a / b
    sauf:
        retourner rien`}</Code>
    </>
  );
}
