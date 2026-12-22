import type { Metadata } from "next";
import Link from "next/link";
import { VERSION } from "@/lib/site";

export const metadata: Metadata = {
  title: "Notes de version",
  description: "Ce que contient chaque version de Feron.",
};

export default function Nouveautes() {
  return (
    <>
      <h1>Notes de version</h1>
      <p className="chapo">Ce que chaque version apporte au langage.</p>

      <h2>Feron {VERSION}, décembre 2026</h2>
      <p>Un programme complet s'exécute. La porte 2 est atteinte.</p>
      <h3>Langage</h3>
      <ul>
        <li>
          <Link href="/docs/instructions">Variables, conditions et boucles</Link>, avec <code>arrêter</code> et{" "}
          <code>continuer</code>.
        </li>
        <li>
          <Link href="/docs/fonctions">Fonctions</Link> récursives, imbriquées ou données en paramètre.
        </li>
        <li>
          <Link href="/docs/collections">Listes, tuples et dictionnaires</Link>, positions, tranches et appartenance avec{" "}
          <code>dans</code>.
        </li>
        <li>
          <code>essayer</code>, <code>sauf</code> et <code>échouer</code> pour signaler et rattraper une erreur.
        </li>
        <li>
          Les <Link href="/docs/fonctions-fournies">fonctions fournies</Link>, de <code>longueur</code> à{" "}
          <code>somme</code>.
        </li>
      </ul>
      <h3>Outils</h3>
      <ul>
        <li>La console interactive garde les variables et accepte les blocs, terminés par une ligne vide.</li>
        <li>Une erreur dans une fonction montre aussi la ligne de l'appel.</li>
        <li>Une faute de frappe dans un nom donne une suggestion.</li>
        <li>Dans le navigateur, un programme sans fin s'arrête sans bloquer la page.</li>
      </ul>

      <h2>Feron 0.1.0, décembre 2026</h2>
      <p>Première version : l'interpréteur évalue des expressions. La porte 1 est atteinte.</p>
      <h3>Langage</h3>
      <ul>
        <li>Entiers, décimaux, textes, booléens et rien.</li>
        <li>
          Calcul, comparaisons enchaînées, <code>et</code>, <code>ou</code>, <code>non</code>, parenthèses sur plusieurs
          lignes.
        </li>
        <li>La fonction <code>afficher</code> et les commentaires.</li>
        <li>Tous les mots-clés sont reconnus ; ceux des phases suivantes annoncent leur arrivée.</li>
      </ul>
      <h3>Outils</h3>
      <ul>
        <li>Exécution de fichiers, console interactive, affichage des jetons et de l'arbre.</li>
        <li>Erreurs en français, avec ligne, colonne, extrait et aide.</li>
        <li>
          L'interpréteur dans le navigateur, avec la <Link href="/console">console</Link> et la{" "}
          <Link href="/visite">visite guidée</Link>.
        </li>
        <li>
          L'<Link href="/atelier">atelier</Link>, qui anime le calcul d'une expression étape par étape.
        </li>
      </ul>

      <h2>Prochaine version</h2>
      <p>
        L'import de modules et l'appel de NumPy, avec le pont Python. Voir la{" "}
        <Link href="/docs/feuille-de-route">feuille de route</Link>.
      </p>
    </>
  );
}
