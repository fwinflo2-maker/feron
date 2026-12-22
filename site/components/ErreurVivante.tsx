"use client";

import { useState, type CSSProperties } from "react";
import { colorer } from "./Code";

export type Cas = {
  nom: string;
  code: string;
  genre: string;
  message: string;
  aide?: string;
  colonne: number;
  corrige: string;
  reponse: string;
};

/** Quatre erreurs réelles : le repère glisse jusqu'à l'endroit fautif. */
export function ErreurVivante({ cas }: { cas: Cas[] }) {
  const [choix, setChoix] = useState(0);
  const [corrige, setCorrige] = useState(false);
  const c = cas[choix];
  return (
    <div className="erreur-vivante" data-corrige={corrige}>
      <div className="exemples" role="group" aria-label="Erreur à examiner">
        {cas.map((e, i) => (
          <button
            key={e.nom}
            type="button"
            aria-pressed={i === choix}
            onClick={() => {
              setChoix(i);
              setCorrige(false);
            }}
          >
            {e.nom}
          </button>
        ))}
      </div>
      <div className="erreur-code">
        <code>{colorer(corrige ? c.corrige : c.code, "feron")}</code>
        <span className="repere" style={{ "--colonne": c.colonne - 1 } as CSSProperties} aria-hidden="true" />
      </div>
      <div className="erreur-texte" aria-live="polite">
        {corrige ? (
          <>
            <strong>Feron répond</strong>
            <p className="reponse">{c.reponse}</p>
          </>
        ) : (
          <>
            <strong>
              {c.genre}, colonne {c.colonne}
            </strong>
            <p>{c.message}</p>
            {c.aide && <p className="aide">Aide{"\u00a0"}: {c.aide}</p>}
          </>
        )}
      </div>
      <button type="button" className="executer" onClick={() => setCorrige(!corrige)}>
        {corrige ? "Revoir l'erreur" : "Corriger et exécuter"}
      </button>
    </div>
  );
}
