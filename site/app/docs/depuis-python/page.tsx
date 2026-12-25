import type { Metadata } from "next";
import Link from "next/link";
import { Code } from "@/components/Code";
import { Essai } from "@/components/Console";
import { Tableau } from "../_tableau";

export const metadata: Metadata = {
  title: "Venir de Python",
  description: "Ce qui reste pareil, ce qui change et ce qui n'existe pas quand on passe de Python à Feron.",
};

const ECRITURES = [
  ["`if` / `elif` / `else`", "`si` / `sinon si` / `sinon`"],
  ["`for x in l:`", "`pour x dans l:`"],
  ["`while a < b:`", "`tant que a < b:`"],
  ["`def f(x):`", "`fonction f(x):`"],
  ["`lambda x: x + 1`", "`fonction(x): x + 1`"],
  ["`class B(A):`", "`classe B(A):`"],
  ["`def __init__(self, x):`", "`fonction __créer__(soi, x):`"],
  ["`super().__init__(x)`", "`parent().__créer__(x)`"],
  ["`try` / `except E as e` / `finally`", "`essayer` / `sauf E comme e` / `finalement`"],
  ["`raise ValueError(\"...\")`", "`échouer(ErreurValeur(\"...\"))`"],
  ["`with open(p) as f:`", "`avec ouvrir(p) comme f:`"],
  ["`from m import f as g`", "`depuis m importer f comme g`"],
  ["`x not in l`", "`non x dans l`"],
  ["`None`, `x is None`", "`rien`, `x == rien`"],
  ["`pass`", "`rien`, seul sur sa ligne"],
  ["`del d[k]`", "`supprimer d[k]`"],
  ["`print(a, b, sep=\"-\", end=\"\")`", "`afficher(a, b, séparateur=\"-\", fin=\"\")`"],
  ["`sorted(l, key=f, reverse=True)`", "`trier(l, clé=f, inverse=vrai)`"],
];

const DIFFERENCES = [
  ["Entiers", "Taille illimitée", "Environ 301 000 chiffres à partir de la 0.7.0, en préparation. Jusqu'à la 0.6.0, 64 bits, sauf dans un programme qui utilise Python. Au-delà, une erreur"],
  ["Booléens et nombres", "`True + 1` vaut 2", "Erreur de type, et `vrai == 1` est faux"],
  ["Infini", "`1e308 * 10` vaut `inf`", "Erreur de calcul"],
  ["Arrondi", "`round(2.5)` vaut 2", "`arrondir(2.5)` vaut 3"],
  ["Recherche", "`l.index(x)` échoue si x manque", "`l.position(x)` donne `rien`"],
  ["Retrait", "`l.remove(x)` enlève une valeur", "`l.retirer(rang)` enlève un rang, comme `pop`"],
  ["Énumérer, associer", "`enumerate` et `zip` calculent à la demande", "`énumérer` et `associer` donnent une liste"],
  ["Compréhension entre parenthèses", "Un générateur", "Une liste"],
  ["Indentation", "Espaces ou tabulations", "Espaces uniquement"],
  ["Blocs courts", "`if a: f()` tient sur une ligne", "Le bloc commence toujours à la ligne suivante"],
  ["Affectation", "`a = b = 0`", "Une seule affectation par ligne"],
];

const ABSENTS = [
  ["`yield` et les générateurs", "Retournez une liste"],
  ["`global` et `nonlocal`", "Retournez la valeur, ou rangez-la dans un objet"],
  ["Les ensembles `{1, 2}`", "Le module `ensembles` : `en_ensemble([1, 2])`"],
  ["`match` / `case`", "`si` / `sinon si`, ou un dictionnaire de fonctions"],
  ["`assert`", "`si` puis `échouer`"],
  ["`try` / `else`", "Placez la suite après le bloc `essayer`"],
  ["`for` / `else`", "Une variable qui note le résultat"],
  ["`[*a, *b]` et `{**a}`", "`a + b` et `dictionnaire(a)`"],
  ["`a, *reste = l`", "`a = l[0]` puis `reste = l[1:]`"],
  ["`from m import *`", "Nommez ce que vous importez"],
  ["`f(a, /)`", "Tous les paramètres ordinaires acceptent leur nom"],
  ["`f\"{x!r}\"` et `f\"{x=}\"`", "Écrivez le nom et la valeur vous-même"],
];

export default function DepuisPython() {
  return (
    <>
      <h1>Venir de Python</h1>
      <p className="chapo">
        Si vous lisez Python, vous lisez déjà Feron. Cette page résume ce qui change, puis ce qui n'existe pas.
      </p>

      <h2>Les mêmes idées, d'autres mots</h2>
      <p>
        Blocs par indentation, priorités des opérateurs, division entière, tranches, portée des variables, valeurs par
        défaut calculées une seule fois : tout cela fonctionne comme en Python.
      </p>
      <Tableau titres={["Python", "Feron"]} lignes={ECRITURES} />
      <p>
        La liste complète est dans <Link href="/docs/mots-cles">Mots-clés</Link>,{" "}
        <Link href="/docs/fonctions-fournies">Fonctions fournies</Link> et, pour les méthodes spéciales, dans{" "}
        <Link href="/docs/classes">Classes et objets</Link>.
      </p>

      <h3>rien : une valeur, et un bloc vide</h3>
      <p>
        Python a deux mots sans rapport : <code>None</code> est une valeur, <code>pass</code> est une instruction. En
        Feron, <code>rien</code> est toujours une valeur, celle de <code>None</code>. Une valeur seule sur sa ligne n'a
        aucun effet : voilà pourquoi <code>rien</code> suffit aussi à remplir un bloc vide, là où Python écrit{" "}
        <code>pass</code>.
      </p>
      <Essai>{`téléphone = rien            # en Python : téléphone = None

fonction prévenir(client):
    rien                    # en Python : pass

si téléphone == rien:
    afficher("Pas de numéro.")
afficher(prévenir("Awa"))   # sans retourner, une fonction donne rien`}</Essai>

      <h2>Le même mot, un autre comportement</h2>
      <Tableau titres={["Sujet", "Python", "Feron"]} lignes={DIFFERENCES} />

      <h2>Ce qui n'existe pas</h2>
      <Tableau titres={["En Python", "En Feron"]} lignes={ABSENTS} />

      <h2>Comparer un même programme</h2>
      <p>Seuls les mots changent : la structure est la même, ligne à ligne.</p>
      <Code langue="python" titre="Python">{`def mention(note):
    if note >= 14:
        return "bien"
    elif note >= 10:
        return "admis"
    return "à revoir"

notes = {"Awa": 16, "Boris": 9}
for nom, note in sorted(notes.items()):
    print(f"{nom} : {mention(note)}")`}</Code>
      <Essai>{`fonction mention(note):
    si note >= 14:
        retourner "bien"
    sinon si note >= 10:
        retourner "admis"
    retourner "à revoir"

notes = {"Awa": 16, "Boris": 9}
pour nom, note dans trier(notes.éléments()):
    afficher(f"{nom} : {mention(note)}")`}</Essai>

      <h2>Les réflexes à perdre</h2>
      <h3>Écrire un mot Python</h3>
      <p>Feron reconnaît l'habitude et donne le bon mot.</p>
      <Essai>{"for x in [1, 2]:\n    print(x)"}</Essai>
      <h3>Appeler une méthode par son nom anglais</h3>
      <p>
        Les méthodes des textes, des listes et des dictionnaires ont un nom français. Dans un programme qui utilise
        Python, les noms anglais marchent aussi.
      </p>
      <Essai>{"notes = [12, 9]\nnotes.append(15)"}</Essai>
      <h3>Additionner un booléen</h3>
      <p>
        En Python, <code>True</code> vaut 1. Feron refuse ce mélange, qui cache souvent une erreur. Pour compter,
        filtrez.
      </p>
      <Essai>{"notes = [12, 9, 17]\nafficher(longueur([n pour n dans notes si n >= 10]))\nsomme([n >= 10 pour n dans notes])"}</Essai>

      <h2>Passer de Feron à Python</h2>
      <p>
        Le chemin inverse est tout aussi court. Qui a appris les boucles, les fonctions et les classes en Feron retrouve
        les mêmes en Python : il reste à apprendre une trentaine de mots, dans les tableaux ci-dessus. Il n'y a pas
        d'outil qui convertit un programme Feron en programme Python.
      </p>

      <h2>Vos bibliothèques restent là</h2>
      <p>
        Les bibliothèques Python s'importent avec leurs propres noms : <code>np.array</code> reste{" "}
        <code>np.array</code>. Voir <Link href="/docs/python">Utiliser une bibliothèque</Link>. Les commandes équivalentes à celles
        de pip sont dans <Link href="/docs/bibliotheques-fonctionnement">Comment ça marche</Link>. En revanche, un fichier{" "}
        <code>.py</code> ne s'exécute pas avec la commande <code>feron</code>.
      </p>
    </>
  );
}
