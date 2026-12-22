// Programmes de la galerie. Tous s'exécutent tels quels ; ceux du premier
// groupe viennent du dossier feron/exemples, vérifié par les tests.
export type Exemple = { id: string; titre: string; texte: string; code: string };

export const EXEMPLES: { groupe: string; exemples: Exemple[] }[] = [
  {
    groupe: "Des programmes complets",
    exemples: [
      {
        id: "bulletin",
        titre: "Établir un bulletin",
        texte: "Moyennes, mentions et classement d'une classe, avec un dictionnaire de listes et deux fonctions.",
        code: `# Un bulletin de notes : moyennes, mentions et classement.

fonction moyenne(notes):
    retourner somme(notes) / longueur(notes)

fonction mention(note):
    si note >= 16:
        retourner "très bien"
    sinon si note >= 14:
        retourner "bien"
    sinon si note >= 10:
        retourner "passable"
    sinon:
        retourner "insuffisant"

classe = {
    "Awa": [15, 18, 17],
    "Boris": [9, 12, 8.5],
    "Chantal": [14, 13, 16],
}

classement = []
pour nom, notes dans classe.éléments():
    classement.ajouter((moyenne(notes), nom))

classement.trier()
classement.inverser()

rang = 1
pour note, nom dans classement:
    afficher(rang, nom, arrondir(note, 2), mention(note))
    rang = rang + 1

meilleure, nom = classement[0]
afficher("Félicitations", nom, "!")`,
      },
      {
        id: "caisse",
        titre: "Tenir une caisse",
        texte: "Un stock, des ventes et des refus. Les erreurs sont signalées par échouer et rattrapées par sauf.",
        code: `# Une petite caisse : stock, ventes et erreurs rattrapées.

stock = {"cahier": 10, "stylo": 3}
prix = {"cahier": 500, "stylo": 150}

fonction vendre(article, quantité):
    si article dans stock:
        reste = stock[article] - quantité
        si reste < 0:
            échouer("il ne reste que " + texte(stock[article]) + " " + article)
        stock[article] = reste
        retourner prix[article] * quantité
    échouer("article inconnu : " + article)

ventes = [("cahier", 4), ("stylo", 5), ("gomme", 1), ("stylo", 2)]
total = 0

pour article, quantité dans ventes:
    essayer:
        montant = vendre(article, quantité)
        total = total + montant
        afficher("vendu :", quantité, article, "pour", montant)
    sauf comme erreur:
        afficher("refusé :", erreur)

afficher("total :", total)
afficher("stock :", stock)`,
      },
      {
        id: "premiers",
        titre: "Chercher les nombres premiers",
        texte: "Le crible d'Ératosthène jusqu'à 50, puis le premier nombre premier après 1000.",
        code: `# Les nombres premiers jusqu'à 50, par le crible d'Ératosthène.

fonction premiers(limite):
    possible = [vrai] * (limite + 1)
    trouvés = []
    pour n dans intervalle(2, limite + 1):
        si non possible[n]:
            continuer
        trouvés.ajouter(n)
        pour multiple dans intervalle(n * n, limite + 1, n):
            possible[multiple] = faux
    retourner trouvés

afficher(premiers(50))

# Le premier nombre premier après 1000, avec « tant que ».
fonction est_premier(n):
    d = 2
    tant que d * d <= n:
        si n % d == 0:
            retourner faux
        d = d + 1
    retourner n >= 2

candidat = 1000
tant que non est_premier(candidat):
    candidat = candidat + 1
afficher(candidat)`,
      },
      {
        id: "mots",
        titre: "Compter les mots",
        texte: "Chaque mot devient une clé du dictionnaire. La méthode obtenir fournit 0 la première fois qu'il apparaît.",
        code: `phrase = "Le feu et le fer et le vent"
compte = {}
pour mot dans phrase.minuscules().séparer():
    compte[mot] = compte.obtenir(mot, 0) + 1

pour mot, fois dans compte.éléments():
    afficher(mot, "*" * fois)`,
      },
      {
        id: "collatz",
        titre: "Suivre une suite de Syracuse",
        texte: "Un nombre pair est divisé par 2, un nombre impair est triplé puis augmenté de 1. On retombe sur 1, du moins personne n'a encore trouvé d'exception.",
        code: `n = 27
étapes = 0
sommet = n
tant que n != 1:
    si n % 2 == 0:
        n = n // 2
    sinon:
        n = 3 * n + 1
    sommet = maximum(sommet, n)
    étapes = étapes + 1

afficher(étapes, "étapes, sommet à", sommet)`,
      },
      {
        id: "hanoi",
        titre: "Déplacer les tours de Hanoï",
        texte: "Trois disques, trois piquets, un disque à la fois. La fonction se rappelle elle-même pour libérer le plus grand.",
        code: `fonction déplacer(disques, de, vers, par):
    si disques == 0:
        retourner 0
    avant = déplacer(disques - 1, de, par, vers)
    afficher("disque", disques, ":", de, "vers", vers)
    retourner avant + 1 + déplacer(disques - 1, par, vers, de)

afficher(déplacer(3, "A", "C", "B"), "déplacements")`,
      },
    ],
  },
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
        code: `hauteur = 5
pour i dans intervalle(hauteur):
    afficher(" " * (hauteur - i - 1) + "*" * (2 * i + 1))
afficher(" " * (hauteur - 1) + "|")`,
      },
    ],
  },
];
