"use client";

import Image from "next/image";
import { useState, type CSSProperties } from "react";
import { SITES } from "@/lib/atlas";

// Les sites côte à côte, comme des portes entrouvertes : celle qu'on touche
// s'ouvre en grand. Sur un petit écran, ils défilent à la suite.

export function SitesAtlas() {
  const [ouvert, setOuvert] = useState(0);
  return (
    <ul className="volets">
      {SITES.map((s, i) => (
        <li key={s.id} data-ouvert={i === ouvert || undefined} style={{ "--fond": s.fond, "--i": i } as CSSProperties} onPointerEnter={(e) => e.pointerType === "mouse" && setOuvert(i)}>
          <button type="button" aria-expanded={i === ouvert} onClick={() => setOuvert(i)} onFocus={() => setOuvert(i)}>
            <span className="volet-vue">
              <Image src={s.image} alt={s.alt} width={1800} height={1125} sizes="(max-width: 900px) 86vw, 70vw" />
            </span>
            <span className="volet-nom">
              <strong>{s.nom}</strong>
              <small>{s.genre}</small>
            </span>
          </button>
          <p>{s.texte}</p>
        </li>
      ))}
    </ul>
  );
}
