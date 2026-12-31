"use client";

import Link from "next/link";
import { useState } from "react";
import { SALAIRE, bulletin, type Salaire } from "@/lib/capacites";
import { Lignes, Reglage } from "./Lignes";
import { useFeron } from "./scene";

// Les trois instructions ensemble : « tout ou rien » accepte ou refuse l'avance,
// « toujours » tient le net à jour, « pourquoi » écrit le bulletin. Tout ce qui
// se lit à droite sort de Feron ; la page ne fait que le mettre en forme.

type Partie = { titre: string; lignes: { texte: string; retrait: number }[] };

function lire(reponse: string) {
  const lignes = reponse.split("\n");
  const refus = lignes[0].startsWith("Refusé :") ? lignes.shift()!.slice(9) : undefined;
  const [nom, montant] = lignes.shift()!.split(" : ");
  const parties: Partie[] = [];
  for (const ligne of lignes) {
    if (!ligne) continue;
    const retrait = ligne.length - ligne.trimStart().length;
    if (!retrait) parties.push({ titre: ligne, lignes: [] });
    else parties.at(-1)?.lignes.push({ texte: ligne.trim(), retrait });
  }
  return { refus, nom, montant, parties };
}

/** « Prime : + 50 000 FCFA » en deux colonnes. */
function Montant({ texte }: { texte: string }) {
  const coupe = texte.indexOf(" : ");
  if (coupe < 0) return <span>{texte}</span>;
  return (
    <>
      <span>{texte.slice(0, coupe)}</span>
      <b>{texte.slice(coupe + 3)}</b>
    </>
  );
}

export function Bulletin({ depart }: { depart: string }) {
  const [choix, setChoix] = useState<Salaire>(SALAIRE);
  const { reponse, demander, panne } = useFeron(depart);
  const { refus, nom, montant, parties } = lire(reponse);

  function regler(quoi: Partial<Salaire>) {
    const suite = { ...choix, ...quoi };
    setChoix(suite);
    demander(bulletin(suite));
  }

  return (
    <div className="acte-corps ensemble">
      <div className="acte-code">
        <Lignes titre="Programme qui écrit un bulletin de paie" code={bulletin(choix)} vives={refus ? [6, 8, 9, 10] : [4, 7, 12]} />
        <div className="reglages">
          <Reglage nom="prime" valeur={choix.prime} min={0} max={100000} pas={5000} changer={(prime) => regler({ prime })} />
          <Reglage nom="avance" valeur={choix.avance} min={0} max={240000} pas={10000} changer={(avance) => regler({ avance })} />
        </div>
      </div>
      <div className="acte-scene">
        <div className="bulletin" data-refus={refus ? "" : undefined} aria-live="polite">
          {panne ? (
            <p>L'interpréteur ne répond pas. Vérifiez votre connexion, puis changez une valeur.</p>
          ) : (
            <>
              <p className="bulletin-net">
                <span>{nom}</span>
                <strong key={montant}>{montant}</strong>
              </p>
              {refus && (
                <p className="bulletin-refus">
                  Avance refusée : {refus}. Rien n'a changé.
                </p>
              )}
              {parties.map((p) => (
                <section key={p.titre} data-partie={p.titre}>
                  <h4>{p.titre}</h4>
                  <ul>
                    {p.lignes.map((l, i) => (
                      <li key={i} data-suite={l.retrait > 2 || undefined}>
                        {p.titre === "Composition" ? <Montant texte={l.texte} /> : l.texte}
                      </li>
                    ))}
                  </ul>
                </section>
              ))}
            </>
          )}
        </div>
        <Link href={`/console#code=${encodeURIComponent(bulletin(choix))}`}>Ouvrir dans la console</Link>
      </div>
    </div>
  );
}
