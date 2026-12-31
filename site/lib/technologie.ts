/**
 * L'état réel de chaque chantier. Une ambition reste « à l'étude » tant que rien
 * n'est écrit ; elle ne devient « opérationnelle » qu'une fois publiée et testée.
 */
export type Etat = "operationnel" | "developpement" | "etude" | "non-planifie";

export const ETATS: Record<Etat, { nom: string; sens: string }> = {
  operationnel: { nom: "Opérationnel", sens: "Publié et testé. Vous pouvez vous en servir aujourd'hui." },
  developpement: { nom: "En développement", sens: "Une partie fonctionne, parfois pas encore dans la version à télécharger." },
  etude: { nom: "À l'étude", sens: "Une direction. Rien n'est utilisable." },
  "non-planifie": { nom: "Non planifié", sens: "Écarté pour l'instant, et dit clairement." },
};

type Axe = {
  id: string;
  nom: string;
  etat: Etat;
  /** Ce que Feron fait aujourd'hui, limites comprises. */
  present: string;
  /** Ce qui manque ou ce qui est visé, avec son propre état. */
  suite: { etat: Etat; texte: string }[];
  lien?: { href: string; titre: string };
};

export const AXES: Axe[] = [
  {
    id: "moteur",
    nom: "Moteur d'exécution",
    etat: "operationnel",
    present:
      "Un interpréteur propre à Feron, écrit en Rust, sans bibliothèque externe. Il lit le texte, construit un arbre, range chaque variable à sa place, puis traduit les fonctions et les boucles en opérations avant de les exécuter. Le même code tourne sur ordinateur et dans le navigateur.",
    suite: [{ etat: "etude", texte: "D'autres parties du langage traduites en opérations, si les mesures le justifient." }],
    lien: { href: "/docs/architecture", titre: "Lire l'architecture" },
  },
  {
    id: "performance",
    nom: "Performance",
    etat: "developpement",
    present:
      "Feron démarre plus vite que Python. Depuis la 0.5.0, les boucles vont sept fois plus vite et les appels de fonction presque trois. Les objets et les matrices restent à améliorer. Chaque programme de mesure est publié avec son résultat, favorable ou non.",
    suite: [{ etat: "operationnel", texte: "Un relevé à chaque version, sous Linux, Windows et macOS." }, { etat: "etude", texte: "Accélérer les objets et les matrices." }],
    lien: { href: "/docs/mesures", titre: "Voir les mesures" },
  },
  {
    id: "compilation",
    nom: "Compilation",
    etat: "etude",
    present: "Aucun exécutable n'est produit : un programme s'exécute dès qu'il est lu. Depuis la 0.6.0, ses fonctions et ses boucles sont d'abord traduites en un code intermédiaire, gardé en mémoire.",
    suite: [
      { etat: "non-planifie", texte: "Produire un exécutable, ou compiler pendant l'exécution. À reconsidérer selon les mesures." },
    ],
  },
  {
    id: "memoire",
    nom: "Gestion de la mémoire",
    etat: "operationnel",
    present:
      "Une valeur est libérée dès que plus rien ne la désigne. La taille d'un texte ou d'une liste est vérifiée avant de les créer. Deux objets qui se désignent l'un l'autre sont retrouvés et libérés pendant l'exécution.",
    suite: [{ etat: "etude", texte: "Libérer aussi un cercle qui passe par un objet Python." }],
  },
  {
    id: "typage",
    nom: "Typage",
    etat: "operationnel",
    present:
      "Les types sont vérifiés pendant l'exécution, sans conversion cachée : un texte et un nombre ne s'additionnent pas, un booléen n'est pas un nombre. Un type écrit dans le programme informe le lecteur ; `feron verifier --types` le contrôle, à titre expérimental.",
    suite: [
      { etat: "developpement", texte: "Contrôler les types écrits avant l'exécution, contenu des listes et des dictionnaires compris, sans obliger à tout annoter. `feron verifier --types` le fait pour les cas certains." },
    ],
    lien: { href: "/docs/expressions", titre: "Les valeurs et leurs types" },
  },
  {
    id: "concurrence",
    nom: "Concurrence et parallélisme",
    etat: "developpement",
    present:
      "Un programme exécute une instruction à la fois ; depuis la 0.6.0, le module `parallèle` répartit un calcul sur plusieurs cœurs, à titre expérimental. Les fonctions asynchrones existent, mais c'est Python qui les orchestre.",
    suite: [
      { etat: "etude", texte: "Des tâches propres à Feron qui dialoguent entre elles." },
    ],
    lien: { href: "/docs/asynchrone", titre: "Les programmes asynchrones" },
  },
  {
    id: "securite",
    nom: "Sécurité",
    etat: "operationnel",
    present:
      "Le compilateur Rust refuse tout code « unsafe » dans le noyau. Une boucle d'appels sans fin ou une valeur démesurée donne une erreur, pas un plantage : 90 000 programmes tirés au hasard le vérifient à chaque série de tests. Ajouter un paquet n'exécute rien de ce qu'il contient.",
    suite: [
      { etat: "etude", texte: "Signer l'installateur Windows, qui affiche encore un avertissement." },
      { etat: "developpement", texte: "Limiter le nombre de tours d'un programme et lui refuser fichiers et Python. Expérimental, et insuffisant contre un programme malveillant." },
      { etat: "non-planifie", texte: "Isoler vraiment un programme : lancé sur votre ordinateur, il a les mêmes droits que vous." },
    ],
  },
  {
    id: "bibliotheques",
    nom: "Bibliothèques natives",
    etat: "operationnel",
    present:
      "Des modules en français, compris dans Feron : fichiers, données (JSON et CSV), dates, ensembles, textes, hasard, maths et d'autres. Aucun ne démarre Python.",
    suite: [
      { etat: "developpement", texte: "Huit bibliothèques expérimentales, dont un client et un service web. Ces deux-là emploient encore Python." },
      { etat: "operationnel", texte: "Un module réseau qui ne démarre pas Python, depuis la 0.6.0. Il peut encore changer." },
    ],
    lien: { href: "/docs/bibliotheque", titre: "Les modules de Feron" },
  },
  {
    id: "web",
    nom: "Web",
    etat: "developpement",
    present:
      "Atlas, un cadre web et son moteur, écrits en Rust et en Feron : pages par fichiers, composants vivants, formulaires, sessions, pages gardées et scènes 3D. Il est compris dans Feron depuis la 0.14.0, et ses essais tournent sous trois systèmes.",
    suite: [
      { etat: "etude", texte: "Les fichiers envoyés par un formulaire, les WebSockets, HTTPS sans serveur devant et les modèles 3D glTF." },
    ],
    lien: { href: "/atlas", titre: "Voir Atlas" },
  },
  {
    id: "langages",
    nom: "Autres langages",
    etat: "developpement",
    present:
      "Un programme importe les bibliothèques de Python, JavaScript, Java, PHP, Ruby, C# et C avec la même écriture. Chaque langage tourne dans son propre programme, lancé au premier import.",
    suite: [
      { etat: "etude", texte: "Prendre aussi les dépendances d'une bibliothèque Maven ou NuGet." },
    ],
    lien: { href: "/docs/autres-langages", titre: "Importer depuis un autre langage" },
  },
  {
    id: "ecosysteme",
    nom: "Écosystème de développement",
    etat: "developpement",
    present:
      "La commande feron crée un projet, installe ses bibliothèques, partage des paquets et cherche les erreurs avant l'exécution. Elle met aussi le code en forme, lance les tests et sert un débogueur aux éditeurs.",
    suite: [
      { etat: "developpement", texte: "Une extension VS Code, publiée en préversion et essayée sous Windows, Linux et macOS." },
    ],
    lien: { href: "/construire#outils", titre: "La feuille de route des outils" },
  },
];

type Outil = { nom: string; etat: Etat; present: string };

/** Ce qu'un développeur trouve aujourd'hui, outil par outil. */
export const OUTILS: Outil[] = [
  { nom: "Gestion des projets", etat: "operationnel", present: "`feron nouveau` crée le dossier, `feron installer` y range les bibliothèques" },
  { nom: "Recherche d'erreurs", etat: "operationnel", present: "`feron verifier` lit tout un projet sans l'exécuter et ne signale que ce qui est certain" },
  { nom: "Gestionnaire de paquets", etat: "operationnel", present: "`feron paquet` crée, ajoute, met à jour et retire, depuis un dossier, un dépôt Git ou le catalogue" },
  { nom: "Bibliothèques natives", etat: "operationnel", present: "Fichiers, données, dates, textes, ensembles, réseau et calcul sur plusieurs cœurs ; ces deux derniers peuvent encore changer" },
  { nom: "Coloration du code", etat: "operationnel", present: "Sur ce site, dans Feron IDE et dans VS Code, comparée sur tous les exemples du site" },
  { nom: "Extension VS Code", etat: "developpement", present: "Sur la place de marché, en préversion ; essayée dans VS Code sous Windows, Linux et macOS" },
  { nom: "Serveur de langage (LSP)", etat: "operationnel", present: "`feron serveur`, depuis la 0.5.0" },
  { nom: "Autocomplétion", etat: "operationnel", present: "Mots, noms du projet, membres d'un module ou d'un objet ; dans Feron IDE et dans VS Code" },
  { nom: "Mise en forme automatique", etat: "operationnel", present: "`feron formater`, depuis la 0.5.0" },
  { nom: "Lancement des tests", etat: "operationnel", present: "`feron tester`, depuis la 0.5.0" },
  { nom: "Feron IDE", etat: "operationnel", present: "Écrire, dessiner, exécuter, déboguer et garder ses versions dans une fenêtre. Une édition complète sous Windows, macOS et Linux ; une édition légère sous Windows, qui dessine" },
  { nom: "Sites web", etat: "developpement", present: "`feron atlas` crée, montre pendant l'écriture, essaie et sert un site" },
  { nom: "Débogueur", etat: "operationnel", present: "Points d'arrêt, pas à pas et variables, dans Feron IDE et dans VS Code ; essayé sur des applications en plusieurs fichiers" },
];

type Etape = { nom: string; etat: Etat; raison: string; contenu: string; critere: string };

/** Dans l'ordre : chaque étape sert dès qu'elle est finie, et prépare la suivante. */
export const ETAPES: Etape[] = [
  {
    nom: "Voir",
    etat: "operationnel",
    raison: "On lit son code toute la journée. C'est aussi l'étape la plus courte.",
    contenu:
      "Une extension VS Code : couleurs, retrait automatique, commentaires, extraits de code et un bouton pour exécuter le fichier.",
    critere: "Tous les exemples du site s'affichent dans VS Code avec les mêmes familles de couleurs que sur le site.",
  },
  {
    nom: "Être prévenu",
    etat: "operationnel",
    raison: "Une faute vue pendant l'écriture ne coûte presque rien.",
    contenu:
      "Un serveur de langage, lancé par la commande `feron`, qui souligne les erreurs de syntaxe et celles de `feron verifier`. Le protocole LSP le rend utilisable dans d'autres éditeurs.",
    critere: "Le message et la position sont les mêmes dans l'éditeur et dans le terminal.",
  },
  {
    nom: "Être aidé",
    etat: "operationnel",
    raison: "Compléter « énumérer » évite aussi de chercher ses accents sur le clavier.",
    contenu:
      "Autocomplétion des mots, des fonctions, des modules et des noms du projet ; aide au survol ; aller à la définition.",
    critere: "Un mot tapé sans accent propose le bon mot de Feron.",
  },
  {
    nom: "Mettre en forme",
    etat: "operationnel",
    raison: "Une présentation unique met fin aux discussions sur les espaces.",
    contenu: "Une commande qui range les espaces et les lignes, sans toucher aux commentaires.",
    critere: "Appliquée deux fois, elle ne change plus rien, et le programme garde le même arbre.",
  },
  {
    nom: "Partager",
    etat: "operationnel",
    raison: "Les paquets existent ; encore faut-il les trouver et retrouver la même version partout.",
    contenu: "Un catalogue public de paquets, des versions compatibles et un module natif pour le réseau.",
    critere: "Un projet s'installe à l'identique sur deux ordinateurs.",
  },
  {
    nom: "Déboguer",
    etat: "operationnel",
    raison: "Le chantier le plus long. Le débogueur est publié et sert dans Feron IDE et dans VS Code ; il est essayé sur trois applications en plusieurs fichiers.",
    contenu: "Points d'arrêt, pas à pas et valeurs des variables dans l'éditeur, avec le protocole DAP.",
    critere: "Suivre un programme en plusieurs fichiers sans y ajouter un seul `afficher`.",
  },
];
