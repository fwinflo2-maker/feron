import type { Metadata } from "next";
import Link from "next/link";

export const metadata: Metadata = {
  title: "La version 0.13 en détail",
  description: "Dans Feron IDE, posez les éléments d'une fenêtre où vous voulez, à la souris, et lisez à côté le programme que le dessin écrit.",
};

export default function Version013() {
  return (
    <>
      <h1>La version 0.13 en détail</h1>
      <p className="chapo">Prenez un élément, posez-le où vous voulez.</p>
      <p>
        Elle se trouve à la page <Link href="/telecharger">Télécharger</Link>. Le langage n'a pas changé : un programme de la 0.12.0
        marche tel quel.
      </p>

      <h2>Placer à la souris</h2>
      <figure className="capture">
        <img src="/ecran/ide-libre.png" width={1280} height={800} alt="Feron IDE : un bouton posé au milieu de la page dessinée, hors de sa carte. À droite, sa position depuis la gauche et depuis le haut." />
        <figcaption>Le bouton reste là où la souris l'a lâché. Sa position se règle aussi en chiffres.</figcaption>
      </figure>
      <ul>
        <li>L'élément suit la souris et reste au point exact où vous le lâchez. Les autres ne bougent pas.</li>
        <li>Tout près d'un voisin, il s'aligne sur son bord ou son milieu. Un trait le montre.</li>
        <li>Les flèches le déplacent d'un point, et de dix avec Maj.</li>
        <li>Échap abandonne le geste. Ctrl+Z l'annule d'un seul coup.</li>
      </ul>
      <p>
        La page dessinée a la taille de la fenêtre du programme : ce que vous placez se retrouve au même endroit une fois le programme
        lancé. Cliquez sur le titre de la fenêtre pour changer cette taille.
      </p>
      <p className="note">
        <strong>Si la fenêtre doit s'agrandir.</strong> Une place choisie ainsi est fixe. Pour une interface qui s'adapte, éteignez{" "}
        <strong>Placement libre</strong> au-dessus de la page : les éléments se rangent l'un après l'autre.
      </p>

      <h2>Voir le code du dessin</h2>
      <figure className="capture">
        <img src="/ecran/ide-libre-code.png" width={1280} height={800} alt="Feron IDE : à gauche le programme, où l'élément choisi est surligné avec sa position, à droite la page dessinée." />
        <figcaption>Un clic sur un élément montre sa ligne dans le programme.</figcaption>
      </figure>
      <p>
        Cliquez sur <strong>Voir le code</strong>, au-dessus de la page. Chaque geste s'écrit aussitôt dans le programme. Vous pouvez
        aussi le changer à la main : le dessin suit.
      </p>

      <p>
        La version précédente : <Link href="/docs/version-0-12">la 0.12 en détail</Link>.
      </p>
    </>
  );
}
