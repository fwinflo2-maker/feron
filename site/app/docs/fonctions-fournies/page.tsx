import type { Metadata } from "next";
import Link from "next/link";
import { Essai } from "@/components/Console";
import { Fautes } from "../_fautes";
import { Tableau } from "../_tableau";

export const metadata: Metadata = {
  title: "Fonctions fournies",
  description: "Les fonctions et les méthodes livrées avec Feron, leurs options et leur équivalent Python.",
};

const TITRES = ["Feron", "Rôle", "Python"];

const AFFICHER = [
  ["`afficher(a, b, ..., séparateur=\" \", fin=\"\\n\")`", "Écrit les valeurs à l'écran", "`print`"],
  ["`demander(question)`", "Lit une ligne au clavier et donne un texte", "`input`"],
  ["`ouvrir(chemin, mode)`", "Ouvre un fichier ; demande Python", "`open`"],
  ["`quitter(code)`", "Termine le programme ; un texte est affiché et donne le code 1", "`sys.exit`"],
];

const CONVERTIR = [
  ["`entier(x)`", "Convertit en entier, en coupant les décimales", "`int`"],
  ["`décimal(x)`", "Convertit en décimal", "`float`"],
  ["`texte(x)`", "Convertit en texte", "`str`"],
  ["`booléen(x)`", "Convertit en `vrai` ou `faux`", "`bool`"],
  ["`liste(x)`", "Crée une liste à partir d'une collection", "`list`"],
  ["`tuple(x)`", "Crée un tuple à partir d'une collection", "`tuple`"],
  ["`dictionnaire(x, nom=valeur)`", "Crée un dictionnaire à partir de paires, d'un dictionnaire ou de valeurs nommées", "`dict`"],
];

const COLLECTIONS = [
  ["`longueur(x)`", "Nombre de caractères ou d'éléments", "`len`"],
  ["`intervalle(début, fin, pas)`", "Suite d'entiers, fin non comprise", "`range`"],
  ["`trier(x, clé=f, inverse=vrai)`", "Nouvelle liste rangée", "`sorted`"],
  ["`énumérer(x, départ)`", "Liste des paires (numéro, élément), à partir de 0", "`enumerate`"],
  ["`associer(a, b, ...)`", "Liste des éléments de même rang, jusqu'à la plus courte", "`zip`"],
  ["`minimum(x, clé=f)`, `maximum(x, clé=f)`", "Plus petite ou plus grande valeur, d'une collection ou de plusieurs arguments", "`min`, `max`"],
  ["`somme(x)`", "Total d'une collection de nombres", "`sum`"],
];

const NOMBRES = [
  ["`arrondir(x, décimales)`", "Arrondit au plus proche ; 0.5 s'éloigne de zéro", "`round`"],
  ["`absolu(x)`", "Valeur sans son signe", "`abs`"],
  ["`diviser(a, b, décimales)`", "Quotient exact, arrondi au nombre de décimales demandé. Sans import à partir de la 0.7.0, en préparation ; avant, il vient du module `métier`", ""],
];

const TYPES = [
  ["`type(x)`", "Nom du type, sous forme de texte", "`type`"],
  ["`est_un(x, T)`", "Vrai si x est du type T, ou de l'un des types d'un tuple", "`isinstance`"],
  ["`échouer(erreur)`", "Signale une erreur, à partir d'un message ou d'une classe d'erreur", "`raise`"],
  ["`parent()`", "Donne accès aux méthodes de la classe de départ", "`super`"],
  ["`@propriété`", "Méthode qui se lit comme un attribut", "`@property`"],
  ["`@statique`", "Méthode sans objet", "`@staticmethod`"],
  ["`@de_classe`", "Méthode qui reçoit la classe", "`@classmethod`"],
];

const LISTES = [
  ["`ajouter(x)`", "Ajoute à la fin", "`append`"],
  ["`insérer(position, x)`", "Ajoute à une position", "`insert`"],
  ["`retirer(position)`", "Enlève et donne un élément, le dernier par défaut", "`pop`"],
  ["`position(x)`", "Première position de x, ou rien", "`index`"],
  ["`compter(x)`", "Nombre d'éléments égaux à x", "`count`"],
  ["`trier(clé=f, inverse=vrai)`", "Range la liste elle-même", "`sort`"],
  ["`inverser()`", "Retourne l'ordre de la liste elle-même", "`reverse`"],
  ["`copier()`", "Crée une copie", "`copy`"],
];

const DICTIONNAIRES = [
  ["`clés()`", "Liste des clés", "`keys`"],
  ["`valeurs()`", "Liste des valeurs", "`values`"],
  ["`éléments()`", "Liste des paires (clé, valeur)", "`items`"],
  ["`obtenir(clé, défaut)`", "Valeur de la clé, sinon le défaut ou rien", "`get`"],
  ["`retirer(clé)`", "Enlève la clé et donne sa valeur", "`pop`"],
  ["`copier()`", "Crée une copie", "`copy`"],
];

const TEXTES = [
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

export default function FonctionsFournies() {
  return (
    <>
      <h1>Fonctions fournies</h1>
      <p className="chapo">Ce que Feron sait faire sans rien importer, avec l'équivalent Python de chaque nom.</p>

      <h2>Écran, clavier et fichiers</h2>
      <Tableau titres={TITRES} lignes={AFFICHER} />
      <p>
        <code>demander</code> a besoin d'un clavier : elle fonctionne sur votre ordinateur, pas dans la console de ce
        site.
      </p>

      <h2>Convertir</h2>
      <Tableau titres={TITRES} lignes={CONVERTIR} />
      <Essai>{'afficher(entier("42") + 1, décimal("2.5"), texte(3) + "e")\nafficher(liste("fer"), booléen([]))\ndictionnaire([("a", 1)], b=2)'}</Essai>

      <h2>Collections</h2>
      <Tableau titres={TITRES} lignes={COLLECTIONS} />
      <Essai>{`mots = ["forge", "fer", "acier"]
afficher(trier(mots), trier(mots, clé=longueur, inverse=vrai))
afficher(énumérer(mots, 1))
afficher(associer(mots, [3, 1, 2]))
maximum(mots, clé=longueur)`}</Essai>

      <h2>Nombres</h2>
      <Tableau titres={TITRES} lignes={NOMBRES} />
      <Essai>{"afficher(arrondir(3.14159, 2), arrondir(2.5), arrondir(-2.5))\nabsolu(-7)"}</Essai>
      <p>
        Pour les racines, les logarithmes ou le hasard, importez <code>maths</code> et <code>hasard</code>, deux{" "}
        <Link href="/docs/bibliotheque">modules de Feron</Link> qui n'ont pas besoin de Python. Une racine carrée s'écrit aussi <code>x ** 0.5</code>.
      </p>

      <h2>Types, classes et erreurs</h2>
      <Tableau titres={TITRES} lignes={TYPES} />
      <p>
        Les classes d'erreurs, de <code>ErreurType</code> à <code>ErreurPython</code>, sont dans{" "}
        <Link href="/docs/exceptions">Gérer les erreurs</Link>.
      </p>
      <Essai>{'afficher(est_un(3, (entier, décimal)), est_un("3", entier))\ntype([1, 2])'}</Essai>

      <h2>Les méthodes des listes</h2>
      <p>
        Une méthode s'écrit après la valeur et un point. Les tuples acceptent <code>position</code> et{" "}
        <code>compter</code>.
      </p>
      <Tableau titres={TITRES} lignes={LISTES} />
      <Essai>{`file = [3, 1, 2]
file.trier()
file.insérer(0, 9)
dernier = file.retirer()
afficher(file, dernier, file.position(7))`}</Essai>

      <h2>Les méthodes des dictionnaires</h2>
      <Tableau titres={TITRES} lignes={DICTIONNAIRES} />
      <Essai>{`stock = {"pain": 12, "lait": 3}
afficher(stock.clés(), stock.valeurs())
stock.retirer("lait")
stock`}</Essai>

      <h2>Les méthodes des textes</h2>
      <p>Un texte ne change jamais : chaque méthode donne un nouveau texte.</p>
      <Tableau titres={TITRES} lignes={TEXTES} />
      <Essai>{`mots = "le feu et le fer".séparer()
afficher(mots)
afficher("-".joindre(mots))
"Feron".majuscules().remplacer("ON", "")`}</Essai>

      <Fautes
        liste={[
          {
            titre: "Employer un nom Python",
            code: `print(len("fer"))`,
            message: `Erreur de nom : le nom « print » n'est pas défini
  --> programme.fe, ligne 1, colonne 1
  |
1 | print(len("fer"))
  | ^^^^^
  = aide : écrivez afficher(...)`,
            texte: "Feron donne le nom français à employer.",
          },
          {
            titre: "Compter une valeur qui n'a pas d'éléments",
            code: `afficher(longueur(2026))`,
            message: `Erreur de type : longueur() attend un texte ou une collection, pas un entier
  --> programme.fe, ligne 1, colonne 10
  |
1 | afficher(longueur(2026))
  |          ^^^^^^^^`,
            texte: "Pour connaître le nombre de chiffres, convertissez d'abord : `longueur(texte(2026))`.",
          },
          {
            titre: "Redonner un nom fourni à une variable",
            code: `somme = 12 + 9
afficher(somme([1, 2, 3]))`,
            message: `Erreur de type : un entier ne s'appelle pas comme une fonction
  --> programme.fe, ligne 2, colonne 10
  |
2 | afficher(somme([1, 2, 3]))
  |          ^^^^^`,
            texte: "Le nom `somme` désigne maintenant un nombre. Prenez un autre nom, comme `total`.",
          },
        ]}
      />
    </>
  );
}
