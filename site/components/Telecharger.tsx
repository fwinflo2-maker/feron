"use client";

import { useEffect, useState } from "react";
import { FICHIERS, TELECHARGEMENT, VERSION } from "@/lib/site";

/** Reconnaît le système de l'ordinateur ; rien n'est envoyé nulle part. */
function reconnaitre(): string | undefined {
  const agent = navigator.userAgent;
  if (/Android|iPhone|iPad|Mobile/.test(agent)) return undefined;
  if (/Windows/.test(agent)) return "windows";
  // Un Mac ne dit pas quelle puce il contient : les deux fichiers restent visibles.
  if (/Mac/.test(agent)) return "mac";
  if (/Linux/.test(agent)) return "linux";
  return undefined;
}

export function Telecharger() {
  const [id, setId] = useState<string>();
  useEffect(() => setId(reconnaitre()), []);
  const conseil = FICHIERS.find((f) => f.id === id);
  return (
    <div className="telecharger">
      <a className="bouton" href={conseil?.href ?? TELECHARGEMENT} download={conseil?.nom}>
        {conseil ? `Télécharger pour ${conseil.systeme}` : `Télécharger Feron ${VERSION}`}
      </a>
      <p>
        {conseil ? `${conseil.detail}, environ ${conseil.poids} Mo.` : "Choisissez le fichier de votre ordinateur."}
        {id === "windows" && " Windows peut afficher un avertissement, car ce fichier n'est pas encore signé."}
      </p>
      <ul aria-label={`Fichiers de Feron ${VERSION}`}>
        {FICHIERS.map((f) => (
          <li key={f.id}>
            <a href={f.href} download>
              <strong>{f.systeme}</strong> {f.detail}
            </a>
            <span>{f.poids} Mo</span>
          </li>
        ))}
      </ul>
    </div>
  );
}
