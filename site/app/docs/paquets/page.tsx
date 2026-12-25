import type { Metadata } from "next";
import Link from "next/link";
import { Code } from "@/components/Code";
import { Tableau } from "../_tableau";

export const metadata: Metadata = {
  title: "Partager un paquet Feron",
  description: "Créer un paquet écrit en Feron, l'ajouter à un projet et le partager par un dossier ou un dépôt Git.",
};

export default function Paquets() {
  return (
    <>
      <h1>Partager un paquet Feron</h1>
      <p className="chapo">Un paquet contient des modules écrits en Feron, que plusieurs projets peuvent employer.</p>

      <h2>Créer un paquet</h2>
      <Code langue="texte">{`feron paquet nouveau conversions`}</Code>
      <Tableau
        titres={["Fichier", "Contenu"]}
        lignes={[
          ["`__init__.feron`", "Ce que donne `importer conversions`"],
          ["`paquet.txt`", "Le nom, la version et la description"],
          ["`LISEZMOI.md`", "Le mode d'emploi"],
        ]}
      />
      <Code titre="conversions/__init__.feron">{`fonction saluer(nom: texte):
    retourner f"Bonjour, {nom} !"`}</Code>
      <Code langue="texte" titre="conversions/paquet.txt">{`nom = conversions
version = 0.1.0
description = Ce que fait ce paquet, en une phrase.`}</Code>

      <h2>L'employer dans un projet</h2>
      <p>Depuis le dossier du projet, donnez l'emplacement du paquet :</p>
      <Code langue="texte">{`feron paquet ajouter ../conversions`}</Code>
      <Code titre="principal.feron">{`importer conversions

afficher(conversions.saluer("Awa"))`}</Code>
      <Code langue="texte" titre="feron principal.feron">{`Bonjour, Awa !`}</Code>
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
        Il n'existe pas de catalogue où chercher un paquet : on le trouve par son adresse. Un paquet peut en demander un
        autre, avec une ligne <code>dépend = nom adresse</code> dans <code>paquet.txt</code>.
      </p>

      <h2>Les commandes</h2>
      <Tableau
        titres={["Commande", "Effet"]}
        lignes={[
          ["`feron paquet`", "Montre les paquets du projet"],
          ["`feron paquet nouveau nom`", "Crée un paquet"],
          ["`feron paquet ajouter adresse version`", "Ajoute un paquet ; la version est facultative"],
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
