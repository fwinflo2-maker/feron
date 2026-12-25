import type { Metadata } from "next";
import Link from "next/link";
import { Console } from "@/components/Console";
import { VERSION } from "@/lib/site";

export const metadata: Metadata = {
  title: "Console",
  description: "Écrivez et exécutez un programme Feron dans votre navigateur, puis partagez-le par un lien.",
};

export default function PageConsole() {
  return (
    <div className="page">
      <div className="cadre">
        <h1>Console</h1>
        <p>
          Écrivez un programme, puis exécutez-le. Si sa dernière ligne est une expression, sa valeur s'affiche aussi.
          Les vues Jetons et Arbre montrent comment l'interpréteur a lu votre programme. Votre code reste sur votre
          appareil ; Partager crée un lien qui le contient.
        </p>
        <p>
          La console n'ouvre pas de fichiers et n'importe pas de bibliothèques Python. Pour cela,{" "}
          <Link href="/telecharger">installez Feron</Link>.
        </p>
        <p>
          Cette console exécute la <Link href="/docs/version-0-7">version 0.7.0, en préparation</Link>. La version à télécharger
          est encore la {VERSION}.
        </p>
        <Console lignes={10} partage />
      </div>
    </div>
  );
}
