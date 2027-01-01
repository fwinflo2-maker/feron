import { readFileSync } from "node:fs";
import { join } from "node:path";
import type { Metadata } from "next";
import Link from "next/link";
import { Code } from "@/components/Code";
import rapport from "@/public/mesures/resultats.json";
import fenetres from "@/public/mesures/resultats-windows.json";
import gestionLinux from "@/public/mesures/gestion/ubuntu-latest.json";
import gestionMac from "@/public/mesures/gestion/macos-latest.json";
import gestionWindows from "@/public/mesures/gestion/windows-latest.json";
import { Tableau } from "../_tableau";

export const metadata: Metadata = {
  title: "Mesures",
  description:
    "Feron et Python comparés sur vingt-six programmes équivalents : temps à froid et à chaud, mémoire, code source, méthode et limites.",
};
export const dynamic = "force-static";

type Id = keyof typeof rapport.froid;
type Mesure = { mediane: number; agite: boolean; memoire?: number; essais?: number[] };
type Moteurs = Record<"feron" | "depart" | "python-3.13" | "python-stable", Mesure>;

/** dossier : « etendue » pour les dix-sept programmes ajoutés au banc. */
const PROGRAMMES: { id: Id; sujet: string; nom: string; texte: string; dossier?: string; js?: boolean }[] = [
  { id: "bonjour", sujet: "Démarrage", nom: "Afficher un mot", texte: "Presque tout le temps passe dans le démarrage.", js: true },
  { id: "boucle", sujet: "Boucles", nom: "Trois millions de tours", texte: "Une boucle, une condition et une addition.", js: true },
  { id: "decimaux", sujet: "Calcul numérique", nom: "Ensemble de Mandelbrot", texte: "Des multiplications de décimaux, 14 400 points et cent tours au plus pour chacun.", js: true },
  { id: "premiers", sujet: "Listes", nom: "Nombres premiers", texte: "Une grande liste, lue et modifiée jusqu'à 600 000.", js: true },
  { id: "fibonacci", sujet: "Fonctions", nom: "Appels de fonction", texte: "Une fonction qui s'appelle elle-même des centaines de milliers de fois.", js: true },
  { id: "textes", sujet: "Textes", nom: "Textes et dictionnaire", texte: "600 000 textes formatés, comptés dans un dictionnaire.", js: true },
  { id: "grouper", sujet: "Collections", nom: "Trier et grouper", texte: "200 000 nombres groupés dans un dictionnaire, triés, puis filtrés.", js: true },
  { id: "memoire", sujet: "Mémoire", nom: "Garder 150 000 fiches", texte: "Autant de petits dictionnaires présents en même temps.", js: true },
  { id: "rapport", sujet: "Cas réel", nom: "Rapport de ventes", texte: "60 000 lignes de texte à découper, convertir, additionner et présenter. Certaines sont abîmées et doivent être refusées.", js: true },
  { id: "allocations", sujet: "Allocations", nom: "Petites collections abandonnées", texte: "150 000 paires, listes et dictionnaires créés puis jetés.", dossier: "etendue" },
  { id: "appels_recursifs", sujet: "Récursion", nom: "Ackermann, Hanoi et profondeur", texte: "Trois récursions : double, imbriquée et profonde.", dossier: "etendue" },
  { id: "appels_simples", sujet: "Appels", nom: "Un million d'appels", texte: "Des fonctions sans paramètre, avec paramètres et avec valeurs par défaut.", dossier: "etendue" },
  { id: "dictionnaires", sujet: "Dictionnaires", nom: "Insérer, chercher, retirer", texte: "150 000 clés entières, 50 000 clés texte, lues, modifiées et retirées.", dossier: "etendue" },
  { id: "erreurs", sujet: "Erreurs", nom: "Rattraper et continuer", texte: "Une erreur sur cinq lignes : la signaler, la rattraper, puis continuer.", dossier: "etendue" },
  { id: "fermetures", sujet: "Fermetures", nom: "Fonctions fabriquées", texte: "Des fonctions créées par d'autres fonctions, composées puis appelées.", dossier: "etendue" },
  { id: "finance", sujet: "Calcul exact", nom: "Compte en nombres exacts", texte: "60 000 montants en décimaux exacts, avec arrondi au centime.", dossier: "etendue" },
  { id: "flux_ventes", sujet: "Fichier", nom: "Lire 300 000 lignes", texte: "Un fichier CSV de 300 000 ventes, lu ligne par ligne. Certaines lignes sont abîmées et doivent être refusées. Le module métier est fourni avec Feron.", dossier: "etendue" },
  { id: "imbriques", sujet: "Structures", nom: "Dictionnaires imbriqués", texte: "30 000 commandes en dictionnaires et listes les uns dans les autres.", dossier: "etendue" },
  { id: "interpolation", sujet: "Formats", nom: "Composer des lignes", texte: "80 000 lignes formatées avec alignement, décimales et séparateurs.", dossier: "etendue" },
  { id: "listes", sujet: "Listes dynamiques", nom: "Ajouter, trancher, retirer", texte: "200 000 nombres : ajouts, remplacements, tranches, retraits et parcours.", dossier: "etendue" },
  { id: "matrices", sujet: "Matrices", nom: "Produit de deux tableaux 70 × 70", texte: "Trois boucles imbriquées et 343 000 multiplications.", dossier: "etendue" },
  { id: "objets", sujet: "Objets", nom: "Points et segments", texte: "40 000 segments, chacun fait de deux points, déplacés par leurs méthodes.", dossier: "etendue" },
  { id: "paie", sujet: "Gestion", nom: "La paie de mille personnes", texte: "Mille employés payés douze mois, avec primes, retenues et impôt par tranches.", dossier: "etendue" },
  { id: "textes_courts", sujet: "Textes courts", nom: "Coller, comparer, découper", texte: "100 000 petits textes construits, comparés, mis en majuscules et découpés.", dossier: "etendue" },
  { id: "textes_longs", sujet: "Textes longs", nom: "Un texte de plusieurs mégaoctets", texte: "Un grand texte construit, remplacé, découpé en lignes et en mots.", dossier: "etendue" },
  { id: "tri", sujet: "Tri", nom: "Nombres, textes, tuples et clé", texte: "60 000 éléments triés quatre fois, dont une fois avec une clé et l'ordre inverse.", dossier: "etendue" },
];

const LANGAGES = [
  { id: "feron", nom: "Feron", suffixe: ".feron", langue: "feron" },
  { id: "python", nom: "Python", suffixe: ".py", langue: "python" },
  { id: "js", nom: "JavaScript", suffixe: ".js", langue: "texte" },
] as const;

const nombre = (n: number, decimales = 0) =>
  n.toLocaleString("fr-FR", { minimumFractionDigits: decimales, maximumFractionDigits: decimales });

/** « Feron, 1,4 fois plus rapide » ; sous 15 % d'écart, l'ordinateur ne permet pas de trancher. */
function ecart(feron: number, python: number) {
  const rapide = feron < python ? "Feron" : "Python";
  const ratio = Math.max(feron, python) / Math.min(feron, python);
  return ratio < 1.15 ? "Équivalents" : `${rapide}, ${nombre(ratio, 1)} fois plus rapide`;
}

/** « Feron, 1,4 fois plus rapide » devient « Feron » ; « Équivalents » reste entier. */
const verdict = (fe: number, py: number) => ecart(fe, py).split(",")[0];

const froidDe = (id: Id) => rapport.froid[id] as Moteurs;
/** Le programme « bonjour » dure trop peu pour être répété à chaud. */
const chaudDe = (id: Id) => (rapport.chaud as Record<string, Moteurs | undefined>)[id];

const aFroid = PROGRAMMES.map((p) => ({ ...p, r: froidDe(p.id) }));
const aChaud = PROGRAMMES.flatMap((p) => {
  const r = chaudDe(p.id);
  return r ? [{ ...p, r }] : [];
});

const sujet = (s: string) => s.toLowerCase();
const enumerer = (l: { sujet: string }[]) =>
  l.map((x) => sujet(x.sujet)).join(", ").replace(/, ([^,]*)$/, " et $1") || "aucun programme";
const gagne = (lignes: { sujet: string; r: Moteurs }[], qui: "feron" | "python") =>
  lignes.filter(({ r }) => verdict(r.feron.mediane, r["python-3.13"].mediane) === (qui === "feron" ? "Feron" : "Python"));
const egaux = (lignes: { sujet: string; r: Moteurs }[]) =>
  lignes.filter(({ r }) => verdict(r.feron.mediane, r["python-3.13"].mediane) === "Équivalents");

const progresse = aFroid.filter(({ r }) => r.feron.mediane < r.depart.mediane / 1.05);
const memoireGagnee = aFroid.filter(({ r }) => (r.feron.memoire ?? 0) < (r.depart.memoire ?? 0) * 0.9);
const memoireMoins = aFroid.filter(({ r }) => (r.feron.memoire ?? 0) < (r["python-3.13"].memoire ?? 0) * 0.98);
const agites = [
  ...aFroid.flatMap(({ id, sujet, r }) =>
    (["feron", "python-3.13"] as const).filter((m) => r[m].agite).map((m) => `${sujet} (${m === "feron" ? "Feron" : "Python"})`),
  ),
  ...aChaud.flatMap(({ id, sujet, r }) =>
    (["feron", "python-3.13"] as const).filter((m) => r[m].agite).map((m) => `${sujet} à chaud (${m === "feron" ? "Feron" : "Python"})`),
  ),
];

const finance15 = rapport.froid.finance["python-stable"].mediane;
const finance13 = rapport.froid.finance["python-3.13"].mediane;
const finance15Windows = fenetres.froid.finance["python-stable"].mediane;
const finance13Windows = fenetres.froid.finance["python-3.13"].mediane;
const rapport15 = nombre(finance15 / finance13, 1);

const date = new Date(rapport.date).toLocaleDateString("fr-FR", { day: "numeric", month: "long", year: "numeric" });
/** « Afficher un mot » dans une phrase ; un nom propre plus loin garde sa majuscule. */
const minuscule = (nom: string) => nom[0].toLowerCase() + nom.slice(1);
const lire = (nom: string) => readFileSync(join(process.cwd(), "public/mesures", nom), "utf8").trimEnd();
const fichier = (p: { id: string; dossier?: string }, l: { suffixe: string }) =>
  `${p.dossier ? `${p.dossier}/` : ""}${p.id}${l.suffixe}`;
const languesDe = (p: { js?: boolean }) => LANGAGES.filter((l) => l.id !== "js" || p.js);

const FACTURES = [
  ["Linux", gestionLinux],
  ["Windows", gestionWindows],
  ["macOS", gestionMac],
] as const;

export default function Mesures() {
  return (
    <>
      <h1>Mesures</h1>
      <p className="chapo">
        Vingt-six programmes, écrits en Feron et en Python. Les résultats sont montrés tels quels, y compris quand Feron perd.
      </p>

      <h2>Le temps, du lancement à la fin</h2>
      <p>
        Durée habituelle en millisecondes, du lancement à la fin : la médiane de {rapport.essais} essais. Moins, c'est
        mieux.
      </p>
      <Tableau
        titres={["Ce qui est mesuré", "Feron", "Python 3.13", "Feron et Python"]}
        lignes={aFroid.map(({ sujet, nom, r }) => [
          `${sujet} : ${minuscule(nom)}`,
          nombre(r.feron.mediane),
          nombre(r["python-3.13"].mediane),
          ecart(r.feron.mediane, r["python-3.13"].mediane),
        ])}
      />

      <h2>À chaud, sans le démarrage</h2>
      <p>
        Le programme entier est répété dans un même processus. Les deux premières répétitions ne comptent pas ; la médiane
        porte sur {aChaud[0]?.r.feron.essais?.length} mesures, réparties en trois processus. Le démarrage et la lecture du
        programme n'y sont pas.
      </p>
      <Tableau
        titres={["Ce qui est mesuré", "Feron", "Python 3.13", "Feron et Python"]}
        lignes={aChaud.map(({ sujet, nom, r }) => [
          `${sujet} : ${minuscule(nom)}`,
          nombre(r.feron.mediane, 1),
          nombre(r["python-3.13"].mediane, 1),
          ecart(r.feron.mediane, r["python-3.13"].mediane),
        ])}
      />

      <h2>La mémoire</h2>
      <p>Mémoire maximale occupée par le programme, en mébioctets (Mio), relevée à part sous Linux.</p>
      <Tableau
        titres={["Ce qui est mesuré", "Feron", "Python 3.13"]}
        lignes={aFroid.map(({ sujet, nom, r }) => [
          `${sujet} : ${minuscule(nom)}`,
          nombre(r.feron.memoire ?? 0, 1),
          nombre(r["python-3.13"].memoire ?? 0, 1),
        ])}
      />

      <h2>Un vrai travail : cinq mille factures</h2>
      <p>
        {nombre(gestionLinux.lignes)} lignes à lire dans un fichier, un total par facture, la taxe arrondie au centime. Chaque total est
        comparé à une référence calculée en centimes.
      </p>
      <Tableau
        titres={["Programme", ...FACTURES.map(([s]) => s), "Factures fausses"]}
        lignes={(Object.keys(gestionLinux.resultats) as (keyof typeof gestionLinux.resultats)[]).map((p) => [
          p,
          ...FACTURES.map(([, g]) => `${nombre(g.resultats[p].mediane)} ms`),
          nombre(gestionLinux.resultats[p].faux),
        ])}
      />
      <p>
        Avec des nombres exacts, les deux langages sont justes. Feron les a dans le langage, et une instruction de plus,{" "}
        <code>pourquoi</code>, remonte d'un total aux {gestionLinux.prix_cites} prix de sa facture. En Python, cette explication est à
        écrire soi-même.
      </p>
      <p>
        Pour le refaire : <a href="/mesures/gestion/comparer.py">le script</a>, <a href="/mesures/gestion/factures.fe">le programme Feron</a>,{" "}
        <a href="/mesures/gestion/factures_decimaux.py">Python avec float</a> et{" "}
        <a href="/mesures/gestion/factures_exact.py">Python avec decimal</a>, dans un même dossier.
      </p>

      <h2>Ce que ces chiffres disent, et ne disent pas</h2>
      <ul>
        <li>
          À froid, Feron passe devant Python pour {gagne(aFroid, "feron").length} programmes sur {aFroid.length} :{" "}
          {enumerer(gagne(aFroid, "feron"))}.
        </li>
        <li>
          {gagne(aFroid, "python").length ? (
            <>
              Python passe devant Feron pour {gagne(aFroid, "python").length} programmes sur {aFroid.length} :{" "}
              {enumerer(gagne(aFroid, "python"))}. Ce sont les chantiers du moteur.
            </>
          ) : (
            <>À froid, Python ne passe devant Feron de plus de 15 % pour aucun programme.</>
          )}
        </li>
        <li>
          Les deux se valent, à 15 % près, pour : {enumerer(egaux(aFroid))}.
        </li>
        <li>
          À chaud, sans le démarrage, Python passe devant pour {gagne(aChaud, "python").length} programmes sur{" "}
          {aChaud.length}, Feron pour {gagne(aChaud, "feron").length}, et les deux se valent pour {egaux(aChaud).length}.
        </li>
        <li>
          Feron occupe moins de mémoire que Python pour {memoireMoins.length} programmes sur {aFroid.length}. Python reste
          un peu plus économe quand les objets s'accumulent.
        </li>
        <li>
          Depuis le début du chantier, le moteur est plus rapide sur {progresse.length} programmes sur {aFroid.length}, et
          plus économe en mémoire sur {memoireGagnee.length}. Les appels de fonction, le tri et les collections y
          gagnent le plus.
        </li>
        <li>
          Vingt-six petits programmes sur une machine partagée ne classent pas des langages. Ils servent à voir si Feron
          progresse d'une version à l'autre.
        </li>
        <li>
          Les gros calculs de Python passent par des bibliothèques comme NumPy, absentes d'ici. Feron emploie{" "}
          <Link href="/docs/python">les mêmes</Link>.
        </li>
        <li>
          C, Rust et Go sont compilés à l'avance, avec des types connus. Les comparer à un interpréteur dirait surtout
          qu'ils sont compilés : ils attendront que Feron le soit aussi.
        </li>
      </ul>

      <h2>La méthode</h2>
      <ul>
        <li>
          Relevé du {date} sur une machine de GitHub Actions, sous Linux : {rapport.processeur}, {rapport.fils} cœurs.
          Versions : {rapport.versions.feron}, {rapport.versions["python-3.13"]}. Un second relevé, sous Windows, donne
          des résultats proches ; il est dans{" "}
          <a href="/mesures/resultats-windows.json">le fichier Windows</a>.
        </li>
        <li>
          Le relevé mesure aussi le moteur tel qu'il était au début du chantier d'optimisation, avec le même
          numéro de version. Il sert à mesurer le progrès, pas à classer Feron.
        </li>
        <li>
          Chaque programme suit la même démarche dans les deux langages, sans astuce propre à l'un d'eux. Le
          script s'arrête si leurs réponses diffèrent.
        </li>
        <li>
          À froid, chaque essai est un nouveau processus, démarrage compris. L'ordre des moteurs tourne à chaque
          essai, et un premier tour n'est pas compté.
        </li>
        <li>
          La dispersion est surveillée : si la moitié centrale des essais s'étale sur plus de 15 % de la médiane, la
          mesure est marquée comme agitée.{" "}
          {agites.length
            ? `C'est le cas ici pour : ${agites.join(", ")}. Lisez ces lignes avec prudence.`
            : "Aucune ne l'est dans ce relevé."}
        </li>
        <li>
          Chaque durée, les minimums, les quartiles, la dispersion et l'empreinte de chaque programme sont dans{" "}
          <a href="/mesures/resultats.json">le relevé complet</a>, avec aussi Python 3.15.
        </li>
        <li>
          Python 3.15 surprend sur un seul programme, et seulement sous Linux : « Calcul exact : compte en nombres exacts »
          prend {nombre(finance15)} ms avec Python 3.15, contre {nombre(finance13)} ms avec Python 3.13, soit {rapport15}{" "}
          fois plus lent. Sous Windows, Python 3.15 est au contraire un peu plus rapide ({nombre(finance15Windows)} ms
          contre {nombre(finance13Windows)} ms). La cause est dans la construction de ce Python : sous Linux, l'archive
          de Python 3.15.3 fournie par GitHub Actions ne contient pas le module compilé <code>_decimal</code> ; la
          bibliothèque <code>decimal</code> emploie alors sa version écrite en Python pur. L'archive de Python 3.13.18,
          elle, contient ce module compilé. Pour comparer Feron à Python, le tableau principal prend donc Python 3.13.
          Les chiffres de Python 3.15 restent dans le fichier brut, à titre indicatif.
        </li>
      </ul>

      <h2>Refaire la mesure</h2>
      <p>
        Téléchargez <a href="/mesures/etudier.py">le script</a> et <a href="/mesures/mesurer.py">son aide</a>, puis les
        programmes ci-dessous dans un même dossier. Les dix-sept derniers sont dans le sous-dossier <code>etendue</code>.
        Fermez les autres logiciels, puis indiquez où se trouvent Feron et Python :
      </p>
      <Code langue="texte">python etudier.py feron=chemin/vers/feron python=chemin/vers/python --essais 30 --chaud 8</Code>
      <p>
        Sous Linux, la mémoire est relevée avec <code>time</code> (paquet <code>time</code>). Le fichier de ventes du
        programme « Fichier » est créé par le script.
      </p>
      {aFroid.map(({ id, sujet, nom, texte, dossier, js }) => (
        <section key={id}>
          <h3>
            {sujet} : {minuscule(nom)}
          </h3>
          <p>
            {texte}{" "}
            {languesDe({ js }).map((l, i) => (
              <span key={l.id}>
                {i > 0 && ", "}
                <a href={`/mesures/${fichier({ id, dossier }, l)}`}>
                  {id}
                  {l.suffixe}
                </a>
              </span>
            ))}
          </p>
          <details className="sources">
            <summary>Lire le code dans les langages</summary>
            {languesDe({ js }).map((l) => (
              <Code key={l.id} langue={l.langue} titre={fichier({ id, dossier }, l)}>
                {lire(fichier({ id, dossier }, l))}
              </Code>
            ))}
          </details>
        </section>
      ))}

      <h2>La suite</h2>
      <p>
        Le relevé est refait à chaque version, sous Linux, Windows et macOS. Il reste à le faire refaire par d'autres personnes, puis
        à y ajouter des programmes plus longs. Les autres
        critères, comme la lisibilité ou la qualité des erreurs, sont dans la page <Link href="/docs/vision">Vision</Link>.
      </p>
    </>
  );
}
