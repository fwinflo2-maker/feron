import type { Metadata } from "next";
import Link from "next/link";
import { ExemplePython } from "../_python";
import { Tableau } from "../_tableau";

export const metadata: Metadata = {
  title: "Choisir une bibliothèque",
  description: "Calcul, données, graphiques, web, apprentissage automatique, bases de données : par où commencer en Feron.",
};

export default function ParDomaine() {
  return (
    <>
      <h1>Choisir une bibliothèque</h1>
      <p className="chapo">Un point de départ par domaine, avec un programme court et le guide qui va plus loin.</p>
      <Tableau
        titres={["Pour", "Bibliothèque", "Installation"]}
        lignes={[
          ["Calculer sur des tableaux", "NumPy", "`feron installer numpy`"],
          ["Analyser des données", "pandas", "`feron installer pandas`"],
          ["Tracer des graphiques", "matplotlib", "`feron installer matplotlib`"],
          ["Créer un site web", "Flask", "`feron installer flask`"],
          ["Lire des pages et des services web", "requests", "`feron installer requests`"],
          ["Apprendre à partir d'exemples", "TensorFlow", "`feron installer tensorflow`"],
          ["Interroger une base de données", "`sqlite3`", "Livré avec Python"],
          ["Dates, fichiers, statistiques, JSON, CSV", "`datetime`, `pathlib`, `statistics`, `json`, `csv`", "Livrés avec Python"],
        ]}
      />
      <p>
        La page <Link href="/docs/bibliotheques-approuvees">Bibliothèques pour Feron</Link> en présente d'autres,
        rangées par usage. Cette liste n'est pas une limite : toute bibliothèque installée dans votre Python{" "}
        <Link href="/docs/python">s'importe</Link> de la même façon.
      </p>

      <h2>Calculer avec NumPy</h2>
      <p>
        Un tableau NumPy applique un calcul à tous ses éléments d'un coup, bien plus vite qu'une boucle. Une virgule
        entre crochets choisit la ligne et la colonne ; <code>@</code> multiplie deux matrices.
      </p>
      <ExemplePython nom="tableaux" />
      <p>NumPy sait aussi résoudre un système d'équations :</p>
      <ExemplePython nom="equations" />

      <h2>Analyser des données avec pandas</h2>
      <p>pandas range les données dans un tableau dont les colonnes ont un nom, comme une feuille de calcul.</p>
      <ExemplePython nom="ventes" />
      <p>
        Le guide <Link href="/docs/guides/donnees">Analyser des données</Link> part d'un vrai fichier et de ses défauts.
      </p>

      <h2>Tracer avec matplotlib</h2>
      <ExemplePython nom="courbe" />
      <p>
        Courbes, histogrammes et réglages sont dans <Link href="/docs/guides/graphiques">Tracer un graphique</Link>.
      </p>

      <h2>Répondre à des requêtes avec Flask</h2>
      <ExemplePython nom="site_web" />
      <p>
        Le guide <Link href="/docs/guides/site-web">Créer un site web</Link> explique ce programme et ajoute un
        formulaire.
      </p>

      <h2>Lire une page avec requests</h2>
      <p>
        Le réseau peut toujours manquer : fixez une durée maximale et prévoyez l'échec.
      </p>
      <ExemplePython nom="page_web" />

      <h2>Apprendre avec TensorFlow</h2>
      <p>TensorFlow calcule les pentes d'une fonction, ce qui permet d'ajuster un modèle à des exemples.</p>
      <ExemplePython nom="gradient_tensorflow" />
      <p>
        La démarche complète est dans{" "}
        <Link href="/docs/guides/apprentissage-automatique">Apprentissage automatique</Link>.
      </p>

      <h2>Interroger une base avec sqlite3</h2>
      <ExemplePython nom="base_de_donnees" />
      <p>
        La suite est dans <Link href="/docs/guides/base-de-donnees">Interroger une base de données</Link>.
      </p>

      <h2>La bibliothèque standard</h2>
      <p>Elle est livrée avec Python et couvre déjà beaucoup de besoins courants.</p>
      <p>
        Pour les dates, le hasard ou les moyennes, Feron a aussi ses{" "}
        <Link href="/docs/bibliotheque">propres modules</Link>, en français.
      </p>
      <ExemplePython nom="statistiques" />
      <ExemplePython nom="dates" />
    </>
  );
}
