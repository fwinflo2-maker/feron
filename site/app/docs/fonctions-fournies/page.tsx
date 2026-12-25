import type { Metadata } from "next";
import Link from "next/link";
import { Essai } from "@/components/Console";
import { AFFICHER, CONVERTIR, COLLECTIONS, NOMBRES, TYPES, LISTES, DICTIONNAIRES, TEXTES } from "../_equivalents";
import { Fautes } from "../_fautes";
import { Tableau } from "../_tableau";

export const metadata: Metadata = {
  title: "Fonctions fournies",
  description: "Les fonctions et les méthodes livrées avec Feron, avec leurs options.",
};

const TITRES = ["Écriture", "Rôle"];
/** Sans la troisième colonne, l'équivalent Python. */
const role = (lignes: string[][]) => lignes.map(([ecriture, sens]) => [ecriture, sens]);

export default function FonctionsFournies() {
  return (
    <>
      <h1>Fonctions fournies</h1>
      <p className="chapo">Ce que Feron sait faire sans rien importer.</p>

      <h2>Écran, clavier et fichiers</h2>
      <Tableau titres={TITRES} lignes={role(AFFICHER)} />
      <p>
        <code>demander</code> a besoin d'un clavier : elle fonctionne sur votre ordinateur, pas dans la console de ce
        site.
      </p>

      <h2>Convertir</h2>
      <Tableau titres={TITRES} lignes={role(CONVERTIR)} />
      <Essai>{'afficher(entier("42") + 1, décimal("2.5"), texte(3) + "e")\nafficher(liste("fer"), booléen([]))\ndictionnaire([("a", 1)], b=2)'}</Essai>

      <h2>Collections</h2>
      <Tableau titres={TITRES} lignes={role(COLLECTIONS)} />
      <Essai>{`mots = ["forge", "fer", "acier"]
afficher(trier(mots), trier(mots, clé=longueur, inverse=vrai))
afficher(énumérer(mots, 1))
afficher(associer(mots, [3, 1, 2]))
maximum(mots, clé=longueur)`}</Essai>

      <h2>Nombres</h2>
      <Tableau titres={TITRES} lignes={role(NOMBRES)} />
      <Essai>{"afficher(arrondir(3.14159, 2), arrondir(2.5), arrondir(-2.5))\nabsolu(-7)"}</Essai>
      <p>
        Pour les racines, les logarithmes ou le hasard, importez <code>maths</code> et <code>hasard</code>, deux{" "}
        <Link href="/docs/bibliotheque">modules de Feron</Link>. Une racine carrée s'écrit aussi <code>x ** 0.5</code>.
      </p>

      <h2>Types, classes et erreurs</h2>
      <Tableau titres={TITRES} lignes={role(TYPES)} />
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
      <Tableau titres={TITRES} lignes={role(LISTES)} />
      <Essai>{`file = [3, 1, 2]
file.trier()
file.insérer(0, 9)
dernier = file.retirer()
afficher(file, dernier, file.position(7))`}</Essai>

      <h2>Les méthodes des dictionnaires</h2>
      <Tableau titres={TITRES} lignes={role(DICTIONNAIRES)} />
      <Essai>{`stock = {"pain": 12, "lait": 3}
afficher(stock.clés(), stock.valeurs())
stock.retirer("lait")
stock`}</Essai>

      <h2>Les méthodes des textes</h2>
      <p>Un texte ne change jamais : chaque méthode donne un nouveau texte.</p>
      <Tableau titres={TITRES} lignes={role(TEXTES)} />
      <Essai>{`mots = "le feu et le fer".séparer()
afficher(mots)
afficher("-".joindre(mots))
"Feron".majuscules().remplacer("ON", "")`}</Essai>

      <Fautes
        liste={[
          {
            titre: "Employer un nom anglais",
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
