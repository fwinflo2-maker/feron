import type { Metadata } from "next";
import Link from "next/link";
import { Code } from "@/components/Code";
import { Tableau } from "../_tableau";

export const metadata: Metadata = {
  title: "Modules et paquets",
  description: "Répartir un programme Feron dans plusieurs fichiers, importer un module et organiser des dossiers.",
};

const FORMES = [
  ["`importer calcul`", "`calcul.ttc(100)`"],
  ["`importer calcul comme c`", "`c.ttc(100)`"],
  ["`depuis calcul importer ttc`", "`ttc(100)`"],
  ["`depuis calcul importer ttc comme prix_ttc, TAUX`", "`prix_ttc(100)`, `TAUX`"],
  ["`importer rapports.ticket`", "`rapports.ticket.ligne(...)`"],
  ["`depuis rapports.ticket importer ligne`", "`ligne(...)`"],
];

export default function Modules() {
  return (
    <>
      <h1>Modules et paquets</h1>
      <p className="chapo">
        Un module est un fichier <code>.feron</code> dont un autre fichier utilise les fonctions, les classes et les
        variables.
      </p>
      <p className="note">
        La console de ce site n'a qu'un seul fichier. Elle connaît les{" "}
        <Link href="/docs/bibliotheque">modules fournis avec Feron</Link>, pas les vôtres : essayez ces exemples sur votre ordinateur, avec tous les fichiers
        dans le même dossier.
      </p>

      <h2>Un premier module</h2>
      <Code titre="calcul.feron">{`TAUX = 20

fonction ttc(prix):
    retourner prix + prix * TAUX / 100`}</Code>
      <Code titre="facture.feron">{`importer calcul

afficher("Taux :", calcul.TAUX)
afficher("À payer :", calcul.ttc(1500))`}</Code>
      <Code langue="texte" titre="feron facture.feron">{`Taux : 20
À payer : 1800.0`}</Code>
      <p>
        Le nom du module est celui du fichier, sans l'extension. Choisissez donc un nom de fichier sans espace ni tiret.
      </p>

      <h2>Les façons d'importer</h2>
      <Tableau titres={["Import", "Utilisation"]} lignes={FORMES} />
      <p>
        Une longue liste de noms se met entre parenthèses, sur plusieurs lignes. <code>depuis calcul importer *</code>{" "}
        est refusé : on doit toujours savoir d'où vient un nom.
        L'import relatif, <code>depuis .ticket importer ligne</code>, est refusé aussi : le chemin part toujours du dossier
        du programme.
      </p>

      <h2>Ce qui se passe à l'import</h2>
      <p>
        Feron exécute le module en entier la première fois qu'il est importé, puis le garde. Un second import, même
        depuis un autre fichier, ne l'exécute plus.
      </p>
      <h3>Un fichier qui sert des deux façons</h3>
      <p>
        La variable <code>__name__</code> vaut <code>"__main__"</code> dans le fichier lancé, et le nom du module dans un
        fichier importé. On peut ainsi garder un essai dans un module sans l'exécuter à chaque import.
      </p>
      <Code titre="conversion.feron">{`fonction en_fahrenheit(celsius):
    retourner celsius * 9 / 5 + 32

si __name__ == "__main__":
    afficher("Essai :", en_fahrenheit(100))`}</Code>
      <Code langue="texte" titre="feron conversion.feron">{`Essai : 212.0`}</Code>
      <Code titre="meteo.feron">{`depuis conversion importer en_fahrenheit

afficher("31 °C font", arrondir(en_fahrenheit(31), 1), "°F")`}</Code>
      <Code langue="texte" titre="feron meteo.feron">{`31 °C font 87.8 °F`}</Code>

      <h2>Les paquets</h2>
      <p>
        Un paquet est un dossier de modules. Un point sépare le dossier du fichier. Le dossier peut contenir un fichier{" "}
        <code>__init__.feron</code>, exécuté au premier import ; il est facultatif.
      </p>
      <Code langue="texte">{`boutique/
  vente.feron
  rapports/
    ticket.feron`}</Code>
      <Code titre="rapports/ticket.feron">{`fonction ligne(nom, prix):
    retourner f"{nom:<10}{prix:>8}"`}</Code>
      <Code titre="vente.feron">{`depuis rapports.ticket importer ligne

afficher(ligne("pain", 150))
afficher(ligne("lait", 600))`}</Code>
      <Code langue="texte" titre="feron vente.feron">{`pain           150
lait           600`}</Code>

      <h2>Où Feron cherche un module</h2>
      <ol>
        <li>Dans le dossier du programme lancé.</li>
        <li>
          Dans <code>paquets/</code>, où sont rangés les <Link href="/docs/paquets">paquets Feron</Link> du projet.
        </li>
        <li>
          Parmi les <Link href="/docs/bibliotheque">modules fournis avec Feron</Link>, sauf si un
          fichier Python du même nom accompagne le programme.
        </li>
        <li>Parmi les bibliothèques externes installées, et les modules livrés avec Python.</li>
      </ol>
      <p>
        Votre fichier passe en premier. Un fichier nommé <code>json.feron</code> cache donc le module <code>json</code>{" "}
        de Python : évitez de reprendre le nom d'une bibliothèque.
      </p>

      <h2>Une erreur dans un module</h2>
      <p>Le message montre le fichier et la ligne en cause, même quand le module a été importé par un autre.</p>
      <Code titre="stock.feron">{`fonction reste(quantité, vendus):
    retourner quantité / vendus`}</Code>
      <Code titre="bilan.feron">{`importer stock

afficher(stock.reste(10, 0))`}</Code>
      <Code langue="texte" titre="feron bilan.feron">{`Erreur de calcul : division par zéro
  --> stock.feron, ligne 2, colonne 24
  |
2 |     retourner quantité / vendus
  |                        ^
  = dans reste(), appelée à la ligne 3`}</Code>

      <p>
        Un module introuvable, ou un nom qui manque dans un module, est une <code>ErreurImport</code>. Elle se{" "}
        <Link href="/docs/exceptions">rattrape</Link> comme les autres.
      </p>

      <h2>Conseils</h2>
      <ul>
        <li>Placez les imports en haut du fichier.</li>
        <li>
          Évitez que deux modules s'importent l'un l'autre. Si c'est le cas, déplacez ce qu'ils partagent dans un
          troisième.
        </li>
        <li>
          Un module commun ne remplace pas un <Link href="/docs/classes">objet</Link> : pour un état qui change, passez
          l'objet en paramètre.
        </li>
      </ul>
      <p>
        Le tutoriel <Link href="/docs/premier-projet">Un premier vrai projet</Link> met tout cela en pratique. Pour les
        bibliothèques externes, voir <Link href="/docs/python">Utiliser une bibliothèque</Link>.
      </p>
    </>
  );
}
