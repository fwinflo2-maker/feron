import "@fontsource-variable/montserrat/wght.css";
import "@fontsource-variable/open-sans/standard.css";
import "@fontsource-variable/jetbrains-mono/wght.css";
import "./globals.css";
import type { Metadata, Viewport } from "next";
import Link from "next/link";
import type { ReactNode } from "react";
import { EnTete } from "@/components/Cadre";
import { Logo } from "@/components/Logo";
import { ADRESSE, DEPOT } from "@/lib/site";

const DESCRIPTION =
  "Feron est un langage de programmation aux mots-clés français, à la syntaxe proche de Python, dont l'interpréteur est écrit en Rust.";

export const metadata: Metadata = {
  metadataBase: new URL(ADRESSE),
  title: { default: "Feron, programmer en français", template: "%s | Feron" },
  description: DESCRIPTION,
  authors: [{ name: "Winamou Florent" }],
  creator: "Winamou Florent",
  publisher: "NEXUS TECHNOLOGIES",
  openGraph: { type: "website", locale: "fr_FR", siteName: "Feron", description: DESCRIPTION },
  twitter: { card: "summary_large_image" },
};

export const viewport: Viewport = { themeColor: "#112241" };

export default function Racine({ children }: { children: ReactNode }) {
  return (
    <html lang="fr">
      <body>
        <a className="evitement" href="#contenu">
          Aller au contenu
        </a>
        <EnTete />
        <main id="contenu">{children}</main>
        <footer className="pied">
          <div className="cadre pied-in">
            <div>
              <Logo clair />
              <p>Du latin « ferō », porter : un langage qui porte Rust et Python ensemble.</p>
            </div>
            <nav aria-label="Pied de page">
              <Link href="/visite">Visite guidée</Link>
              <Link href="/docs/demarrer">Démarrer</Link>
              <Link href="/docs/expressions">Valeurs et opérateurs</Link>
              <Link href="/docs/grammaire">Grammaire</Link>
              <Link href="/exemples">Exemples</Link>
              <Link href="/atelier">Atelier</Link>
              <Link href="/console">Console</Link>
              <Link href="/docs/feuille-de-route">Feuille de route</Link>
              <a href={DEPOT}>Code source sur GitHub</a>
            </nav>
            <p>
              Créé par Winamou Florent, docteur ingénieur en génie logiciel.
              <br />
              NEXUS TECHNOLOGIES, 2026. Licence MIT.
            </p>
          </div>
        </footer>
      </body>
    </html>
  );
}
