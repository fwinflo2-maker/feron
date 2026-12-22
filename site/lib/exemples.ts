// Programmes de la galerie. Tous s'exécutent tels quels, dans la console du
// site comme avec la commande feron ; aucun n'a besoin de Python.
export type Exemple = { id: string; titre: string; texte: string; code: string };

export const EXEMPLES: { groupe: string; exemples: Exemple[] }[] = [
  {
    groupe: "Des programmes complets",
    exemples: [
      {
        id: "boutique",
        titre: "Tenir une boutique",
        texte: "Une classe garde le stock et la caisse. Une vente impossible est refusée sans arrêter le programme.",
        code: `# Une boutique : un stock, des ventes et des refus.

classe Boutique:
    fonction __créer__(soi, nom):
        soi.nom = nom
        soi.stock = {}
        soi.caisse = 0

    fonction ranger(soi, article, prix, quantité=1):
        soi.stock[article] = {"prix": prix, "reste": quantité}

    fonction vendre(soi, article, quantité=1):
        fiche = soi.stock[article]
        si quantité > fiche["reste"]:
            échouer(ErreurValeur(f"il reste {fiche['reste']} {article}"))
        fiche["reste"] -= quantité
        soi.caisse += fiche["prix"] * quantité

boutique = Boutique("Chez Awa")
boutique.ranger("cahier", 500, quantité=10)
boutique.ranger("stylo", 150, quantité=3)

pour article, quantité dans [("cahier", 4), ("stylo", 5), ("stylo", 2)]:
    essayer:
        boutique.vendre(article, quantité)
        afficher(f"Vendu : {quantité} {article}")
    sauf ErreurValeur comme erreur:
        afficher(f"Refusé : {erreur}")

à_commander = [nom pour nom, fiche dans boutique.stock.éléments() si fiche["reste"] < 5]
afficher(f"{boutique.nom} a encaissé {boutique.caisse} F")
afficher("À commander :", à_commander)`,
      },
      {
        id: "bulletin",
        titre: "Établir un bulletin",
        texte: "Moyennes, classement et mentions d'une classe. Le tri utilise une fonction anonyme comme clé.",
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
    retourner "insuffisant"

notes = {
    "Awa": [15, 18, 17],
    "Boris": [9, 12, 8.5],
    "Chantal": [14, 13, 16],
}

moyennes = {nom: moyenne(valeurs) pour nom, valeurs dans notes.éléments()}
classement = trier(moyennes.éléments(), clé=fonction(ligne): ligne[1], inverse=vrai)

pour rang, (nom, note) dans énumérer(classement):
    afficher(f"{rang + 1}. {nom:<10}{note:>6.2f}  {mention(note)}")

afficher(f"Moyenne de la classe : {moyenne(liste(moyennes.valeurs())):.2f}")`,
      },
      {
        id: "facture",
        titre: "Imprimer une facture",
        texte: "Des colonnes alignées avec les textes formatés : <18 aligne à gauche sur 18 caractères, >12 à droite sur 12.",
        code: `# Une facture alignée en colonnes, avec la TVA.
TVA = 0.1925

lignes = [
    ("Clavier", 2, 7500),
    ("Souris", 3, 3200),
    ("Écran 24 pouces", 1, 85000),
]

fonction montant(valeur):
    retourner f"{valeur:,.0f}".remplacer(",", " ")

afficher(f"{'Article':<18}{'Qté':>4}{'Total':>12}")
afficher("-" * 34)
pour nom, quantité, prix dans lignes:
    afficher(f"{nom:<18}{quantité:>4}{montant(quantité * prix):>12}")

hors_taxe = somme([quantité * prix pour nom, quantité, prix dans lignes])
afficher("-" * 34)
afficher(f"{'Hors taxe':<22}{montant(hors_taxe):>12}")
afficher(f"{'TVA 19,25 %':<22}{montant(hors_taxe * TVA):>12}")
afficher(f"{'À payer':<22}{montant(hors_taxe * (1 + TVA)):>12}")`,
      },
      {
        id: "compte",
        titre: "Gérer un compte d'épargne",
        texte: "La classe Épargne hérite de Compte et y ajoute un taux. Les intérêts se lisent comme un simple attribut.",
        code: `# Un compte, puis un compte d'épargne qui en hérite.

classe Compte:
    fonction __créer__(soi, nom, solde=0):
        soi.nom = nom
        soi.solde = solde

    fonction retirer(soi, montant):
        si montant > soi.solde:
            échouer(ErreurValeur(f"solde insuffisant : {soi.solde:.0f} F"))
        soi.solde -= montant

    fonction __texte__(soi):
        retourner f"{soi.nom} : {soi.solde:.0f} F"

classe Épargne(Compte):
    fonction __créer__(soi, nom, solde=0, taux=0.05):
        parent().__créer__(nom, solde)
        soi.taux = taux

    @propriété
    fonction intérêts(soi):
        retourner soi.solde * soi.taux

    fonction passer_une_année(soi):
        soi.solde += soi.intérêts

compte = Épargne("Chantal", 100000)
pour année dans intervalle(3):
    compte.passer_une_année()
afficher(compte)

essayer:
    compte.retirer(500000)
sauf ErreurValeur comme erreur:
    afficher("Refusé :", erreur)`,
      },
      {
        id: "pret",
        titre: "Prêter des livres",
        texte: "Une erreur créée pour le programme, LivreIndisponible, dit exactement ce qui bloque.",
        code: `# Les prêts d'une bibliothèque, avec une erreur créée pour l'occasion.

classe LivreIndisponible(Erreur):
    rien

classe Bibliothèque:
    fonction __créer__(soi, *titres):
        soi.rayon = liste(titres)
        soi.prêts = {}

    fonction prêter(soi, titre, lecteur):
        si titre dans soi.prêts:
            échouer(LivreIndisponible(f"{titre} est chez {soi.prêts[titre]}"))
        soi.prêts[titre] = lecteur
        afficher(f"{lecteur} emporte {titre}")

    fonction rendre(soi, titre):
        supprimer soi.prêts[titre]

    fonction __longueur__(soi):
        retourner longueur(soi.rayon) - longueur(soi.prêts)

livres = Bibliothèque("Candide", "Les Misérables", "Germinal")
livres.prêter("Candide", "Awa")
essayer:
    livres.prêter("Candide", "Boris")
sauf LivreIndisponible comme erreur:
    afficher("Impossible :", erreur)

livres.rendre("Candide")
livres.prêter("Candide", "Boris")
afficher(longueur(livres), "livres en rayon")`,
      },
      {
        id: "taches",
        titre: "Trier des tâches",
        texte: "Un dictionnaire par tâche, un tri par priorité, puis le compte de ce qui reste.",
        code: `# Une liste de tâches, triée par priorité.
tâches = []

fonction ajouter(nom, *, priorité=3, faite=faux):
    tâches.ajouter({"nom": nom, "priorité": priorité, "faite": faite})

ajouter("relire le rapport", priorité=2)
ajouter("arroser les plantes", faite=vrai)
ajouter("appeler Boris")
ajouter("payer la facture", priorité=1)

pour t dans trier(tâches, clé=fonction(t): t["priorité"]):
    case = "x" si t["faite"] sinon " "
    afficher(f"[{case}] {t['priorité']}  {t['nom']}")

restantes = [t pour t dans tâches si non t["faite"]]
afficher(f"Il reste {longueur(restantes)} tâches sur {longueur(tâches)}.")`,
      },
    ],
  },
  {
    groupe: "Des cas concrets",
    exemples: [
      {
        id: "equation",
        titre: "Résoudre une équation",
        texte: "La formule du cours devient une fonction. Une liste vide signale qu'il n'y a pas de solution réelle.",
        code: `# Résoudre a x² + b x + c = 0.
fonction solutions(a, b, c):
    delta = b ** 2 - 4 * a * c
    si delta < 0:
        retourner []
    racine = delta ** 0.5
    retourner [(-b - racine) / (2 * a), (-b + racine) / (2 * a)]

afficher("x² - 5x + 6 :", solutions(1, -5, 6))
afficher("x² + 1 :", solutions(1, 0, 1))`,
      },
      {
        id: "tri",
        titre: "Suivre un tri pas à pas",
        texte: "La liste s'affiche après chaque passage : on voit les grandes valeurs remonter vers la fin.",
        code: `# Montrer chaque passage d'un tri par échanges.
fonction trier_par_échanges(valeurs):
    pour fin dans intervalle(longueur(valeurs) - 1, 0, -1):
        pour i dans intervalle(fin):
            si valeurs[i] > valeurs[i + 1]:
                valeurs[i], valeurs[i + 1] = valeurs[i + 1], valeurs[i]
        afficher("Après le passage :", valeurs)

trier_par_échanges([5, 2, 4, 1])`,
      },
      {
        id: "budget",
        titre: "Tenir un budget",
        texte: "Chaque dépense et sa part du revenu, puis ce qu'il reste à la fin du mois.",
        code: `# Le budget du mois, poste par poste.
revenu = 180000
dépenses = {"loyer": 60000, "nourriture": 55000, "transport": 18000, "école": 25000}

pour poste, montant dans dépenses.éléments():
    afficher(f"{poste:<12}{montant:>8} F  {montant / revenu:.0%}")

reste = revenu - somme(dépenses.valeurs())
afficher(f"{'reste':<12}{reste:>8} F")
si reste < revenu * 0.1:
    afficher("Il reste moins de 10 % du revenu.")
sinon:
    afficher("Une épargne est possible.")`,
      },
      {
        id: "pannes",
        titre: "Compter les pannes d'un site",
        texte: "Un journal de serveur, découpé ligne par ligne, puis classé par nombre d'erreurs.",
        code: `# Compter les pannes par page dans un journal de serveur.
journal = [
    "10:02 OK accueil",
    "10:03 ERREUR paiement",
    "10:05 ERREUR paiement",
    "10:07 ERREUR panier",
]

pannes = {}
pour ligne dans journal:
    heure, état, page = ligne.séparer()
    si état == "ERREUR":
        pannes[page] = pannes.obtenir(page, 0) + 1

pour page, nombre dans trier(pannes.éléments(), clé=fonction(p): p[1], inverse=vrai):
    afficher(f"{page} : {nombre}")`,
      },
      {
        id: "remise",
        titre: "Écrire une règle de remise",
        texte: "Une règle commerciale que l'on peut relire sans savoir programmer.",
        code: `# La règle de remise, telle que le service commercial l'a écrite.
fonction remise(montant, client_fidèle, impayés):
    si impayés > 0:
        retourner 0
    si montant >= 100000 et client_fidèle:
        retourner 0.10
    si montant >= 100000 ou client_fidèle:
        retourner 0.05
    retourner 0

pour commande dans [(120000, vrai, 0), (120000, vrai, 2), (30000, vrai, 0), (30000, faux, 0)]:
    afficher(commande, f"{remise(*commande):.0%}")`,
      },
    ],
  },
  {
    groupe: "Fonctions et objets",
    exemples: [
      {
        id: "vecteur",
        titre: "Additionner des vecteurs",
        texte: "Les méthodes __plus__, __fois__ et __égal__ donnent un sens à +, * et == pour vos propres objets.",
        code: `classe Vecteur:
    fonction __créer__(soi, x, y):
        soi.x = x
        soi.y = y

    fonction __plus__(soi, autre):
        retourner Vecteur(soi.x + autre.x, soi.y + autre.y)

    fonction __fois__(soi, nombre):
        retourner Vecteur(soi.x * nombre, soi.y * nombre)

    fonction __égal__(soi, autre):
        retourner (soi.x, soi.y) == (autre.x, autre.y)

    fonction __texte__(soi):
        retourner f"({soi.x}, {soi.y})"

position = Vecteur(1, 2)
vitesse = Vecteur(3, -1)
pour seconde dans intervalle(4):
    afficher(f"{seconde} s : {position + vitesse * seconde}")

afficher(position + vitesse == Vecteur(4, 1))`,
      },
      {
        id: "memoire",
        titre: "Retenir les réponses d'une fonction",
        texte: "Un décorateur garde chaque résultat déjà calculé. Sans lui, fibonacci(60) demanderait des milliards d'appels.",
        code: `# Un décorateur entoure une fonction. Celui-ci retient ses réponses.
fonction avec_mémoire(calcul):
    réponses = {}
    fonction enrobée(n):
        si non n dans réponses:
            réponses[n] = calcul(n)
        retourner réponses[n]
    retourner enrobée

@avec_mémoire
fonction fibonacci(n):
    retourner n si n < 2 sinon fibonacci(n - 1) + fibonacci(n - 2)

afficher([fibonacci(n) pour n dans intervalle(12)])
afficher(fibonacci(60))`,
      },
      {
        id: "journal",
        titre: "Ouvrir et refermer une ressource",
        texte: "Le bloc « avec » referme toujours ce qu'il a ouvert, même quand une erreur survient au milieu.",
        code: `# « avec » ferme la ressource à la fin du bloc, même après une erreur.
classe Journal:
    fonction __créer__(soi, nom):
        soi.nom = nom
        soi.lignes = []

    fonction __entrer__(soi):
        afficher("Ouverture de", soi.nom)
        retourner soi

    fonction noter(soi, message):
        soi.lignes.ajouter(message)

    fonction __sortir__(soi, genre, valeur, trace):
        afficher(f"Fermeture de {soi.nom} : {longueur(soi.lignes)} lignes")

essayer:
    avec Journal("journal du matin") comme journal:
        journal.noter("démarrage")
        journal.noter("lecture des mesures")
        moyenne = 0 / 0
sauf ErreurCalcul comme erreur:
    afficher("Erreur rattrapée :", erreur)`,
      },
      {
        id: "releves",
        titre: "Filtrer des relevés",
        texte: "Trois compréhensions remplacent trois boucles : garder, convertir, chercher le maximum.",
        code: `# Trois compréhensions : filtrer, transformer, regrouper.
relevés = [("Douala", 31), ("Yaoundé", 26), ("Garoua", 38), ("Bafoussam", 22)]

chaudes = [ville pour ville, degrés dans relevés si degrés >= 30]
fahrenheit = {ville: arrondir(degrés * 1.8 + 32) pour ville, degrés dans relevés}
ville, degrés = maximum(relevés, clé=fonction(relevé): relevé[1])

afficher("Plus de 30 °C :", ", ".joindre(chaudes))
afficher(fahrenheit)
afficher(f"Record : {ville}, {degrés} °C")`,
      },
    ],
  },
  {
    groupe: "Des algorithmes classiques",
    exemples: [
      {
        id: "premiers",
        titre: "Chercher les nombres premiers",
        texte: "Le crible d'Ératosthène raye les multiples de chaque nombre premier trouvé.",
        code: `# Les nombres premiers jusqu'à 50, par le crible d'Ératosthène.
fonction premiers(limite):
    possible = [vrai] * (limite + 1)
    trouvés = []
    pour n dans intervalle(2, limite + 1):
        si possible[n]:
            trouvés.ajouter(n)
            pour multiple dans intervalle(n * n, limite + 1, n):
                possible[multiple] = faux
    retourner trouvés

afficher(premiers(50))
afficher("Il y en a", longueur(premiers(1000)), "jusqu'à 1000.")`,
      },
      {
        id: "dichotomie",
        titre: "Chercher dans une liste triée",
        texte: "À chaque essai, la moitié des valeurs est écartée. Mille valeurs demandent au plus dix essais.",
        code: `# Chercher dans une liste triée en coupant l'intervalle en deux.
fonction chercher(liste_triée, cible):
    gauche, droite = 0, longueur(liste_triée) - 1
    essais = 0
    tant que gauche <= droite:
        essais += 1
        milieu = (gauche + droite) // 2
        si liste_triée[milieu] == cible:
            retourner milieu, essais
        si liste_triée[milieu] < cible:
            gauche = milieu + 1
        sinon:
            droite = milieu - 1
    retourner rien, essais

carrés = [n * n pour n dans intervalle(1000)]
position, essais = chercher(carrés, 123904)
afficher(f"Trouvé au rang {position} en {essais} essais, sur {longueur(carrés)} valeurs.")`,
      },
      {
        id: "matrice",
        titre: "Multiplier deux matrices",
        texte: "Des listes de listes, parcourues ensemble grâce à associer.",
        code: `# Un tableau à deux dimensions est une liste de listes.
fonction multiplier(a, b):
    colonnes = [[ligne[j] pour ligne dans b] pour j dans intervalle(longueur(b[0]))]
    retourner [[somme([x * y pour x, y dans associer(l, c)]) pour c dans colonnes] pour l dans a]

a = [[1, 2], [3, 4]]
b = [[0, 1], [1, 0]]
pour ligne dans multiplier(a, b):
    afficher(*ligne)`,
      },
      {
        id: "hanoi",
        titre: "Déplacer les tours de Hanoï",
        texte: "Trois disques, trois piquets, un disque à la fois. La fonction s'appelle elle-même pour libérer le plus grand.",
        code: `fonction déplacer(disques, de, vers, par):
    si disques == 0:
        retourner 0
    avant = déplacer(disques - 1, de, par, vers)
    afficher(f"disque {disques} : {de} vers {vers}")
    retourner avant + 1 + déplacer(disques - 1, par, vers, de)

afficher(déplacer(3, "A", "C", "B"), "déplacements")`,
      },
      {
        id: "collatz",
        titre: "Suivre une suite de Syracuse",
        texte: "Un nombre pair est divisé par 2, un nombre impair est triplé puis augmenté de 1. Jusqu'ici, tous les nombres essayés retombent sur 1.",
        code: `n = 27
étapes = 0
sommet = n
tant que n != 1:
    n = n // 2 si n % 2 == 0 sinon 3 * n + 1
    sommet = maximum(sommet, n)
    étapes += 1

afficher(f"{étapes} étapes, sommet à {sommet}")`,
      },
    ],
  },
  {
    groupe: "Textes",
    exemples: [
      {
        id: "mots",
        titre: "Compter les mots",
        texte: "Chaque mot devient une clé du dictionnaire. La méthode obtenir fournit 0 la première fois qu'il apparaît.",
        code: `phrase = "Le feu et le fer et le vent"
compte = {}
pour mot dans phrase.minuscules().séparer():
    compte[mot] = compte.obtenir(mot, 0) + 1

pour mot, fois dans trier(compte.éléments(), clé=fonction(ligne): -ligne[1]):
    afficher(f"{mot:<6}{'*' * fois}")`,
      },
      {
        id: "cesar",
        titre: "Chiffrer un message",
        texte: "Le code de César décale chaque lettre de trois rangs. Le même décalage, à l'envers, déchiffre.",
        code: `ALPHABET = "abcdefghijklmnopqrstuvwxyz"

fonction décaler(message, pas):
    résultat = ""
    pour lettre dans message:
        rang = ALPHABET.position(lettre)
        résultat += lettre si rang == rien sinon ALPHABET[(rang + pas) % 26]
    retourner résultat

secret = décaler("rendez-vous au port", 3)
afficher(secret)
afficher(décaler(secret, -3))`,
      },
      {
        id: "palindrome",
        titre: "Reconnaître un palindrome",
        texte: "La tranche [::-1] lit une liste à l'envers. Il reste à comparer.",
        code: `fonction est_palindrome(texte_lu):
    lettres = [l pour l dans texte_lu.minuscules() si non l dans " ,'-"]
    retourner lettres == lettres[::-1]

pour essai dans ["Kayak", "Engage le jeu que je le gagne", "Feron"]:
    afficher(f"{essai} : {'oui' si est_palindrome(essai) sinon 'non'}")`,
      },
      {
        id: "histogramme",
        titre: "Dessiner un histogramme",
        texte: "Un texte multiplié par un nombre se répète : chaque vente ajoute un bloc à la barre.",
        code: `ventes = {"lundi": 12, "mardi": 7, "mercredi": 15, "jeudi": 9, "vendredi": 18}

pour jour, nombre dans ventes.éléments():
    afficher(f"{jour:>9} {'█' * nombre} {nombre}")

afficher(f"{'Total':>9} {somme(ventes.valeurs())}")`,
      },
      {
        id: "sapin",
        titre: "Planter un sapin",
        texte: "Chaque ligne a deux étoiles de plus que la précédente ; ^11 la centre sur onze caractères.",
        code: `hauteur = 6
pour i dans intervalle(hauteur):
    étoiles = "*" * (2 * i + 1)
    afficher(f"{étoiles:^11}")
afficher(f"{'|':^11}")`,
      },
    ],
  },
  {
    groupe: "Des calculs d'une ligne",
    exemples: [
      {
        id: "duree",
        titre: "Lire une durée",
        texte: "3725 secondes en heures, minutes et secondes, avec la division entière // et le reste %.",
        code: `afficher(3725 // 3600, "h", 3725 % 3600 // 60, "min", 3725 % 60, "s")`,
      },
      {
        id: "epargne",
        titre: "Calculer des intérêts",
        texte: "1000 placés dix ans à 5 % par an. L'opérateur ** élève 1.05 à la puissance 10.",
        code: `1000 * 1.05 ** 10`,
      },
      {
        id: "bissextile",
        titre: "Reconnaître une année bissextile",
        texte: "Divisible par 4, mais pas par 100, sauf si elle l'est par 400 : la règle s'écrit comme elle se dit.",
        code: `2024 % 4 == 0 et (2024 % 100 != 0 ou 2024 % 400 == 0)`,
      },
      {
        id: "raccourci",
        titre: "Éviter un calcul impossible",
        texte: "Avec « et », Feron s'arrête dès que la gauche est fausse. La division par zéro n'est jamais tentée.",
        code: `0 != 0 et 100 / 0 > 5`,
      },
    ],
  },
];

/** Cinq visiteurs, chacun avec un programme de la galerie. */
export const PUBLICS: { id: string; qui: string; cas: string; texte: string; exemple: string }[] = [
  {
    id: "eleve",
    qui: "Élève",
    cas: "Vérifier un exercice de maths",
    texte: "Vous avez résolu x² - 5x + 6 = 0 à la main. Écrivez la formule du cours, puis essayez d'autres coefficients.",
    exemple: "equation"
  },
  {
    id: "enseignant",
    qui: "Enseignant",
    cas: "Montrer un algorithme à la classe",
    texte: "Projetez la page : les élèves lisent le tri avec les mots du cours et voient la liste changer à chaque passage. Un lien suffit pour leur donner le programme.",
    exemple: "tri"
  },
  {
    id: "debutant",
    qui: "Débutant adulte",
    cas: "Suivre le budget du mois",
    texte: "Remplacez les montants par les vôtres. C'est un premier programme utile, avec un dictionnaire, une boucle et une condition.",
    exemple: "budget"
  },
  {
    id: "developpeur",
    qui: "Développeur",
    cas: "Compter les pannes d'un site",
    texte: "Un dictionnaire, un tri par clé, une fonction anonyme : vos habitudes de Python fonctionnent, et la traduction des mots-clés tient sur une page.",
    exemple: "pannes"
  },
  {
    id: "entreprise",
    qui: "Entreprise",
    cas: "Écrire une règle que tous peuvent relire",
    texte: "Le service commercial peut comparer la règle de remise à son document, sans traduire « if », « and » ou « return ».",
    exemple: "remise"
  }
];

export const NOMBRE_EXEMPLES = EXEMPLES.flatMap((g) => g.exemples).length;
