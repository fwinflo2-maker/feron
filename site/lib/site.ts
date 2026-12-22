export const ADRESSE = "https://sublime-lightseagreen-crow-93.hostingersite.com";

export const DEPOT = "https://github.com/fwinflo2-maker/feron";

export const VERSION = "0.1.0";

export const DOCS = [
  { groupe: "Apprendre", href: "/docs", titre: "Présentation" },
  { groupe: "Apprendre", href: "/docs/demarrer", titre: "Démarrer" },
  { groupe: "Apprendre", href: "/docs/depuis-python", titre: "Venir de Python" },
  { groupe: "Apprendre", href: "/docs/faq", titre: "Questions fréquentes" },
  { groupe: "Référence", href: "/docs/expressions", titre: "Valeurs et opérateurs" },
  { groupe: "Référence", href: "/docs/mots-cles", titre: "Mots-clés" },
  { groupe: "Référence", href: "/docs/erreurs", titre: "Lire une erreur" },
  { groupe: "Référence", href: "/docs/grammaire", titre: "Grammaire" },
  { groupe: "Référence", href: "/docs/glossaire", titre: "Glossaire" },
  { groupe: "Projet", href: "/docs/architecture", titre: "Architecture" },
  { groupe: "Projet", href: "/docs/python", titre: "Pont Python" },
  { groupe: "Projet", href: "/docs/feuille-de-route", titre: "Feuille de route" },
  { groupe: "Projet", href: "/docs/nouveautes", titre: "Notes de version" },
];

export const PHASES = [
  {
    nom: "Fondations",
    contenu: "Lexer, parser, arbre syntaxique et console interactive.",
    porte: "Une expression simple s'évalue",
    faite: true,
  },
  {
    nom: "Cœur du langage",
    contenu: "Variables, conditions, boucles, fonctions, listes et dictionnaires.",
    porte: "Un programme complet s'exécute",
    faite: false,
  },
  {
    nom: "Pont Python",
    contenu: "Import de modules, appel de NumPy, conversion des types et des erreurs.",
    porte: "NumPy est appelé depuis Feron",
    faite: false,
  },
  {
    nom: "Version 1",
    contenu: "Messages d'erreur, tests sur Windows, Linux et macOS, documentation.",
    porte: "Tous les critères de la version 1 sont remplis",
    faite: false,
  },
];

export const MOTS_CLES: [string, string, string][] = [
  ["si / sinon si / sinon", "if / elif / else", "Phase 2"],
  ["pour ... dans", "for ... in", "Phase 2"],
  ["tant que", "while", "Phase 2"],
  ["arrêter / continuer", "break / continue", "Phase 2"],
  ["fonction", "def", "Phase 2"],
  ["retourner", "return", "Phase 2"],
  ["essayer / sauf", "try / except", "Phase 2"],
  ["importer ... comme", "import ... as", "Phase 3"],
  ["depuis", "from", "Phase 3"],
  ["vrai / faux / rien", "True / False / None", "Disponible"],
  ["et / ou / non", "and / or / not", "Disponible"],
  ["afficher", "print", "Disponible"],
];
