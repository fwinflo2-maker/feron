"use client";

import { useEffect, useLayoutEffect, useRef, useState } from "react";
import type { Plan } from "@/lib/plan";

// La forge : une expression devient jetons, arbre, puis résultat.
// L'instant t va de 0 à (nombre d'étapes - 1). Le défilement de la page ou le
// bouton Lecture le font avancer ; `poser(t)` place tout pour cet instant.

type Pose = { x: number; y: number; e: number; o: number; fond: number; famille: number };
type Etincelle = { x: number; y: number; vx: number; vy: number; vie: number; r: number };

const borner = (v: number, a = 0, b = 1) => Math.min(b, Math.max(a, v));
const adoucir = (u: number) => (u < 0.5 ? 4 * u * u * u : 1 - (-2 * u + 2) ** 3 / 2);
const court = (t: string, max = 16) => (t.length > max ? `${t.slice(0, max - 1)}…` : t);
const useMesure = typeof window === "undefined" ? useEffect : useLayoutEffect;

function espaces(plan: Plan): boolean[] {
  return plan.pieces.map((p, i) => {
    const avant = plan.pieces[i - 1];
    if (!avant || p.texte === ")" || p.texte === ",") return false;
    if (avant.texte === "(" && avant.famille === "symbole") return false;
    if (p.texte === "(" && avant.famille === "nom") return false;
    const n = avant.noeud === null ? undefined : plan.noeuds[avant.noeud];
    return !(n && avant.texte === "-" && n.enfants.length === 1);
  });
}

/** La position de chaque jeton, à chaque étape. */
function disposer(plan: Plan, L: number, H: number, police: number): Pose[][] {
  const c = police * 0.6;
  const marge = Math.min(24, L * 0.04);
  const blancs = espaces(plan);

  const enLignes = (largeurs: number[], ecarts: number[], interligne: number) => {
    const lignes: number[][] = [[]];
    let x = 0;
    largeurs.forEach((l, i) => {
      const ligne = lignes[lignes.length - 1];
      const ecart = ligne.length ? ecarts[i] : 0;
      if (ligne.length && x + ecart + l > L - 2 * marge) {
        lignes.push([i]);
        x = l;
      } else {
        ligne.push(i);
        x += ecart + l;
      }
    });
    // Une expression trop longue pour la scène est réduite.
    const e = Math.min(1, (H - 16) / (lignes.length * interligne));
    const places: { x: number; y: number; e: number }[] = [];
    lignes.forEach((ligne, n) => {
      const total = ligne.reduce((s, i, k) => s + largeurs[i] + (k ? ecarts[i] : 0), 0);
      let px = (L - total) / 2;
      ligne.forEach((i, k) => {
        px += k ? ecarts[i] : 0;
        places[i] = {
          x: L / 2 + (px + largeurs[i] / 2 - L / 2) * e,
          y: H / 2 + (n - (lignes.length - 1) / 2) * interligne * e,
          e,
        };
        px += largeurs[i];
      });
    });
    return places;
  };

  const textes = plan.pieces.map((p) => court(p.texte).length * c);
  // Sous chaque jeton, il faut la place d'écrire sa famille.
  const etiquette = Math.max(12, police / 2);
  const jetons = textes.map((t) => Math.max(t + police * 1.1, etiquette * 4.7));
  const source = enLignes(textes, blancs.map((b) => (b ? c : 0)), police * 1.9);
  const rang = enLignes(jetons, blancs.map(() => police * 0.2), police * 2.1 + etiquette * 1.4 + 18);

  // L'arbre : chaque sous-arbre réserve sa largeur, le parent se centre dessus.
  const largeurNoeud = plan.noeuds.map((n) => court(n.label).length * c + police * 1.1);
  const largeur = (id: number): number => {
    const { enfants } = plan.noeuds[id];
    const somme = enfants.reduce((s, e) => s + largeur(e), 0) + police * 0.9 * Math.max(0, enfants.length - 1);
    return Math.max(largeurNoeud[id], somme);
  };
  const place: { x: number; y: number }[] = [];
  const profondeur = Math.max(0, ...plan.noeuds.map((n) => n.prof));
  const pas = police * 3.5;
  (function poserNoeud(id: number, gauche: number) {
    const n = plan.noeuds[id];
    if (!n) return;
    const total = largeur(id);
    const somme = n.enfants.reduce((s, e) => s + largeur(e), 0) + police * 0.9 * Math.max(0, n.enfants.length - 1);
    let x = gauche + (total - somme) / 2;
    for (const e of n.enfants) {
      poserNoeud(e, x);
      x += largeur(e) + police * 0.9;
    }
    const premier = place[n.enfants[0]];
    const dernier = place[n.enfants[n.enfants.length - 1]];
    place[id] = { x: premier ? (premier.x + dernier.x) / 2 : gauche + total / 2, y: n.prof * pas };
  })(0, 0);
  const largeurArbre = plan.noeuds.length ? largeur(0) : 1;
  const hauteurArbre = profondeur * pas + police * 2.4;
  const ech = Math.min(1.25, (L - 2 * marge) / largeurArbre, (H - 20) / hauteurArbre);
  const dansArbre = place.map((p) => ({
    x: L / 2 + (p.x - largeurArbre / 2) * ech,
    y: H / 2 + (p.y - (profondeur * pas) / 2) * ech,
  }));

  const absorbes = new Set<number>();
  const refroidis = new Set<number>();
  const descendants = (id: number): number[] => plan.noeuds[id].enfants.flatMap((e) => [e, ...descendants(e)]);
  return plan.etapes.map((etape) => {
    if (etape.genre === "calcul" && etape.noeud !== undefined) {
      etape.sautes?.forEach((s) => refroidis.add(s));
      descendants(etape.noeud).forEach((d) => absorbes.add(d));
    }
    return plan.pieces.map((p, i): Pose => {
      if (etape.genre === "source") return { ...source[i], o: 1, fond: 0, famille: 0 };
      if (etape.genre === "jetons" || !plan.noeuds.length) return { ...rang[i], o: 1, fond: 1, famille: 1 };
      if (p.noeud === null) return { x: rang[i].x, y: rang[i].y - police * 2, e: 0.5, o: 0, fond: 0, famille: 0 };
      if (etape.genre === "resultat" && p.noeud === 0)
        return { x: L / 2, y: H / 2, e: Math.min(2, (L - 40) / ((court(etape.valeur ?? "", 28).length + 2) * c)), o: p.premiere ? 1 : 0, fond: 1, famille: 0 };
      if (absorbes.has(p.noeud)) {
        // Un enfant calculé rejoint le premier ancêtre encore présent ; un
        // enfant ignoré s'éteint sur place.
        let cible = p.noeud;
        while (absorbes.has(cible) && plan.noeuds[cible].parent !== null) cible = plan.noeuds[cible].parent!;
        const lieu = refroidis.has(p.noeud) ? dansArbre[p.noeud] : dansArbre[cible];
        return { x: lieu.x, y: lieu.y + (refroidis.has(p.noeud) ? 26 : 0), e: ech * 0.6, o: 0, fond: 1, famille: 0 };
      }
      return { ...dansArbre[p.noeud], e: ech, o: p.premiere ? 1 : 0, fond: 1, famille: 0 };
    });
  });
}

export function Forge({
  plan,
  mode,
  children,
}: {
  plan: Plan;
  /** « defilement » : la page fait avancer la scène. « lecture » : des boutons. */
  mode: "defilement" | "lecture";
  children?: React.ReactNode;
}) {
  const bloc = useRef<HTMLDivElement>(null);
  const scene = useRef<HTMLDivElement>(null);
  const jetons = useRef<(HTMLSpanElement | null)[]>([]);
  const traits = useRef<(SVGLineElement | null)[]>([]);
  const toile = useRef<HTMLCanvasElement>(null);
  const instant = useRef(0);
  const viser = useRef<(t: number, direct?: boolean) => void>(() => {});
  const [active, setActive] = useState(0);
  const [joue, setJoue] = useState(false);
  const fin = plan.etapes.length - 1;

  useMesure(() => {
    const zone = scene.current!;
    const ctx = toile.current!.getContext("2d");
    const calme = window.matchMedia("(prefers-reduced-motion: reduce)");
    let poses: Pose[][] = [];
    let etincelles: Etincelle[] = [];
    let cible = instant.current;
    let image = 0;
    let avant = 0;
    let precedent = instant.current;
    let L = 0;
    let H = 0;

    const libelle = (piece: number, etape: number) => {
      const p = plan.pieces[piece];
      if (p.noeud === null || etape < 2) return court(p.texte);
      let texte = p.premiere && plan.noeuds[p.noeud].enfants.length > 2 ? plan.noeuds[p.noeud].label : p.texte;
      let max = 16;
      for (let k = 2; k <= etape; k++) {
        const e = plan.etapes[k];
        if (e.noeud === p.noeud && e.valeur !== undefined) {
          texte = e.valeur;
          max = e.genre === "resultat" ? 28 : 16;
        }
      }
      return court(texte, max);
    };

    function mesurer() {
      const r = zone.getBoundingClientRect();
      if (!r.width) return;
      [L, H] = [r.width, r.height];
      const police = borner(L / 25, 18, 34);
      zone.style.setProperty("--police", `${police}px`);
      const dpr = Math.min(window.devicePixelRatio || 1, 2);
      toile.current!.width = L * dpr;
      toile.current!.height = H * dpr;
      ctx?.setTransform(dpr, 0, 0, dpr, 0, 0);
      poses = disposer(plan, L, H, police);
      poser(instant.current);
    }

    function poser(t: number) {
      if (!poses.length) return;
      const k = Math.min(Math.floor(t), fin);
      const suivante = Math.min(k + 1, fin);
      const u = t - k;
      const etape = plan.etapes[suivante];
      const nombre = plan.pieces.length;
      const vus: { x: number; y: number; o: number }[] = [];
      plan.pieces.forEach((p, i) => {
        const el = jetons.current[i];
        if (!el) return;
        const [a, b] = [poses[k][i], poses[suivante][i]];
        // Les jetons partent l'un après l'autre, sauf pendant un calcul.
        const retard = etape.genre === "jetons" || etape.genre === "arbre" ? 0.35 * (i / Math.max(1, nombre - 1)) : 0;
        const v = adoucir(borner((u - retard) / (1 - (retard ? 0.35 : 0))));
        const entre = (x: number, y: number) => x + (y - x) * v;
        const saut = etape.genre === "arbre" ? Math.sin(Math.PI * v) * -34 : 0;
        const x = entre(a.x, b.x);
        const y = entre(a.y, b.y) + saut;
        const absorbe = etape.genre === "calcul" && a.o === 1 && b.o === 0;
        const o = absorbe ? 1 - borner((u - 0.45) / 0.25) : entre(a.o, b.o);
        const vise = etape.noeud !== undefined && p.noeud === etape.noeud && p.premiere;
        const atteint = plan.etapes[k].noeud !== undefined && p.noeud === plan.etapes[k].noeud && p.premiere;
        let feu = 0;
        if (vise && etape.genre !== "source") feu = borner((u - 0.35) / 0.3);
        if (atteint) feu = Math.max(feu, 1 - (suivante === k ? 0 : u * 1.4));
        const eclat = vise && etape.genre === "calcul" ? 1 + 0.32 * Math.sin(Math.PI * borner((u - 0.5) / 0.5)) : 1;
        el.style.transform = `translate(${x}px, ${y}px) translate(-50%, -50%) scale(${entre(a.e, b.e) * eclat})`;
        el.style.opacity = String(o);
        el.style.setProperty("--fond", String(entre(a.fond, b.fond)));
        el.style.setProperty("--famille", String(entre(a.famille, b.famille)));
        el.style.setProperty("--feu", String(borner(feu)));
        const texte = libelle(i, u > 0.55 ? suivante : k);
        const mot = el.firstElementChild!;
        if (mot.textContent !== texte) mot.textContent = texte;
        if (p.noeud !== null && p.premiere) vus[p.noeud] = { x, y, o };
      });
      // Les branches poussent du parent vers l'enfant.
      const pousse = k >= 2 ? 1 : etape.genre === "arbre" ? adoucir(borner((u - 0.55) / 0.45)) : 0;
      plan.noeuds.forEach((n, id) => {
        const trait = traits.current[id];
        const [e, p] = [vus[id], n.parent === null ? undefined : vus[n.parent]];
        if (!trait || !e || !p) return;
        trait.setAttribute("x1", String(p.x));
        trait.setAttribute("y1", String(p.y));
        trait.setAttribute("x2", String(p.x + (e.x - p.x) * pousse));
        trait.setAttribute("y2", String(p.y + (e.y - p.y) * pousse));
        trait.style.opacity = String(pousse ? Math.min(e.o, p.o) : 0);
      });
      // Le marteau tombe : des étincelles au moment du calcul.
      const coup = Math.floor(precedent - 0.55) < Math.floor(t - 0.55) && t - precedent < 0.6;
      const frappee = plan.etapes[Math.floor(t - 0.55) + 1];
      if (coup && !calme.matches && frappee?.noeud !== undefined && frappee.genre !== "erreur") {
        const lieu = vus[frappee.noeud];
        const force = frappee.genre === "resultat" ? 70 : 34;
        for (let i = 0; lieu && i < force; i++) {
          const angle = Math.random() * Math.PI * 2;
          const v = 90 + Math.random() * 330;
          etincelles.push({ x: lieu.x, y: lieu.y, vx: Math.cos(angle) * v, vy: Math.sin(angle) * v - 120, vie: 1, r: 1 + Math.random() * 2.4 });
        }
      }
      precedent = t;
      setActive(Math.round(t));
    }

    function boucle(maintenant: number) {
      image = 0;
      const dt = Math.min(0.033, avant ? (maintenant - avant) / 1000 : 0.016);
      avant = maintenant;
      const ecart = cible - instant.current;
      if (Math.abs(ecart) > 0.0005) {
        // Défilement : on suit la page avec un peu d'inertie. Lecture : à vitesse constante.
        instant.current =
          mode === "defilement"
            ? instant.current + ecart * (1 - Math.exp(-11 * dt))
            : instant.current + Math.sign(ecart) * Math.min(Math.abs(ecart), dt / 1.15);
        poser(instant.current);
      }
      if (ctx) {
        ctx.clearRect(0, 0, L, H);
        etincelles = etincelles.filter((e) => e.vie > 0);
        for (const e of etincelles) {
          e.vy += 520 * dt;
          e.x += e.vx * dt;
          e.y += e.vy * dt;
          e.vie -= dt * 1.25;
          ctx.globalAlpha = Math.max(0, e.vie);
          ctx.strokeStyle = e.vie > 0.6 ? "#ffd9a8" : "#ff8a3d";
          ctx.lineWidth = e.r;
          ctx.beginPath();
          ctx.moveTo(e.x, e.y);
          ctx.lineTo(e.x - e.vx * 0.03, e.y - e.vy * 0.03);
          ctx.stroke();
        }
      }
      if (Math.abs(cible - instant.current) > 0.0005 || etincelles.length) reveiller();
      else avant = 0;
    }
    function reveiller() {
      if (!image) image = requestAnimationFrame(boucle);
    }

    viser.current = (t, direct) => {
      cible = borner(t, 0, fin);
      if (direct || calme.matches) {
        instant.current = cible = direct && !calme.matches ? cible : Math.round(cible);
        precedent = instant.current;
        poser(instant.current);
      } else reveiller();
    };

    function defiler() {
      const r = bloc.current!.getBoundingClientRect();
      const course = r.height - window.innerHeight;
      const t = borner((74 - r.top) / Math.max(1, course + 74)) * fin;
      // Chaque étape tient un moment avant de laisser place à la suivante.
      const k = Math.floor(t);
      viser.current(k + borner((t - k - 0.22) / 0.62));
    }

    mesurer();
    const taille = new ResizeObserver(mesurer);
    taille.observe(zone);
    if (mode === "defilement") {
      defiler();
      window.addEventListener("scroll", defiler, { passive: true });
      window.addEventListener("resize", defiler);
    }
    return () => {
      cancelAnimationFrame(image);
      taille.disconnect();
      window.removeEventListener("scroll", defiler);
      window.removeEventListener("resize", defiler);
    };
  }, [plan, mode, fin]);

  // En lecture : une étape, une pause pour lire, puis la suivante.
  useEffect(() => {
    if (mode !== "lecture") return;
    instant.current = 0;
    viser.current(0, true);
    setJoue(true);
  }, [plan, mode]);
  useEffect(() => {
    if (!joue) return;
    if (active >= fin) {
      setJoue(false);
      return;
    }
    const attente = setTimeout(() => viser.current(active + 1), active === 0 ? 900 : 1700);
    return () => clearTimeout(attente);
  }, [joue, active, fin]);

  const aller = (t: number) => {
    setJoue(false);
    viser.current(t);
  };

  return (
    <div
      ref={bloc}
      className={`forge ${mode}`}
      style={mode === "defilement" ? { height: `calc(100svh + ${fin * 58}svh)` } : undefined}
    >
      <div className="forge-vue">
        <div className="forge-texte">
          {children}
          <ol className="forge-etapes">
            {plan.etapes.map((e, i) => (
              <li key={i} className={i === active ? "active" : i < active ? "faite" : undefined}>
                <strong>{e.titre}</strong>
                <span>{e.texte}</span>
              </li>
            ))}
          </ol>
        </div>
        <div className="forge-cote">
          <div ref={scene} className="forge-scene" role="img" aria-label={`Calcul animé de ${plan.source}`}>
            <svg aria-hidden="true">
              {plan.noeuds.map((_, i) => (
                <line key={i} ref={(el) => void (traits.current[i] = el)} />
              ))}
            </svg>
            {plan.pieces.map((p, i) => (
              <span key={i} ref={(el) => void (jetons.current[i] = el)} className="jet" data-famille={p.famille} aria-hidden="true">
                <span>{court(p.texte)}</span>
                <small>{p.famille}</small>
              </span>
            ))}
            <canvas ref={toile} aria-hidden="true" />
          </div>
          {mode === "lecture" && (
            <div className="forge-commandes">
              <button type="button" className="discret" onClick={() => aller(active - 1)} disabled={active === 0}>
                Précédent
              </button>
              <button
                type="button"
                className="executer"
                onClick={() => {
                  if (active >= fin) viser.current(0, true);
                  setJoue(!joue);
                }}
              >
                {joue ? "Pause" : active >= fin ? "Rejouer" : "Lire"}
              </button>
              <button type="button" className="discret" onClick={() => aller(active + 1)} disabled={active >= fin}>
                Suivant
              </button>
              <span className="forge-compte">
                Étape {active + 1} sur {fin + 1}
              </span>
            </div>
          )}
        </div>
      </div>
    </div>
  );
}
