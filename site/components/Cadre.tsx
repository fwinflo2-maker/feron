"use client";

import Link from "next/link";
import { usePathname } from "next/navigation";
import { useState } from "react";
import { DEPOT, DOCS } from "@/lib/site";
import { Logo } from "./Logo";

const LIENS = [
  { href: "/pourquoi", titre: "Pourquoi Feron" },
  { href: "/visite", titre: "Visite guidée" },
  { href: "/docs", titre: "Documentation" },
  { href: "/exemples", titre: "Exemples" },
  { href: "/atelier", titre: "Atelier" },
  { href: "/console", titre: "Console" },
  { href: DEPOT, titre: "GitHub" },
];

// L'accueil se passe de barre et de menu : quelques liens suffisent, les
// autres pages sont dans le pied de page.
const LIENS_ACCUEIL = [
  { href: "/pourquoi", titre: "Pourquoi" },
  { href: "/#installer", titre: "Installer" },
  { href: "/visite", titre: "Visite" },
  { href: "/docs", titre: "Documentation" },
  { href: "/console", titre: "Console" },
  { href: DEPOT, titre: "GitHub" },
];

function EnTeteAccueil() {
  return (
    <header className="entete-accueil">
      <div className="cadre">
        <Logo clair />
        <nav aria-label="Navigation principale">
          {LIENS_ACCUEIL.map((l) => (
            <Link key={l.href} href={l.href} data-lien={l.titre}>
              {l.titre}
            </Link>
          ))}
        </nav>
      </div>
    </header>
  );
}

function estActif(href: string, chemin: string) {
  if (href === "/docs") return chemin.startsWith("/docs");
  if (href === "/visite") return chemin.startsWith("/visite");
  return chemin === href;
}

export function EnTete() {
  const chemin = usePathname();
  const [ouvert, setOuvert] = useState(false);
  if (chemin === "/") return <EnTeteAccueil />;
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
              aria-current={estActif(l.href, chemin) ? "page" : undefined}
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
  const liste = (
    <ul>
      {[...new Set(DOCS.map((d) => d.groupe))].map((groupe) => (
        <li key={groupe}>
          <strong>{groupe}</strong>
          <ul>
            {DOCS.filter((d) => d.groupe === groupe).map((d) => (
              <li key={d.href}>
                <Link href={d.href} aria-current={chemin === d.href ? "page" : undefined}>
                  {d.titre}
                </Link>
              </li>
            ))}
          </ul>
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
