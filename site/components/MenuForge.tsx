"use client";

// Le menu de l'accueil est une petite forge : le lien survolé chauffe lettre
// par lettre, la flamme du logo vient se poser dessous et une vraie ligne de
// Feron dit ce qui attend derrière. Sur téléphone, un bouton ouvre le foyer.

import Link from "next/link";
import { useRef, useState, type CSSProperties } from "react";
import { DEPOT } from "@/lib/site";
import { Logo } from "./Logo";
import { Braise, Flamme } from "./Plume";
import "./menu-forge.css";

// Chaque résultat est celui que Feron donne réellement pour la ligne.
const LIENS = [
  { href: "/decouvrir", titre: "Découvrir", code: 'afficher("Je lis, donc je comprends.")', reponse: "Je lis, donc je comprends." },
  { href: "/atlas", titre: "Atlas", code: "feron atlas nouveau mon-site", reponse: "Des pages, et de la 3D", terminal: true },
  { href: "/technologie", titre: "Technologie", code: 'type(3 / 2)', reponse: '"décimal"' },
  { href: "/construire", titre: "Construire", code: '["fer"] + ["feu"]', reponse: '["fer", "feu"]' },
  { href: "/telecharger", titre: "Télécharger", code: "feron nouveau mon-projet", reponse: "Windows, Linux, macOS", terminal: true },
  { href: "/docs", titre: "Documentation", code: 'longueur("documentation")', reponse: "13" },
  { href: "/console", titre: "Console", code: "6 * 7", reponse: "42" },
  { href: DEPOT, titre: "GitHub", code: '"ouvert".majuscules()', reponse: '"OUVERT"' },
];

type Lien = (typeof LIENS)[number];

const invite = (l: Lien) => (l.terminal ? "$ " : ">>> ");

export function MenuForge() {
  const [vu, setVu] = useState<Lien | null>(null);
  const [braise, setBraise] = useState({ x: 0, l: 0 });
  const foyer = useRef<HTMLDialogElement>(null);

  function chauffer(l: Lien, a: HTMLElement) {
    setVu(l);
    setBraise({ x: a.offsetLeft, l: a.offsetWidth });
  }

  return (
    <header className="entete-accueil">
      <div className="cadre">
        <Logo clair />
        <nav
          aria-label="Navigation principale"
          className={vu ? "forge-nav chaude" : "forge-nav"}
          onMouseLeave={() => setVu(null)}
          onBlur={(e) => !e.currentTarget.contains(e.relatedTarget) && setVu(null)}
        >
          {LIENS.map((l) => (
            <Link
              key={l.href}
              href={l.href}
              aria-label={l.titre}
              data-vu={vu === l || undefined}
              onMouseEnter={(e) => chauffer(l, e.currentTarget)}
              onFocus={(e) => chauffer(l, e.currentTarget)}
            >
              {[...l.titre].map((c, i) => (
                <span key={i} aria-hidden="true" style={{ "--i": i } as CSSProperties}>
                  {c}
                </span>
              ))}
            </Link>
          ))}
          <Braise style={{ "--x": `${braise.x}px`, "--l": `${braise.l}px` } as CSSProperties} />
        </nav>
        <p className="echo" aria-hidden="true">
          {vu && (
            <span key={vu.href} style={{ "--n": vu.code.length } as CSSProperties}>
              <code>
                <b>{invite(vu)}</b>
                {vu.code}
              </code>
              <em>{vu.reponse}</em>
            </span>
          )}
        </p>
        <button type="button" className="foyer-bouton" aria-haspopup="dialog" onClick={() => foyer.current?.showModal()}>
          <Flamme />
          Menu
        </button>
      </div>

      <dialog ref={foyer} className="foyer" aria-label="Menu">
        <div className="foyer-tete">
          <Logo clair />
          <button type="button" onClick={() => foyer.current?.close()}>
            Fermer
          </button>
        </div>
        <nav aria-label="Navigation principale">
          {LIENS.map((l, i) => (
            <Link key={l.href} href={l.href} style={{ "--i": i } as CSSProperties} onClick={() => foyer.current?.close()}>
              <strong>{l.titre}</strong>
              <code aria-hidden="true">
                <b>{invite(l)}</b>
                {l.code}
              </code>
            </Link>
          ))}
        </nav>
      </dialog>
    </header>
  );
}
