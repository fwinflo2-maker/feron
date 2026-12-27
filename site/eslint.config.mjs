// Règles de Next.js pour le site. L'outil s'installe dans l'essai sur GitHub
// (.github/workflows/apercu-site.yml) : il ne pèse pas sur la construction.
import next from "eslint-config-next/core-web-vitals";

const config = [
  ...next,
  {
    rules: {
      // Le texte est en français : ses apostrophes s'écrivent telles quelles.
      "react/no-unescaped-entities": "off",
      // Ce que seul le navigateur sait (système, écran) s'installe après le
      // premier rendu : à surveiller, pas à interdire.
      "react-hooks/set-state-in-effect": "warn",
    },
  },
  { ignores: [".next/**", "public/**", "next-env.d.ts"] },
];
export default config;
