import type { Metadata } from "next";
import Link from "next/link";
import { Code } from "@/components/Code";

export const metadata: Metadata = {
  title: "La version 0.6 en détail",
  description: "Feron IDE, le réseau, le calcul sur plusieurs cœurs, les fuseaux horaires et les fichiers COBOL : ce qu'apporte Feron 0.6.",
};

export default function Version06() {
  return (
    <>
      <h1>La version 0.6 en détail</h1>
      <p className="chapo">Un éditeur pour écrire et dessiner, et plus de choses faites sans Python.</p>
      <p className="note">Feron IDE et les nouveaux modules sont expérimentaux : ils peuvent encore changer.</p>

      <h2>Feron IDE</h2>
      <p>
        <code>feron ide</code> ouvre une fenêtre pour écrire, dessiner une interface, exécuter et déboguer. Sous Windows
        pour l'instant. <Link href="/docs/ide">Découvrir Feron IDE</Link>.
      </p>

      <h2>Sans Python</h2>
      <ul>
        <li>
          <Link href="/docs/reseau">Le réseau</Link> : demandes, téléchargements et petit serveur, en HTTP et HTTPS.
        </li>
        <li>
          <Link href="/docs/parallele">Plusieurs cœurs</Link> : le module <code>parallèle</code>.
        </li>
        <li>
          <Link href="/docs/dates">Fuseaux horaires</Link>, et les octets d'un fichier avec <code>fichiers.lire_octets</code>.
        </li>
        <li>
          <Link href="/docs/cobol">Fichiers COBOL</Link> : le module <code>cobol</code>.
        </li>
      </ul>

      <h2>Un moteur plus rapide</h2>
      <p>
        Les fonctions et les boucles sont traduites en opérations avant d'être exécutées : sur un ordinateur, les boucles
        vont 2,7 fois plus vite et les appels 1,6 fois ; les textes, pas plus vite. <Link href="/docs/mesures">Voir les mesures</Link>.
      </p>
      <p>
        La liste complète est dans les <Link href="/docs/nouveautes">notes de version</Link>. La version précédente :{" "}
        <Link href="/docs/version-0-5">la 0.5 en détail</Link>.
      </p>
    </>
  );
}
