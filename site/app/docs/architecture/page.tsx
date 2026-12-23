import { statSync } from "node:fs";
import { join } from "node:path";
import type { Metadata } from "next";
import Link from "next/link";
import { Architecture } from "@/components/Architecture";
import { Code } from "@/components/Code";
import { Tableau } from "../_tableau";

export const metadata: Metadata = {
  title: "Architecture",
  description: "Comment l'interpréteur Feron transforme un texte en résultat : lexer, parser, arbre, évaluateur.",
};
export const dynamic = "force-static";

const MODULES = [
  ["`lexer`", "Découpe le texte en jetons, gère l'indentation"],
  ["`parser`", "Vérifie la grammaire, applique les priorités, construit l'arbre"],
  ["`ast`", "Définit l'arbre syntaxique"],
  ["`portee`", "Trouve où vit chaque variable, avant l'exécution"],
  ["`eval`", "Parcourt l'arbre, exécute les instructions et les appels"],
  ["`operations`", "Calcule, compare et lit les éléments des collections"],
  ["`valeurs`", "Définit les types : nombres, textes, listes, dictionnaires"],
  ["`objets`", "Gère les classes, les objets, les attributs et les modules"],
  ["`internes`", "Contient les fonctions et les méthodes fournies"],
  ["`fournis`", "Contient les modules `fichiers`, `données`, `dates`, `hasard` et `maths`"],
  ["`raisons`", "Retient d'où vient chaque valeur, pour `pourquoi`"],
  ["`retour`", "Remet la mémoire dans son état de départ, pour `tout ou rien`"],
  ["`verification`", "Cherche les erreurs d'un projet sans l'exécuter, pour `feron verifier`"],
  ["`format`", "Met en forme les textes `f\"...\"`"],
  ["`monde`", "Relie le programme à l'écran, au clavier, aux fichiers et à Python"],
  ["`erreurs`", "Met en forme la ligne, la colonne, l'extrait et l'aide"],
  ["`commande`", "Exécute un fichier ou un texte depuis le terminal"],
  ["`repl`", "Console interactive"],
  ["`projet`, `paquets`, `python`", "Créent un projet, installent bibliothèques et paquets, trouvent Python"],
];

export default function PageArchitecture() {
  const poids = Math.round(statSync(join(process.cwd(), "public/feron.wasm")).size / 1024);
  return (
    <>
      <h1>Architecture</h1>
      <p className="chapo">Du texte au résultat, étape par étape.</p>

      <h2>Le parcours d'un programme</h2>
      <p>
        Prenons <code>2 + 3 * 4</code>. Le lexer lit les caractères et produit cinq jetons :
      </p>
      <Code langue="texte">{`1:1   entier    2
1:3   symbole   +
1:5   entier    3
1:7   symbole   *
1:9   entier    4`}</Code>
      <p>
        Le parser applique les priorités et construit un arbre. La multiplication est plus basse dans l'arbre, donc
        calculée d'abord :
      </p>
      <Code langue="texte">{`+
├─ 2
└─ *
   ├─ 3
   └─ 4`}</Code>
      <p>
        L'évaluateur parcourt l'arbre : 3 * 4 donne 12, puis 2 + 12 donne 14. La{" "}
        <Link href="/console">console</Link> montre les jetons et l'arbre de n'importe quel programme.
      </p>

      <h2>Vue d'ensemble</h2>
      <div className="archi-doc">
        <Architecture />
      </div>

      <h2>Les modules Rust</h2>
      <Tableau titres={["Module", "Rôle"]} lignes={MODULES} />

      <h2>Le lien avec Python</h2>
      <p>
        Avant de lancer un programme, Feron regarde s'il a besoin de Python : import d'une bibliothèque,{" "}
        <code>ouvrir</code>, <code>attendre</code>. Sinon, Python n'est pas démarré.
      </p>
      <p>
        Quand il en a besoin, la commande <code>feron</code> trouve le Python du projet et lui fait charger un second
        fichier, le pont. Ce pont contient le même interpréteur Rust, relié à CPython par{" "}
        <a href="https://pyo3.rs">PyO3</a>. Les deux langages travaillent alors dans le même programme : un tableau NumPy
        reste à sa place, et Feron le désigne sans le recopier.
      </p>
      <p>
        Pourquoi CPython et pas PyPy ? Les bibliothèques de calcul sont écrites pour l'interface C de CPython. Avec un
        autre interpréteur, beaucoup ne fonctionneraient pas. Les règles de conversion sont dans{" "}
        <Link href="/docs/python-echanges">Échanges et limites</Link>.
      </p>

      <h2>Ce qui protège des plantages</h2>
      <ul>
        <li>
          Le code « unsafe » est interdit à la compilation dans le noyau. Autour de lui, la commande <code>feron</code> en
          contient deux passages, pour lire l'heure et recevoir Ctrl + C sous Windows ; le pont vers Python s'appuie sur
          PyO3.
        </li>
        <li>Les débordements, les divisions par zéro et les mélanges de types deviennent des erreurs Feron.</li>
        <li>La profondeur des expressions, des blocs et des appels est limitée, ce qui protège la pile.</li>
        <li>La suite de tests exécute 90 000 programmes assemblés au hasard et vérifie qu'aucun ne plante.</li>
      </ul>

      <h2>Dans le navigateur</h2>
      <p>
        La console de ce site utilise le même code Rust, compilé en WebAssembly. Le module pèse {poids} Ko et
        s'exécute entièrement sur votre appareil.
      </p>
    </>
  );
}
