import type { Metadata } from "next";
import Link from "next/link";
import { Code } from "@/components/Code";
import { DEPOT } from "@/lib/site";
import { Essai } from "@/components/Console";

export const metadata: Metadata = {
  title: "Démarrer",
  description: "Écrire et exécuter un premier programme Feron, en ligne ou sur un ordinateur.",
};

export default function Demarrer() {
  return (
    <>
      <h1>Démarrer</h1>
      <p className="chapo">Votre premier programme, sans rien installer.</p>

      <h2>Dans le navigateur</h2>
      <p>
        Ouvrez la <Link href="/console">console</Link>, écrivez un programme, puis appuyez sur Exécuter ou sur
        Ctrl + Entrée. La valeur de la dernière ligne s'affiche aussi.
      </p>
      <Essai>{'# Tout ce qui suit # est un commentaire\nafficher("La moitié de 7 :", 7 / 2)\n7 // 2'}</Essai>

      <h2>Sur votre ordinateur</h2>
      <p>
        Les exécutables pour Windows, Linux et macOS seront distribués avec la version 1. D'ici là, compilez Feron
        depuis son <a href={DEPOT}>code source</a>. Il faut Git et <a href="https://rustup.rs">Rust</a>.
      </p>
      <Code langue="texte">{`git clone ${DEPOT}.git
cd feron/feron
cargo build --release`}</Code>
      <p>
        L'exécutable se trouve ensuite dans <code>target/release</code>. Il ne dépend d'aucun autre programme.
      </p>

      <h3>Exécuter un fichier</h3>
      <p>
        Un programme Feron est un fichier texte en UTF-8, avec l'extension <code>.feron</code>.
      </p>
      <Code titre="bonjour.feron">{'# Mon premier programme\nnom = demander("Votre nom ? ")\nafficher("Bonjour", nom, "!")'}</Code>
      <Code langue="texte">{"feron bonjour.feron"}</Code>
      <p>
        Dans un fichier, seul <code>afficher</code> produit un résultat à l'écran.
      </p>

      <h3>Utiliser la console</h3>
      <p>
        Lancé sans argument, <code>feron</code> ouvre la console. Elle montre la valeur de chaque ligne et garde
        vos variables. Un bloc se termine par une ligne vide.
      </p>
      <Code langue="texte">{`feron> 2 + 3 * 4
14
feron> prix = 150
feron> pour n dans [1, 2]:
  ...>     afficher(n, prix * n)
  ...>
1 150
2 300
feron> :quitter`}</Code>

      <h3>Toutes les commandes</h3>
      <div className="tableau">
        <table>
          <thead>
            <tr>
              <th>Commande</th>
              <th>Effet</th>
            </tr>
          </thead>
          <tbody>
            <tr>
              <td>
                <code>feron</code>
              </td>
              <td>Ouvre la console interactive.</td>
            </tr>
            <tr>
              <td>
                <code>feron programme.feron</code>
              </td>
              <td>Exécute un fichier.</td>
            </tr>
            <tr>
              <td>
                <code>feron -c "2 + 3"</code>
              </td>
              <td>Évalue un texte et montre sa valeur.</td>
            </tr>
            <tr>
              <td>
                <code>feron --jetons "2 + 3"</code>
              </td>
              <td>Montre le découpage du lexer.</td>
            </tr>
            <tr>
              <td>
                <code>feron --arbre "2 + 3"</code>
              </td>
              <td>Montre l'arbre construit par le parser.</td>
            </tr>
          </tbody>
        </table>
      </div>
    </>
  );
}
