import type { Metadata } from "next";
import Link from "next/link";
import { Atelier } from "@/components/Atelier";
import { executerIci } from "@/lib/feron-construction";
import { construirePlan } from "@/lib/plan";

export const metadata: Metadata = {
  title: "Atelier",
  description: "Écrivez une expression et regardez Feron la découper, l'organiser en arbre et la calculer.",
};

export default async function PageAtelier() {
  const depart = await construirePlan("2 + 3 * 4", executerIci);
  return (
    <div className="page atelier-page">
      <div className="cadre">
        <h1>L'atelier</h1>
        <p>
          Écrivez une expression et regardez l'interpréteur travailler. Les jetons, l'arbre et chaque valeur viennent
          du vrai Feron, pas d'un film préparé. Pour comprendre les étapes, lisez la page{" "}
          <Link href="/docs/architecture">Architecture</Link>.
        </p>
        <Atelier depart={depart} />
      </div>
    </div>
  );
}
