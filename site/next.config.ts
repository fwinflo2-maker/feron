import type { NextConfig } from "next";

const config: NextConfig = {
  poweredByHeader: false,
  // Un package-lock.json existe parfois plus haut : la racine est ce dossier.
  turbopack: { root: import.meta.dirname },
  async redirects() {
    // L'adresse de cette page avant la sortie de la 0.5.0.
    return [{ source: "/docs/prochaine-version", destination: "/docs/version-0-5", permanent: true }];
  },
  async headers() {
    return [
      {
        source: "/:path*",
        headers: [
          { key: "X-Content-Type-Options", value: "nosniff" },
          { key: "Referrer-Policy", value: "strict-origin-when-cross-origin" },
          { key: "X-Frame-Options", value: "SAMEORIGIN" },
          // Le navigateur ne reviendra plus en HTTP, même si on le lui demande.
          { key: "Strict-Transport-Security", value: "max-age=31536000" },
        ],
      },
      {
        // Le nom contient la version : ce contenu ne change jamais.
        source: "/telechargements/:nom",
        headers: [
          { key: "Cache-Control", value: "public, max-age=31536000, immutable" },
          { key: "Content-Disposition", value: "attachment" },
        ],
      },
      {
        // Sans cette ligne, Next annonce les pages valables un an pour les caches
        // partagés : l'un d'eux pourrait montrer longtemps une ancienne version.
        // Les fichiers de _next/ portent une empreinte et gardent leur durée longue.
        source: "/((?!_next/|.*\\.).*)",
        headers: [{ key: "Cache-Control", value: "public, max-age=0, must-revalidate" }],
      },
    ];
  },
};

export default config;
