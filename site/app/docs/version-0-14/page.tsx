import type { Metadata } from "next";
import Link from "next/link";
import { Code } from "@/components/Code";

export const metadata: Metadata = {
  title: "La version 0.14 en détail",
  description: "Feron 0.14 : Atlas et ses sites en 3D, Feron IDE sur trois systèmes, les bibliothèques de six autres langages, et une syntaxe gelée.",
};

export default function Version014() {
  return (
    <>
      <h1>La version 0.14 en détail</h1>
      <p className="chapo">La plus grande depuis le début : un cadre web, un éditeur complet, six langages de plus, et une syntaxe qui ne changera plus.</p>
      <p>
        Elle se trouve à la page <Link href="/telecharger">Télécharger</Link>.
      </p>

      <h2>Atlas, pour le web</h2>
      <Code langue="texte">{`feron atlas nouveau mon-site
cd mon-site
feron atlas développer`}</Code>
      <p>
        Des pages par fichiers, des composants vivants, des formulaires et des <Link href="/atlas">scènes en 3D</Link>, servis par un
        moteur écrit en Rust, sans Node. <Link href="/docs/atlas">Créer son premier site</Link>.
      </p>

      <h2>Feron IDE existe en deux éditions</h2>
      <p>
        La nouvelle est bâtie sur la base ouverte de VS Code, avec les extensions d'Open VSX, sous Windows, macOS et Linux. L'édition
        légère, celle des versions précédentes, garde le mode dessin. <Link href="/docs/ide">Laquelle choisir</Link>.
      </p>

      <h2>Les bibliothèques des autres langages</h2>
      <Code langue="feron">{`importer lodash depuis javascript
afficher(lodash.chunk([1, 2, 3, 4, 5], 2))`}</Code>
      <p>
        JavaScript, Java, PHP, Ruby, C# et C rejoignent Python. <Link href="/docs/autres-langages">Installer et importer</Link>.
      </p>

      <h2>Dans le langage</h2>
      <p>Une liste fermée de valeurs, et un choix qui signale les cas oubliés :</p>
      <Code langue="feron">{`énumération Statut:
    ATTENTE
    PAYÉE
    ANNULÉE

fonction dire(statut):
    selon statut:
        cas Statut.ATTENTE:
            renvoyer "On attend le paiement."
        cas Statut.PAYÉE, Statut.ANNULÉE:
            renvoyer "Rien à faire."

afficher(dire(Statut.PAYÉE))`}</Code>
      <p>
        Une valeur qu'aucun cas n'attend est une erreur, et <code>feron verifier</code> nomme les membres oubliés. Ces deux écritures
        sont expérimentales, comme les suivantes :
      </p>
      <Code langue="feron">{`remise = client.obtenir("remise") à défaut 0    # remplace seulement rien
premier, *reste = [3, 5, 8]
toutes = [*reste, 13]
réglages = {**réglages, "taille": 12}`}</Code>
      <ul>
        <li>
          <code>feron verifier --types</code> connaît les éléments d'une <code>liste[entier]</code>, et ceux qu'on y ajoute.
        </li>
        <li>
          Une classe répond à <code>&lt;=</code>, <code>&gt;</code>, <code>//</code>, <code>%</code> et <code>**</code> avec des noms
          français : <Link href="/docs/classes">les méthodes d'une classe</Link>.
        </li>
        <li>
          Les appels de fonctions vont presque trois fois plus vite que dans la 0.5.0, et les longues boucles sept fois.{" "}
          <Link href="/docs/mesures">Les mesures</Link>.
        </li>
      </ul>

      <h2>La syntaxe est gelée</h2>
      <p>
        Une écriture stable ne change plus : un programme écrit aujourd'hui marchera avec les versions suivantes. Un essai le vérifie
        choix par choix. Ce qui est expérimental est nommé, et peut encore évoluer. <Link href="/docs/grammaire">La grammaire</Link>.
      </p>

      <h2>Un programme à relire</h2>
      <p>
        C'est le dernier changement avant le gel. Une valeur de départ comme <code>l=[]</code> est refaite à chaque appel. Jusqu'à la
        0.13.0, elle était partagée d'un appel à l'autre. Un programme qui comptait sur ce partage garde la liste dans une variable :
      </p>
      <Code langue="feron">{`mémoire = []

fonction noter(x, l=mémoire):
    l.ajouter(x)`}</Code>
      <p>
        Les autres programmes de la 0.13.0 marchent tels quels. Le détail des modules est dans{" "}
        <Link href="/docs/nouveautes">les notes de version</Link>.
      </p>
      <p>
        La version précédente : <Link href="/docs/version-0-13">la 0.13 en détail</Link>.
      </p>
    </>
  );
}
