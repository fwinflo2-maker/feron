import type { Metadata } from "next";
import Link from "next/link";
import { Code } from "@/components/Code";
import { Commande } from "@/components/Commande";

export const metadata: Metadata = {
  title: "Une bibliothèque, pas à pas",
  description: "Un petit projet suivi du début à la fin : choisir une bibliothèque, l'installer, l'importer, la mettre à jour, la retirer et partager le projet.",
};

export default function PasAPas() {
  return (
    <>
      <h1>Une bibliothèque, pas à pas</h1>
      <p className="chapo">
        Un petit projet, du début à la fin : un programme apprend le lien entre des heures de travail et des notes, puis prévoit
        une note.
      </p>
      <p className="note">
        Les affichages montrés ici ont été obtenus avec la 0.7.0, <Link href="/docs/version-0-7">en préparation</Link>. Quand nous
        n'avons pas exécuté l'étape avec la vraie bibliothèque, la page décrit ce qui se passe sans montrer d'affichage.
      </p>

      <h2>1. Choisir</h2>
      <p>
        Partez de ce que vous voulez faire. La page <Link href="/docs/bibliotheques-approuvees">Bibliothèques pour Feron</Link>{" "}
        les range par usage. Pour prévoir un nombre à partir d'exemples, prenez scikit-learn. Notez deux noms : celui à installer,{" "}
        <code>scikit-learn</code>, et celui à importer, <code>sklearn</code>.
      </p>

      <h2>2. Créer le projet</h2>
      <Commande>feron nouveau notes-ia</Commande>
      <Code langue="texte" titre="Affichage">{`Projet « notes-ia » créé. Pour l'exécuter :
  cd notes-ia
  feron principal.fe`}</Code>
      <p>Entrez dans le dossier. Toutes les commandes qui suivent s'y lancent.</p>
      <Commande>cd notes-ia</Commande>

      <h2>3. Installer</h2>
      <Commande>feron installer scikit-learn</Commande>
      <p>
        Il faut une connexion à internet. La première fois, Feron prépare le dossier <code>.venv</code> du projet, ce qui prend une
        minute environ. Il télécharge ensuite la bibliothèque et celles dont elle a besoin. Les lignes du téléchargement sont en
        anglais. À la fin, <code>scikit-learn</code> est noté dans le fichier <code>dependances.txt</code>.
      </p>

      <h2>4. Importer et écrire le programme</h2>
      <p>
        Créez le fichier <code>notes.fe</code> dans le dossier du projet.
      </p>
      <Code titre="notes.fe">{`depuis sklearn.linear_model importer LinearRegression

heures = [[1], [2]]
notes = [2, 4]
modèle = LinearRegression().fit(heures, notes)

prévision = modèle.predict([[3]])[0]
afficher("Pour 3 heures :", arrondir(décimal(prévision), 6))`}</Code>
      <ul>
        <li>
          <code>heures</code> contient une liste par exemple, car un modèle peut recevoir plusieurs nombres à la fois.
        </li>
        <li>
          <code>fit</code> apprend, <code>predict</code> prévoit. Ces deux noms sont ceux de la bibliothèque.
        </li>
        <li>
          <code>décimal</code> et <code>arrondir</code> donnent un nombre de Feron, facile à lire.
        </li>
      </ul>

      <h2>5. Lancer</h2>
      <Commande>feron notes.fe</Commande>
      <p>
        Dans ces deux exemples, la note vaut deux fois le nombre d'heures. Le modèle devrait donc prévoir 6 pour 3 heures. Changez
        les nombres et relancez.
      </p>

      <h2>6. Voir ce qui est installé</h2>
      <Commande>feron lister</Commande>
      <p>
        La commande montre chaque bibliothèque du projet et sa version, puis celles qui sont venues avec elle. Dans un projet
        neuf, elle affiche :
      </p>
      <Code langue="texte" titre="Affichage">{`Aucune bibliothèque dans ce projet.
Exemple : feron installer flask requests`}</Code>

      <h2>7. Mettre à jour</h2>
      <Commande>feron actualiser scikit-learn</Commande>
      <p>
        Relancez le programme ensuite : une nouvelle version peut changer un nom ou un résultat. Pour rester sur une version,
        écrivez-la à l'installation, par exemple <code>feron installer "flask==3.0"</code>. Si vous actualisez ensuite cette
        bibliothèque par son nom, corrigez aussi sa ligne dans <code>dependances.txt</code> : elle garde l'ancienne version.
      </p>

      <h2>8. Partager</h2>
      <p>
        Donnez vos programmes et <code>dependances.txt</code>, sans le dossier <code>.venv</code>. Sur l'autre ordinateur, avant
        l'installation, <code>feron lister</code> dit ce qui manque :
      </p>
      <Code langue="texte" titre="Affichage">{`scikit-learn : pas encore installé, lancez feron installer`}</Code>
      <p>Une commande installe tout ce que le projet énumère :</p>
      <Commande>feron installer</Commande>

      <h2>9. Retirer</h2>
      <Commande>feron désinstaller scikit-learn</Commande>
      <p>
        Elle quitte le projet et <code>dependances.txt</code>. Celles qui étaient venues avec elle restent. Votre programme, lui,
        ne change pas : il s'arrêtera sur la ligne <code>importer</code>.
      </p>

      <h2>10. Réagir à une erreur</h2>
      <h3>La bibliothèque n'est pas installée</h3>
      <p>L'erreur donne la commande à taper, même quand le nom à installer est différent :</p>
      <Code langue="texte" titre="Affichage">{`Erreur d'import : le module « sklearn » est introuvable
  --> notes.fe, ligne 1, colonne 1
  |
1 | depuis sklearn.linear_model importer LinearRegression
  | ^^^^^^
  = python : ModuleNotFoundError: No module named 'sklearn'
  = aide : installez la bibliothèque qui le contient : feron installer scikit-learn`}</Code>
      <h3>Le nom à installer n'existe pas</h3>
      <p>
        Ici, il manque une lettre : <code>scikit-lern</code>. Les lignes en anglais disent qu'aucune bibliothèque de ce nom n'a été
        trouvée. Rien n'est ajouté à <code>dependances.txt</code>.
      </p>
      <Code langue="texte" titre="Affichage">{`ERROR: Could not find a version that satisfies the requirement scikit-lern (from versions: none)
ERROR: No matching distribution found for scikit-lern
Erreur de Python : l'installation a échoué, le détail est affiché plus haut`}</Code>
      <p>
        Un nom mal écrit peut aussi être celui d'une autre bibliothèque, qui s'installerait sans erreur. Relisez-le avant de
        valider.
      </p>
      <p>
        Les autres causes, comme une version de Python non prise en charge, sont dans{" "}
        <Link href="/docs/bibliotheques-fonctionnement">Comment ça marche</Link>.
      </p>
    </>
  );
}
