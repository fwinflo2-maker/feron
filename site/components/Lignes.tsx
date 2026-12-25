import type { ReactNode } from "react";
import { colorer } from "./Code";

/** Un programme, ligne par ligne : chacune peut s'éclairer ou porter une valeur. */
export function Lignes({
  code,
  vives = [],
  ternes = [],
  notes,
  survol,
  titre,
}: {
  code: string;
  vives?: number[];
  ternes?: number[];
  /** Ce qui s'écrit au bout d'une ligne, par numéro. */
  notes?: Record<number, ReactNode>;
  survol?: (ligne: number | null) => void;
  titre: string;
}) {
  return (
    <pre className="lignes" tabIndex={0} role="group" aria-label={titre}>
      <code>
        {code.split("\n").map((ligne, i) => (
          <span
            key={i}
            className="rang"
            data-vive={vives.includes(i + 1) || undefined}
            data-terne={ternes.includes(i + 1) || undefined}
            onPointerEnter={survol && (() => survol(i + 1))}
            onPointerLeave={survol && (() => survol(null))}
          >
            <i aria-hidden="true">{i + 1}</i>
            <span>{colorer(ligne, "feron")}</span>
            {notes?.[i + 1] !== undefined && <b className="valeur-ligne">{notes[i + 1]}</b>}
            {"\n"}
          </span>
        ))}
      </code>
    </pre>
  );
}

/** Un réglage : un nom du programme, sa valeur, et un curseur. */
export function Reglage({
  nom,
  valeur,
  min,
  max,
  pas = 1,
  changer,
}: {
  nom: string;
  valeur: number;
  min: number;
  max: number;
  pas?: number;
  changer: (v: number) => void;
}) {
  return (
    <label className="reglage">
      <span>
        <code>{nom}</code> <output>{valeur}</output>
      </span>
      <input type="range" min={min} max={max} step={pas} value={valeur} onChange={(e) => changer(Number(e.target.value))} />
    </label>
  );
}
