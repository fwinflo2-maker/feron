import type { Metadata } from "next";
import Link from "next/link";
import { Code } from "@/components/Code";
import { ExemplePython } from "../../_python";

export const metadata: Metadata = {
  title: "Analyser des données",
  description: "Lire un fichier CSV, le nettoyer, le résumer et l'enregistrer avec pandas depuis Feron.",
};

export default function GuideDonnees() {
  return (
    <>
      <h1>Analyser des données</h1>
      <p className="chapo">
        Partir d'un fichier de ventes imparfait, le nettoyer et répondre à une question : quelle ville rapporte le plus ?
      </p>
      <Code langue="texte">{`feron nouveau ventes
cd ventes
feron installer pandas`}</Code>
      <p>
        pandas est utile dès qu'un tableau a des colonnes à filtrer, à regrouper ou à croiser. Pour une dizaine de
        valeurs, une <Link href="/docs/collections">liste ou un dictionnaire</Link> suffit.
      </p>

      <h2>1. Les données</h2>
      <p>
        Ce programme crée le fichier d'essai. Il contient exprès deux défauts courants : une quantité manquante et une
        ligne en double.
      </p>
      <ExemplePython nom="preparer_ventes" />

      <h2>2. Regarder avant de calculer</h2>
      <p>
        Combien de lignes ? Que manque-t-il ? Un calcul fait sur des données que l'on n'a pas regardées est rarement
        juste.
      </p>
      <ExemplePython nom="explorer_ventes" />

      <h2>3. Nettoyer</h2>
      <p>
        On retire les doublons et les lignes sans quantité, puis on ajoute deux colonnes. Une opération s'applique à toute
        la colonne, sans boucle. Le résultat va dans un nouveau fichier : l'original reste intact.
      </p>
      <ExemplePython nom="nettoyer_ventes" />
      <p>
        Retirer une ligne est un choix, pas une évidence. Notez-le à côté du résultat, pour que d'autres puissent le
        discuter.
      </p>

      <h2>4. Répondre à la question</h2>
      <p>
        <code>groupby</code> réunit les lignes d'une même ville. Le tableau croisé ajoute les mois en colonnes.
      </p>
      <ExemplePython nom="resumer_ventes" />

      <h2>Les pièges courants</h2>
      <ul>
        <li>
          Filtrer sur deux conditions avec <code>et</code> : sur des colonnes, employez <code>&</code> et des
          parenthèses, <code>{"ventes[(a > 1) & (b < 5)]"}</code>.
        </li>
        <li>
          Oublier que la plupart des méthodes donnent un nouveau tableau : écrivez{" "}
          <code>ventes = ventes.dropna()</code>.
        </li>
        <li>
          Un fichier CSV français sépare les colonnes par un point-virgule, et souvent les décimales par une virgule :
          donnez <code>sep=";"</code> et <code>decimal=","</code>.
        </li>
        <li>
          Parcourir le tableau ligne par ligne : c'est lent, et une opération sur la colonne existe presque toujours.
        </li>
      </ul>
      <p>
        Pour montrer le résultat, continuez avec <Link href="/docs/guides/graphiques">Tracer un graphique</Link>.
      </p>
    </>
  );
}
