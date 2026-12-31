"use client";

import Link from "next/link";
import { usePathname } from "next/navigation";
import { useState } from "react";
import { DEPOT, DOCS } from "@/lib/site";
import { Logo } from "./Logo";
import { MenuForge } from "./MenuForge";

const LIENS = [
  { href: "/decouvrir", titre: "Découvrir", univers: /^\/(decouvrir|pourquoi|visite|exemples)/ },
  { href: "/atlas", titre: "Atlas", univers: /^\/atlas/ },
  { href: "/technologie", titre: "Technologie", univers: /^\/(technologie|atelier)/ },
  { href: "/construire", titre: "Construire", univers: /^\/construire/ },
  { href: "/docs", titre: "Documentation", univers: /^\/docs/ },
  { href: "/console", titre: "Console", univers: /^\/console/ },
  { href: "/telecharger", titre: "Télécharger", univers: /^\/telecharger/ },
  { href: DEPOT, titre: "GitHub" },
];

export function EnTete() {
  const chemin = usePathname();
  const [ouvert, setOuvert] = useState(false);
  if (chemin === "/") return <MenuForge />;
  return (
    <header className="entete" onKeyDown={(e) => e.key === "Escape" && setOuvert(false)}>
      <div className="cadre entete-in">
        <Link href="/" aria-label="Feron, accueil" onClick={() => setOuvert(false)}>
          <Logo />
        </Link>
        <button
          type="button"
          className="menu-bouton"
          aria-expanded={ouvert}
          aria-controls="menu"
          onClick={() => setOuvert(!ouvert)}
        >
          {ouvert ? "Fermer" : "Menu"}
        </button>
        <nav id="menu" className={ouvert ? "menu ouvert" : "menu"} aria-label="Navigation principale">
          {LIENS.map((l) => (
            <Link
              key={l.href}
              href={l.href}
              // « page » pour la page elle-même, « true » pour celles du même univers.
              aria-current={l.href === chemin ? "page" : l.univers?.test(chemin) || undefined}
              onClick={() => setOuvert(false)}
            >
              {l.titre}
            </Link>
          ))}
        </nav>
      </div>
    </header>
  );
}

export function SommaireDocs() {
  const chemin = usePathname();
  // Seule la rubrique de la page lue est dépliée ; « Démarrer » sinon.
  const ici = DOCS.find((d) => d.href === chemin)?.groupe ?? DOCS[0].groupe;
  const liste = (
    <ul key={chemin}>
      {[...new Set(DOCS.map((d) => d.groupe))].map((groupe) => (
        <li key={groupe}>
          <details open={groupe === ici}>
            <summary>{groupe}</summary>
            <ul>
              {DOCS.filter((d) => d.groupe === groupe).map((d) => (
                <li key={d.href}>
                  <Link href={d.href} aria-current={chemin === d.href ? "page" : undefined}>
                    {d.titre}
                  </Link>
                </li>
              ))}
            </ul>
          </details>
        </li>
      ))}
    </ul>
  );
  return (
    <>
      <nav className="sommaire" aria-label="Documentation">
        {liste}
      </nav>
      <details className="sommaire-mobile" key={chemin}>
        <summary>{DOCS.find((d) => d.href === chemin)?.titre ?? "Sommaire"}</summary>
        <nav aria-label="Documentation">{liste}</nav>
      </details>
    </>
  );
}

export function SuiteDocs() {
  const chemin = usePathname();
  const i = DOCS.findIndex((d) => d.href === chemin);
  const avant = DOCS[i - 1];
  const apres = i >= 0 ? DOCS[i + 1] : undefined;
  return (
    <nav className="suite" aria-label="Pages voisines">
      {avant && (
        <Link href={avant.href}>
          <small>Page précédente</small>
          {avant.titre}
        </Link>
      )}
      {apres && (
        <Link href={apres.href} className="apres">
          <small>Page suivante</small>
          {apres.titre}
        </Link>
      )}
    </nav>
  );
}
