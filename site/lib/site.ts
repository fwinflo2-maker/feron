export const ADRESSE = "https://sublime-lightseagreen-crow-93.hostingersite.com";

export const DEPOT = "https://github.com/fwinflo2-maker/feron";

export const VERSION = "0.5.0";

/** Page où télécharger Feron. */
export const TELECHARGEMENT = "/telecharger";

export const DOCS = [
  { groupe: "Démarrer", href: "/docs", titre: "Présentation" },
  { groupe: "Démarrer", href: "/docs/demarrer", titre: "Installer et démarrer" },
  { groupe: "Démarrer", href: "/docs/premier-projet", titre: "Un premier vrai projet" },
  { groupe: "Démarrer", href: "/docs/depuis-python", titre: "Venir de Python" },
  { groupe: "Démarrer", href: "/docs/faq", titre: "Questions fréquentes" },
  { groupe: "Les bases du langage", href: "/docs/expressions", titre: "Valeurs et opérateurs" },
  { groupe: "Les bases du langage", href: "/docs/textes", titre: "Textes et formats" },
  { groupe: "Les bases du langage", href: "/docs/instructions", titre: "Variables, choix et boucles" },
  { groupe: "Les bases du langage", href: "/docs/collections", titre: "Listes et dictionnaires" },
  { groupe: "Les bases du langage", href: "/docs/comprehensions", titre: "Tranches et compréhensions" },
  { groupe: "Les bases du langage", href: "/docs/fonctions", titre: "Fonctions" },
  { groupe: "Les bases du langage", href: "/docs/parametres", titre: "Paramètres et arguments" },
  { groupe: "Langage avancé", href: "/docs/classes", titre: "Classes et objets" },
  { groupe: "Langage avancé", href: "/docs/decorateurs", titre: "Décorateurs" },
  { groupe: "Langage avancé", href: "/docs/exceptions", titre: "Gérer les erreurs" },
  { groupe: "Langage avancé", href: "/docs/avec", titre: "Le bloc avec" },
  { groupe: "Langage avancé", href: "/docs/modules", titre: "Modules et paquets" },
  { groupe: "Langage avancé", href: "/docs/pourquoi", titre: "Expliquer, suivre, annuler" },
  { groupe: "Langage avancé", href: "/docs/asynchrone", titre: "Programmes asynchrones" },
  { groupe: "Modules et applications", href: "/docs/bibliotheque", titre: "Modules fournis avec Feron" },
  { groupe: "Modules et applications", href: "/docs/fichiers", titre: "Lire et écrire des fichiers" },
  { groupe: "Modules et applications", href: "/docs/feron-ui", titre: "Feron UI, applications graphiques" },
  { groupe: "Modules et applications", href: "/docs/ide", titre: "Feron IDE, écrire et dessiner" },
  { groupe: "Modules et applications", href: "/docs/concepteur", titre: "Dessiner une interface sans coder" },
  { groupe: "Modules et applications", href: "/docs/metier", titre: "Feron Métier, gestion et COBOL" },
  { groupe: "Bibliothèques Python", href: "/docs/python", titre: "Utiliser une bibliothèque" },
  { groupe: "Bibliothèques Python", href: "/docs/python-exemples", titre: "Choisir une bibliothèque" },
  { groupe: "Bibliothèques Python", href: "/docs/python-echanges", titre: "Échanges et limites" },
  { groupe: "Projets et outils", href: "/docs/projets", titre: "Créer un projet" },
  { groupe: "Projets et outils", href: "/docs/paquets", titre: "Partager un paquet Feron" },
  { groupe: "Projets et outils", href: "/docs/commandes", titre: "La commande feron" },
  { groupe: "Guides pratiques", href: "/docs/guides/donnees", titre: "Analyser des données" },
  { groupe: "Guides pratiques", href: "/docs/guides/graphiques", titre: "Tracer un graphique" },
  { groupe: "Guides pratiques", href: "/docs/guides/site-web", titre: "Créer un site web" },
  { groupe: "Guides pratiques", href: "/docs/guides/fichiers", titre: "Automatiser des fichiers" },
  { groupe: "Guides pratiques", href: "/docs/guides/base-de-donnees", titre: "Interroger une base de données" },
  { groupe: "Guides pratiques", href: "/docs/guides/apprentissage-automatique", titre: "Apprentissage automatique" },
  { groupe: "Guides pratiques", href: "/docs/guides/enseigner", titre: "Enseigner avec Feron" },
  { groupe: "Référence", href: "/docs/mots-cles", titre: "Mots-clés" },
  { groupe: "Référence", href: "/docs/operateurs", titre: "Opérateurs" },
  { groupe: "Référence", href: "/docs/fonctions-fournies", titre: "Fonctions fournies" },
  { groupe: "Référence", href: "/docs/erreurs", titre: "Lire une erreur" },
  { groupe: "Référence", href: "/docs/grammaire", titre: "Grammaire et limites" },
  { groupe: "Référence", href: "/docs/glossaire", titre: "Glossaire" },
  { groupe: "Le projet Feron", href: "/docs/architecture", titre: "Architecture" },
  { groupe: "Le projet Feron", href: "/docs/vision", titre: "Vision" },
  { groupe: "Le projet Feron", href: "/docs/mesures", titre: "Mesures" },
  { groupe: "Le projet Feron", href: "/docs/feuille-de-route", titre: "Feuille de route" },
  { groupe: "Le projet Feron", href: "/docs/version-0-5", titre: "La version 0.5 en détail" },
  { groupe: "Le projet Feron", href: "/docs/nouveautes", titre: "Notes de version" },
];

/** Version de l'archive pour les puces Apple : elle peut suivre avec un peu de retard. */
export const VERSION_MAC: string = "0.5.0";
const MAC = VERSION_MAC === VERSION ? "" : `, version ${VERSION_MAC}`;

/**
 * Fichiers de la version publiée. Le site les sert lui-même : scripts/versions.mjs
 * les place dans public/telechargements avant la construction, et refuse un
 * fichier dont l'empreinte n'est pas celle-ci.
 */
export const FICHIERS = [
  { id: "windows", systeme: "Windows", detail: "Installateur 64 bits", nom: `feron-${VERSION}-installateur-windows-x64.exe`, octets: 19953879, sha256: "1501eaeee84b47483dfdb32147a093322d412a36a1155c035776c890cf1c35d8" },
  { id: "windows-zip", systeme: "Windows", detail: "Archive, sans installateur", nom: `feron-${VERSION}-windows-x64.zip`, octets: 27201949, sha256: "7a99d6903edc42de98587ba96004ac8b36001852f77092c0cfdf65fd1ed2540e" },
  { id: "mac", systeme: "macOS", detail: `Puce Apple${MAC}`, nom: `feron-${VERSION_MAC}-macos-arm64.tar.gz`, octets: 24616601, sha256: "b0197752c1abc7647418b5c60fbc1b0489ebe490826f2246a56587e9e06ec66c", version: VERSION_MAC },
  { id: "mac-intel", systeme: "macOS", detail: "Processeur Intel", nom: `feron-${VERSION}-macos-x64.tar.gz`, octets: 24358491, sha256: "cf4a662c95ede978d8a036f86e7b77a518fdbea7fc0211ec5d2129e1c53a6262" },
  { id: "linux", systeme: "Linux", detail: "64 bits", nom: `feron-${VERSION}-linux-x64.tar.gz`, octets: 33232903, sha256: "b1546831c612163e2c34a7d43568d1fe597be744cd734f50213653afab93b493" },
  { id: "linux-arm", systeme: "Linux", detail: "ARM 64 bits", nom: `feron-${VERSION}-linux-arm64.tar.gz`, octets: 28917125, sha256: "c10574d324c9795faa90e2dd148f3ec9d37451725a4d8e80a9b8c12b5f34b1dc" },
].map((f) => ({
  ...f,
  /** Arrondi, en mégaoctets. */
  poids: Math.round(f.octets / 1e6),
  href: `/telechargements/${f.nom}`,
  origine: `${DEPOT}/releases/download/v${f.version ?? VERSION}/${f.nom}`,
}));

/** Nombre de phases dont la porte est atteinte, écrit en toutes lettres. */
export const phasesFaites = () => ["aucune", "une", "deux", "trois", "quatre"][PHASES.filter((p) => p.faite).length];

export const PHASES = [
  {
    nom: "Fondations",
    contenu: "Lecture du texte, vérification de la grammaire et console interactive.",
    porte: "Une expression simple s'évalue",
    faite: true,
  },
  {
    nom: "Cœur du langage",
    contenu: "Variables, conditions, boucles, fonctions, listes et dictionnaires.",
    porte: "Un programme complet s'exécute",
    faite: true,
  },
  {
    nom: "Classes, modules et Python",
    contenu: "Classes, modules, bibliothèques Python, conversion des valeurs et des erreurs.",
    porte: "NumPy est appelé depuis Feron",
    faite: true,
  },
  {
    nom: "Version 1",
    contenu: "Langage stabilisé, tests sur Windows, Linux et macOS, comparatif de vitesse.",
    porte: "Tous les critères de la version 1 sont remplis",
    faite: false,
  },
];

/** Écriture Feron, écriture Python, rôle. */
export const MOTS_CLES: [feron: string, python: string, role: string][] = [
  ["si / sinon si / sinon", "if / elif / else", "Choisir un bloc"],
  ["a si condition sinon b", "a if condition else b", "Choisir une valeur"],
  ["pour ... dans", "for ... in", "Parcourir une collection"],
  ["tant que", "while", "Répéter sous condition"],
  ["arrêter / continuer", "break / continue", "Quitter la boucle, passer au tour suivant"],
  ["fonction", "def / lambda", "Définir une fonction, avec ou sans nom"],
  ["retourner", "return", "Donner le résultat d'une fonction"],
  ["asynchrone fonction", "async def", "Définir une fonction asynchrone"],
  ["attendre", "await", "Attendre un résultat asynchrone"],
  ["classe", "class", "Définir une classe"],
  ["essayer / sauf / finalement", "try / except / finally", "Rattraper une erreur"],
  ["avec ... comme", "with ... as", "Ouvrir une ressource et la refermer"],
  ["importer ... comme", "import ... as", "Charger un module"],
  ["depuis ... importer", "from ... import", "Prendre des noms dans un module"],
  ["supprimer", "del", "Effacer une variable ou un élément"],
  ["toujours x = formule", "", "Garder une valeur à jour"],
  ["tout ou rien", "", "Annuler un bloc qui échoue"],
  ["pourquoi", "", "Expliquer d'où vient une valeur"],
  ["et / ou / non", "and / or / not", "Combiner des conditions"],
  ["dans", "in", "Tester une appartenance"],
  ["vrai / faux", "True / False", "Les deux booléens"],
  ["rien", "None", "L'absence de valeur"],
  ["rien", "pass", "Seul sur sa ligne : un bloc qui ne fait rien"],
];
