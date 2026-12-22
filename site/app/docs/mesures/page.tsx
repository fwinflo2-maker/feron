import { readFileSync } from "node:fs";
import { join } from "node:path";
import type { Metadata } from "next";
import Link from "next/link";
import { Code } from "@/components/Code";
import rapport from "@/public/mesures/resultats.json";
import { Tableau } from "../_tableau";

export const metadata: Metadata = {
  title: "Mesures",
  description:
    "Feron, Python et JavaScript comparés sur neuf programmes équivalents : temps, mémoire, code source, méthode et limites.",
};
export const dynamic = "force-static";

type Id = keyof typeof rapport.programmes;
const PROGRAMMES: { id: Id; nom: string; sujet: string; texte: string }[] = [
  { id: "bonjour", sujet: "Démarrage", nom: "Afficher un mot", texte: "Presque tout le temps passe dans le démarrage." },
  { id: "boucle", sujet: "Boucles", nom: "Trois millions de tours", texte: "Une boucle, une condition et une addition." },
  { id: "decimaux", sujet: "Calcul numérique", nom: "Ensemble de Mandelbrot", texte: "Des multiplications de décimaux, 14 400 points et cent tours au plus pour chacun." },
  { id: "premiers", sujet: "Listes", nom: "Nombres premiers", texte: "Une grande liste, lue et modifiée jusqu'à 600 000." },
  { id: "fibonacci", sujet: "Fonctions", nom: "Appels de fonction", texte: "Une fonction qui s'appelle elle-même des centaines de milliers de fois." },
  { id: "textes", sujet: "Textes", nom: "Textes et dictionnaire", texte: "600 000 textes formatés, comptés dans un dictionnaire." },
  { id: "grouper", sujet: "Collections", nom: "Trier et grouper", texte: "200 000 nombres groupés dans un dictionnaire, triés, puis filtrés." },
  { id: "memoire", sujet: "Mémoire", nom: "Garder 150 000 fiches", texte: "Autant de petits dictionnaires présents en même temps." },
  { id: "rapport", sujet: "Cas réel", nom: "Rapport de ventes", texte: "60 000 lignes de texte à découper, convertir, additionner et présenter. Certaines sont abîmées et doivent être refusées." },
];

const LANGAGES = [
  { id: "feron", nom: "Feron", suffixe: ".feron", langue: "feron" },
  { id: "python", nom: "Python", suffixe: ".py", langue: "python" },
  { id: "node", nom: "JavaScript", suffixe: ".js", langue: "texte" },
] as const;

const nombre = (n: number, decimales = 0) =>
  n.toLocaleString("fr-FR", { minimumFractionDigits: decimales, maximumFractionDigits: decimales });

/** « Feron, 1,4 fois plus rapide » ; sous 15 % d'écart, l'ordinateur ne permet pas de trancher. */
function ecart(feron: number, python: number) {
  const rapide = feron < python ? "Feron" : "Python";
  const rapport = Math.max(feron, python) / Math.min(feron, python);
  return rapport < 1.15 ? "Équivalents" : `${rapide}, ${nombre(rapport, 1)} fois plus rapide`;
}

const resultats = PROGRAMMES.map((p) => ({ ...p, r: rapport.programmes[p.id] }));
const gagne = (l: "feron" | "python") =>
  resultats.filter(({ r }) => ecart(r.feron.mediane, r.python.mediane).startsWith(l === "feron" ? "Feron" : "Python"));
const enumerer = (l: { sujet: string }[]) =>
  l.map((x) => x.sujet.toLowerCase()).join(", ").replace(/, ([^,]*)$/, " et $1") || "aucun programme";

const date = new Date(rapport.date).toLocaleDateString("fr-FR", { day: "numeric", month: "long", year: "numeric" });
/** « Afficher un mot » dans une phrase ; un nom propre plus loin garde sa majuscule. */
const minuscule = (nom: string) => nom[0].toLowerCase() + nom.slice(1);
/** « boucle (feron) », dans le relevé, devient « boucles (Feron) ». */
const agites = rapport.agites.map((a) => {
  const [id, langage] = a.slice(0, -1).split(" (");
  const sujet = PROGRAMMES.find((p) => p.id === id)!.sujet.toLowerCase();
  return `${sujet} (${LANGAGES.find((l) => l.id === langage)!.nom})`;
});
const lire = (nom: string) => readFileSync(join(process.cwd(), "public/mesures", nom), "utf8").trimEnd();

export default function Mesures() {
  return (
    <>
      <h1>Mesures</h1>
      <p className="chapo">
        Neuf programmes, écrits en Feron, en Python et en JavaScript. Les résultats sont montrés tels quels, y compris quand
        Feron perd.
      </p>

      <h2>Le temps</h2>
      <p>
        Durée habituelle en millisecondes, du lancement à la fin : la médiane de {rapport.essais} essais. Moins, c'est mieux.
      </p>
      <Tableau
        titres={["Ce qui est mesuré", "Feron", "Python", "JavaScript", "Feron et Python"]}
        lignes={resultats.map(({ sujet, nom, r }) => [
          `${sujet} : ${minuscule(nom)}`,
          nombre(r.feron.mediane),
          nombre(r.python.mediane),
          nombre(r.node.mediane),
          ecart(r.feron.mediane, r.python.mediane),
        ])}
      />

      <h2>La mémoire</h2>
      <p>Mémoire maximale occupée par le programme, en mébioctets (Mio).</p>
      <Tableau
        titres={["Ce qui est mesuré", "Feron", "Python", "JavaScript"]}
        lignes={resultats.map(({ sujet, r }) => [
          sujet,
          nombre(r.feron.memoire, 1),
          nombre(r.python.memoire, 1),
          nombre(r.node.memoire, 1),
        ])}
      />

      <h2>Ce que ces chiffres disent, et ne disent pas</h2>
      <ul>
        <li>Feron passe devant Python pour : {enumerer(gagne("feron"))}.</li>
        <li>Python passe devant Feron pour : {enumerer(gagne("python"))}. Ce sont les chantiers du moteur.</li>
        <li>
          Les deux se valent, à 15 % près, pour :{" "}
          {enumerer(resultats.filter(({ r }) => ecart(r.feron.mediane, r.python.mediane) === "Équivalents"))}.
        </li>
        <li>
          Feron occupe peu de mémoire au départ, mais garder beaucoup de petits dictionnaires lui en demande plus qu'à
          Python.
        </li>
        <li>
          Node.js compile les parties chaudes d'un programme pendant qu'il s'exécute. Il montre ce qu'un langage aussi souple
          que Feron peut gagner avec un compilateur, un axe encore <Link href="/technologie#compilation">à l'étude</Link>.
        </li>
        <li>
          Neuf petits programmes sur un seul ordinateur ne classent pas des langages. Ils servent à voir si Feron progresse
          d'une version à l'autre.
        </li>
        <li>
          Les gros calculs de Python passent par des bibliothèques comme NumPy, absentes d'ici. Feron emploie{" "}
          <Link href="/docs/python">les mêmes</Link>.
        </li>
        <li>
          C, Rust et Go sont compilés à l'avance, avec des types connus. Les comparer à un interpréteur dirait surtout qu'ils
          sont compilés : ils attendront que Feron le soit aussi.
        </li>
      </ul>

      <h2>La méthode</h2>
      <ul>
        <li>
          Relevé du {date} sur {rapport.machine}, sous Windows 11. Versions : {rapport.versions.feron},{" "}
          {rapport.versions.python} et {rapport.versions.node}.
        </li>
        <li>
          Chaque programme suit la même démarche dans les trois langages, sans astuce propre à l'un d'eux. Le script s'arrête
          si leurs réponses diffèrent.
        </li>
        <li>
          Chaque essai est un nouveau processus, démarrage compris. L'ordre des langages tourne à chaque essai, et un premier
          tour n'est pas compté.
        </li>
        <li>
          Le script surveille aussi la dispersion : si la moitié centrale des essais s'étale sur plus de 15 % de la médiane,
          la mesure est marquée comme agitée.{" "}
          {agites.length
            ? `C'est le cas ici pour : ${agites.join(", ")}. Lisez ces lignes avec prudence.`
            : "Aucune ne l'est dans ce relevé."}
        </li>
        <li>
          Un <a href="/mesures/premier-releve.json">premier relevé</a>, fait juste avant pendant qu'une autre tâche occupait
          le disque, donne des durées souvent plus longues et les mêmes conclusions.
        </li>
        <li>
          Chaque durée, les minimums, les quartiles et l'empreinte de chaque programme sont dans{" "}
          <a href="/mesures/resultats.json">le relevé complet</a>.
        </li>
      </ul>

      <h2>Refaire la mesure</h2>
      <p>
        Téléchargez <a href="/mesures/mesurer.py">le script</a> et les programmes ci-dessous dans un même dossier. Fermez les
        autres logiciels, puis indiquez où se trouvent <code>feron</code> et, si vous l'avez, Node.js :
      </p>
      <Code langue="texte">python mesurer.py chemin/vers/feron --node chemin/vers/node</Code>
      {resultats.map(({ id, sujet, nom, texte }) => (
        <section key={id}>
          <h3>
            {sujet} : {minuscule(nom)}
          </h3>
          <p>
            {texte}{" "}
            {LANGAGES.map((l, i) => (
              <span key={l.id}>
                {i > 0 && ", "}
                <a href={`/mesures/${id}${l.suffixe}`}>
                  {id}
                  {l.suffixe}
                </a>
              </span>
            ))}
          </p>
          <details className="sources">
            <summary>Lire le code dans les trois langages</summary>
            {LANGAGES.map((l) => (
              <Code key={l.id} langue={l.langue} titre={`${id}${l.suffixe}`}>
                {lire(`${id}${l.suffixe}`)}
              </Code>
            ))}
          </details>
        </section>
      ))}

      <h2>La suite</h2>
      <p>
        Refaire ce relevé à chaque version, l'étendre à Linux et macOS, puis y ajouter des programmes plus longs. Les autres
        critères, comme la lisibilité ou la qualité des erreurs, sont dans la page <Link href="/docs/vision">Vision</Link>.
      </p>
    </>
  );
}
