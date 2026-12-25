import type { Metadata } from "next";
import Link from "next/link";
import { Code } from "@/components/Code";
import { Essai } from "@/components/Console";

export const metadata: Metadata = {
  title: "La version 0.8 en détail",
  description: "Feron IDE et son installateur, un catalogue de paquets, le renommage dans tout un projet et modifie : ce qu'apporte Feron 0.8.",
};

export default function Version08() {
  return (
    <>
      <h1>La version 0.8 en détail</h1>
      <p className="chapo">Un Feron IDE plus complet, un catalogue de paquets, et des outils qui suivent un nom dans tout un projet.</p>
      <p>
        Elle se trouve à la page <Link href="/telecharger">Télécharger</Link>. Nous ne connaissons aucun programme de la 0.7.0 à
        corriger.
      </p>

      <h2>Feron IDE</h2>
      <p>
        Il a maintenant <Link href="/telecharger#feron-ide">son propre installateur</Link>, avec Feron et Python dedans. Il reste
        expérimental, et sous Windows seulement.
      </p>
      <ul>
        <li>Un vrai terminal, et plusieurs à la fois.</li>
        <li>Les versions du projet, avec Git : comparer, garder une version, revenir en arrière.</li>
        <li>Les changements d'un assistant se relisent fichier par fichier, puis se gardent ou s'annulent.</li>
        <li>Des menus, plusieurs curseurs, des parenthèses en couleur et le titre des blocs gardé en haut.</li>
      </ul>
      <p>
        La page <Link href="/docs/ide">Feron IDE</Link> montre comment s'en servir, et ce qui lui manque encore.
      </p>

      <h2>modifie</h2>
      <p>
        Une variable affectée dans une fonction n'existe que dans cette fonction. Avec <code>modifie</code>, écrit au début, la
        fonction change la variable du programme.
      </p>
      <Essai>{`total = 0

fonction encaisser(montant):
    modifie total
    total += montant

encaisser(120)
encaisser(80)
afficher(total)`}</Essai>
      <p>
        Si un bloc <code>tout ou rien</code> échoue, la variable retrouve sa valeur d'avant :
      </p>
      <Essai>{`caisse = 100

fonction retirer(montant):
    modifie caisse
    caisse -= montant

essayer:
    tout ou rien:
        retirer(30)
        échouer("paiement refusé")
rattraper Erreur comme e:
    afficher(e)
afficher(caisse)`}</Essai>
      <p>
        <code>modifie</code> est expérimental : il peut encore changer ou disparaître. Pour plusieurs valeurs liées, un{" "}
        <Link href="/docs/classes">objet</Link> convient souvent mieux.
      </p>

      <h2>Un catalogue de paquets</h2>
      <p>
        Un paquet écrit en Feron s'ajoute par son nom. Avant, il fallait son adresse.
      </p>
      <Code langue="texte">{`feron paquet chercher
feron paquet ajouter validation`}</Code>
      <p>
        Il contient pour l'instant huit paquets, écrits par l'auteur de Feron.{" "}
        <Link href="/docs/paquets">Partager un paquet Feron</Link> explique la suite.
      </p>

      <h2>Suivre un nom dans tout le projet</h2>
      <ul>
        <li>
          Renommer une fonction, une classe ou une variable la change dans tous les fichiers, imports compris. Dans le doute, rien
          n'est changé et la raison est donnée.
        </li>
        <li>Trouver ses emplois donne ceux de tout le projet.</li>
        <li>Les membres d'une classe se renomment depuis la <Link href="/docs/version-0-9">0.9.0</Link>.</li>
      </ul>

      <h2>Le débogueur</h2>
      <p>
        Pendant un arrêt, une variable, un élément de liste ou un attribut se change, puis le programme continue avec cette valeur.
        Une constante ne se change pas.
      </p>

      <h2>COBOL : REDEFINES</h2>
      <p>
        Une même place d'un enregistrement peut se lire de plusieurs façons. La description ne dit pas laquelle est la bonne :
        Feron la demande, avec <code>vues</code>. Ici, la première lettre décide.
      </p>
      <Essai>{`importer cobol

fonction selon(opération):
    renvoyer "CHEQUE" si opération["GENRE"] == "C" sinon "MONTANT"

forme = cobol.Enregistrement("""
       01  OPERATION.
           05  GENRE       PIC X.
           05  CHEQUE      PIC 9(6).
           05  FILLER REDEFINES CHEQUE.
               10  MONTANT PIC S9(5)V99 COMP-3.
""", "latin-1", vues=selon)

afficher(forme.lire([67, 48, 48, 48, 49, 50, 51]))
afficher(forme.lire([86, 1, 35, 69, 12, 32, 32]))`}</Essai>
      <p>
        Le module n'a pas encore été essayé sur un fichier venu d'un vrai ordinateur IBM :{" "}
        <Link href="/docs/cobol">Lire un fichier COBOL</Link>.
      </p>
      <p>
        La version précédente : <Link href="/docs/version-0-7">la 0.7 en détail</Link>.
      </p>
    </>
  );
}
