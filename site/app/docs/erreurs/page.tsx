import type { Metadata } from "next";
import Link from "next/link";
import { Essai } from "@/components/Console";

export const metadata: Metadata = {
  title: "Lire une erreur",
  description: "Comprendre les messages d'erreur de Feron : genre, ligne, colonne, extrait et aide.",
};

export default function Erreurs() {
  return (
    <>
      <h1>Lire une erreur</h1>
      <p className="chapo">Un message d'erreur Feron répond à trois questions : quoi, où, et comment corriger.</p>
      <Essai>{'afficher("Total :")\n"prix" + 25'}</Essai>
      <ul>
        <li>La première ligne donne le genre de l'erreur et l'explique.</li>
        <li>La deuxième donne le fichier, la ligne et la colonne.</li>
        <li>L'extrait montre votre code, avec un repère sous l'endroit précis.</li>
        <li>L'aide, quand elle existe, propose une correction.</li>
      </ul>

      <h2>Comment s'y prendre</h2>
      <ol>
        <li>Lisez la première ligne en entier : elle nomme souvent la valeur en cause.</li>
        <li>Regardez l'endroit que désigne le repère, puis ce qui le précède.</li>
        <li>
          Affichez les valeurs juste avant la ligne avec <code>afficher</code> : l'une d'elles n'est pas celle que vous
          croyez.
        </li>
        <li>Corrigez une erreur à la fois, puis relancez. Feron s'arrête à la première.</li>
      </ol>

      <h2>Avant ou pendant l'exécution</h2>
      <p>
        Feron lit tout le programme avant de l'exécuter. Une erreur de lecture ou de syntaxe empêche donc le
        programme de démarrer : rien ne s'affiche. Les autres erreurs surviennent en cours de route, après
        les affichages précédents.
      </p>
      <Essai>{'afficher("Cette ligne ne s\'affiche pas")\n2 +'}</Essai>

      <h2>Les genres d'erreurs</h2>
      <h3>Erreur de lecture</h3>
      <p>Un caractère, un nombre ou un texte est mal écrit, ou l'indentation est irrégulière.</p>
      <Essai>{'"Ce texte n\'est pas refermé'}</Essai>
      <h3>Erreur de syntaxe</h3>
      <p>Les mots sont corrects mais leur ordre ne l'est pas, ou un élément manque.</p>
      <Essai>{"si 3 > 2\n    afficher(1)"}</Essai>
      <h3>Erreur de type</h3>
      <p>L'opération ne s'applique pas à ces valeurs.</p>
      <Essai>{'1 < "deux"'}</Essai>
      <h3>Erreur de nom</h3>
      <p>
        Le nom n'existe pas. Pour une faute de frappe ou un mot anglais courant, Feron propose le bon.
      </p>
      <Essai>{"quantité = 3\nquantite * 2"}</Essai>
      <h3>Erreur de calcul</h3>
      <p>Division par zéro, résultat trop grand ou sans valeur réelle.</p>
      <Essai>{"10 / (5 - 5)"}</Essai>

      <h3>Erreur d'accès</h3>
      <p>La position ou la clé demandée n'existe pas dans la collection.</p>
      <Essai>{"notes = [12, 9, 17]\nnotes[3]"}</Essai>
      <h3>Erreur de valeur</h3>
      <p>Le type convient, mais pas la valeur : un texte qui n'est pas un nombre, par exemple.</p>
      <Essai>{'entier("douze")'}</Essai>
      <h3>Erreur d'attribut</h3>
      <p>L'objet n'a pas l'attribut ou la méthode demandée.</p>
      <Essai>{'classe Carte:\n    rien\n\nCarte().numéro'}</Essai>
      <h3>Erreur d'import</h3>
      <p>Le module demandé est introuvable, ou ne contient pas le nom demandé.</p>
      <Essai>{"importer calculs"}</Essai>
      <h3>Erreur de fichier</h3>
      <p>
        Un fichier est absent, protégé ou illisible. Voir <Link href="/docs/fichiers">Lire et écrire des fichiers</Link>.
      </p>
      <h3>Erreur Python</h3>
      <p>
        Une bibliothèque a signalé une erreur qui n'entre dans aucun autre genre. Le message d'origine est donné. Voir{" "}
        <Link href="/docs/python-echanges">Échanges et limites</Link>.
      </p>
      <h3>Erreur signalée</h3>
      <p>
        Le programme a lui-même appelé <code>échouer</code>.
      </p>
      <Essai>{'échouer("le stock est vide")'}</Essai>
      <h3>Limite atteinte</h3>
      <p>Trop d'appels imbriqués, un texte ou une collection trop grands.</p>
      <Essai>{"fonction f():\n    retourner f()\nf()"}</Essai>
      <h3>Programme interrompu</h3>
      <p>Dans le navigateur, un programme trop long est arrêté. Cette erreur ne se rattrape pas.</p>
      <Essai>{"tant que vrai:\n    rien"}</Essai>

      <h2>Dans une fonction</h2>
      <p>
        Feron montre la ligne qui échoue, puis les appels qui y ont mené. C'est souvent l'appel qu'il faut corriger.
      </p>
      <Essai>{`fonction moyenne(notes):
    retourner somme(notes) / longueur(notes)

afficher(moyenne([12, 14]))
afficher(moyenne([]))`}</Essai>

      <h2>Continuer malgré une erreur</h2>
      <p>
        Les blocs <code>essayer</code> et <code>sauf</code> rattrapent une erreur survenue pendant l'exécution. Voir{" "}
        <Link href="/docs/exceptions">Gérer les erreurs</Link>.
      </p>

      <h2>Quand il n'y a pas d'erreur, mais un mauvais résultat</h2>
      <p>
        Aucun langage ne devine votre intention. Ici, la dernière ligne est mal décalée : elle s'exécute après la boucle,
        et une seule note est comptée.
      </p>
      <Essai>{`notes = [12, 9, 17]
total = 0
pour n dans notes:
    dernière = n
total += dernière
total`}</Essai>
      <p>
        Essayez votre programme sur un cas dont vous connaissez la réponse, puis sur un cas limite : une liste vide, zéro,
        un nom avec un accent. Le tutoriel <Link href="/docs/premier-projet">Un premier vrai projet</Link> montre comment
        garder ces vérifications.
      </p>

      <h2>Pour les scripts</h2>
      <p>
        Les messages vont sur la sortie d'erreur, et le programme se termine avec le code 1. Les autres codes sont dans{" "}
        <Link href="/docs/commandes">La commande feron</Link>.
      </p>
    </>
  );
}
