import type { Metadata } from "next";
import Link from "next/link";
import { Code } from "@/components/Code";
import { Essai } from "@/components/Console";
import { DEPOT, TELECHARGEMENT, VERSION, VERSION_MAC } from "@/lib/site";

export const metadata: Metadata = {
  title: "Installer et démarrer",
  description: "Essayer Feron en ligne, l'installer sur un ordinateur et exécuter un premier programme.",
};

export default function Demarrer() {
  return (
    <>
      <h1>Installer et démarrer</h1>
      <p className="chapo">Essayez d'abord Feron dans le navigateur, puis installez-le sur votre ordinateur.</p>

      <h2>Dans le navigateur</h2>
      <p>
        Ouvrez la <Link href="/console">console</Link>, écrivez un programme, puis appuyez sur Exécuter ou sur Ctrl +
        Entrée. La valeur de la dernière ligne s'affiche aussi.
      </p>
      <Essai>{'# Tout ce qui suit # est un commentaire\nafficher("La moitié de 7 :", 7 / 2)\n7 // 2'}</Essai>
      <p>
        La console connaît tout le langage, avec les modules <code>dates</code>, <code>données</code>,{" "}
        <code>hasard</code> et <code>maths</code>. Elle ne peut ni lire vos fichiers, ni charger une bibliothèque Python,
        ni poser une question au clavier.
      </p>

      <h2>Sur votre ordinateur</h2>
      {TELECHARGEMENT && (
        <>
          <p>
            Tout est sur la <a href={TELECHARGEMENT}>page des versions</a>, avec Python compris : vous n'avez rien
            d'autre à installer.
          </p>
          <ul>
            <li>
              <strong>Windows</strong> : lancez le fichier dont le nom contient « installateur ». Il ne demande pas les
              droits d'administrateur. Windows peut afficher un avertissement, car ce fichier n'est pas encore signé.
              Ouvrez ensuite un nouveau terminal.
            </li>
            <li>
              <strong>Linux et macOS</strong> : décompressez l'archive de votre système, gardez son contenu ensemble,
              puis ajoutez le dossier à la variable <code>PATH</code>. Pour un Mac,
              choisissez « macos-arm64 » avec une puce Apple, « macos-x64 » avec un processeur Intel.
              {VERSION_MAC !== VERSION && (
                <>
                  {" "}
                  Pour l'instant, le fichier des puces Apple est dans la{" "}
                  <a href={`${DEPOT}/releases/tag/v${VERSION_MAC}`}>version {VERSION_MAC}</a>.
                </>
              )}
            </li>
          </ul>
        </>
      )}
      <p>
        Pour compiler Feron depuis son <a href={DEPOT}>code source</a>, il faut Git,{" "}
        <a href="https://rustup.rs">Rust</a> et <a href="https://www.python.org/downloads/">Python</a>.
      </p>
      <Code langue="texte">{`git clone ${DEPOT}.git
cd feron/feron
python outils/assembler.py`}</Code>
      <p>
        Le dossier <code>target/feron</code> contient ensuite deux fichiers : la commande <code>feron</code> et le pont vers
        Python. Gardez-les ensemble, et ajoutez ce dossier à la variable <code>PATH</code> pour appeler{" "}
        <code>feron</code> de partout. Vérifiez que la commande répond :
      </p>
      <Code langue="texte">{'feron -c "2 + 3 * 4"'}</Code>

      <h3>Faut-il Python ?</h3>
      <p>
        Il sert quand un programme importe une bibliothèque Python, appelle <code>ouvrir</code> ou emploie{" "}
        <code>attendre</code>. Le module <Link href="/docs/bibliotheque">fichiers</Link> s'en passe. Les versions à
        télécharger contiennent déjà Python. Si vous compilez Feron vous-même, installez Python 3.9 ou plus récent. La page{" "}
        <Link href="/docs/python">Utiliser une bibliothèque</Link> explique comment faire.
      </p>

      <h2>Exécuter un fichier</h2>
      <p>
        Un programme Feron est un fichier texte en UTF-8, avec l'extension <code>.fe</code> ou <code>.feron</code>. N'importe quel éditeur
        de texte convient, à condition d'indenter avec des espaces.
      </p>
      <Code titre="bonjour.feron">{`# Mon premier programme
nom = "Awa"
pour salut dans ["Bonjour", "Bonsoir"]:
    afficher(salut, nom, "!")`}</Code>
      <Code langue="texte" titre="feron bonjour.feron">{`Bonjour Awa !
Bonsoir Awa !`}</Code>
      <p>
        Dans un fichier, seul <code>afficher</code> écrit à l'écran : la valeur de la dernière ligne n'est pas montrée.
        Pour poser une question, employez <code>demander</code>, qui donne toujours un texte :
      </p>
      <Code titre="age.feron">{`réponse = demander("Votre âge ? ")
afficher("Dans dix ans :", entier(réponse) + 10)`}</Code>

      <h2>Utiliser la console interactive</h2>
      <p>
        Lancée sans fichier, la commande <code>feron</code> ouvre une console. Elle montre la valeur de chaque ligne et
        garde vos variables. Un bloc se termine par une ligne vide.
      </p>
      <Code langue="texte">{`feron> 2 + 3 * 4
14
feron> prix = 150
feron> pour n dans [1, 2]:
  ...>     afficher(n, prix * n)
  ...>
1 150
2 300
feron> :quitter`}</Code>
      <p>
        <code>:aide</code> rappelle le mode d'emploi. Les autres commandes sont dans la page{" "}
        <Link href="/docs/commandes">La commande feron</Link>.
      </p>

      <h2>Et ensuite</h2>
      <p>
        La <Link href="/visite">visite guidée</Link> apprend le langage pas à pas. Le tutoriel{" "}
        <Link href="/docs/premier-projet">Un premier vrai projet</Link> construit une caisse de boutique en plusieurs
        fichiers.
      </p>
    </>
  );
}
