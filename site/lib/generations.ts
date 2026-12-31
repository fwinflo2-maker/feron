import { DEPOT } from "./site";

/**
 * Les cinq générations, source unique de l'accueil et de la feuille de route.
 *
 * `disponible` : dans la version publiée. `developpement` : écrit et testé dans
 * le dépôt, mais pas publié. `avenir` : pas commencé. Un état ne monte que si
 * les critères le permettent ; les preuves sont dans docs/FEUILLE_DE_ROUTE.md.
 */
export type Statut = "encours" | "partiel" | "avenir" | "recherche" | "termine" | "bloque";

export const STATUTS: Record<Statut, { nom: string; sens: string }> = {
  encours: { nom: "En cours", sens: "Le travail avance en ce moment." },
  partiel: { nom: "Partiellement réalisé", sens: "Une partie sert déjà. Le but n'est pas atteint." },
  recherche: { nom: "En recherche", sens: "Des essais existent. La voie reste à confirmer." },
  avenir: { nom: "À venir", sens: "L'objectif est fixé. Rien n'a commencé." },
  termine: { nom: "Terminé", sens: "Tous les critères sont remplis." },
  bloque: { nom: "Bloqué", sens: "Un obstacle précis empêche d'avancer." },
};

export type Avancee = "rempli" | "partie" | "manque";
export const AVANCEES: Record<Avancee, string> = { rempli: "Rempli", partie: "En partie", manque: "Pas encore" };

type Point = { texte: string; version?: string; lien?: string };
type Critere = { texte: string; etat: Avancee; constat: string };

export type Generation = {
  id: string;
  nom: string;
  titre: string;
  texte: string;
  statut: Statut;
  /** Pourquoi cet état et pas un autre. */
  raison: string;
  vision: string;
  disponible: Point[];
  developpement: Point[];
  avenir: Point[];
  difficultes: string;
  criteres: Critere[];
};

export const GENERATIONS: Generation[] = [
  {
    id: "consolidation",
    nom: "Consolidation",
    titre: "Un langage sur lequel compter.",
    texte: "Stabiliser les fondations, garantir la compatibilité et préparer la version 1 avec des tests et des mesures que chacun peut refaire.",
    statut: "encours",
    raison: "La syntaxe est gelée depuis la 0.14.0 et neuf critères sur douze sont remplis. Les trois autres demandent la version 1, des certificats payants et un lecteur qui refasse les mesures.",
    vision: "Un programme écrit pour la version 1 doit fonctionner dans toutes les versions 1.x. Tout le reste s'appuie sur cette promesse.",
    disponible: [
      { texte: "Variables, fonctions, classes, modules et erreurs", version: "0.3.0", lien: "/docs/grammaire" },
      { texte: "`feron verifier` trouve des erreurs sans exécuter le programme", version: "0.4.0", lien: "/docs/commandes" },
      { texte: "Un vocabulaire revu mot par mot : `renvoyer`, `rattraper`, `x est un Livre`. Les anciens mots marchent toujours", version: "0.5.0", lien: "/docs/version-0-5" },
      { texte: "Un modèle objet complet : attributs déclarés, visibilité vérifiée, interfaces", version: "0.5.0", lien: "/docs/version-0-5" },
      { texte: "Les objets qui se désignent entre eux, libérés pendant l'exécution : un programme qui dure ne grossit plus à cause d'eux", version: "0.5.0" },
      { texte: "Les programmes livrés avec la 0.3.0 et la 0.4.0, relancés à chaque vérification sans les retoucher", version: "0.5.0" },
      { texte: "Un programme d'essai pour chaque règle de la grammaire", version: "0.5.0" },
      { texte: "Des programmes abîmés au hasard, pour vérifier que rien ne fait planter l'interpréteur", version: "0.5.0" },
      { texte: "Une politique de compatibilité écrite : ce que garantit une version, et comment une fonction est retirée", version: "0.5.0" },
      { texte: "De grands entiers, jusqu'à environ 301 000 chiffres : le résultat d'un calcul ne dépend plus de la présence de Python", version: "0.7.0", lien: "/docs/version-0-7" },
      { texte: "Vingt-six programmes comparés à Python, avec leur code et les résultats bruts, à froid et à chaud", version: "0.13.0", lien: "/docs/mesures" },
      { texte: "La syntaxe gelée : une écriture stable ne change plus, et un essai le vérifie choix par choix", version: "0.14.0", lien: "/docs/version-0-14" },
      { texte: "`énumération` et `selon` : une liste fermée de valeurs, et un choix qui signale les cas oubliés", version: "0.14.0", lien: "/docs/version-0-14" },
      { texte: "`x à défaut y`, `premier, *reste = liste` et `{**réglages, \"taille\": 12}`", version: "0.14.0", lien: "/docs/version-0-14" },
      { texte: "Chaque version comparée à la précédente : mêmes réponses, et temps mesurés sur la même machine", version: "0.14.0" },
    ],
    developpement: [],
    avenir: [
      { texte: "La version 1, quand la syntaxe gelée aura servi plusieurs mois sans correction" },
      { texte: "Des programmes anciens venus d'autres personnes, pas seulement ceux du dépôt" },
    ],
    difficultes: "Un seul mainteneur porte le projet. La signature des programmes Windows et macOS est bloquée : elle demande des certificats payants.",
    criteres: [
      { texte: "La grammaire fondamentale est stable et ses règles sont documentées", etat: "rempli", constat: "Publiée et gelée depuis la 0.14.0. Ce qui reste expérimental est nommé." },
      { texte: "Les changements incompatibles prévus sont terminés", etat: "rempli", constat: "Le dernier est dans la 0.14.0 : une valeur de départ est refaite à chaque appel." },
      { texte: "La syntaxe est gelée pendant la préparation finale de la version 1", etat: "rempli", constat: "Depuis la 0.14.0. Un essai refuse la disparition d'un seul choix gelé." },
      { texte: "Chaque règle du langage a son test de conformité", etat: "rempli", constat: "Chaque règle de la page Grammaire a son essai, et la grammaire ne change plus." },
      { texte: "Les fonctions de base donnent le bon résultat sur Windows, Linux et macOS", etat: "rempli", constat: "Vérifié sur les trois systèmes, NumPy compris." },
      { texte: "Des tests de non-régression comparent chaque version à la précédente", etat: "rempli", constat: "Les programmes de toutes les versions depuis la 0.3.0 sont relancés, et les réponses de deux versions sont comparées." },
      { texte: "Un programme valide pour Feron 1.x continue de fonctionner dans les versions ultérieures 1.x, conformément à la politique de compatibilité du langage", etat: "partie", constat: "La politique est écrite et des programmes anciens la vérifient. La version 1 n'existe pas encore." },
      { texte: "La documentation dit la même chose que le langage", etat: "rempli", constat: "À chaque changement, les programmes des pages sont exécutés, et leurs commandes et leurs liens contrôlés." },
      { texte: "L'installation réussit partout, sans avertissement", etat: "partie", constat: "Windows, Linux et macOS ont leurs fichiers ; les signatures manquent." },
      { texte: "Chacun peut vérifier une version publiée", etat: "rempli", constat: "Sommes de contrôle et liste des composants accompagnent chaque version depuis la 0.5.0." },
      { texte: "Les mesures se refont ailleurs", etat: "partie", constat: "Le script est public et tourne sur deux machines de GitHub, sous Linux et sous Windows. Personne d'autre ne l'a encore refait." },
      { texte: "Les limites connues sont écrites", etat: "rempli", constat: "Voir « Venir de Python » et « Échanges et limites »." },
    ],
  },
  {
    id: "autonomie",
    nom: "Autonomie",
    titre: "Moins de dépendances, plus de maîtrise.",
    texte: "Fichiers, données, dates et réseau se passent déjà de Python.",
    statut: "termine",
    raison: "Les cinq critères sont remplis. Les programmes asynchrones et SQLite passent encore par Python, et c'est annoncé.",
    vision: "Feron doit répondre seul aux besoins courants. Les bibliothèques Python restent un choix, jamais une obligation.",
    disponible: [
      { texte: "Fichiers, JSON, CSV, dates, hasard et maths, sans Python", version: "0.4.0", lien: "/docs/bibliotheque" },
      { texte: "Des paquets écrits en Feron, pris dans un dossier ou un dépôt Git", version: "0.4.0", lien: "/docs/paquets" },
      { texte: "Les bibliothèques Python, quand un programme les demande", version: "0.3.0", lien: "/docs/python" },
      { texte: "Un client web, un service web et une base SQLite écrits en Feron. Tous trois emploient encore la bibliothèque standard de Python", version: "0.5.0" },
      { texte: "Feron UI, un moteur d'interfaces sans dépendance. Prototype essayé sous Windows seulement, pas encore avec des personnes aveugles", version: "0.5.0", lien: "/docs/version-0-5" },
      { texte: "Des nombres décimaux exacts et un module pour l'argent et les traitements par lots", version: "0.5.0", lien: "/docs/version-0-5" },
      { texte: "Validation, journal et lignes de commande : trois bibliothèques expérimentales", version: "0.5.0" },
      { texte: "Les dates avec l'heure, les durées, les chemins de fichiers, les ensembles et le tri des mots accentués, sans Python", version: "0.5.0", lien: "/docs/version-0-5" },
      { texte: "Les arguments et les variables d'environnement, lus sans Python", version: "0.5.0" },
      { texte: "Un fichier de verrou, pour retrouver partout les mêmes paquets", version: "0.5.0" },
      { texte: "Un module réseau qui ne démarre pas Python : demandes et téléchargements en HTTP et HTTPS, petit serveur. HTTPS est essayé sous Windows, Linux et macOS", version: "0.6.0", lien: "/docs/bibliotheque" },
      { texte: "Les fichiers en octets et les fuseaux horaires", version: "0.6.0", lien: "/docs/bibliotheque" },
      { texte: "Les fichiers d'un programme COBOL, lus à partir de leur description. Aucun fichier d'un vrai ordinateur IBM n'a été essayé", version: "0.6.0", lien: "/docs/metier" },
      { texte: "`REDEFINES` dans le module `cobol` : une même zone lue de plusieurs façons", version: "0.8.0", lien: "/docs/version-0-8" },
      { texte: "Atlas : un cadre web et son moteur en Rust, sans Node ni Python", version: "0.14.0", lien: "/atlas" },
    ],
    developpement: [],
    avenir: [
      { texte: "Des essais du réseau et des fuseaux par des personnes, sur leur propre Mac" },
    ],
    difficultes: "Une adresse en https demande du chiffrement, et le noyau de Feron n'a aucune dépendance. HTTPS vit donc dans un paquet séparé, qui emploie le chiffrement du système.",
    criteres: [
      { texte: "Fichiers, JSON, CSV, dates, hasard et maths marchent sans Python", etat: "rempli", constat: "Publié et testé dans la 0.4.0." },
      { texte: "Un programme interroge un service web sans démarrer Python", etat: "rempli", constat: "Demandes et téléchargements en HTTP et HTTPS, essayés sous Windows, Linux et macOS, sans Python sur la machine." },
      { texte: "Textes, dates et fichiers couvrent les besoins courants", etat: "rempli", constat: "Une série de besoins courants est programmée et essayée sur les trois systèmes, sans Python." },
      { texte: "Un projet s'installe à l'identique sur deux ordinateurs", etat: "rempli", constat: "Le même projet, installé par trois machines de GitHub sous trois systèmes, donne les mêmes empreintes." },
      { texte: "Chaque recours à Python est annoncé", etat: "rempli", constat: "La liste est dans la page Technologie." },
    ],
  },
  {
    id: "innovation",
    nom: "Innovation",
    titre: "Un moteur qui repousse ses limites.",
    texte: "Expliquer un résultat, suivre une formule, annuler une opération : dans le langage, et dans la syntaxe gelée.",
    statut: "partiel",
    raison: "Cinq critères sur six sont remplis. Le dernier demande des programmes écrits par trois auteurs différents.",
    vision: "Rendre un programme plus facile à comprendre et plus sûr, par le langage lui-même et non par un outil ajouté.",
    disponible: [
      { texte: "`pourquoi` explique d'où vient une valeur", version: "0.4.0", lien: "/docs/pourquoi" },
      { texte: "`toujours` garde une formule à jour", version: "0.4.0", lien: "/docs/pourquoi" },
      { texte: "`tout ou rien` rétablit la mémoire du programme si le bloc échoue", version: "0.4.0", lien: "/docs/pourquoi" },
      { texte: "Des contrats : `exige` avant un calcul, `garantit` après", version: "0.5.0" },
      { texte: "Le contrôle des types écrits, avant l'exécution et pour les seuls cas certains", version: "0.5.0" },
      { texte: "L'enregistrement d'une exécution, pour la rejouer à l'identique", version: "0.5.0" },
      { texte: "Une exécution limitée en nombre de tours et en mémoire. Ce n'est pas une protection contre un programme malveillant", version: "0.5.0" },
      { texte: "Un module pour répartir un calcul sur plusieurs cœurs. Chaque tâche travaille sur une copie de ses données ; elle ne peut pas employer Python", version: "0.6.0", lien: "/docs/bibliotheque" },
      { texte: "Un code intermédiaire, plus compact que l'arbre parcouru avant lui, pour les fonctions et les boucles", version: "0.6.0" },
      { texte: "`pourquoi` montre les dernières parts d'une somme, et `tout ou rien` remet ce que Python a changé dans une valeur de Feron", version: "0.7.0", lien: "/docs/version-0-7" },
      { texte: "`modifie total` : une fonction change une variable du programme, sans objet ni dictionnaire. Expérimental", version: "0.8.0", lien: "/docs/version-0-8" },
      { texte: "Les types des éléments d'une liste ou d'un dictionnaire, contrôlés avant l'exécution, ajouts compris", version: "0.14.0", lien: "/docs/version-0-14" },
      { texte: "Des appels de fonction deux fois plus rapides que dans la 0.5.0", version: "0.14.0", lien: "/docs/mesures" },
      { texte: "Des scènes 3D pour le web, décrites en Feron", version: "0.14.0", lien: "/atlas" },
      { texte: "`parce que` : un résultat porte sa justification, son auteur et sa règle", version: "0.15.0", lien: "/docs/pourquoi" },
      { texte: "`toujours` ne refait que les formules dont une donnée a changé", version: "0.15.0", lien: "/docs/pourquoi" },
      { texte: "`tout ou rien` jusque dans SQLite, PostgreSQL, MariaDB et MySQL", version: "0.15.0", lien: "/docs/pourquoi" },
    ],
    developpement: [],
    avenir: [
      { texte: "Des tâches qui dialoguent entre elles. Aujourd'hui, Python orchestre les fonctions asynchrones" },
    ],
    difficultes: "Le moteur partage ses valeurs sur un seul fil : une tâche reçoit donc une copie, ce qui a un prix pour les grandes listes. Un code intermédiaire doit donner exactement les mêmes résultats que l'arbre, erreurs comprises.",
    criteres: [
      { texte: "`pourquoi`, `toujours` et `tout ou rien` sont publiés, testés, avec leurs limites écrites", etat: "rempli", constat: "Depuis la 0.4.0." },
      { texte: "Leur écriture fait partie de la syntaxe gelée pour la version 1", etat: "rempli", constat: "Les trois sont dans la syntaxe gelée de la 0.14.0." },
      { texte: "Un type écrit et faux est signalé avant l'exécution, éléments de liste compris", etat: "rempli", constat: "Listes et dictionnaires compris, ajouts compris, pour les cas certains." },
      { texte: "Le code intermédiaire divise par deux le temps de trois programmes, ou il est abandonné", etat: "rempli", constat: "Mesuré contre la 0.5.0, sur la même machine de GitHub : 7 fois plus vite sur les boucles, 2,3 sur les nombres premiers et 2,8 sur les appels de fonction." },
      { texte: "Deux calculs avancent sur deux cœurs sans abîmer leurs données", etat: "rempli", constat: "Chaque tâche reçoit sa copie. Mille passages simultanés donnent toujours le même résultat, sur trois systèmes." },
      { texte: "Chaque nouveauté sert dans trois programmes d'auteurs différents", etat: "manque", constat: "Aucun retour extérieur à ce jour." },
    ],
  },
  {
    id: "ecosysteme",
    nom: "Écosystème",
    titre: "Un langage que chacun peut faire grandir.",
    texte: "Construire les outils, les bibliothèques et les règles qui permettront à d'autres de participer.",
    statut: "encours",
    raison: "Les outils sont publiés, l'extension VS Code comprise. Personne d'autre que son créateur n'a encore contribué au dépôt.",
    vision: "Un langage dure quand d'autres que son auteur peuvent l'employer, le corriger et l'étendre.",
    disponible: [
      { texte: "La commande `feron` : créer, exécuter, vérifier, installer", version: "0.4.0", lien: "/docs/commandes" },
      { texte: "Le partage de paquets", version: "0.4.0", lien: "/docs/paquets" },
      { texte: "Le code du langage, de ses tests et du site", lien: DEPOT },
      { texte: "Un serveur de langage : erreurs, complétion, définitions, renommage", version: "0.5.0" },
      { texte: "Un débogueur : points d'arrêt, pas à pas, variables, et `pourquoi` pendant l'arrêt. Essayé dans VS Code", version: "0.5.0", lien: "/docs/version-0-5" },
      { texte: "Un outil qui montre où un programme passe son temps, `feron profiler`", version: "0.5.0" },
      { texte: "La mise en forme et le lancement des tests, avec `feron formater` et `feron tester`", version: "0.5.0" },
      { texte: "Le guide de contribution, le code de conduite et le modèle pour proposer une évolution", version: "0.5.0" },
      { texte: "Sept applications, dont une de gestion avec des fenêtres, qui servent d'exemples et d'essais", version: "0.5.0" },
      { texte: "Feron IDE, sous Windows : écrire, exécuter, déboguer, et dessiner une interface en glissant ses éléments", version: "0.6.0", lien: "/docs/ide" },
      { texte: "Des commandes pour voir, mettre à jour et retirer les bibliothèques d'un projet, et une aide pour chaque commande", version: "0.7.0", lien: "/docs/commandes" },
      { texte: "Feron IDE : un terminal, les versions du projet avec Git, plusieurs curseurs, et son propre installateur", version: "0.8.0", lien: "/docs/ide" },
      { texte: "Dans l'éditeur, renommer un nom dans tous les fichiers du projet", version: "0.8.0", lien: "/docs/version-0-8" },
      { texte: "Au débogueur, changer la valeur d'une variable pendant un arrêt", version: "0.8.0", lien: "/docs/version-0-8" },
      { texte: "Un catalogue : un paquet écrit en Feron s'ajoute par son nom, sans son adresse", version: "0.8.0", lien: "/docs/paquets" },
      { texte: "Dans l'éditeur, renommer une méthode, un attribut ou un champ dans tout le projet, héritage compris", version: "0.9.0", lien: "/docs/version-0-9" },
      { texte: "Feron IDE : replier un bloc, voir les fichiers changés, changer de branche Git", version: "0.9.0", lien: "/docs/ide" },
      { texte: "Feron IDE : redimensionner un élément du dessin à la souris, et retrouver ses projets récents", version: "0.10.0", lien: "/docs/version-0-10" },
      { texte: "Une extension VS Code qui se sert de ces outils, sur la place de marché depuis le 25 décembre 2026", version: "0.8.0" },
      { texte: "Dans l'éditeur, les membres d'un objet proposés d'après sa classe", version: "0.11.0", lien: "/docs/version-0-11" },
      { texte: "Mettre à jour les paquets d'un projet avec une commande", version: "0.11.0", lien: "/docs/paquets" },
      { texte: "Feron IDE : un assistant propose la suite du programme pendant la frappe", version: "0.12.0", lien: "/docs/version-0-12" },
      { texte: "Feron IDE : poser les éléments d'une fenêtre où l'on veut, à la souris", version: "0.13.0", lien: "/docs/version-0-13" },
      { texte: "Les bibliothèques de JavaScript, Java, PHP, Ruby, C# et C, importées et installées comme celles de Python", version: "0.14.0", lien: "/docs/autres-langages" },
      { texte: "Feron IDE sur la base ouverte de VS Code, avec les extensions d'Open VSX, sous Windows, macOS et Linux", version: "0.14.0", lien: "/docs/ide" },
      { texte: "Huit sites d'exemple pour Atlas, dont trois en 3D", version: "0.14.0", lien: "/atlas" },
    ],
    developpement: [],
    avenir: [
      { texte: "L'emploi quotidien de l'extension VS Code et de son débogueur" },
    ],
    difficultes: "Un paquet a les mêmes droits que le programme qui l'emploie, et rien ne signe son auteur. Des extensions branchées dans le moteur demanderaient des règles de sécurité : elles restent à l'étude.",
    criteres: [
      { texte: "Mise en forme, tests et serveur de langage sont publiés", etat: "rempli", constat: "Depuis la 0.5.0." },
      { texte: "L'extension s'installe et sert chaque jour dans VS Code", etat: "partie", constat: "Installée et essayée dans VS Code 1.151, sous Windows, Linux et macOS : 17 essais. Publiée en préversion. Pas encore employée chaque jour par d'autres." },
      { texte: "Un débogueur suit un programme en plusieurs fichiers", etat: "rempli", constat: "Il s'arrête aussi dans les modules. Essayé sur trois applications du dépôt et dans VS Code." },
      { texte: "Les bibliothèques officielles servent dans trois programmes d'auteurs différents", etat: "manque", constat: "Seules des applications du dépôt de Feron les emploient." },
      { texte: "Les règles pour contribuer et proposer une évolution sont publiques", etat: "rempli", constat: "Elles sont dans le dépôt." },
      { texte: "Des projets utiles sont maintenus par d'autres que l'auteur du langage", etat: "manque", constat: "Aucun connu à ce jour." },
    ],
  },
  {
    id: "competition",
    nom: "Compétition internationale",
    titre: "Se mesurer par les résultats.",
    texte: "Comparer Feron aux langages établis sur des domaines précis, et publier des preuves que chacun peut refaire.",
    statut: "encours",
    raison: "Cinq critères sur six sont remplis. Sur des factures, les chiffres justifient Feron ; il manque une autre personne pour les retrouver.",
    vision: "Savoir où Feron est bon, où il doit progresser et où il ne faut pas le choisir. Un résultat défavorable se publie comme les autres.",
    disponible: [
      { texte: "Vingt-six programmes comparés à Python, avec leur code, à froid et à chaud", version: "0.13.0", lien: "/docs/mesures" },
      { texte: "Trente essais par programme, avec la dispersion et la mémoire, sous Linux et Windows", version: "0.13.0", lien: "/docs/mesures" },
      { texte: "La comparaison avec le moteur du début du chantier, sur les mêmes machines", version: "0.13.0", lien: "/docs/mesures" },
      { texte: "Un outil qui compare deux versions de Feron et refuse des réponses différentes", version: "0.5.0" },
      { texte: "Le banc sous macOS, et lancé à chaque version publiée", version: "0.14.0", lien: "/docs/mesures" },
      { texte: "Un vrai travail de gestion comparé : 5 000 factures, leur justesse et leur explication", version: "0.14.0", lien: "/docs/mesures" },
    ],
    developpement: [],
    avenir: [
      { texte: "Le même relevé sur l'ordinateur d'autres personnes" },
      { texte: "Un vrai travail d'automatisation, le domaine visé en premier" },
      { texte: "L'aide apportée par les messages d'erreur, mesurée avec des débutants" },
      { texte: "Java, Go, C++ et Rust, comparés à part : ils compilent, Feron non" },
    ],
    difficultes: "Sur 26 programmes mesurés le 31 décembre 2026 par GitHub Actions sous Linux, à froid, Feron passe devant Python 3.13 pour 12 programmes, Python pour 8, et les deux se valent pour 6. À chaud, sans le démarrage, Python passe devant pour 14 programmes sur 25. Python garde l'avantage sur les appels de fonction, les objets, les matrices, les listes et la lecture de fichier.",
    criteres: [
      { texte: "Les programmes, le script et les résultats bruts sont publics", etat: "rempli", constat: "Pour les vingt-six programmes du banc, avec leur code dans le dépôt." },
      { texte: "Les résultats défavorables sont publiés", etat: "rempli", constat: "Ils sont dans le même tableau que les autres." },
      { texte: "Le relevé couvre trois systèmes et plusieurs ordinateurs", etat: "rempli", constat: "Trois machines GitHub Actions : Linux, Windows et macOS." },
      { texte: "Chaque version est mesurée de la même façon", etat: "rempli", constat: "Le banc tourne à chaque envoi sur une branche de développement et sur chaque étiquette de version publiée. Les chiffres de chaque version sont joints à sa page de version." },
      { texte: "Un domaine précis est comparé sur des programmes réels", etat: "rempli", constat: "La facturation : temps, justesse au centime et explication d'un montant, contre deux versions en Python." },
      { texte: "Dans un domaine au moins, les chiffres justifient de choisir Feron, et une autre personne les a retrouvés", etat: "partie", constat: "Sur 5 000 factures, Feron n'en a aucune fausse et va plus vite que les deux versions en Python, sous trois systèmes. Personne d'autre ne l'a encore refait." },
    ],
  },
];

/** Ce qu'il faut avant de déclarer une génération terminée. */
export const PASSAGES = [
  ["Consolidation", "Rien", "Ses douze critères ouvrent la version 1."],
  ["Autonomie", "La politique de compatibilité", "Un module fourni ne doit plus changer une fois adopté."],
  ["Innovation", "La version 0.5, avec ses programmes anciens et son ramasseur de mémoire", "Sans eux, remplacer le moteur risque de casser des programmes sans qu'on le voie."],
  ["Écosystème", "La version 1", "On ne demande pas à d'autres de bâtir sur un langage qui change."],
  ["Compétition internationale", "La version 1 et des mesures sur trois systèmes", "Comparer un langage encore mouvant ne prouve rien de durable."],
];

/** Politique de compatibilité, résumée ; le texte complet est dans docs/PUBLICATION.md. */
export const COMPATIBILITE = {
  avant: [
    "La grammaire fondamentale est stabilisée, et chaque règle est documentée.",
    "Les changements incompatibles prévus sont terminés.",
    "La syntaxe est gelée pendant la préparation finale. On ne corrige plus que des défauts.",
    "Des tests de conformité et de non-régression valident chaque fonction.",
  ],
  promesse: "Un programme valide pour Feron 1.x continue de fonctionner dans les versions ultérieures 1.x, conformément à la politique de compatibilité du langage.",
  apres: [
    "Une version 1.x peut ajouter, jamais casser.",
    "Un changement incompatible attend une version majeure : 2.0, par exemple.",
    "Une fonction dépréciée est annoncée, avec son remplacement et la façon de migrer.",
    "Le numéro dit ce qui change : majeur pour une rupture, mineur pour un ajout, correctif pour une réparation.",
  ],
};

/** Trois exigences qui valent pour chaque génération, plutôt qu'une sixième. */
export const EXIGENCES = [
  ["Fiabilité et sûreté", "Code « unsafe » interdit dans le noyau, tailles et profondeurs limitées, 90 000 programmes tirés au hasard", "Signer les paquets ; libérer un cercle qui passe par Python"],
  ["Portabilité", "Tests sur Windows, Linux et macOS ; le même moteur dans le navigateur", "Signer les programmes"],
  ["Qualité et reproductibilité", "Fabrication automatique, exemples du site exécutés, mesures publiées avec leurs données", "Faire refaire les mesures par d'autres"],
];

const preuve = (version: string, chemin: string) => `${DEPOT}/blob/v${version}/${chemin}`;

/** Une ligne par version publiée. Les 0.1.0 et 0.2.0 n'ont pas d'étiquette : aucun lien vers leur code. */
export const VERSIONS: { version: string; generations: string; apport: string; tests?: { titre: string; href: string }[] }[] = [
  {
    version: "0.15.0",
    generations: "Innovation",
    apport: "Des résultats justifiés avec `parce que`, des formules qui ne refont que le nécessaire, des blocs protégés jusque dans la base de données",
    tests: [
      { titre: "les trois instructions", href: preuve("0.15.0", "feron/tests/piliers.rs") },
      { titre: "les bases de données", href: preuve("0.15.0", "bibliotheques/tests/test_bases.fe") },
    ],
  },
  {
    version: "0.14.0",
    generations: "Les cinq",
    apport: "Atlas et ses scènes 3D, Feron IDE sur trois systèmes, bibliothèques de six autres langages, syntaxe gelée, appels plus rapides",
    tests: [
      { titre: "la syntaxe gelée", href: preuve("0.14.0", "feron/tests/gel.rs") },
      { titre: "les autres langages", href: preuve("0.14.0", "feron/tests/langages.rs") },
      { titre: "les sites Atlas", href: "https://github.com/fwinflo2-maker/atlas/blob/main/tests/site.rs" },
    ],
  },
  {
    version: "0.13.0",
    generations: "Écosystème",
    apport: "Dans Feron IDE, un élément du dessin reste où la souris le lâche",
    tests: [{ titre: "le placement libre", href: preuve("0.13.0", "feron/src/ide/essais.rs") }],
  },
  {
    version: "0.12.0",
    generations: "Écosystème",
    apport: "Dans Feron IDE, un assistant complète le code pendant la frappe",
    tests: [{ titre: "la complétion dans l'IDE", href: preuve("0.12.0", "feron/src/ide/essais.rs") }],
  },
  {
    version: "0.11.0",
    generations: "Écosystème",
    apport: "Membres d'un objet proposés pendant la frappe, mise à jour des paquets, plusieurs clients pour un service réseau",
    tests: [
      { titre: "la complétion", href: preuve("0.11.0", "feron/tests/serveur.rs") },
      { titre: "les paquets", href: preuve("0.11.0", "feron/tests/outils.rs") },
      { titre: "le débogueur", href: preuve("0.11.0", "feron/tests/deboguer.rs") },
    ],
  },
  {
    version: "0.10.0",
    generations: "Écosystème",
    apport: "Dessin de Feron IDE refait, tailles à la souris, projets récents ; `renvoyer`, `rattraper` et `enfin` stables",
    tests: [
      { titre: "l'IDE", href: preuve("0.10.0", "feron/src/ide/essais.rs") },
      { titre: "les tailles à la souris", href: preuve("0.10.0", "feron/ecran/tests/moteur.rs") },
    ],
  },
  {
    version: "0.9.0",
    generations: "Écosystème",
    apport: "Renommage des membres d'une classe dans tout un projet, repli des blocs et branches Git dans Feron IDE",
    tests: [
      { titre: "le renommage des membres", href: preuve("0.9.0", "feron/src/renommage/membres.rs") },
      { titre: "l'IDE", href: preuve("0.9.0", "feron/src/ide/essais.rs") },
    ],
  },
  {
    version: "0.8.0",
    generations: "Autonomie, Innovation, Écosystème",
    apport: "Feron IDE plus complet, avec son installateur, catalogue de paquets, renommage dans tout un projet, `modifie`, `REDEFINES` pour COBOL",
    tests: [
      { titre: "l'IDE", href: preuve("0.8.0", "feron/src/ide/essais.rs") },
      { titre: "`modifie`", href: preuve("0.8.0", "feron/tests/modifie.rs") },
      { titre: "les fichiers COBOL", href: preuve("0.8.0", "feron/tests/cobol.rs") },
    ],
  },
  {
    version: "0.7.0",
    generations: "Consolidation, Innovation, Écosystème",
    apport: "Grands entiers sans Python, `pourquoi` et `tout ou rien` plus complets, commandes pour gérer les bibliothèques, aide par commande",
    tests: [
      { titre: "les grands entiers", href: preuve("0.7.0", "feron/tests/grands.rs") },
      { titre: "les trois capacités", href: preuve("0.7.0", "feron/tests/vivant.rs") },
    ],
  },
  {
    version: "0.6.0",
    generations: "Autonomie, Innovation, Écosystème",
    apport: "Feron IDE sous Windows, modules `réseau`, `parallèle` et `cobol`, fuseaux horaires, fichiers en octets, moteur plus rapide",
    tests: [
      { titre: "le réseau", href: preuve("0.6.0", "feron/tests/reseau.rs") },
      { titre: "les calculs parallèles", href: preuve("0.6.0", "feron/tests/parallele.rs") },
      { titre: "les fichiers COBOL", href: preuve("0.6.0", "feron/tests/cobol.rs") },
      { titre: "l'IDE", href: preuve("0.6.0", "feron/src/ide/essais.rs") },
    ],
  },
  {
    version: "0.5.0",
    generations: "Les cinq",
    apport: "Vocabulaire revu, modèle objet, nombres exacts, ramasseur de mémoire, formatage, tests, serveur de langage, débogueur, Feron UI sous Windows",
    tests: [
      { titre: "les règles de la grammaire", href: preuve("0.5.0", "feron/tests/conformite.txt") },
      { titre: "les objets", href: preuve("0.5.0", "feron/tests/objets.rs") },
      { titre: "la mémoire", href: preuve("0.5.0", "feron/tests/memoire.rs") },
      { titre: "le débogueur", href: preuve("0.5.0", "feron/tests/deboguer.rs") },
    ],
  },
  {
    version: "0.4.0",
    generations: "Autonomie, Innovation, Écosystème",
    apport: "`pourquoi`, `toujours`, `tout ou rien`, cinq modules sans Python, paquets, `feron verifier`",
    tests: [
      { titre: "les trois capacités", href: preuve("0.4.0", "feron/tests/vivant.rs") },
      { titre: "les modules", href: preuve("0.4.0", "feron/tests/fournis.rs") },
      { titre: "la vérification", href: preuve("0.4.0", "feron/tests/verification.rs") },
    ],
  },
  {
    version: "0.3.0",
    generations: "Consolidation, Autonomie",
    apport: "Classes, modules, bibliothèques Python, installateur avec Python compris",
    tests: [{ titre: "le langage", href: preuve("0.3.0", "feron/tests/nouveautes.rs") }],
  },
  { version: "0.2.0", generations: "Consolidation", apport: "Variables, boucles, fonctions, listes et dictionnaires" },
  { version: "0.1.0", generations: "Consolidation", apport: "Expressions, console, interpréteur dans le navigateur" },
];
