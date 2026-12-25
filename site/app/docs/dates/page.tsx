import type { Metadata } from "next";
import Link from "next/link";
import { Code } from "@/components/Code";
import { Essai } from "@/components/Console";

export const metadata: Metadata = {
  title: "Dates et fuseaux horaires",
  description: "Calculer une échéance, un retard ou l'heure d'un autre pays avec le module dates de Feron, sans Python.",
};

export default function Dates() {
  return (
    <>
      <h1>Dates et fuseaux horaires</h1>
      <p className="chapo">Calculer une échéance, compter des jours, passer de l'heure d'un pays à une autre.</p>

      <h2>À quoi ça sert</h2>
      <p>
        Un mois n'a pas toujours trente jours, et une facture du 31 janvier n'a pas d'échéance le 31 février. Le module{" "}
        <code>dates</code> connaît ces règles. Il est compris dans Feron et marche sans Python.
      </p>
      <Essai>{`importer dates

facture = dates.Date(2026, 1, 31)
échéance = facture.plus_mois(1)
paiement = dates.lire("15/03/2026")

afficher("Échéance :", échéance.en_lettres())
retard = paiement - échéance
si retard > 0:
    afficher("Retard :", retard, "jours")`}</Essai>
      <p>
        Une date moins une date donne un nombre de jours. Une date plus un nombre donne une autre date. Les dates se comparent
        et se trient.
      </p>

      <h2>Un échéancier</h2>
      <p>
        Partez toujours de la première date. Ajouter un mois à la précédente ferait perdre le 30 après février.
      </p>
      <Essai>{`importer dates

départ = dates.Date(2026, 11, 30)
pour n dans intervalle(4):
    échéance = départ.plus_mois(n)
    afficher(échéance.en_chiffres(), échéance.jour_semaine)`}</Essai>

      <h2>L'heure de plusieurs pays</h2>
      <p className="note">
        Les fuseaux sont là depuis la 0.6.0. Leurs règles viennent du système de l'ordinateur : la console du navigateur
        ne les a pas.
      </p>
      <Code titre="reunion.fe">{`importer dates

réunion = dates.depuis_fuseau(dates.Moment(2026, 12, 24, 15), "Africa/Douala")
afficher("Heure universelle :", réunion)
afficher("À Paris :", dates.vers_fuseau(réunion, "Europe/Paris"))
afficher("À Tokyo :", dates.vers_fuseau(réunion, "Asia/Tokyo"))
afficher("Décalage de Douala :", dates.décalage("Africa/Douala", réunion))`}</Code>
      <Code langue="texte" titre="feron reunion.fe">{`Heure universelle : 2026-12-24 14:00:00
À Paris : 2026-12-24 15:00:00
À Tokyo : 2026-12-24 23:00:00
Décalage de Douala : 01:00:00`}</Code>
      <ul>
        <li>
          <code>depuis_fuseau(local, fuseau)</code> donne l'heure universelle ; <code>vers_fuseau</code> fait le chemin
          inverse.
        </li>
        <li>
          <code>maintenant_dans(fuseau)</code> donne l'heure qu'il est quelque part.
        </li>
        <li>Une heure qui n'existe pas, au passage à l'heure d'été, est refusée.</li>
      </ul>
      <p>
        Pour garder un moment dans un fichier, écrivez l'heure universelle. Convertissez-la seulement pour l'afficher.
      </p>

      <h2>Les erreurs fréquentes</h2>
      <h3>Une date qui n'existe pas</h3>
      <Essai>{`importer dates

dates.Date(2026, 2, 30)`}</Essai>
      <h3>Un texte dans un autre ordre</h3>
      <p>
        <code>lire</code> accepte <code>"22/12/2026"</code> et <code>"2026-12-22"</code>. Avec des barres, le jour vient en
        premier : <code>"2026/12/22"</code> est refusé.
      </p>

      <h2>Pour aller plus loin</h2>
      <p>
        Toutes les fonctions sont dans <Link href="/docs/bibliotheque">Modules fournis</Link>. Pour lire des dates dans un
        fichier, voir <Link href="/docs/fichiers">Lire et écrire des fichiers</Link>.
      </p>
    </>
  );
}
