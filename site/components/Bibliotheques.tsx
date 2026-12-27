"use client";

import Image from "next/image";
import { useState } from "react";
import { DOMAINES, type Domaine } from "@/lib/domaines";
import { Code } from "./Code";
import { Commande } from "./Commande";

/** Ce que le programme produit : une image, une page ou du texte. */
function Produit({ d }: { d: Domaine }) {
  if (d.image) {
    return (
      <Image
        src={`/domaines/${d.image}`}
        alt="Diagramme en barres des ventes, du lundi au vendredi. Le vendredi, le plus haut, est en orange."
        width={1050}
        height={660}
        sizes="(max-width: 1000px) 90vw, 560px"
      />
    );
  }
  if (d.adresse) {
    return (
      <div className="produit-page">
        <p className="produit-adresse">{d.adresse}</p>
        <p>{d.reponse}</p>
      </div>
    );
  }
  return <pre tabIndex={0}>{d.reponse}</pre>;
}

// Les cinq domaines autour du noyau ; celui qu'on regarde s'allume.
function Constellation({ choix }: { choix: number }) {
  return (
    <svg className="constellation" viewBox="0 0 1000 200" aria-hidden="true">
      {DOMAINES.map((x, i) => {
        const cx = 90 + i * 205;
        const cy = i % 2 ? 46 : 156;
        return (
          <g key={x.nom} data-vif={i === choix || undefined}>
            <path d={`M500 100 C ${(500 + cx) / 2} 100, ${(500 + cx) / 2} ${cy}, ${cx} ${cy}`} pathLength={1} />
            <circle cx={cx} cy={cy} r="9" />
            <text x={cx} y={cy + (i % 2 ? -18 : 32)}>
              {x.bibliotheque}
            </text>
          </g>
        );
      })}
      <g className="noyau-central">
        <circle cx="500" cy="100" r="44" />
        <text x="500" y="106">
          Feron
        </text>
      </g>
    </svg>
  );
}

export function Bibliotheques() {
  const [choix, setChoix] = useState(0);
  const d = DOMAINES[choix];
  return (
    <div>
      <Constellation choix={choix} />
      <div className="domaines" role="group" aria-label="Domaine">
        {DOMAINES.map((x, i) => (
          <button key={x.nom} type="button" aria-pressed={i === choix} onClick={() => setChoix(i)}>
            {x.nom}
          </button>
        ))}
      </div>
      <div className="domaine" key={choix} aria-live="polite">
        <h3>{d.promesse}</h3>
        <Code titre={`Avec ${d.bibliotheque}`}>{d.code}</Code>
        <div className="produit" data-sorte={d.image ? "image" : d.adresse ? "page" : "texte"}>
          <Produit d={d} />
        </div>
        <p>{d.texte}</p>
        <Commande>{`feron installer ${d.paquets}`}</Commande>
      </div>
    </div>
  );
}
