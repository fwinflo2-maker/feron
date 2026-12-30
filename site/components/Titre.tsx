import type { CSSProperties } from "react";

/** Le grand nom et la phrase, montés lettre par lettre puis mot par mot. */
export function Nom() {
  return (
    <p className="hero-nom" aria-hidden="true">
      {[..."FERON"].map((l, i) => (
        <span key={i} style={{ "--i": i } as CSSProperties}>
          <b>{l}</b>
        </span>
      ))}
    </p>
  );
}

export function Mots({ texte, rang = 0 }: { texte: string; rang?: number }) {
  return texte.split(" ").map((mot, i) => (
    <span key={i} className="mot-monte" style={{ "--i": rang + i } as CSSProperties}>
      <span>{mot}</span>{" "}
    </span>
  ));
}
