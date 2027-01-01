import type { Metadata } from "next";
import Link from "next/link";

export const metadata: Metadata = {
  title: "Glossaire",
  description: "Les mots de la programmation et de l'interprétation, expliqués simplement.",
};

const TERMES: [string, string][] = [
  ["Arbre syntaxique", "La structure d'un programme, où chaque opération porte ses éléments en dessous d'elle. On parle aussi d'AST."],
  ["Argument", "La valeur donnée à une fonction quand on l'appelle."],
  ["Asynchrone", "Se dit d'une fonction qui laisse avancer les autres pendant qu'elle attend."],
  ["Attribut", "Une valeur attachée à un objet, lue après un point : compte.solde."],
  ["Bloc", "Un groupe de lignes décalées, qui s'exécutent ensemble après un deux-points."],
  ["Booléen", "Une valeur qui ne peut être que vrai ou faux."],
  ["Bytecode", "Un code intermédiaire, plus rapide à exécuter qu'un arbre. Feron en emploie un pour les fonctions et les boucles."],
  ["Classe", "Le modèle à partir duquel on crée des objets."],
  ["Compréhension", "Une expression qui construit une liste ou un dictionnaire à partir d'une autre collection."],
  ["CPython", "L'interpréteur Python officiel. Feron s'en sert pour les bibliothèques Python."],
  ["Décimal", "Un nombre à virgule, écrit avec un point. Il est stocké avec une précision limitée : 0.1 + 0.2 ne donne pas exactement 0.3."],
  ["Décorateur", "Une fonction qui en modifie une autre, écrite au-dessus d'elle après une arobase."],
  ["Dépendance", "Une bibliothèque dont un projet a besoin pour fonctionner."],
  ["Dictionnaire", "Une collection qui associe des clés à des valeurs."],
  ["EBNF", "Une notation qui décrit la grammaire d'un langage, règle par règle."],
  ["Entier", "Un nombre sans virgule. Jusqu'à la 0.6.0, il tient sur 64 bits, sauf dans un programme qui utilise Python. À partir de la 0.7.0, il peut avoir environ 301 000 chiffres."],
  ["Environnement virtuel", "Un Python propre à un projet, rangé dans son dossier .venv."],
  ["Évaluateur", "La partie de l'interpréteur qui parcourt l'arbre et calcule les valeurs."],
  ["Exception", "Le nom que Python donne à une erreur survenue pendant l'exécution."],
  ["Expression", "Un morceau de programme qui a une valeur, comme 2 + 3."],
  ["Fonction", "Un calcul auquel on donne un nom, pour l'utiliser plusieurs fois."],
  ["Héritage", "Le fait, pour une classe, de reprendre les méthodes d'une autre."],
  ["Indentation", "Les espaces en début de ligne. Ils montrent quelles lignes vont ensemble."],
  ["Interpréteur", "Un programme qui lit un autre programme et l'exécute directement."],
  ["Jeton", "Le plus petit élément qui a un sens : un nombre, un mot, un symbole."],
  ["Lexer", "La partie de l'interpréteur qui découpe le texte en jetons."],
  ["Liste", "Une collection de valeurs rangées dans l'ordre, que l'on peut modifier."],
  ["Méthode", "Une fonction attachée à une valeur, appelée après un point : notes.trier()."],
  ["Module", "Un fichier dont un autre programme utilise les fonctions et les classes."],
  ["Objet", "Une valeur créée à partir d'une classe, avec ses attributs et ses méthodes."],
  ["Opérateur", "Un signe ou un mot qui combine des valeurs, comme +, == ou et."],
  ["Paquet", "Un dossier qui réunit plusieurs modules."],
  ["Paramètre", "Un nom qui reçoit une valeur quand la fonction est appelée."],
  ["Parser", "La partie de l'interpréteur qui vérifie la grammaire et construit l'arbre."],
  ["Portée", "La partie du programme où une variable existe."],
  ["Priorité", "L'ordre dans lequel les opérateurs s'appliquent. La multiplication passe avant l'addition."],
  ["Propriété", "Une méthode que l'on lit comme un attribut, sans parenthèses."],
  ["PyO3", "La bibliothèque Rust sur laquelle repose le pont entre Feron et Python."],
  ["Récursivité", "Le fait, pour une fonction, de s'appeler elle-même."],
  ["REPL", "Une console qui lit une ligne, la calcule, affiche la réponse et recommence."],
  ["Texte formaté", "Un texte précédé de f, où les expressions entre accolades sont remplacées par leur valeur."],
  ["Tranche", "Un morceau de liste ou de texte, écrit entre crochets : notes[1:3]."],
  ["Tuple", "Un groupe de valeurs qui ne change plus une fois créé."],
  ["Variable", "Un nom qui désigne une valeur."],
  ["WebAssembly", "Un format qui permet d'exécuter du code Rust dans un navigateur. Ce site l'utilise."],
];

export default function Glossaire() {
  return (
    <>
      <h1>Glossaire</h1>
      <p className="chapo">
        Les mots employés dans cette documentation. L'<Link href="/atelier">atelier</Link> montre plusieurs d'entre
        eux en mouvement.
      </p>
      <dl className="glossaire">
        {TERMES.map(([mot, sens]) => (
          <div key={mot}>
            <dt>{mot}</dt>
            <dd>{sens}</dd>
          </div>
        ))}
      </dl>
    </>
  );
}
