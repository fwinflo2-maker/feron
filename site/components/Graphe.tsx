"use client";

import { useState, type CSSProperties } from "react";
import { PANIER, panier, type Panier } from "@/lib/capacites";
import { useFeron } from "./scene";

// Les dépendances de quatre formules. Les montants viennent de Feron ; les
// traits suivent ce que chaque formule lit, port compris : au-delà de 100, la
// livraison ne le lit plus, et le changer ne refait rien.

type Nom = keyof Panier | "articles" | "taxe" | "livraison" | "total";
const PLACES: Record<Nom, [number, number]> = {
  prix: [12, 50],
  taux: [12, 14],
  port: [12, 86],
  articles: [38, 50],
  taxe: [64, 18],
  livraison: [64, 82],
  total: [89, 50],
};
const LIENS: [Nom, Nom][] = [
  ["prix", "articles"],
  ["articles", "taxe"],
  ["taux", "taxe"],
  ["articles", "livraison"],
  ["port", "livraison"],
  ["articles", "total"],
  ["taxe", "total"],
  ["livraison", "total"],
];
const FORMULES: Nom[] = ["articles", "taxe", "livraison", "total"];
const PAS: Panier = { prix: 1, taux: 5, port: 2 };
const HAUT: Panier = { prix: 20, taux: 30, port: 16 };

function touchees(donnee: Nom, lus: [Nom, Nom][]): Nom[] {
  const suite = lus.filter(([de]) => de === donnee).map(([, vers]) => vers);
  return [...new Set(suite.flatMap((n) => [n, ...touchees(n, lus)]))];
}

export function Graphe({ depart }: { depart: string }) {
  const [choix, setChoix] = useState<Panier>(PANIER);
  const [change, setChange] = useState<{ donnee: keyof Panier; refaites: Nom[]; fois: number }>({ donnee: "taux", refaites: ["taxe", "total"], fois: 0 });
  const { reponse, demander, panne } = useFeron(depart);
  const [articles, taxe, livraison, total] = reponse.split(" ").map(Number);
  const valeurs: Record<Nom, number> = { ...choix, articles, taxe, livraison, total };
  const lus = LIENS.filter(([de]) => de !== "port" || choix.prix * 6 < 100);

  function changer(donnee: keyof Panier) {
    const valeur = choix[donnee] >= HAUT[donnee] ? PAS[donnee] : choix[donnee] + PAS[donnee];
    const suite = { ...choix, [donnee]: valeur };
    const lusEnsuite = LIENS.filter(([de]) => de !== "port" || suite.prix * 6 < 100);
    setChoix(suite);
    setChange({ donnee, refaites: touchees(donnee, lusEnsuite), fois: change.fois + 1 });
    demander(panier(suite));
  }

  const vive = (n: Nom) => n === change.donnee || change.refaites.includes(n);
  const n = change.refaites.length;
  return (
    <figure className="graphe">
      <div className="graphe-plan" role="group" aria-label="Quatre formules et les données qu'elles lisent">
        <svg viewBox="0 0 100 100" preserveAspectRatio="none" aria-hidden="true" key={change.fois}>
          {LIENS.map(([de, vers]) => {
            const [[x1, y1], [x2, y2]] = [PLACES[de], PLACES[vers]];
            const milieu = (x1 + x2) / 2;
            return (
              <path
                key={de + vers}
                pathLength={1}
                data-vif={(vive(de) && change.refaites.includes(vers)) || undefined}
                data-absent={!lus.some(([a, b]) => a === de && b === vers) || undefined}
                d={`M${x1} ${y1}C${milieu} ${y1} ${milieu} ${y2} ${x2} ${y2}`}
              />
            );
          })}
        </svg>
        {(Object.keys(PLACES) as Nom[]).map((nom) => {
          const style = { left: `${PLACES[nom][0]}%`, top: `${PLACES[nom][1]}%` } as CSSProperties;
          return nom in choix ? (
            <button key={nom} type="button" className="graphe-donnee" style={style} data-vif={vive(nom) || undefined} onClick={() => changer(nom as keyof Panier)}>
              <span>{nom}</span>
              <strong>{valeurs[nom]}</strong>
              <small>Changer</small>
            </button>
          ) : (
            <div key={nom} className="graphe-formule" style={style} data-vif={vive(nom) || undefined}>
              <span>{nom}</span>
              <strong key={`${nom}${change.fois}`}>{valeurs[nom]}</strong>
            </div>
          );
        })}
      </div>
      <figcaption aria-live="polite">
        {panne
          ? "L'interpréteur ne répond pas. Vérifiez votre connexion, puis changez une valeur."
          : n === 0
            ? "Le port change, et rien ne se refait : au-delà de 100, la livraison est offerte et ne le lit plus."
            : n === FORMULES.length
              ? "Le prix change : les quatre formules en dépendent, elles se refont toutes."
              : `${change.donnee === "taux" ? "Le taux change" : "Le port change"} : ${n} formules se refont, ${FORMULES.length - n} gardent leur résultat.`}
      </figcaption>
    </figure>
  );
}
