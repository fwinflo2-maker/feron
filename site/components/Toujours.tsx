"use client";

import Link from "next/link";
import { useState, type CSSProperties } from "react";
import { COMMANDE, suivi, type Commande } from "@/lib/capacites";
import { Lignes, Reglage } from "./Lignes";
import { useFeron } from "./scene";

// « toujours » : la même formule, écrite deux fois. La copie garde le résultat
// du moment ; la règle reste liée à ses données.

const PLUS = 20 * 12;

export function Toujours({ depart }: { depart: string }) {
  const [commande, setCommande] = useState<Commande>(COMMANDE);
  const { reponse, demander, panne } = useFeron(depart);
  const [copie, total] = reponse.split("\n").map(Number);

  function regler(quoi: Partial<Commande>) {
    const suite = { ...commande, ...quoi };
    setCommande(suite);
    demander(suivi(suite));
  }

  return (
    <div className="acte-corps toujours">
      <div className="acte-code">
        <Lignes titre="Une copie et une règle" code={suivi(commande)} vives={[4, 6, 7]} ternes={[3]} />
      </div>
      <div className="acte-scene">
        <div className="reglages">
          <Reglage nom="prix" valeur={commande.prix} min={1} max={20} changer={(prix) => regler({ prix })} />
          <Reglage nom="quantité" valeur={commande.quantite} min={0} max={12} changer={(quantite) => regler({ quantite })} />
        </div>
        <div className="mesures">
          <div className="mesure" data-lie style={{ "--part": total / PLUS } as CSSProperties}>
            <span>
              <code>toujours total</code> suit
            </span>
            <strong key={total}>{total}</strong>
          </div>
          <div className="mesure" style={{ "--part": copie / PLUS } as CSSProperties}>
            <span>
              <code>copie</code> est restée au premier calcul
            </span>
            <strong>{copie}</strong>
          </div>
        </div>
        <p className="acte-phrase" aria-live="polite">
          {panne
            ? "L'interpréteur ne répond pas. Vérifiez votre connexion, puis changez une valeur."
            : total === copie
              ? "Les deux valeurs se rejoignent ici, par hasard. Bougez encore."
              : `${commande.prix} × ${commande.quantite} = ${total}. Aucune ligne n'a redemandé ce calcul.`}
        </p>
        <Link href={`/console#code=${encodeURIComponent(suivi(commande))}`}>Ouvrir dans la console</Link>
      </div>
    </div>
  );
}
