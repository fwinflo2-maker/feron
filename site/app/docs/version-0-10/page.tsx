import type { Metadata } from "next";
import Link from "next/link";
import { Code } from "@/components/Code";

export const metadata: Metadata = {
  title: "La version 0.10 en détail",
  description: "Le dessin de Feron IDE refait, des tailles à la souris, un accueil avec les projets récents, et ce qu'il faut corriger dans un ancien programme.",
};

export default function Version010() {
  return (
    <>
      <h1>La version 0.10 en détail</h1>
      <p className="chapo">Dessiner une interface à la souris, tailles comprises.</p>
      <p>
        Elle se trouve à la page <Link href="/telecharger">Télécharger</Link>. Deux cas demandent de corriger un programme de la
        0.9.0 : ils sont plus bas.
      </p>

      <h2>Le dessin de Feron IDE</h2>
      <figure className="capture">
        <img src="/ecran/ide-dessin.png" width={1280} height={800} alt="Feron IDE : à gauche les éléments à poser et la structure de la page, au milieu le programme, à droite la page dessinée et les réglages du bouton choisi, entouré de poignées." />
        <figcaption>Le bouton choisi a huit poignées. Le code change avec lui.</figcaption>
      </figure>
      <ul>
        <li>Un bouton, un champ, une grille, une carte ou un texte change de taille en tirant une de ses poignées.</li>
        <li>La taille s'aligne sur celle des voisins, et s'affiche pendant le geste.</li>
        <li>Deux clics sur un bord la rendent automatique. Ctrl+Z annule.</li>
        <li>Les éléments à poser et la structure de la page sont à gauche, les réglages à droite.</li>
      </ul>
      <p>
        Le geste s'écrit dans le programme, par exemple <code>largeur=160</code>. La page <Link href="/docs/ide">Feron IDE</Link>{" "}
        donne le reste.
      </p>

      <h2>L'ouverture</h2>
      <p>
        L'IDE rouvre votre dernier projet. S'il n'y en a pas, il montre un accueil avec les projets récents, et non plus votre
        dossier personnel. <strong>Fermer le dossier</strong> y revient.
      </p>

      <h2>Ce qu'il faut corriger</h2>
      <h3>Une fiche comme clé de dictionnaire</h3>
      <p>
        Deux fiches égales donnaient deux clés différentes. Feron refuse maintenant une <code>fiche</code>, un objet dont la classe
        définit <code>__égal__</code>, une <code>Date</code> ou un <code>Montant</code> comme clé. Prenez un de ses champs, ou
        un tuple de champs :
      </p>
      <Code>{`fiche Livre:
    titre: texte
    prix: entier

livre = Livre("Atlas", 24)
stock = {}
stock[livre.titre] = 3`}</Code>
      <h3>Un élément de grille avec sa taille</h3>
      <p>
        Avec le module <code>écran</code>, la <code>largeur</code> ou la <code>hauteur</code> donnée à un élément de{" "}
        <code>Grille</code> était ignorée. Elle compte maintenant. Retirez-la pour qu'il remplisse sa case.
      </p>

      <h2>Trois mots stables</h2>
      <p>
        <code>renvoyer</code>, <code>rattraper</code> et <code>enfin</code> sont déclarés stables : un
        programme qui les emploie gardera son résultat dans les versions 1.x.
      </p>
      <p>
        La version précédente : <Link href="/docs/version-0-9">la 0.9 en détail</Link>.
      </p>
    </>
  );
}
