import "@fontsource-variable/montserrat/wght.css";
import "@fontsource-variable/open-sans/standard.css";
import "@fontsource-variable/jetbrains-mono/wght.css";
import "./globals.css";
import type { Metadata, Viewport } from "next";
import type { ReactNode } from "react";
import { EnTete } from "@/components/Cadre";
import { Pied } from "@/components/Pied";
import { Plume } from "@/components/Plume";
import { ADRESSE } from "@/lib/site";

const DESCRIPTION =
  "Un langage de programmation en français, écrit en Rust. Il explique ses résultats, tient ses règles et annule ce qui échoue. À essayer dans le navigateur.";

export const metadata: Metadata = {
  metadataBase: new URL(ADRESSE),
  title: { default: "Feron, le langage en français qui justifie ses résultats", template: "%s | Feron" },
  description: DESCRIPTION,
  // « ./ » : chaque page se déclare à sa propre adresse.
  alternates: { canonical: "./" },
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
        <Pied />
        <Plume />
      </body>
    </html>
  );
}
