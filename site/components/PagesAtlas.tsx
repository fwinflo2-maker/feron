"use client";

import Image from "next/image";
import { useRef, useState, type CSSProperties } from "react";
import type { SITES } from "@/lib/atlas";

// Des sites entiers, photographiés de haut en bas. La souris fait défiler la
// page dans son cadre ; un clic l'ouvre en grand, pour la lire.

export function PagesAtlas({ sites }: { sites: typeof SITES }) {
  const boite = useRef<HTMLDialogElement>(null);
  const [lu, setLu] = useState<(typeof SITES)[number]>();

  return (
    <>
      <ul className="pages-sites">
        {sites.map((s) => (
          <li key={s.id} style={{ "--fond": s.fond } as CSSProperties}>
            <button
              type="button"
              aria-haspopup="dialog"
              aria-label={`Page entière : ${s.nom}`}
              onClick={() => {
                setLu(s);
                boite.current?.showModal();
              }}
            >
              <Image src={s.page} alt="" sizes="(max-width: 700px) 92vw, (max-width: 1100px) 46vw, 32vw" />
              <span>Page entière</span>
            </button>
            <div>
              <h3>{s.nom}</h3>
              <small>{s.genre}</small>
              <a href={s.source}>
                Son code<span className="invisible"> : {s.nom}</span>
              </a>
            </div>
            <p>{s.texte}</p>
          </li>
        ))}
      </ul>

      {/* Un clic à côté de la page la referme, comme la touche Échap. */}
      <dialog ref={boite} className="page-lue" aria-label={lu && `${lu.nom}, page entière`} onClick={(e) => e.target === e.currentTarget && e.currentTarget.close()}>
        {lu && (
          <>
            <div>
              <strong>{lu.nom}</strong>
              <a href={lu.source}>Son code</a>
              <button type="button" onClick={() => boite.current?.close()}>
                Fermer
              </button>
            </div>
            {/* Une autre image par site : l'ancienne ne reste pas à l'écran. */}
            <section key={lu.id} tabIndex={0} aria-label="La page, à faire défiler">
              <Image src={lu.page} alt={lu.alt} sizes="(max-width: 1200px) 96vw, 1152px" style={{ background: lu.fond }} />
            </section>
          </>
        )}
      </dialog>
    </>
  );
}
