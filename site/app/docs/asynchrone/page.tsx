import type { Metadata } from "next";
import Link from "next/link";
import { ExemplePython } from "../_python";

export const metadata: Metadata = {
  title: "Programmes asynchrones",
  description: "Écrire des fonctions asynchrones en Feron avec asynchrone et attendre, sur asyncio.",
};

export default function Asynchrone() {
  return (
    <>
      <h1>Programmes asynchrones</h1>
      <p className="chapo">Avancer sur plusieurs tâches pendant que certaines attendent.</p>
      <p className="note">
        Cette page s'appuie sur <code>asyncio</code>, livré avec Python. Les exemples s'exécutent sur votre ordinateur.
      </p>

      <h2>À quoi ça sert</h2>
      <p>
        Un programme passe souvent son temps à attendre : une page web, une base de données, une minuterie. Une fonction
        asynchrone rend la main pendant cette attente, et une autre avance. C'est utile pour de nombreuses attentes
        simultanées.
      </p>
      <p>
        Ce n'est pas un moyen d'accélérer un calcul : une seule tâche travaille à la fois. Pour un script qui fait une
        chose après l'autre, des fonctions ordinaires sont plus simples.
      </p>

      <h2>Deux tâches en même temps</h2>
      <p>
        <code>asynchrone fonction</code> définit la fonction. <code>attendre</code> attend un résultat en laissant
        avancer les autres. <code>asyncio.gather</code> lance plusieurs tâches et réunit leurs résultats, dans l'ordre où
        elles ont été données.
      </p>
      <ExemplePython nom="cuisine" />
      <p>
        La sauce commence en second mais termine en premier : pendant que le riz cuit, le programme s'en occupe. Dans le
        programme principal, <code>attendre</code> démarre la boucle d'asyncio ; il n'y a rien d'autre à écrire.
      </p>

      <h2>Limiter le nombre de tâches</h2>
      <p>
        Un sémaphore ne laisse passer qu'un certain nombre de tâches. Le mot <code>avec</code> convient aussi aux
        ressources asynchrones, et <code>pour</code> aux suites asynchrones : il n'y a pas de mot supplémentaire comme en
        Python.
      </p>
      <ExemplePython nom="guichets" />

      <h2>Ne pas attendre trop longtemps</h2>
      <ExemplePython nom="delai" />

      <h2>Les erreurs fréquentes</h2>
      <ul>
        <li>
          Appeler une fonction asynchrone sans <code>attendre</code> : elle ne s'exécute pas. L'appel donne seulement une
          tâche à attendre.
        </li>
        <li>
          Employer <code>time.sleep</code> dans une fonction asynchrone : tout le programme s'arrête. Prenez{" "}
          <code>asyncio.sleep</code>.
        </li>
        <li>
          Écrire <code>attendre</code> dans une fonction ordinaire appelée par une fonction asynchrone : ajoutez{" "}
          <code>asynchrone</code> devant <code>fonction</code>.
        </li>
        <li>
          Lancer un long calcul dans une tâche : les autres attendent qu'il finisse.
        </li>
      </ul>
      <p>
        <code>asynchrone</code> et <code>attendre</code> ne sont des mots du langage que dans ces constructions. Voir les{" "}
        <Link href="/docs/mots-cles">mots-clés</Link>.
      </p>
    </>
  );
}
