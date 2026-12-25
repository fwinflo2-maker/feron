import type { Metadata } from "next";
import Link from "next/link";
import { Code } from "@/components/Code";
import { Tableau } from "../_tableau";

export const metadata: Metadata = {
  title: "Créer un projet",
  description: "Créer un projet Feron, installer des bibliothèques Python et le partager.",
};

export default function Projets() {
  return (
    <>
      <h1>Créer un projet</h1>
      <p className="chapo">Un dossier par projet, avec son programme et la liste de ses bibliothèques.</p>

      <h2>À quoi ça sert</h2>
      <p>
        Deux projets peuvent demander des versions différentes d'une même bibliothèque. Feron installe donc les
        bibliothèques dans le dossier du projet, sans toucher au reste de l'ordinateur. Pour essayer une idée, un simple
        fichier <code>.feron</code> suffit.
      </p>

      <h2>Commencer</h2>
      <Code langue="texte">{`feron nouveau mon-projet
cd mon-projet
feron principal.feron`}</Code>
      <Tableau
        titres={["Fichier", "Contenu"]}
        lignes={[
          ["`principal.feron`", "Le programme de départ"],
          ["`dependances.txt`", "Les bibliothèques Python du projet, vide au départ"],
          ["`LISEZMOI.md`", "La présentation du projet"],
          ["`.gitignore`", "Ce que Git doit ignorer, dont le dossier `.venv`"],
        ]}
      />
      <p>
        La commande refuse d'écrire dans un dossier qui contient déjà quelque chose.
      </p>

      <h2>Installer des bibliothèques</h2>
      <Code langue="texte">{`feron installer flask requests`}</Code>
      <p>La première fois, Feron crée un dossier <code>.venv</code>, un Python propre au projet. Ensuite il :</p>
      <ol>
        <li>télécharge et installe les bibliothèques avec pip, l'outil d'installation de Python ;</li>
        <li>
          note leur nom dans <code>dependances.txt</code>.
        </li>
      </ol>
      <p>
        Pour fixer une version, écrivez-la : <code>feron installer flask==3.1.0</code>. Lancez la commande depuis le
        projet ou l'un de ses dossiers.
      </p>

      <p>
        La page <Link href="/docs/bibliotheques-approuvees">Bibliothèques pour Feron</Link> présente les bibliothèques
        par usage. <Link href="/docs/bibliotheques-fonctionnement">Comment ça marche</Link> détaille l'installation
        et les causes d'un échec.
      </p>
      <p>
        Pour des modules écrits en Feron, voir <Link href="/docs/paquets">Partager un paquet Feron</Link>.
      </p>

      <h2>Partager le projet</h2>
      <p>
        Partagez les fichiers <code>.feron</code> et <code>dependances.txt</code>, mais pas <code>.venv</code>, qui est
        lourd et propre à votre ordinateur. La personne qui reçoit le projet installe tout avec :
      </p>
      <Code langue="texte">{`feron installer`}</Code>

      <h2>Quel Python est employé</h2>
      <p>Feron prend le premier qu'il trouve, dans cet ordre :</p>
      <ol>
        <li>
          celui que désigne la variable d'environnement <code>FERON_PYTHON</code> ;
        </li>
        <li>
          celui du dossier <code>.venv</code> du projet, ou d'un dossier parent ;
        </li>
        <li>l'environnement Python actif dans le terminal ;</li>
        <li>le Python fourni avec Feron, si vous l'avez téléchargé ;</li>
        <li>le Python installé sur l'ordinateur.</li>
      </ol>
      <p>
        <code>feron python</code> montre son emplacement, son origine et sa version, puis vérifie qu'il convient.
      </p>

      <h2>Organiser les fichiers</h2>
      <ul>
        <li>
          Gardez dans <code>principal.feron</code> ce qui démarre le programme, et rangez le reste dans des{" "}
          <Link href="/docs/modules">modules</Link>.
        </li>
        <li>Un module par sujet : les produits, le panier, les rapports.</li>
        <li>Un fichier de tests, à lancer après chaque changement.</li>
      </ul>
      <p>
        <Link href="/docs/premier-projet">Un premier vrai projet</Link> suit cette organisation pas à pas.
      </p>

      <h2>En cas de problème</h2>
      <ul>
        <li>
          « Python est introuvable » : installez-le depuis <a href="https://www.python.org/downloads/">python.org</a>.
        </li>
        <li>
          Sous Debian et Ubuntu, la création de <code>.venv</code> demande le paquet <code>python3-venv</code>.
        </li>
        <li>
          L'installation échoue : lisez les lignes de pip affichées plus haut. Le plus souvent, le nom est mal écrit, le
          réseau manque, ou la bibliothèque n'accepte pas votre version de Python.
        </li>
      </ul>
    </>
  );
}
