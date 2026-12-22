import type { Metadata } from "next";
import Link from "next/link";

export const metadata: Metadata = { title: "Page introuvable" };

export default function Introuvable() {
  return (
    <div className="page">
      <div className="cadre">
        <h1>Cette page n'existe pas.</h1>
        <p>L'adresse a peut-être changé. Tout le contenu est accessible depuis la documentation.</p>
        <Link className="bouton" href="/docs">
          Ouvrir la documentation
        </Link>
      </div>
    </div>
  );
}
