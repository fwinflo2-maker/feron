export const ADRESSE = "https://sublime-lightseagreen-crow-93.hostingersite.com";

export const DEPOT = "https://github.com/fwinflo2-maker/feron";

export const VERSION = "0.16.2";

/** Page où télécharger Feron. */
export const TELECHARGEMENT = "/telecharger";

export const DOCS = [
  { groupe: "Démarrer", href: "/docs", titre: "Présentation" },
  { groupe: "Démarrer", href: "/docs/demarrer", titre: "Installer et démarrer" },
  { groupe: "Démarrer", href: "/docs/premier-projet", titre: "Un premier vrai projet" },
  { groupe: "Démarrer", href: "/docs/comparaison", titre: "Feron et les autres langages" },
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
  { groupe: "Modules et applications", href: "/docs/dates", titre: "Dates et fuseaux horaires" },
  { groupe: "Modules et applications", href: "/docs/reseau", titre: "Le réseau" },
  { groupe: "Modules et applications", href: "/docs/parallele", titre: "Calculer sur plusieurs cœurs" },
  { groupe: "Modules et applications", href: "/docs/fichiers", titre: "Lire et écrire des fichiers" },
  { groupe: "Modules et applications", href: "/docs/feron-ui", titre: "Feron UI, applications graphiques" },
  { groupe: "Modules et applications", href: "/docs/atlas", titre: "Atlas, créer un site web" },
  { groupe: "Modules et applications", href: "/docs/ide", titre: "Feron IDE, écrire et dessiner" },
  { groupe: "Modules et applications", href: "/docs/concepteur", titre: "Dessiner une interface sans coder" },
  { groupe: "Modules et applications", href: "/docs/metier", titre: "Feron Métier, gestion et COBOL" },
  { groupe: "Modules et applications", href: "/docs/cobol", titre: "Fichiers COBOL" },
  { groupe: "Bibliothèques", href: "/docs/bibliotheques-approuvees", titre: "Bibliothèques pour Feron" },
  { groupe: "Bibliothèques", href: "/docs/bibliotheques-pas-a-pas", titre: "Installer, pas à pas" },
  { groupe: "Bibliothèques", href: "/docs/python", titre: "Utiliser une bibliothèque" },
  { groupe: "Bibliothèques", href: "/docs/python-exemples", titre: "Choisir une bibliothèque" },
  { groupe: "Bibliothèques", href: "/docs/python-echanges", titre: "Échanges et limites" },
  { groupe: "Bibliothèques", href: "/docs/autres-langages", titre: "Celles des autres langages" },
  { groupe: "Bibliothèques", href: "/docs/bibliotheques-fonctionnement", titre: "Comment ça marche" },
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
  { groupe: "Référence", href: "/docs/depuis-python", titre: "Venir de Python" },
  { groupe: "Référence", href: "/docs/glossaire", titre: "Glossaire" },
  { groupe: "Le projet Feron", href: "/docs/architecture", titre: "Architecture" },
  { groupe: "Le projet Feron", href: "/docs/vision", titre: "Vision" },
  { groupe: "Le projet Feron", href: "/docs/mesures", titre: "Mesures" },
  { groupe: "Le projet Feron", href: "/docs/feuille-de-route", titre: "Feuille de route" },
  { groupe: "Le projet Feron", href: "/docs/version-0-16", titre: "La version 0.16 en détail" },
  { groupe: "Le projet Feron", href: "/docs/version-0-15", titre: "La version 0.15 en détail" },
  { groupe: "Le projet Feron", href: "/docs/version-0-14", titre: "La version 0.14 en détail" },
  { groupe: "Le projet Feron", href: "/docs/version-0-13", titre: "La version 0.13 en détail" },
  { groupe: "Le projet Feron", href: "/docs/version-0-12", titre: "La version 0.12 en détail" },
  { groupe: "Le projet Feron", href: "/docs/version-0-11", titre: "La version 0.11 en détail" },
  { groupe: "Le projet Feron", href: "/docs/version-0-9", titre: "La version 0.9 en détail" },
  { groupe: "Le projet Feron", href: "/docs/version-0-8", titre: "La version 0.8 en détail" },
  { groupe: "Le projet Feron", href: "/docs/version-0-7", titre: "La version 0.7 en détail" },
  { groupe: "Le projet Feron", href: "/docs/version-0-6", titre: "La version 0.6 en détail" },
  { groupe: "Le projet Feron", href: "/docs/nouveautes", titre: "Notes de version" },
];

/** Version de l'archive pour les Mac à processeur Intel : elle peut suivre avec un peu de retard. */
export const VERSION_MAC_INTEL: string = "0.16.2";
/** La même, pour les Mac à puce Apple. */
export const VERSION_MAC_APPLE: string = "0.16.2";
const APPLE = VERSION_MAC_APPLE === VERSION ? "" : `, version ${VERSION_MAC_APPLE}`;
const INTEL = VERSION_MAC_INTEL === VERSION ? "" : `, version ${VERSION_MAC_INTEL}`;

/**
 * Fichiers de la version publiée. Le site les sert lui-même : scripts/versions.mjs
 * les place dans public/telechargements avant la construction, et refuse un
 * fichier dont l'empreinte n'est pas celle-ci.
 */
export const FICHIERS = [
  { id: "windows", systeme: "Windows", detail: "Installateur 64 bits", nom: `feron-${VERSION}-installateur-windows-x64.exe`, octets: 21878026, sha256: "96a3bd93b9b688622e24ad07c5c2e0a2f90a220fc61e3090496a468cddb689f1" },
  { id: "windows-zip", systeme: "Windows", detail: "Archive, sans installateur", nom: `feron-${VERSION}-windows-x64.zip`, octets: 30099297, sha256: "7437b39b61121b7290f4159fc9cd83275f60e2328cf65360d82a5a442443a703" },
  { id: "ide-leger", systeme: "Windows", detail: "Feron IDE léger, avec Feron compris", nom: `feron-ide-leger-${VERSION}-installateur-windows-x64.exe`, octets: 21877558, sha256: "c68d637c12ed79e3e99ee97ee6c8cde8e428c581f628ebc5e94cea925ed60cf7" },
  { id: "mac", systeme: "macOS", detail: `Puce Apple${APPLE}`, nom: `feron-${VERSION_MAC_APPLE}-macos-arm64.tar.gz`, octets: 27397197, sha256: "cf9ebaa51682c208a54657329e037d25583aeb768e49c4b4d8253db9c90dbfe9", version: VERSION_MAC_APPLE },
  { id: "mac-intel", systeme: "macOS", detail: `Processeur Intel${INTEL}`, nom: `feron-${VERSION_MAC_INTEL}-macos-x64.tar.gz`, octets: 27287113, sha256: "56a6aac5a5d7df35872a692fe6a0881ef3f7b31a8e7f7aaa847b1f422536f8ff", version: VERSION_MAC_INTEL },
  { id: "linux", systeme: "Linux", detail: "64 bits", nom: `feron-${VERSION}-linux-x64.tar.gz`, octets: 36212421, sha256: "1076f7228dc7c7b0074a6bd9c9e544588093971de44374a0893d6076f6da29ae" },
  { id: "linux-arm", systeme: "Linux", detail: "ARM 64 bits", nom: `feron-${VERSION}-linux-arm64.tar.gz`, octets: 31736969, sha256: "ef2c475a4547f1a0c10a7058ef350c4779577a7964217ef99ab65e426e5aa597" },
].map((f) => ({
  ...f,
  /** Arrondi, en mégaoctets. */
  poids: Math.round(f.octets / 1e6),
  href: `/telechargements/${f.nom}`,
  origine: `${DEPOT}/releases/download/v${f.version ?? VERSION}/${f.nom}`,
}));

/** Version de Feron IDE pour les Mac à puce Apple : elle peut suivre avec un peu de retard. */
const IDE_MAC_APPLE: string = "0.16.2";

/**
 * Feron IDE complet : quelques centaines de mégaoctets par système. GitHub sert
 * ces fichiers, trop lourds pour être copiés à chaque construction du site.
 */
export const FICHIERS_IDE = [
  { id: "ide-windows", systeme: "Windows", detail: "64 bits", nom: `feron-ide-${VERSION}-installateur-windows-x64.exe`, octets: 179043834, sha256: "827c1b3ea7fa338d797d7cd1f6d4bc6fbb8e001f4f577d771665e39c34c9fc62" },
  { id: "ide-mac", systeme: "macOS", detail: `puce Apple${IDE_MAC_APPLE === VERSION ? "" : `, version ${IDE_MAC_APPLE}`}`, nom: `feron-ide-${IDE_MAC_APPLE}-macos-arm64.dmg`, octets: 295684639, sha256: "f3a77047edf1c043aed384cff595c55cc75a098395e2e3ff8640ae846aa8047c", version: IDE_MAC_APPLE },
  { id: "ide-mac-intel", systeme: "macOS", detail: "processeur Intel", nom: `feron-ide-${VERSION}-macos-x64.dmg`, octets: 306745507, sha256: "a7d62bfac8931fd5c89bde5ae5c03ee1faba3891a596594a535604564574fc84" },
  { id: "ide-linux", systeme: "Linux", detail: "64 bits", nom: `feron-ide-${VERSION}-linux-x64.tar.gz`, octets: 240151462, sha256: "27528e36259c476969785ca8ca692cc1f85f98b09e48c802d7f0c3a4a4062a33" },
  { id: "ide-linux-arm", systeme: "Linux", detail: "ARM 64 bits", nom: `feron-ide-${VERSION}-linux-arm64.tar.gz`, octets: 232382175, sha256: "d260d2295cd04daba9baf09969a5ca6478242795cd96ce1d3b70ad68c56a3404" },
].map((f) => ({ ...f, poids: Math.round(f.octets / 1e6), href: `${DEPOT}/releases/download/v${f.version ?? VERSION}/${f.nom}` }));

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
