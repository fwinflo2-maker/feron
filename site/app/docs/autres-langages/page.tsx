import type { Metadata } from "next";
import Link from "next/link";
import { Code } from "@/components/Code";
import { Tableau } from "../_tableau";

export const metadata: Metadata = {
  title: "Les bibliothèques des autres langages",
  description: "Importer dans Feron une bibliothèque JavaScript, Java, PHP, Ruby, C# ou C : installer, importer, employer, et les limites.",
};

export default function AutresLangages() {
  return (
    <>
      <h1>Les bibliothèques des autres langages</h1>
      <p className="chapo">Feron emploie les bibliothèques de Python, JavaScript, Java, PHP, Ruby, C# et C. L'écriture est la même partout.</p>
      <Code langue="feron">{`importer lodash depuis javascript
importer Carbon depuis php.Carbon
importer ArrayList depuis java.util

afficher(lodash.chunk([1, 2, 3, 4, 5], 2))
afficher(Carbon.create(2026, 12, 31).addDay().toDateString())`}</Code>
      <Code langue="texte" titre="Ce qui s'affiche">{`[[1, 2], [3, 4], [5]]
2027-01-01`}</Code>
      <p>
        Expérimental, depuis la 0.14.0. Pour Python, voyez <Link href="/docs/python">Utiliser une bibliothèque</Link>.
      </p>

      <h2>Ce qu'il faut sur l'ordinateur</h2>
      <Tableau
        titres={["Langage", "Vous écrivez", "Programme employé"]}
        lignes={[
          ["JavaScript", "`depuis javascript`", "Node"],
          ["Java", "`depuis java.util`", "Le JDK, 11 ou plus récent"],
          ["PHP", "`depuis php`", "PHP"],
          ["Ruby", "`depuis ruby`", "Ruby"],
          ["C#", "`depuis csharp`", "PowerShell : déjà là sous Windows, `pwsh` ailleurs"],
          ["C", "`depuis c`", "Python, compris avec Feron"],
        ]}
      />
      <p>Un programme qui n'importe rien d'un langage n'a pas besoin de lui.</p>

      <h2>Installer</h2>
      <Code langue="texte">{`feron installer npm:lodash
feron installer composer:nesbot/carbon
feron installer gem:kramdown
feron installer maven:com.google.code.gson:gson:2.11.0
feron installer nuget:Newtonsoft.Json`}</Code>
      <p>
        La liste s'écrit dans <code>langages.txt</code>. Sur une autre machine, <code>feron installer</code> la relit. npm, Composer et
        RubyGems installent aussi ce dont la bibliothèque dépend ; pour Maven et NuGet, ajoutez les dépendances une à une.
      </p>

      <h2>Employer</h2>
      <ul>
        <li>
          Une classe s'appelle comme en Feron : <code>ArrayList([3, 1, 2])</code>. Attributs, méthodes, <code>[…]</code>,{" "}
          <code>pour</code>, <code>longueur</code> et <code>dans</code> marchent.
        </li>
        <li>Nombres, textes, booléens, listes et dictionnaires passent d'un langage à l'autre par copie.</li>
        <li>
          Vos fonctions se donnent à la bibliothèque : <code>liste.sort(fonction(a, b): b - a)</code>.
        </li>
        <li>
          <code>attendre</code> attend une promesse JavaScript ou une tâche C#.
        </li>
        <li>
          Une erreur du langage devient une <code>ErreurLangage</code>, à rattraper comme les autres.
        </li>
      </ul>
      <p>
        Un module dont le nom ne s'écrit pas en Feron se charge ainsi : <code>importer javascript</code>, puis{" "}
        <code>javascript.charger("@equipe/outil")</code>.
      </p>

      <h2>Limites</h2>
      <ul>
        <li>
          Chaque langage tourne dans son propre programme. Un appel coûte un aller-retour : donnez une liste entière plutôt que mille
          valeurs une à une.
        </li>
        <li>Un objet d'un langage ne se donne pas à un autre. Passez par des valeurs de Feron.</li>
        <li>
          Un nombre <code>exact</code> se convertit d'abord, avec <code>décimal(…)</code> ou <code>texte(…)</code>.
        </li>
      </ul>
    </>
  );
}
