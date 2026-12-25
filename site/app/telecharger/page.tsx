import type { Metadata } from "next";
import Link from "next/link";
import { Code } from "@/components/Code";
import { Telecharger } from "@/components/Telecharger";
import { DEPOT, FICHIERS, VERSION } from "@/lib/site";

export const metadata: Metadata = {
  title: "Télécharger",
  description: `Feron ${VERSION} pour Windows, macOS et Linux, avec Python compris.`,
};

export default function PageTelecharger() {
  return (
    <div className="page">
      <div className="cadre">
        <h1>Télécharger Feron {VERSION}</h1>
        <p>Gratuit, sous licence MIT. Python est compris : vous n'avez rien d'autre à installer.</p>
        <Telecharger />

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
          Les versions précédentes et le code source sont dans <a href={`${DEPOT}/releases`}>le dépôt</a>.
        </p>
      </div>
    </div>
  );
}
