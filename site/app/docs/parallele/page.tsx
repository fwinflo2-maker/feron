import type { Metadata } from "next";
import Link from "next/link";
import { Code } from "@/components/Code";

export const metadata: Metadata = {
  title: "Calculer sur plusieurs cœurs",
  description: "Le module parallèle de Feron répartit un calcul sur plusieurs cœurs, sans données partagées.",
};

export default function Parallele() {
  return (
    <>
      <h1>Calculer sur plusieurs cœurs</h1>
      <p className="chapo">
        <code>parallèle</code> répartit des calculs sur les cœurs de l'ordinateur et rend les résultats dans l'ordre.
      </p>
      <p className="note">Module expérimental, depuis la 0.6.0.</p>
      <Code titre="premiers.fe">{`importer parallèle

fonction premier(n):
    si n < 2:
        retourner faux
    pour d dans intervalle(2, entier(n ** 0.5) + 1):
        si n % d == 0:
            retourner faux
    retourner vrai

fonction compter(borne):
    retourner longueur([n pour n dans intervalle(borne) si premier(n)])

afficher(parallèle.appliquer(compter, [1000, 10000, 100000]))
afficher(parallèle.ensemble(fonction(): compter(100), fonction(): "fini"))`}</Code>
      <Code langue="texte" titre="feron premiers.fe">{`[168, 1229, 9592]
[25, "fini"]`}</Code>

      <h2>Deux fonctions</h2>
      <ul>
        <li>
          <code>appliquer(fonction, valeurs)</code> appelle la fonction pour chaque valeur.
        </li>
        <li>
          <code>ensemble(a, b)</code> lance plusieurs fonctions sans paramètre.
        </li>
      </ul>

      <h2>Ce qu'il faut savoir</h2>
      <ul>
        <li>Chaque tâche travaille sur une copie de ses données : ce qu'elle modifie ne revient pas, seul son résultat revient.</li>
        <li>Le résultat ne dépend pas du nombre de cœurs. Si plusieurs tâches échouent, l'erreur est celle de la première.</li>
        <li>Une tâche n'emploie pas Python.</li>
        <li>Copier coûte du temps : pour de petits calculs, une boucle ordinaire est plus rapide.</li>
      </ul>
      <p>
        Les temps relevés sont dans <Link href="/docs/mesures">Mesures</Link>.
      </p>
    </>
  );
}
