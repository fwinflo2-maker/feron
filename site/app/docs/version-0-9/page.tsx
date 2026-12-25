import type { Metadata } from "next";
import Link from "next/link";
import { Code } from "@/components/Code";

export const metadata: Metadata = {
  title: "La version 0.9 en détail",
  description: "Renommer les membres d'une classe dans tout un projet, replier un bloc et changer de branche dans Feron IDE : ce qu'apporte Feron 0.9.",
};

export default function Version09() {
  return (
    <>
      <h1>La version 0.9 en détail</h1>
      <p className="chapo">Des outils qui comprennent mieux un projet : ses classes, ses listes d'objets et ses branches.</p>
      <p>
        Elle se trouve à la page <Link href="/telecharger">Télécharger</Link>. Le langage n'a pas changé : un programme de la 0.8.0
        marche tel quel.
      </p>

      <h2>Renommer un membre</h2>
      <p>
        Une méthode, un attribut ou un champ de <code>fiche</code> se renomme dans tous les fichiers du projet, avec les classes liées
        par l'héritage. Dans Feron IDE, placez le curseur sur le nom et appuyez sur F2.
      </p>
      <Code>{`classe Livre:
    constructeur(soi, titre, prix):
        soi.titre = titre
        soi.prix = prix

livres = [Livre("Atlas", 24), Livre("Contes", 12)]
pour livre dans livres:
    afficher(livre.titre)`}</Code>
      <p>
        Ici, renommer <code>titre</code> change aussi la dernière ligne : Feron a suivi les objets rangés dans la liste.
      </p>
      <p>
        Quand il n'est pas sûr de la classe d'un objet, il ne change rien et donne la ligne qui pose problème. Écrire le type du
        paramètre suffit souvent, par exemple <code>livre: Livre</code>.
      </p>

      <h2>Feron IDE</h2>
      <ul>
        <li>Un bloc se replie et se déplie, par la marge ou par Ctrl+Maj+K.</li>
        <li>La liste des fichiers montre ce qui a changé depuis la dernière version gardée avec Git.</li>
        <li>Une branche se change et se crée d'un clic sur son nom, sans le terminal.</li>
        <li>Entrée ne double plus le retrait d'une ligne placée après le curseur.</li>
      </ul>
      <p>
        Il reste expérimental, et sous Windows seulement. La page <Link href="/docs/ide">Feron IDE</Link> dit ce qui lui manque.
      </p>

      <h2>L'extension VS Code</h2>
      <p>
        Elle est publiée en préversion, à part de cette version. Un avertissement n'est plus montré comme une erreur, et « Exécuter »
        enregistre d'abord les fichiers Feron changés.
      </p>
      <p>
        La version précédente : <Link href="/docs/version-0-8">la 0.8 en détail</Link>.
      </p>
    </>
  );
}
