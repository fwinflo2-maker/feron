"use client";

import { useEffect, useRef, useState } from "react";
import { executer } from "@/lib/feron";
import { DESSINS, ecrireNombre, programme, source, type Reglage } from "@/lib/dessins";
import { colorer } from "./Code";

// Le programme Feron s'exécute à chaque changement ; ses lignes « pas virage »
// deviennent un trait de lumière, du bleu de l'aile à la braise.

const TEINTES = ["#146cb1", "#2f8fd0", "#42a8cb", "#7cc8e6", "#d5f0fa", "#ffe2bd", "#ff9a4d", "#e2572a"];
const PALIERS = 56;

const melange = (u: number) => {
  const x = u * (TEINTES.length - 1);
  const i = Math.min(Math.floor(x), TEINTES.length - 2);
  const k = x - i;
  const lire = (c: string, n: number) => parseInt(c.slice(1 + n * 2, 3 + n * 2), 16);
  const v = [0, 1, 2].map((n) => Math.round(lire(TEINTES[i], n) * (1 - k) + lire(TEINTES[i + 1], n) * k));
  return `rgb(${v.join(" ")})`;
};

/** Les points parcourus : x, y, x, y… en partant vers le haut. */
function parcourir(sortie: string): Float32Array {
  const lignes = sortie.trim().split("\n");
  const points = new Float32Array((lignes.length + 1) * 2);
  let x = 0;
  let y = 0;
  let cap = -Math.PI / 2;
  lignes.forEach((ligne, i) => {
    const [pas, virage] = ligne.split(" ").map(Number);
    x += Math.cos(cap) * pas;
    y += Math.sin(cap) * pas;
    cap += (virage * Math.PI) / 180;
    points[i * 2 + 2] = x;
    points[i * 2 + 3] = y;
  });
  return points;
}

/** Place les points au centre d'un carré de côté `cote`. */
function cadrer(p: Float32Array, cote: number, tourne: boolean): Float32Array {
  let [g, d, h, b] = [Infinity, -Infinity, Infinity, -Infinity];
  for (let i = 0; i < p.length; i += 2) {
    g = Math.min(g, p[i]);
    d = Math.max(d, p[i]);
    h = Math.min(h, p[i + 1]);
    b = Math.max(b, p[i + 1]);
  }
  const cx = (g + d) / 2;
  const cy = (h + b) / 2;
  let etendue = Math.max(d - g, b - h) / 2;
  // Ce qui tourne doit tenir dans le cercle, pas seulement dans le carré.
  if (tourne) for (let i = 0; i < p.length; i += 2) etendue = Math.max(etendue, Math.hypot(p[i] - cx, p[i + 1] - cy));
  const k = (cote * 0.47) / (etendue || 1);
  return p.map((v, i) => cote / 2 + (v - (i % 2 ? cy : cx)) * k);
}

export function Braises({ depart }: { depart: string }) {
  const [choix, setChoix] = useState(0);
  const [valeurs, setValeurs] = useState(() => DESSINS.map((d) => d.reglages.map((r) => r.valeur)));
  const [traits, setTraits] = useState(() => depart.trim().split("\n").length);
  const [panne, setPanne] = useState(false);
  const toile = useRef<HTMLCanvasElement>(null);
  const points = useRef<Float32Array | null>(null);
  const image = useRef(0);
  const attente = useRef<{ texte: string; anime: boolean } | null>(null);
  const occupe = useRef(false);
  const tourne = useRef(DESSINS[0].tourne);
  const dessin = DESSINS[choix];

  /** Trace le dessin, d'un coup ou comme on le forge. */
  function peindre(anime: boolean) {
    const c = toile.current;
    const bruts = points.current;
    const ctx = c?.getContext("2d");
    if (!c || !ctx || !bruts) return;
    cancelAnimationFrame(image.current);
    const cote = Math.round(c.clientWidth * Math.min(window.devicePixelRatio || 1, 2));
    if (c.width !== cote) c.width = c.height = cote;
    const p = cadrer(bruts, cote, tourne.current);
    const n = p.length / 2 - 1;
    const epais = Math.max(1, cote / 700);
    const dense = Math.min(1, Math.max(0.45, 900 / n));
    ctx.clearRect(0, 0, cote, cote);
    ctx.lineCap = ctx.lineJoin = "round";
    ctx.globalCompositeOperation = "lighter";

    const tracer = (de: number, a: number) => {
      while (de < a) {
        const palier = Math.floor((de / n) * PALIERS);
        const fin = Math.min(a, Math.max(de + 1, Math.ceil(((palier + 1) / PALIERS) * n)));
        ctx.beginPath();
        ctx.moveTo(p[de * 2], p[de * 2 + 1]);
        for (let i = de + 1; i <= fin; i++) ctx.lineTo(p[i * 2], p[i * 2 + 1]);
        ctx.strokeStyle = melange(palier / (PALIERS - 1));
        ctx.globalAlpha = 0.13 * dense;
        ctx.lineWidth = epais * 7;
        ctx.stroke();
        ctx.globalAlpha = 0.5 + 0.45 * dense;
        ctx.lineWidth = epais;
        ctx.stroke();
        de = fin;
      }
    };

    if (!anime || window.matchMedia("(prefers-reduced-motion: reduce)").matches) return tracer(0, n);
    let fait = 0;
    let debut = 0;
    const avancer = (t: number) => {
      debut ||= t;
      const u = Math.min(1, (t - debut) / 2600);
      const vise = Math.round(n * (1 - (1 - u) ** 2.2));
      if (vise > fait) tracer(fait, vise);
      fait = Math.max(fait, vise);
      if (u < 1) image.current = requestAnimationFrame(avancer);
    };
    image.current = requestAnimationFrame(avancer);
  }

  /** Une exécution à la fois ; pendant ce temps, seule la dernière demande attend. */
  async function lancer(texte: string, anime: boolean) {
    attente.current = { texte, anime };
    if (occupe.current) return;
    occupe.current = true;
    while (attente.current) {
      const demande: { texte: string; anime: boolean } = attente.current;
      attente.current = null;
      try {
        const r = await executer(demande.texte);
        if (r.erreur || !r.sortie) continue;
        points.current = parcourir(r.sortie);
        setTraits(points.current.length / 2 - 1);
        setPanne(false);
        peindre(demande.anime);
      } catch {
        setPanne(true);
      }
    }
    occupe.current = false;
  }

  useEffect(() => {
    points.current = parcourir(depart);
    peindre(true);
    let largeur = toile.current!.clientWidth;
    const taille = new ResizeObserver(() => {
      // En quittant la page, la toile disparaît avant l'observateur.
      if (!toile.current || toile.current.clientWidth === largeur) return;
      largeur = toile.current.clientWidth;
      peindre(false);
    });
    taille.observe(toile.current!);
    return () => {
      taille.disconnect();
      cancelAnimationFrame(image.current);
    };
  }, [depart]);

  function montrer(i: number, v: number[], anime: boolean) {
    tourne.current = DESSINS[i].tourne;
    void lancer(source(DESSINS[i], v), anime);
  }

  function choisir(i: number) {
    setChoix(i);
    montrer(i, valeurs[i], true);
  }

  function regler(rang: number, v: number) {
    const r = dessin.reglages[rang];
    const borne = Math.min(r.max, Math.max(r.min, Math.round(v / r.pas) * r.pas));
    const suite = valeurs[choix].map((x, i) => (i === rang ? Number(borne.toFixed(2)) : x));
    if (suite[rang] === valeurs[choix][rang]) return;
    setValeurs(valeurs.map((x, i) => (i === choix ? suite : x)));
    montrer(choix, suite, false);
  }

  function hasard() {
    const suite = dessin.reglages.map((r) => {
      // Les réglages qui multiplient les traits restent généreux.
      const bas = ["traits", "étages", "finesse"].includes(r.nom) ? (r.min + r.max) / 2 : r.min;
      return Number((Math.round((bas + Math.random() * (r.max - bas)) / r.pas) * r.pas).toFixed(2));
    });
    setValeurs(valeurs.map((x, i) => (i === choix ? suite : x)));
    montrer(choix, suite, true);
  }

  const texte = programme(dessin, valeurs[choix]);
  const marques = new RegExp(`(\\{(?:${dessin.reglages.map((r) => r.nom).join("|")})\\})`);

  return (
    <div className="braises">
      <div className="braises-ciel">
        <canvas
          ref={toile}
          className={dessin.tourne ? "tourne" : undefined}
          role="img"
          aria-label={`${dessin.nom} dessinée par le programme Feron`}
        />
        <p className="braises-compte">
          {panne ? "L'interpréteur n'a pas pu être chargé." : `${traits.toLocaleString("fr-FR")} traits forgés par ce programme`}
        </p>
      </div>

      <div className="braises-code">
        <div className="braises-choix" role="group" aria-label="Choisir un dessin">
          {DESSINS.map((d, i) => (
            <button key={d.id} type="button" aria-pressed={i === choix} onClick={() => choisir(i)}>
              {d.nom}
            </button>
          ))}
        </div>
        <p className="braises-invite">Faites glisser un nombre orange.</p>
        <pre>
          <code>
            {dessin.modele.split(marques).map((morceau, i) => {
              const rang = dessin.reglages.findIndex((r) => morceau === `{${r.nom}}`);
              if (rang < 0) return <span key={i}>{colorer(morceau, "feron")}</span>;
              const premier = dessin.modele.split(marques).indexOf(morceau) === i;
              return (
                <Nombre
                  key={`${dessin.id}-${i}`}
                  reglage={dessin.reglages[rang]}
                  valeur={valeurs[choix][rang]}
                  clavier={premier}
                  changer={(v) => regler(rang, v)}
                />
              );
            })}
          </code>
        </pre>
        <p className="braises-aide">
          <code>tracer(pas, virage)</code> avance d'un pas, puis tourne.
        </p>
        <div className="braises-actions">
          <button type="button" className="executer" onClick={hasard}>
            Surprenez-moi
          </button>
          <button type="button" className="discret" onClick={() => montrer(choix, valeurs[choix], true)}>
            Redessiner
          </button>
          <a className="discret" href={`/console#code=${encodeURIComponent(source(dessin, valeurs[choix]))}`} aria-label={`Modifier tout le programme : ${texte.split("\n")[0]}`}>
            Modifier tout le code
          </a>
        </div>
      </div>
    </div>
  );
}

/** Un nombre du programme que l'on tire à gauche ou à droite. */
function Nombre({
  reglage: r,
  valeur,
  clavier,
  changer,
}: {
  reglage: Reglage;
  valeur: number;
  clavier: boolean;
  changer: (v: number) => void;
}) {
  const prise = useRef<{ x: number; valeur: number } | null>(null);
  // Environ 240 pixels pour aller d'un bout à l'autre du réglage.
  const parPixel = (r.max - r.min) / 240;

  return (
    <span
      className="tirette"
      role={clavier ? "slider" : undefined}
      tabIndex={clavier ? 0 : -1}
      aria-label={clavier ? r.nom : undefined}
      aria-valuemin={clavier ? r.min : undefined}
      aria-valuemax={clavier ? r.max : undefined}
      aria-valuenow={clavier ? valeur : undefined}
      onPointerDown={(e) => {
        e.currentTarget.setPointerCapture(e.pointerId);
        prise.current = { x: e.clientX, valeur };
      }}
      onPointerMove={(e) => {
        if (prise.current) changer(prise.current.valeur + (e.clientX - prise.current.x) * parPixel);
      }}
      onPointerUp={() => (prise.current = null)}
      onPointerCancel={() => (prise.current = null)}
      onKeyDown={(e) => {
        const sens = { ArrowRight: 1, ArrowUp: 1, ArrowLeft: -1, ArrowDown: -1 }[e.key];
        if (!sens) return;
        e.preventDefault();
        changer(valeur + sens * r.pas * (e.shiftKey ? 10 : 1));
      }}
    >
      {ecrireNombre(valeur, r.pas)}
    </span>
  );
}
