import type { Metadata } from "next";
import Link from "next/link";
import { Essai } from "@/components/Console";
import { Fautes } from "../_fautes";

export const metadata: Metadata = {
  title: "Fonctions",
  description: "Définir et appeler une fonction en Feron : résultat, portée des variables, fonctions sans nom.",
};

export default function Fonctions() {
  return (
    <>
      <h1>Fonctions</h1>
      <p className="chapo">Donner un nom à un calcul pour le réutiliser.</p>

      <h2>À quoi ça sert</h2>
      <p>
        Une fonction évite de recopier un calcul, lui donne un nom clair et permet de le vérifier à part. Écrivez-en une dès que
        les mêmes lignes apparaissent deux fois, ou quand un morceau de programme mérite un nom.
      </p>

      <h2>Définir et appeler</h2>
      <p>
        <code>fonction</code> est suivi d'un nom, de paramètres entre parenthèses, puis d'un bloc. <code>retourner</code>{" "}
        donne le résultat et quitte la fonction. L'appel reprend le nom, avec une valeur pour chaque paramètre.
      </p>
      <Essai>{`fonction aire(largeur, hauteur):
    """Donne l'aire d'un rectangle."""
    retourner largeur * hauteur

afficher(aire(3, 4))
aire(10, 2) + 1`}</Essai>
      <p>
        Le texte placé en première ligne décrit la fonction pour ceux qui la lisent. Il est facultatif et n'a aucun effet
        sur le calcul.
      </p>

      <h3>Sans résultat</h3>
      <p>
        Une fonction sans <code>retourner</code> donne <code>rien</code>. <code>retourner</code> seul la quitte plus
        tôt.
      </p>
      <Essai>{`fonction saluer(nom):
    si non nom:
        retourner
    afficher("Bonjour", nom)

saluer("Awa")
saluer("")
afficher(saluer(""))`}</Essai>

      <h3>Plusieurs résultats</h3>
      <p>Séparés par une virgule, les résultats forment un tuple, que l'on répartit dans plusieurs variables.</p>
      <Essai>{`fonction bornes(valeurs):
    retourner minimum(valeurs), maximum(valeurs)

bas, haut = bornes([12, 9, 17])
afficher("de", bas, "à", haut)`}</Essai>

      <h2>Les variables d'une fonction</h2>
      <p>
        Une variable affectée dans une fonction n'existe que dans cette fonction. Le reste du programme peut être lu,
        mais pas modifié.
      </p>
      <Essai>{`taux = 10

fonction ajouter_taxe(prix):
    total = prix + prix * taux / 100
    retourner total

afficher(ajouter_taxe(200))
total`}</Essai>
      <h3>Modifier une valeur de l'extérieur</h3>
      <p>
        Feron n'a pas d'équivalent de <code>global</code>. Le programme suivant échoue, car <code>compteur</code> est
        ici une nouvelle variable, encore vide.
      </p>
      <Essai>{`compteur = 0

fonction suivant():
    compteur += 1
    retourner compteur

suivant()`}</Essai>
      <p>
        Retournez plutôt la nouvelle valeur. Si plusieurs fonctions partagent un état, rangez-le dans un{" "}
        <Link href="/docs/classes">objet</Link>, une liste ou un dictionnaire, que l'on peut modifier de partout. Depuis la 0.8.0,{" "}
        <Link href="/docs/version-0-8">modifie</Link>, expérimental, change une variable du programme.
      </p>
      <Essai>{`compteur = {"n": 0}

fonction suivant():
    compteur["n"] += 1
    retourner compteur["n"]

suivant()
suivant()`}</Essai>

      <h2>Les fonctions sans nom</h2>
      <p>
        <code>fonction(x): x * 2</code> est une expression : elle crée une fonction sans la nommer. Elle contient une
        seule expression, qui est son résultat, sans <code>retourner</code>.
      </p>
      <Essai>{`villes = [("Douala", 4000), ("Garoua", 1000), ("Yaoundé", 1600)]
afficher(trier(villes, clé=fonction(v): v[1]))`}</Essai>

      <h2>Une fonction est une valeur</h2>
      <p>On peut la ranger dans une variable ou un dictionnaire, la passer à une autre fonction, ou la retourner.</p>
      <Essai>{`opérations = {
    "+": fonction(a, b): a + b,
    "x": fonction(a, b): a * b,
}
pour signe, calcul dans opérations.éléments():
    afficher(f"6 {signe} 7 = {calcul(6, 7)}")`}</Essai>
      <p>
        Une fonction créée dans une autre se souvient des variables qui l'entourent, même après la fin de la première.
      </p>
      <Essai>{`fonction multiplier_par(facteur):
    fonction calcul(n):
        retourner n * facteur
    retourner calcul

triple = multiplier_par(3)
triple(14)`}</Essai>

      <h2>Une fonction qui s'appelle elle-même</h2>
      <p>
        Elle doit prévoir un cas où elle s'arrête. Sans cela, Feron interrompt le programme avec « Limite atteinte ».
      </p>
      <Essai>{`fonction factorielle(n):
    si n <= 1:
        retourner 1
    retourner n * factorielle(n - 1)

factorielle(10)`}</Essai>
      <p>
        Les valeurs par défaut, les arguments nommés et le nombre libre d'arguments sont dans{" "}
        <Link href="/docs/parametres">Paramètres et arguments</Link>.
      </p>

      <h2>Un exemple réaliste : découper un problème</h2>
      <p>
        Chaque fonction fait une seule chose. La dernière se lit comme un résumé du programme.
      </p>
      <Essai>{`fonction lire_note(écriture):
    retourner décimal(écriture.remplacer(",", "."))

fonction moyenne(notes):
    si non notes:
        retourner 0
    retourner somme(notes) / longueur(notes)

fonction appréciation(valeur):
    retourner "admis" si valeur >= 10 sinon "à revoir"

fonction bulletin(nom, écritures):
    m = moyenne([lire_note(é) pour é dans écritures])
    retourner f"{nom} : {m:.2f}, {appréciation(m)}"

afficher(bulletin("Awa", ["15,5", "12", "14"]))
afficher(bulletin("Boris", ["8", "9,25"]))`}</Essai>

      <Fautes
        liste={[
          {
            titre: "Oublier retourner",
            code: `fonction double(n):
    n * 2

afficher(double(4) + 1)`,
            message: `Erreur de type : « + » ne s'applique pas entre rien et un entier
  --> programme.fe, ligne 4, colonne 20
  |
4 | afficher(double(4) + 1)
  |                    ^`,
            texte: "Sans `retourner`, la fonction calcule puis donne `rien`.",
          },
          {
            titre: "Appeler une fonction avant de la définir",
            code: `saluer("Awa")

fonction saluer(nom):
    afficher("Bonjour", nom)`,
            message: `Erreur de nom : le nom « saluer » n'est pas défini
  --> programme.fe, ligne 1, colonne 1
  |
1 | saluer("Awa")
  | ^^^^^^
  = aide : donnez-lui d'abord une valeur : saluer = ...`,
            texte: "Feron exécute le programme de haut en bas : la définition doit être passée avant l'appel.",
          },
          {
            titre: "Oublier un argument",
            code: `fonction aire(largeur, hauteur):
    retourner largeur * hauteur

aire(3)`,
            message: `Erreur de type : aire() attend 2 valeurs, 1 reçue
  --> programme.fe, ligne 4, colonne 1
  |
4 | aire(3)
  | ^^^^`,
            texte: "Donnez une valeur à chaque paramètre, ou prévoyez une valeur par défaut.",
          },
        ]}
      />
    </>
  );
}
