// Ce que Feron couvre : six chapitres, chacun avec son programme et ce qu'il
// produit. Les programmes marqués « ici » sont exécutés pendant la construction.

export type Chapitre = {
  id: string;
  verbe: string;
  titre: string;
  texte: string;
  code: string;
  /** Exécuté par le moteur du site ; sinon la réponse est écrite ici, relue sur un vrai lancement. */
  ici?: boolean;
  reponse?: string;
  image?: { src: string; alt: string; largeur: number; hauteur: number };
  legende: string;
};

export const COUVERTURE: Chapitre[] = [
  {
    id: "compter",
    verbe: "Compter",
    titre: "Des montants justes au centime.",
    texte: "20 000 lignes de factures, calculées et comparées à une référence en centimes : aucune facture fausse.",
    code: `prix = exact("19.90")
quantité = 3
taxe = arrondir(prix * quantité * exact("0.055"), 2)
afficher("Taxe :", taxe)
afficher("À payer :", prix * quantité + taxe)`,
    ici: true,
    legende: "La réponse du moteur, obtenue pendant la construction de cette page.",
  },
  {
    id: "expliquer",
    verbe: "Expliquer",
    titre: "Chaque résultat dit d'où il vient.",
    texte: "Une instruction suffit. L'explication remonte jusqu'à la ligne et à la valeur de départ.",
    code: `brut = 2400
retenues = brut * 22 / 100
net = brut - retenues

pourquoi net`,
    ici: true,
    legende: "L'explication est écrite par Feron, pas par le programme.",
  },
  {
    id: "dessiner",
    verbe: "Dessiner",
    titre: "Des fenêtres, à la main ou à la souris.",
    texte: "Feron UI affiche boutons, tableaux et courbes. Dans Feron IDE, on pose les éléments et le programme s'écrit.",
    code: `importer Bouton, Colonne, Titre, lancer depuis écran

fonction vue():
    renvoyer Colonne(
        Titre("Nouveau client"),
        Bouton("Enregistrer", enregistrer),
    )

lancer(vue)`,
    image: { src: "/ecran/gestion-sombre.webp", alt: "Une application de gestion en Feron : indicateurs, courbe des ventes et dernières commandes.", largeur: 1120, hauteur: 740 },
    legende: "Une application du dépôt, sous Windows. Les données sont inventées.",
  },
  {
    id: "publier",
    verbe: "Publier",
    titre: "Un site web entier, avec Atlas.",
    texte: "Un dossier donne une adresse, une fonction donne une page, et une scène 3D s'écrit comme le reste : sans JavaScript à écrire.",
    code: `depuis atlas importer Page
depuis composants.radio importer Vitrine


fonction page(demande):
    retourner Page(Vitrine(), titre="Onde")`,
    image: { src: "/atlas/radio.webp", alt: "Onde, un site fait avec Atlas : une radio corail en 3D, devant son nom écrit en très grand.", largeur: 1800, hauteur: 1125 },
    legende: "Onde, un des sites d'exemple d'Atlas.",
  },
  {
    id: "relier",
    verbe: "Relier",
    titre: "Les bibliothèques des autres langages.",
    texte: "Python, JavaScript, Java, PHP, Ruby, C# et C. La même écriture pour toutes, et vos propres fonctions en retour.",
    code: `importer lodash depuis javascript
importer Carbon depuis php.Carbon

afficher(lodash.chunk([1, 2, 3, 4, 5], 2))
afficher(Carbon.create(2026, 12, 31).addDay().toDateString())`,
    reponse: "[[1, 2], [3, 4], [5]]\n2027-01-01",
    legende: "Ce que ce programme affiche, avec Node et PHP sur l'ordinateur.",
  },
  {
    id: "ecrire",
    verbe: "Écrire",
    titre: "Un atelier complet autour du code.",
    texte: "Feron IDE part de la base ouverte de VS Code : extensions d'Open VSX, terminal, débogueur, Git. Windows, macOS et Linux.",
    code: `$ feron nouveau ma-boutique
$ feron tester
$ feron verifier --types
$ feron deboguer principal.fe`,
    image: { src: "/ecran/ide-vscode-magasin.webp", alt: "Feron IDE : le magasin d'extensions ouvert à gauche, l'accueil « Qu'allez-vous créer ? » à droite.", largeur: 1600, hauteur: 601 },
    legende: "Feron IDE et son magasin d'extensions.",
  },
];

export const LANGAGES = ["Python", "JavaScript", "Java", "PHP", "Ruby", "C#", "C"];
