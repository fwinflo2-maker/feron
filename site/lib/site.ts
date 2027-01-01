export const ADRESSE = "https://sublime-lightseagreen-crow-93.hostingersite.com";

export const DEPOT = "https://github.com/fwinflo2-maker/feron";

export const VERSION = "0.16.1";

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
export const VERSION_MAC_INTEL: string = "0.16.1";
/** La même, pour les Mac à puce Apple. */
export const VERSION_MAC_APPLE: string = "0.16.1";
const APPLE = VERSION_MAC_APPLE === VERSION ? "" : `, version ${VERSION_MAC_APPLE}`;
const INTEL = VERSION_MAC_INTEL === VERSION ? "" : `, version ${VERSION_MAC_INTEL}`;

/**
 * Fichiers de la version publiée. Le site les sert lui-même : scripts/versions.mjs
 * les place dans public/telechargements avant la construction, et refuse un
 * fichier dont l'empreinte n'est pas celle-ci.
 */
export const FICHIERS = [
  { id: "windows", systeme: "Windows", detail: "Installateur 64 bits", nom: `feron-${VERSION}-installateur-windows-x64.exe`, octets: 21873800, sha256: "7714da328ff21a3f8bb8839f371b92aebe4c3d171e894d4c71c5093bfb7dc9cc" },
  { id: "windows-zip", systeme: "Windows", detail: "Archive, sans installateur", nom: `feron-${VERSION}-windows-x64.zip`, octets: 30098135, sha256: "96cdfcaae47183192e1fe1ded586b13141988c5a64d69a45eef6cc474021b564" },
  { id: "ide-leger", systeme: "Windows", detail: "Feron IDE léger, avec Feron compris", nom: `feron-ide-leger-${VERSION}-installateur-windows-x64.exe`, octets: 21873332, sha256: "370a7ea7178e7249a5aa686b2818fddf00b0ae70351f000ba7f156f61848ae30" },
  { id: "mac", systeme: "macOS", detail: `Puce Apple${APPLE}`, nom: `feron-${VERSION_MAC_APPLE}-macos-arm64.tar.gz`, octets: 27399665, sha256: "06408bbe88edf99c2f4467d5119d935a1fe4ce333328e6966093f866051bdbb6", version: VERSION_MAC_APPLE },
  { id: "mac-intel", systeme: "macOS", detail: `Processeur Intel${INTEL}`, nom: `feron-${VERSION_MAC_INTEL}-macos-x64.tar.gz`, octets: 27302560, sha256: "a97372948769876426dab4d9173ee89e8e6eb4067f0b1e60e4c9f1d5c17bcbb1", version: VERSION_MAC_INTEL },
  { id: "linux", systeme: "Linux", detail: "64 bits", nom: `feron-${VERSION}-linux-x64.tar.gz`, octets: 36223233, sha256: "fb5dbbe5542dc39762da6c5df4360211740f2424ea429e7b04ae35eff29c05f7" },
  { id: "linux-arm", systeme: "Linux", detail: "ARM 64 bits", nom: `feron-${VERSION}-linux-arm64.tar.gz`, octets: 31747562, sha256: "50d5b3c0b8fb1e0648d014a99e6fb5bf60ad34340b4030b2f254a9fcf5c8c386" },
].map((f) => ({
  ...f,
  /** Arrondi, en mégaoctets. */
  poids: Math.round(f.octets / 1e6),
  href: `/telechargements/${f.nom}`,
  origine: `${DEPOT}/releases/download/v${f.version ?? VERSION}/${f.nom}`,
}));

/** Version de Feron IDE pour les Mac à puce Apple : elle peut suivre avec un peu de retard. */
const IDE_MAC_APPLE: string = "0.16.1";

/**
 * Feron IDE complet : quelques centaines de mégaoctets par système. GitHub sert
 * ces fichiers, trop lourds pour être copiés à chaque construction du site.
 */
export const FICHIERS_IDE = [
  { id: "ide-windows", systeme: "Windows", detail: "64 bits", nom: `feron-ide-${VERSION}-installateur-windows-x64.exe`, octets: 179043617, sha256: "d25580ac127a196a69818cf78b1d27174ab9e31d810be8d43bdb5e0aa7daef6e" },
  { id: "ide-mac", systeme: "macOS", detail: `puce Apple${IDE_MAC_APPLE === VERSION ? "" : `, version ${IDE_MAC_APPLE}`}`, nom: `feron-ide-${IDE_MAC_APPLE}-macos-arm64.dmg`, octets: 286977902, sha256: "f0a2ba43b3c0fb441d0943d667a825d5cf131d7dabfc965ba771582a4ebc38e0", version: IDE_MAC_APPLE },
  { id: "ide-mac-intel", systeme: "macOS", detail: "processeur Intel", nom: `feron-ide-${VERSION}-macos-x64.dmg`, octets: 306834811, sha256: "c9b4faf1b9d7b56b69a12b0bc2dbdffa7f90540f4ec6effbbcd94d8f3423e120" },
  { id: "ide-linux", systeme: "Linux", detail: "64 bits", nom: `feron-ide-${VERSION}-linux-x64.tar.gz`, octets: 240152277, sha256: "9bd52e123249a42dd5a9a0a12636b990eb19bb9533d791c589068c2ea7021fb9" },
  { id: "ide-linux-arm", systeme: "Linux", detail: "ARM 64 bits", nom: `feron-ide-${VERSION}-linux-arm64.tar.gz`, octets: 232382284, sha256: "527d6c7857f7876278e88fc78527d4e38ed58446806d8c5753997a5382ef9eb6" },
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
