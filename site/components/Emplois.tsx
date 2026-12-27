"use client";

import Link from "next/link";
import { useState, type CSSProperties } from "react";
import { executer } from "@/lib/feron";
import { colorer } from "./Code";
import { Visuel } from "./Visuel";

// Cinq personnes, cinq problèmes. Les essais changent vraiment le programme,
// puis l'interpréteur le relance.

export type Essai = { nom: string; code: string; sortie: string };
export type Emploi = { id: string; qui: string; cas: string; probleme: string; interet: string; essais: Essai[] };

export function Emplois({ emplois }: { emplois: Emploi[] }) {
  const [choix, setChoix] = useState(0);
  const [essai, setEssai] = useState(0);
  const [tour, setTour] = useState(0);
  const [etat, setEtat] = useState<"pret" | "execution">("pret");
  const e = emplois[choix];
  const { code, sortie } = e.essais[essai];
  const [relance, setRelance] = useState<string | null>(null);

  async function lancer(i: number, j: number) {
    setChoix(i);
    setEssai(j);
    setRelance(null);
    setEtat("execution");
    try {
      const [r] = await Promise.all([executer(emplois[i].essais[j].code), new Promise((s) => setTimeout(s, 350))]);
      if (!r.erreur) setRelance(r.sortie.trimEnd());
    } catch {
      // Module indisponible : reste la réponse obtenue pendant la construction.
    }
    setEtat("pret");
    setTour((t) => t + 1);
  }

  return (
    <div className="emplois">
      <div className="emplois-qui" role="group" aria-label="Choisir une situation">
        {emplois.map((x, i) => (
          <button key={x.id} type="button" aria-pressed={i === choix} onClick={() => void lancer(i, 0)}>
            {x.qui}
          </button>
        ))}
      </div>
      <div className="emploi" key={e.id} data-id={e.id}>
        <p className="emploi-probleme">{e.probleme}</p>
        <div className="emploi-etabli" data-etat={etat}>
          <div className="emploi-programme">
            <pre tabIndex={0} role="group" aria-label={`Programme : ${e.cas}`}>
              <code>{colorer(code, "feron")}</code>
            </pre>
          </div>
          <div className="emploi-reponse">
            <div className="emploi-essais" role="group" aria-label="Changer le programme">
              {e.essais.map((x, j) => (
                <button key={x.nom} type="button" aria-pressed={j === essai} onClick={() => void lancer(choix, j)}>
                  {x.nom}
                </button>
              ))}
            </div>
            <pre key={tour} tabIndex={0} role="group" aria-label="Réponse de Feron" aria-live="polite">
              {(relance ?? sortie).split("\n").map((ligne, i) => (
                <span key={i} style={{ "--rang": i } as CSSProperties}>
                  {ligne}
                  {"\n"}
                </span>
              ))}
            </pre>
          </div>
        </div>
        <div className="emploi-scene">
          <Visuel id={e.id} code={code} sortie={relance ?? sortie} />
        </div>
        <div className="emploi-fin">
          <p>{e.interet}</p>
          <Link href={`/console#code=${encodeURIComponent(code)}`}>Modifier ce programme</Link>
        </div>
      </div>
    </div>
  );
}
