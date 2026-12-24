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
  "Feron associe une syntaxe française à son propre interpréteur, écrit en Rust. Un langage de programmation à essayer dans le navigateur, sans installation.";

export const metadata: Metadata = {
  metadataBase: new URL(ADRESSE),
  title: { default: "Feron, le français devient un langage de programmation", template: "%s | Feron" },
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
