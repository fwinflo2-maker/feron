import type { Metadata } from "next";
import { Code } from "@/components/Code";

export const metadata: Metadata = {
  title: "Pont Python",
  description: "Comment Feron appellera NumPy et les bibliothèques Python avec PyO3 et CPython embarqué.",
};

export default function PontPython() {
  return (
    <>
      <h1>Pont Python</h1>
      <p className="chapo">Utiliser NumPy et les bibliothèques Python depuis Feron, sans les réécrire.</p>
      <p className="note">Le pont est prévu en phase 3. Cette page décrit son fonctionnement visé.</p>

      <h2>L'objectif</h2>
      <p>Le premier test de validation est ce programme. Il doit afficher la moyenne des trois nombres, 2.0.</p>
      <Code>{`importer numpy comme np

x = np.array([1, 2, 3])
afficher(np.mean(x))`}</Code>

      <h2>Le fonctionnement</h2>
      <p>
        L'interpréteur embarquera CPython grâce à PyO3. L'évaluateur passera toujours par ce pont, seul point
        d'entrée vers Python. Le pont devra :
      </p>
      <ul>
        <li>importer un module Python avec la même syntaxe qu'un module Feron ;</li>
        <li>appeler ses fonctions et ses classes ;</li>
        <li>convertir les entiers, décimaux, textes, booléens, listes et dictionnaires ;</li>
        <li>transmettre les tableaux NumPy sans copie quand c'est possible ;</li>
        <li>transformer une exception Python en erreur Feron, avec le message d'origine.</li>
      </ul>

      <h2>Pourquoi CPython et pas PyPy</h2>
      <p>
        NumPy repose sur l'API C de CPython. PyPy est un autre interpréteur, et son support de NumPy reste partiel.
      </p>

      <h2>Les limites connues</h2>
      <ul>
        <li>Chaque passage entre Feron et Python a un coût : mieux vaut peu d'appels sur de grands tableaux.</li>
        <li>
          Le verrou global de Python (GIL) ne laisse qu'un seul fil exécuter du code Python à la fois. Le calcul
          parallèle reste donc limité côté Python.
        </li>
        <li>En version 1, Feron utilisera le Python installé sur l'ordinateur.</li>
      </ul>
    </>
  );
}
