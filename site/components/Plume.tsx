"use client";

// La flamme du logo suit le visiteur sur toutes les pages : elle se pose sous
// le lien, le bouton ou le champ qu'il survole, atteint au clavier ou touche.
// Elle ne reçoit aucun clic et ne déplace rien dans la page.

import { useEffect, useRef, type CSSProperties } from "react";
import { FLAMME } from "./Logo";
import "./plume.css";

export function Flamme() {
  return (
    <svg viewBox="50 46 52 44" aria-hidden="true">
      <path d={FLAMME} />
    </svg>
  );
}

/** Le trait chaud, sa flamme et ses étincelles. */
export function Braise({ style }: { style?: CSSProperties }) {
  return (
    <span className="braise" aria-hidden="true" style={style}>
      <Flamme />
      <i />
      <i />
      <i />
    </span>
  );
}

const CIBLES = 'a[href], button:not(:disabled), summary, select, input, textarea, [role="tab"], [role="button"]';
/** Sur un écran tactile, rien n'est survolé : la flamme salue le toucher, puis s'éteint. */
const DUREE_TOUCHER = 900;
/** Au-dessous de cette hauteur, un lien n'a pas de marge : la flamme brûle sous le mot. */
const HAUTEUR_BOUTON = 34;

export function Plume() {
  const repere = useRef<HTMLSpanElement>(null);

  useEffect(() => {
    const plume = repere.current!;
    let cible: Element | null = null;
    let rang = 0;
    let image = 0;
    let extinction = 0;
    let glissement = 0;
    let pose = "";

    function suivre() {
      if (!cible?.isConnected) return eteindre();
      // Un lien coupé en fin de ligne occupe plusieurs cadres.
      const cadres = cible.getClientRects();
      const c = cadres[Math.min(rang, cadres.length - 1)];
      if (!c?.width) return eteindre();
      const bas = c.height < HAUTEUR_BOUTON;
      const nouvelle = `${c.left}|${c.bottom}|${c.width}`;
      if (nouvelle !== pose) {
        pose = nouvelle;
        plume.style.transform = `translate(${c.left}px, ${c.bottom + (bas ? 1 : 0)}px)`;
        plume.style.setProperty("--l", `${c.width}px`);
        plume.classList.toggle("dessous", bas);
      }
      image = requestAnimationFrame(suivre);
    }

    function eteindre() {
      cancelAnimationFrame(image);
      clearTimeout(extinction);
      cible = null;
      pose = "";
      plume.classList.remove("chaude", "glisse");
    }

    function allumer(vers: Element, y?: number) {
      clearTimeout(extinction);
      const cadres = [...vers.getClientRects()];
      rang = y === undefined ? 0 : Math.max(0, cadres.findIndex((c) => y >= c.top && y <= c.bottom));
      if (vers === cible) return;
      cancelAnimationFrame(image);
      // Une fenêtre ouverte passe devant la page : la flamme repasse devant elle.
      if (vers.closest("dialog") || !plume.matches(":popover-open")) {
        plume.hidePopover?.();
        plume.showPopover?.();
      }
      // Déjà allumée, elle glisse d'un élément à l'autre ; sinon elle naît sur place.
      clearTimeout(glissement);
      plume.classList.toggle("glisse", cible !== null);
      glissement = window.setTimeout(() => plume.classList.remove("glisse"), 450);
      cible = vers;
      pose = "";
      suivre();
      plume.classList.add("chaude");
    }

    /** Le menu de l'accueil a déjà sa flamme. */
    const trouver = (e: Event) => {
      const vers = e.target instanceof Element ? e.target.closest(CIBLES) : null;
      return vers && !vers.closest(".forge-nav") ? vers : null;
    };

    function survoler(e: PointerEvent) {
      const vers = trouver(e);
      if (!vers) return eteindre();
      allumer(vers, e.clientY);
      if (e.pointerType === "touch") extinction = window.setTimeout(eteindre, DUREE_TOUCHER);
    }
    function atteindre(e: FocusEvent) {
      const vers = trouver(e);
      if (vers?.matches(":focus-visible")) allumer(vers);
    }
    function sortir(e: PointerEvent) {
      if (e.pointerType !== "touch" && !e.relatedTarget) eteindre();
    }

    const fin = new AbortController();
    const options = { signal: fin.signal, passive: true };
    document.addEventListener("pointerover", survoler, options);
    document.addEventListener("pointerout", sortir, options);
    document.addEventListener("focusin", atteindre, options);
    document.addEventListener("focusout", eteindre, options);
    return () => {
      fin.abort();
      eteindre();
      clearTimeout(glissement);
    };
  }, []);

  return (
    <span ref={repere} className="plume" popover="manual" aria-hidden="true">
      <Braise />
    </span>
  );
}
