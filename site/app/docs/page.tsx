import type { Metadata } from "next";
import Link from "next/link";
import { Essai } from "@/components/Console";
import { DEPOT, VERSION } from "@/lib/site";
import { Tableau } from "./_tableau";

export const metadata: Metadata = {
  title: "Documentation",
  description: "Feron, un langage en français écrit en Rust, pour des programmes qui justifient leurs résultats : ce qu'il sait faire et par où commencer.",
};

// Constaté avec la 0.7.0, sur un ordinateur où Python était introuvable.
const AUTONOMIE = [
  ["Exécuter un programme, avec ou sans `pourquoi`", "Importer une bibliothèque externe, comme NumPy ou Flask"],
  ["Vérifier, déboguer, formater, mesurer et tester", "Installer une bibliothèque avec `feron installer`"],
  ["Les modules fournis : fichiers, dates, données, métier, réseau et les autres", "La fonction `ouvrir`"],
  ["Créer un projet, partager un paquet écrit en Feron", "Les fonctions asynchrones, avec `attendre`"],
];

export default function Presentation() {
  return (
    <>
      <h1>Documentation de Feron</h1>
      <p className="chapo">
        Feron est un langage en français, écrit en Rust, pour des programmes qui justifient leurs résultats, tiennent leurs
        règles et ne laissent rien à moitié fait : paie, comptabilité, facturation, stock. Cette documentation décrit la
        version {VERSION}.
      </p>
      <Essai>{`stock = {"cahier": 40, "règle": 3}
prix = {"cahier": exact("1.99"), "règle": exact("0.85")}
toujours valeur = somme([q * prix[a] pour a, q dans stock.éléments()])

fonction livrer(commande):
    tout ou rien:
        pour article, quantité dans commande.éléments():
            stock[article] -= quantité
            exige stock[article] >= 0, f"il manque : {article}"

livrer({"cahier": 10})
essayer:
    livrer({"cahier": 5, "règle": 4})
sauf comme erreur:
    afficher("Refusé,", erreur)

afficher(stock)
pourquoi valeur`}</Essai>
      <p>
        La seconde commande est refusée, et les cahiers déjà retirés reviennent : c'est <code>tout ou rien</code>. La valeur
        du stock suit chaque changement grâce à <code>toujours</code>. <code>pourquoi</code> dit d'où elle vient.
      </p>
      <p>
        Appuyez sur Exécuter : le programme tourne dans votre navigateur, avec le même interpréteur que sur un
        ordinateur. Rien n'est envoyé à un serveur. La{" "}
        <Link href="/docs/version-0-10">version 0.10 en détail</Link> dit ce qui a changé.
      </p>

      <h2>Par où commencer</h2>
      <ul>
        <li>
          Vous n'avez jamais programmé : suivez la <Link href="/visite">visite guidée</Link>, leçon par leçon, sans rien
          installer.
        </li>
        <li>
          Vous programmez déjà : <Link href="/docs/comparaison">Feron et les autres langages</Link> montre le même programme en trois langages,
          et <Link href="/docs/depuis-python">Venir de Python</Link> sert de table de traduction.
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

      <h2>Ce qui fait Feron</h2>
      <ul>
        <li>
          <strong>Justifier.</strong> <Link href="/docs/pourquoi">pourquoi</Link> remonte les calculs qui ont donné une
          valeur.
        </li>
        <li>
          <strong>Tenir une règle.</strong> <Link href="/docs/pourquoi">toujours</Link> garde une formule à jour ;{" "}
          <code>exige</code> refuse ce qui ne doit pas arriver.
        </li>
        <li>
          <strong>Ne rien laisser à moitié fait.</strong> <Link href="/docs/pourquoi">tout ou rien</Link> annule un bloc qui
          échoue.
        </li>
        <li>
          <strong>Compter juste.</strong> Un nombre <Link href="/docs/metier">exact</Link> ne perd pas de centime en
          silence, et un mélange de types ambigu est une erreur.
        </li>
        <li>
          <strong>Expliquer les erreurs.</strong> Un message dit ce qui ne va pas, où, et souvent comment corriger.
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
        
      </ul>

      <h2>Ce que Feron fait seul</h2>
      <Tableau titres={["Feron s'en charge", "Demande Python"]} lignes={AUTONOMIE} />
      <p>
        Les fichiers à télécharger contiennent Python. Il ne démarre que si un programme en a besoin. La console de ce site
        ne l'a pas : ces exemples-là s'exécutent sur votre ordinateur.
      </p>

      <h2>D'où vient le nom</h2>
      <p>
        Feron vient du latin « ferō », porter. Dans le logo, l'aile du F porte une flamme, celle du fer que l'on forge.
      </p>
      <p>
        Le langage a été créé par Winamou Florent, ingénieur en génie logiciel, NEXUS TECHNOLOGIES. Son code source est
        ouvert, sous licence MIT, dans le <a href={DEPOT}>dépôt GitHub</a>.
      </p>
    </>
  );
}
