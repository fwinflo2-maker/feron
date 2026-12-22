import type { Metadata } from "next";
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

      <h2>Avant ou pendant l'exécution</h2>
      <p>
        Feron lit tout le programme avant de l'exécuter. Une erreur de lecture ou de syntaxe empêche donc le
        programme de démarrer : rien ne s'affiche. Une erreur de calcul survient en cours de route, après les
        affichages précédents.
      </p>
      <Essai>{'afficher("Cette ligne ne s\'affiche pas")\n2 +'}</Essai>

      <h2>Les genres d'erreurs</h2>
      <h3>Erreur de lecture</h3>
      <p>Un caractère, un nombre ou un texte est mal écrit, ou l'indentation est irrégulière.</p>
      <Essai>{'"Ce texte n\'est pas refermé'}</Essai>
      <h3>Erreur de syntaxe</h3>
      <p>Les mots sont corrects mais leur ordre ne l'est pas, ou l'élément n'est pas encore disponible.</p>
      <Essai>{"x = 3"}</Essai>
      <h3>Erreur de type</h3>
      <p>L'opération ne s'applique pas à ces valeurs.</p>
      <Essai>{'1 < "deux"'}</Essai>
      <h3>Erreur de nom</h3>
      <p>Le nom n'existe pas. Si c'est un mot de Python, Feron donne l'équivalent.</p>
      <Essai>{"True"}</Essai>
      <h3>Erreur de calcul</h3>
      <p>Division par zéro, résultat trop grand ou sans valeur réelle.</p>
      <Essai>{"10 / (5 - 5)"}</Essai>

      <h2>Pour les scripts</h2>
      <p>
        Les erreurs s'écrivent sur la sortie d'erreur et le programme se termine avec le code 1. Une exécution
        réussie renvoie 0, une commande mal employée renvoie 2.
      </p>
    </>
  );
}
