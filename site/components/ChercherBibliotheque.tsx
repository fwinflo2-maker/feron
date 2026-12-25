"use client";

import { useRef, useState, type ReactNode } from "react";
import { enMots } from "@/lib/ancres";

/**
 * Cherche dans une liste déjà écrite par le serveur : les éléments
 * `data-cherche` qui ne répondent pas sont cachés, puis les domaines vides.
 * Sans JavaScript, toute la liste reste visible.
 */
export function ChercherBibliotheque({ nombre, children }: { nombre: number; children: ReactNode }) {
  const liste = useRef<HTMLDivElement>(null);
  const [demande, setDemande] = useState("");
  const [trouvees, setTrouvees] = useState(nombre);

  function chercher(texte: string) {
    setDemande(texte);
    // Le début d'un mot suffit, au singulier comme au pluriel.
    const mots = enMots(texte).split(" ").filter(Boolean).map((m) => ` ${m.length > 3 ? m.replace(/s$/, "") : m}`);
    let n = 0;
    for (const domaine of liste.current?.querySelectorAll<HTMLElement>("[data-domaine]") ?? []) {
      let ici = 0;
      for (const b of domaine.querySelectorAll<HTMLElement>("[data-cherche]")) {
        b.hidden = !mots.every((m) => b.dataset.cherche!.includes(m));
        if (!b.hidden) ici++;
      }
      domaine.hidden = ici === 0;
      n += ici;
    }
    setTrouvees(n);
  }

  return (
    <>
      <div className="biblio-champ" role="search">
        <label htmlFor="biblio-demande">Chercher par nom ou par usage</label>
        <input
          id="biblio-demande"
          type="search"
          autoComplete="off"
          spellCheck={false}
          placeholder="image, excel, pandas"
          value={demande}
          onChange={(e) => chercher(e.target.value)}
        />
        <p aria-live="polite">
          {trouvees === 0
            ? "Aucune bibliothèque de la liste ne répond. Essayez un autre mot."
            : `${trouvees} bibliothèque${trouvees > 1 ? "s" : ""}`}
        </p>
      </div>
      <div ref={liste}>{children}</div>
    </>
  );
}
