import type { Metadata } from "next";
import Link from "next/link";
import { GENERATIONS, PHASES } from "@/lib/site";

export const metadata: Metadata = {
  title: "Feuille de route",
  description: "Les cinq générations de Feron, les phases de la version 1, ses critères et ce qui en est exclu.",
};

export default function FeuilleDeRoute() {
  return (
    <>
      <h1>Feuille de route</h1>
      <p className="chapo">
        Cinq générations, de la version 1 à la comparaison avec les langages établis. Seule la première est en cours, et
        aucune date n'est fixée.
      </p>
      <ol className="phases">
        {GENERATIONS.map((g) => (
          <li key={g.nom} className={g.encours ? "faite" : undefined}>
            <h3>{g.nom}</h3>
            <p>{g.texte}</p>
            <p className="porte">
              <strong>{g.encours ? "En cours. Critère à remplir" : "Envisagé. Critère à remplir"}</strong>
              {g.critere}
            </p>
          </li>
        ))}
      </ol>
      <p>
        Les générations suivantes sont une ambition : leur contenu peut changer. Les raisons de cet ordre sont dans la page{" "}
        <Link href="/docs/vision">Vision</Link>.
      </p>

      <h2>La première génération, phase par phase</h2>
      <p>Chaque phase a un critère à remplir avant de passer à la suivante.</p>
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
        <li>
          Un comparatif de vitesse est publié. Un <Link href="/docs/mesures">relevé de neuf programmes</Link> est en ligne ; il reste à
          l'étendre à Linux et macOS.
        </li>
      </ul>

      <h2>Ce qui reste à faire</h2>
      <p>
        Stabiliser le langage pour qu'un programme écrit aujourd'hui fonctionne encore demain, vérifier chaque version sur
        les trois systèmes, et refaire les mesures à chaque version. Les écarts connus avec
        Python sont dans <Link href="/docs/depuis-python">Venir de Python</Link>.
      </p>

      <h2>Hors de la version 1</h2>
      <p>
        Pour livrer, le périmètre reste tenu. Ne sont pas prévus dans cette version : la compilation native ou JIT, le
        débogueur graphique, un catalogue de paquets en ligne, la concurrence avancée et le support mobile. Les outils pour
        éditeurs de code avancent à part, sans retenir la version 1 : leur ordre est dans{" "}
        <Link href="/construire#outils">Construire</Link>.
      </p>
    </>
  );
}
