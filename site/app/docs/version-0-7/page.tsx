import type { Metadata } from "next";
import Link from "next/link";
import { Code } from "@/components/Code";
import { Essai } from "@/components/Console";

export const metadata: Metadata = {
  title: "La version 0.7, en préparation",
  description: "Des explications plus complètes, des entiers de plus de 64 bits, et les programmes à corriger : ce que prépare Feron 0.7.",
};

export default function Version07() {
  return (
    <>
      <h1>La version 0.7, en préparation</h1>
      <p className="chapo">Des explications plus complètes, et de grands entiers sans Python.</p>
      <p className="note">
        La 0.7.0 n'est pas encore publiée : les fichiers de la page <Link href="/telecharger">Télécharger</Link> sont ceux de
        la 0.6.0. Les programmes de ce site, eux, s'exécutent déjà avec la version en préparation. Elle peut encore changer.
      </p>

      <h2>pourquoi montre les parts d'une somme</h2>
      <p>
        L'explication d'une somme donne ses 10 dernières parts. S'il y en a d'autres, elle dit combien. Jusqu'à la 0.6.0, seule
        la dernière était montrée.
      </p>
      <Essai>{`retenues = 0
pour montant dans [120, 45, 80]:
    retenues += montant

pourquoi retenues`}</Essai>
      <p>
        La réponse porte sur l'expression écrite. Avec <code>comme</code>, elle est rangée dans une variable au lieu d'être
        affichée.
      </p>
      <Essai>{`notes = [12, 15]
pourquoi longueur(notes)

pourquoi notes comme raison
afficher("Gardé :", raison)`}</Essai>
      <ul>
        <li>
          Après une suppression, un tri, un <code>+=</code> ou une clé exacte, l'explication pouvait être fausse. C'est corrigé.
        </li>
        <li>Une donnée d'une <code>fiche</code> est montrée avec sa ligne.</li>
        <li>
          Une question ne change plus rien en mémoire. Un texte affiché ou un fichier écrit par l'expression reste.
        </li>
        <li>
          L'explication s'arrête à 6 niveaux et 40 lignes, et annonce ce qui manque. L'intérieur d'une bibliothèque Python
          n'est pas suivi.
        </li>
      </ul>

      <h2>toujours et tout ou rien</h2>
      <p>
        <code>tout ou rien</code> remet aussi ce qu'une fonction Python a changé dans une liste, un dictionnaire ou un objet de
        Feron. Ici, la liste redevient <code>[1, 3]</code>. Cet exemple demande Python : il ne s'exécute pas dans le navigateur.
      </p>
      <Code>{`importer bisect

l = [1, 3]
tout ou rien:
    bisect.insort(l, 2)
    échouer("annulé")
sauf:
    afficher(l)`}</Code>
      <p>
        Un objet propre à Python, changé par une de ses méthodes, n'est toujours pas remis. <code>feron verifier</code> donne
        maintenant un avertissement dans ce cas, et dans trois autres :
      </p>
      <ul>
        <li>une formule <code>toujours</code> qui modifie quelque chose ;</li>
        <li>une valeur de départ de paramètre qui changera de comportement à la 1.0 ;</li>
        <li>
          une comparaison comme <code>exact("0.1") == 0.1</code>, qui vaut <code>faux</code>.
        </li>
      </ul>

      <h2>De grands entiers</h2>
      <p>
        Un entier n'est plus limité à 64 bits, avec ou sans Python. Jusqu'à la 0.6.0, ce calcul était une erreur, sauf si le
        programme importait un module Python.
      </p>
      <Essai>{`afficher(2 ** 100)
afficher(9223372036854775807 + 1)
longueur(texte(2 ** 1000))`}</Essai>
      <p>
        La limite est d'un million de bits, soit environ 301 000 chiffres. Au-delà, Feron signale une erreur :
      </p>
      <Essai>{"2 ** 2000000"}</Essai>
      <p>
        Les grands entiers servent aussi de clés, et passent par <code>pourquoi</code>, les formats, JSON, le module{" "}
        <code>parallèle</code> et Python. Un rang, un <code>intervalle</code> et un tirage de <code>hasard</code> restent sur 64
        bits.
      </p>

      <h2>Gérer les bibliothèques</h2>
      <p>
        De nouvelles commandes complètent <code>feron installer</code>, qui existait déjà. La page{" "}
        <Link href="/docs/bibliotheques-approuvees">Bibliothèques pour Feron</Link> présente les bibliothèques, et{" "}
        <Link href="/docs/bibliotheques-fonctionnement">Comment ça marche</Link> détaille les commandes.
      </p>
      <ul>
        <li>
          <code>feron désinstaller flask</code> retire une bibliothèque du projet, <code>feron lister</code> les montre avec leur
          version, et <code>feron actualiser</code> prend les dernières versions.
        </li>
        <li>
          <code>feron pip …</code> transmet tout à <code>pip</code>, dans l'environnement du projet.
        </li>
        <li>
          Quand le nom à installer n'est pas celui à importer, l'erreur le dit : pour <code>importer PIL</code>, elle propose{" "}
          <code>feron installer pillow</code>. 25 noms sont connus.
        </li>
        <li>
          <code>feron aide installer</code> explique une commande, et <code>feron aide toujours</code> un mot du langage. Toutes
          les commandes sont dans <Link href="/docs/commandes">La commande feron</Link>.
        </li>
        <li>
          <code>feron -v</code> et <code>feron version</code> donnent la version, comme <code>feron --version</code>.
        </li>
      </ul>

      <h2>diviser sans import</h2>
      <p>
        <code>diviser(a, b, décimales)</code> donne un nombre exact, arrondi au nombre de décimales demandé. L'import depuis{" "}
        <Link href="/docs/metier">métier</Link> marche toujours.
      </p>
      <Essai>{"diviser(10, 3, 2)"}</Essai>

      <h2>Les programmes à corriger</h2>
      <p>Quelques programmes acceptés par la 0.6.0 ne le seront plus, ou donneront un autre résultat.</p>
      <ul>
        <li>
          Une fonction, une classe, un import ou un <code>sauf … comme</code> ne remplace plus un nom <code>toujours</code>.
        </li>
        <li>Deux constructeurs dans une classe sont une erreur. Avant, le premier disparaissait en silence.</li>
        <li>
          Un paramètre annoncé <code>exact</code> refuse un <code>décimal</code>.
        </li>
        <li>
          <code>module.K = 9</code> est refusé si <code>K</code> est une constante du module.
        </li>
        <li>
          Un programme qui comptait sur l'erreur « le résultat est trop grand » au-delà de 64 bits reçoit maintenant le résultat.
        </li>
        <li>
          Avec Python, un calcul de Feron qui dépasse 301 000 chiffres devient une erreur. Un entier aussi long venu de Python
          reste utilisable.
        </li>
      </ul>
      <Essai>{`toujours total = 2 * 3

fonction total():
    renvoyer 4`}</Essai>

      <h2>Les corrections</h2>
      <ul>
        <li>
          <code>quitter()</code> s'arrête même si <code>finalement</code> contient un <code>renvoyer</code>.
        </li>
        <li>
          <code>{`f"{a n'est pas 2}"`}</code>, <code>exige -a &gt; 0</code>, <code>list: liste = []</code> et{" "}
          <code>-9223372036854775808</code> sont acceptés.
        </li>
        <li>
          <code>renvoyer -x</code> renvoie bien <code>-x</code>, même si le programme a une variable <code>renvoyer</code>.
        </li>
        <li>
          Un <code>+=</code> refusé par un attribut ou un tuple ne modifie plus la liste.
        </li>
      </ul>
      <p>
        La version à télécharger aujourd'hui : <Link href="/docs/version-0-6">la 0.6 en détail</Link>.
      </p>
    </>
  );
}
