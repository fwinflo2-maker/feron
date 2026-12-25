import type { Metadata } from "next";
import Link from "next/link";
import { Code } from "@/components/Code";
import { ExemplePython } from "../_python";
import { Tableau } from "../_tableau";

export const metadata: Metadata = {
  title: "Lire et écrire des fichiers",
  description: "Lire et écrire un fichier texte, CSV ou JSON avec les modules de Feron, sans Python, et ouvrir une image ou un très grand fichier.",
};

export default function Fichiers() {
  return (
    <>
      <h1>Lire et écrire des fichiers</h1>
      <p className="chapo">Garder des données après la fin du programme, ou lire celles d'un autre.</p>
      <p className="note">
        Le navigateur n'a pas accès à vos fichiers : ces programmes s'exécutent sur votre ordinateur. Les modules{" "}
        <code>fichiers</code> et <code>données</code> sont compris dans Feron et marchent sans Python.
      </p>

      <h2>À quoi ça sert</h2>
      <p>
        Une variable disparaît à la fin du programme, un fichier reste. Un fichier texte convient pour un journal ou une
        liste, CSV pour un tableau à ouvrir dans un tableur, JSON pour des données imbriquées. Au-delà de quelques
        milliers de lignes à croiser, une <Link href="/docs/guides/base-de-donnees">base de données</Link> est plus
        pratique.
      </p>

      <h2>Un texte</h2>
      <Code titre="journal.fe">{`importer fichiers

fichiers.écrire("journal.txt", "Ouverture\\n")
fichiers.ajouter("journal.txt", "Vente : 12.50\\n")

pour ligne dans fichiers.lignes("journal.txt"):
    afficher("-", ligne)`}</Code>
      <Code langue="texte" titre="feron journal.fe">{`- Ouverture
- Vente : 12.50`}</Code>
      <p>
        <code>écrire</code> remplace tout le contenu, <code>ajouter</code> écrit à la fin. Le fichier est refermé aussitôt :
        il n'y a rien à fermer. Les textes sont en UTF-8.
      </p>

      <h2>Un tableau : CSV</h2>
      <p>
        <code>données</code> transforme un texte CSV en liste de dictionnaires, et l'inverse. Chaque valeur lue est un texte :
        convertissez les nombres, avec <code>exact</code> pour un montant.
      </p>
      <Code titre="ventes.fe">{`importer données, fichiers

fichiers.écrire("ventes.csv", "article;montant\\ncahier;19.90\\nstylo;4.50\\n")

ventes = données.lire_csv(fichiers.lire("ventes.csv"), séparateur=";")
total = somme([exact(v["montant"]) pour v dans ventes])
afficher("Total :", total)

ventes.ajouter({"article": "règle", "montant": "0.85"})
fichiers.écrire("ventes.csv", données.écrire_csv(ventes, séparateur=";"))
afficher(fichiers.lire("ventes.csv"))`}</Code>
      <Code langue="texte" titre="feron ventes.fe">{`Total : 24.40
article;montant
cahier;19.90
stylo;4.50
règle;0.85`}</Code>

      <h2>Des réglages : JSON</h2>
      <Code titre="reglages.fe">{`importer données, fichiers

réglages = {"boutique": "Le Cahier", "taux": 20, "ouvert": vrai}
fichiers.écrire("reglages.json", données.écrire_json(réglages, retrait=2))

relus = données.lire_json(fichiers.lire("reglages.json"))
afficher(relus["boutique"], relus["taux"] + 1)`}</Code>
      <Code langue="texte" titre="feron reglages.fe">{`Le Cahier 21`}</Code>
      <p>
        JSON garde les listes, les dictionnaires, les nombres et les textes. Un montant exact relu devient un décimal
        ordinaire : écrivez-le en texte, puis relisez-le avec <code>exact</code>.
      </p>

      <h2>Un fichier absent, un dossier</h2>
      <Code titre="archives.fe">{`importer fichiers

essayer:
    contenu = fichiers.lire("absent.txt")
sauf ErreurFichier comme erreur:
    afficher("Rien à lire :", erreur)

si non fichiers.existe("archives"):
    fichiers.créer_dossier("archives")
fichiers.écrire("archives/janvier.txt", "Tout va bien.")
afficher(fichiers.lister("archives"), fichiers.taille("archives/janvier.txt"), "octets")`}</Code>
      <Code langue="texte" titre="feron archives.fe">{`Rien à lire : impossible de lire « absent.txt » : il n'existe pas
["janvier.txt"] 13 octets`}</Code>

      <h2>ouvrir : les grands fichiers et les bibliothèques</h2>
      <p>
        La fonction <code>ouvrir</code> passe par Python. Elle sert quand un fichier est trop grand pour tenir en mémoire, ou
        quand une bibliothèque externe attend un fichier ouvert.
      </p>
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

      <h3>Un fichier absent</h3>
      <ExemplePython nom="fichier_absent" />

      <h3>CSV avec le module csv</h3>
      <p>
        Le module <code>csv</code> s'occupe des séparateurs et des guillemets. Chaque valeur lue est un texte :
        convertissez les nombres.
      </p>
      <ExemplePython nom="fichier_csv" />

      <h3>JSON avec le module json</h3>
      <p>
        JSON garde les listes, les dictionnaires, les nombres et les textes. <code>ensure_ascii=faux</code> laisse les
        accents lisibles.
      </p>
      <ExemplePython nom="fichier_json" />

      <h3>Les dossiers avec pathlib</h3>
      <p>
        <code>pathlib</code> assemble les chemins avec <code>/</code> sur tous les systèmes, et cherche des fichiers par
        motif.
      </p>
      <ExemplePython nom="dossiers" />

      <h2>Les erreurs fréquentes</h2>
      <ul>
        <li>
          Écrire pour ajouter une ligne : <code>fichiers.écrire</code> et le mode <code>"w"</code> effacent le contenu
          précédent. Employez <code>fichiers.ajouter</code> ou <code>"a"</code>.
        </li>
        <li>
          Écrire un chemin Windows avec des barres simples : dans <code>{String.raw`"C:\nouveau"`}</code>, <code>{String.raw`\n`}</code> est un
          retour à la ligne. Écrivez <code>{String.raw`r"C:\nouveau"`}</code> ou <code>"C:/nouveau"</code>.
        </li>
        <li>
          Oublier le retour à la ligne : ni <code>ajouter</code> ni <code>write</code> ne l'écrivent. Mettez{" "}
          <code>\n</code> vous-même.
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
