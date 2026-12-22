import type { Metadata } from "next";
import Link from "next/link";
import { Code } from "@/components/Code";
import { Tableau } from "../_tableau";

export const metadata: Metadata = {
  title: "La commande feron",
  description: "Toutes les formes de la commande feron, la console interactive et les codes de sortie.",
};

export default function Commandes() {
  return (
    <>
      <h1>La commande feron</h1>
      <p className="chapo">Tout ce que l'on peut demander à Feron depuis un terminal.</p>
      <Tableau
        titres={["Commande", "Effet"]}
        lignes={[
          ["`feron`", "Ouvre la console interactive"],
          ["`feron programme.feron`", "Exécute un fichier"],
          ["`feron -c \"2 + 3 * 4\"`", "Exécute un texte et montre sa valeur"],
          ["`feron nouveau mon-projet`", "Crée un projet"],
          ["`feron installer flask`", "Installe des bibliothèques Python dans le projet"],
          ["`feron installer`", "Installe celles que `dependances.txt` énumère"],
          ["`feron paquet`", "Montre, crée, ajoute ou retire des paquets écrits en Feron"],
          ["`feron verifier`", "Cherche les erreurs du dossier sans l'exécuter ; `feron verifier essai.feron` se limite à un fichier et à ses modules"],
          ["`feron python`", "Montre le Python employé et le vérifie"],
          ["`feron --jetons \"2 + 3\"`", "Montre les jetons produits par le lexer"],
          ["`feron --arbre \"2 + 3\"`", "Montre l'arbre produit par le parser"],
          ["`feron --version`, `feron --aide`", "Donne la version ou le mode d'emploi"],
        ]}
      />
      <p>
        <code>nouveau</code>, <code>installer</code> et <code>python</code> sont détaillés dans{" "}
        <Link href="/docs/projets">Créer un projet</Link>. <code>paquet</code> l'est dans{" "}
        <Link href="/docs/paquets">Partager un paquet Feron</Link>.
      </p>

      <h2>La console interactive</h2>
      <p>
        Elle sert à essayer une ligne, vérifier un calcul ou découvrir une bibliothèque. Les variables restent d'une
        ligne à l'autre. Une ligne vide termine un bloc.
      </p>
      <Tableau
        titres={["Dans la console", "Effet"]}
        lignes={[
          ["`:aide`", "Rappelle le mode d'emploi"],
          ["`:quitter`", "Ferme la console ; `quitter()` convient aussi"],
        ]}
      />

      <h2>Donner des arguments au programme</h2>
      <p>
        Ce qui suit le nom du fichier est pour votre programme. Il le lit avec le module Python <code>sys</code> :{" "}
        <code>sys.argv[1]</code> est le premier argument.
      </p>
      <Code langue="texte">{`feron rapport.feron janvier`}</Code>

      <h2>Les codes de sortie</h2>
      <p>Un script ou un service de tests lit ce nombre pour savoir si le programme a réussi.</p>
      <Tableau
        titres={["Code", "Sens"]}
        lignes={[
          ["0", "Le programme s'est terminé normalement"],
          ["1", "Une erreur l'a arrêté, ou `quitter(\"message\")`"],
          ["2", "La commande est mal écrite"],
          ["130", "Le programme a été interrompu avec Ctrl + C ; ce nombre peut différer sous Windows"],
          ["n", "Le programme a appelé `quitter(n)`"],
        ]}
      />
      <p>
        Les messages d'erreur vont sur la sortie d'erreur, séparée de ce que le programme affiche.
      </p>

      <h2>Les variables d'environnement</h2>
      <Tableau
        titres={["Variable", "Effet"]}
        lignes={[
          ["`FERON_PYTHON`", "Chemin du Python à employer"],
          ["`FERON_TRACE=1`", "Ajoute aux erreurs la trace complète de Python"],
        ]}
      />
    </>
  );
}
