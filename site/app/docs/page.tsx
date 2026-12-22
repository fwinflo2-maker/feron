import type { Metadata } from "next";
import Link from "next/link";
import { Essai } from "@/components/Console";

export const metadata: Metadata = {
  title: "Documentation",
  description: "Présentation du langage Feron : objectifs, principes et état d'avancement.",
};

export default function Presentation() {
  return (
    <>
      <h1>Documentation de Feron</h1>
      <p className="chapo">
        Feron est un langage de programmation à la syntaxe proche de Python, avec des mots-clés en français. Son
        interpréteur est écrit en Rust.
      </p>
      <Essai>{`fonction saluer(nom):
    afficher("Bonjour,", nom, "!")

pour nom dans ["Awa", "Boris"]:
    saluer(nom)`}</Essai>
      <p>
        Tous les exemples munis d'un bouton Exécuter tournent dans votre navigateur, avec le même interpréteur que
        sur un ordinateur. Rien n'est envoyé à un serveur.
      </p>

      <h2>Ce qui fonctionne aujourd'hui</h2>
      <p>Les deux premières phases du projet sont réalisées. Feron sait :</p>
      <ul>
        <li>calculer, comparer et manipuler des textes ;</li>
        <li>
          retenir des valeurs, choisir et répéter, avec les <Link href="/docs/instructions">variables et les blocs</Link>{" "}
          ;
        </li>
        <li>
          découper un programme en <Link href="/docs/fonctions">fonctions</Link>, récursives ou non ;
        </li>
        <li>
          ranger des données dans des <Link href="/docs/collections">listes et des dictionnaires</Link> ;
        </li>
        <li>expliquer chaque erreur avec sa ligne, sa colonne et une aide, et la rattraper dans le programme.</li>
      </ul>
      <p>
        L'import de modules et l'appel de NumPy arrivent en phase 3. La{" "}
        <Link href="/docs/feuille-de-route">feuille de route</Link> détaille la suite.
      </p>

      <h2>Les principes</h2>
      <ul>
        <li>
          <strong>Simplicité d'abord.</strong> Peu de mots-clés, une seule façon claire de faire une chose.
        </li>
        <li>
          <strong>Réutiliser plutôt que réécrire.</strong> Feron appellera les bibliothèques Python existantes.
        </li>
        <li>
          <strong>Sûreté.</strong> Le noyau n'utilise pas de code Rust « unsafe » : le compilateur l'interdit.
        </li>
        <li>
          <strong>Évolutivité.</strong> Le noyau reste petit, les fonctions avancées arrivent par modules.
        </li>
      </ul>

      <h2>D'où vient le nom</h2>
      <p>
        Feron vient du latin « ferō », porter : un langage qui porte Rust et Python ensemble. Dans le logo, l'aile
        du F porte une flamme, celle du fer que l'on forge.
      </p>
    </>
  );
}
