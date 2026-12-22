import type { Metadata } from "next";
import Link from "next/link";
import { Essai } from "@/components/Console";

export const metadata: Metadata = {
  title: "Variables et blocs",
  description: "Variables, conditions, boucles et gestion des erreurs en Feron, avec des exemples exécutables.",
};

export default function Instructions() {
  return (
    <>
      <h1>Variables et blocs</h1>
      <p className="chapo">Retenir des valeurs, choisir, répéter et rattraper une erreur.</p>

      <h2>Les variables</h2>
      <p>
        Le signe <code>=</code> range une valeur sous un nom. Un nom commence par une lettre ou un tiret bas, et
        accepte les accents. Il n'y a rien à déclarer : la variable existe dès qu'elle reçoit une valeur.
      </p>
      <Essai>{'prénom = "Awa"\nâge = 20\nâge = âge + 1\nafficher(prénom, "a", âge, "ans")'}</Essai>
      <p>Plusieurs noms peuvent recevoir plusieurs valeurs d'un coup. C'est aussi la façon d'échanger deux variables.</p>
      <Essai>{"a, b = 1, 2\na, b = b, a\nafficher(a, b)"}</Essai>
      <p>
        Les raccourcis comme <code>+=</code> n'existent pas : écrivez <code>total = total + 1</code>. Les noms des
        mots-clés sont réservés.
      </p>

      <h2>Les blocs</h2>
      <p>
        Un bloc suit une ligne terminée par un deux-points. Ses lignes sont décalées du même nombre d'espaces, quatre
        par habitude. Une tabulation est refusée. Un bloc contient au moins une instruction ; pour ne rien faire,
        écrivez <code>rien</code>.
      </p>

      <h2>Choisir avec si</h2>
      <p>
        <code>sinon si</code> peut se répéter, <code>sinon</code> est facultatif. Seul le premier cas vrai
        s'exécute.
      </p>
      <Essai>{`température = 31
si température > 35:
    afficher("Canicule")
sinon si température > 25:
    afficher("Il fait chaud")
sinon:
    afficher("Il fait bon")`}</Essai>
      <p>
        Zéro, <code>faux</code>, <code>rien</code>, un texte vide et une collection vide comptent comme faux. Toutes
        les autres valeurs comptent comme vraies.
      </p>

      <h2>Répéter avec pour</h2>
      <p>
        <code>pour</code> parcourt une liste, un tuple, un texte, un intervalle ou les clés d'un dictionnaire.{" "}
        <code>intervalle(début, fin, pas)</code> s'arrête avant la fin.
      </p>
      <Essai>{`pour n dans intervalle(10, 0, -3):
    afficher(n)

pour nom, note dans [("Awa", 16), ("Boris", 9)]:
    afficher(nom, note)`}</Essai>

      <h2>Répéter avec tant que</h2>
      <p>Le bloc recommence aussi longtemps que la condition est vraie.</p>
      <Essai>{`n = 100
divisions = 0
tant que n > 1:
    n = n / 2
    divisions = divisions + 1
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

      <h2>Rattraper une erreur</h2>
      <p>
        Si une ligne du bloc <code>essayer</code> échoue, Feron abandonne ce bloc et exécute le bloc{" "}
        <code>sauf</code>. Avec <code>sauf comme e</code>, le message de l'erreur est rangé dans <code>e</code>,
        sous forme de texte.
      </p>
      <Essai>{`pour saisie dans ["12", "douze"]:
    essayer:
        afficher(entier(saisie) * 2)
    sauf comme e:
        afficher("Refusé :", e)`}</Essai>
      <p>
        Pour signaler votre propre erreur, appelez <code>échouer("message")</code>. Une erreur de syntaxe ne se
        rattrape pas : le programme ne démarre pas. La page <Link href="/docs/erreurs">Lire une erreur</Link>{" "}
        présente chaque genre.
      </p>
    </>
  );
}
