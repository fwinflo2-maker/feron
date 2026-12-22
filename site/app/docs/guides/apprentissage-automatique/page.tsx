import type { Metadata } from "next";
import Link from "next/link";
import { Code } from "@/components/Code";
import { Essai } from "@/components/Console";
import { ExemplePython } from "../../_python";

export const metadata: Metadata = {
  title: "Apprentissage automatique",
  description: "Comprendre l'apprentissage automatique en Feron : d'abord à la main avec NumPy, puis avec TensorFlow.",
};

export default function GuideApprentissage() {
  return (
    <>
      <h1>Apprentissage automatique</h1>
      <p className="chapo">
        Laisser le programme trouver une règle à partir d'exemples. D'abord à la main, pour comprendre, puis avec
        TensorFlow.
      </p>

      <h2>Quand s'en servir</h2>
      <p>
        L'apprentissage automatique convient quand on a beaucoup d'exemples et qu'on ne sait pas écrire la règle :
        reconnaître une image, estimer un prix. Si la règle est connue, un simple <code>si</code> est plus sûr, plus
        rapide et facile à expliquer.
      </p>

      <h2>1. L'idée, sans bibliothèque spécialisée</h2>
      <p>
        On cherche une droite qui passe par des points. Le programme part d'une droite quelconque, mesure son erreur, corrige un peu la
        pente et le départ, puis recommence. Toute la suite repose sur cette boucle.
      </p>
      <Essai>{`points = [(x / 10, 3 * x / 10 + 2) pour x dans intervalle(11)]
pente, départ = 0.0, 0.0
pas = 0.5

pour tour dans intervalle(1, 501):
    écarts = [(x, pente * x + départ - y) pour x, y dans points]
    pente -= pas * somme([e * x pour x, e dans écarts]) / longueur(points)
    départ -= pas * somme([e pour _, e dans écarts]) / longueur(points)
    si tour dans [1, 10, 100, 500]:
        erreur = somme([e * e pour _, e dans écarts]) / longueur(points)
        afficher(f"tour {tour:>3} : y = {pente:.2f}x + {départ:.2f}, erreur {erreur:.5f}")`}</Essai>
      <p>La règle cachée dans les points est y = 3x + 2 : le programme s'en approche tour après tour.</p>

      <h2>2. La même chose avec NumPy</h2>
      <p>Les boucles sur les points disparaissent : le calcul porte sur le tableau entier.</p>
      <ExemplePython nom="droite_numpy" />

      <h2>3. Laisser TensorFlow calculer les pentes</h2>
      <Code langue="texte">{`feron installer tensorflow`}</Code>
      <p>
        Sous Windows, installez d'abord le composant « Microsoft Visual C++ Redistributable » (x64), depuis le{" "}
        <a href="https://learn.microsoft.com/cpp/windows/latest-supported-vc-redist">site de Microsoft</a>. Sans lui,
        l'import échoue avec le message <code>Could not find the DLL(s) 'msvcp140_1.dll'</code>.
      </p>
      <p>
        TensorFlow est volumineux, et n'accepte que certaines versions de Python : consultez sa page d'installation avant
        de commencer. Il retient les opérations faites dans un bloc{" "}
        <Link href="/docs/avec">avec</Link>, puis en déduit dans quel sens corriger. Ici, la pente de x² + 2x vaut 2x + 2.
      </p>
      <ExemplePython nom="gradient_tensorflow" />

      <h2>4. Un premier modèle</h2>
      <p>
        Ce modèle a un seul neurone, c'est-à-dire une pente et un départ. <code>fit</code> fait tourner la boucle vue plus
        haut. Pour 2, qui ne fait pas partie des exemples, la règle cachée donne 8.
      </p>
      <ExemplePython nom="reseau_tensorflow" />

      <h2>La démarche, dans tous les cas</h2>
      <ol>
        <li>
          <Link href="/docs/guides/donnees">Regarder et nettoyer</Link> les données. C'est la plus grande part du travail.
        </li>
        <li>Mettre de côté une partie des exemples, que le modèle ne verra pas.</li>
        <li>Commencer par un modèle simple, qui sert de repère.</li>
        <li>Mesurer sur les exemples mis de côté, jamais sur ceux qui ont servi à apprendre.</li>
      </ol>

      <h2>Les pièges courants</h2>
      <ul>
        <li>
          Un modèle parfait sur ses exemples et mauvais ailleurs les a appris par cœur. Il faut plus de données ou un
          modèle plus simple.
        </li>
        <li>
          Un pas trop grand fait grandir l'erreur au lieu de la réduire. Remplacez <code>0.5</code> par <code>2</code>{" "}
          dans le premier programme pour le voir.
        </li>
        <li>
          Un modèle reproduit les injustices de ses données. Vérifiez-le séparément pour chaque groupe de personnes
          concerné.
        </li>
        <li>Vos résultats peuvent varier d'un ordinateur à l'autre, même avec un hasard fixé.</li>
      </ul>
    </>
  );
}
