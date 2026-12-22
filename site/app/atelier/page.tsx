import type { Metadata } from "next";
import Link from "next/link";
import { Atelier } from "@/components/Atelier";
import { executerIci } from "@/lib/feron-construction";
import { construirePlan } from "@/lib/plan";

export const metadata: Metadata = {
  title: "Atelier",
  description: "Écrivez un calcul et regardez Feron le découper, l'organiser en arbre et le résoudre.",
};

export default async function PageAtelier() {
  const depart = await construirePlan("2 + 3 * 4", executerIci);
  return (
    <div className="page atelier-page">
      <div className="cadre">
        <h1>L'atelier</h1>
        <p>
          Écrivez un calcul et suivez chaque étape, du texte au résultat. Les jetons, l'arbre et les valeurs viennent de
          l'interpréteur lui-même. Pour comprendre les étapes, lisez la page{" "}
          <Link href="/docs/architecture">Architecture</Link>.
        </p>
        <Atelier depart={depart} />
      </div>
    </div>
  );
}
