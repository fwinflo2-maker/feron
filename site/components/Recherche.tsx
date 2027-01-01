"use client";

import { usePathname } from "next/navigation";
import { useEffect } from "react";
import { ancres } from "@/lib/ancres";
import { OuvrirInvite } from "./Invite";

/** Donne une adresse à chaque titre, et va à celui que demande l'adresse de la page. */
export function Ancres() {
  const page = usePathname();
  useEffect(() => {
    const titres = [...document.querySelectorAll<HTMLElement>(".doc h2, .doc h3")];
    const places = ancres(titres.map((t) => t.textContent ?? ""));
    titres.forEach((t, i) => (t.id ||= places[i]));
    const vise = decodeURIComponent(location.hash.slice(1));
    if (vise) document.getElementById(vise)?.scrollIntoView();
  }, [page]);
  return null;
}

/** Dans la documentation, l'invite porte son nom le plus attendu : Rechercher. */
export function Recherche() {
  return (
    <OuvrirInvite className="chercher">
      <Loupe />
      <span>Rechercher</span>
      <kbd aria-hidden="true">Ctrl K</kbd>
    </OuvrirInvite>
  );
}

function Loupe() {
  return (
    <svg width="18" height="18" viewBox="0 0 18 18" fill="none" stroke="currentColor" strokeWidth="2" strokeLinecap="round" aria-hidden="true">
      <circle cx="7.5" cy="7.5" r="5.5" />
      <path d="m12 12 4 4" />
    </svg>
  );
}
