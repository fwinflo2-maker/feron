"use client";

import { useState } from "react";
import { remise, type Client } from "@/lib/capacites";
import { lireTrace } from "@/lib/trace";
import { Lignes, Reglage } from "./Lignes";
import { useFeron } from "./scene";

// La règle du service, et le programme. La branche éclairée est celle que
// Feron a suivie : il la donne lui-même, en réponse à « pourquoi ».

const REGLES = [
  { texte: "Une école qui commande pour 200 € ou plus reçoit 15 % de remise.", lignes: [2, 3] },
  { texte: "Pour les autres commandes, à partir de 500 €, la remise est de 10 %.", lignes: [4, 5] },
  { texte: "En dessous, il n'y a pas de remise.", lignes: [6, 7] },
];

export function Lecture({ depart }: { depart: string }) {
  const [client, setClient] = useState<Client>("école");
  const [montant, setMontant] = useState(240);
  const [survol, setSurvol] = useState<number | null>(null);
  const { reponse, demander, panne } = useFeron(depart);
  const trace = lireTrace(reponse)!;
  const suivie = REGLES.findIndex((r) => r.lignes.includes(trace.causes[0].ligne));
  const vue = survol ?? suivie;

  function regler(c: Client, m: number) {
    setClient(c);
    setMontant(m);
    demander(remise(c, m));
  }

  return (
    <div className="face-a-face">
      <div className="lecture-regle">
        <h3>La règle du service commercial</h3>
        <ol>
          {REGLES.map((r, i) => (
            <li key={r.texte} data-vive={i === vue || undefined} onPointerEnter={() => setSurvol(i)} onPointerLeave={() => setSurvol(null)}>
              {r.texte}
            </li>
          ))}
        </ol>
      </div>
      <div className="lecture-programme">
        <Lignes
          titre="La même règle, en Feron"
          code={remise(client, montant)}
          vives={REGLES[vue]?.lignes}
          survol={(l) => {
            const i = REGLES.findIndex((r) => l !== null && r.lignes.includes(l));
            setSurvol(i < 0 ? null : i);
          }}
        />
      </div>
      <div className="lecture-essai">
        <div className="choix-deux" role="group" aria-label="Client">
          {(["école", "particulier"] as const).map((c) => (
            <button key={c} type="button" aria-pressed={c === client} onClick={() => regler(c, montant)}>
              {c}
            </button>
          ))}
        </div>
        <Reglage nom="montant" valeur={montant} min={0} max={800} pas={10} changer={(m) => regler(client, m)} />
        <p aria-live="polite">
          {panne ? (
            "L'interpréteur ne répond pas."
          ) : (
            <>
              Remise accordée : <strong>{trace.valeur} €</strong>
            </>
          )}
        </p>
      </div>
    </div>
  );
}
