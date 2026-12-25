"use client";

import Link from "next/link";
import { useMemo, useState, type CSSProperties } from "react";
import { PAIE, paie, type Paie } from "@/lib/capacites";
import { aplatir, lireTrace, type Trace } from "@/lib/trace";
import { Lignes, Reglage } from "./Lignes";
import { useFeron, useScene } from "./scene";

// « pourquoi » : le programme s'exécute, donne son résultat, puis remonte
// jusqu'à l'origine de chaque valeur. L'arbre dessiné est la réponse de Feron.

const TEMPS = ["Le programme", "L'exécution", "Le résultat", "La remontée"];
const DEBUTS = [0, 1, 6, 7];
const DERNIER = 9;
const duree = (pas: number) => (pas === 0 ? 700 : pas < 6 ? 480 : 1000);

type Place = { trace: Trace; x: number; y: number; prof: number; parent?: Place; id: number };

/** Le résultat en haut, ses causes dessous ; chaque parent est centré sur les siennes. */
function placer(racine: Trace): Place[] {
  const places: Place[] = [];
  let feuille = 0;
  const poser = (trace: Trace, prof: number, parent?: Place): Place => {
    const p: Place = { trace, x: 0, y: prof, prof, parent, id: places.length };
    places.push(p);
    const enfants = trace.causes.map((c) => poser(c, prof + 1, p));
    p.x = enfants.length ? enfants.reduce((s, e) => s + e.x, 0) / enfants.length : feuille++;
    return p;
  };
  poser(racine, 0);
  const niveaux = Math.max(...places.map((p) => p.prof)) + 1;
  for (const p of places) {
    p.x = ((p.x + 0.5) / feuille) * 100;
    p.y = ((p.prof + 0.5) / niveaux) * 100;
  }
  return places;
}

export function Remontee({ depart }: { depart: string }) {
  const [paye, setPaye] = useState<Paie>(PAIE);
  const { reponse, demander, panne } = useFeron(depart);
  const { bloc, pas, aller, rejouer } = useScene<HTMLDivElement>(DERNIER, duree);
  const [vise, setVise] = useState<number | null>(null);
  const places = useMemo(() => placer(lireTrace(reponse)!), [reponse]);
  const parLigne = new Map(places.map((p) => [p.trace.ligne, p]));
  const temps = DEBUTS.findLastIndex((d) => pas >= d);

  const choisi = vise === null ? undefined : places[vise];
  const lignee = choisi ? aplatir(choisi.trace).map((t) => t.ligne) : [];
  const vives = choisi ? lignee : pas > 0 && pas < 6 ? [pas] : pas >= 6 && pas < DERNIER ? places.filter((p) => p.prof === pas - 6).map((p) => p.trace.ligne) : [];
  const notes = Object.fromEntries([...parLigne].filter(([l]) => pas >= Math.min(l, 6)).map(([l, p]) => [l, p.trace.valeur]));

  function regler(quoi: Partial<Paie>) {
    const suite = { ...paye, ...quoi };
    setPaye(suite);
    aller(DERNIER);
    demander(paie(suite));
  }

  const phrase = choisi
    ? `${choisi.trace.nom} ${choisi.prof ? "valait" : "vaut"} ${choisi.trace.valeur}, ligne ${choisi.trace.ligne}${choisi.trace.formule ? ` : ${choisi.trace.formule}` : ""}`
    : [
        "Cinq lignes de calcul, puis une question.",
        "Chaque ligne donne une valeur. Feron retient d'où elle vient.",
        `Le résultat est ${places[0].trace.valeur}. Reste à le justifier.`,
        "Chaque valeur montre celles qui l'ont produite. Choisissez-en une pour retrouver ses lignes.",
      ][temps];

  return (
    <div className="remontee" ref={bloc} data-temps={temps}>
      <div className="remontee-code">
        <Lignes
          titre="Programme qui calcule une paie"
          code={paie(paye)}
          vives={vives}
          notes={notes}
          survol={(l) => pas === DERNIER && setVise(l ? (parLigne.get(l)?.id ?? null) : null)}
        />
        <div className="reglages">
          <Reglage nom="heures" valeur={paye.heures} min={80} max={200} pas={5} changer={(heures) => regler({ heures })} />
          <Reglage nom="taux" valeur={paye.taux} min={10} max={40} changer={(taux) => regler({ taux })} />
          <Reglage nom="retenues" valeur={paye.retenues} min={0} max={800} pas={8} changer={(retenues) => regler({ retenues })} />
        </div>
      </div>

      <div className="remontee-scene">
        <div className="arbre" role="group" aria-label="D'où vient le résultat">
          <svg viewBox="0 0 100 100" preserveAspectRatio="none" aria-hidden="true">
            {places.map(
              (p) =>
                p.parent && (
                  <path
                    key={p.id}
                    pathLength={1}
                    data-vu={pas >= 6 + p.prof || undefined}
                    data-vif={(choisi && aplatir(choisi.trace).includes(p.trace) && p !== choisi) || undefined}
                    d={`M${p.parent.x} ${p.parent.y}C${p.parent.x} ${(p.parent.y + p.y) / 2} ${p.x} ${(p.parent.y + p.y) / 2} ${p.x} ${p.y}`}
                  />
                ),
            )}
          </svg>
          {places.map((p) => (
            <button
              key={p.id}
              type="button"
              className="noeud"
              style={{ left: `${p.x}%`, top: `${p.y}%`, "--prof": p.prof } as CSSProperties}
              data-racine={p.prof === 0 || undefined}
              data-vu={pas >= 6 + p.prof || undefined}
              data-vif={(choisi && aplatir(choisi.trace).includes(p.trace)) || undefined}
              aria-pressed={vise === p.id}
              onPointerEnter={(e) => e.pointerType === "mouse" && setVise(p.id)}
              onPointerLeave={(e) => e.pointerType === "mouse" && setVise(null)}
              onFocus={() => setVise(p.id)}
              onBlur={() => setVise(null)}
              onClick={() => setVise(p.id)}
            >
              <strong>{p.trace.valeur}</strong>
              <span>{p.trace.nom}</span>
              <small>ligne {p.trace.ligne}</small>
            </button>
          ))}
        </div>
        <p className="remontee-phrase" aria-live="polite">
          {panne ? "L'interpréteur ne répond pas. Vérifiez votre connexion, puis changez une valeur." : phrase}
        </p>
      </div>

      <div className="temps">
        <ol>
          {TEMPS.map((t, i) => (
            <li key={t}>
              <button
                type="button"
                aria-current={i === temps ? "step" : undefined}
                data-fait={i < temps || undefined}
                onClick={() => aller(i === TEMPS.length - 1 ? DERNIER : i === 1 ? 5 : DEBUTS[i])}
              >
                {t}
              </button>
            </li>
          ))}
        </ol>
        <button type="button" className="discret" onClick={rejouer}>
          Rejouer
        </button>
        <Link href={`/console#code=${encodeURIComponent(paie(paye))}`}>Ouvrir dans la console</Link>
      </div>
      <details className="reponse-exacte">
        <summary>La réponse exacte de Feron</summary>
        <pre tabIndex={0}>{reponse}</pre>
      </details>
    </div>
  );
}
