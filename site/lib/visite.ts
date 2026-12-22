// Leçons de la visite guidée. Chaque programme s'exécute tel quel ;
// `essayez` propose une modification à faire soi-même.

export type Lecon = { id: string; titre: string; texte: string[]; code: string; essayez: string };

export const LECONS: Lecon[] = [
  {
    id: "bonjour",
    titre: "Bonjour",
    texte: [
      "Un programme Feron est une suite d'instructions, une par ligne. La fonction afficher montre ce que vous placez entre ses parenthèses.",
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
    essayez: "Remplacez la virgule après « Total : » par un + et lisez le message.",
  },
  {
    id: "variables",
    titre: "Retenir une valeur",
    texte: [
      "Le signe = range une valeur sous un nom. Ce nom s'utilise ensuite partout où la valeur est utile.",
      "Un nom peut recevoir une nouvelle valeur : total -= 500 retire 500 à l'ancienne. Les accents sont permis.",
    ],
    code: `prix = 1500
quantité = 4
total = prix * quantité
afficher("Total :", total)

total -= 500
afficher("Après remise :", total)`,
    essayez: "Changez la quantité, puis exécutez : les deux lignes suivent.",
  },
  {
    id: "textes-formates",
    titre: "Placer des valeurs dans un texte",
    texte: [
      "Un texte précédé de la lettre f est un texte formaté. Ce que vous écrivez entre accolades est calculé, puis placé dans le texte.",
      "Après un deux-points, on choisit la présentation : .2f garde deux décimales, >8 aligne à droite sur huit caractères.",
    ],
    code: `nom = "Awa"
prix = 1250.5
quantité = 3

afficher(f"{nom} achète {quantité} cahiers.")
afficher(f"Total : {prix * quantité:.2f} F")

pour article, montant dans [("stylo", 150), ("cahier", 1250)]:
    afficher(f"{article:<8}{montant:>8}")`,
    essayez: "Remplacez .2f par .0f, puis >8 par >12.",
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
      "Avec « et », les deux conditions doivent être vraies. Avec « ou », une seule suffit. « non » inverse une réponse.",
      "Feron s'arrête dès que la réponse est connue : dans la dernière ligne, la division par zéro n'est jamais calculée.",
    ],
    code: "afficher(5 > 3 et 5 < 10)\nafficher(non vrai ou 1 == 1)\nfaux et 1 / 0",
    essayez: "Remplacez faux par vrai dans la dernière ligne.",
  },
  {
    id: "conditions",
    titre: "Choisir",
    texte: [
      "Le mot si exécute un bloc quand sa condition est vraie. Ensuite, sinon si propose un autre cas, sinon couvre tout le reste.",
      "Le bloc commence après les deux-points. Ses lignes sont décalées de quatre espaces.",
    ],
    code: `note = 14

si note >= 16:
    afficher("Très bien")
sinon si note >= 10:
    afficher("Admis")
sinon:
    afficher("À retravailler")`,
    essayez: "Essayez les notes 18, puis 7.",
  },
  {
    id: "pour",
    titre: "Répéter pour chaque valeur",
    texte: [
      "Le mot pour parcourt une suite de valeurs, l'une après l'autre. Ici, intervalle(1, 6) donne les entiers de 1 à 5 : la fin n'est pas comprise.",
      "À chaque tour, la variable n reçoit la valeur suivante et le bloc recommence.",
    ],
    code: `pour n dans intervalle(1, 6):
    afficher(n, "x 7 =", n * 7)

pour lettre dans "fer":
    afficher(lettre)`,
    essayez: "Affichez la table de 7 jusqu'à 10.",
  },
  {
    id: "tant-que",
    titre: "Répéter tant que",
    texte: [
      "Une boucle tant que recommence son bloc aussi longtemps que la condition reste vraie. C'est utile quand on ignore le nombre de tours.",
      "Le mot arrêter quitte la boucle, continuer passe tout de suite au tour suivant.",
    ],
    code: `# En combien d'années une épargne double-t-elle ?
épargne = 1000
années = 0
tant que épargne < 2000:
    épargne *= 1.05
    années += 1

afficher(années, "ans")`,
    essayez: "Passez le taux de 5 à 10 %, avec 1.10.",
  },
  {
    id: "listes",
    titre: "Ranger dans une liste",
    texte: [
      "Une liste garde des valeurs dans l'ordre. La première porte le numéro 0, la dernière se lit aussi avec -1.",
      "Une méthode s'écrit après un point : ajouter, retirer, trier. Enfin, notes[1:3] prend un morceau de la liste.",
    ],
    code: `notes = [12, 9, 17]
notes.ajouter(14)
notes.trier()

afficher(notes)
afficher("Meilleure :", notes[-1])
afficher("Moyenne :", somme(notes) / longueur(notes))
notes[1:3]`,
    essayez: "Lisez notes[10] et regardez le message.",
  },
  {
    id: "dictionnaires",
    titre: "Associer avec un dictionnaire",
    texte: [
      "Un dictionnaire associe une clé à une valeur, comme un nom à un numéro. On lit et on modifie avec des crochets.",
      "La méthode éléments() donne chaque paire : la boucle range la clé dans un nom et la valeur dans un autre.",
    ],
    code: `stock = {"pain": 12, "lait": 3}
stock["œufs"] = 30
stock["pain"] -= 2

pour produit, nombre dans stock.éléments():
    afficher(produit, ":", nombre)

"beurre" dans stock`,
    essayez: "Remplacez la dernière ligne par stock[\"beurre\"], puis par stock.obtenir(\"beurre\", 0).",
  },
  {
    id: "comprehensions",
    titre: "Construire une liste en une ligne",
    texte: [
      "Une compréhension fabrique une liste à partir d'une autre. Elle se lit presque comme une phrase : la valeur, pour chaque élément, dans la liste.",
      "Un si placé à la fin ne garde que certains éléments. Entre accolades, on construit un dictionnaire.",
    ],
    code: `notes = {"Awa": 16, "Boris": 9, "Chantal": 13}

admis = [nom pour nom, note dans notes.éléments() si note >= 10]
afficher("Admis :", admis)

afficher([n * n pour n dans intervalle(1, 6)])
{nom: note + 1 pour nom, note dans notes.éléments()}`,
    essayez: "Affichez les noms des élèves qui ont moins de 10.",
  },
  {
    id: "fonctions",
    titre: "Créer une fonction",
    texte: [
      "Le mot fonction donne un nom à un calcul. Les valeurs entre parenthèses sont ses paramètres, retourner donne la réponse.",
      "Une fonction peut s'appeler elle-même. Ici, factorielle(4) vaut 4 * factorielle(3), et ainsi de suite jusqu'à 1.",
    ],
    code: `fonction factorielle(n):
    si n <= 1:
        retourner 1
    retourner n * factorielle(n - 1)

pour n dans [3, 5, 10]:
    afficher(n, "! =", factorielle(n))`,
    essayez: "Écrivez une fonction carré(n) et affichez carré(12).",
  },
  {
    id: "classes",
    titre: "Créer ses propres objets",
    texte: [
      "Une classe réunit des valeurs et les fonctions qui les utilisent. La méthode __créer__ prépare chaque nouvel objet ; soi désigne l'objet lui-même.",
      "Ici, awa et boris ont chacun leur solde. Un appel comme awa.déposer(500) ne change que le compte d'Awa.",
    ],
    code: `classe Compte:
    fonction __créer__(soi, titulaire, solde=0):
        soi.titulaire = titulaire
        soi.solde = solde

    fonction déposer(soi, montant):
        soi.solde += montant

awa = Compte("Awa", 1000)
boris = Compte("Boris")
awa.déposer(500)

pour compte dans [awa, boris]:
    afficher(compte.titulaire, ":", compte.solde, "F")`,
    essayez: "Ajoutez une méthode retirer, puis retirez 200 F à Awa.",
  },
  {
    id: "heritage",
    titre: "Partir d'une classe existante",
    texte: [
      "Une classe peut hériter d'une autre : elle en reprend les méthodes, puis change celles qu'elle veut. Le nom de la classe de départ se met entre parenthèses.",
      "La méthode __texte__ choisit ce que montre afficher quand on lui donne l'objet.",
    ],
    code: `classe Animal:
    fonction __créer__(soi, nom):
        soi.nom = nom

    fonction cri(soi):
        retourner "..."

    fonction __texte__(soi):
        retourner f"{soi.nom} dit {soi.cri()}"

classe Chien(Animal):
    fonction cri(soi):
        retourner "ouaf"

afficher(Animal("Ombre"))
afficher(Chien("Rex"))`,
    essayez: "Créez une classe Chat, puis affichez un chat.",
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
    id: "rattraper",
    titre: "Rattraper une erreur",
    texte: [
      "Le mot essayer lance un bloc. S'il échoue, le bloc sauf prend le relais et le programme continue.",
      "Écrire sauf comme e donne à l'erreur le nom e : afficher montre son message. La fonction échouer signale une erreur à vous.",
    ],
    code: `fonction partager(somme, personnes):
    si personnes < 1:
        échouer("il faut au moins une personne")
    retourner somme / personnes

pour n dans [4, 0]:
    essayer:
        afficher("Chacun reçoit", partager(1000, n))
    sauf comme e:
        afficher("Impossible :", e)`,
    essayez: "Retirez essayer et sauf, puis comparez.",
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
