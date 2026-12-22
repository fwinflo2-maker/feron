import type { Metadata } from "next";
import Link from "next/link";

export const metadata: Metadata = { title: "Page introuvable" };

export default function Introuvable() {
  return (
    <div className="page">
      <div className="cadre">
        <h1>Cette page n'existe pas.</h1>
        <p>L'adresse est peut-être mal écrite, ou la page a été déplacée.</p>
        <div className="actions">
          <Link className="bouton" href="/">
            Retourner à l'accueil
          </Link>
          <Link className="bouton contour sur-blanc" href="/docs">
            Ouvrir la documentation
          </Link>
        </div>
      </div>
    </div>
  );
}
