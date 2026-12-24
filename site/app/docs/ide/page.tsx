import type { Metadata } from "next";
import Link from "next/link";
import { Code } from "@/components/Code";
import { Tableau } from "../_tableau";

export const metadata: Metadata = {
  title: "Feron IDE",
  description: "Une fenêtre pour écrire, dessiner, exécuter et déboguer un programme Feron, sous Windows.",
};

export default function Ide() {
  return (
    <>
      <h1>Feron IDE</h1>
      <p className="chapo">Une fenêtre pour écrire, dessiner, exécuter et déboguer un programme Feron.</p>
      <p className="note">
        <strong>Expérimental, sous Windows.</strong> Il est compris dans Feron depuis la{" "}
        <Link href="/telecharger">version 0.6.0</Link> : rien d'autre à installer.
      </p>

      <h2>L'ouvrir</h2>
      <p>
        Après l'installation, choisissez <strong>Feron IDE</strong> dans le menu Démarrer. Dans un terminal, donnez un dossier ou
        un fichier :
      </p>
      <Code langue="texte">{`feron ide mon-projet
feron ide essai.fe`}</Code>
      <p>Sans rien après, il rouvre le dernier dossier et ses onglets.</p>

      <h2>Se repérer</h2>
      <ul>
        <li>À gauche, les icônes montrent les fichiers, la recherche, le plan du fichier, le débogueur et les extensions.</li>
        <li>En haut, un champ trouve un fichier ; tapez <code>&gt;</code> pour chercher une commande.</li>
        <li>Au centre, le code, le dessin, ou les deux côte à côte. En bas, la sortie du programme et ses erreurs.</li>
        <li>Une icône dit son nom quand la souris s'y arrête. Tirez le bord d'un panneau pour changer sa taille.</li>
        <li>Quatre thèmes : sombre, papier, contraste et clair.</li>
      </ul>

      <h2>Dessiner une interface</h2>
      <ol>
        <li>Ouvrez un fichier et appuyez sur F4 pour passer du code au dessin.</li>
        <li>Glissez un élément de la palette vers la page : le code s'écrit à mesure.</li>
        <li>Changez son texte et ses réglages, ou déplacez-le dans la page.</li>
        <li>Ctrl+Z annule un geste, comme une frappe.</li>
      </ol>
      <p>
        Le code reste la seule source : le dessin ne touche qu'à la fonction <code>vue</code>. Voyez aussi{" "}
        <Link href="/docs/concepteur">le concepteur</Link>, qui ne fait que dessiner.
      </p>

      <h2>Installer des extensions</h2>
      <p>
        Une extension ajoute des commandes à l'IDE. Ouvrez le panneau Extensions, à gauche, puis cliquez sur{" "}
        <strong>Installer</strong>. Trois sont livrées : Claude Code, Trier les lignes et Compter les mots.
      </p>
      <h3>Claude Code</h3>
      <ol>
        <li>Installez l'extension. Si Claude Code n'est pas sur l'ordinateur, l'IDE montre la commande qui l'installe et attend votre accord.</li>
        <li>Choisissez <strong>Ouvrir Claude Code</strong> et connectez-vous avec votre compte Anthropic.</li>
        <li>Posez une question sur votre projet, ou demandez un changement. La réponse s'écrit en bas.</li>
      </ol>
      <p className="note">
        <strong>Ce qui est envoyé.</strong> Vos questions et les fichiers que Claude Code lit partent chez Anthropic. Un changement
        demandé s'écrit directement dans vos fichiers : gardez votre travail dans Git.
      </p>
      <p>
        Vous pouvez aussi écrire la vôtre : un dossier, une description et un programme Feron. Le{" "}
        <a href="https://github.com/fwinflo2-maker/feron/blob/main/docs/EXTENSIONS_IDE.md">guide</a> donne le format.
      </p>

      <h2>Les touches utiles</h2>
      <Tableau
        titres={["Touches", "Effet"]}
        lignes={[
          ["F5", "Exécuter le programme"],
          ["F4", "Passer du code au dessin"],
          ["F9, F10, F11", "Point d'arrêt, avancer d'une ligne, entrer dans une fonction"],
          ["F12", "Aller à la définition d'un nom"],
          ["Ctrl+Maj+P", "Montrer toutes les commandes"],
          ["Ctrl+Maj+X", "Montrer les extensions"],
        ]}
      />

      <h2>Limites</h2>
      <ul>
        <li>Windows seulement.</li>
        <li>Pas de terminal. De Git, seule la branche est montrée.</li>
        <li>Les extensions de VS Code ne fonctionnent pas ici. Sans l'extension Claude Code, l'IDE n'envoie rien.</li>
        <li>Le dessin ne lit pas les boucles, les conditions ni les fonctions qu'une vue appelle. Il le dit, et garde le code.</li>
        <li>Changer un nom agit dans un seul fichier.</li>
        <li>Un fichier de plus de 2 Mo, ou qui n'est pas en UTF-8, n'est pas ouvert.</li>
      </ul>
    </>
  );
}
