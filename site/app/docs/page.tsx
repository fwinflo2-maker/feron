import type { Metadata } from "next";
import Link from "next/link";
import { Essai } from "@/components/Console";
import { DEPOT, VERSION } from "@/lib/site";

export const metadata: Metadata = {
  title: "Documentation",
  description: "Présentation du langage Feron : ce qu'il sait faire, ses principes et par où commencer.",
};

export default function Presentation() {
  return (
    <>
      <h1>Documentation de Feron</h1>
      <p className="chapo">
        Feron est un langage de programmation en français, exécuté par son propre interpréteur, écrit en Rust. Sa syntaxe est
        proche de celle de Python, dont il sait aussi employer les bibliothèques. Cette documentation décrit la version{" "}
        {VERSION}.
      </p>
      <Essai>{`classe Élève:
    fonction __créer__(soi, nom, notes):
        soi.nom = nom
        soi.notes = notes

    fonction moyenne(soi):
        retourner somme(soi.notes) / longueur(soi.notes)

classe_de_sixième = [Élève("Awa", [16, 14]), Élève("Boris", [9, 12])]
pour élève dans classe_de_sixième:
    afficher(f"{élève.nom} : {élève.moyenne():.1f}")`}</Essai>
      <p>
        Appuyez sur Exécuter : le programme tourne dans votre navigateur, avec le même interpréteur que sur un
        ordinateur. Rien n'est envoyé à un serveur. Le site exécute déjà la{" "}
        <Link href="/docs/version-0-7">0.7.0, en préparation</Link> : quelques résultats diffèrent de la {VERSION}.
      </p>

      <h2>Par où commencer</h2>
      <ul>
        <li>
          Vous n'avez jamais programmé : suivez la <Link href="/visite">visite guidée</Link>, leçon par leçon, sans rien
          installer.
        </li>
        <li>
          Vous connaissez Python : lisez <Link href="/docs/depuis-python">Venir de Python</Link>, qui résume les
          différences.
        </li>
        <li>
          Vous voulez écrire un programme sur votre ordinateur :{" "}
          <Link href="/docs/demarrer">installez Feron</Link>, puis construisez{" "}
          <Link href="/docs/premier-projet">un premier vrai projet</Link>.
        </li>
        <li>
          Vous avez un but en tête : les guides pratiques montrent comment{" "}
          <Link href="/docs/guides/donnees">analyser des données</Link>,{" "}
          <Link href="/docs/guides/site-web">créer un site web</Link> ou{" "}
          <Link href="/docs/guides/enseigner">enseigner avec Feron</Link>.
        </li>
        <li>
          Vous cherchez un mot précis : ouvrez les <Link href="/docs/mots-cles">mots-clés</Link>, les{" "}
          <Link href="/docs/operateurs">opérateurs</Link> ou les{" "}
          <Link href="/docs/fonctions-fournies">fonctions fournies</Link>.
        </li>
      </ul>

      <h2>Ajouter une bibliothèque</h2>
      <p>
        Pour l'intelligence artificielle, un site ou un graphique, tapez <code>feron installer</code> et le nom de la
        bibliothèque, puis écrivez <code>importer</code> dans le programme. La page{" "}
        <Link href="/docs/bibliotheques-approuvees">Bibliothèques pour Feron</Link> les présente par usage, avec un
        exemple pour chacune, et <Link href="/docs/bibliotheques-pas-a-pas">Une bibliothèque, pas à pas</Link> suit un petit projet.
      </p>

      <h2>Ce que contient le langage</h2>
      <ul>
        <li>
          Des <Link href="/docs/expressions">nombres</Link>, des <Link href="/docs/textes">textes</Link>, des{" "}
          <Link href="/docs/collections">listes et des dictionnaires</Link>.
        </li>
        <li>
          Des <Link href="/docs/instructions">choix et des boucles</Link>, des{" "}
          <Link href="/docs/fonctions">fonctions</Link> et des <Link href="/docs/classes">classes</Link> avec héritage.
        </li>
        <li>
          Des <Link href="/docs/exceptions">erreurs</Link> que l'on rattrape par genre, et des messages qui montrent la
          ligne, la colonne et une correction.
        </li>
        <li>
          Trois instructions propres à Feron : <Link href="/docs/pourquoi">expliquer une valeur, garder une formule à
          jour, annuler une opération ratée</Link>.
        </li>
        <li>
          Des <Link href="/docs/modules">modules</Link>, pour répartir un programme dans plusieurs fichiers.
        </li>
        <li>
          Des applications graphiques avec <Link href="/docs/feron-ui">Feron UI</Link>, à partir de la version 0.5.0, sous
          Windows. On peut aussi les <Link href="/docs/concepteur">dessiner sans coder</Link>.
        </li>
        <li>
          Des calculs d'argent exacts et des traitements par lots, à la manière de COBOL, avec{" "}
          <Link href="/docs/metier">Feron Métier</Link>.
        </li>
        <li>
          Les <Link href="/docs/python">bibliothèques Python</Link>, comme NumPy, pandas ou Flask, importées telles
          quelles.
        </li>
      </ul>

      <h2>Avec ou sans Python</h2>
      <p>
        Un programme qui n'emploie que le langage et ses fonctions fournies n'a pas besoin de Python. Ses propres{" "}
        <Link href="/docs/bibliotheque">modules</Link> lisent les fichiers et calculent les dates. Il faut Python pour importer
        une de ses bibliothèques, appeler <code>ouvrir</code> ou écrire une fonction asynchrone : celui qui accompagne Feron
        suffit. La console de ce site n'a pas Python : ces exemples-là s'exécutent sur votre ordinateur.
      </p>

      <h2>Les principes</h2>
      <ul>
        <li>
          <strong>Se lire comme une phrase.</strong> Les mots-clés sont des mots français entiers, avec leurs accents.
        </li>
        <li>
          <strong>Expliquer les erreurs.</strong> Un message dit ce qui ne va pas, où, et souvent comment corriger.
        </li>
        <li>
          <strong>Réutiliser l'existant.</strong> Feron se sert des bibliothèques Python au lieu de les réécrire.
        </li>
        <li>
          <strong>Ne jamais donner un résultat faux en silence.</strong> Un calcul impossible ou un mélange de types
          ambigu est une erreur.
        </li>
      </ul>

      <h2>D'où vient le nom</h2>
      <p>
        Feron vient du latin « ferō », porter : un langage qui porte Rust et Python ensemble. Dans le logo, l'aile du F
        porte une flamme, celle du fer que l'on forge.
      </p>
      <p>
        Le langage a été créé par Winamou Florent, ingénieur en génie logiciel, NEXUS TECHNOLOGIES. Son code source est
        ouvert, sous licence MIT, dans le <a href={DEPOT}>dépôt GitHub</a>.
      </p>
    </>
  );
}
