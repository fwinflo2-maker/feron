"use client";

import Link from "next/link";
import { useEffect, useRef, useState, type CSSProperties } from "react";
import type { Trajet } from "@/lib/moteur";
import { useScene } from "./scene";

// Une instruction traverse l'interpréteur. Les mêmes mots changent de forme :
// caractères, jetons, arbre, valeurs. Tout ce qui s'affiche vient de Feron.

const ETAPES = [
  { nom: "Code source", texte: "Un fichier .fe, ou la console. Pour la machine, une suite de caractères." },
  { nom: "Analyse lexicale", fichier: "lexer.rs", texte: "Les caractères se regroupent en jetons. Chacun reçoit une famille." },
  { nom: "Analyse syntaxique", fichier: "parser.rs", texte: "La grammaire est vérifiée. L'arbre range les priorités, et les parenthèses disparaissent." },
  { nom: "Portée", fichier: "portee.rs", texte: "Avant l'exécution, chaque variable reçoit l'emplacement où sa valeur sera rangée." },
  { nom: "Interprétation", fichier: "eval.rs", texte: "Les calculs se font des feuilles vers la racine. Chaque réponse prend la place de son opération." },
  { nom: "Résultat", texte: "La valeur est rangée dans la variable. En cas de faute, Feron montre la ligne et l'explique." },
];
const duree = () => 1700;

export function Moteur({ trajets }: { trajets: Trajet[] }) {
  const [choix, setChoix] = useState(0);
  const t = trajets[choix];
  const dernier = 4 + t.calculs.length;
  // La piste garde la même hauteur d'une instruction à l'autre : sinon la page
  // bougerait au changement, et ce défilement couperait la relecture.
  const hauteur = 4 + Math.max(...trajets.map((x) => x.calculs.length));
  // Sur un grand écran, la page s'arrête ici et le défilement fait avancer
  // l'instruction ; ailleurs, la scène se joue seule. Les boutons marchent partout.
  const [epingle, setEpingle] = useState(false);
  const piste = useRef<HTMLDivElement>(null);
  // Où était la page quand on a demandé à (re)jouer : tant qu'elle n'a pas
  // vraiment bougé, le défilement ne reprend pas la main.
  const repos = useRef<number | null>(null);
  const { bloc, pas, joue, aller, rejouer, pause } = useScene<HTMLDivElement>(dernier, duree, !epingle);

  useEffect(() => {
    const grand = window.matchMedia("(min-width: 1001px) and (min-height: 720px) and (prefers-reduced-motion: no-preference)");
    const regler = () => setEpingle(grand.matches);
    regler();
    grand.addEventListener("change", regler);
    return () => grand.removeEventListener("change", regler);
  }, []);

  const suivre = useRef(aller);
  useEffect(() => {
    suivre.current = aller;
  });
  useEffect(() => {
    if (!epingle) return;
    let dernierPas = -1;
    function defiler() {
      if (repos.current !== null) {
        if (Math.abs(window.scrollY - repos.current) < 40) return;
        repos.current = null;
      }
      const r = piste.current!.getBoundingClientRect();
      const course = r.height - window.innerHeight;
      const n = Math.round(Math.max(0, Math.min(1, -r.top / Math.max(1, course))) * dernier);
      // Une étape choisie au bouton reste tant que la page ne change pas d'étape.
      if (n === dernierPas) return;
      dernierPas = n;
      suivre.current(n);
    }
    window.addEventListener("scroll", defiler, { passive: true });
    return () => window.removeEventListener("scroll", defiler);
  }, [epingle, dernier, choix]);
  // Épinglée, la scène suit le défilement : une étape choisie au bouton y mène
  // aussi la page, sans quoi le défilement la reprendrait aussitôt.
  function choisir(n: number) {
    aller(n);
    if (!epingle) return;
    const r = piste.current!.getBoundingClientRect();
    const course = r.height - window.innerHeight;
    window.scrollTo({ top: window.scrollY + r.top + (n / dernier) * course, behavior: "instant" });
  }
  const etape = pas < 4 ? pas : pas < dernier ? 4 : 5;
  const calcul = etape < 4 ? -1 : pas - 4;
  const fini = etape === 5;

  const largeur = t.mots.reduce((s, m) => s + m.texte.length + 1.6, 0);
  const places = t.mots.map((m, i) => {
    const avant = t.mots.slice(0, i).reduce((s, x) => s + x.texte.length + 1.6, 0);
    const jeton = (avant + (m.texte.length + 1.6) / 2) / largeur;
    const point = m.noeud === null ? undefined : t.points[m.noeud];
    const fondu = point?.fond !== undefined && calcul >= point.fond;
    const vu = etape < 2 || (point && !fondu);
    const calcule = m.noeud === null ? undefined : t.calculs.slice(0, calcul + 1).findLast((c) => c.noeud === m.noeud);
    let x = `${jeton * 100}cqw`;
    let y = "50cqh";
    if (etape === 0) x = `calc(50cqw + ${m.place + m.texte.length / 2 - t.source.length / 2}ch)`;
    if (etape >= 2 && point) {
      const p = fondu ? t.points[point.parent!] : point;
      x = `${p.x * 100}cqw`;
      y = `${p.y * 100}cqh`;
    }
    const texte = calcule?.valeur ?? m.texte;
    // Le résultat, en une fois et demie plus grand : « = » au centre, le reste de part et d'autre.
    if (fini && vu) {
      y = "50cqh";
      const ecart = m.noeud === 0 ? 0 : (m.noeud === 1 ? -1 : 1) * (texte.length * 0.75 + 2.25);
      x = `calc(50cqw + ${ecart}ch)`;
    }
    return { ...m, texte, x, y, vu, chaud: calcul >= 0 && !fini && t.calculs[calcul]?.noeud === m.noeud, valeur: !!calcule };
  });

  return (
    <div className="moteur-piste" ref={piste} data-epingle={epingle || undefined} style={{ "--pas": hauteur } as CSSProperties}>
    <div className="moteur" ref={bloc} data-etape={etape}>
      <div className="moteur-choix" role="group" aria-label="Instruction à suivre">
        <span>Suivre</span>
        {trajets.map((x, i) => (
          <button
            key={x.source}
            type="button"
            aria-pressed={i === choix}
            onClick={() => {
              repos.current = window.scrollY;
              setChoix(i);
              rejouer();
            }}
          >
            {x.source}
          </button>
        ))}
      </div>

      <ol className="moteur-rail" style={{ "--fait": etape / (ETAPES.length - 1) } as CSSProperties}>
        {ETAPES.map((e, i) => (
          <li key={e.nom} data-rust={e.fichier ? "" : undefined}>
            <button type="button" aria-current={i === etape ? "step" : undefined} data-fait={i < etape || undefined} onClick={() => choisir(i === 5 ? dernier : i)}>
              <strong>{e.nom}</strong>
              <small>{e.fichier ?? "\u00a0"}</small>
            </button>
          </li>
        ))}
      </ol>

      <div className="moteur-vue" role="img" aria-label={`${ETAPES[etape].nom} : ${t.source}`}>
        <svg viewBox="0 0 100 100" preserveAspectRatio="none">
          {t.points.map((p, i) => {
            if (p.parent === null) return null;
            const q = t.points[p.parent];
            const vu = etape >= 2 && !fini && !(p.fond !== undefined && calcul >= p.fond);
            return <line key={`${choix}-${i}`} x1={q.x * 100} y1={q.y * 100} x2={p.x * 100} y2={p.y * 100} data-vu={vu || undefined} />;
          })}
        </svg>
        {places.map((m, i) => (
          <span
            key={`${choix}-${i}`}
            className="morceau"
            data-vu={m.vu || undefined}
            data-chaud={m.chaud || undefined}
            data-valeur={m.valeur || undefined}
            data-nom={m.noeud === 1 || undefined}
            data-famille={m.famille}
            style={{ translate: `calc(${m.x} - 50%) calc(${m.y} - 50%)` }}
          >
            {m.texte}
            <small>{m.famille}</small>
          </span>
        ))}
      </div>

      <div className="moteur-pied">
        <p>{ETAPES[etape].texte}</p>
        <p className="moteur-calcul">
          {etape === 4 && (
            <code>
              {t.calculs[calcul].phrase} donne <b>{t.calculs[calcul].valeur}</b>
            </code>
          )}
          {fini && (
            <code>
              {t.nom} : {t.type}
            </code>
          )}
        </p>
        <div className="moteur-gestes">
          <button type="button" className="discret" disabled={pas === 0} onClick={() => choisir(pas - 1)}>
            Reculer
          </button>
          <button type="button" className="executer" onClick={() => {
              if (joue) return pause();
              repos.current = window.scrollY;
              rejouer();
            }}>
            {joue ? "Arrêter" : "Rejouer"}
          </button>
          <button type="button" className="discret" disabled={fini} onClick={() => choisir(pas + 1)}>
            Avancer
          </button>
        </div>
      </div>
      <p className="suite-liens">
        <Link href="/atelier">Animer votre propre calcul</Link>
        <Link href="/docs/architecture">Lire l'architecture</Link>
        <Link href="/technologie">Voir où en est le moteur</Link>
      </p>
    </div>
    </div>
  );
}
