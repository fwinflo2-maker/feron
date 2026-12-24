import type { Metadata } from "next";
import Link from "next/link";
import { Code } from "@/components/Code";
import { DEPOT } from "@/lib/site";
import { Tableau } from "../_tableau";

export const metadata: Metadata = {
  title: "Dessiner une interface sans coder",
  description: "Le concepteur visuel de Feron UI : posez les éléments à la souris, il écrit le code source Feron.",
};

export default function Concepteur() {
  return (
    <>
      <h1>Dessiner une interface sans coder</h1>
      <p className="chapo">Posez les éléments à la souris. Le concepteur visuel de Feron UI écrit le code source.</p>
      <p className="note">
        <strong>Prototype, sous Windows.</strong> Il est compris dans Feron depuis la{" "}
        <Link href="/telecharger">version 0.5.0</Link> : rien d'autre à installer.
      </p>

      <h2>L'ouvrir</h2>
      <p>Dans un terminal, donnez le nom du fichier à créer ou à reprendre :</p>
      <Code langue="texte">{`feron concevoir accueil.fe`}</Code>
      <figure className="capture">
        <img src="/ecran/concepteur-client.webp" width={1180} height={760} alt="Le concepteur : la liste des éléments à gauche, un formulaire « Nouveau client » au centre, sa structure et les réglages du bouton choisi à droite." />
        <figcaption>Un formulaire dessiné dans le concepteur. À gauche les éléments, au centre la page, à droite les réglages.</figcaption>
      </figure>

      <h2>Dessiner</h2>
      <ol>
        <li>Glissez un élément de la gauche vers la page, ou cliquez dessus pour l'ajouter.</li>
        <li>Choisissez-le sur la page, puis changez son texte et ses réglages à droite.</li>
        <li>Déplacez-le à la souris, ou avec Monter et Descendre.</li>
        <li>Enregistrez avec Ctrl+S. Ctrl+Z annule.</li>
      </ol>
      <Tableau
        titres={["Pour", "Éléments à poser"]}
        lignes={[
          ["Ranger", "`Colonne`, `Ligne`, `Grille`, `Carte`, `Défilant`, `Séparateur`, `Ressort`"],
          ["Montrer", "`Titre`, `Texte`, `Progression`"],
          ["Agir", "`Bouton`, `Champ`, `Case`, `Curseur`"],
        ]}
      />

      <h2>Le code qu'il écrit</h2>
      <p>Voici le fichier obtenu pour le formulaire de l'image, sans retouche :</p>
      <Code>{`# Dessiné avec « feron concevoir » : ce fichier peut être relu et réécrit.
#
# \`valeurs\` donne le contenu des champs et \`gestes\` les fonctions à appeler,
# rangés par le nom de chaque élément.

depuis écran importer Bouton, Champ, Colonne, Titre, lancer


fonction vue(valeurs, gestes):
    renvoyer Colonne(
        Titre("Nouveau client"),
        Champ("Nom", valeurs.obtenir("Nom", ""), gestes.obtenir("Nom")),
        Champ("Téléphone", valeurs.obtenir("Téléphone", ""), gestes.obtenir("Téléphone")),
        Bouton("Enregistrer le client", gestes.obtenir("Enregistrer le client"), variante="principal"),
        espace=12,
        intérieur=24,
    )


si __name__ == "__main__":
    lancer(fonction(): vue({}, {}), titre="Aperçu")`}</Code>
      <p>
        C'est un programme Feron ordinaire. <code>feron accueil.fe</code> montre l'aperçu, et{" "}
        <code>feron concevoir accueil.fe</code> rouvre le dessin.
      </p>

      <h2>Le faire agir</h2>
      <p>
        Le dessin ne dit pas ce que fait un bouton : cette partie s'écrit dans un autre fichier, <code>clients.fe</code>. Vous
        pouvez ensuite redessiner <code>accueil.fe</code> sans y toucher, tant que les éléments gardent leur nom.
      </p>
      <Code>{`importer accueil
importer lancer depuis écran

client = {"Nom": "", "Téléphone": ""}

fonction changer(champ):
    fonction ranger(écrit):
        client[champ] = écrit
    renvoyer ranger

fonction enregistrer():
    afficher("Client :", client["Nom"], client["Téléphone"])

gestes = {
    "Nom": changer("Nom"),
    "Téléphone": changer("Téléphone"),
    "Enregistrer le client": enregistrer,
}

lancer(fonction(): accueil.vue(client, gestes), "Clients", 480, 360)`}</Code>

      <h2>Limites</h2>
      <ul>
        <li>Pas encore de listes, de conditions, de couleurs, ni de composants écrits par vous.</li>
        <li>On ne choisit qu'un élément à la fois.</li>
        <li>
          Il ne rouvre que les vues simples, comme celles qu'il écrit. Un fichier qu'il ne comprend pas en entier, ou auquel
          vous avez ajouté du code, est refusé, et jamais écrasé.
        </li>
        <li>Les fenêtres ne s'ouvrent que sous Windows.</li>
      </ul>
      <p>
        Pour aller plus loin que le dessin, voyez <Link href="/docs/feron-ui">Feron UI</Link>. Le concepteur est lui-même écrit
        en Feron : <a href={`${DEPOT}/tree/main/applications/concepteur`}>son code est dans le dépôt</a>.
      </p>
    </>
  );
}
