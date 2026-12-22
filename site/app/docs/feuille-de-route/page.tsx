import type { Metadata } from "next";
import Link from "next/link";
import { PHASES } from "@/lib/site";

export const metadata: Metadata = {
  title: "Feuille de route",
  description: "Les quatre phases du projet Feron, les critères de la version 1 et ce qui en est exclu.",
};

export default function FeuilleDeRoute() {
  return (
    <>
      <h1>Feuille de route</h1>
      <p className="chapo">
        Quatre phases. Chacune a un critère à remplir avant de passer à la suivante. Les dates ne sont
        pas encore fixées.
      </p>
      <ol className="phases">
        {PHASES.map((p) => (
          <li key={p.nom} className={p.faite ? "faite" : undefined}>
            <h3>{p.nom}</h3>
            <p>{p.contenu}</p>
            <p className="porte">
              <strong>{p.faite ? "Critère rempli" : "Critère à remplir"}</strong>
              {p.porte}
            </p>
          </li>
        ))}
      </ol>

      <h2>Les critères de la version 1</h2>
      <ul>
        <li>Un programme d'exemple par fonction du langage donne le bon résultat.</li>
        <li>Les erreurs indiquent la ligne et la colonne.</li>
        <li>L'appel de NumPy sur un tableau renvoie le résultat attendu.</li>
        <li>Une exception Python s'affiche comme une erreur Feron.</li>
        <li>Aucun programme invalide de la suite de tests ne fait planter l'interpréteur.</li>
        <li>Les tests passent sur Windows, Linux et macOS.</li>
        <li>Un comparatif de vitesse est publié.</li>
      </ul>

      <h2>Ce qui reste à faire</h2>
      <p>
        Stabiliser le langage pour qu'un programme écrit aujourd'hui fonctionne encore demain, vérifier chaque version sur
        les trois systèmes, et mesurer la vitesse avec une méthode que chacun pourra refaire. Les écarts connus avec
        Python sont dans <Link href="/docs/depuis-python">Venir de Python</Link>.
      </p>

      <h2>Hors de la version 1</h2>
      <p>
        Pour livrer, le périmètre reste tenu. Ne sont pas prévus dans cette version : la compilation native ou JIT, le
        débogueur graphique, un gestionnaire de paquets propre à Feron, la concurrence avancée, le support mobile et les
        extensions pour éditeurs de code.
      </p>
    </>
  );
}
