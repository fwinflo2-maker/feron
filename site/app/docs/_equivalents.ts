// Les noms fournis par Feron : écriture, rôle, équivalent Python. Les pages de
// référence montrent les deux premiers ; « Venir de Python » montre le dernier.

export const AFFICHER = [
  ["`afficher(a, b, ..., séparateur=\" \", fin=\"\\n\")`", "Écrit les valeurs à l'écran", "`print`"],
  ["`demander(question)`", "Lit une ligne au clavier et donne un texte", "`input`"],
  ["`ouvrir(chemin, mode)`", "Ouvre un fichier ; demande Python", "`open`"],
  ["`quitter(code)`", "Termine le programme ; un texte est affiché et donne le code 1", "`sys.exit`"],
];

export const CONVERTIR = [
  ["`entier(x)`", "Convertit en entier, en coupant les décimales", "`int`"],
  ["`décimal(x)`", "Convertit en décimal", "`float`"],
  ["`texte(x)`", "Convertit en texte", "`str`"],
  ["`booléen(x)`", "Convertit en `vrai` ou `faux`", "`bool`"],
  ["`liste(x)`", "Crée une liste à partir d'une collection", "`list`"],
  ["`tuple(x)`", "Crée un tuple à partir d'une collection", "`tuple`"],
  ["`dictionnaire(x, nom=valeur)`", "Crée un dictionnaire à partir de paires, d'un dictionnaire ou de valeurs nommées", "`dict`"],
];

export const COLLECTIONS = [
  ["`longueur(x)`", "Nombre de caractères ou d'éléments", "`len`"],
  ["`intervalle(début, fin, pas)`", "Suite d'entiers, fin non comprise", "`range`"],
  ["`trier(x, clé=f, inverse=vrai)`", "Nouvelle liste rangée", "`sorted`"],
  ["`énumérer(x, départ)`", "Liste des paires (numéro, élément), à partir de 0", "`enumerate`"],
  ["`associer(a, b, ...)`", "Liste des éléments de même rang, jusqu'à la plus courte", "`zip`"],
  ["`minimum(x, clé=f)`, `maximum(x, clé=f)`", "Plus petite ou plus grande valeur, d'une collection ou de plusieurs arguments", "`min`, `max`"],
  ["`somme(x)`", "Total d'une collection de nombres", "`sum`"],
];

export const NOMBRES = [
  ["`arrondir(x, décimales)`", "Arrondit au plus proche ; 0.5 s'éloigne de zéro", "`round`"],
  ["`absolu(x)`", "Valeur sans son signe", "`abs`"],
  ["`diviser(a, b, décimales)`", "Quotient exact, arrondi au nombre de décimales demandé. Sans import à partir de la 0.7.0 ; avant, il vient du module `métier`", ""],
];

export const TYPES = [
  ["`type(x)`", "Nom du type, sous forme de texte", "`type`"],
  ["`est_un(x, T)`", "Vrai si x est du type T, ou de l'un des types d'un tuple", "`isinstance`"],
  ["`échouer(erreur)`", "Signale une erreur, à partir d'un message ou d'une classe d'erreur", "`raise`"],
  ["`parent()`", "Donne accès aux méthodes de la classe de départ", "`super`"],
  ["`@propriété`", "Méthode qui se lit comme un attribut", "`@property`"],
  ["`@statique`", "Méthode sans objet", "`@staticmethod`"],
  ["`@de_classe`", "Méthode qui reçoit la classe", "`@classmethod`"],
];

export const LISTES = [
  ["`ajouter(x)`", "Ajoute à la fin", "`append`"],
  ["`insérer(position, x)`", "Ajoute à une position", "`insert`"],
  ["`retirer(position)`", "Enlève et donne un élément, le dernier par défaut", "`pop`"],
  ["`position(x)`", "Première position de x, ou rien", "`index`"],
  ["`compter(x)`", "Nombre d'éléments égaux à x", "`count`"],
  ["`trier(clé=f, inverse=vrai)`", "Range la liste elle-même", "`sort`"],
  ["`inverser()`", "Retourne l'ordre de la liste elle-même", "`reverse`"],
  ["`copier()`", "Crée une copie", "`copy`"],
];

export const DICTIONNAIRES = [
  ["`clés()`", "Liste des clés", "`keys`"],
  ["`valeurs()`", "Liste des valeurs", "`values`"],
  ["`éléments()`", "Liste des paires (clé, valeur)", "`items`"],
  ["`obtenir(clé, défaut)`", "Valeur de la clé, sinon le défaut ou rien", "`get`"],
  ["`retirer(clé)`", "Enlève la clé et donne sa valeur", "`pop`"],
  ["`copier()`", "Crée une copie", "`copy`"],
];

export const TEXTES = [
  ["`majuscules()`, `minuscules()`", "Change la casse", "`upper`, `lower`"],
  ["`nettoyer()`", "Enlève les espaces au début et à la fin", "`strip`"],
  ["`séparer(séparateur)`", "Découpe en liste, aux espaces par défaut", "`split`"],
  ["`joindre(liste)`", "Assemble une liste de textes", "`join`"],
  ["`remplacer(ancien, nouveau)`", "Remplace chaque occurrence", "`replace`"],
  ["`position(texte)`", "Première position, ou rien", "`find`"],
  ["`compter(texte)`", "Nombre d'occurrences", "`count`"],
  ["`commence_par(texte)`", "Vrai si le texte commence ainsi", "`startswith`"],
  ["`finit_par(texte)`", "Vrai si le texte finit ainsi", "`endswith`"],
];

/** Méthodes spéciales : nom Feron, nom Python, ce qui les appelle. */
export const SPECIALES = [
  ["`__créer__`", "`__init__`", "`Classe(...)` : prépare le nouvel objet"],
  ["`__texte__`", "`__str__`", "`afficher(o)`, `texte(o)`, `f\"{o}\"`"],
  ["`__représentation__`", "`__repr__`", "L'objet dans une liste ou dans la console"],
  ["`__longueur__`", "`__len__`", "`longueur(o)`"],
  ["`__booléen__`", "`__bool__`", "`si o:`"],
  ["`__appeler__`", "`__call__`", "`o(...)`"],
  ["`__parcourir__`", "`__iter__`", "`pour x dans o:` ; donne une collection à parcourir"],
  ["`__contient__`", "`__contains__`", "`x dans o`"],
  ["`__élément__`", "`__getitem__`", "`o[clé]`"],
  ["`__changer_élément__`", "`__setitem__`", "`o[clé] = valeur`"],
  ["`__retirer_élément__`", "`__delitem__`", "`supprimer o[clé]`"],
  ["`__entrer__`", "`__enter__`", "Le début d'un bloc `avec`"],
  ["`__sortir__`", "`__exit__`", "La fin d'un bloc `avec`"],
  ["`__égal__`", "`__eq__`", "`a == b`"],
  ["`__inférieur__`", "`__lt__`", "`a < b`, `trier`, `minimum`, `maximum`"],
  ["`__inférieur_égal__`", "`__le__`", "`a <= b`"],
  ["`__supérieur__`", "`__gt__`", "`a > b`"],
  ["`__supérieur_égal__`", "`__ge__`", "`a >= b`"],
  ["`__plus__`", "`__add__`", "`a + b`"],
  ["`__moins__`", "`__sub__`", "`a - b`"],
  ["`__fois__`", "`__mul__`", "`a * b`"],
  ["`__divisé__`", "`__truediv__`", "`a / b`"],
  ["`__divisé_entier__`", "`__floordiv__`", "`a // b`"],
  ["`__reste__`", "`__mod__`", "`a % b`"],
  ["`__puissance__`", "`__pow__`", "`a ** b`"],
  ["`__opposé__`", "`__neg__`", "`-a`"],
];
