import type { Metadata } from "next";
import { Essai } from "@/components/Console";

export const metadata: Metadata = {
  title: "Fonctions fournies",
  description: "Les fonctions et les méthodes livrées avec Feron, et leur équivalent Python.",
};

type Ligne = [feron: string, role: string, python: string];

const FONCTIONS: Ligne[] = [
  ["afficher(a, b, ...)", "Écrit les valeurs, séparées par une espace", "print"],
  ["demander(question)", "Lit une ligne au clavier et donne un texte", "input"],
  ["longueur(x)", "Nombre de caractères ou d'éléments", "len"],
  ["type(x)", "Nom du type, sous forme de texte", "type"],
  ["entier(x)", "Convertit en entier, en coupant les décimales", "int"],
  ["décimal(x)", "Convertit en décimal", "float"],
  ["texte(x)", "Convertit en texte", "str"],
  ["booléen(x)", "Convertit en vrai ou faux", "bool"],
  ["liste(x)", "Crée une liste à partir d'une collection", "list"],
  ["tuple(x)", "Crée un tuple à partir d'une collection", "tuple"],
  ["intervalle(début, fin, pas)", "Suite d'entiers, fin non comprise", "range"],
  ["minimum(x), maximum(x)", "Plus petite ou plus grande valeur", "min, max"],
  ["somme(x)", "Total d'une collection de nombres", "sum"],
  ["arrondir(x, décimales)", "Arrondit au plus proche ; 0.5 s'éloigne de zéro", "round"],
  ["absolu(x)", "Valeur sans son signe", "abs"],
  ["échouer(message)", "Signale une erreur", "raise"],
];

const LISTES: Ligne[] = [
  ["ajouter(x)", "Ajoute à la fin", "append"],
  ["insérer(position, x)", "Ajoute à une position", "insert"],
  ["retirer(position)", "Enlève et donne un élément, le dernier par défaut", "pop"],
  ["position(x)", "Première position de x, ou rien", "index"],
  ["compter(x)", "Nombre d'éléments égaux à x", "count"],
  ["trier()", "Range en ordre croissant, sur place", "sort"],
  ["inverser()", "Retourne l'ordre, sur place", "reverse"],
  ["copier()", "Crée une copie", "copy"],
];

const DICTIONNAIRES: Ligne[] = [
  ["clés()", "Liste des clés", "keys"],
  ["valeurs()", "Liste des valeurs", "values"],
  ["éléments()", "Liste des paires (clé, valeur)", "items"],
  ["obtenir(clé, défaut)", "Valeur de la clé, sinon le défaut ou rien", "get"],
  ["retirer(clé)", "Enlève la clé et donne sa valeur", "pop"],
  ["copier()", "Crée une copie", "copy"],
];

const TEXTES: Ligne[] = [
  ["majuscules(), minuscules()", "Change la casse", "upper, lower"],
  ["nettoyer()", "Enlève les espaces au début et à la fin", "strip"],
  ["séparer(séparateur)", "Découpe en liste, aux espaces par défaut", "split"],
  ["joindre(liste)", "Assemble une liste de textes", "join"],
  ["remplacer(ancien, nouveau)", "Remplace chaque occurrence", "replace"],
  ["position(texte)", "Première position, ou rien", "find"],
  ["compter(texte)", "Nombre d'occurrences", "count"],
  ["commence_par(texte)", "Vrai si le texte commence ainsi", "startswith"],
  ["finit_par(texte)", "Vrai si le texte finit ainsi", "endswith"],
];

function Tableau({ lignes }: { lignes: Ligne[] }) {
  return (
    <div className="tableau">
      <table>
        <thead>
          <tr>
            <th>Feron</th>
            <th>Rôle</th>
            <th>Python</th>
          </tr>
        </thead>
        <tbody>
          {lignes.map(([feron, role, python]) => (
            <tr key={feron}>
              <td>
                <code>{feron}</code>
              </td>
              <td>{role}</td>
              <td>
                <code>{python}</code>
              </td>
            </tr>
          ))}
        </tbody>
      </table>
    </div>
  );
}

export default function FonctionsFournies() {
  return (
    <>
      <h1>Fonctions fournies</h1>
      <p className="chapo">Ce que Feron sait faire sans rien importer, avec l'équivalent Python de chaque nom.</p>

      <h2>Les fonctions</h2>
      <Tableau lignes={FONCTIONS} />
      <Essai>{`afficher(entier("42") + 1, décimal("2.5"), texte(3) + "e")
afficher(minimum(4, 9), maximum([4, 9]), somme(intervalle(101)))
arrondir(3.14159, 2)`}</Essai>
      <p>
        <code>demander</code> a besoin d'un clavier : elle fonctionne sur votre ordinateur, pas dans la console de ce
        site.
      </p>

      <h2>Les méthodes des listes</h2>
      <p>
        Une méthode s'écrit après la valeur et un point. Les tuples acceptent <code>position</code> et{" "}
        <code>compter</code>.
      </p>
      <Tableau lignes={LISTES} />
      <Essai>{`file = [3, 1, 2]
file.trier()
file.insérer(0, 9)
dernier = file.retirer()
afficher(file, dernier, file.position(7))`}</Essai>

      <h2>Les méthodes des dictionnaires</h2>
      <Tableau lignes={DICTIONNAIRES} />
      <Essai>{`stock = {"pain": 12, "lait": 3}
afficher(stock.clés(), stock.valeurs())
stock.retirer("lait")
stock`}</Essai>

      <h2>Les méthodes des textes</h2>
      <p>Un texte ne change jamais : chaque méthode donne un nouveau texte.</p>
      <Tableau lignes={TEXTES} />
      <Essai>{`mots = "le feu et le fer".séparer()
afficher(mots)
afficher("-".joindre(mots))
"Feron".majuscules().remplacer("ON", "")`}</Essai>
    </>
  );
}
