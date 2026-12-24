import type { Metadata } from "next";
import Link from "next/link";
import { Essai } from "@/components/Console";
import { Fautes } from "../_fautes";
import { Tableau } from "../_tableau";

export const metadata: Metadata = {
  title: "Tranches et compréhensions",
  description: "Prendre un morceau d'une collection et construire une liste ou un dictionnaire en une expression.",
};

const TRANCHES = [
  ["`l[1:3]`", "Du rang 1 au rang 2 : la fin n'est pas comprise", "`[20, 30]`"],
  ["`l[:2]`", "Les deux premiers", "`[10, 20]`"],
  ["`l[2:]`", "À partir du rang 2", "`[30, 40, 50]`"],
  ["`l[-2:]`", "Les deux derniers", "`[40, 50]`"],
  ["`l[:-1]`", "Tout sauf le dernier", "`[10, 20, 30, 40]`"],
  ["`l[::2]`", "Un élément sur deux", "`[10, 30, 50]`"],
  ["`l[::-1]`", "À l'envers", "`[50, 40, 30, 20, 10]`"],
  ["`l[:]`", "Une copie", "`[10, 20, 30, 40, 50]`"],
];

export default function Comprehensions() {
  return (
    <>
      <h1>Tranches et compréhensions</h1>
      <p className="chapo">Deux écritures courtes : prendre un morceau d'une collection, en construire une nouvelle.</p>

      <h2>À quoi ça sert</h2>
      <p>
        Une tranche évite une boucle pour prendre le début, la fin ou le milieu d'une liste. Une compréhension évite une boucle
        pour transformer ou filtrer. Le programme est plus court et dit directement ce que l'on veut obtenir.
      </p>

      <h2>Les tranches</h2>
      <p>
        <code>l[début:fin:pas]</code> donne un morceau de liste, de tuple, de texte ou d'intervalle. Chaque partie est
        facultative. Le tableau part de <code>l = [10, 20, 30, 40, 50]</code>.
      </p>
      <Tableau titres={["Écriture", "Ce qu'elle prend", "Résultat"]} lignes={TRANCHES} />
      <Essai>{'l = [10, 20, 30, 40, 50]\nafficher(l[1:3], l[-2:], l[::-1])\nafficher("2026-12-22"[:4])\nl[3:100]'}</Essai>
      <p>
        Une tranche qui dépasse s'arrête au bout, sans erreur. Une position seule, elle, doit exister :{" "}
        <code>l[100]</code> est une erreur.
      </p>
      <h3>Remplacer un morceau</h3>
      <p>
        À gauche de <code>=</code>, une tranche de liste est remplacée par les éléments donnés, même s'ils sont plus ou
        moins nombreux. <code>supprimer</code> l'enlève. Le pas n'est pas permis ici.
      </p>
      <Essai>{'jours = ["lun", "mar", "jeu", "ven"]\njours[2:2] = ["mer"]\nafficher(jours)\njours[:2] = ["début"]\nafficher(jours)\nsupprimer jours[1:]\njours'}</Essai>

      <h2>Les compréhensions de liste</h2>
      <p>
        Une compréhension décrit une liste au lieu de la remplir pas à pas. Ces deux programmes donnent le même
        résultat :
      </p>
      <Essai>{`prix = [150, 600, 1450]

doubles = []
pour p dans prix:
    doubles.ajouter(p * 2)
afficher(doubles)

afficher([p * 2 pour p dans prix])`}</Essai>
      <h3>Filtrer</h3>
      <p>
        Un <code>si</code> placé à la fin ne garde que certains éléments. Pour transformer différemment selon le cas,
        placez plutôt <code>a si condition sinon b</code> au début.
      </p>
      <Essai>{'notes = [12, 9, 17, 6]\nafficher([n pour n dans notes si n >= 10])\nafficher(["admis" si n >= 10 sinon "à revoir" pour n dans notes])'}</Essai>
      <h3>Plusieurs boucles</h3>
      <p>
        Les <code>pour</code> se lisent de gauche à droite, comme des boucles l'une dans l'autre.
      </p>
      <Essai>{'afficher([f"{c}{l}" pour c dans "AB" pour l dans [1, 2, 3]])\n\ngrille = [[0] * 3 pour _ dans intervalle(2)]\ngrille[0][1] = 5\ngrille'}</Essai>

      <h2>Les compréhensions de dictionnaire</h2>
      <p>Entre accolades, avec une clé et une valeur séparées par un deux-points.</p>
      <Essai>{`notes = {"Awa": 16, "Boris": 9, "Chantal": 13}
afficher({nom: n pour nom, n dans notes.éléments() si n >= 10})
afficher({mot: longueur(mot) pour mot dans ["fer", "feu", "forge"]})`}</Essai>

      <h2>Directement dans un appel</h2>
      <p>
        Une fonction qui attend une collection accepte une compréhension sans crochets. La liste est construite en
        entier avant l'appel : ce n'est pas un générateur.
      </p>
      <Essai>{'mots = ["fer", "feu", "forge"]\nafficher(somme(longueur(m) pour m dans mots))\n", ".joindre(m.majuscules() pour m dans mots)'}</Essai>

      <h2>À savoir</h2>
      <ul>
        <li>La variable d'une compréhension n'existe que dans la compréhension.</li>
        <li>
          Au-delà d'une boucle et d'un filtre, une vraie <Link href="/docs/instructions">boucle pour</Link> se lit
          mieux.
        </li>
        <li>Il n'y a pas de compréhension d'ensemble : donnez une liste à <code>ensembles.en_ensemble</code>.</li>
      </ul>

      <h2>Un exemple réaliste : nettoyer une saisie</h2>
      <p>
        Des lignes copiées depuis un tableau deviennent un dictionnaire propre. Les lignes vides et les commentaires sont
        écartés.
      </p>
      <Essai>{`saisie = """
pain ; 150
# prix à vérifier
lait ; 600

huile;1450
"""

lignes = [l.nettoyer() pour l dans saisie.séparer("\\n")]
utiles = [l.séparer(";") pour l dans lignes si l et non l.commence_par("#")]
prix = {nom.nettoyer(): entier(valeur) pour nom, valeur dans utiles}

afficher(prix)
afficher("Les plus chers :", trier(prix, clé=fonction(nom): prix[nom])[-2:])`}</Essai>

      <Fautes
        liste={[
          {
            titre: "Placer sinon à la fin",
            code: `notes = [12, 9]
afficher([n pour n dans notes si n >= 10 sinon 0])`,
            message: `Erreur de syntaxe : « sinon » inattendu après une expression
  --> programme.fe, ligne 2, colonne 42
  |
2 | afficher([n pour n dans notes si n >= 10 sinon 0])
  |                                          ^^^^^
  = aide : il manque peut-être un opérateur ou une virgule`,
            texte: "Le `si` final filtre et n'a pas de `sinon`. Pour choisir une valeur, placez-le au début : `[n si n >= 10 sinon 0 pour n dans notes]`.",
          },
          {
            titre: "Employer la variable après la compréhension",
            code: `carrés = [n * n pour n dans [1, 2, 3]]
afficher(n)`,
            message: `Erreur de nom : le nom « n » n'est pas défini
  --> programme.fe, ligne 2, colonne 10
  |
2 | afficher(n)
  |          ^
  = aide : donnez-lui d'abord une valeur : n = ...`,
            texte: "La variable d'une compréhension disparaît avec elle.",
          },
          {
            titre: "Donner un pas nul",
            code: `afficher([1, 2, 3][::0])`,
            message: `Erreur de valeur : le pas d'une tranche ne peut pas être 0
  --> programme.fe, ligne 1, colonne 19
  |
1 | afficher([1, 2, 3][::0])
  |                   ^`,
            texte: "Le pas ne peut pas être zéro. `-1` parcourt à l'envers.",
          },
        ]}
      />
    </>
  );
}
