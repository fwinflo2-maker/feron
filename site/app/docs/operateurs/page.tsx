import type { Metadata } from "next";
import Link from "next/link";
import { Essai } from "@/components/Console";
import { Fautes } from "../_fautes";
import { Tableau } from "../_tableau";

export const metadata: Metadata = {
  title: "Opérateurs",
  description: "Tous les opérateurs de Feron, leur priorité, leurs effets selon le type et leurs raccourcis.",
};

export default function Operateurs() {
  return (
    <>
      <h1>Opérateurs</h1>
      <p className="chapo">Les signes et les mots qui combinent des valeurs, du plus fort au plus faible.</p>

      <h2>Les priorités</h2>
      <p>
        Une ligne du tableau s'applique avant celles qui sont en dessous. Sur une même ligne, le calcul va de gauche à
        droite, sauf pour <code>**</code>, qui va de droite à gauche. Les parenthèses passent avant tout.
      </p>
      <Tableau
        titres={["Opérateur", "Rôle", "Exemple"]}
        lignes={[
          ["`f(...)`, `l[...]`, `o.nom`", "Appel, élément, attribut", "`notes[0]`"],
          ["`**`", "Puissance", "`2 ** 10` vaut `1024`"],
          ["`-x`, `+x`, `~x`", "Signe, inversion des bits", "`-3`"],
          ["`*`, `/`, `//`, `%`, `@`", "Produit, division, division entière, reste, produit de matrices", "`7 // 2` vaut `3`"],
          ["`+`, `-`", "Somme, différence", "`2 + 3`"],
          ["`<<`, `>>`", "Décalage de bits", "`1 << 4` vaut `16`"],
          ["`&`", "Et, bit par bit", "`6 & 3` vaut `2`"],
          ["`^`", "Ou exclusif, bit par bit", "`6 ^ 3` vaut `5`"],
          ["`|`", "Ou, bit par bit", "`6 | 3` vaut `7`"],
          ["`==`, `!=`, `<`, `<=`, `>`, `>=`, `dans`", "Comparaison, appartenance", "`0 <= n < 10`"],
          ["`non`", "Inverse une condition", "`non vide`"],
          ["`et`", "Les deux conditions", "`a et b`"],
          ["`ou`", "Au moins une condition", "`a ou b`"],
          ["`a si condition sinon b`", "Choix d'une valeur", "`\"oui\" si ok sinon \"non\"`"],
        ]}
      />
      <Essai>{'afficher(2 + 3 * 4 ** 2)\nafficher(-2 ** 2, (-2) ** 2)\nafficher(2 ** 3 ** 2)\nafficher(non 1 == 2 et vrai)'}</Essai>
      <p>
        <code>-2 ** 2</code> vaut <code>-4</code>, comme en mathématiques : la puissance passe avant le signe.
      </p>

      <h2>Selon le type</h2>
      <Tableau
        titres={["Écriture", "Nombres", "Textes, listes et tuples"]}
        lignes={[
          ["`a + b`", "Additionne", "Assemble deux valeurs du même type"],
          ["`a * n`", "Multiplie", "Répète n fois"],
          ["`a == b`", "Compare les nombres ; `1 == 1.0` est vrai", "Compare élément par élément"],
          ["`a < b`", "Compare les nombres", "Compare dans l'ordre, du premier élément au dernier"],
          ["`x dans a`", "Ne s'applique pas", "Cherche un élément, ou un morceau de texte"],
        ]}
      />
      <p>
        Pour un dictionnaire, <code>dans</code> cherche parmi les clés. Une classe peut définir ses opérateurs avec des{" "}
        <Link href="/docs/classes">méthodes spéciales</Link>.
      </p>
      <p>
        <code>@</code> n'a pas de sens pour les valeurs de Feron : il sert aux tableaux de NumPy et aux classes qui
        définissent <code>__matmul__</code>.
      </p>

      <h2>Les raccourcis d'affectation</h2>
      <p>
        <code>x += 2</code> équivaut à <code>x = x + 2</code>. Il existe un raccourci pour chaque opérateur de calcul :{" "}
        <code>+=</code>, <code>-=</code>, <code>*=</code>, <code>/=</code>, <code>//=</code>, <code>%=</code>,{" "}
        <code>**=</code>, <code>@=</code>, <code>&=</code>, <code>|=</code>, <code>^=</code>, <code>{"<<="}</code>,{" "}
        <code>{">>="}</code>.
      </p>
      <p>
        Sur une liste, <code>+=</code> ajoute les éléments à la liste elle-même : les autres variables qui la désignent
        les voient aussi.
      </p>
      <Essai>{'a = [1, 2]\nb = a\na += [3]\nafficher(b)\na = a + [4]\nafficher(a, b)'}</Essai>

      <h2>Conditions et valeurs</h2>
      <p>
        <code>et</code> et <code>ou</code> donnent l'une de leurs deux valeurs, pas forcément un booléen.{" "}
        <code>a ou b</code> vaut <code>a</code> si elle compte comme vraie, sinon <code>b</code>.
      </p>
      <Essai>{'surnom = ""\nafficher(surnom ou "inconnu")\nafficher([] et "jamais lu")'}</Essai>
      <p className="note">
        Attention avec les nombres : <code>quantité ou 1</code> donne 1 quand la quantité vaut 0. Si zéro est une réponse
        valable, écrivez <code>1 si quantité == rien sinon quantité</code>.
      </p>

      <Fautes
        liste={[
          {
            titre: "Écrire « pas dans »",
            code: `si 4 pas dans [1, 2, 3]:
    afficher("absent")`,
            message: `Erreur de syntaxe : « pas » inattendu après une expression
  --> programme.feron, ligne 1, colonne 6
  |
1 | si 4 pas dans [1, 2, 3]:
  |      ^^^
  = aide : il manque peut-être un opérateur ou une virgule`,
            texte: "La négation se place devant : `si non 4 dans [1, 2, 3]:`.",
          },
          {
            titre: "Comparer des types différents",
            code: `âge = "18"
si âge >= 18:
    afficher("majeur")`,
            message: `Erreur de type : « >= » ne compare pas un texte et un entier
  --> programme.feron, ligne 2, colonne 8
  |
2 | si âge >= 18:
  |        ^^`,
            texte: "Une réponse tapée au clavier est un texte. Convertissez-la : `entier(âge) >= 18`.",
          },
          {
            titre: "Additionner une liste et un élément",
            code: `notes = [12, 9]
notes = notes + 15`,
            message: `Erreur de type : « + » ne s'applique pas entre une liste et un entier
  --> programme.feron, ligne 2, colonne 15
  |
2 | notes = notes + 15
  |               ^
  = aide : pour ajouter un élément, écrivez liste.ajouter(valeur)`,
            texte: "`+` assemble deux listes : `notes + [15]`. Pour ajouter un seul élément, `notes.ajouter(15)` est plus clair.",
          },
        ]}
      />
    </>
  );
}
