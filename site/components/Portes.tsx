"use client";

import { GENERATIONS, STATUTS } from "@/lib/generations";

// Cinq portes, une par génération, chacune avec son emblème. L'état, l'objectif
// et les critères viennent de la feuille de route ; la porte ouvre son détail.

const EMBLEMES: Record<string, React.ReactNode> = {
  // Des assises posées l'une sur l'autre.
  consolidation: <><path d="M14 70h52v12H14zM20 52h40v12H20zM28 34h24v12H28z" /><path d="M40 12v14" /></>,
  // Des nœuds qui se détachent et tiennent seuls.
  autonomie: <><circle cx="40" cy="44" r="14" /><circle cx="13" cy="72" r="6" /><circle cx="70" cy="70" r="6" /><circle cx="62" cy="16" r="6" /><path d="M19 67l12-13M64 66 52 54M57 21l-8 11" /></>,
  // Une branche qui s'ouvre.
  innovation: <><path d="M40 82V50M40 50C40 30 18 34 18 14M40 50c0-20 22-16 22-36M40 58c14 0 22-6 22-18" /><circle cx="18" cy="14" r="5" /><circle cx="62" cy="14" r="5" /><circle cx="62" cy="40" r="5" /></>,
  // Une constellation de paquets.
  ecosysteme: <><path d="M40 40 18 22M40 40l26-14M40 40 20 66M40 40l26 24M18 22l48 4M20 66l46-2" /><circle cx="40" cy="40" r="9" /><circle cx="18" cy="22" r="5" /><circle cx="66" cy="26" r="5" /><circle cx="20" cy="66" r="5" /><circle cx="66" cy="64" r="5" /></>,
  // Des mesures côte à côte.
  competition: <><path d="M10 80h60" /><path d="M16 80V50h10v30M35 80V30h10v50M54 80V16h10v64" /></>,
};

export function Portes() {
  return (
    <ol className="portes">
      {GENERATIONS.map((g, i) => (
        <li key={g.id} data-statut={g.statut} data-id={g.id} data-revele="" style={{ "--i": i } as React.CSSProperties}>
          <a href="#trajectoire" onClick={() => window.dispatchEvent(new CustomEvent("feron:generation", { detail: i }))}>
            <svg viewBox="0 0 80 92" aria-hidden="true">
              {EMBLEMES[g.id] ?? EMBLEMES.consolidation}
            </svg>
            <span className="porte-rang">Génération {i + 1}</span>
            <h3>{g.nom}</h3>
            <span className="statut" data-statut={g.statut}>
              {STATUTS[g.statut].nom}
            </span>
            <p>{g.texte}</p>
            <span className="porte-criteres">
              {((n) => `${n} critère${n > 1 ? "s remplis" : " rempli"}`)(g.criteres.filter((c) => c.etat === "rempli").length)} sur {g.criteres.length}
            </span>
          </a>
        </li>
      ))}
    </ol>
  );
}
