export const ADRESSE = "https://sublime-lightseagreen-crow-93.hostingersite.com";

export const DEPOT = "https://github.com/fwinflo2-maker/feron";

export const VERSION = "0.4.0";

/**
 * Page où télécharger les exécutables. Tant qu'elle n'est pas définie, le site
 * explique seulement comment compiler Feron.
 */
export const TELECHARGEMENT: string | undefined = `${DEPOT}/releases/latest`;

export const DOCS = [
  { groupe: "Apprendre", href: "/docs", titre: "Présentation" },
  { groupe: "Apprendre", href: "/docs/demarrer", titre: "Installer et démarrer" },
  { groupe: "Apprendre", href: "/docs/premier-projet", titre: "Un premier vrai projet" },
  { groupe: "Apprendre", href: "/docs/depuis-python", titre: "Venir de Python" },
  { groupe: "Apprendre", href: "/docs/faq", titre: "Questions fréquentes" },
  { groupe: "Langage", href: "/docs/expressions", titre: "Valeurs et opérateurs" },
  { groupe: "Langage", href: "/docs/textes", titre: "Textes et formats" },
  { groupe: "Langage", href: "/docs/instructions", titre: "Variables, choix et boucles" },
  { groupe: "Langage", href: "/docs/collections", titre: "Listes et dictionnaires" },
  { groupe: "Langage", href: "/docs/comprehensions", titre: "Tranches et compréhensions" },
  { groupe: "Langage", href: "/docs/fonctions", titre: "Fonctions" },
  { groupe: "Langage", href: "/docs/parametres", titre: "Paramètres et arguments" },
  { groupe: "Langage", href: "/docs/classes", titre: "Classes et objets" },
  { groupe: "Langage", href: "/docs/decorateurs", titre: "Décorateurs" },
  { groupe: "Langage", href: "/docs/exceptions", titre: "Gérer les erreurs" },
  { groupe: "Langage", href: "/docs/avec", titre: "Le bloc avec" },
  { groupe: "Langage", href: "/docs/modules", titre: "Modules et paquets" },
  { groupe: "Langage", href: "/docs/bibliotheque", titre: "Modules fournis avec Feron" },
  { groupe: "Langage", href: "/docs/pourquoi", titre: "Expliquer, suivre, annuler" },
  { groupe: "Bibliothèques Python", href: "/docs/python", titre: "Utiliser une bibliothèque" },
  { groupe: "Bibliothèques Python", href: "/docs/python-exemples", titre: "Choisir une bibliothèque" },
  { groupe: "Bibliothèques Python", href: "/docs/python-echanges", titre: "Échanges et limites" },
  { groupe: "Bibliothèques Python", href: "/docs/fichiers", titre: "Lire et écrire des fichiers" },
  { groupe: "Bibliothèques Python", href: "/docs/asynchrone", titre: "Programmes asynchrones" },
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
  { groupe: "Le projet Feron", href: "/docs/nouveautes", titre: "Notes de version" },
];

/** Version des archives Mac : elle peut suivre avec un peu de retard. */
export const VERSION_MAC: string = "0.3.0";
const MAC = VERSION_MAC === VERSION ? "" : `, version ${VERSION_MAC}`;

/** Fichiers de la version publiée ; `poids` est arrondi, en mégaoctets. */
export const FICHIERS = [
  { id: "windows", systeme: "Windows", detail: "Installateur 64 bits", nom: `feron-${VERSION}-installateur-windows-x64.exe`, poids: 19 },
  { id: "windows-zip", systeme: "Windows", detail: "Archive, sans installateur", nom: `feron-${VERSION}-windows-x64.zip`, poids: 26 },
  { id: "mac", systeme: "macOS", detail: `Puce Apple${MAC}`, nom: `feron-${VERSION_MAC}-macos-arm64.tar.gz`, poids: 24, version: VERSION_MAC },
  { id: "mac-intel", systeme: "macOS", detail: `Processeur Intel${MAC}`, nom: `feron-${VERSION_MAC}-macos-x64.tar.gz`, poids: 23, version: VERSION_MAC },
  { id: "linux", systeme: "Linux", detail: "64 bits", nom: `feron-${VERSION}-linux-x64.tar.gz`, poids: 32 },
  { id: "linux-arm", systeme: "Linux", detail: "ARM 64 bits", nom: `feron-${VERSION}-linux-arm64.tar.gz`, poids: 28 },
].map((f) => ({ ...f, href: `${DEPOT}/releases/download/v${f.version ?? VERSION}/${f.nom}` }));

/**
 * Les cinq générations : une direction, pas un bilan. Seule la première est en
 * cours ; les phases ci-dessous en donnent le détail.
 */
export const GENERATIONS = [
  {
    nom: "Consolidation",
    titre: "Un langage sur lequel compter.",
    texte: "Stabiliser la syntaxe, atteindre la version 1 et publier des mesures que chacun peut refaire.",
    critere: "Un programme écrit pour la version 1 fonctionne encore dans les suivantes.",
    encours: true,
  },
  {
    nom: "Autonomie",
    titre: "Moins de dépendances.",
    texte: "Compléter la bibliothèque de Feron : après les fichiers, les dates et les paquets, le réseau.",
    critere: "Lire un fichier ou interroger un service web sans démarrer Python.",
    encours: false,
  },
  {
    nom: "Innovation",
    titre: "Un moteur qui va plus loin.",
    texte: "Compiler les programmes, vérifier les types, exécuter plusieurs tâches à la fois, expliquer d'où vient un résultat.",
    critere: "Un gain mesuré et publié sur chacun de ces points.",
    encours: false,
  },
  {
    nom: "Écosystème",
    titre: "Un langage que d'autres construisent.",
    texte: "Extensions pour les éditeurs, débogueur, paquets partagés, contributions de tous les pays.",
    critere: "Des projets utiles, maintenus par d'autres que l'auteur du langage.",
    encours: false,
  },
  {
    nom: "Compétition internationale",
    titre: "Se mesurer aux langages établis.",
    texte: "Choisir des domaines précis, y comparer Feron aux meilleurs et montrer les résultats, bons ou mauvais.",
    critere: "Au moins un domaine où choisir Feron se justifie par des chiffres.",
    encours: false,
  },
];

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
