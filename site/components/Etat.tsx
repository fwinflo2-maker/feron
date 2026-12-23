import { ETATS, type Etat as Nom } from "@/lib/technologie";

/** L'état d'un chantier : le mot est toujours écrit, la couleur ne fait que l'appuyer. */
export function Etat({ de }: { de: Nom }) {
  return (
    <span className="etat" data-etat={de}>
      {ETATS[de].nom}
    </span>
  );
}
