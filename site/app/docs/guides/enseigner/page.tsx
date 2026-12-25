import type { Metadata } from "next";
import Link from "next/link";
import { Essai } from "@/components/Console";
import { Tableau } from "../../_tableau";

export const metadata: Metadata = {
  title: "Enseigner avec Feron",
  description: "Une progression, des exercices corrigés et des conseils pour apprendre la programmation en français.",
};

export default function GuideEnseigner() {
  return (
    <>
      <h1>Enseigner avec Feron</h1>
      <p className="chapo">
        Une progression, des exercices et des conseils pour une classe, un club ou un parent.
      </p>

      <h2>Ce que Feron change pour un débutant</h2>
      <ul>
        <li>
          Un programme se lit à voix haute en français. <code>tant que</code> et <code>sinon</code> n'ont pas besoin
          d'être traduits.
        </li>
        <li>Les messages d'erreur sont en français, montrent l'endroit et proposent souvent une correction.</li>
        <li>
          Il n'y a rien à installer pour commencer : la <Link href="/console">console</Link> fonctionne dans un
          navigateur, sans compte. Une fois la page chargée, les programmes s'exécutent sur l'appareil.
        </li>
        <li>
          Variables, conditions, boucles et fonctions existent dans la plupart des langages : ce qui est appris ici sert
          ensuite. Pour passer à Python, <Link href="/docs/depuis-python">la table de traduction</Link> se lit dans les
          deux sens.
        </li>
      </ul>

      <h2>Une progression possible</h2>
      <Tableau
        titres={["Étape", "Notions", "Activité"]}
        lignes={[
          ["1", "`afficher`, calculs, textes", "Une carte de visite, une facture simple"],
          ["2", "Variables", "Convertir une monnaie ou une température"],
          ["3", "`si`, `sinon`", "Un quiz à trois questions"],
          ["4", "`pour`, `tant que`", "Tables de multiplication, dessins en étoiles"],
          ["5", "Listes", "Moyenne et classement d'une classe"],
          ["6", "Fonctions", "Reprendre les programmes précédents et les découper"],
          ["7", "Dictionnaires", "Un répertoire, un compteur de mots"],
          ["8", "Projet", "Une boutique, un jeu, une enquête"],
        ]}
      />
      <p>
        La <Link href="/visite">visite guidée</Link> suit à peu près le même ordre et peut servir de support pour les
        premières séances.
      </p>

      <h2>Trois exercices corrigés</h2>
      <h3>La pyramide</h3>
      <p>Consigne : afficher une pyramide de cinq étages. Notions : boucle, répétition d'un texte.</p>
      <Essai>{`étages = 5
pour n dans intervalle(1, étages + 1):
    afficher(" " * (étages - n) + "*" * (2 * n - 1))`}</Essai>
      <p>Pour aller plus loin : retourner la pyramide, ou en faire un losange.</p>
      <h3>Le nombre mystère</h3>
      <p>
        Consigne : trouver un nombre entre 1 et 100 en coupant l'intervalle en deux. Notions : <code>tant que</code>,{" "}
        <code>si</code>. Faites d'abord jouer les élèves entre eux, puis demandez-leur d'écrire leur méthode.
      </p>
      <Essai>{`mystère = 73
bas, haut = 1, 100
essais = 0

tant que vrai:
    proposition = (bas + haut) // 2
    essais += 1
    afficher("Je propose", proposition)
    si proposition == mystère:
        arrêter
    sinon si proposition < mystère:
        bas = proposition + 1
    sinon:
        haut = proposition - 1

afficher("Trouvé en", essais, "essais")`}</Essai>
      <h3>Le message secret</h3>
      <p>
        Consigne : décaler chaque lettre de trois rangs dans l'alphabet. Notions : fonction, reste d'une division,
        position.
      </p>
      <Essai>{`ALPHABET = "abcdefghijklmnopqrstuvwxyz"

fonction coder(message, décalage):
    résultat = ""
    pour lettre dans message:
        rang = ALPHABET.position(lettre)
        si rang == rien:
            résultat += lettre
        sinon:
            résultat += ALPHABET[(rang + décalage) % 26]
    retourner résultat

secret = coder("rendez-vous au marché", 3)
afficher(secret)
afficher(coder(secret, -3))`}</Essai>
      <p>
        Question à poser : pourquoi le é n'a-t-il pas changé ? Et que se passe-t-il avec une majuscule ?
      </p>

      <h2>Travailler sur les erreurs</h2>
      <p>
        Donnez un programme qui ne marche pas et demandez de le réparer à l'aide du seul message. C'est un exercice court,
        et il retire la peur de l'erreur. La page <Link href="/docs/erreurs">Lire une erreur</Link> en montre une de chaque
        genre.
      </p>
      <Essai>{`notes = [12, 9, 17]
total = 0
pour n dans notes:
    totale = total + n
afficher("Moyenne :", total / longueur(note))`}</Essai>
      <p>
        Ce programme a deux fautes. Feron n'en signale qu'une : l'autre donne un résultat faux, et c'est l'occasion de
        parler de vérification.
      </p>

      <h2>Conseils</h2>
      <ul>
        <li>Faites prédire le résultat avant d'exécuter.</li>
        <li>
          Montrez l'<Link href="/atelier">atelier</Link>, qui anime le calcul étape par étape, pour parler des priorités.
        </li>
        <li>
          Partagez un programme par un lien depuis la console : le code est dans l'adresse elle-même.
        </li>
        <li>
          Dites tôt que les langages professionnels emploient des mots anglais, et présentez la correspondance le moment
          venu.
        </li>
      </ul>

      <h2>Ce qu'il faut savoir avant</h2>
      <ul>
        <li>
          La console en ligne ne lit pas le clavier : pour un quiz avec <code>demander</code>, installez Feron.
        </li>
        <li>
          Il existe encore peu de livres et de forums sur Feron. Cette documentation, les{" "}
          <Link href="/exemples">exemples</Link> et le dépôt sont les principales ressources.
        </li>
        <li>Le langage peut encore évoluer avant la version 1. Vérifiez vos exercices après une mise à jour.</li>
      </ul>
    </>
  );
}
