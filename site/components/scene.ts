"use client";

import { useEffect, useRef, useState } from "react";
import { executer } from "@/lib/feron";

export const calme = () => window.matchMedia("(prefers-reduced-motion: reduce)").matches;

/**
 * Une scène avance pas à pas. Elle est livrée finie, donc lisible sans script ;
 * elle se rejoue une fois quand on la voit, sauf si les animations sont réduites.
 */
export function useScene<T extends HTMLElement>(dernier: number, duree: number | ((pas: number) => number), seul = true) {
  const bloc = useRef<T>(null);
  const [pas, setPas] = useState(dernier);
  const [joue, setJoue] = useState(false);

  useEffect(() => {
    if (!joue) return;
    if (pas >= dernier) return setJoue(false);
    const attente = setTimeout(() => setPas(pas + 1), typeof duree === "number" ? duree : duree(pas));
    return () => clearTimeout(attente);
  }, [joue, pas, dernier, duree]);

  useEffect(() => {
    if (calme() || !seul) return;
    const regard = new IntersectionObserver(
      ([e]) => {
        if (!e.isIntersecting) return;
        regard.disconnect();
        setPas(0);
        setJoue(true);
      },
      { threshold: 0.45 },
    );
    regard.observe(bloc.current!);
    return () => regard.disconnect();
  }, [seul]);

  return {
    bloc,
    pas,
    joue,
    aller(n: number) {
      setJoue(false);
      setPas(Math.max(0, Math.min(dernier, n)));
    },
    rejouer() {
      if (calme()) return setPas(dernier);
      setPas(0);
      setJoue(true);
    },
    pause: () => setJoue(false),
  };
}

/** Relance le vrai interpréteur à chaque réglage ; seule la dernière demande compte. */
export function useFeron(depart: string) {
  const [reponse, setReponse] = useState(depart);
  const [panne, setPanne] = useState(false);
  const numero = useRef(0);
  const attente = useRef<ReturnType<typeof setTimeout>>(undefined);
  useEffect(() => () => clearTimeout(attente.current), []);
  function demander(programme: string) {
    const n = ++numero.current;
    clearTimeout(attente.current);
    attente.current = setTimeout(async () => {
      try {
        const r = await executer(programme);
        if (n !== numero.current) return;
        setPanne(!!r.erreur);
        if (!r.erreur) setReponse(r.sortie.trimEnd());
      } catch {
        if (n === numero.current) setPanne(true);
      }
    }, 40);
  }
  return { reponse, demander, panne };
}
