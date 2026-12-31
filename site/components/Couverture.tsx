import Image from "next/image";
import type { CSSProperties } from "react";
import { cellule } from "@/app/docs/_tableau";
import { COUVERTURE, LANGAGES } from "@/lib/couverture";
import { colorer } from "./Code";

// Ce que Feron couvre, en une scène : la page s'arrête, et chaque chapitre
// dévoile le suivant au fil du défilement. Tout est en CSS ; sans défilement
// animé, ou sur un petit écran, les chapitres se lisent l'un après l'autre.

export function Couverture({ reponses }: { reponses: Record<string, string> }) {
  return (
    <div className="couv" style={{ "--n": COUVERTURE.length } as CSSProperties}>
      <div className="couv-scene">
        <p className="couv-mots" aria-hidden="true">
          {COUVERTURE.map((c) => (
            <span key={c.id}>{c.verbe}</span>
          ))}
        </p>
        {COUVERTURE.map((c, k) => {
          const reponse = c.ici ? reponses[c.id] : c.reponse;
          return (
            <article key={c.id} className="couv-pas" data-id={c.id} style={{ "--k": k } as CSSProperties}>
              <div className="couv-dit">
                <h3>
                  <span>{c.verbe}</span>
                  {c.titre}
                </h3>
                <p>{cellule(c.texte)}</p>
                <pre>
                  <code>{colorer(c.code, c.id === "ecrire" ? "texte" : "feron")}</code>
                </pre>
              </div>
              <figure className="couv-fait">
                {c.image ? (
                  <Image src={c.image.src} alt={c.image.alt} width={c.image.largeur} height={c.image.hauteur} sizes="(max-width: 1000px) 92vw, 58vw" />
                ) : (
                  <pre className="couv-reponse">{reponse}</pre>
                )}
                {c.id === "relier" && (
                  <ul className="couv-langages">
                    {LANGAGES.map((l) => (
                      <li key={l}>{l}</li>
                    ))}
                  </ul>
                )}
                <figcaption>{c.legende}</figcaption>
              </figure>
            </article>
          );
        })}
        <ol className="couv-fil" aria-hidden="true">
          {COUVERTURE.map((c, k) => (
            <li key={c.id} style={{ "--k": k } as CSSProperties}>
              {c.verbe}
            </li>
          ))}
        </ol>
      </div>
    </div>
  );
}
