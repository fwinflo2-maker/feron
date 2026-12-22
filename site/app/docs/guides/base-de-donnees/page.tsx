import type { Metadata } from "next";
import Link from "next/link";
import { Code } from "@/components/Code";
import { ExemplePython } from "../../_python";

export const metadata: Metadata = {
  title: "Interroger une base de données",
  description: "Créer, remplir et interroger une base SQLite avec Feron, sans se faire piéger par les requêtes.",
};

export default function GuideBase() {
  return (
    <>
      <h1>Interroger une base de données</h1>
      <p className="chapo">
        Garder des données reliées entre elles et leur poser des questions en SQL, avec SQLite.
      </p>
      <p>
        SQLite range toute la base dans un seul fichier et ne demande pas de serveur. Le module <code>sqlite3</code> est
        livré avec Python. Il convient à un outil personnel, à une petite boutique ou à un site modeste. Quand de
        nombreuses personnes écrivent en même temps, un serveur comme PostgreSQL est plus adapté.
      </p>

      <h2>1. Créer et remplir</h2>
      <p>
        Les produits sont dans une table, les ventes dans une autre. Une vente désigne son produit par un numéro : le nom
        et le prix ne sont écrits qu'une fois.
      </p>
      <ExemplePython nom="creer_base" />
      <p>
        Le bloc <code>avec base</code> enregistre tout à la fin, ou annule tout si une erreur survient. Il ne ferme pas la
        base : c'est le rôle de <code>close</code>.
      </p>

      <h2>2. Poser une question</h2>
      <p>
        <code>JOIN</code> relie les deux tables, <code>GROUP BY</code> réunit les ventes d'un même produit. Avec{" "}
        <code>sqlite3.Row</code>, on lit les colonnes par leur nom.
      </p>
      <ExemplePython nom="interroger_base" />

      <h2>3. Tout ou rien</h2>
      <p>
        Le second ajout est refusé, car le nom doit être unique. Le premier est annulé avec lui : la base ne reste pas à
        moitié modifiée.
      </p>
      <ExemplePython nom="annuler_transaction" />

      <h2>La règle à ne jamais oublier</h2>
      <p>
        N'écrivez pas une valeur reçue de quelqu'un dans le texte de la requête, même avec un texte formaté. Cette
        personne pourrait y glisser sa propre commande SQL. Mettez un point d'interrogation, et donnez la valeur à part :
      </p>
      <Code>{`# Dangereux
base.execute(f"SELECT * FROM clients WHERE nom = '{nom}'")

# Correct
base.execute("SELECT * FROM clients WHERE nom = ?", (nom,))`}</Code>

      <h2>Les pièges courants</h2>
      <ul>
        <li>
          Écrire <code>(nom)</code> au lieu de <code>(nom,)</code> : sans la virgule, ce n'est pas un tuple.
        </li>
        <li>
          Oublier d'enregistrer : sans bloc <code>avec base</code> ni <code>base.commit()</code>, les ajouts sont perdus.
        </li>
        <li>
          Lire toutes les lignes avec <code>fetchall()</code> quand une boucle suffit.
        </li>
        <li>Faire en Feron un total que la base calcule elle-même.</li>
      </ul>
      <p>
        Pour montrer ces données sur une page, voir <Link href="/docs/guides/site-web">Créer un site web</Link>.
      </p>
    </>
  );
}
