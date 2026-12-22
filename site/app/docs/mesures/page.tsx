import { readFileSync } from "node:fs";
import { join } from "node:path";
import type { Metadata } from "next";
import Link from "next/link";
import { Code } from "@/components/Code";
import rapport from "@/contenu/mesures.json";
import { Tableau } from "../_tableau";

export const metadata: Metadata = {
  title: "Mesures",
  description: "Feron et Python comparés sur cinq programmes équivalents : temps, mémoire, méthode et limites.",
};
export const dynamic = "force-static";

const PROGRAMMES: { id: keyof typeof rapport.programmes; nom: string; texte: string }[] = [
  { id: "bonjour", nom: "Afficher un mot", texte: "Presque tout le temps passe dans le démarrage." },
  { id: "boucle", nom: "Trois millions de tours", texte: "Une boucle, une condition et une addition." },
  { id: "premiers", nom: "Nombres premiers", texte: "Une grande liste, lue et modifiée jusqu'à 600 000." },
  { id: "fibonacci", nom: "Appels de fonction", texte: "Une fonction qui s'appelle elle-même des centaines de milliers de fois." },
  { id: "textes", nom: "Textes et dictionnaire", texte: "600 000 textes formatés, comptés dans un dictionnaire." },
];

const nombre = (n: number, decimales = 0) =>
  n.toLocaleString("fr-FR", { minimumFractionDigits: decimales, maximumFractionDigits: decimales });

/** « Feron, 1,4 fois plus rapide » ; sous 10 % d'écart, les deux se valent. */
function ecart(feron: number, python: number) {
  const rapide = feron < python ? "Feron" : "Python";
  const rapport = Math.max(feron, python) / Math.min(feron, python);
  return rapport < 1.1 ? "Équivalents" : `${rapide}, ${nombre(rapport, 1)} fois plus rapide`;
}

const lire = (nom: string) => readFileSync(join(process.cwd(), "public/mesures", nom), "utf8").trimEnd();

export default function Mesures() {
  return (
    <>
      <h1>Mesures</h1>
      <p className="chapo">
        Feron et Python sur les mêmes programmes. Les résultats sont montrés tels quels, y compris quand Feron perd.
      </p>

      <h2>Le temps</h2>
      <p>
        Durée totale en millisecondes, du lancement à la fin, pour le meilleur de {rapport.essais} essais. Moins, c'est
        mieux.
      </p>
      <Tableau
        titres={["Programme", "Feron", "Python", "Résultat"]}
        lignes={PROGRAMMES.map(({ id, nom }) => {
          const { feron, python } = rapport.programmes[id];
          return [nom, nombre(feron.minimum), nombre(python.minimum), ecart(feron.minimum, python.minimum)];
        })}
      />

      <h2>La mémoire</h2>
      <p>Mémoire maximale occupée par le programme, en mébioctets (Mio).</p>
      <Tableau
        titres={["Programme", "Feron", "Python"]}
        lignes={PROGRAMMES.map(({ id, nom }) => {
          const { feron, python } = rapport.programmes[id];
          return [nom, nombre(feron.memoire, 1), nombre(python.memoire, 1)];
        })}
      />

      <h2>Ce que ces chiffres disent, et ne disent pas</h2>
      <ul>
        <li>Feron démarre vite et occupe peu de mémoire. C'est utile pour de petits outils lancés souvent.</li>
        <li>Python garde l'avantage sur les appels de fonction et sur la fabrication de textes. Ce sont deux chantiers du moteur.</li>
        <li>
          Cinq petits programmes sur un seul ordinateur ne classent pas deux langages. Ils servent de point de départ, pour
          voir si Feron progresse d'une version à l'autre.
        </li>
        <li>
          Les gros calculs de Python passent par des bibliothèques comme NumPy, absentes d'ici. Feron emploie{" "}
          <Link href="/docs/python">les mêmes</Link>.
        </li>
        <li>Les langages compilés, comme Rust, C ou Go, ne sont pas mesurés. Ils sont nettement plus rapides sur ce genre de calcul.</li>
      </ul>

      <h2>La méthode</h2>
      <ul>
        <li>
          Machine : {rapport.machine}, sous {rapport.systeme}. Versions : {rapport.feron} et {rapport.python}.
        </li>
        <li>Chaque programme existe en deux versions, écrites ligne pour ligne. Le script s'arrête si leurs réponses diffèrent.</li>
        <li>Les deux langages s'exécutent en alternance, dans un nouveau processus à chaque essai. Un premier tour n'est pas compté.</li>
        <li>
          Le meilleur essai est retenu, car les autres programmes de l'ordinateur ne peuvent que ralentir une mesure. Les
          médianes sont dans <a href="/mesures/resultats.json">le relevé complet</a>.
        </li>
      </ul>

      <h2>Refaire la mesure</h2>
      <p>
        Téléchargez <a href="/mesures/mesurer.py">le script</a> et les dix programmes ci-dessous dans un même dossier, puis
        indiquez où se trouve la commande <code>feron</code> :
      </p>
      <Code langue="texte">python mesurer.py chemin/vers/feron</Code>
      {PROGRAMMES.map(({ id, nom, texte }) => (
        <section key={id}>
          <h3>{nom}</h3>
          <p>
            {texte} <a href={`/mesures/${id}.feron`}>{id}.feron</a>, <a href={`/mesures/${id}.py`}>{id}.py</a>
          </p>
          <Code titre={`${id}.feron`}>{lire(`${id}.feron`)}</Code>
          <Code langue="python" titre={`${id}.py`}>
            {lire(`${id}.py`)}
          </Code>
        </section>
      ))}

      <h2>La suite</h2>
      <p>
        Mesurer aussi Linux et macOS, ajouter des programmes plus longs, puis refaire le relevé à chaque version. Les autres
        critères, comme la lisibilité ou la qualité des erreurs, sont dans la page <Link href="/docs/vision">Vision</Link>.
      </p>
    </>
  );
}
