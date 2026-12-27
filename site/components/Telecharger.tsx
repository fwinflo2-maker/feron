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

const SYSTEMES = ["Windows", "macOS", "Linux"] as const;

export function Telecharger() {
  const [id, setId] = useState<string>();
  const [copie, setCopie] = useState<string>();
  useEffect(() => setId(reconnaitre()), []);
  const conseil = FICHIERS.find((f) => f.id === id);
  const systeme = conseil?.systeme ?? (id === "mac" ? "macOS" : undefined);

  async function copier(nom: string, empreinte: string) {
    try {
      await navigator.clipboard.writeText(empreinte);
      setCopie(nom);
    } catch {
      setCopie(undefined);
    }
  }

  return (
    <div className="telecharger">
      <div className="paquet-choix">
        <a className="bouton" data-aimant="" href={conseil?.href ?? TELECHARGEMENT} download={conseil?.nom}>
          {conseil ? `Télécharger pour ${conseil.systeme}` : `Télécharger Feron ${VERSION}`}
        </a>
        <p>
          {conseil ? `${conseil.detail}, environ ${conseil.poids} Mo.` : "Choisissez le fichier de votre ordinateur."}
          {id === "windows" && " Windows peut afficher un avertissement, car ce fichier n'est pas encore signé."}
        </p>
      </div>
      <div className="systemes">
        {SYSTEMES.map((s) => (
          <section key={s} className="systeme" data-vous={systeme === s || undefined} aria-label={`Fichiers pour ${s}`}>
            <header>
              <h3>{s}</h3>
              {systeme === s && <span>Votre ordinateur</span>}
              <code>{VERSION}</code>
            </header>
            <ul>
              {FICHIERS.filter((f) => f.systeme === s).map((f) => (
                <li key={f.id}>
                  <a href={f.href} download>
                    <strong>{f.detail}</strong>
                    <span>{f.poids} Mo</span>
                  </a>
                  <button type="button" onClick={() => void copier(f.nom, f.sha256)} title={f.sha256}>
                    {copie === f.nom ? "Empreinte copiée" : "Copier l'empreinte SHA-256"}
                  </button>
                </li>
              ))}
            </ul>
          </section>
        ))}
      </div>
    </div>
  );
}
