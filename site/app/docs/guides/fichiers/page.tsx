import type { Metadata } from "next";
import Link from "next/link";
import { ExemplePython } from "../../_python";

export const metadata: Metadata = {
  title: "Automatiser des fichiers",
  description: "Ranger un dossier, faire une sauvegarde et remplacer un texte dans plusieurs fichiers avec Feron.",
};

export default function GuideFichiers() {
  return (
    <>
      <h1>Automatiser des fichiers</h1>
      <p className="chapo">
        Laisser un programme ranger, sauvegarder et corriger des fichiers à votre place. Tout est dans la bibliothèque
        standard de Python : il n'y a rien à installer de plus.
      </p>

      <h2>Quand le faire</h2>
      <p>
        Un programme vaut la peine quand la tâche revient, touche beaucoup de fichiers ou demande une attention que l'on
        perd vite. Pour trois fichiers à renommer une seule fois, la souris va plus vite.
      </p>
      <p className="note">
        Les exemples travaillent dans un dossier provisoire, effacé à la fin. Avant de viser vos propres dossiers,
        faites-en une copie.
      </p>

      <h2>Ranger un dossier</h2>
      <p>
        Chaque fichier rejoint un dossier selon son extension. Un fichier déjà présent n'est jamais écrasé : il est
        signalé.
      </p>
      <ExemplePython nom="ranger_dossier" />
      <p>
        Pour l'employer vraiment, remplacez les dernières lignes par{" "}
        <code>ranger(Path.home() / "Downloads")</code>.
      </p>

      <h2>Faire une sauvegarde</h2>
      <p>
        <code>shutil.make_archive</code> met un dossier entier dans une archive. Relire son contenu aussitôt prouve que la
        sauvegarde est utilisable.
      </p>
      <ExemplePython nom="sauvegarder" />

      <h2>Corriger un texte dans plusieurs fichiers</h2>
      <p>
        <code>rglob</code> descend dans les sous-dossiers. Le programme n'écrit que dans les fichiers qui changent, et dit
        lesquels.
      </p>
      <ExemplePython nom="remplacer_partout" />

      <h2>Lancer le programme tout seul</h2>
      <p>
        Le Planificateur de tâches de Windows, ou <code>cron</code> sous Linux et macOS, exécute une commande à heure
        fixe. Donnez-lui des chemins complets, pour la commande <code>feron</code> comme pour le fichier.
      </p>

      <h2>Travailler sans rien casser</h2>
      <ul>
        <li>Affichez d'abord ce que le programme ferait, sans le faire. Ajoutez l'action ensuite.</li>
        <li>Déplacez plutôt que d'effacer. Un fichier déplacé se retrouve.</li>
        <li>
          Rattrapez <code>ErreurFichier</code> autour de chaque fichier : un document ouvert ailleurs ne doit pas arrêter
          tout le rangement.
        </li>
        <li>
          Transformez en <Link href="/docs/collections">liste</Link> le contenu du dossier avant de le modifier, comme le
          fait ici <code>trier</code>.
        </li>
      </ul>
      <p>
        Les bases sont dans <Link href="/docs/fichiers">Lire et écrire des fichiers</Link>.
      </p>
    </>
  );
}
