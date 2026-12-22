import type { Metadata } from "next";
import Link from "next/link";
import { Code } from "@/components/Code";
import { ExemplePython } from "../../_python";
import { Tableau } from "../../_tableau";

export const metadata: Metadata = {
  title: "Tracer un graphique",
  description: "Tracer des courbes, des barres, des parts et des histogrammes avec matplotlib depuis Feron.",
};

export default function GuideGraphiques() {
  return (
    <>
      <h1>Tracer un graphique</h1>
      <p className="chapo">Choisir la bonne forme, la dessiner avec matplotlib et l'enregistrer dans une image.</p>
      <Code langue="texte">{`feron installer matplotlib numpy`}</Code>

      <h2>Quelle forme choisir</h2>
      <Tableau
        titres={["Pour montrer", "Forme", "Méthode"]}
        lignes={[
          ["Une évolution dans le temps", "Courbe", "`plot`"],
          ["Une comparaison entre catégories", "Barres", "`bar`, `barh`"],
          ["Une répartition de valeurs", "Histogramme", "`hist`"],
          ["Un lien entre deux mesures", "Nuage de points", "`scatter`"],
          ["Quelques parts d'un total", "Secteurs", "`pie`"],
        ]}
      />
      <p>
        Au-delà de quatre ou cinq parts, des barres se lisent mieux que des secteurs.
      </p>

      <h2>Des barres</h2>
      <p>
        <code>matplotlib.use("Agg")</code> prépare une image sans ouvrir de fenêtre. Retirez cette ligne et terminez par{" "}
        <code>plt.show()</code> pour voir le graphique à l'écran.
      </p>
      <ExemplePython nom="courbe" />

      <h2>Deux courbes et une légende</h2>
      <p>
        <code>plt.subplots()</code> donne une figure, l'image entière, et des axes, la zone où l'on dessine. Cette façon
        de faire convient à tous les graphiques, du plus simple au plus complet.
      </p>
      <ExemplePython nom="deux_courbes" />

      <h2>Plusieurs vues dans une image</h2>
      <ExemplePython nom="quatre_vues" />

      <h2>Un graphique honnête</h2>
      <ul>
        <li>Nommez les axes et donnez les unités.</li>
        <li>Faites partir les barres de zéro : une échelle coupée exagère les écarts.</li>
        <li>Ne comptez pas sur la seule couleur : une ligne en tirets aide ceux qui les distinguent mal.</li>
        <li>Indiquez la source et la date des données.</li>
      </ul>

      <h2>Les pièges courants</h2>
      <ul>
        <li>
          Appeler <code>savefig</code> après <code>plt.show()</code> : l'image peut être vide. Enregistrez d'abord.
        </li>
        <li>
          Tracer plusieurs graphiques à la suite sur la même figure : appelez <code>plt.close()</code> entre deux, ou
          créez une nouvelle figure.
        </li>
        <li>
          Des étiquettes coupées au bord : <code>figure.tight_layout()</code> ajuste les marges.
        </li>
      </ul>
      <p>
        Les données viennent d'un fichier ? Voir <Link href="/docs/guides/donnees">Analyser des données</Link>.
      </p>
    </>
  );
}
