/**
 * L'état réel de chaque chantier. Une ambition reste « à l'étude » tant que rien
 * n'est écrit ; elle ne devient « opérationnelle » qu'une fois publiée et testée.
 */
export type Etat = "operationnel" | "developpement" | "etude" | "non-planifie";

export const ETATS: Record<Etat, { nom: string; sens: string }> = {
  operationnel: { nom: "Opérationnel", sens: "Publié et testé. Vous pouvez vous en servir aujourd'hui." },
  developpement: { nom: "En développement", sens: "Une partie fonctionne. Le travail continue." },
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
      "Un interpréteur propre à Feron, écrit en Rust, sans bibliothèque externe. Il lit le texte, construit un arbre, range chaque variable à sa place avant de commencer, puis parcourt l'arbre. Le même code tourne sur ordinateur et dans le navigateur.",
    suite: [{ etat: "etude", texte: "Un code intermédiaire, plus compact que l'arbre et plus rapide à parcourir." }],
    lien: { href: "/docs/architecture", titre: "Lire l'architecture" },
  },
  {
    id: "performance",
    nom: "Performance",
    etat: "developpement",
    present:
      "Feron démarre plus vite que Python et passe devant sur une longue boucle. Les appels de fonction, les textes et les grandes quantités d'objets restent à améliorer. Chaque programme de mesure est publié avec son résultat, favorable ou non.",
    suite: [{ etat: "developpement", texte: "Refaire le relevé à chaque version, puis l'étendre à Linux et macOS." }],
    lien: { href: "/docs/mesures", titre: "Voir les mesures" },
  },
  {
    id: "compilation",
    nom: "Compilation",
    etat: "etude",
    present: "Rien n'est compilé : un programme s'exécute dès qu'il est lu, sans attente ni fichier produit.",
    suite: [
      { etat: "etude", texte: "Compiler vers le code intermédiaire, première étape indispensable." },
      { etat: "non-planifie", texte: "Produire un exécutable, ou compiler pendant l'exécution. À reconsidérer après cette étape." },
    ],
  },
  {
    id: "memoire",
    nom: "Gestion de la mémoire",
    etat: "operationnel",
    present:
      "Une valeur est libérée dès que plus rien ne la désigne, sans passe de nettoyage. La taille d'un texte ou d'une liste est vérifiée avant de les créer. Deux objets qui se désignent l'un l'autre, eux, restent en mémoire jusqu'à la fin du programme.",
    suite: [{ etat: "etude", texte: "Libérer aussi ces objets qui se désignent entre eux, pendant l'exécution." }],
  },
  {
    id: "typage",
    nom: "Typage",
    etat: "operationnel",
    present:
      "Les types sont vérifiés pendant l'exécution, sans conversion cachée : un texte et un nombre ne s'additionnent pas, un booléen n'est pas un nombre. Un type écrit dans le programme informe le lecteur ; Feron ne le contrôle pas encore.",
    suite: [{ etat: "etude", texte: "Contrôler les types écrits avant l'exécution, sans obliger à tout annoter." }],
    lien: { href: "/docs/expressions", titre: "Les valeurs et leurs types" },
  },
  {
    id: "concurrence",
    nom: "Concurrence et parallélisme",
    etat: "etude",
    present:
      "Le moteur exécute une instruction à la fois, sur un seul cœur. Les fonctions asynchrones existent, mais c'est Python qui les orchestre.",
    suite: [{ etat: "etude", texte: "Des tâches propres à Feron, puis une répartition sur plusieurs cœurs." }],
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
      { etat: "non-planifie", texte: "Isoler un programme : lancé sur votre ordinateur, il a les mêmes droits que vous." },
    ],
  },
  {
    id: "bibliotheques",
    nom: "Bibliothèques natives",
    etat: "operationnel",
    present:
      "Cinq modules en français, compris dans Feron : fichiers, données (JSON et CSV), dates, hasard et maths. Aucun ne démarre Python.",
    suite: [{ etat: "etude", texte: "Un module pour le réseau. D'ici là, il faut une bibliothèque Python." }],
    lien: { href: "/docs/bibliotheque", titre: "Les modules de Feron" },
  },
  {
    id: "ecosysteme",
    nom: "Écosystème de développement",
    etat: "developpement",
    present:
      "La commande feron crée un projet, installe ses bibliothèques, partage des paquets et cherche les erreurs avant l'exécution. Il n'y a encore ni extension d'éditeur, ni débogueur.",
    suite: [{ etat: "etude", texte: "Coloration dans VS Code, serveur de langage, mise en forme, débogueur, dans cet ordre." }],
    lien: { href: "/construire#outils", titre: "La feuille de route des outils" },
  },
];

type Outil = { nom: string; etat: Etat; present: string };

/** Ce qu'un développeur trouve aujourd'hui, outil par outil. */
export const OUTILS: Outil[] = [
  { nom: "Gestion des projets", etat: "operationnel", present: "`feron nouveau` crée le dossier, `feron installer` y range les bibliothèques" },
  { nom: "Recherche d'erreurs", etat: "operationnel", present: "`feron verifier` lit tout un projet sans l'exécuter et ne signale que ce qui est certain" },
  { nom: "Gestionnaire de paquets", etat: "developpement", present: "`feron paquet` crée, ajoute et retire, depuis un dossier ou un dépôt Git ; aucun catalogue" },
  { nom: "Bibliothèques natives", etat: "developpement", present: "Cinq modules ; le réseau manque" },
  { nom: "Coloration du code", etat: "developpement", present: "Sur ce site seulement ; aucun éditeur ne connaît encore Feron" },
  { nom: "Extension VS Code", etat: "etude", present: "Aucune" },
  { nom: "Serveur de langage (LSP)", etat: "etude", present: "Aucun, mais `feron verifier` contient déjà l'analyse dont il aura besoin" },
  { nom: "Autocomplétion", etat: "etude", present: "Aucune" },
  { nom: "Mise en forme automatique", etat: "etude", present: "Aucune" },
  { nom: "Débogueur", etat: "etude", present: "Pas de pas à pas ; `pourquoi` explique déjà d'où vient une valeur" },
];

type Etape = { nom: string; raison: string; contenu: string; critere: string };

/** Dans l'ordre : chaque étape sert dès qu'elle est finie, et prépare la suivante. */
export const ETAPES: Etape[] = [
  {
    nom: "Voir",
    raison: "On lit son code toute la journée. C'est aussi l'étape la plus courte.",
    contenu:
      "Une extension VS Code : couleurs, retrait automatique, commentaires, extraits de code et un bouton pour exécuter le fichier.",
    critere: "Tous les exemples du site s'affichent dans VS Code avec les couleurs du site.",
  },
  {
    nom: "Être prévenu",
    raison: "Une faute vue pendant l'écriture ne coûte presque rien.",
    contenu:
      "Un serveur de langage, lancé par la commande `feron`, qui souligne les erreurs de syntaxe et celles de `feron verifier`. Le protocole LSP le rend utilisable dans d'autres éditeurs.",
    critere: "Le message et la position sont les mêmes dans l'éditeur et dans le terminal.",
  },
  {
    nom: "Être aidé",
    raison: "Compléter « énumérer » évite aussi de chercher ses accents sur le clavier.",
    contenu:
      "Autocomplétion des mots, des fonctions, des modules et des noms du projet ; aide au survol ; aller à la définition.",
    critere: "Un mot tapé sans accent propose le bon mot de Feron.",
  },
  {
    nom: "Mettre en forme",
    raison: "Une présentation unique met fin aux discussions sur les espaces.",
    contenu: "Une commande qui range les espaces et les lignes. L'arbre actuel oublie les commentaires : il faut d'abord les conserver.",
    critere: "Appliquée deux fois, elle ne change plus rien, et le programme garde le même arbre.",
  },
  {
    nom: "Partager",
    raison: "Les paquets existent ; encore faut-il les trouver et retrouver la même version partout.",
    contenu: "Un catalogue public de paquets, des versions compatibles et un module natif pour le réseau.",
    critere: "Un projet s'installe à l'identique sur deux ordinateurs.",
  },
  {
    nom: "Déboguer",
    raison: "Le chantier le plus long. En attendant, `pourquoi` répond à une partie du besoin.",
    contenu: "Points d'arrêt, pas à pas et valeurs des variables dans l'éditeur, avec le protocole DAP.",
    critere: "Suivre un programme en plusieurs fichiers sans y ajouter un seul `afficher`.",
  },
];
