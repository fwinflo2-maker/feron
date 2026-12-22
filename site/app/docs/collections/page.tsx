import type { Metadata } from "next";
import Link from "next/link";
import { Essai } from "@/components/Console";

export const metadata: Metadata = {
  title: "Listes et dictionnaires",
  description: "Ranger plusieurs valeurs en Feron : listes, tuples, dictionnaires, positions et tranches.",
};

export default function Collections() {
  return (
    <>
      <h1>Listes et dictionnaires</h1>
      <p className="chapo">Ranger plusieurs valeurs ensemble, les retrouver et les parcourir.</p>

      <h2>Les listes</h2>
      <p>
        Une liste s'écrit entre crochets et accepte des valeurs de tous les types. La première position est 0. Un
        nombre négatif compte depuis la fin.
      </p>
      <Essai>{`fruits = ["mangue", "papaye", "ananas"]
afficher(fruits[0], fruits[-1])
fruits[1] = "goyave"
fruits.ajouter("banane")
afficher(fruits, longueur(fruits))`}</Essai>

      <h3>Prendre un morceau</h3>
      <p>
        <code>liste[début:fin]</code> donne une nouvelle liste, sans l'élément de la position de fin. Sans début ou
        sans fin, la tranche va jusqu'au bout. Les textes et les tuples se découpent de la même manière.
      </p>
      <Essai>{'n = [10, 20, 30, 40, 50]\nafficher(n[1:3], n[:2], n[-2:])\n"Feron"[:3]'}</Essai>

      <h3>Assembler et chercher</h3>
      <p>
        <code>+</code> met deux listes bout à bout, <code>*</code> répète une liste, <code>dans</code> dit si une
        valeur est présente. Pour la réponse contraire, écrivez <code>non x dans liste</code>.
      </p>
      <Essai>{"afficher([1, 2] + [3])\nafficher([0] * 5)\nnon 4 dans [1, 2, 3]"}</Essai>

      <h3>Deux noms, une seule liste</h3>
      <p>
        <code>b = a</code> ne copie pas la liste : les deux noms désignent la même. <code>copier()</code> en crée une
        autre.
      </p>
      <Essai>{"a = [1, 2]\nb = a\nc = a.copier()\na.ajouter(3)\nafficher(b, c)"}</Essai>

      <h2>Les tuples</h2>
      <p>
        Un tuple s'écrit entre parenthèses et ne change plus une fois créé. Il sert à grouper quelques valeurs qui vont
        ensemble. Un tuple d'un seul élément garde sa virgule : <code>(1,)</code>.
      </p>
      <Essai>{'point = (3, 4)\nx, y = point\nafficher(x * x + y * y)\npoint[0] = 5'}</Essai>

      <h2>Les dictionnaires</h2>
      <p>
        Un dictionnaire associe des clés à des valeurs, et garde l'ordre d'ajout. Une clé est un texte, un nombre, un
        booléen, <code>rien</code> ou un tuple de ces valeurs.
      </p>
      <Essai>{`capitales = {"Cameroun": "Yaoundé", "France": "Paris"}
capitales["Sénégal"] = "Dakar"
afficher(capitales["Cameroun"])

pour pays, ville dans capitales.éléments():
    afficher(ville, "est la capitale de ce pays :", pays)`}</Essai>
      <p>
        Lire une clé absente est une erreur. <code>obtenir</code> donne une valeur de remplacement,{" "}
        <code>dans</code> vérifie la présence d'une clé.
      </p>
      <Essai>{'âges = {"Awa": 20}\nafficher(âges.obtenir("Boris", 0))\nafficher("Boris" dans âges)\nâges["Boris"]'}</Essai>
      <p>
        Toutes les méthodes sont dans la page <Link href="/docs/fonctions-fournies">Fonctions fournies</Link>.
      </p>
    </>
  );
}
