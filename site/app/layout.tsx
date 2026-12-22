import "@fontsource-variable/montserrat/wght.css";
import "@fontsource-variable/open-sans/standard.css";
import "@fontsource-variable/jetbrains-mono/wght.css";
import "./globals.css";
import type { Metadata, Viewport } from "next";
import type { ReactNode } from "react";
import { EnTete } from "@/components/Cadre";
import { Pied } from "@/components/Pied";
import { ADRESSE } from "@/lib/site";

const DESCRIPTION =
  "Feron est un langage de programmation à la syntaxe proche de Python, avec des mots-clés français. À essayer dans le navigateur, sans installation.";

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
        <Pied />
      </body>
    </html>
  );
}
