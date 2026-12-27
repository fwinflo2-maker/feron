import type { Metadata } from "next";
import Link from "next/link";
import { Code } from "@/components/Code";
import CATALOGUE from "@/contenu/catalogue.json";
import { Tableau } from "../_tableau";

export const metadata: Metadata = {
  title: "Partager un paquet Feron",
  description: "Créer un paquet écrit en Feron, l'ajouter à un projet et le partager par un dossier, un dépôt Git ou le catalogue.",
};

export default function Paquets() {
  return (
    <>
      <h1>Partager un paquet Feron</h1>
      <p className="chapo">Un paquet contient des modules écrits en Feron, que plusieurs projets peuvent employer.</p>

      <h2>À quoi ça sert</h2>
      <p>
        Une règle d'arrondi ou un calcul de prime finit copié dans trois programmes, puis corrigé dans un seul. Un paquet le
        garde au même endroit, avec un numéro de version. Il se crée, s'ajoute et s'emploie sans Python.
      </p>
      <p>
        Pour un seul projet, un simple <Link href="/docs/modules">module</Link> suffit : un fichier à côté du programme.
      </p>

      <h2>Prendre un paquet du catalogue</h2>
      <p>
        Depuis la <Link href="/docs/version-0-8">0.8.0</Link>, un paquet du catalogue s'ajoute par son nom. Git doit être
        installé.
      </p>
      <Code langue="texte">{`feron paquet chercher
feron paquet ajouter validation`}</Code>
      <Tableau
        titres={["Paquet", "Version", "Ce qu'il fait"]}
        lignes={CATALOGUE.map((p) => [`\`${p.nom}\``, p.version, p.description])}
      />
      <p>
        Sans mot, <code>chercher</code> montre tout. Ces paquets sont tous écrits par l'auteur de Feron : ce sont les
        bibliothèques expérimentales du projet. Feron contrôle que le paquet reçu est bien celui qui a été inscrit.
      </p>

      <h2>Passer à la version suivante</h2>
      <p>
        Une version installée ne change pas toute seule. Depuis la 0.11.0, une commande prend la suivante, pour un paquet ou
        pour tous :
      </p>
      <Code langue="texte">{`feron paquet actualiser validation
feron paquet actualiser`}</Code>
      <p>
        Un paquet du catalogue passe à la dernière version relue. Un paquet pris à son adresse passe à la dernière version de
        son dépôt. Feron affiche l'ancienne et la nouvelle : essayez votre programme avant d'enregistrer le changement.
      </p>

      <h2>Créer un paquet</h2>
      <Code langue="texte">{`feron paquet nouveau conversions`}</Code>
      <Tableau
        titres={["Fichier", "Contenu"]}
        lignes={[
          ["`__init__.fe`", "Ce que donne `importer conversions`"],
          ["`paquet.txt`", "Le nom, la version et la description"],
          ["`LISEZMOI.md`", "Le mode d'emploi"],
        ]}
      />
      <Code titre="conversions/__init__.fe">{`fonction saluer(nom: texte):
    retourner f"Bonjour, {nom} !"`}</Code>
      <Code langue="texte" titre="conversions/paquet.txt">{`nom = conversions
version = 0.1.0
description = Ce que fait ce paquet, en une phrase.`}</Code>

      <h2>L'employer dans un projet</h2>
      <p>Depuis le dossier du projet, donnez l'emplacement du paquet :</p>
      <Code langue="texte">{`feron paquet ajouter ../conversions`}</Code>
      <Code titre="principal.fe">{`importer conversions

afficher(conversions.saluer("Awa"))`}</Code>
      <Code langue="texte" titre="feron principal.fe">{`Bonjour, Awa !`}</Code>
      <p>
        Le paquet est copié dans <code>paquets/</code> et noté dans <code>paquets.txt</code>. Rien de ce qu'il contient
        n'est exécuté pendant l'ajout. Son code s'exécute quand vous l'importez : n'ajoutez que des paquets dont vous
        connaissez l'auteur.
      </p>

      <h2>Le partager</h2>
      <p>
        Placez-le dans un dépôt Git. Les autres l'ajoutent par son adresse, suivie au besoin d'une version. Git doit être
        installé sur leur ordinateur.
      </p>
      <Code langue="texte">{`feron paquet ajouter https://exemple.org/conversions.git v1`}</Code>
      <p>
        Pour qu'il se trouve par son nom, proposez-le au{" "}
        <a href="https://github.com/fwinflo2-maker/feron/blob/main/catalogue/LISEZMOI.md">catalogue</a>. Un paquet peut en
        demander un autre, avec une ligne <code>dépend = nom adresse</code> dans <code>paquet.txt</code>.
      </p>

      <h2>Les erreurs fréquentes</h2>
      <ul>
        <li>
          Corriger le paquet, puis s'étonner que rien ne change : le projet emploie sa copie, dans <code>paquets/</code>.
          <code>feron paquet actualiser</code> la remplace.
        </li>
        <li>
          Confondre avec une bibliothèque externe. <code>feron paquet ajouter</code> prend du code écrit en Feron ;{" "}
          <code>feron installer flask</code> télécharge une bibliothèque, et demande Python.
        </li>
      </ul>

      <h2>Les commandes</h2>
      <Tableau
        titres={["Commande", "Effet"]}
        lignes={[
          ["`feron paquet`", "Montre les paquets du projet"],
          ["`feron paquet nouveau nom`", "Crée un paquet"],
          ["`feron paquet chercher mot`", "Cherche dans le catalogue (0.8.0)"],
          ["`feron paquet ajouter nom`", "Ajoute un paquet du catalogue (0.8.0)"],
          ["`feron paquet ajouter adresse version`", "Ajoute un paquet ; la version est facultative"],
          ["`feron paquet actualiser nom`", "Prend la version suivante ; sans nom, celle de tous les paquets (0.11.0)"],
          ["`feron paquet retirer nom`", "Le retire du projet"],
          ["`feron installer`", "Installe tout ce que `paquets.txt` et `dependances.txt` énumèrent"],
        ]}
      />
      <p>
        Pour les bibliothèques à installer, voir <Link href="/docs/bibliotheques-approuvees">Bibliothèques pour Feron</Link>.
      </p>
    </>
  );
}
