"use client";

// Une scène d'Atlas, en vrai : le moteur 3D d'Atlas (public/atlas/scene.js)
// dessine ici ce que le site d'exemple a décrit en Feron. Rien ne se charge
// avant qu'on s'en approche ; l'image tient la place en attendant.

import Image from "next/image";
import { useEffect, useRef, useState, type CSSProperties, type ReactNode } from "react";

type Etat = { nom: string; fond: string; encre: string; dit: string; scene: unknown };

export function Scene3D({
  id,
  image,
  alt,
  depart = 0,
  choix,
  children,
}: {
  id: string;
  image?: string;
  alt: string;
  depart?: number;
  /** Les boutons, par groupe ; l'état montré est la somme de leurs valeurs. */
  choix: { nom: string; options: [nom: string, valeur: number][] }[];
  children?: ReactNode;
}) {
  const place = useRef<HTMLDivElement>(null);
  const [etats, setEtats] = useState<Etat[]>();
  const [pris, setPris] = useState(() => {
    let reste = depart;
    return choix
      .toReversed()
      .map((c) => {
        const v = Math.max(...c.options.map((o) => o[1]).filter((v) => v <= reste));
        reste -= v;
        return v;
      })
      .toReversed();
  });
  const etat = etats?.[pris.reduce((a, b) => a + b, 0)];

  useEffect(() => {
    const regard = new IntersectionObserver(
      ([e]) => {
        if (!e.isIntersecting) return;
        regard.disconnect();
        if (!customElements.get("atlas-scene") && !document.querySelector('script[src="/atlas/scene.js"]')) {
          const s = document.createElement("script");
          s.src = "/atlas/scene.js";
          document.head.append(s);
        }
        fetch(`/atlas/scenes/${id}.json`)
          .then((r) => (r.ok ? r.json() : Promise.reject(r.status)))
          .then(setEtats)
          // L'image reste : la page se lit aussi sans la scène.
          .catch(() => {});
      },
      { rootMargin: "60% 0px" },
    );
    regard.observe(place.current!);
    return () => regard.disconnect();
  }, [id]);

  useEffect(() => {
    if (!etat) return;
    const bloc = place.current!;
    let scene = bloc.querySelector("atlas-scene");
    if (!scene) {
      scene = document.createElement("atlas-scene");
      scene.setAttribute("role", "group");
    }
    scene.setAttribute("aria-label", etat.dit);
    scene.setAttribute("data-scene", JSON.stringify(etat.scene));
    if (!scene.isConnected) bloc.append(scene);
  }, [etat]);

  return (
    <div className="relief" data-id={id} data-vif={etat ? "" : undefined} style={etat && ({ "--fond": etat.fond, "--encre": etat.encre } as CSSProperties)}>
      {image && <Image className="relief-attente" src={image} alt={alt} width={1800} height={1125} sizes="100vw" />}
      <div className="relief-scene" ref={place} />
      {children && <div className="relief-dit">{children}</div>}
      {etats && (
        <div className="relief-choix">
          {choix.map((c, g) => (
            <div key={c.nom} role="group" aria-label={c.nom}>
              {c.options.map(([nom, valeur]) => (
                <button key={nom} type="button" aria-pressed={pris[g] === valeur} onClick={() => setPris(pris.with(g, valeur))}>
                  {nom}
                </button>
              ))}
            </div>
          ))}
        </div>
      )}
    </div>
  );
}
