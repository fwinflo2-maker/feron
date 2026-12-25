import type { Metadata } from "next";
import Link from "next/link";
import { Code } from "@/components/Code";

export const metadata: Metadata = {
  title: "Dates et fuseaux horaires",
  description: "Passer de l'heure universelle à l'heure d'un pays avec le module dates de Feron, sans Python.",
};

export default function Dates() {
  return (
    <>
      <h1>Dates et fuseaux horaires</h1>
      <p className="chapo">Passer de l'heure d'un pays à une autre, sans Python.</p>
      <p className="note">
        Les fuseaux sont là depuis la 0.6.0. Leurs règles viennent du système de l'ordinateur : la console du navigateur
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

      <h2>Les fonctions</h2>
      <ul>
        <li>
          <code>depuis_fuseau(local, fuseau)</code> donne l'heure universelle ; <code>vers_fuseau</code> fait le chemin
          inverse.
        </li>
        <li>
          <code>maintenant_dans(fuseau)</code> donne l'heure qu'il est quelque part.
        </li>
        <li>Une heure qui n'existe pas, au passage à l'heure d'été, est refusée.</li>
      </ul>
      <p>
        Les dates simples sont décrites dans <Link href="/docs/bibliotheque">Modules fournis</Link>.
      </p>
    </>
  );
}
