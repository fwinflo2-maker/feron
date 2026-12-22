import type { Metadata } from "next";
import Link from "next/link";
import { ExemplePython } from "../_python";
import { Tableau } from "../_tableau";

export const metadata: Metadata = {
  title: "Lire et écrire des fichiers",
  description: "Ouvrir, lire et écrire un fichier texte, CSV ou JSON en Feron, et parcourir un dossier.",
};

export default function Fichiers() {
  return (
    <>
      <h1>Lire et écrire des fichiers</h1>
      <p className="chapo">Garder des données après la fin du programme, ou lire celles d'un autre.</p>
      <p className="note">
        <code>ouvrir</code> passe par Python, compris dans les versions à télécharger. Ces exemples s'exécutent sur votre
        ordinateur. Pour un texte simple, le module <Link href="/docs/bibliotheque">fichiers</Link> se passe de
        Python.
      </p>

      <h2>À quoi ça sert</h2>
      <p>
        Une variable disparaît à la fin du programme, un fichier reste. Un fichier texte convient pour un journal ou une
        liste, CSV pour un tableau à ouvrir dans un tableur, JSON pour des données imbriquées. Au-delà de quelques
        milliers de lignes à croiser, une <Link href="/docs/guides/base-de-donnees">base de données</Link> est plus
        pratique.
      </p>

      <h2>Le texte</h2>
      <p>
        <code>ouvrir(chemin, mode)</code> donne un fichier. Placez-le toujours dans un bloc{" "}
        <Link href="/docs/avec">avec</Link>, qui le referme. L'encodage est UTF-8, sauf si vous donnez{" "}
        <code>encodage=</code>.
      </p>
      <Tableau
        titres={["Mode", "Effet"]}
        lignes={[
          ["`\"r\"`", "Lire ; c'est le mode par défaut, et le fichier doit exister"],
          ["`\"w\"`", "Écrire ; un fichier existant est vidé"],
          ["`\"a\"`", "Ajouter à la fin"],
          ["`\"x\"`", "Créer ; échoue si le fichier existe déjà"],
          ["`\"rb\"`, `\"wb\"`", "Lire ou écrire des octets, pour une image par exemple"],
        ]}
      />
      <ExemplePython nom="ecrire_puis_lire" />
      <p>
        Parcourir le fichier avec <code>pour</code> lit une ligne à la fois, ce qui convient même à un très grand
        fichier. <code>f.read()</code> donne tout le contenu d'un coup.
      </p>

      <h2>Un fichier absent</h2>
      <ExemplePython nom="fichier_absent" />

      <h2>CSV</h2>
      <p>
        Le module <code>csv</code> s'occupe des séparateurs et des guillemets. Chaque valeur lue est un texte :
        convertissez les nombres.
      </p>
      <ExemplePython nom="fichier_csv" />

      <h2>JSON</h2>
      <p>
        JSON garde les listes, les dictionnaires, les nombres et les textes. <code>ensure_ascii=faux</code> laisse les
        accents lisibles.
      </p>
      <ExemplePython nom="fichier_json" />

      <h2>Les dossiers</h2>
      <p>
        <code>pathlib</code> assemble les chemins avec <code>/</code> sur tous les systèmes, et cherche des fichiers par
        motif.
      </p>
      <ExemplePython nom="dossiers" />

      <h2>Les erreurs fréquentes</h2>
      <ul>
        <li>
          Ouvrir en <code>"w"</code> pour ajouter une ligne : le contenu précédent est perdu. Employez <code>"a"</code>.
        </li>
        <li>
          Écrire un chemin Windows avec des barres simples : dans <code>{String.raw`"C:\nouveau"`}</code>, <code>{String.raw`\n`}</code> est un
          retour à la ligne. Écrivez <code>{String.raw`r"C:\nouveau"`}</code> ou <code>"C:/nouveau"</code>.
        </li>
        <li>
          Oublier que <code>write</code> n'ajoute pas de retour à la ligne : écrivez <code>\n</code> vous-même.
        </li>
        <li>
          Chercher le fichier au mauvais endroit : un chemin simple part du dossier d'où la commande est lancée, pas de
          celui du programme.
        </li>
      </ul>
      <p>
        Le guide <Link href="/docs/guides/fichiers">Automatiser des fichiers</Link> range, sauvegarde et modifie des
        dossiers entiers.
      </p>
    </>
  );
}
