"use client";

import Link from "next/link";
import { useState } from "react";

// Cinq métiers, cinq programmes. Le panneau ouvert montre le résultat que
// Feron a réellement produit pendant la construction du site.

export type Chantier = { id: string; qui: string; cas: string; texte: string; sortie: string };

const ART: Record<string, React.ReactNode> = {
  eleve: (
    <>
      <path className="axe" d="M10 92H190M40 8V112" />
      <path className="trait" d="M45 10C75 130 105 130 135 10" />
      <circle cx="66" cy="92" r="5" />
      <circle cx="114" cy="92" r="5" />
    </>
  ),
  enseignant: [34, 58, 22, 76, 46, 98, 66].map((h, i) => (
    <rect key={i} className="barre" style={{ "--rang": i } as React.CSSProperties} x={14 + i * 26} y={110 - h} width="16" height={h} rx="4" />
  )),
  debutant: (
    <>
      {[0.38, 0.35, 0.11, 0.16].reduce<React.ReactNode[]>((tout, part, i, parts) => {
        const avant = parts.slice(0, i).reduce((s, p) => s + p, 0);
        tout.push(
          <circle
            key={i}
            className={`part p${i}`}
            cx="100"
            cy="60"
            r="42"
            pathLength="100"
            strokeDasharray={`${part * 100 - 1.5} 100`}
            strokeDashoffset={-avant * 100}
          />,
        );
        return tout;
      }, [])}
    </>
  ),
  developpeur: [164, 92, 44].map((l, i) => (
    <rect key={i} className="barre couchee" style={{ "--rang": i } as React.CSSProperties} x="16" y={20 + i * 30} width={l} height="18" rx="5" />
  )),
  entreprise: (
    <>
      <path className="trait" d="M20 100H62V72H104V44H146V16H184" />
      <circle cx="184" cy="16" r="6" />
    </>
  ),
};

export function Chantiers({ chantiers }: { chantiers: Chantier[] }) {
  const [ouvert, setOuvert] = useState(0);
  return (
    <ul className="chantiers">
      {chantiers.map((c, i) => (
        <li key={c.id} data-ouvert={i === ouvert} onPointerEnter={(e) => e.pointerType === "mouse" && setOuvert(i)}>
          <h3>
            <button type="button" aria-expanded={i === ouvert} aria-controls={`chantier-${c.id}`} onClick={() => setOuvert(i)}>
              <span>{c.qui}</span>
              {c.cas}
            </button>
          </h3>
          <svg viewBox="0 0 200 120" aria-hidden="true">
            {ART[c.id]}
          </svg>
          <div className="chantier-fond" id={`chantier-${c.id}`}>
            <pre tabIndex={0}>{c.sortie}</pre>
            <p>{c.texte}</p>
            <Link href={`/pourquoi#${c.id}`}>Voir le programme</Link>
          </div>
        </li>
      ))}
    </ul>
  );
}
