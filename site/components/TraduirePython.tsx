"use client";

import { useId, useRef, useState } from "react";
import { traduire, type Traduit } from "@/lib/feron";
import { colorer } from "./Code";
import { Console } from "./Console";

const DEPART = `from dataclasses import dataclass

@dataclass
class Article:
    nom: str
    prix: float
    quantité: int = 1

panier = [Article("Cahier", 2.5, 4), Article("Stylo", 1.2)]

for a in sorted(panier, key=lambda a: a.prix):
    print(f"{a.nom:<10}{a.prix * a.quantité:>8.2f}")

print("Total :", sum(a.prix * a.quantité for a in panier))`;

/** Du Python collé, traduit en Feron dans la page, puis prêt à s'exécuter. */
export function TraduirePython() {
  const [python, setPython] = useState(DEPART);
  const [recu, setRecu] = useState<Traduit & { numero: number }>();
  const [etat, setEtat] = useState<"" | "encours" | "panne">("");
  const fond = useRef<HTMLPreElement>(null);
  const id = useId();

  async function lancer() {
    setEtat("encours");
    try {
      const traduit = await traduire(python);
      setRecu((avant) => ({ ...traduit, numero: (avant?.numero ?? 0) + 1 }));
      setEtat("");
    } catch {
      setEtat("panne");
    }
  }

  const aReprendre = recu?.remarques.filter((r) => r.bloquante) ?? [];
  const aVerifier = recu?.remarques.filter((r) => !r.bloquante) ?? [];

  return (
    <div className="traduire-python">
      <div className="console">
        <div className="editeur sans-marge">
          <pre ref={fond} aria-hidden="true">
            {colorer(python, "python")}
            {"\n"}
          </pre>
          <label className="invisible" htmlFor={id}>
            Programme Python à traduire
          </label>
          <textarea
            id={id}
            value={python}
            rows={16}
            maxLength={60000}
            spellCheck={false}
            autoCapitalize="off"
            autoCorrect="off"
            onChange={(e) => setPython(e.target.value)}
            onScroll={(e) => {
              if (!fond.current) return;
              fond.current.scrollTop = e.currentTarget.scrollTop;
              fond.current.scrollLeft = e.currentTarget.scrollLeft;
            }}
          />
        </div>
        <div className="console-barre">
          <span className="console-note">Votre programme ne quitte pas cette page.</span>
          <div className="console-actions">
            <button type="button" className="executer" disabled={etat === "encours"} onClick={() => void lancer()}>
              Traduire en Feron
            </button>
          </div>
        </div>
      </div>
      <div aria-live="polite">
        {etat === "panne" && <p>Le traducteur n'a pas pu être chargé. Vérifiez votre connexion, puis réessayez.</p>}
        {recu && (
          <>
            <p>
              {recu.texte === undefined
                ? "Ce programme ne se lit pas comme du Python 3 :"
                : aReprendre.length
                  ? "Traduit, sauf ce qui suit. Ces lignes restent en commentaire, et le programme s'arrête s'il y arrive."
                  : "Tout est traduit."}
            </p>
            <Remarques liste={aReprendre} />
            {aVerifier.length > 0 && <p>À vérifier, car le sens change un peu :</p>}
            <Remarques liste={aVerifier} />
          </>
        )}
      </div>
      {recu?.texte && <Console key={recu.numero} depart={recu.texte.trimEnd()} lignes={16} simple />}
    </div>
  );
}

function Remarques({ liste }: { liste: Traduit["remarques"] }) {
  if (!liste.length) return null;
  return (
    <ul>
      {liste.map((r, i) => (
        <li key={i}>
          Ligne {r.ligne} : {r.message}
        </li>
      ))}
    </ul>
  );
}
