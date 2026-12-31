import type { Metadata } from "next";
import Link from "next/link";
import { Code } from "@/components/Code";

export const metadata: Metadata = {
  title: "La version 0.15 en détail",
  description: "Feron 0.15 : des résultats justifiés, des formules qui ne refont que le nécessaire, et des opérations protégées jusque dans la base de données.",
};

export default function Version015() {
  return (
    <>
      <h1>La version 0.15 en détail</h1>
      <p className="chapo">
        <code>pourquoi</code>, <code>toujours</code> et <code>tout ou rien</code> passent du calcul au métier.
      </p>
      <p>
        Elle se trouve à la page <Link href="/telecharger">Télécharger</Link>. Les programmes de la 0.14.0 marchent tels quels.
      </p>

      <h2>Un résultat dit pourquoi, et pour qui</h2>
      <Code langue="feron">{`prime = 50000 parce que {"motif": "prime de rendement", "règle": "accord, article 12"}
net = base + prime - avance
pourquoi net en clair`}</Code>
      <p>
        La réponse donne la composition du montant, les justifications écrites, puis ce que personne n'a justifié. <code>en données</code>{" "}
        la donne à un autre programme, et une valeur <code>secret</code> est masquée partout.
      </p>

      <h2>Une formule ne refait que le nécessaire</h2>
      <p>
        <code>toujours</code> garde son résultat tant que rien de ce qu'il lit n'a changé. Une formule qui dépend d'elle-même s'arrête en
        montrant le cycle.
      </p>

      <h2>Une opération protégée jusque dans la base</h2>
      <Code langue="feron">{`tout ou rien:
    b.exécuter("update comptes set solde = solde - ? where nom = ?", [100, "Awa"])
    boîte.prévoir("paiement", {"montant": 100}, clé="facture-12")
    exige solde_de("Awa") >= 0, "solde insuffisant"`}</Code>
      <ul>
        <li>SQLite, PostgreSQL, MariaDB et MySQL valident ou annulent avec le bloc.</li>
        <li>Un paiement, un SMS ou un e-mail attend la validation, et ne part pas deux fois en silence.</li>
        <li>Une coupure pendant la validation est signalée : Feron ne prétend pas savoir ce que la base a gardé.</li>
        <li>Écrire un élément dans une grande collection ne la copie plus.</li>
      </ul>
      <p>
        <Link href="/docs/pourquoi">Tout sur ces trois instructions</Link>, avec leurs garanties, leurs limites et leurs mesures. Ce qui
        s'ajoute est expérimental.
      </p>
      <p>
        La version précédente : <Link href="/docs/version-0-14">la 0.14 en détail</Link>.
      </p>
    </>
  );
}
