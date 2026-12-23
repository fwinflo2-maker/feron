import type { Metadata } from "next";
import Link from "next/link";
import { Essai } from "@/components/Console";
import { Fautes } from "../_fautes";

export const metadata: Metadata = {
  title: "Variables, choix et boucles",
  description: "Variables, conditions et boucles en Feron, avec des exemples exécutables.",
};

export default function Instructions() {
  return (
    <>
      <h1>Variables, choix et boucles</h1>
      <p className="chapo">Retenir des valeurs, choisir et répéter.</p>

      <h2>À quoi ça sert</h2>
      <p>
        Un programme utile retient des valeurs, prend des décisions et répète des actions. Ces trois idées suffisent déjà pour
        écrire un quiz, un calcul de moyenne ou un compte à rebours.
      </p>
      <p>
        Employez <code>pour</code> quand vous savez ce que vous parcourez, et <code>tant que</code> quand vous attendez qu'une
        condition change.
      </p>

      <h2>Les variables</h2>
      <p>
        Le signe <code>=</code> donne un nom à une valeur. Un nom commence par une lettre ou un tiret bas, et accepte
        les accents. Il n'y a rien à déclarer : la variable existe dès qu'elle reçoit une valeur.
      </p>
      <Essai>{'prénom = "Awa"\nâge = 20\nâge = âge + 1\nafficher(prénom, "a", âge, "ans")'}</Essai>
      <h3>Modifier une valeur</h3>
      <p>
        <code>âge += 1</code> est le raccourci de <code>âge = âge + 1</code>. Il existe pour chaque opérateur de calcul :{" "}
        <code>-=</code>, <code>*=</code>, <code>/=</code>, <code>//=</code>, <code>%=</code>, <code>**=</code>.
      </p>
      <Essai>{"total = 100\ntotal += 50\ntotal *= 2\ntotal"}</Essai>
      <h3>Plusieurs variables à la fois</h3>
      <p>
        Plusieurs noms peuvent recevoir plusieurs valeurs d'un coup. C'est aussi la façon d'échanger deux variables.
      </p>
      <Essai>{"a, b = 1, 2\na, b = b, a\nafficher(a, b)"}</Essai>
      <h3>Effacer une variable</h3>
      <p>
        <code>supprimer</code> efface un nom. Le même mot retire un élément d'une liste ou d'un dictionnaire.
      </p>
      <Essai>{'brouillon = 12\nstock = {"pain": 3, "lait": 0}\nsupprimer brouillon, stock["lait"]\nafficher(stock)\nbrouillon'}</Essai>
      <h3>Indiquer un type</h3>
      <p>
        On peut écrire le type attendu après un deux-points. C'est une indication pour le lecteur : Feron ne la vérifie
        pas.
      </p>
      <Essai>{'quantité: entier = 4\nprix: décimal = 2.5\nquantité * prix'}</Essai>

      <h2>Les blocs</h2>
      <p>
        Un bloc suit une ligne terminée par un deux-points. Ses lignes sont décalées du même nombre d'espaces, quatre
        par habitude. Une tabulation est refusée. Un bloc contient au moins une instruction ; pour ne rien faire,
        écrivez <code>rien</code> seul sur sa ligne. C'est la valeur vide du langage : posée là, elle n'a aucun effet.
      </p>
      <Essai>{'si vrai:\nafficher("mal décalé")'}</Essai>

      <h2>Choisir avec si</h2>
      <p>
        <code>sinon si</code> peut se répéter, <code>sinon</code> est facultatif. Seul le premier cas vrai s'exécute.
      </p>
      <Essai>{`température = 31
si température > 35:
    afficher("Canicule")
sinon si température > 25:
    afficher("Il fait chaud")
sinon:
    afficher("Il fait bon")`}</Essai>
      <p>
        Zéro, <code>faux</code>, <code>rien</code>, un texte vide et une collection vide comptent comme faux. Toutes les
        autres valeurs comptent comme vraies. On teste donc une liste vide sans mesurer sa longueur :
      </p>
      <Essai>{'panier = []\nsi non panier:\n    afficher("Le panier est vide")'}</Essai>

      <h2>Répéter avec pour</h2>
      <p>
        <code>pour</code> parcourt une liste, un tuple, un texte, un intervalle ou les clés d'un dictionnaire.{" "}
        <code>intervalle(début, fin, pas)</code> s'arrête avant la fin.
      </p>
      <Essai>{`pour n dans intervalle(10, 0, -3):
    afficher(n)

pour nom, note dans [("Awa", 16), ("Boris", 9)]:
    afficher(nom, note)`}</Essai>
      <h3>Numéroter et parcourir ensemble</h3>
      <p>
        <code>énumérer</code> donne le numéro de chaque élément, à partir de 0 ou du nombre choisi.{" "}
        <code>associer</code> avance dans plusieurs collections à la fois et s'arrête à la plus courte.
      </p>
      <Essai>{`villes = ["Douala", "Yaoundé", "Garoua"]
pour rang, ville dans énumérer(villes, 1):
    afficher(rang, ville)

pour ville, pluie dans associer(villes, [4000, 1600, 1000]):
    afficher(f"{ville} : {pluie} mm par an")`}</Essai>

      <h2>Répéter avec tant que</h2>
      <p>Le bloc recommence aussi longtemps que la condition est vraie.</p>
      <Essai>{`n = 100
divisions = 0
tant que n > 1:
    n /= 2
    divisions += 1
divisions`}</Essai>

      <h2>Arrêter et continuer</h2>
      <p>
        <code>arrêter</code> quitte la boucle la plus proche. <code>continuer</code> passe au tour suivant.
      </p>
      <Essai>{`pour n dans intervalle(1, 100):
    si n % 2 == 0:
        continuer
    si n > 9:
        arrêter
    afficher(n)`}</Essai>

      <h2>Terminer le programme</h2>
      <p>
        <code>quitter()</code> arrête tout, sans erreur. Un nombre donne le code de sortie. Un texte est affiché, et le
        code vaut alors 1.
      </p>
      <Essai>{'stock = 0\nsi stock == 0:\n    quitter("Rien à vendre aujourd\'hui")\nafficher("Cette ligne ne s\'exécute pas")'}</Essai>
      <p>
        Pour rattraper une erreur au lieu de s'arrêter, voir <Link href="/docs/exceptions">Gérer les erreurs</Link>.
      </p>

      <h2>Un exemple réaliste : un relevé de notes</h2>
      <p>
        Une boucle parcourt les notes, une condition choisit la mention, des variables retiennent le total et la meilleure.
      </p>
      <Essai>{`notes = [("Awa", 16.5), ("Boris", 9), ("Chantal", 13), ("David", 7.5)]
total = 0
meilleure = rien

pour nom, note dans notes:
    total += note
    si meilleure == rien ou note > meilleure[1]:
        meilleure = (nom, note)
    si note >= 14:
        mention = "bien"
    sinon si note >= 10:
        mention = "admis"
    sinon:
        mention = "à revoir"
    afficher(f"{nom:<9}{note:>5} {mention}")

afficher(f"Moyenne : {total / longueur(notes):.2f}")
afficher("Meilleure note :", meilleure[0])`}</Essai>

      <Fautes
        liste={[
          {
            titre: "Oublier les deux-points",
            code: `si 3 > 2
    afficher("oui")`,
            message: `Erreur de syntaxe : « : » attendu à la fin de la ligne
  --> programme.feron, ligne 1, colonne 9
  |
1 | si 3 > 2
  |         ^
  = aide : un bloc « si » commence par deux-points`,
            texte: "Toute ligne qui ouvre un bloc se termine par un deux-points.",
          },
          {
            titre: "Décaler les lignes de façon irrégulière",
            code: `si vrai:
    afficher("un")
   afficher("deux")`,
            message: `Erreur de lecture : cette indentation ne correspond à aucun bloc ouvert
  --> programme.feron, ligne 3, colonne 1
  |
3 |    afficher("deux")
  | ^^^
  = aide : alignez la ligne sur le début d'un bloc précédent`,
            texte: "Les lignes d'un même bloc commencent toutes à la même colonne.",
          },
          {
            titre: "Utiliser un nom avant de lui donner une valeur",
            code: `total += 5`,
            message: `Erreur de nom : le nom « total » n'est pas défini
  --> programme.feron, ligne 1, colonne 1
  |
1 | total += 5
  | ^^^^^
  = aide : donnez-lui d'abord une valeur : total = ...`,
            texte: "Donnez une valeur de départ : `total = 0`.",
          },
          {
            titre: "Oublier un accent",
            code: `pour n dans [1, 2, 3]:
    arreter`,
            message: `Erreur de nom : le nom « arreter » n'est pas défini
  --> programme.feron, ligne 2, colonne 5
  |
2 |     arreter
  |     ^^^^^^^
  = aide : écrivez arrêter`,
            texte: "Les mots du langage gardent leurs accents. Feron propose l'orthographe correcte.",
          },
        ]}
      />
    </>
  );
}
