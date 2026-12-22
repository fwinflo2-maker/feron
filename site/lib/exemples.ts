// Programmes de la galerie. Tous s'exécutent en phase 1 ; les valeurs sont
// écrites dans le calcul, car les variables arrivent en phase 2.
export type Exemple = { id: string; titre: string; texte: string; code: string };

export const EXEMPLES: { groupe: string; exemples: Exemple[] }[] = [
  {
    groupe: "La vie courante",
    exemples: [
      {
        id: "temperature",
        titre: "Convertir une température",
        texte: "De degrés Celsius en degrés Fahrenheit. La multiplication passe avant l'addition, sans parenthèses.",
        code: 'afficher("25 °C en Fahrenheit :")\n1.8 * 25 + 32',
      },
      {
        id: "moyenne",
        titre: "Calculer une moyenne",
        texte: "Les parenthèses regroupent la somme avant la division. La dernière ligne dit si la moyenne atteint 10.",
        code: 'afficher("Moyenne :", (12 + 15 + 9) / 3)\n(12 + 15 + 9) / 3 >= 10',
      },
      {
        id: "duree",
        titre: "Lire une durée",
        texte: "3725 secondes en heures, minutes et secondes, avec la division entière // et le reste %.",
        code: 'afficher(3725 // 3600, "h", 3725 % 3600 // 60, "min", 3725 % 60, "s")',
      },
      {
        id: "epargne",
        titre: "Faire grandir une épargne",
        texte: "1000 placés dix ans à 5 % par an. L'opérateur ** élève 1.05 à la puissance 10.",
        code: 'afficher("Après dix ans :")\n1000 * 1.05 ** 10',
      },
    ],
  },
  {
    groupe: "Raisonner",
    exemples: [
      {
        id: "bissextile",
        titre: "Reconnaître une année bissextile",
        texte: "Divisible par 4, mais pas par 100, sauf si elle l'est par 400 : la règle s'écrit comme elle se dit.",
        code: "2024 % 4 == 0 et (2024 % 100 != 0 ou 2024 % 400 == 0)",
      },
      {
        id: "pair",
        titre: "Tester si un nombre est pair",
        texte: "Un nombre pair n'a pas de reste quand on le divise par 2.",
        code: 'afficher("17 est pair :", 17 % 2 == 0)\nafficher("18 est pair :", 18 % 2 == 0)',
      },
      {
        id: "intervalle",
        titre: "Vérifier un intervalle",
        texte: "Les comparaisons s'enchaînent comme en mathématiques. Python le permet aussi.",
        code: "afficher(0 <= 7 < 10)\nafficher(0 <= 12 < 10)",
      },
      {
        id: "raccourci",
        titre: "Éviter un calcul impossible",
        texte: "Avec « et », Feron s'arrête dès que la gauche est fausse. La division par zéro n'est jamais tentée.",
        code: "0 != 0 et 100 / 0 > 5",
      },
    ],
  },
  {
    groupe: "Jouer avec les textes",
    exemples: [
      {
        id: "cadre",
        titre: "Dessiner un titre",
        texte: "Un texte multiplié par un entier se répète. Pratique pour tracer une ligne.",
        code: 'afficher("=" * 24)\nafficher(" " * 9 + "FERON")\nafficher("=" * 24)',
      },
      {
        id: "sapin",
        titre: "Planter un sapin",
        texte: "Des espaces à gauche, des étoiles à droite, et un sapin pousse ligne par ligne.",
        code: 'afficher(" " * 3 + "*")\nafficher(" " * 2 + "*" * 3)\nafficher(" " + "*" * 5)\nafficher("*" * 7)\nafficher(" " * 3 + "|")',
      },
    ],
  },
];
