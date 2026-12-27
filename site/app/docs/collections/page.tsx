import type { Metadata } from "next";
import Link from "next/link";
import { Essai } from "@/components/Console";
import { Fautes } from "../_fautes";
import { Tableau } from "../_tableau";

export const metadata: Metadata = {
  title: "Listes et dictionnaires",
  description: "Ranger plusieurs valeurs en Feron : listes, tuples et dictionnaires, lecture, modification et tri.",
};

const CHOISIR = [
  ["Liste", "Des éléments dans un ordre, dont le nombre varie", "`[12, 9, 17]`"],
  ["Tuple", "Quelques valeurs qui vont ensemble et ne changent pas", "`(3.87, 11.52)`"],
  ["Dictionnaire", "Des valeurs retrouvées par une clé", "`{\"Awa\": 16}`"],
  ["Objet", "Des valeurs et les actions qui vont avec", "`Compte(\"Awa\", 100)`"],
];

export default function Collections() {
  return (
    <>
      <h1>Listes et dictionnaires</h1>
      <p className="chapo">Ranger plusieurs valeurs ensemble, les retrouver, les parcourir et les trier.</p>

      <h2>À quoi ça sert</h2>
      <p>
        Dès qu'il y a plusieurs valeurs du même genre, une collection remplace une série de variables. Le programme fonctionne
        alors aussi bien avec trois éléments qu'avec mille.
      </p>

      <h2>Quelle collection choisir</h2>
      <Tableau titres={["Collection", "Pour", "Exemple"]} lignes={CHOISIR} />
      <p>
        Le dernier cas est traité dans <Link href="/docs/classes">Classes et objets</Link>.
      </p>

      <h2>Les listes</h2>
      <p>
        Une liste s'écrit entre crochets et accepte des valeurs de tous les types. La première position est 0. Un nombre
        négatif compte depuis la fin.
      </p>
      <Essai>{`fruits = ["mangue", "papaye", "ananas"]
afficher(fruits[0], fruits[-1])
fruits[1] = "goyave"
fruits.ajouter("banane")
afficher(fruits, longueur(fruits))`}</Essai>

      <h3>Ajouter et retirer</h3>
      <p>
        <code>ajouter</code> place un élément à la fin, <code>insérer</code> à une position. <code>retirer</code> enlève
        un élément par sa position et le donne. <code>supprimer</code> l'enlève sans le donner.
      </p>
      <Essai>{`file = ["Awa", "Boris", "Chantal"]
file.insérer(0, "David")
premier = file.retirer(0)
dernier = file.retirer()
supprimer file[0]
afficher(premier, dernier, file)`}</Essai>

      <h3>Assembler et chercher</h3>
      <p>
        <code>+</code> met deux listes bout à bout, <code>*</code> répète une liste, <code>dans</code> dit si une valeur
        est présente. Pour la réponse contraire, écrivez <code>non x dans liste</code>. <code>position</code> donne le
        rang d'une valeur, ou <code>rien</code>.
      </p>
      <Essai>{'afficher([1, 2] + [3], [0] * 5)\nafficher(non 4 dans [1, 2, 3])\nafficher(["a", "b"].position("b"), ["a", "b"].position("z"))'}</Essai>

      <h3>Trier</h3>
      <p>
        La méthode <code>trier</code> range la liste elle-même. La fonction <code>trier</code> donne une nouvelle liste
        et accepte n'importe quelle collection. Les deux ont les mêmes options : <code>clé</code>, une fonction qui
        donne ce qu'il faut comparer, et <code>inverse</code>.
      </p>
      <Essai>{`noms = ["Zoé", "Chantal", "Boris"]
afficher(trier(noms), trier(noms, clé=longueur))
afficher(noms)

élèves = [("Awa", 16), ("Boris", 9), ("Chantal", 13)]
élèves.trier(clé=fonction(e): e[1], inverse=vrai)
afficher(élèves)`}</Essai>

      <h3>Deux noms, une seule liste</h3>
      <p>
        <code>b = a</code> ne copie pas la liste : les deux noms désignent la même. <code>copier()</code> en crée une
        autre. Une liste contenue dans une autre n'est pas copiée avec elle.
      </p>
      <Essai>{"a = [1, 2]\nb = a\nc = a.copier()\na.ajouter(3)\nafficher(b, c)"}</Essai>

      <h2>Les tuples</h2>
      <p>
        Un tuple s'écrit entre parenthèses et ne change plus une fois créé. Un tuple d'un seul élément garde sa virgule
        : <code>(1,)</code>.
      </p>
      <Essai>{"point = (3, 4)\nx, y = point\nafficher(x * x + y * y)\npoint[0] = 5"}</Essai>

      <h2>Les dictionnaires</h2>
      <p>
        Un dictionnaire associe des clés à des valeurs, et garde l'ordre d'ajout. Une clé est un texte, un nombre, un
        booléen, <code>rien</code>, un objet ou un tuple de ces valeurs. Une liste ne peut pas servir de clé.
      </p>
      <p>
        Depuis la <Link href="/docs/version-0-10">0.10.0</Link>, une <code>fiche</code>, ou un objet dont la classe définit{" "}
        <code>__égal__</code>, ne sert plus de clé : deux objets égaux y donnaient deux clés. Prenez un de ses champs.
      </p>
      <Essai>{`capitales = {"Cameroun": "Yaoundé", "France": "Paris"}
capitales["Sénégal"] = "Dakar"
afficher(capitales["Cameroun"], longueur(capitales))

pour pays, ville dans capitales.éléments():
    afficher(f"{ville} ({pays})")`}</Essai>
      <h3>Une clé qui manque</h3>
      <p>
        Lire une clé absente est une erreur. <code>obtenir</code> donne une valeur de remplacement, <code>dans</code>{" "}
        vérifie la présence d'une clé.
      </p>
      <Essai>{'âges = {"Awa": 20}\nafficher(âges.obtenir("Boris", 0))\nafficher("Boris" dans âges)\nâges["Boris"]'}</Essai>
      <h3>Compter et regrouper</h3>
      <p>
        <code>obtenir</code> permet aussi de compter sans préparer chaque clé.
      </p>
      <Essai>{`nombres = {}
pour lettre dans "ananas":
    nombres[lettre] = nombres.obtenir(lettre, 0) + 1
afficher(nombres)
afficher(trier(nombres.éléments(), clé=fonction(p): p[1], inverse=vrai))`}</Essai>
      <h3>Créer un dictionnaire autrement</h3>
      <p>
        <code>dictionnaire</code> accepte des valeurs nommées, des paires, ou un dictionnaire à copier et compléter.
      </p>
      <Essai>{'réglages = dictionnaire(couleur="rouge", taille=12)\nafficher(dictionnaire(réglages, taille=14))\nafficher(dictionnaire(associer(["a", "b"], [1, 2])))'}</Essai>

      <p>
        Pour prendre un morceau d'une liste ou en construire une à partir d'une autre, lisez{" "}
        <Link href="/docs/comprehensions">Tranches et compréhensions</Link>. Toutes les méthodes sont dans{" "}
        <Link href="/docs/fonctions-fournies">Fonctions fournies</Link>.
      </p>

      <h2>Un exemple réaliste : regrouper des ventes</h2>
      <p>
        Un dictionnaire de listes regroupe les ventes par ville. Le tri final classe les villes par montant.
      </p>
      <Essai>{`ventes = [
    ("Douala", "pain", 18000),
    ("Yaoundé", "lait", 30000),
    ("Douala", "lait", 21000),
    ("Garoua", "pain", 9000),
]

par_ville = {}
pour ville, produit, montant dans ventes:
    si non ville dans par_ville:
        par_ville[ville] = []
    par_ville[ville].ajouter(montant)

classement = trier(par_ville.éléments(), clé=fonction(p): somme(p[1]), inverse=vrai)
pour rang, (ville, montants) dans énumérer(classement, 1):
    afficher(f"{rang}. {ville:<8} {somme(montants):>6} F en {longueur(montants)} vente(s)")`}</Essai>

      <Fautes
        liste={[
          {
            titre: "Dépasser la fin d'une liste",
            code: `fruits = ["mangue", "papaye"]
afficher(fruits[2])`,
            message: `Erreur d'accès : aucun élément au rang 2
  --> programme.fe, ligne 2, colonne 16
  |
2 | afficher(fruits[2])
  |                ^
  = aide : les rangs vont de 0 à 1`,
            texte: "Le premier rang est 0 : une liste de deux éléments va de 0 à 1. Le dernier se lit avec `-1`.",
          },
          {
            titre: "Garder le résultat de trier()",
            code: `notes = [12, 9, 17]
notes = notes.trier()
afficher(notes[0])`,
            message: `Erreur de type : rien n'a pas d'éléments
  --> programme.fe, ligne 3, colonne 15
  |
3 | afficher(notes[0])
  |               ^`,
            texte: "La méthode range la liste sur place et donne `rien`. Écrivez `notes.trier()` seul, ou `notes = trier(notes)`.",
          },
          {
            titre: "Prendre une liste comme clé",
            code: `distances = {}
distances[["Douala", "Yaoundé"]] = 240`,
            message: `Erreur de type : une liste ne peut pas servir de clé
  --> programme.fe, ligne 2, colonne 11
  |
2 | distances[["Douala", "Yaoundé"]] = 240
  |           ^
  = aide : une clé est un texte, un nombre, un booléen ou un tuple de ces valeurs`,
            texte: "Une clé ne doit pas pouvoir changer. Employez un tuple : `(\"Douala\", \"Yaoundé\")`.",
          },
          {
            titre: "Répartir le mauvais nombre de valeurs",
            code: `nom, note = ("Awa", 16, "bien")`,
            message: `Erreur de valeur : davantage de valeurs pour 2 variables
  --> programme.fe, ligne 1, colonne 1
  |
1 | nom, note = ("Awa", 16, "bien")
  | ^^^
  = aide : il faut autant de variables à gauche que de valeurs à droite`,
            texte: "Il faut autant de noms que de valeurs.",
          },
        ]}
      />
    </>
  );
}
