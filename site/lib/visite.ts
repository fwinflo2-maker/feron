// Leçons de la visite guidée. Chaque programme est exécutable en phase 1 ;
// `essayez` propose une modification à faire soi-même.

export type Lecon = { id: string; titre: string; texte: string[]; code: string; essayez: string };

export const LECONS: Lecon[] = [
  {
    id: "bonjour",
    titre: "Bonjour",
    texte: [
      "Un programme Feron est une suite d'expressions, une par ligne. La fonction afficher montre ce que vous placez entre ses parenthèses.",
      "Un texte s'écrit entre guillemets. Ce qui suit le signe # est un commentaire : Feron l'ignore.",
    ],
    code: '# Mon premier programme\nafficher("Bonjour, le monde !")',
    essayez: "Remplacez « le monde » par votre prénom, puis exécutez.",
  },
  {
    id: "calculer",
    titre: "Calculer",
    texte: [
      "Les opérateurs +, -, * et / suivent les priorités habituelles : la multiplication passe avant l'addition. ** élève à une puissance.",
      "La valeur de la dernière ligne s'affiche d'elle-même, avec son type.",
    ],
    code: "afficher(2 + 3 * 4)\nafficher((2 + 3) * 4)\n2 ** 10",
    essayez: "Calculez le nombre de secondes dans une journée.",
  },
  {
    id: "diviser",
    titre: "Diviser",
    texte: [
      "La division / donne toujours un nombre décimal. Pour partager en parts entières, utilisez // ; le reste s'obtient avec %.",
      "Ici, 17 bonbons sont partagés entre 5 enfants.",
    ],
    code: 'afficher("Chacun reçoit", 17 // 5)\nafficher("Il en reste", 17 % 5)\n17 / 5',
    essayez: "Changez 17 en 20 : que devient le reste ?",
  },
  {
    id: "textes",
    titre: "Assembler des textes",
    texte: [
      "Entre deux textes, + les met bout à bout. Un texte multiplié par un entier se répète.",
      "Pour montrer un texte et un nombre côte à côte, séparez-les par une virgule.",
    ],
    code: 'afficher("Fer" + "on")\nafficher("=" * 24)\nafficher("Total :", 3 * 12, "euros")',
    essayez: "Remplacez la virgule après « Total : » par un + et lisez le message.",
  },
  {
    id: "comparer",
    titre: "Comparer",
    texte: [
      "Une comparaison répond vrai ou faux. L'égalité s'écrit ==, la différence !=.",
      "Les comparaisons s'enchaînent comme en mathématiques.",
    ],
    code: "afficher(7 > 3)\nafficher(2 + 2 == 4)\n0 <= 15 < 20",
    essayez: "Remplacez 15 par 20 dans la dernière ligne.",
  },
  {
    id: "combiner",
    titre: "Combiner des conditions",
    texte: [
      "et demande que les deux conditions soient vraies, ou qu'une seule le soit. non inverse une réponse.",
      "Feron s'arrête dès que la réponse est connue : dans la dernière ligne, la division par zéro n'est jamais calculée.",
    ],
    code: "afficher(5 > 3 et 5 < 10)\nafficher(non vrai ou 1 == 1)\nfaux et 1 / 0",
    essayez: "Remplacez faux par vrai dans la dernière ligne.",
  },
  {
    id: "erreurs",
    titre: "Lire une erreur",
    texte: [
      "Quand un programme se trompe, Feron indique la ligne, la colonne et l'endroit exact, puis propose une correction.",
      "Ce programme contient une erreur. Le message suffit pour la corriger.",
    ],
    code: 'afficher("Prix :" + 25)',
    essayez: "Corrigez le programme en suivant l'aide.",
  },
  {
    id: "arbre",
    titre: "Regarder à l'intérieur",
    texte: [
      "Feron découpe d'abord votre texte en jetons, puis construit un arbre, et enfin calcule en partant du bas.",
      "Ouvrez les vues Jetons et Arbre sous l'éditeur pour voir ces étapes.",
    ],
    code: "2 + 3 * 4 - 1",
    essayez: "Ajoutez des parenthèses et observez comment l'arbre change.",
  },
];
