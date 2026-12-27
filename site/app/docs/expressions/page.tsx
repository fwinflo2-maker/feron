import type { Metadata } from "next";
import Link from "next/link";
import { Essai } from "@/components/Console";
import { Fautes } from "../_fautes";
import { Tableau } from "../_tableau";

export const metadata: Metadata = {
  title: "Valeurs et opérateurs",
  description: "Entiers, décimaux, textes, booléens et opérateurs du langage Feron, avec des exemples exécutables.",
};

const TYPES = [
  ["entier", "`42`, `1_000_000`", "De −9 223 372 036 854 775 808 à 9 223 372 036 854 775 807"],
  ["décimal", "`3.14`, `2.5e-3`", "Le séparateur est le point"],
  ["texte", "`\"été\"`, `'été'`", "Guillemets doubles ou simples"],
  ["booléen", "`vrai`, `faux`", "Résultat des comparaisons"],
  ["rien", "`rien`", "L'absence de valeur"],
  ["liste", "`[1, 2, 3]`", "Modifiable, toutes sortes de valeurs"],
  ["tuple", "`(3, 4)`", "Ne change plus une fois créé"],
  ["dictionnaire", "`{\"pain\": 150}`", "Associe une clé à une valeur"],
  ["intervalle", "`intervalle(5)`", "Une suite d'entiers, calculée à la demande"],
];

export default function Expressions() {
  return (
    <>
      <h1>Valeurs et opérateurs</h1>
      <p className="chapo">Les briques de tout calcul. Chaque exemple s'exécute sur cette page.</p>

      <h2>À quoi ça sert</h2>
      <p>
        Tout programme manipule des valeurs : un prix, un nom, une réponse par oui ou par non. Chaque valeur a un type, qui
        décide de ce qu'on peut en faire. Les opérateurs combinent des valeurs pour en obtenir une nouvelle.
      </p>
      <p>
        Connaître les types évite la plupart des surprises : <code>"12" + "3"</code> assemble deux textes, alors que{" "}
        <code>12 + 3</code> additionne deux nombres.
      </p>

      <h2>Les types de base</h2>
      <Tableau titres={["Type", "Exemples", "À savoir"]} lignes={TYPES} />
      <p>
        La fonction <code>type</code> donne le nom du type d'une valeur. <code>est_un</code> vérifie un type et répond
        vrai ou faux.
      </p>
      <Essai>{'afficher(type(42), type(4.2), type("42"), type([42]))\nest_un(42, entier)'}</Essai>

      <h2>Calculer</h2>
      <p>
        La division <code>/</code> donne toujours un décimal. La division entière <code>{"//"}</code> arrondit vers le bas,
        et le reste <code>%</code> prend le signe du diviseur.
      </p>
      <Essai>{"afficher(6 / 2, 7 // 2, -7 // 2)\nafficher(7 % 3, -7 % 3)\n2 ** 10"}</Essai>
      <p>Un entier et un décimal se mélangent librement ; le résultat est un décimal.</p>

      <h3>La précision des décimaux</h3>
      <p>
        Un décimal est stocké avec une précision limitée. De petits écarts apparaissent : arrondissez pour afficher, et
        comparez avec une marge.
      </p>
      <Essai>{"total = 0.1 + 0.2\nafficher(total, arrondir(total, 2))\nafficher(total == 0.3, absolu(total - 0.3) < 0.000001)"}</Essai>
      <p>
        Pour de l'argent, employez un nombre exact : il garde chaque centime, et refuse de se mélanger à un décimal
        ordinaire.
      </p>

      <Essai>{'prix = exact("0.10") + exact("0.20")\nafficher(prix, prix == exact("0.30"))\nafficher(diviser(10, 3, 2))\nprix + 0.1'}</Essai>
      <p>
        Les arrondis et les factures sont dans <Link href="/docs/metier">Feron Métier</Link>.
      </p>

      <h3>Les très grands nombres</h3>
      <p>
        À partir de la 0.7.0, un entier peut avoir environ 301 000 chiffres. Au-delà, Feron signale une erreur :
        il ne renvoie jamais un nombre faux en silence. Jusqu'à la 0.6.0, l'erreur vient dès 64 bits, sauf dans un programme qui
        utilise Python.
      </p>
      <Essai>{"9223372036854775807 + 1"}</Essai>

      <h2>Convertir</h2>
      <p>
        <code>entier</code>, <code>décimal</code>, <code>texte</code> et <code>booléen</code> convertissent une valeur.{" "}
        <code>entier</code> coupe les décimales ; pour l'entier le plus proche, employez <code>arrondir</code>.
      </p>
      <Essai>{'afficher(entier("42") + 1, décimal("2.5"), texte(3) + "e")\nafficher(entier(2.9), arrondir(2.9))\nafficher(booléen(""), booléen("non"))'}</Essai>

      <h2>Comparer</h2>
      <p>
        Les comparaisons s'enchaînent. L'égalité accepte tous les types ; l'ordre ne compare que des nombres entre eux,
        des textes entre eux, ou des listes et des tuples élément par élément.
      </p>
      <Essai>{'afficher(0 <= 5 < 10)\nafficher(1 == 1.0, 1 == "1")\nafficher((2026, 1) < (2026, 3))\n"abc" < "abd"'}</Essai>

      <h2>Combiner des conditions</h2>
      <p>
        <code>et</code> et <code>ou</code> n'évaluent la partie droite que si elle est utile, et renvoient l'une des
        deux valeurs. Zéro, <code>faux</code>, <code>rien</code>, un texte vide et une collection vide comptent comme
        faux.
      </p>
      <Essai>{'afficher(faux et 1 / 0)\nafficher(rien ou "valeur par défaut")\nnon (3 > 2)'}</Essai>
      <p>
        Un booléen n'est pas un nombre : <code>vrai + 1</code> est une erreur.
      </p>

      <h2>Choisir une valeur</h2>
      <p>
        <code>a si condition sinon b</code> vaut <code>a</code> ou <code>b</code>. Gardez cette écriture pour les choix
        courts ; au-delà, un <Link href="/docs/instructions">bloc si</Link> se lit mieux.
      </p>
      <Essai>{'pour n dans [0, 1, 7]:\n    afficher(n, "article" si n < 2 sinon "articles")'}</Essai>

      <h2>Écrire sur plusieurs lignes</h2>
      <p>
        Une instruction par ligne. Entre parenthèses, crochets ou accolades, elle peut continuer sur la ligne suivante.
      </p>
      <Essai>{"(\n    1_000\n    + 200\n    + 30\n)"}</Essai>
      <p>
        Tous les opérateurs et leurs priorités sont dans la page <Link href="/docs/operateurs">Opérateurs</Link>.
      </p>

      <h2>Un exemple réaliste : rendre la monnaie</h2>
      <p>
        La division entière donne le nombre de pièces, le reste donne ce qu'il faut encore rendre.
      </p>
      <Essai>{`à_rendre = 1870
pour pièce dans [500, 100, 50, 10]:
    nombre = à_rendre // pièce
    à_rendre = à_rendre % pièce
    si nombre > 0:
        afficher(nombre, "x", pièce)
afficher("Reste :", à_rendre)`}</Essai>

      <Fautes
        liste={[
          {
            titre: "Confondre = et ==",
            code: `prix = 150
si prix = 150:
    afficher("trouvé")`,
            message: `Erreur de syntaxe : « = » donne une valeur, il ne compare pas
  --> programme.fe, ligne 2, colonne 9
  |
2 | si prix = 150:
  |         ^
  = aide : pour comparer, écrivez ==`,
            texte: "`=` range une valeur, `==` compare deux valeurs.",
          },
          {
            titre: "Écrire un nombre avec une virgule",
            code: `prix = 2,5
afficher(prix * 2 + 1)`,
            message: `Erreur de type : « + » ne s'applique pas entre un tuple et un entier
  --> programme.fe, ligne 2, colonne 19
  |
2 | afficher(prix * 2 + 1)
  |                   ^`,
            texte: "Le séparateur décimal est le point. Avec une virgule, `2,5` est un tuple de deux nombres.",
          },
          {
            titre: "Diviser par zéro",
            code: `notes = []
afficher(somme(notes) / longueur(notes))`,
            message: `Erreur de calcul : division par zéro
  --> programme.fe, ligne 2, colonne 23
  |
2 | afficher(somme(notes) / longueur(notes))
  |                       ^`,
            texte: "Vérifiez le diviseur avant de calculer : `si notes:` suffit ici.",
          },
        ]}
      />
    </>
  );
}
