"use client";

import { useState } from "react";

/** Des commandes de terminal, avec un bouton pour les copier. */
export function Commande({ children }: { children: string }) {
  const [etat, setEtat] = useState("Copier");

  async function copier() {
    try {
      await navigator.clipboard.writeText(children);
      setEtat("Copié");
    } catch {
      setEtat("Copie refusée");
    }
    setTimeout(() => setEtat("Copier"), 2000);
  }

  return (
    <div className="commande">
      <pre>{children}</pre>
      <button type="button" className="discret" onClick={() => void copier()} aria-label={`Copier : ${children}`}>
        {etat}
      </button>
      <span className="invisible" aria-live="polite">
        {etat === "Copier" ? "" : etat}
      </span>
    </div>
  );
}
