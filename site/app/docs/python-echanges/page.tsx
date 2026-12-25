import type { Metadata } from "next";
import { ExemplePython } from "../_python";
import { Tableau } from "../_tableau";

export const metadata: Metadata = {
  title: "Échanges et limites avec Python",
  description: "Ce que deviennent les valeurs, les listes et les erreurs entre Feron et Python, et les limites à connaître.",
};

export default function Echanges() {
  return (
    <>
      <h1>Échanges et limites</h1>
      <p className="chapo">
        Ce que deviennent les valeurs quand elles passent de Feron à Python, et ce qu'il faut savoir avant de s'y fier.
      </p>

      <h2>Les valeurs</h2>
      <Tableau
        titres={["Feron", "Python", "Passage"]}
        lignes={[
          ["entier, décimal", "`int`, `float`", "Copié"],
          ["texte", "`str`", "Copié"],
          ["`vrai`, `faux`, `rien`", "`True`, `False`, `None`", "Copié"],
          ["tuple", "`tuple`", "Copié"],
          ["liste, dictionnaire", "`list`, `dict`", "Partagé"],
          ["fonction, classe, objet", "Fonction, classe, objet", "Partagé"],
          ["Objet d'une bibliothèque", "Le même objet", "Partagé, jamais copié"],
        ]}
      />
      <p>
        Un tableau NumPy ou pandas n'est donc pas recopié : Feron tient l'objet Python lui-même. <code>type</code> donne
        alors le nom de sa classe Python.
      </p>
      <ExemplePython nom="types_recus" />
      <p>
        Le résultat de <code>np.mean</code> est un nombre de NumPy, pas un décimal de Feron. Il se calcule et s'affiche
        normalement ; <code>décimal(...)</code> le convertit quand il faut un nombre ordinaire.
      </p>

      <h2>Les listes et les dictionnaires partagés</h2>
      <p>
        Une bibliothèque qui modifie la liste reçue modifie la vôtre, comme en Python. Pour l'éviter, donnez une copie.
      </p>
      <ExemplePython nom="liste_partagee" />

      <h2>Les noms français et les noms anglais</h2>
      <p>
        Dans un programme qui utilise Python, les textes, les listes et les dictionnaires acceptent aussi leurs méthodes
        Python. À l'inverse, les noms de Feron, comme <code>ajouter</code>, fonctionnent sur un objet Python qui a la
        méthode correspondante.
      </p>
      <ExemplePython nom="methodes_des_deux" />

      <h2>Les grands entiers</h2>
      <p>
        Dans un programme qui utilise Python, un entier peut dépasser 64 bits. À partir de la 0.7.0, en préparation, c'est aussi
        vrai sans Python, et un calcul de Feron s'arrête à environ 301 000 chiffres dans les deux cas. Un entier plus long venu
        de Python reste utilisable.
      </p>
      <ExemplePython nom="grands_entiers" />

      <h2>Les erreurs</h2>
      <p>
        Une exception Python arrive en erreur Feron, avec la ligne de votre programme. Elle entre dans la classe
        correspondante, et <code>sauf</code> accepte aussi la classe de la bibliothèque.
      </p>
      <Tableau
        titres={["Exception Python", "Classe Feron"]}
        lignes={[
          ["`ValueError`", "`ErreurValeur`"],
          ["`TypeError`", "`ErreurType`"],
          ["`IndexError`, `KeyError`", "`ErreurAccès`"],
          ["`ZeroDivisionError`, `OverflowError`", "`ErreurCalcul`"],
          ["`NameError`", "`ErreurNom`"],
          ["`AttributeError`", "`ErreurAttribut`"],
          ["`ImportError`", "`ErreurImport`"],
          ["`OSError`, `FileNotFoundError`", "`ErreurFichier`"],
          ["`RecursionError`, `MemoryError`", "`ErreurLimite`"],
          ["Les autres exceptions", "`ErreurPython`"],
        ]}
      />
      <ExemplePython nom="erreurs_traduites" />
      <ExemplePython nom="erreur_python" />
      <p>
        Le message d'origine est toujours donné. Pour voir en plus toute la trace de Python, donnez la valeur 1 à la
        variable d'environnement <code>FERON_TRACE</code> avant de lancer le programme.
      </p>

      <h2>Les limites</h2>
      <ul>
        <li>La console de ce site n'a pas Python.</li>
        <li>
          Chaque passage entre Feron et Python a un coût. Préférez un appel sur tout un tableau à une boucle qui appelle
          la bibliothèque pour chaque nombre.
        </li>
        <li>
          Feron n'a pas de générateurs : pas d'équivalent de <code>yield</code>. On peut parcourir ceux d'une
          bibliothèque, pas en écrire.
        </li>
        <li>
          Il faut le Python officiel, CPython, en version 3.9 ou plus récente. PyPy et la variante de Python sans verrou
          global ne conviennent pas.
        </li>
        <li>
          Le verrou global de Python laisse un seul fil exécuter du code Python à la fois. Les bibliothèques comme NumPy
          font une partie de leurs calculs en dehors de ce verrou.
        </li>
        <li>
          Un outil qui relit le code source de vos fonctions attend du Python et ne comprendra pas un fichier Feron.
        </li>
        <li>
          Un programme Python n'importe pas un fichier <code>.feron</code> : c'est Feron qui appelle Python.
        </li>
      </ul>
    </>
  );
}
