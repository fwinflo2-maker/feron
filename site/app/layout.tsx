import "@fontsource-variable/montserrat/wght.css";
import "@fontsource-variable/open-sans/standard.css";
import "@fontsource-variable/jetbrains-mono/wght.css";
import "./globals.css";
import type { Metadata, Viewport } from "next";
import type { ReactNode } from "react";
import { EnTete } from "@/components/Cadre";
import { Invite } from "@/components/Invite";
import { Pied } from "@/components/Pied";
import { Plume } from "@/components/Plume";
import { ADRESSE } from "@/lib/site";

const DESCRIPTION =
  "Un langage de programmation en français qui explique ses résultats, avec Atlas pour les sites web et la 3D, un éditeur complet et les bibliothèques de sept langages.";

export const metadata: Metadata = {
  metadataBase: new URL(ADRESSE),
  title: { default: "Feron, programmer en français : calculs, sites, 3D et applications", template: "%s | Feron" },
  description: DESCRIPTION,
  // « ./ » : chaque page se déclare à sa propre adresse.
  alternates: { canonical: "./" },
  authors: [{ name: "Winamou Florent" }],
  creator: "Winamou Florent",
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
        <Invite />
        <Plume />
      </body>
    </html>
  );
}
