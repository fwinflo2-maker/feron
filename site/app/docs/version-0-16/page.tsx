import type { Metadata } from "next";
import Link from "next/link";
import { Code } from "@/components/Code";

export const metadata: Metadata = {
  title: "La version 0.16 en détail",
  description: "Feron 0.16 : vos programmes Python traduits en Feron, et les outils de Feron prêtés à votre assistant de programmation.",
};

export default function Version016() {
  return (
    <>
      <h1>La version 0.16 en détail</h1>
      <p className="chapo">Ce que vous avez déjà écrit en Python entre dans Feron, et votre assistant y entre aussi.</p>
      <p>
        Elle se trouve à la page <Link href="/telecharger">Télécharger</Link>. Les programmes de la 0.15.1 marchent tels quels.
      </p>

      <h2>Un programme Python devient du Feron</h2>
      <Code langue="texte">{`feron depuis-python paie.py`}</Code>
      <p>
        La commande écrit <code>paie.fe</code> à côté, avec vos commentaires et votre mise en page. Votre fichier Python ne change pas.
      </p>
      <ul>
        <li>
          Ce que Feron n'a pas reste en commentaire, avec sa ligne d'origine. Si le programme arrive là, il s'arrête au lieu de faire
          autre chose.
        </li>
        <li>
          Ce qui change de sens est signalé : <code>round(2.5)</code> donne 2 en Python, et 3 en Feron.
        </li>
        <li>Vos bibliothèques Python restent employées telles quelles.</li>
      </ul>
      <p>
        <Link href="/docs/depuis-python">Essayez avec votre programme</Link>, dans la page, sans rien installer.
      </p>

      <h2>Votre assistant connaît Feron</h2>
      <p>
        <code>feron agent</code> parle le protocole MCP, que comprennent les assistants de programmation. Ajoutez ceci à la
        configuration du vôtre :
      </p>
      <Code langue="texte">{`{"mcpServers": {"feron": {"command": "feron", "args": ["agent"]}}}`}</Code>
      <p>
        Il peut alors lire un guide du langage, vérifier ce qu'il écrit, l'exécuter à part, demander d'où vient une valeur et traduire du
        Python. Un programme confié ainsi n'a ni vos fichiers, ni le réseau, et s'arrête au bout de dix secondes.
      </p>
      <p>Ces deux nouveautés sont expérimentales. Le langage, lui, ne change pas.</p>
      <p>
        La version précédente : <Link href="/docs/version-0-15">la 0.15 en détail</Link>.
      </p>
    </>
  );
}
