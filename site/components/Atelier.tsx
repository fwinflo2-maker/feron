"use client";

import { useEffect, useRef, useState, type FormEvent } from "react";
import { executer } from "@/lib/feron";
import { construirePlan, type Plan } from "@/lib/plan";
import { Forge } from "./Forge";

const SUGGESTIONS = [
  "2 + 3 * 4",
  "(2 + 3) * 4",
  "2024 % 4 == 0 et 2024 % 100 != 0",
  "faux et 1 / 0",
  '"Fer" + "on" * 3',
  "-3 ** 2",
  "maximum(7, 2 * 4) - 1",
  "10 / (5 - 5)",
];

export function Atelier({ depart }: { depart: Plan }) {
  const [plan, setPlan] = useState(depart);
  const [texte, setTexte] = useState(depart.source);
  const [panne, setPanne] = useState(false);
  const bloc = useRef<HTMLDivElement>(null);

  async function forger(source: string) {
    const propre = source.trim();
    if (!propre) return;
    setTexte(propre);
    try {
      setPlan(await construirePlan(propre, executer));
      setPanne(false);
      requestAnimationFrame(() => bloc.current?.querySelector(".forge")?.scrollIntoView({ block: "nearest" }));
    } catch {
      setPanne(true);
    }
  }

  useEffect(() => {
    try {
      const recu = window.location.hash.match(/^#code=(.+)$/)?.[1];
      if (recu) void forger(decodeURIComponent(recu).split("\n")[0].slice(0, 120));
    } catch {
      // Lien abîmé : on garde l'expression de départ.
    }
  }, []);

  function envoyer(e: FormEvent) {
    e.preventDefault();
    void forger(texte);
  }

  return (
    <div className="atelier" ref={bloc}>
      <form onSubmit={envoyer}>
        <label htmlFor="expression">Votre expression</label>
        <div className="atelier-saisie">
          <input
            id="expression"
            value={texte}
            onChange={(e) => setTexte(e.target.value)}
            maxLength={120}
            autoComplete="off"
            autoCapitalize="off"
            spellCheck={false}
          />
          <button type="submit" className="executer">
            Forger
          </button>
        </div>
      </form>
      <div className="suggestions" role="group" aria-label="Expressions proposées">
        {SUGGESTIONS.map((s) => (
          <button key={s} type="button" aria-pressed={plan.source === s} onClick={() => void forger(s)}>
            {s}
          </button>
        ))}
      </div>
      {panne ? (
        <p className="console-note">Interpréteur indisponible. Vérifiez votre connexion et réessayez.</p>
      ) : (
        <Forge key={plan.source} plan={plan} mode="lecture" />
      )}
      {plan.rendu && !panne && <pre className="atelier-rendu">{plan.rendu.replace("essai.feron, ", "")}</pre>}
    </div>
  );
}
