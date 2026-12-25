import type { Metadata } from "next";
import Link from "next/link";
import { Code } from "@/components/Code";
import { ExemplePython } from "../_python";

export const metadata: Metadata = {
  title: "Utiliser une bibliothèque Python",
  description: "Importer NumPy, pandas, Flask ou toute bibliothèque Python installée dans un programme Feron.",
};

export default function BibliothequesPython() {
  return (
    <>
      <h1>Utiliser une bibliothèque Python</h1>
      <p className="chapo">
        Python compte des centaines de milliers de bibliothèques. Un programme Feron les importe directement, sans
        traduction ni adaptation.
      </p>
      <ExemplePython nom="moyenne" />

      <h2>À quoi ça sert</h2>
      <p>
        Une bibliothèque apporte un travail déjà fait et éprouvé : calculer sur de grands tableaux, dessiner un
        graphique, répondre à des requêtes web, lire un format de fichier. Votre programme garde la syntaxe de Feron ;
        les noms de la bibliothèque restent ceux de sa documentation, <code>np.array</code> par exemple.
      </p>
      <p>
        Pour un petit calcul ou une boucle simple, les <Link href="/docs/fonctions-fournies">fonctions fournies</Link>{" "}
        suffisent, et le programme reste utilisable sans Python.
      </p>

      <h2>Ce qu'il faut installer</h2>
      <ol>
        <li>
          Python. Les versions de Feron à télécharger le contiennent. Sinon, prenez Python 3.9 ou plus récent sur{" "}
          <a href="https://www.python.org/downloads/">python.org</a>.
        </li>
        <li>La bibliothèque elle-même, dans votre projet :</li>
      </ol>
      <Code langue="texte">{`feron installer numpy pandas`}</Code>
      <p>
        La page <Link href="/docs/bibliotheques-approuvees">Bibliothèques pour Feron</Link> donne la commande et un
        exemple pour chacune de sa liste. <Link href="/docs/bibliotheques-fonctionnement">Comment ça marche</Link> dit
        ce que fait cette commande. La bibliothèque standard,
        c'est-à-dire <code>math</code>, <code>json</code>, <code>datetime</code> et les autres modules livrés avec
        Python, n'a pas besoin d'être installée. Pour vérifier que tout est en place :
      </p>
      <Code langue="texte">{`feron python`}</Code>

      <h2>Quelles bibliothèques fonctionnent</h2>
      <p>
        Aucune liste ne limite votre choix. Feron charge un vrai Python, celui du projet, de Feron ou de votre ordinateur : si la bibliothèque s'installe et
        s'importe dans ce Python, elle s'importe aussi dans Feron, y compris celles qui sont écrites en C ou en Rust. Les essais du projet portent sur NumPy, pandas, matplotlib,
        scikit-learn, TensorFlow, Flask, requests et une partie de la bibliothèque standard. La page <Link href="/docs/python-exemples">Choisir selon le domaine</Link> donne un point de départ pour chaque
        usage.
      </p>

      <h2>Importer</h2>
      <p>
        Les formes sont les mêmes que pour un <Link href="/docs/modules">module Feron</Link>. Si un fichier{" "}
        <code>.feron</code> du projet porte le même nom, c'est lui qui est pris.
      </p>
      <ExemplePython nom="imports" />

      <p>
        Les fonctions que Python fournit sans import, et qui n'ont pas d'équivalent en Feron, se trouvent dans le module{" "}
        <code>builtins</code>.
      </p>
      <ExemplePython nom="ensembles" />

      <h2>Appeler</h2>
      <p>
        Les arguments nommés gardent leur nom Python. <code>vrai</code>, <code>faux</code> et <code>rien</code>{" "}
        deviennent <code>True</code>, <code>False</code> et <code>None</code>.
      </p>
      <ExemplePython nom="options" />

      <h2>Donner ses fonctions à Python</h2>
      <p>
        Une fonction Feron peut être passée à une bibliothèque, qui l'appelle comme une fonction Python. C'est ainsi que
        l'on traite un clic, une requête ou chaque élément d'un tableau.
      </p>
      <ExemplePython nom="fonctions_donnees" />

      <h2>Employer des classes et des décorateurs Python</h2>
      <p>
        Une <Link href="/docs/classes">classe</Link> Feron peut hériter d'une classe Python, et un{" "}
        <Link href="/docs/decorateurs">décorateur</Link> Python s'applique à une fonction ou à une classe Feron.
      </p>
      <ExemplePython nom="classe_python" />

      <h2>Si l'import échoue</h2>
      <ul>
        <li>
          Le module est introuvable : installez la bibliothèque avec <code>feron installer</code>. Son nom
          d'installation est parfois différent du nom importé : <code>pillow</code> s'importe <code>PIL</code>. Voir{" "}
          <Link href="/docs/bibliotheques-fonctionnement">le tableau des noms</Link>.
        </li>
        <li>
          La bibliothèque est installée ailleurs : <code>feron python</code> montre le Python employé.
        </li>
        <li>
          La bibliothèque ne prend pas en charge votre version de Python : c'est à elle de publier une version adaptée.
          Installez une version de Python qu'elle accepte.
        </li>
        <li>
          Sous Windows, TensorFlow demande en plus le composant « Microsoft Visual C++ Redistributable » (x64), à installer
          depuis le{" "}
          <a href="https://learn.microsoft.com/cpp/windows/latest-supported-vc-redist">site de Microsoft</a>. Sans lui,
          l'import échoue avec le message <code>Could not find the DLL(s) 'msvcp140_1.dll'</code>. Python seul a le même
          besoin.
        </li>
        <li>
          Vous êtes dans la console de ce site : elle n'a pas Python. Exécutez le programme sur votre ordinateur.
        </li>
      </ul>
      <p>
        Pour savoir ce que deviennent les listes, les nombres et les erreurs en passant de l'un à l'autre, lisez{" "}
        <Link href="/docs/python-echanges">Échanges et limites</Link>.
      </p>
    </>
  );
}
