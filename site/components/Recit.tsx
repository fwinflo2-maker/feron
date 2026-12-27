"use client";

// Le fil du récit : la liste des chapitres de l'accueil, la révélation des
// blocs à l'arrivée, et l'attirance discrète des boutons principaux. Sans
// script ou avec les animations réduites, tout est affiché d'emblée.

import { useEffect, useState } from "react";

export type Chapitre = { id: string; nom: string };

export function Recit({ chapitres }: { chapitres: Chapitre[] }) {
  const [ici, setIci] = useState(chapitres[0].id);

  useEffect(() => {
    const vus = new Set<string>();
    const lecture = new IntersectionObserver(
      (entrees) => {
        for (const e of entrees) {
          if (e.isIntersecting) vus.add(e.target.id);
          else vus.delete(e.target.id);
        }
        const courant = [...chapitres].reverse().find((c) => vus.has(c.id));
        if (courant) setIci(courant.id);
      },
      { rootMargin: "-45% 0px -45% 0px" },
    );
    for (const c of chapitres) {
      const bloc = document.getElementById(c.id);
      if (bloc) lecture.observe(bloc);
    }
    return () => lecture.disconnect();
  }, [chapitres]);

  useEffect(() => {
    if (window.matchMedia("(prefers-reduced-motion: reduce)").matches) return;
    const racine = document.documentElement;
    const arrivee = new IntersectionObserver(
      (entrees) => {
        for (const e of entrees) {
          if (!e.isIntersecting) continue;
          (e.target as HTMLElement).dataset.vu = "";
          arrivee.unobserve(e.target);
        }
      },
      { rootMargin: "0px 0px -10% 0px" },
    );
    document.querySelectorAll("[data-revele]").forEach((b) => arrivee.observe(b));
    racine.classList.add("recit-anime");

    // Les boutons principaux penchent vers le pointeur, sans quitter leur place.
    const fin = new AbortController();
    if (window.matchMedia("(pointer: fine)").matches) {
      document.querySelectorAll<HTMLElement>("[data-aimant]").forEach((b) => {
        b.addEventListener(
          "pointermove",
          (e) => {
            const r = b.getBoundingClientRect();
            b.style.translate = `${((e.clientX - r.x) / r.width - 0.5) * 8}px ${((e.clientY - r.y) / r.height - 0.5) * 6}px`;
          },
          { signal: fin.signal },
        );
        b.addEventListener("pointerleave", () => (b.style.translate = ""), { signal: fin.signal });
      });
    }
    return () => {
      arrivee.disconnect();
      fin.abort();
      racine.classList.remove("recit-anime");
    };
  }, []);

  return (
    <nav className="recit" aria-label="Chapitres de la page">
      <ol>
        {chapitres.map((c) => (
          <li key={c.id}>
            <a href={`#${c.id}`} aria-current={c.id === ici ? "true" : undefined}>
              <span>{c.nom}</span>
            </a>
          </li>
        ))}
      </ol>
    </nav>
  );
}
