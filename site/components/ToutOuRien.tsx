"use client";

import Link from "next/link";
import { useState, type CSSProperties } from "react";
import { STOCK, commande, type Stock } from "@/lib/capacites";
import { Lignes, Reglage } from "./Lignes";
import { useFeron, useScene } from "./scene";

// « tout ou rien » : quatre moments d'une commande. Les états du stock sont
// ceux que le programme a affichés en route.

type Moment = { titre: string; stock: Stock; ligne: number; echec?: boolean };

function lire(reponse: string, protege: boolean): Moment[] {
  const lignes = reponse.split("\n");
  const erreur = lignes.find((l) => !l.startsWith("{"));
  const [cahiers, regles, fin] = lignes.filter((l) => l.startsWith("{")).map((l) => JSON.parse(l) as Stock);
  const d = protege ? 1 : 0;
  const intact = fin.cahier === STOCK.cahier && fin.règle === STOCK.règle;
  return [
    { titre: "Le stock au départ", stock: STOCK, ligne: 1 },
    { titre: "Les cahiers sortent", stock: cahiers, ligne: 3 + d },
    { titre: "Les règles sortent", stock: regles, ligne: 5 + d },
    ...(erreur ? [{ titre: erreur, stock: regles, ligne: 7 + d, echec: true }] : []),
    {
      titre: !erreur ? "La commande est passée" : intact ? "Le stock est redevenu entier" : "Le stock reste à moitié sorti",
      stock: fin,
      ligne: 10 + d,
      echec: !!erreur && !intact,
    },
  ];
}

const REPERES: [keyof Stock, string][] = [
  ["cahier", "cahiers"],
  ["règle", "règles"],
];

export function ToutOuRien({ depart }: { depart: string }) {
  const [protege, setProtege] = useState(true);
  const [regles, setRegles] = useState(4);

  const { reponse, demander, panne } = useFeron(depart);
  const moments = lire(reponse, protege);
  const { bloc, pas, joue, aller, rejouer } = useScene<HTMLDivElement>(4, 1100);
  const rang = Math.min(pas, moments.length - 1);
  const m = moments[rang];

  function regler(p: boolean, r: number) {
    setProtege(p);
    setRegles(r);
    demander(commande(r, p));
    if (p !== protege) rejouer();
    else aller(4);
  }

  return (
    <div className="acte-corps rien" ref={bloc}>
      <div className="acte-code">
        <div className="choix-deux" role="group" aria-label="Version du programme">
          <button type="button" aria-pressed={protege} onClick={() => regler(true, regles)}>
            Avec <code>tout ou rien</code>
          </button>
          <button type="button" aria-pressed={!protege} onClick={() => regler(false, regles)}>
            Sans
          </button>
        </div>
        <Lignes titre="Une commande de fournitures" code={commande(regles, protege)} vives={[m.ligne, ...(protege ? [3] : [])]} />
      </div>
      <div className="acte-scene">
        <Reglage nom="règles demandées" valeur={regles} min={1} max={6} changer={(r) => regler(protege, r)} />
        <div className="stock" data-echec={m.echec || undefined} data-bouge={(rang > 0 && rang < moments.length - 1) || undefined}>
          {REPERES.map(([cle, nom]) => (
            <div key={cle} style={{ "--part": Math.max(0, m.stock[cle]) / STOCK[cle] } as CSSProperties} data-moins={m.stock[cle] < 0 || undefined}>
              <strong>{m.stock[cle]}</strong>
              <span>{nom}</span>
            </div>
          ))}
        </div>
        <ol className="moments">
          {moments.map((x, i) => (
            <li key={i}>
              <button type="button" aria-current={i === rang ? "step" : undefined} data-fait={i < rang || undefined} data-echec={x.echec || undefined} onClick={() => aller(i)}>
                {x.titre}
              </button>
            </li>
          ))}
        </ol>
        <p className="invisible" aria-live="polite">
          {!joue && `${m.titre} : ${m.stock.cahier} cahiers, ${m.stock.règle} règles.`}
        </p>
        {panne && <p className="acte-phrase">L'interpréteur ne répond pas. Vérifiez votre connexion, puis changez une valeur.</p>}
        <p className="acte-liens">
          <button type="button" className="discret" onClick={rejouer}>
            Rejouer
          </button>
          <Link href={`/console#code=${encodeURIComponent(commande(regles, protege))}`}>Ouvrir dans la console</Link>
        </p>
      </div>
    </div>
  );
}
