// Règles de Next.js pour le site. L'outil s'installe dans l'essai sur GitHub
// (.github/workflows/apercu-site.yml) : il ne pèse pas sur la construction.
import next from "eslint-config-next/core-web-vitals";

const config = [...next, { ignores: [".next/**", "public/**", "next-env.d.ts"] }];
export default config;
