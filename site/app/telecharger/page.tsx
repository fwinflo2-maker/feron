import type { Metadata } from "next";
import Link from "next/link";
import { Code } from "@/components/Code";
import { Telecharger } from "@/components/Telecharger";
import { DEPOT, FICHIERS, VERSION } from "@/lib/site";

export const metadata: Metadata = {
  title: "Télécharger",
  description: `Feron ${VERSION} pour Windows, macOS et Linux, avec Python compris.`,
};

const IDE = FICHIERS.find((f) => f.id === "ide")!;

export default function PageTelecharger() {
  return (
    <div className="page">
      <div className="cadre">
        <h1>Télécharger Feron {VERSION}</h1>
        <p>Gratuit, sous licence MIT. Python est compris : vous n'avez rien d'autre à installer.</p>
        <Telecharger />

        <h2 id="feron-ide">Feron IDE</h2>
        <p>
          Une fenêtre pour écrire, dessiner, exécuter et déboguer un programme, sous Windows. Feron et Python sont dedans :
          vous n'avez rien d'autre à installer. Il est encore expérimental.
        </p>
        <p>
          <a className="bouton" href={IDE.href} download={IDE.nom}>
            Télécharger Feron IDE
          </a>
        </p>
        <p>
          Environ {IDE.poids} Mo. L'installateur ordinaire de Feron contient aussi l'IDE : prenez celui-ci si vous voulez surtout
          la fenêtre. Les deux peuvent vivre côte à côte. <Link href="/docs/ide">Découvrir Feron IDE</Link>.
        </p>

        <h2>Installer</h2>
        <p>
          <strong>Windows</strong> : lancez l'installateur, puis ouvrez un nouveau terminal. Il ne demande pas les droits
          d'administrateur.
        </p>
        <p>
          <strong>macOS et Linux</strong> : décompressez l'archive, gardez son contenu ensemble, puis ajoutez le dossier à
          la variable <code>PATH</code>. Vérifiez que la commande répond :
        </p>
        <Code langue="texte">{'feron -c "2 + 3 * 4"'}</Code>
        <p>
          La suite est dans <Link href="/docs/demarrer">Installer et démarrer</Link>, et les changements dans{" "}
          <Link href="/docs/nouveautes">les notes de version</Link>.
        </p>

        <h2>Vérifier un fichier</h2>
        <p>
          Chaque fichier a une empreinte SHA-256. Sous Windows, <code>certutil -hashfile fichier SHA256</code> donne celle
          du fichier reçu ; sous Linux, <code>sha256sum fichier</code> ; sous macOS, <code>shasum -a 256 fichier</code>.
        </p>
        <div className="tableau" tabIndex={0} role="region" aria-label="Les fichiers à télécharger">
          <table>
            <thead>
              <tr>
                <th>Fichier</th>
                <th>Empreinte SHA-256</th>
              </tr>
            </thead>
            <tbody>
              {FICHIERS.map((f) => (
                <tr key={f.id}>
                  <td>{f.nom}</td>
                  <td className="empreinte">{f.sha256}</td>
                </tr>
              ))}
            </tbody>
          </table>
        </div>
        <p>
          Le code source est dans <a href={DEPOT}>le dépôt</a>.
        </p>
      </div>
    </div>
  );
}
