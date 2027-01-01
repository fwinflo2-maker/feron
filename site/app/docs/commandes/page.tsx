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
      <p className="note">
        Les commandes marquées 0.7.0 sont nouvelles dans <Link href="/docs/version-0-7">cette version</Link>. Pour connaître la
        vôtre, tapez <code>feron --version</code>.
      </p>

      <h2>Obtenir de l'aide</h2>
      <Tableau
        titres={["Commande", "Effet"]}
        lignes={[
          ["`feron --aide`", "Montre toutes les commandes"],
          ["`feron aide installer`", "Explique une commande, avec des exemples (0.7.0)"],
          ["`feron aide toujours`", "Explique un mot du langage (0.7.0)"],
          ["`feron --version`", "Donne la version ; `feron -v` et `feron version` aussi (0.7.0)"],
        ]}
      />

      <h2>Écrire et exécuter</h2>
      <Tableau
        titres={["Commande", "Effet"]}
        lignes={[
          ["`feron`", "Ouvre la console interactive"],
          ["`feron programme.fe`", "Exécute un fichier ; ce qui suit va au programme"],
          ["`feron -c \"2 + 3 * 4\"`", "Exécute un texte et montre sa valeur"],
          ["`feron verifier`", "Cherche les erreurs du dossier, sans l'exécuter"],
          ["`feron verifier essai.fe`", "Cherche celles d'un fichier et de ses modules"],
          ["`feron verifier --types`", "Compare aussi les types que vous avez écrits (expérimental)"],
          ["`feron suivre essai.fe`", "Relance le programme quand un de ses fichiers change ; une fenêtre reste ouverte et garde ce qu'elle montre"],
          ["`feron tester`", "Exécute les fonctions `test_...` du projet"],
          ["`feron profiler essai.fe`", "Montre où passe le temps (expérimental)"],
          ["`feron formater`", "Met en page les fichiers du dossier"],
          ["`feron formater --vérifier`", "Dit ceux qui sont à mettre en page, sans y toucher"],
          ["`feron moderniser`", "Remplace les anciens mots du langage (expérimental)"],
          ["`feron depuis-python paie.py`", "Traduit un programme Python en Feron, et dit ce qui reste à reprendre (prochaine version)"],
          ["`feron agent`", "Prête les outils de Feron à un assistant de programmation, par le protocole MCP (prochaine version)"],
          ["`feron vocabulaire`", "Montre les mots du langage et leur sens"],
          ["`feron ide`", "Ouvre Feron IDE ; un dossier ou un fichier peut suivre (Windows, expérimental)"],
          ["`feron concevoir vue.fe`", "Dessine une interface et l'écrit en Feron (Windows)"],
        ]}
      />

      <h2>Projets et bibliothèques</h2>
      <p>
        Voir <Link href="/docs/projets">Créer un projet</Link> et{" "}
        <Link href="/docs/bibliotheques-approuvees">Bibliothèques pour Feron</Link>.
      </p>
      <Tableau
        titres={["Commande", "Effet"]}
        lignes={[
          ["`feron nouveau mon-projet`", "Crée un projet"],
          ["`feron installer flask`", "Installe une bibliothèque dans le projet"],
          ["`feron installer`", "Installe tout ce que le projet énumère"],
          ["`feron désinstaller flask`", "Retire une bibliothèque du projet (0.7.0)"],
          ["`feron lister`", "Montre les bibliothèques du projet et leur version (0.7.0)"],
          ["`feron actualiser flask`", "Prend la dernière version ; sans nom, de toutes (0.7.0)"],
          ["`feron pip ...`", "Transmet la suite à pip, pour qui le connaît (0.7.0)"],
          ["`feron python`", "Montre le Python employé et le vérifie"],
        ]}
      />

      <h2>Paquets écrits en Feron</h2>
      <p>
        Voir <Link href="/docs/paquets">Partager un paquet Feron</Link>.
      </p>
      <Tableau
        titres={["Commande", "Effet"]}
        lignes={[
          ["`feron paquet`", "Montre ceux du projet"],
          ["`feron paquet nouveau geo`", "Crée un paquet à partager"],
          ["`feron paquet ajouter ../geo`", "Ajoute un paquet : un dossier ou une adresse Git, suivie de `#dossier` s'il n'est pas à la racine"],
          ["`feron paquet actualiser`", "Prend la version suivante des paquets, ou d'un seul avec son nom (0.11.0)"],
          ["`feron paquet retirer geo`", "Le retire du projet"],
        ]}
      />

      <h2>Options d'exécution</h2>
      <p>
        Elles se placent avant le nom du programme et sont expérimentales. Sauf avec <code>--types</code>, le programme s'exécute
        sans Python.
      </p>
      <Tableau
        titres={["Commande", "Effet"]}
        lignes={[
          ["`feron --isolé essai.fe`", "Refuse l'accès aux fichiers"],
          ["`feron --tours 1000000 essai.fe`", "Arrête le programme après ce nombre d'étapes"],
          ["`feron --mémoire 256 essai.fe`", "L'arrête s'il emploie plus de 256 Mio"],
          ["`feron --enregistrer journal essai.fe`", "Note dans un journal l'heure, le hasard et le clavier"],
          ["`feron --rejouer journal essai.fe`", "Refait la même exécution"],
          ["`feron --types essai.fe`", "Vérifie pendant l'exécution les types écrits ; vaut aussi pour `tester`"],
        ]}
      />

      <h2>Comprendre et dépanner</h2>
      <Tableau
        titres={["Commande", "Effet"]}
        lignes={[
          ["`feron diagnostic`", "Examine l'installation, sans rien changer"],
          ["`feron serveur`", "Renseigne un éditeur de texte, par le protocole LSP ; c'est l'éditeur qui le lance"],
          ["`feron deboguer`", "Exécute pas à pas pour un éditeur, par le protocole DAP (expérimental)"],
          ["`feron --jetons \"2 + 3\"`", "Montre les jetons produits par le lexer"],
          ["`feron --arbre \"2 + 3\"`", "Montre l'arbre produit par le parser"],
        ]}
      />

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
        Ce qui suit le nom du fichier est pour votre programme. Le module <code>programme</code> donne la liste, en textes.
      </p>
      <Code titre="rapport.fe">{`importer programme

arguments = programme.arguments()
si non arguments:
    quitter("Précisez un mois : feron rapport.fe janvier")
afficher("Rapport de", arguments[0])`}</Code>
      <Code langue="texte" titre="feron rapport.fe janvier">{`Rapport de janvier`}</Code>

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
