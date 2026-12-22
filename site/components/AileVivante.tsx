"use client";

import { useEffect, useRef } from "react";
import { AILE, FLAMME, Signe } from "./Logo";

// Le F du logo, dessiné avec du code Feron. Les caractères montent comme des
// braises, prennent leur place, puis réagissent au pointeur et à l'exécution.
const TEXTE_AILE =
  'fonction moyenne(notes): total = 0 pour n dans notes: total = total + n retourner total / 3 si total >= 10 et non absent: afficher("Admis") sinon: afficher("Encore un effort") tant que vrai: continuer importer numpy comme np essayer: a / b sauf: rien ';
const TEXTE_FLAMME = "0123456789+-*/%==<>=!=**//";
const TEINTES_AILE = ["#2f8fd0", "#3c9fd6", "#55b3dc", "#7cc8e6", "#a5dcf0", "#d5f0fa"];
const TEINTES_FLAMME = ["#e2572a", "#f0703a", "#ff9a4d"];
const BRAISE = "#ffb067";
const POLICE = '600 12px "JetBrains Mono Variable", monospace';
const PAS_X = 7.6;
const PAS_Y = 13.5;

type Grain = {
  x: number;
  y: number;
  vx: number;
  vy: number;
  cx: number;
  cy: number;
  chaleur: number;
  attente: number;
  signe: string;
  teinte: string;
};

export function AileVivante() {
  const toile = useRef<HTMLCanvasElement>(null);
  const place = useRef<HTMLDivElement>(null);

  useEffect(() => {
    const canevas = toile.current!;
    const cadre = place.current!;
    const scene = canevas.parentElement!;
    const ctx = canevas.getContext("2d");
    if (!ctx) return;
    const calme = window.matchMedia("(prefers-reduced-motion: reduce)");
    const atlas = new Map<string, HTMLCanvasElement>();
    const souris = { x: -999, y: -999 };
    let grains: Grain[] = [];
    let dpr = 1;
    let largeur = 0;
    let hauteur = 0;
    let image = 0;
    let avant = 0;
    let visible = true;
    let onde: { x: number; y: number; r: number } | undefined;

    /** Chaque caractère coloré est dessiné une fois, puis recopié. */
    function tampon(signe: string, teinte: string) {
      const cle = signe + teinte;
      let t = atlas.get(cle);
      if (!t) {
        t = document.createElement("canvas");
        t.width = t.height = 16 * dpr;
        const c = t.getContext("2d")!;
        c.scale(dpr, dpr);
        c.font = POLICE;
        c.textAlign = "center";
        c.textBaseline = "middle";
        c.fillStyle = teinte;
        c.fillText(signe, 8, 8);
        atlas.set(cle, t);
      }
      return t;
    }

    function preparer(entree: boolean) {
      const zone = scene.getBoundingClientRect();
      const cible = cadre.getBoundingClientRect();
      dpr = Math.min(window.devicePixelRatio || 1, 2);
      largeur = zone.width;
      hauteur = zone.height;
      canevas.width = Math.round(largeur * dpr);
      canevas.height = Math.round(hauteur * dpr);
      atlas.clear();
      const k = Math.min(cible.width / 106, cible.height / 116);
      const gx = cible.left - zone.left + (cible.width - 106 * k) / 2;
      const gy = cible.top - zone.top + (cible.height - 116 * k) / 2;
      const aile = new Path2D(AILE);
      const flamme = new Path2D(FLAMME);
      const anciens = grains;
      grains = [];
      let a = 0;
      let f = 0;
      ctx!.setTransform(1, 0, 0, 1, 0, 0);
      for (let y = PAS_Y / 2; y < 116 * k; y += PAS_Y)
        for (let x = PAS_X / 2; x < 106 * k; x += PAS_X) {
          const lx = 12 + x / k;
          const ly = 4 + y / k;
          const dansAile = ctx!.isPointInPath(aile, lx, ly);
          if (!dansAile && !ctx!.isPointInPath(flamme, lx, ly)) continue;
          const signe = dansAile ? TEXTE_AILE[a++ % TEXTE_AILE.length] : TEXTE_FLAMME[(f++ * 7) % TEXTE_FLAMME.length];
          if (signe === " ") continue;
          const clarte = (lx - 12 + (120 - ly)) / 222;
          const teintes = dansAile ? TEINTES_AILE : TEINTES_FLAMME;
          const cx = gx + x;
          const cy = gy + y;
          grains.push({
            cx,
            cy,
            x: entree ? cx + (Math.random() - 0.5) * largeur * 0.7 : cx,
            y: entree ? hauteur + 20 + Math.random() * 160 : cy,
            vx: 0,
            vy: 0,
            chaleur: entree ? 1 : 0,
            attente: entree ? (1 - (cy - gy) / (116 * k)) * 0.75 + Math.random() * 0.35 : 0,
            signe,
            teinte: teintes[Math.min(teintes.length - 1, Math.max(0, Math.floor(clarte * teintes.length)))],
          });
        }
      // Au redimensionnement, les caractères glissent depuis leur ancienne place.
      if (!entree && !calme.matches)
        grains.forEach((g, i) => {
          if (anciens[i]) [g.x, g.y] = [anciens[i].x, anciens[i].y];
        });
    }

    function dessiner() {
      ctx!.setTransform(dpr, 0, 0, dpr, 0, 0);
      ctx!.clearRect(0, 0, largeur, hauteur);
      for (const g of grains) {
        if (g.attente > 0) continue;
        if (g.chaleur < 0.97) {
          ctx!.globalAlpha = 1 - g.chaleur;
          ctx!.drawImage(tampon(g.signe, g.teinte), g.x - 8, g.y - 8, 16, 16);
        }
        if (g.chaleur > 0.03) {
          ctx!.globalAlpha = g.chaleur;
          ctx!.drawImage(tampon(g.signe, BRAISE), g.x - 8, g.y - 8, 16, 16);
        }
      }
      ctx!.globalAlpha = 1;
    }

    function avancer(dt: number) {
      let agitation = 0;
      if (onde) {
        onde.r += 1500 * dt;
        if (onde.r > 2600) onde = undefined;
      }
      const amorti = Math.exp(-5.2 * dt);
      for (const g of grains) {
        if (g.attente > 0) {
          g.attente -= dt;
          agitation = 1;
          continue;
        }
        const sx = g.x - souris.x;
        const sy = g.y - souris.y;
        const d2 = sx * sx + sy * sy;
        if (d2 < 9000) {
          const d = Math.sqrt(d2) || 1;
          const force = (1 - d / 95) * 5200 * dt;
          g.vx += (sx / d) * force;
          g.vy += (sy / d) * force;
          g.chaleur = Math.min(1, g.chaleur + dt * 3.5 * (1 - d / 95));
        }
        if (onde) {
          const ox = g.x - onde.x;
          const oy = g.y - onde.y;
          const d = Math.hypot(ox, oy) || 1;
          if (Math.abs(d - onde.r) < 1500 * dt) {
            const force = 260 + Math.random() * 420;
            g.vx += (ox / d) * force + (Math.random() - 0.5) * 260;
            g.vy += (oy / d) * force - Math.random() * 160;
            g.chaleur = 1;
          }
        }
        g.vx = (g.vx + (g.cx - g.x) * 34 * dt) * amorti;
        g.vy = (g.vy + (g.cy - g.y) * 34 * dt) * amorti;
        g.x += g.vx * dt;
        g.y += g.vy * dt;
        g.chaleur *= Math.exp(-1.5 * dt);
        agitation = Math.max(agitation, Math.abs(g.vx), Math.abs(g.vy), Math.abs(g.cx - g.x), g.chaleur * 20);
      }
      return agitation > 0.5 || onde !== undefined;
    }

    function boucle(maintenant: number) {
      image = 0;
      // Un appareil lent affiche moins d'images, mais le mouvement garde sa durée.
      const dt = Math.min(0.25, avant ? (maintenant - avant) / 1000 : 0.016);
      avant = maintenant;
      const pas = Math.max(1, Math.ceil(dt / 0.033));
      let continuer = false;
      for (let i = 0; i < pas; i++) continuer = avancer(dt / pas);
      dessiner();
      // Une fois l'aile au repos, plus aucun calcul jusqu'au prochain geste.
      if (continuer && visible) reveiller();
      else avant = 0;
    }
    function reveiller() {
      if (!image && visible && !calme.matches) image = requestAnimationFrame(boucle);
    }

    const bouger = (e: PointerEvent) => {
      if (e.pointerType === "touch") return;
      const z = scene.getBoundingClientRect();
      souris.x = e.clientX - z.left;
      souris.y = e.clientY - z.top;
      reveiller();
    };
    const sortir = () => {
      souris.x = souris.y = -999;
    };
    const embraser = (e: Event) => {
      const z = scene.getBoundingClientRect();
      const { x, y } = (e as CustomEvent<{ x: number; y: number }>).detail;
      onde = { x: x - z.left, y: y - z.top, r: 0 };
      reveiller();
    };

    let pret = false;
    const taille = new ResizeObserver(() => {
      if (!pret) return;
      preparer(false);
      dessiner();
      reveiller();
    });
    const regard = new IntersectionObserver(([e]) => {
      visible = e.isIntersecting;
      if (visible && pret) reveiller();
    });
    let annule = false;
    // Sur mobile, l'aile est plus bas : elle attend d'être vue pour s'assembler.
    let police = false;
    let vue = calme.matches;
    const demarrer = () => {
      if (annule || pret || !police || !vue) return;
      pret = true;
      preparer(!calme.matches);
      dessiner();
      reveiller();
    };
    const arrivee = new IntersectionObserver(
      ([e]) => {
        if (!e.isIntersecting) return;
        vue = true;
        arrivee.disconnect();
        demarrer();
      },
      { threshold: 0.35 },
    );
    arrivee.observe(cadre);
    const policePrete = () => {
      police = true;
      demarrer();
    };
    document.fonts.load(POLICE, "Fé0").then(policePrete, policePrete);
    taille.observe(scene);
    regard.observe(scene);
    scene.addEventListener("pointermove", bouger);
    scene.addEventListener("pointerleave", sortir);
    window.addEventListener("feron:execution", embraser);
    return () => {
      annule = true;
      cancelAnimationFrame(image);
      taille.disconnect();
      regard.disconnect();
      arrivee.disconnect();
      scene.removeEventListener("pointermove", bouger);
      scene.removeEventListener("pointerleave", sortir);
      window.removeEventListener("feron:execution", embraser);
    };
  }, []);

  return (
    <>
      <canvas ref={toile} className="aile-toile" aria-hidden="true" />
      <div ref={place} className="aile-place" aria-hidden="true">
        <Signe clair />
      </div>
    </>
  );
}
